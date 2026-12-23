//! Einen Komplett-Export oder eine Sicherung aus einer Datei einspielen,
//! etwa auf einem neuen Gerät.
//!
//! Ein **Export** ist ein vollständiger Datenordner in einer .zip-Datei.
//! Eine **Sicherung** enthält alle Texte; ihre Bilder, Musik und Videos
//! liegen daneben im Ordner `medien`. Wer eine Sicherung mitnimmt, nimmt am
//! besten den ganzen Ordner `daten-…` mit.
//!
//! Vor dem Einspielen wird die Datei einmal ganz gelesen und geprüft, und
//! der jetzige Stand wird gesichert. Danach entsprechen alle Texte der
//! Datei. Bilder, Musik und Videos aus der Datei kommen dazu oder ersetzen
//! gleichnamige; andere bleiben liegen. Aus der Verwaltung der KI geht nichts
//! verloren: Was in der Datei fehlt, bleibt, und ebenso jede Entscheidung, die
//! hier neuer ist.
//!
//! Der Admin-Schutz: Gibt es hier schon einen, bleibt er. Gibt es hier
//! keinen und die Datei bringt einen mit, gilt danach das Passwort der
//! Datei. Was zum Gerät gehört, bleibt: Sicherungsordner, Exportordner und
//! die Maße des Fensters.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::AtomicBool;

use jiff::Timestamp;
use serde::Serialize;

use crate::archiv;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::format;
use crate::schutz;
use crate::sicherung::{self, Anlass, Sicherungseinstellung};

const ERKENNUNG: &str = "kaiserreich.toml";

/// Was für eine Datei das ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Art {
    Export,
    Sicherung,
}

/// Was die Oberfläche vor dem Einspielen zeigt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Vorschau {
    /// Name der Datei.
    pub datei: String,
    pub art: Art,
    pub erstellt: Option<Timestamp>,
    /// Anzahl der Dateien im Archiv.
    pub dateien: usize,
    /// Größe aller Dateien im Archiv, ausgepackt, in Byte.
    pub umfang: u64,
    /// Wahr, wenn die Inhalte verschlüsselt sind.
    pub verschluesselt: bool,
    /// Wahr, wenn nach dem Einspielen der Admin-Schutz der Datei gilt.
    pub bringt_schutz: bool,
    /// Wahr, wenn die Datei zu einem anderen Admin-Schutz gehört als dem
    /// hiesigen. Dann lässt sie sich nicht einspielen.
    pub fremder_schutz: bool,
    /// Bei einer Sicherung: so viele Bilder, Musikstücke und Videos gehören dazu.
    pub medien: usize,
    /// Bei einer Sicherung: so viele davon liegen nicht neben der Datei.
    pub medien_fehlen: usize,
    /// Wahr, wenn hier schon Daten liegen, die dabei ersetzt werden.
    pub ersetzt_daten: bool,
    /// Kennzeichnet genau diese Datei in genau diesem Zustand. Das
    /// Einspielen prüft ihn, damit eingespielt wird, was die Vorschau zeigte.
    pub fingerabdruck: String,
}

/// Größe, Änderungszeit und Inhaltsverzeichnis einer Datei in einem Wert.
/// Ändert sich die Datei, ändert er sich mit.
fn fingerabdruck_von(archiv: &Path, eintraege: &[archiv::Eintrag]) -> String {
    let angaben = fs::metadata(archiv).ok();
    let stand = crate::sicherung::stand_von(angaben.as_ref().map_or(0, |a| a.len()), angaben.and_then(|a| a.modified().ok()));
    let liste: String = eintraege.iter().map(|e| format!("{}\0{}\n", e.name, e.groesse)).collect();
    format!("{stand}-{:016x}", archiv::pruefwert(liste.as_bytes()))
}

/// Was ein Einspielen getan hat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Eingespielt {
    pub art: Art,
    /// So viele Dateien kamen aus dem Archiv.
    pub dateien: usize,
    /// So viele Bilder, Musikstücke und Videos kamen bei einer Sicherung aus dem Ordner daneben.
    pub medien: usize,
    pub medien_fehlen: usize,
    /// Die Sicherung des Standes von vorher, falls es einen gab.
    pub vorher: Option<PathBuf>,
    /// Wahr, wenn jetzt der Admin-Schutz der Datei gilt und die App sperren muss.
    pub gesperrt: bool,
}

/// Wo ein Einspielen gerade steht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Pruefen,
    Sichern,
    Entpacken,
}

fn harmlos(rel: &str) -> bool {
    !rel.is_empty() && Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)))
}


