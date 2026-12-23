//! Speicherplätze je Arbeitsbereich.
//!
//! Jeder Arbeitsbereich hat fünf Plätze, auf denen sich sein jetziger Stand
//! ablegen lässt, etwa „vor dem großen Umbau“. Ein Platz enthält alle Texte
//! des Bereichs (Artikel, Angaben, Einstellungen) als Archiv im Ordner
//! `speicherplaetze` des Bereichs. Bilder, Musik und Videos gehören nicht
//! dazu; sie bleiben beim Laden einfach liegen. Auch der Papierkorb und die
//! Speicherplätze selbst bleiben beim Laden unberührt.
//!
//! Ist die Verschlüsselung an, liegen die Texte im Archiv so verschlüsselt
//! wie auf der Platte. Wird sie ausgeschaltet oder der Admin-Schutz entfernt,
//! packt die App die Archive offen neu ([`ist_platzarchiv`]).
//!
//! Vor dem Laden liest die App den ganzen Platz einmal. Lässt sich etwas
//! nicht lesen, ändert sie nichts. Erst dann tauscht sie alles in einem Zug.

#[cfg(test)]
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::archiv::{self, Datei};
use crate::artikel::kopf::jetzt;
use crate::dateiname::vereinheitliche;
use crate::datenordner::{ARBEITSBEREICH_DATEI, Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::krypto;
use crate::profile::{PLAETZE, Speicherplatz};
use crate::tausch::Tausch;

pub const ORDNER: &str = "speicherplaetze";
const BELEG: &str = "speicherplatz.toml";
const NAME_MAX: usize = 60;

/// Ob dieser Pfad das Archiv eines Speicherplatzes ist, auch in einem
/// Arbeitsbereich, der im Papierkorb liegt.
pub(crate) fn ist_platzarchiv(rel: &str) -> bool {
    let mut teile = rel.rsplit('/');
    let (name, ordner) = (teile.next().unwrap_or_default(), teile.next().unwrap_or_default());
    ordner == ORDNER && name.strip_prefix("platz-").and_then(|n| n.strip_suffix(".zip")).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Beleg {
    formatversion: u32,
    name: String,
    gespeichert: Timestamp,
}

impl Arbeitsbereich {
    fn platz_datei(&self, platz: u8) -> Ergebnis<PathBuf> {
        if !(1..=PLAETZE).contains(&platz) {
            return Err(Fehler::SpeicherplatzFehlt(platz));
        }
        Ok(self.ordner.join(ORDNER).join(format!("platz-{platz}.zip")))
    }

    /// Die Texte, die zu einem Stand gehören.
    fn texte(&self) -> Ergebnis<Vec<Datei>> {
        let aussen = |rel: &str| rel == ORDNER || rel == crate::papierkorb::ORDNER;
        Ok(archiv::sammle(&self.ordner, &aussen)?.into_iter().filter(Datei::ist_text).collect())
    }

    /// Der Beleg eines Platzes und, ob sich seine Texte noch öffnen lassen.
    /// Dafür genügt ein Blick auf die Angaben des Bereichs: Beim Ablegen
    /// waren alle Texte gleich verschlüsselt.
    fn lies_beleg(&self, platz: u8) -> Ergebnis<Option<(Beleg, Ergebnis<()>)>> {
        let datei = self.platz_datei(platz)?;
        if !datei.is_file() {
            return Ok(None);
        }
        let unlesbar = |grund: String| Fehler::Archiv { pfad: datei.clone(), grund };
        let [bytes, angaben] = archiv::lies_eintraege(&datei, [BELEG, ARBEITSBEREICH_DATEI])?;
        let bytes = bytes.ok_or_else(|| unlesbar("Der Beleg fehlt.".into()))?;
        let beleg: Beleg = toml::from_str(&String::from_utf8_lossy(&bytes)).map_err(|e| unlesbar(e.to_string()))?;
        format::pruefe_version(beleg.formatversion)?;
        let offen = angaben.map_or(Ok(()), |a| self.pruefe_schluessel(platz, &a));
        Ok(Some((beleg, offen)))
    }

    /// Ob der Schlüssel zu einem Text aus dem Archiv da ist. Fehlt er, ist
    /// die App gesperrt, oder der Text stammt aus der Zeit eines früheren Schutzes.
    fn pruefe_schluessel(&self, platz: u8, inhalt: &[u8]) -> Ergebnis<()> {
        let Some(id) = krypto::schluessel_von(inhalt) else { return Ok(()) };
        if krypto::schluessel_bekannt(inhalt) {
            return Ok(());
        }
        let hiesiger = self.ordner.parent().and_then(|w| Datenordner::neu(w).schluessel_kennung());
        Err(if hiesiger == Some(id) { Fehler::Gesperrt } else { Fehler::SpeicherplatzUnlesbar(platz) })
    }

    /// Liest einen Platz einmal ganz: Jede Datei muss heil sein und sich
    /// öffnen lassen. Ändert nichts. Liefert die Namen der Dateien und die
    /// Angaben des Bereichs von damals.
    fn lies_platz(&self, platz: u8) -> Ergebnis<(Vec<String>, Arbeitsbereich)> {
        let datei = self.platz_datei(platz)?;
        if self.lies_beleg(platz)?.is_none() {
            return Err(Fehler::SpeicherplatzFehlt(platz));
        }
        let (mut namen, mut bereich) = (Vec::new(), None);
        archiv::sieh_durch(&datei, &mut |name, inhalt| {
            self.pruefe_schluessel(platz, &inhalt)?;
            let klar = if krypto::ist_verschluesselt(&inhalt) { krypto::entschluessle(&inhalt, &datei)? } else { inhalt };
            if name == ARBEITSBEREICH_DATEI {
                let text = String::from_utf8(klar).map_err(|_| Fehler::KeinUtf8(datei.clone()))?;
                bereich = Some(Arbeitsbereich::aus_text(&self.ordner, text.trim_start_matches('\u{feff}'))?);
            }
            namen.push(name.to_string());
            Ok(())
        })?;
        let bereich = bereich.ok_or_else(|| Fehler::Archiv { pfad: datei, grund: "Die Angaben des Arbeitsbereichs fehlen.".into() })?;
        Ok((namen, bereich))
    }

    /// Prüft vor dem Laden, ob sich alles auf diesem Platz lesen lässt.
    pub fn pruefe_platz(&self, platz: u8) -> Ergebnis<()> {
        self.lies_platz(platz).map(|_| ())
    }

    /// Alle fünf Speicherplätze dieses Bereichs, belegt oder leer.
    pub fn speicherplaetze(&self) -> Vec<Speicherplatz> {
        (1..=PLAETZE)
            .map(|platz| match self.lies_beleg(platz) {
                Ok(Some((b, offen))) => Speicherplatz { platz, name: Some(b.name), gespeichert: Some(b.gespeichert), problem: offen.err().map(|f| f.to_string()) },
                Ok(None) => Speicherplatz { platz, name: None, gespeichert: None, problem: None },
                Err(fehler) => Speicherplatz { platz, name: None, gespeichert: None, problem: Some(fehler.to_string()) },
            })
            .collect()
    }

    /// Legt den jetzigen Stand auf einem Platz ab. Was dort lag, wird ersetzt.
    pub fn speichere_auf_platz(&self, platz: u8, name: &str) -> Ergebnis<()> {
        let datei = self.platz_datei(platz)?;
        let name: String = vereinheitliche(&name.split_whitespace().collect::<Vec<_>>().join(" ")).chars().take(NAME_MAX).collect();
        let beleg = Beleg {
            formatversion: FORMATVERSION,
            name: if name.is_empty() { format!("Speicherplatz {platz}") } else { name },
            gespeichert: jetzt(),
        };
        let text = toml::to_string(&beleg).expect("Ein Beleg ist immer schreibbar");
        archiv::packe(&datei, &self.texte()?, &[(BELEG, text.as_bytes())])?;
        archiv::pruefe(&datei).map(|_| ())
    }

    /// Macht den Stand eines Platzes zum geltenden. Name und Ordner des
    /// Bereichs bleiben, wie sie jetzt sind. Lässt sich etwas auf dem Platz
    /// nicht lesen oder scheitert ein Schritt, bleibt der Bereich, wie er war.
    pub fn lade_von_platz(&self, platz: u8) -> Ergebnis<Arbeitsbereich> {
        let datei = self.platz_datei(platz)?;
        let (enthalten, mut geladen) = self.lies_platz(platz)?;
        geladen.angaben.name = self.angaben.name.clone();
        geladen.angaben.id = self.angaben.id.clone();

        let wurzel = self.ordner.parent().unwrap_or(Path::new("."));
        let name = self.ordnername();
        let tausch = Tausch::beginne(wurzel)?;
        let neu = tausch.platz(&name);
        archiv::entpacke_strom_nach(&datei, &self.ordner, &neu, &|n| n != BELEG && n != ARBEITSBEREICH_DATEI, &mut |_| {})?;
        ablage::uebertrage(&mut geladen.als_text().as_bytes(), &neu.join(ARBEITSBEREICH_DATEI), &self.ordner.join(ARBEITSBEREICH_DATEI))?;
        let entfernen: Vec<String> = self.texte()?.into_iter().filter(|d| !enthalten.contains(&d.rel)).map(|d| format!("{name}/{}", d.rel)).collect();
        tausch.vollziehe(&entfernen)?;
        Arbeitsbereich::lies(&self.ordner)
    }

    pub fn leere_platz(&self, platz: u8) -> Ergebnis<()> {
        let datei = self.platz_datei(platz)?;
        match crate::ablage::entferne(&datei) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Fehler::datei(&datei)(e)),
            _ => Ok(()),
        }
    }
}

/// Die Speicherplätze eines Arbeitsbereichs für die Übersicht „Gesichertes“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bereichsplaetze {
    pub id: String,
    pub name: String,
    pub plaetze: Vec<Speicherplatz>,
}

impl Datenordner {
    /// Die Speicherplätze aller Arbeitsbereiche.
    pub fn bereichsplaetze(&self) -> Ergebnis<Vec<Bereichsplaetze>> {
        Ok(self
            .arbeitsbereiche()?
            .into_iter()
            .filter_map(|e| e.ergebnis.ok())
            .map(|b| Bereichsplaetze { id: b.angaben.id.to_string(), name: b.angaben.name.clone(), plaetze: b.speicherplaetze() })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::Art;

    #[test]
    fn stand_ablegen_und_zurueckholen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let id = welt.angaben.id.to_string();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        let bild = welt.ordner.join("medien").join("Karte.png");
        fs::write(&artikel, "vor dem Umbau").unwrap();
        fs::write(&bild, b"karte").unwrap();
        assert!(welt.speicherplaetze().iter().all(|p| p.name.is_none() && p.problem.is_none()));

        welt.speichere_auf_platz(2, "  Vor dem   Umbau ").unwrap();
        welt.speichere_auf_platz(1, "").unwrap();
        let plaetze = daten.bereichsplaetze().unwrap();
        assert_eq!(plaetze[0].plaetze[1].name.as_deref(), Some("Vor dem Umbau"));
        assert_eq!(plaetze[0].plaetze[0].name.as_deref(), Some("Speicherplatz 1"));

        // Der Umbau: Texte ändern sich, der Bereich bekommt einen neuen Namen.
        fs::write(&artikel, "nach dem Umbau").unwrap();
        fs::write(welt.artikel_ordner().join("Neu.md"), "x").unwrap();
        let mut e = welt.angaben.einstellungen.clone();
        e.menue_hintergruende = false;
        let umbenannt = daten.aendere_arbeitsbereich(&id, "Neue Welt", Art::Kampagne, e).unwrap().bereich;
        fs::create_dir_all(daten.menue_ordner()).unwrap();
        fs::write(daten.menue_ordner().join("x.png"), b"x").unwrap();
        daten.loesche_menue_hintergrund(&daten.menue_ordner().join("x.png")).unwrap();

        let geladen = umbenannt.lade_von_platz(2).unwrap();
        assert_eq!(geladen.angaben.name, "Neue Welt", "der Name bleibt, damit er zum Ordner passt");
        assert_eq!((geladen.angaben.art, geladen.angaben.einstellungen.menue_hintergruende), (Art::Welt, true));
        assert_eq!(fs::read_to_string(umbenannt.artikel_ordner().join("Kaiser.md")).unwrap(), "vor dem Umbau");
        assert!(!umbenannt.artikel_ordner().join("Neu.md").exists());
        assert!(umbenannt.ordner.join("medien").join("Karte.png").is_file(), "Bilder bleiben liegen");
        assert_eq!(daten.papierkorb().unwrap().len(), 1, "der Papierkorb bleibt unberührt");
        assert_eq!(umbenannt.speicherplaetze()[0].name.as_deref(), Some("Speicherplatz 1"), "die anderen Plätze bleiben");
        assert_eq!(daten.arbeitsbereich(&id).unwrap().angaben.name, "Neue Welt");
    }

    #[test]
    fn leeren_und_grenzen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        welt.speichere_auf_platz(5, "Fünf").unwrap();
        welt.leere_platz(5).unwrap();
        welt.leere_platz(5).unwrap();
        assert!(matches!(welt.lade_von_platz(5), Err(Fehler::SpeicherplatzFehlt(5))));
        for falsch in [0, 6] {
            assert!(matches!(welt.speichere_auf_platz(falsch, "x"), Err(Fehler::SpeicherplatzFehlt(_))));
        }
        fs::write(welt.ordner.join(ORDNER).join("platz-3.zip"), b"kein zip").unwrap();
        assert!(welt.speicherplaetze()[2].problem.is_some());
        assert!(matches!(welt.lade_von_platz(3), Err(Fehler::Archiv { .. })));
        assert!(welt.artikel_ordner().is_dir());
    }