/// Prüft die Formatversion der Erkennungsdatei aus dem Archiv.
fn pruefe_erkennung(archiv: &Path) -> Ergebnis<()> {
    let bytes = archiv::lies_eintrag(archiv, ERKENNUNG)?.ok_or(Fehler::KeinEinspielbares)?;
    let tabelle: toml::Table = String::from_utf8(bytes).ok().and_then(|t| toml::from_str(&t).ok()).ok_or(Fehler::KeinEinspielbares)?;
    match tabelle.get("formatversion").and_then(|v| v.as_integer()) {
        Some(version) => format::pruefe_version(u32::try_from(version).unwrap_or(u32::MAX)),
        None => Err(Fehler::KeinEinspielbares),
    }
}

impl Datenordner {
    /// Wahr, wenn hier schon Arbeitsbereiche oder andere Inhalte liegen. Ein
    /// frisch angelegter Datenordner hat nur seine Kennung und Einstellungen.
    fn hat_inhalt(&self) -> bool {
        fs::read_dir(&self.wurzel).is_ok_and(|eintraege| {
            eintraege.flatten().any(|e| e.path().is_dir() && !e.file_name().to_string_lossy().starts_with('.'))
        })
    }

    /// Sieht in eine Datei hinein, ohne etwas zu ändern.
    pub fn einspielvorschau(&self, archiv: &Path) -> Ergebnis<Vorschau> {
        let eintraege = archiv::liste(archiv)?;
        let hat = |name: &str| eintraege.iter().any(|e| e.name == name);
        if !hat(ERKENNUNG) {
            return Err(Fehler::KeinEinspielbares);
        }
        pruefe_erkennung(archiv)?;
        let beleg = if hat(sicherung::BELEG) { Some(sicherung::lies_beleg(archiv)?) } else { None };
        let damals = archiv::lies_eintrag(archiv, schutz::DATEI)?.and_then(|b| String::from_utf8(b).ok()).and_then(|t| schutz::schluessel_in(&t));
        let fach = archiv.parent().unwrap_or(Path::new("."));
        let liste = sicherung::Medienliste::lies(fach);
        let (medien, medien_fehlen) = match &beleg {
            Some(b) => (b.medien.len(), b.medien.iter().filter(|m| !harmlos(&m.pfad) || sicherung::fundort(fach, &liste, m).is_none()).count()),
            None => (0, 0),
        };
        let erstellt = match &beleg {
            Some(b) => Some(b.erstellt),
            None => fs::metadata(archiv).and_then(|m| m.modified()).ok().and_then(|z| Timestamp::try_from(z).ok()),
        };
        Ok(Vorschau {
            datei: archiv.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            art: if beleg.is_some() { Art::Sicherung } else { Art::Export },
            erstellt,
            dateien: eintraege.iter().filter(|e| e.name != sicherung::BELEG).count(),
            umfang: eintraege.iter().map(|e| e.groesse).sum(),
            verschluesselt: matches!(damals, Some((_, true))),
            bringt_schutz: damals.is_some() && !self.ist_geschuetzt(),
            fremder_schutz: sicherung::hat_fremden_schutz(archiv, self.schluessel_kennung()),
            medien,
            medien_fehlen,
            ersetzt_daten: self.hat_inhalt(),
            fingerabdruck: fingerabdruck_von(archiv, &eintraege),
        })
    }

    /// Spielt einen Export oder eine Sicherung aus einer Datei ein. `basis`
    /// ist der Sicherungsordner dieses Geräts: Dorthin wird der jetzige
    /// Stand vorher gesichert. Abbrechen geht, solange noch geprüft wird;
    /// danach läuft das Einspielen zu Ende. `melde` bekommt die Phase sowie
    /// erledigte und gesamte Byte.
    pub fn spiele_ein(
        &self,
        archiv: &Path,
        basis: &Path,
        regeln: &Sicherungseinstellung,
        abbruch: &AtomicBool,
        melde: &mut dyn FnMut(Phase, u64, u64),
    ) -> Ergebnis<Eingespielt> {
        self.spiele_ein_wie(archiv, None, basis, regeln, abbruch, melde)
    }

    /// Wie [`Datenordner::spiele_ein`]. Ist `erwartet` gesetzt, wird nur
    /// eingespielt, wenn die Datei noch den Fingerabdruck aus der Vorschau
    /// hat. So kommt sicher das herein, was die Vorschau gezeigt hat.
    pub fn spiele_ein_wie(
        &self,
        archiv: &Path,
        erwartet: Option<&str>,
        basis: &Path,
        regeln: &Sicherungseinstellung,
        abbruch: &AtomicBool,
        melde: &mut dyn FnMut(Phase, u64, u64),
    ) -> Ergebnis<Eingespielt> {
        let vorschau = self.einspielvorschau(archiv)?;
        if erwartet.is_some_and(|f| f != vorschau.fingerabdruck) {
            return Err(Fehler::EinspielDateiGeaendert);
        }
        if vorschau.fremder_schutz {
            return Err(Fehler::FremderSchutzDatei);
        }
        let beleg = if vorschau.art == Art::Sicherung { Some(sicherung::lies_beleg(archiv)?) } else { None };
        let umfang = vorschau.umfang;

        // Erst wenn sich die ganze Datei fehlerfrei lesen lässt, wird hier etwas angefasst.
        let mut fertig = 0u64;
        melde(Phase::Pruefen, 0, umfang);
        let enthalten = archiv::pruefe_mit(archiv, abbruch, &mut |n| {
            fertig += n;
            melde(Phase::Pruefen, fertig.min(umfang), umfang);
        })?;

        melde(Phase::Sichern, 0, 0);
        let war_geschuetzt = self.ist_geschuetzt();
        let bisher = if self.wurzel.join(crate::einstellungen::DATEI).is_file() { self.lies_einstellungen().ok() } else { None };
        // Liegt hier irgendetwas, wird es vorher gesichert, auch wenn der
        // Ordner noch keine Erkennungsdatei hat. Liegt die Datei selbst im
        // Sicherungsordner, wird sie dabei nicht weggeräumt.
        let vorher = if self.hat_inhalt() {
            match self.sichere_mit(basis, Anlass::Vorher, regeln, None, &[archiv.to_path_buf()]) {
                Ok(lauf) => lauf.neu.and_then(|s| self.sicherungsfach(basis).ok().map(|fach| fach.join(s.datei))),
                Err(Fehler::NichtsZuSichern) => None,
                Err(fehler) => return Err(fehler),
            }
        } else {
            None
        };

        // Alles kommt erst in einen Nebenordner und wird dann in einem Zug
        // getauscht. Ist unterwegs der Datenträger voll, bleibt alles, wie es war.
        let tausch = crate::tausch::Tausch::beginne(&self.wurzel)?;
        // Der gemeinsame Stand mit anderen Geräten bleibt wie beim Zurückspielen.
        let bleibt = |rel: &str| (rel == schutz::DATEI && war_geschuetzt) || sicherung::gehoert_zum_abgleich(rel);
        let mut fertig = 0u64;
        melde(Phase::Entpacken, 0, umfang);
        let ausgepackt = archiv::entpacke_strom_nach(archiv, &self.wurzel, &tausch.neu(), &|name| name != sicherung::BELEG && !bleibt(name), &mut |n| {
            fertig += n;
            melde(Phase::Entpacken, fertig.min(umfang), umfang);
        })?;
        melde(Phase::Entpacken, umfang, umfang);

        // Die Medien einer Sicherung liegen neben ihr.
        let (mut medien, mut medien_fehlen) = (0, 0);
        if let Some(beleg) = &beleg {
            let fach = archiv.parent().unwrap_or(Path::new("."));
            let liste = sicherung::Medienliste::lies(fach);
            for m in beleg.medien.iter().filter(|m| !sicherung::gehoert_zum_abgleich(&m.pfad)) {
                let hier = self.wurzel.join(&m.pfad);
                match sicherung::fundort(fach, &liste, m).filter(|_| harmlos(&m.pfad)) {
                    Some(dort) => {
                        let gleich = match (&m.stand, fs::metadata(&hier)) {
                            (Some(stand), Ok(h)) => sicherung::stand_von(h.len(), h.modified().ok()) == *stand,
                            (None, Ok(h)) => h.len() == m.groesse,
                            (_, Err(_)) => false,
                        };
                        if !gleich {
                            sicherung::hole_medium(&dort, &tausch.platz(&m.pfad), &hier)?;
                        }
                        medien += 1;
                    }
                    None if !hier.is_file() => medien_fehlen += 1,
                    None => {}
                }
            }
        }

        // Texte, die es in der Datei nicht gibt, gehören nicht zu ihrem Stand.
        let mut entfernen: Vec<String> = self
            .dateien_zum_sichern(basis)?
            .into_iter()
            .filter(|d| d.ist_text() && !enthalten.contains(&d.rel) && !bleibt(&d.rel))
            .map(|d| d.rel)
            .collect();
        // Was zum Gerät gehört, kommt nicht aus der Datei. Das wird noch im
        // Nebenordner eingetragen, damit der Tausch selbst der letzte Schritt ist.
        let vorbereitet = Datenordner::neu(tausch.neu());
        if vorbereitet.einstellungen_datei().is_file()
            && let Ok(mut neu) = vorbereitet.lies_einstellungen()
        {
            match bisher {
                Some(bisher) => {
                    neu.sicherung.ordner = bisher.sicherung.ordner;
                    neu.export.ordner = bisher.export.ordner;
                    neu.fenster = bisher.fenster;
                }
                None => {
                    neu.sicherung.ordner = neu.sicherung.ordner.filter(|p| p.is_dir());
                    neu.export.ordner = neu.export.ordner.filter(|p| p.is_dir());
                }
            }
            crate::einstellungen::schreibe_einstellungen(&vorbereitet.einstellungen_datei(), &neu)?;
        }
        crate::ki::entscheidungen::behalte(self, &tausch.neu(), &mut entfernen)?;
        self.tausche_zurueckgespieltes(tausch, &entfernen)?;

        Ok(Eingespielt { art: vorschau.art, dateien: ausgepackt.len(), medien, medien_fehlen, vorher, gesperrt: !war_geschuetzt && self.ist_geschuetzt() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::Art as Bereichsart;
    use crate::krypto;

    fn nie() -> AtomicBool {
        AtomicBool::new(false)
    }

    fn aufbau(name: &str) -> (tempfile::TempDir, Datenordner) {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join(name));
        let welt = daten.lege_arbeitsbereich_an("Welt", Bereichsart::Welt).unwrap();
        fs::write(welt.artikel_ordner().join("Kaiser.md"), "Der Kaiser. ".repeat(5000)).unwrap();
        fs::create_dir_all(welt.ordner.join("medien")).unwrap();
        fs::write(welt.ordner.join("medien").join("film.mp4"), vec![9u8; 700_000]).unwrap();
        daten.speichere_einstellungen(&Default::default()).unwrap();
        (tmp, daten)
    }

    fn export_von(daten: &Datenordner, ziel: &Path) -> PathBuf {
        daten.exportiere(ziel, &[], &nie(), &mut |_, _| {}).unwrap().datei
    }

    fn ein(daten: &Datenordner, archiv: &Path, basis: &Path) -> Ergebnis<Eingespielt> {
        daten.spiele_ein(archiv, basis, &Sicherungseinstellung::default(), &nie(), &mut |_, _, _| {})
    }

    #[test]
    fn export_auf_neuem_geraet_ergibt_denselben_datenordner() {
        let (tmp, alt) = aufbau("Alt");
        let archiv = export_von(&alt, &tmp.path().join("Exporte"));
        let neu = Datenordner::neu(tmp.path().join("Neu"));
        let basis = tmp.path().join("Sicherungen");
        // Ein frischer Datenordner hat schon Einstellungen, aber noch keinen Inhalt.
        neu.speichere_einstellungen(&Default::default()).unwrap();

        let vorschau = neu.einspielvorschau(&archiv).unwrap();
        assert_eq!(vorschau.art, Art::Export);
        assert!(!vorschau.ersetzt_daten && !vorschau.verschluesselt && !vorschau.bringt_schutz && !vorschau.fremder_schutz);
        assert!(vorschau.umfang > 700_000 && vorschau.erstellt.is_some());

        let mut phasen = Vec::new();
        let ergebnis = neu.spiele_ein(&archiv, &basis, &Sicherungseinstellung::default(), &nie(), &mut |p, f, g| phasen.push((p, f, g))).unwrap();
        assert_eq!((ergebnis.art, ergebnis.dateien, ergebnis.gesperrt), (Art::Export, vorschau.dateien, false));
        assert!(ergebnis.vorher.is_none() && !basis.exists(), "wo nichts war, gibt es nichts zu sichern");
        assert_eq!(neu.kennung(), alt.kennung(), "es ist derselbe Datenordner, nur woanders");
        assert_eq!(fs::read_to_string(neu.wurzel.join("Welt/artikel/Kaiser.md")).unwrap(), "Der Kaiser. ".repeat(5000));
        assert_eq!(fs::read(neu.wurzel.join("Welt/medien/film.mp4")).unwrap(), vec![9u8; 700_000]);
        assert_eq!(phasen.first().map(|p| p.0), Some(Phase::Pruefen));
        assert_eq!(phasen.last(), Some(&(Phase::Entpacken, vorschau.umfang, vorschau.umfang)));
        let alle = fs::read_dir(neu.wurzel.join("Welt/medien")).unwrap().count();
        assert_eq!(alle, 1, "keine Hilfsdatei bleibt zurück");
    }

    #[test]
    fn vorhandene_daten_werden_vorher_gesichert_und_ersetzt() {
        let (tmp, alt) = aufbau("Alt");
        let archiv = export_von(&alt, &tmp.path().join("Exporte"));
        let (_tmp2, hier) = aufbau("Hier");
        let eigene = hier.lege_arbeitsbereich_an("Nur hier", Bereichsart::Kampagne).unwrap();
        let notiz = eigene.artikel_ordner().join("Notiz.md");
        let notiz_rel = notiz.strip_prefix(&hier.wurzel).unwrap().components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
        fs::write(&notiz, "bleibt in der Sicherung").unwrap();
        fs::write(eigene.ordner.join("bild.png"), [1u8, 2, 3]).unwrap();
        let basis = tmp.path().join("Sicherungen");
        let ordner_hier = tmp.path().join("Mein Sicherungsordner");
        let mut e = hier.lies_einstellungen().unwrap();
        e.sicherung.ordner = Some(ordner_hier.clone());
        hier.speichere_einstellungen(&e).unwrap();
        let kennung_vorher = hier.kennung().unwrap();

        assert!(hier.einspielvorschau(&archiv).unwrap().ersetzt_daten);
        let ergebnis = ein(&hier, &archiv, &basis).unwrap();
        let vorher = ergebnis.vorher.expect("der Stand von vorher ist gesichert");
        assert!(vorher.is_file());
        assert!(archiv::pruefe(&vorher).unwrap().contains(&notiz_rel));
        assert!(!notiz.exists(), "Texte, die die Datei nicht kennt, sind weg");
        assert!(eigene.ordner.join("bild.png").is_file(), "fremde Bilder bleiben liegen");
        assert_eq!(hier.kennung(), alt.kennung());
        assert_eq!(hier.lies_einstellungen().unwrap().sicherung.ordner, Some(ordner_hier), "der Sicherungsordner gehört zum Gerät");

        // Der Stand von vorher lässt sich auf demselben Weg zurückholen.
        let zurueck = ein(&hier, &vorher, &basis).unwrap();
        assert_eq!(zurueck.art, Art::Sicherung);
        assert_eq!(hier.kennung().unwrap(), kennung_vorher);
        assert_eq!(fs::read_to_string(&notiz).unwrap(), "bleibt in der Sicherung");
    }

    #[test]
    fn entscheidungen_bleiben() {
        let (tmp, hier) = aufbau("Hier");
        let ordner = crate::ki::ordner::Kiordner::neu(&hier).unwrap();
        let platz = |id: &str| ordner.entscheidungen(&crate::kennung::Kennung::parse("bereich000001").unwrap()).join(format!("{id}.json"));
        let lege = |id: &str, text: &str, tag: u32| {
            let e = serde_json::json!({ "format": 1, "id": id, "thema": "Tore", "entscheidung": text, "status": "gilt", "erstellt": "2026-12-01T00:00:00Z", "geaendert": format!("2026-12-{tag:02}T00:00:00Z") });
            ordner.schreibe(&platz(id), &e).unwrap();
        };
        lege("entscheid0001", "alt", 1);
        lege("entscheid0002", "heil", 1);
        lege("entscheid0003", "im Export neuer", 9);
        let archiv = export_von(&hier, &tmp.path().join("Exporte"));
        lege("entscheid0001", "hier neuer", 5);
        fs::write(platz("entscheid0002"), "{").unwrap();
        lege("entscheid0003", "hier älter", 5);
        lege("entscheid0004", "kam später", 5);
        let akte = ordner.auftraege(&crate::kennung::Kennung::parse("bereich000001").unwrap()).join("aktea00000001.json");
        ordner.schreibe_bytes(&akte, b"{}").unwrap();

        ein(&hier, &archiv, &tmp.path().join("Sicherungen")).unwrap();
        let texte: Vec<String> = (1..=4).map(|i| crate::ki::ordner::lies::<crate::ki::entscheidungen::Entscheidung>(&platz(&format!("entscheid000{i}"))).unwrap().entscheidung).collect();
        assert_eq!(texte, ["hier neuer", "heil", "im Export neuer", "kam später"]);
        assert!(akte.is_file(), "auch ein Bericht, den die Datei nicht kennt");
    }

    #[test]
    fn sicherung_bringt_ihre_medien_aus_dem_ordner_daneben_mit() {
        let (tmp, alt) = aufbau("Alt");
        let basis = tmp.path().join("Sicherungen");
        let lauf = alt.sichere(&basis, Anlass::Hand, &Sicherungseinstellung::default()).unwrap();
        let fach = alt.sicherungsfach(&basis).unwrap();
        let archiv = fach.join(lauf.neu.unwrap().datei);
        let neu = Datenordner::neu(tmp.path().join("Neu"));

        let vorschau = neu.einspielvorschau(&archiv).unwrap();
        assert_eq!((vorschau.art, vorschau.medien, vorschau.medien_fehlen), (Art::Sicherung, 1, 0));
        let ergebnis = ein(&neu, &archiv, &tmp.path().join("Andere")).unwrap();
        assert_eq!((ergebnis.medien, ergebnis.medien_fehlen), (1, 0));
        assert_eq!(fs::read(neu.wurzel.join("Welt/medien/film.mp4")).unwrap(), vec![9u8; 700_000]);
        assert!(!neu.wurzel.join(sicherung::BELEG).exists(), "der Beleg gehört nicht in den Datenordner");

        // Wer nur die .zip-Datei mitnimmt, bekommt die Texte und erfährt, was fehlt.
        let allein = tmp.path().join("Stick").join("sicherung.zip");
        fs::create_dir_all(allein.parent().unwrap()).unwrap();
        fs::copy(&archiv, &allein).unwrap();
        let drittes = Datenordner::neu(tmp.path().join("Drittes"));
        assert_eq!(drittes.einspielvorschau(&allein).unwrap().medien_fehlen, 1);
        let ergebnis = ein(&drittes, &allein, &tmp.path().join("Andere")).unwrap();
        assert_eq!((ergebnis.medien, ergebnis.medien_fehlen), (0, 1));
        assert!(drittes.wurzel.join("Welt/artikel/Kaiser.md").is_file());
    }

    #[test]
    fn verschluesselter_export_bringt_seinen_schutz_mit() {
        let (tmp, alt) = aufbau("Alt");
        let (anmeldung, _) = alt.richte_schutz_ein_mit("Rabe mit Krone 1252", krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        alt.schliesse_auf(&anmeldung);
        alt.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        let archiv = export_von(&alt, &tmp.path().join("Exporte"));
        alt.schliesse_ab();

        let neu = Datenordner::neu(tmp.path().join("Neu"));
        let vorschau = neu.einspielvorschau(&archiv).unwrap();
        assert!(vorschau.verschluesselt && vorschau.bringt_schutz && !vorschau.fremder_schutz);
        let ergebnis = ein(&neu, &archiv, &tmp.path().join("Sicherungen")).unwrap();
        assert!(ergebnis.gesperrt, "danach gilt das Passwort der Datei");
        assert!(neu.ist_geschuetzt());
        let artikel = neu.wurzel.join("Welt/artikel/Kaiser.md");
        assert!(krypto::datei_ist_verschluesselt(&artikel), "ohne Anmeldung bleibt alles verschlossen");
        assert_eq!(fs::read(&artikel).unwrap(), fs::read(alt.wurzel.join("Welt/artikel/Kaiser.md")).unwrap(), "Byte für Byte wie am alten Ort");
    }

    #[test]
    fn fremder_schutz_wird_abgelehnt_und_eigener_bleibt() {
        let (tmp, alt) = aufbau("Alt");
        let (anmeldung, _) = alt.richte_schutz_ein_mit("Rabe mit Krone 1252", krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        alt.schliesse_auf(&anmeldung);
        alt.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        let verschluesselt = export_von(&alt, &tmp.path().join("Exporte"));
        let offen = alt.exportiere_als(crate::export::Form::Klartext, &tmp.path().join("Offen"), &[], &nie(), &mut |_, _| {}).unwrap().datei;
        alt.schliesse_ab();

        let (_tmp2, hier) = aufbau("Hier");
        let (hiesige, _) = hier.richte_schutz_ein_mit("Ganz anderes Passwort", krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        hier.schliesse_auf(&hiesige);
        hier.setze_verschluesselung(&hiesige, true, &mut |_, _| {}).unwrap();
        let basis = tmp.path().join("Sicherungen");
        let schutz_vorher = fs::read(hier.wurzel.join(schutz::DATEI)).unwrap();

        assert!(hier.einspielvorschau(&verschluesselt).unwrap().fremder_schutz);
        assert!(matches!(ein(&hier, &verschluesselt, &basis), Err(Fehler::FremderSchutzDatei)));
        assert!(!basis.exists(), "abgelehnt heißt: nichts angefasst");

        // Ein offener Export geht hinein und wird hier gleich verschlüsselt.
        let vorschau = hier.einspielvorschau(&offen).unwrap();
        assert!(!vorschau.fremder_schutz && !vorschau.bringt_schutz);
        let ergebnis = ein(&hier, &offen, &basis).unwrap();
        assert!(!ergebnis.gesperrt);
        assert_eq!(fs::read(hier.wurzel.join(schutz::DATEI)).unwrap(), schutz_vorher, "das Passwort von hier bleibt gültig");
        let artikel = hier.wurzel.join("Welt/artikel/Kaiser.md");
        assert!(krypto::datei_ist_verschluesselt(&artikel));
        assert!(krypto::datei_ist_verschluesselt(&hier.wurzel.join("Welt/medien/film.mp4")));
        assert_eq!(crate::ablage::lies_text(&artikel).unwrap(), "Der Kaiser. ".repeat(5000));
        hier.schliesse_ab();
    }

    #[test]
    fn fremde_und_kaputte_dateien_aendern_nichts() {
        let (tmp, hier) = aufbau("Hier");
        let basis = tmp.path().join("Sicherungen");
        let irgendwas = tmp.path().join("urlaub.zip");
        archiv::packe(&irgendwas, &[], &[("bild.txt", b"kein Kaiserreich")]).unwrap();
        assert!(matches!(hier.einspielvorschau(&irgendwas), Err(Fehler::KeinEinspielbares)));
        assert!(matches!(ein(&hier, &irgendwas, &basis), Err(Fehler::KeinEinspielbares)));

        let kein_zip = tmp.path().join("text.zip");
        fs::write(&kein_zip, "das ist kein Archiv").unwrap();
        assert!(matches!(hier.einspielvorschau(&kein_zip), Err(Fehler::Archiv { .. })));

        let zu_neu = tmp.path().join("zukunft.zip");
        archiv::packe(&zu_neu, &[], &[(ERKENNUNG, b"formatversion = 99\nid = \"abc\"")]).unwrap();
        assert!(matches!(hier.einspielvorschau(&zu_neu), Err(Fehler::FormatZuNeu { .. })));

        // Abbrechen während der Prüfung lässt alles, wie es war.
        let (tmp2, alt) = aufbau("Alt");
        let archiv = export_von(&alt, &tmp2.path().join("Exporte"));
        let abbruch = AtomicBool::new(false);
        let ergebnis = hier.spiele_ein(&archiv, &basis, &Sicherungseinstellung::default(), &abbruch, &mut |_, fertig, _| {
            if fertig > 0 {
                abbruch.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        });
        assert!(matches!(ergebnis, Err(Fehler::Abgebrochen)));
        assert_ne!(hier.kennung(), alt.kennung());
        assert!(!basis.exists(), "vor dem Ende der Prüfung wird nicht einmal gesichert");
    }

    #[test]
    fn eintraege_die_hinaus_zeigen_werden_uebergangen() {
        let tmp = tempfile::tempdir().unwrap();
        let boese = tmp.path().join("boese.zip");
        archiv::packe(&boese, &[], &[(ERKENNUNG, b"formatversion = 1\nid = \"abc\""), ("../draussen.txt", b"x"), (".app/fenster.toml", b"x"), ("Welt/a.md", b"gut")]).unwrap();
        let hier = Datenordner::neu(tmp.path().join("Daten").join("Hier"));
        let ergebnis = ein(&hier, &boese, &tmp.path().join("Sicherungen")).unwrap();
        assert_eq!(ergebnis.dateien, 2);
        assert!(!tmp.path().join("Daten").join("draussen.txt").exists());
        assert!(!hier.wurzel.join(".app").exists());
        assert_eq!(fs::read_to_string(hier.wurzel.join("Welt/a.md")).unwrap(), "gut");
    }

    // ---------- Fehlerblock A1 ----------

    fn unterschiede(a: &std::collections::BTreeMap<String, Vec<u8>>, b: &std::collections::BTreeMap<String, Vec<u8>>) -> Vec<String> {
        let mut aus: Vec<String> = a.keys().chain(b.keys()).filter(|k| a.get(*k) != b.get(*k)).cloned().collect();
        aus.dedup();
        aus
    }

    fn schnappschuss(daten: &Datenordner) -> std::collections::BTreeMap<String, Vec<u8>> {
        archiv::sammle(&daten.wurzel, &|rel| rel == ".app" || rel.starts_with(".app/"))
            .unwrap()
            .into_iter()
            .map(|d| (d.rel.clone(), fs::read(&d.pfad).unwrap()))
            .collect()
    }

    /// B-12: Auch ein Ordner ohne Erkennungsdatei wird vorher gesichert, wenn etwas darin liegt.
    #[test]
    fn inhalt_ohne_erkennungsdatei_wird_vorher_gesichert() {
        let (tmp, alt) = aufbau("Alt");
        let archiv = export_von(&alt, &tmp.path().join("Exporte"));
        let hier = Datenordner::neu(tmp.path().join("Hier"));
        fs::create_dir_all(hier.wurzel.join("Von Hand")).unwrap();
        fs::write(hier.wurzel.join("Von Hand/notiz.md"), "wichtig").unwrap();
        assert!(hier.kennung().is_none());
        let ergebnis = ein(&hier, &archiv, &tmp.path().join("Sicherungen")).unwrap();
        assert!(ergebnis.vorher.is_some(), "was hier lag, steckt in einer Sicherung");
    }

    /// B-16: Ändert sich die Datei zwischen Vorschau und Bestätigung, wird nichts eingespielt.
    #[test]
    fn eine_geaenderte_datei_wird_nicht_eingespielt() {
        let (tmp, alt) = aufbau("Alt");
        let archiv = export_von(&alt, &tmp.path().join("Exporte"));
        let (_tmp2, hier) = aufbau("Hier");
        let vorschau = hier.einspielvorschau(&archiv).unwrap();
        // Jemand legt eine andere Datei unter denselben Namen.
        fs::write(alt.wurzel.join("Welt/artikel/Kaiser.md"), "ganz anders").unwrap();
        let anderes = export_von(&alt, &tmp.path().join("Andere"));
        fs::copy(&anderes, &archiv).unwrap();
        let vorher = schnappschuss(&hier);
        let basis = tmp.path().join("Sicherungen");
        let ergebnis = hier.spiele_ein_wie(&archiv, Some(&vorschau.fingerabdruck), &basis, &Sicherungseinstellung::default(), &nie(), &mut |_, _, _| {});
        assert!(matches!(ergebnis, Err(Fehler::EinspielDateiGeaendert)));
        assert_eq!(schnappschuss(&hier), vorher);
        assert!(!basis.exists());
    }

    /// Abnahme: Ein voller Datenträger beim Einspielen lässt den vorigen Stand ganz stehen.
    #[test]
    fn voller_datentraeger_beim_einspielen_laesst_alles_wie_es_war() {
        let (tmp, alt) = aufbau("Alt");
        fs::write(alt.wurzel.join("Welt/artikel/Zweiter.md"), "zwei").unwrap();
        let archiv = export_von(&alt, &tmp.path().join("Exporte"));
        let (_tmp2, hier) = aufbau("Hier");
        fs::write(hier.wurzel.join("Welt/artikel/Nur hier.md"), "nur hier").unwrap();
        let vorher = schnappschuss(&hier);
        let basis = tmp.path().join("Sicherungen");
        let mut gescheitert = 0;
        for n in 0.. {
            crate::ablage::scheitere_nach(Some(n));
            let ergebnis = ein(&hier, &archiv, &basis);
            crate::ablage::scheitere_nach(None);
            match ergebnis {
                Err(_) => {
                    gescheitert += 1;
                    assert_eq!(unterschiede(&vorher, &schnappschuss(&hier)), Vec::<String>::new(), "nach {n} Schreibvorgängen voll: nichts darf sich ändern");
                }
                Ok(_) => break,
            }
            assert!(n < 500);
        }
        assert!(gescheitert > 3);
        assert!(!hier.wurzel.join("Welt/artikel/Nur hier.md").exists());
        assert_eq!(fs::read_to_string(hier.wurzel.join("Welt/artikel/Zweiter.md")).unwrap(), "zwei");
    }

    /// B-14: Bilder aus einer offenen Sicherung landen in einer verschlüsselten Welt nie offen.
    #[test]
    fn bilder_einer_sicherung_werden_hier_verschluesselt() {
        let (tmp, alt) = aufbau("Alt");
        let basis = tmp.path().join("Sicherungen");
        let lauf = alt.sichere(&basis, Anlass::Hand, &Sicherungseinstellung::default()).unwrap();
        let archiv = alt.sicherungsfach(&basis).unwrap().join(lauf.neu.unwrap().datei);

        let (_tmp2, hier) = aufbau("Hier");
        let (anmeldung, _) = hier.richte_schutz_ein_mit("Ganz anderes Passwort", krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        hier.schliesse_auf(&anmeldung);
        hier.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        let ergebnis = ein(&hier, &archiv, &tmp.path().join("Andere")).unwrap();
        assert_eq!(ergebnis.medien, 1);
        let film = hier.wurzel.join("Welt/medien/film.mp4");
        assert!(krypto::datei_ist_verschluesselt(&film), "das Bild liegt nicht offen");
        assert_eq!(crate::ablage::lies_bytes(&film).unwrap(), vec![9u8; 700_000]);
        hier.schliesse_ab();
    }

    /// B-13: Eine verschlüsselte Sicherung bleibt lesbar, auch wenn die
    /// Verschlüsselung inzwischen aus und der Schutz entfernt ist.
    #[test]
    fn verschluesselte_sicherung_nach_dem_abschalten() {
        let (tmp, daten) = aufbau("Daten");
        let passwort = "Rabe mit Krone 1252";
        let (anmeldung, _) = daten.richte_schutz_ein_mit(passwort, krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        daten.schliesse_auf(&anmeldung);
        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        let basis = tmp.path().join("Sicherungen");
        let alt = daten.sichere(&basis, Anlass::Hand, &Sicherungseinstellung::default()).unwrap().neu.unwrap();
        daten.setze_verschluesselung(&anmeldung, false, &mut |_, _| {}).unwrap();
        let artikel = daten.wurzel.join("Welt/artikel/Kaiser.md");
        fs::write(&artikel, "verdorben").unwrap();

        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &Sicherungseinstellung::default()).unwrap();
        assert!(!krypto::datei_ist_verschluesselt(&artikel), "ohne Verschlüsselung kommt alles offen zurück");
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "Der Kaiser. ".repeat(5000));
        assert!(!krypto::datei_ist_verschluesselt(&daten.wurzel.join("Welt/medien/film.mp4")));

        daten.entferne_schutz(passwort).unwrap();
        daten.schliesse_ab();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "Der Kaiser. ".repeat(5000), "auch ohne Schutz bleibt alles lesbar");
    }

}