    const PASSWORT: &str = "Rabe mit Krone 1252";

    fn schuetze(daten: &Datenordner) -> crate::schutz::Anmeldung {
        let (a, _) = daten.richte_schutz_ein_mit(PASSWORT, krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        daten.schliesse_auf(&a);
        daten.setze_verschluesselung(&a, true, &mut |_, _| {}).unwrap();
        a
    }

    /// Alles, was im Bereich liegt, mit seinem Inhalt.
    fn schnappschuss(welt: &Arbeitsbereich) -> Vec<(String, Vec<u8>)> {
        archiv::sammle(&welt.ordner, &|_| false).unwrap().into_iter().map(|d| (d.rel, fs::read(&d.pfad).unwrap())).collect()
    }

    fn verschluesselte(archiv: &Path) -> usize {
        let mut n = 0;
        archiv::sieh_durch(archiv, &mut |_, inhalt| {
            n += usize::from(krypto::ist_verschluesselt(&inhalt));
            Ok(())
        })
        .unwrap();
        n
    }

    /// Ein Bereich mit zwei Plätzen aus der verschlüsselten Zeit, dazu einer im Papierkorb.
    fn welt_mit_plaetzen(tmp: &Path) -> (Datenordner, Arbeitsbereich, crate::schutz::Anmeldung) {
        let daten = Datenordner::neu(tmp.join("Daten"));
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let a = schuetze(&daten);
        for i in 0..20 {
            ablage::schreibe_atomar(&welt.artikel_ordner().join(format!("{i}.md")), format!("damals {i}").as_bytes()).unwrap();
        }
        welt.speichere_auf_platz(1, "Damals").unwrap();
        welt.speichere_auf_platz(4, "Auch damals").unwrap();
        for i in 0..20 {
            ablage::schreibe_atomar(&welt.artikel_ordner().join(format!("{i}.md")), format!("heute {i}").as_bytes()).unwrap();
        }
        let weg = daten.wurzel.join("papierkorb/abc/inhalt/Alte Welt").join(ORDNER);
        fs::create_dir_all(&weg).unwrap();
        fs::copy(welt.platz_datei(1).unwrap(), weg.join("platz-1.zip")).unwrap();
        (daten, welt, a)
    }

    #[test]
    fn platz_aus_der_verschluesselten_zeit_laedt_nach_dem_entfernen_des_schutzes() {
        let tmp = tempfile::tempdir().unwrap();
        let (daten, welt, a) = welt_mit_plaetzen(tmp.path());
        // Verschlüsselt lädt er auch, und nichts davon liegt danach offen da.
        let geladen = welt.lade_von_platz(1).unwrap();
        assert!(schnappschuss(&geladen).iter().all(|(_, inhalt)| krypto::ist_verschluesselt(inhalt)));
        assert_eq!(ablage::lies_text(&welt.artikel_ordner().join("3.md")).unwrap(), "damals 3");
        ablage::schreibe_atomar(&welt.artikel_ordner().join("3.md"), b"heute 3").unwrap();

        // Eine halbe Fassung von einem Abbruch verschwindet beim Umstellen.
        let halb = welt.ordner.join(ORDNER).join(".platz-1.zip.abc.tmp");
        fs::write(&halb, b"halb").unwrap();
        daten.setze_verschluesselung(&a, false, &mut |_, _| {}).unwrap();
        assert!(!halb.exists());
        for zip in [welt.platz_datei(1).unwrap(), welt.platz_datei(4).unwrap(), daten.wurzel.join("papierkorb/abc/inhalt/Alte Welt/speicherplaetze/platz-1.zip")] {
            assert_eq!(verschluesselte(&zip), 0, "{}", zip.display());
        }
        daten.entferne_schutz(PASSWORT).unwrap();

        assert!(welt.speicherplaetze().iter().all(|p| p.problem.is_none()));
        for platz in [1, 4] {
            ablage::schreibe_atomar(&welt.artikel_ordner().join("3.md"), b"heute 3").unwrap();
            welt.lade_von_platz(platz).unwrap();
            for i in 0..20 {
                assert_eq!(fs::read_to_string(welt.artikel_ordner().join(format!("{i}.md"))).unwrap(), format!("damals {i}"));
            }
        }
        assert!(!daten.wurzel.join(".app").exists());
    }

    /// Plätze, die eine frühere Version beim Ausschalten verschlüsselt ließ,
    /// öffnet spätestens das Entfernen des Schutzes.
    #[test]
    fn entfernen_des_schutzes_oeffnet_liegen_gebliebene_plaetze() {
        let tmp = tempfile::tempdir().unwrap();
        let (daten, welt, a) = welt_mit_plaetzen(tmp.path());
        let zip = welt.platz_datei(1).unwrap();
        let innen = tmp.path().join("innen.zip");
        ablage::uebernimm(&zip, &innen, ablage::Zustand::Offen).unwrap();
        daten.setze_verschluesselung(&a, false, &mut |_, _| {}).unwrap();
        fs::copy(&innen, &zip).unwrap();
        assert!(verschluesselte(&zip) > 20);
        // Schon jetzt lädt er, und alles landet offen auf der Platte.
        welt.lade_von_platz(1).unwrap();
        assert_eq!(fs::read_to_string(welt.artikel_ordner().join("0.md")).unwrap(), "damals 0");

        // Scheitert das Neupacken, bleiben Platz und Schutz, wie sie waren.
        let vorher = fs::read(&zip).unwrap();
        ablage::scheitere_nach(Some(0));
        assert!(daten.entferne_schutz(PASSWORT).is_err());
        ablage::scheitere_nach(None);
        assert_eq!(fs::read(&zip).unwrap(), vorher);
        assert_eq!(fs::read_dir(zip.parent().unwrap()).unwrap().count(), 2, "keine Hilfsdatei bleibt zurück");
        assert!(daten.ist_geschuetzt());

        daten.entferne_schutz(PASSWORT).unwrap();
        assert_eq!(verschluesselte(&zip), 0);
        welt.lade_von_platz(1).unwrap();
    }

    #[test]
    fn unlesbarer_platz_sagt_es_und_aendert_nichts() {
        let tmp = tempfile::tempdir().unwrap();
        let (daten, welt, a) = welt_mit_plaetzen(tmp.path());
        let zip = welt.platz_datei(1).unwrap();
        let innen = tmp.path().join("innen.zip");
        ablage::uebernimm(&zip, &innen, ablage::Zustand::Offen).unwrap();
        daten.setze_verschluesselung(&a, false, &mut |_, _| {}).unwrap();
        daten.entferne_schutz(PASSWORT).unwrap();
        // So sieht ein Platz aus, der früher unlesbar wurde.
        fs::copy(&innen, &zip).unwrap();

        let vorher = schnappschuss(&welt);
        let platz = &welt.speicherplaetze()[0];
        assert_eq!(platz.name.as_deref(), Some("Damals"));
        assert!(platz.problem.as_ref().unwrap().contains("früheren Admin-Schutz"));
        assert!(matches!(welt.pruefe_platz(1), Err(Fehler::SpeicherplatzUnlesbar(1))));
        assert!(matches!(welt.lade_von_platz(1), Err(Fehler::SpeicherplatzUnlesbar(1))));
        assert_eq!(schnappschuss(&welt), vorher);

        // Ein neuer Schutz macht ihn nicht lesbar, und er hält nichts auf.
        let neu = schuetze(&daten);
        assert!(welt.speicherplaetze()[0].problem.is_some());
        daten.setze_verschluesselung(&neu, false, &mut |_, _| {}).unwrap();
        daten.entferne_schutz(PASSWORT).unwrap();
        assert_eq!(schnappschuss(&welt), vorher, "auch der unlesbare Platz ist unverändert");
        assert!(welt.speicherplaetze()[3].problem.is_none());
    }

    /// Ist nur eine einzige Datei unlesbar, geschieht ebenfalls nichts.
    #[test]
    fn eine_kaputte_datei_im_platz_haelt_das_laden_vor_der_ersten_aenderung_an() {
        let tmp = tempfile::tempdir().unwrap();
        let (_daten, welt, _a) = welt_mit_plaetzen(tmp.path());
        let zip = welt.platz_datei(2).unwrap();
        let fremd = krypto::verschluessle(&krypto::Schluessel::neu(), krypto::zufall(), b"fremd");
        let beleg = b"formatversion = 1\nname = \"x\"\ngespeichert = \"2026-12-14T10:00:00Z\"";
        let angaben = welt.als_text();
        let vorher = schnappschuss(&welt).len();
        archiv::packe(&zip, &[], &[(BELEG, beleg), (ARBEITSBEREICH_DATEI, angaben.as_bytes()), ("artikel/a.md", b"gut"), ("artikel/b.md", &fremd)]).unwrap();
        assert!(matches!(welt.lade_von_platz(2), Err(Fehler::SpeicherplatzUnlesbar(2))));
        archiv::packe(&zip, &[], &[(BELEG, beleg), ("artikel/a.md", b"gut")]).unwrap();
        assert!(matches!(welt.lade_von_platz(2), Err(Fehler::Archiv { .. })), "ohne Angaben ist es kein Bereich");
        archiv::packe(&zip, &[], &[(BELEG, beleg), (ARBEITSBEREICH_DATEI, b"kein toml ["), ("artikel/a.md", b"gut")]).unwrap();
        assert!(matches!(welt.lade_von_platz(2), Err(Fehler::EinstellungUnlesbar { .. })));
        assert_eq!(schnappschuss(&welt).len(), vorher + 1);
        assert_eq!(ablage::lies_text(&welt.artikel_ordner().join("5.md")).unwrap(), "heute 5");
    }

    #[test]
    fn voller_datentraeger_beim_laden_laesst_den_bereich_wie_er_war() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        fs::write(welt.artikel_ordner().join("a.md"), "damals a").unwrap();
        fs::write(welt.artikel_ordner().join("b.md"), "damals b").unwrap();
        welt.speichere_auf_platz(1, "").unwrap();
        fs::write(welt.artikel_ordner().join("a.md"), "heute a").unwrap();
        fs::remove_file(welt.artikel_ordner().join("b.md")).unwrap();
        fs::write(welt.artikel_ordner().join("c.md"), "heute c").unwrap();
        let vorher = schnappschuss(&welt);
        let mut gescheitert = 0;
        for n in 0..100 {
            ablage::scheitere_nach(Some(n));
            let ergebnis = welt.lade_von_platz(1);
            ablage::scheitere_nach(None);
            if ergebnis.is_ok() {
                break;
            }
            gescheitert += 1;
            assert_eq!(schnappschuss(&welt), vorher, "nach {n} Schritten");
        }
        assert!((3..100).contains(&gescheitert));
        assert_eq!(fs::read_to_string(welt.artikel_ordner().join("b.md")).unwrap(), "damals b");
        assert!(!welt.artikel_ordner().join("c.md").exists());
    }

    #[test]
    fn erkennt_die_archive_der_plaetze() {
        for ja in ["Welt/speicherplaetze/platz-1.zip", "papierkorb/x/inhalt/Welt/speicherplaetze/platz-5.zip"] {
            assert!(ist_platzarchiv(ja), "{ja}");
        }
        for nein in ["Welt/speicherplaetze/bild.zip", "Welt/medien/platz-1.zip", "platz-1.zip", "Welt/speicherplaetze/platz-1.zip/x", "speicherplaetze/platz-.zip"] {
            assert!(!ist_platzarchiv(nein), "{nein}");
        }
    }
}
