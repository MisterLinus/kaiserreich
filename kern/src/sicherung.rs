//! Sicherungen des Datenordners in einen zweiten Ordner.
//!
//! ```text
//! <Sicherungsordner>/
//!   daten-<Kennung des Datenordners>/
//!     sicherung-20261214-150322-start.zip   alle Texte samt Beleg
//!     medien/…                              Bilder, Musik und Videos
//! ```
//!
//! Texte (Einstellungen, Artikel und Ähnliches) wandern bei jeder Sicherung
//! vollständig in ein Archiv. Bilder, Musik und Videos sind groß und ändern
//! sich selten: Von ihnen liegt eine Kopie im Ordner `medien`, und nur neue
//! oder geänderte werden nachgetragen. Dort wird nie etwas gelöscht.
//!
//! Jedes Archiv wird nach dem Schreiben einmal ganz gelesen und geprüft.
//! Es bleiben die neuesten Sicherungen, ältere räumt die App weg. Hat sich
//! seit der letzten Sicherung nichts geändert, entsteht beim Start und beim
//! Schließen keine neue.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use crate::archiv::{self, Datei};
use crate::artikel::kopf::jetzt;
use crate::dateiname::freier_pfad;
use crate::datenordner::{Datenordner, Datenort, Ortsart, Umgebung};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};

pub const STANDARD_ORDNER: &str = "Kaiserreich-Sicherungen";
const BELEG: &str = "sicherung.toml";
const MEDIEN: &str = "medien";
const VORSATZ: &str = "sicherung-";
/// Ändert sich bei jedem Lauf und sagt nichts über die Daten aus.
const FLUECHTIG: &[&str] = &["sitzung.toml"];

pub const BEHALTEN_MIN: u32 = 5;
pub const BEHALTEN_MAX: u32 = 200;

fn wahr() -> bool {
    true
}
fn standard_behalten() -> u32 {
    30
}

/// Abschnitt `[sicherung]` der Einstellungen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sicherungseinstellung {
    #[serde(default = "wahr")]
    pub beim_start: bool,
    #[serde(default = "wahr")]
    pub beim_schliessen: bool,
    /// Selbst gewählter Ordner. Fehlt er, gilt der Standardordner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordner: Option<PathBuf>,
    /// So viele Sicherungen bleiben, ältere werden entfernt.
    #[serde(default = "standard_behalten")]
    pub behalten: u32,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Sicherungseinstellung {
    fn default() -> Self {
        Self { beim_start: true, beim_schliessen: true, ordner: None, behalten: standard_behalten(), weitere: toml::Table::new() }
    }
}

impl Sicherungseinstellung {
    pub fn bereinigt(mut self) -> Self {
        self.behalten = self.behalten.clamp(BEHALTEN_MIN, BEHALTEN_MAX);
        self.ordner = self.ordner.filter(|p| p.is_absolute());
        self
    }
}

/// Wohin gesichert wird, wenn nichts gewählt ist: im Stick-Modus neben die
/// App auf den Stick, sonst nach `Dokumente/Kaiserreich-Sicherungen`.
pub fn standard_sicherungsordner(umgebung: &Umgebung, ort: &Datenort) -> PathBuf {
    let daneben = || {
        let name = ort.pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Kaiserreich".into());
        ort.pfad.with_file_name(format!("{name}-Sicherungen"))
    };
    match ort.art {
        Ortsart::Stick => umgebung.exe_ordner.as_ref().map(|o| o.join(STANDARD_ORDNER)).unwrap_or_else(daneben),
        Ortsart::Vorgabe => daneben(),
        Ortsart::Standard | Ortsart::Gewaehlt => umgebung.dokumente.as_ref().map(|d| d.join(STANDARD_ORDNER)).unwrap_or_else(daneben),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Anlass {
    Start,
    Schliessen,
    /// Über den Knopf „Jetzt sichern“.
    Hand,
    /// Der Stand unmittelbar, bevor etwas Älteres zurückgespielt wurde.
    Vorher,
}

impl Anlass {
    fn kuerzel(self) -> &'static str {
        match self {
            Anlass::Start => "start",
            Anlass::Schliessen => "ende",
            Anlass::Hand => "hand",
            Anlass::Vorher => "vorher",
        }
    }

    /// Von selbst entstandene Sicherungen fallen aus, wenn nichts neu ist.
    fn von_selbst(self) -> bool {
        matches!(self, Anlass::Start | Anlass::Schliessen)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Mediendatei {
    pfad: String,
    groesse: u64,
}

/// Liegt in jedem Archiv und beschreibt es.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Beleg {
    formatversion: u32,
    datenordner: String,
    erstellt: Timestamp,
    anlass: Anlass,
    app_version: String,
    fingerabdruck: String,
    texte: usize,
    #[serde(default)]
    medien: Vec<Mediendatei>,
}

/// Eine Sicherung, wie sie die Oberfläche zeigt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sicherung {
    /// Dateiname des Archivs, zugleich sein Schlüssel.
    pub datei: String,
    pub erstellt: Option<Timestamp>,
    pub anlass: Option<Anlass>,
    /// Größe des Archivs in Byte.
    pub groesse: u64,
    pub texte: usize,
    pub medien: usize,
    /// Gesetzt, wenn das Archiv nicht lesbar ist.
    pub problem: Option<String>,
}

/// Was ein Sicherungslauf getan hat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lauf {
    /// Fehlt, wenn sich seit der letzten Sicherung nichts geändert hat.
    pub neu: Option<Sicherung>,
    /// So viele Bilder, Musikstücke und Videos wurden nachgetragen.
    pub medien_kopiert: usize,
    /// So viele alte Sicherungen wurden weggeräumt.
    pub entfernt: usize,
}

fn ist_archivname(name: &str) -> bool {
    name.starts_with(VORSATZ) && name.ends_with(".zip") && !name.contains(['/', '\\'])
}

fn lies_beleg(archiv: &Path) -> Ergebnis<Beleg> {
    let unlesbar = |grund: String| Fehler::Archiv { pfad: archiv.to_path_buf(), grund };
    let bytes = archiv::lies_eintrag(archiv, BELEG)?.ok_or_else(|| unlesbar("Der Beleg fehlt.".into()))?;
    let text = String::from_utf8(bytes).map_err(|_| unlesbar("Der Beleg ist kein Text.".into()))?;
    let beleg: Beleg = toml::from_str(&text).map_err(|e| unlesbar(e.to_string()))?;
    format::pruefe_version(beleg.formatversion)?;
    Ok(beleg)
}

fn beschreibe(archiv: &Path) -> Sicherung {
    let datei = archiv.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let groesse = fs::metadata(archiv).map(|m| m.len()).unwrap_or(0);
    match lies_beleg(archiv) {
        Ok(b) => Sicherung { datei, erstellt: Some(b.erstellt), anlass: Some(b.anlass), groesse, texte: b.texte, medien: b.medien.len(), problem: None },
        Err(fehler) => Sicherung { datei, erstellt: None, anlass: None, groesse, texte: 0, medien: 0, problem: Some(fehler.to_string()) },
    }
}

/// Wonach Archive geordnet werden: Zeitstempel im Namen, dann die Nummer,
/// die zwei Sicherungen derselben Sekunde unterscheidet.
fn reihenfolge(name: &str) -> (String, u32) {
    let stamm = name.strip_suffix(".zip").unwrap_or(name);
    match stamm.rsplit_once(" (").and_then(|(vorn, nr)| nr.strip_suffix(')').and_then(|nr| nr.parse().ok()).map(|nr: u32| (vorn, nr))) {
        Some((vorn, nr)) => (vorn.to_string(), nr),
        None => (stamm.to_string(), 1),
    }
}

/// Der Pfad ab `basis`, mit `/` getrennt, falls `pfad` darin liegt.
fn rel_in(basis: &Path, pfad: &Path) -> Option<String> {
    let rel = pfad.strip_prefix(basis).ok()?;
    Some(rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
}

impl Datenordner {
    /// Der Unterordner des Sicherungsordners für diesen Datenordner.
    fn sicherungsfach(&self, basis: &Path) -> Ergebnis<PathBuf> {
        let kennung = self.kennung().ok_or(Fehler::NichtsZuSichern)?;
        let sauber: String = kennung.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        if sauber.is_empty() {
            return Err(Fehler::NichtsZuSichern);
        }
        Ok(basis.join(format!("daten-{sauber}")))
    }

    /// Alle Dateien des Datenordners außer dem Sicherungsordner selbst,
    /// falls der darin liegt.
    fn dateien_zum_sichern(&self, basis: &Path) -> Ergebnis<Vec<Datei>> {
        let innen = rel_in(&self.wurzel, basis).filter(|rel| !rel.is_empty());
        archiv::sammle(&self.wurzel, &|rel| innen.as_deref() == Some(rel))
    }

    fn archive(&self, basis: &Path) -> Vec<PathBuf> {
        let Ok(fach) = self.sicherungsfach(basis) else { return Vec::new() };
        let mut liste: Vec<PathBuf> = fs::read_dir(fach)
            .map(|e| e.flatten().map(|e| e.path()).filter(|p| p.is_file() && ist_archivname(&p.file_name().unwrap_or_default().to_string_lossy())).collect())
            .unwrap_or_default();
        // Der Name beginnt mit Datum und Uhrzeit, also steht das Neueste oben.
        liste.sort_by_key(|p| std::cmp::Reverse(reihenfolge(&p.file_name().unwrap_or_default().to_string_lossy())));
        liste
    }

    /// Die vorhandenen Sicherungen, die neueste zuerst.
    pub fn sicherungen(&self, basis: &Path) -> Vec<Sicherung> {
        self.archive(basis).iter().map(|p| beschreibe(p)).collect()
    }

    /// Legt eine Sicherung an. `behalten` gibt an, wie viele Sicherungen
    /// danach höchstens übrig sind.
    pub fn sichere(&self, basis: &Path, anlass: Anlass, behalten: u32) -> Ergebnis<Lauf> {
        // Ein von Hand zusammengestellter Datenordner hat noch keine
        // Erkennungsdatei. Liegt schon etwas darin, bekommt er sie jetzt,
        // damit auch er gesichert wird.
        let hat_inhalt = fs::read_dir(&self.wurzel).map(|mut inhalt| inhalt.next().is_some()).unwrap_or(false);
        if hat_inhalt && self.kennung().is_none() {
            self.stelle_wurzel_sicher()?;
        }
        let fach = self.sicherungsfach(basis)?;
        let alle = self.dateien_zum_sichern(basis)?;
        let (texte, medien): (Vec<Datei>, Vec<Datei>) = alle.into_iter().partition(Datei::ist_text);

        let bestaendig: Vec<Datei> = texte.iter().filter(|d| !FLUECHTIG.contains(&d.rel.as_str())).cloned().collect();
        let fingerabdruck = archiv::fingerabdruck(&bestaendig)?;
        let bisher = self.archive(basis);
        let unveraendert = anlass.von_selbst() && bisher.first().and_then(|p| lies_beleg(p).ok()).is_some_and(|b| b.fingerabdruck == fingerabdruck);

        // Erst die Medien, damit der Beleg nur nennt, was wirklich gesichert ist.
        let mut medien_kopiert = 0;
        for d in &medien {
            let ziel = fach.join(MEDIEN).join(&d.rel);
            let angaben = fs::metadata(&ziel).ok();
            let aktuell = angaben.as_ref().is_some_and(|z| z.len() == d.groesse && z.modified().ok().zip(d.geaendert).is_none_or(|(z, q)| z >= q));
            if !aktuell {
                archiv::kopiere(&d.pfad, &ziel)?;
                medien_kopiert += 1;
            }
        }
        if unveraendert {
            return Ok(Lauf { neu: None, medien_kopiert, entfernt: 0 });
        }

        let erstellt = jetzt();
        let beleg = Beleg {
            formatversion: FORMATVERSION,
            datenordner: self.kennung().unwrap_or_default(),
            erstellt,
            anlass,
            app_version: crate::APP_VERSION.to_string(),
            fingerabdruck,
            texte: texte.len(),
            medien: medien.iter().map(|d| Mediendatei { pfad: d.rel.clone(), groesse: d.groesse }).collect(),
        };
        let stempel = erstellt.to_zoned_datetime(TimeZone::system()).strftime("%Y%m%d-%H%M%S").to_string();
        fs::create_dir_all(&fach).map_err(Fehler::datei(&fach))?;
        let ziel = freier_pfad(&fach, &format!("{VORSATZ}{stempel}-{}", anlass.kuerzel()), "zip");
        let text = toml::to_string(&beleg).expect("Ein Beleg ist immer schreibbar");
        archiv::packe(&ziel, &texte, &[(BELEG, text.as_bytes())])?;
        // Selbsttest: Lässt sich das Archiv nicht vollständig lesen, zählt es nicht.
        if let Err(fehler) = archiv::pruefe(&ziel) {
            let _ = fs::remove_file(&ziel);
            return Err(fehler);
        }

        let mut entfernt = 0;
        for alt in self.archive(basis).into_iter().skip(behalten.clamp(1, BEHALTEN_MAX) as usize) {
            if fs::remove_file(&alt).is_ok() {
                entfernt += 1;
            }
        }
        Ok(Lauf { neu: Some(beschreibe(&ziel)), medien_kopiert, entfernt })
    }

    fn archiv_namens(&self, basis: &Path, datei: &str) -> Ergebnis<PathBuf> {
        let pfad = self.sicherungsfach(basis).map_err(|_| Fehler::SicherungFehlt)?.join(datei);
        if ist_archivname(datei) && pfad.is_file() { Ok(pfad) } else { Err(Fehler::SicherungFehlt) }
    }

    /// Spielt eine Sicherung zurück. Vorher wird der jetzige Stand selbst
    /// gesichert, damit sich auch dieser Schritt zurücknehmen lässt. Danach
    /// entsprechen alle Texte der Sicherung; fehlende Bilder, Musikstücke
    /// und Videos kommen aus dem Ordner `medien` zurück. Liefert die
    /// Sicherung des Standes von vorher.
    pub fn spiele_sicherung_zurueck(&self, basis: &Path, datei: &str, behalten: u32) -> Ergebnis<Option<Sicherung>> {
        let archiv_pfad = self.archiv_namens(basis, datei)?;
        let beleg = lies_beleg(&archiv_pfad)?;
        let enthalten = archiv::pruefe(&archiv_pfad)?;
        // Eine Sicherung mehr behalten, damit die gewählte nicht gerade jetzt weggeräumt wird.
        let vorher = self.sichere(basis, Anlass::Vorher, behalten.saturating_add(1))?.neu;

        for d in self.dateien_zum_sichern(basis)?.into_iter().filter(Datei::ist_text) {
            if !enthalten.contains(&d.rel) {
                fs::remove_file(&d.pfad).map_err(Fehler::datei(&d.pfad))?;
            }
        }
        archiv::entpacke(&archiv_pfad, &self.wurzel, &[BELEG])?;
        let fach = self.sicherungsfach(basis)?;
        for m in &beleg.medien {
            let (hier, dort) = (self.wurzel.join(&m.pfad), fach.join(MEDIEN).join(&m.pfad));
            let harmlos = Path::new(&m.pfad).components().all(|c| matches!(c, std::path::Component::Normal(_)));
            if harmlos && !hier.exists() && dort.is_file() {
                archiv::kopiere(&dort, &hier)?;
            }
        }
        Ok(vorher)
    }

    /// Entfernt eine einzelne Sicherung.
    pub fn loesche_sicherung(&self, basis: &Path, datei: &str) -> Ergebnis<()> {
        let pfad = self.archiv_namens(basis, datei)?;
        fs::remove_file(&pfad).map_err(Fehler::datei(&pfad))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sichert_auch_einen_ordner_ohne_erkennungsdatei() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(&tmp.path().join("Daten"));
        let basis = tmp.path().join("Sicherungen");
        assert!(matches!(daten.sichere(&basis, Anlass::Hand, 30), Err(Fehler::NichtsZuSichern)), "ohne Daten gibt es nichts zu sichern");
        assert!(!daten.wurzel.exists(), "dabei entsteht kein Datenordner");

        fs::create_dir_all(daten.wurzel.join("Welt")).unwrap();
        fs::write(daten.wurzel.join("Welt").join("notiz.md"), "von Hand angelegt").unwrap();
        let lauf = daten.sichere(&basis, Anlass::Start, 30).unwrap();
        assert!(lauf.neu.is_some());
        assert!(daten.kennung().is_some(), "der Ordner hat jetzt seine Erkennungsdatei");
    }

    use super::*;
    use crate::datenordner::Art;

    fn aufbau() -> (tempfile::TempDir, Datenordner, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Kaiserreich"));
        let basis = tmp.path().join("Sicherungen");
        (tmp, daten, basis)
    }

    #[test]
    fn sichern_aendern_und_zurueckspielen() {
        let (_tmp, daten, basis) = aufbau();
        assert!(matches!(daten.sichere(&basis, Anlass::Start, 30), Err(Fehler::NichtsZuSichern)));
        assert!(!basis.exists(), "ohne Daten entsteht auch kein Sicherungsordner");

        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        let karte = welt.ordner.join("medien").join("Karte.png");
        fs::write(&artikel, "erste Fassung").unwrap();
        fs::write(&karte, b"karte").unwrap();

        let erster = daten.sichere(&basis, Anlass::Start, 30).unwrap();
        let sicherung = erster.neu.expect("die erste Sicherung entsteht immer");
        assert_eq!((sicherung.anlass, sicherung.medien, erster.medien_kopiert), (Some(Anlass::Start), 1, 1));
        assert!(sicherung.texte >= 3 && sicherung.problem.is_none());
        assert_eq!(daten.sicherungen(&basis).len(), 1);

        // Nichts geändert: Beim Schließen entsteht keine zweite Sicherung.
        let zweiter = daten.sichere(&basis, Anlass::Schliessen, 30).unwrap();
        assert_eq!((zweiter.neu, zweiter.medien_kopiert), (None, 0));
        // Von Hand entsteht trotzdem eine.
        assert!(daten.sichere(&basis, Anlass::Hand, 30).unwrap().neu.is_some());

        // Danach geht einiges kaputt.
        fs::write(&artikel, "verdorben").unwrap();
        fs::write(welt.artikel_ordner().join("Neu.md"), "kam später").unwrap();
        fs::remove_file(&karte).unwrap();
        let spaeter = daten.lege_arbeitsbereich_an("Später", Art::Kampagne).unwrap();

        let vorher = daten.spiele_sicherung_zurueck(&basis, &sicherung.datei, 30).unwrap().unwrap();
        assert_eq!(vorher.anlass, Some(Anlass::Vorher));
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "erste Fassung");
        assert!(!welt.artikel_ordner().join("Neu.md").exists());
        assert_eq!(fs::read(&karte).unwrap(), b"karte", "das fehlende Bild kommt aus dem Medienordner zurück");
        let namen: Vec<String> = daten.arbeitsbereiche().unwrap().iter().map(|e| e.ergebnis.as_ref().unwrap().angaben.name.clone()).collect();
        assert_eq!(namen, ["Welt"]);

        // Auch das Zurückspielen lässt sich zurücknehmen.
        daten.spiele_sicherung_zurueck(&basis, &vorher.datei, 30).unwrap();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "verdorben");
        assert!(daten.arbeitsbereich(&spaeter.angaben.id.to_string()).is_ok());
    }

    #[test]
    fn alte_sicherungen_werden_weggeraeumt() {
        let (_tmp, daten, basis) = aufbau();
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        for _ in 0..7 {
            daten.sichere(&basis, Anlass::Hand, 5).unwrap();
        }
        let liste = daten.sicherungen(&basis);
        assert_eq!(liste.len(), 5);
        assert!(liste.windows(2).all(|p| p[0].erstellt >= p[1].erstellt), "die neueste steht oben");

        daten.loesche_sicherung(&basis, &liste[0].datei).unwrap();
        assert_eq!(daten.sicherungen(&basis).len(), 4);
        for boese in ["../x.zip", "sicherung-../../x.zip", "einstellungen.toml", ""] {
            assert!(matches!(daten.loesche_sicherung(&basis, boese), Err(Fehler::SicherungFehlt)), "{boese}");
            assert!(matches!(daten.spiele_sicherung_zurueck(&basis, boese, 30), Err(Fehler::SicherungFehlt)), "{boese}");
        }
    }

    #[test]
    fn sicherungsordner_im_datenordner_und_kaputtes_archiv() {
        let (_tmp, daten, _) = aufbau();
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let basis = daten.wurzel.join("Sicherungen");
        let erste = daten.sichere(&basis, Anlass::Hand, 30).unwrap().neu.unwrap();
        fs::write(daten.wurzel.join("notiz.md"), "x").unwrap();
        let zweite = daten.sichere(&basis, Anlass::Hand, 30).unwrap().neu.unwrap();
        assert_eq!(zweite.texte, erste.texte + 1, "Sicherungen sichern sich nicht gegenseitig");
        assert!(!basis.join(format!("daten-{}", daten.kennung().unwrap())).join(MEDIEN).exists());

        let fach = daten.sicherungsfach(&basis).unwrap();
        fs::write(fach.join("sicherung-20990101-000000-hand.zip"), b"kein zip").unwrap();
        let liste = daten.sicherungen(&basis);
        assert!(liste[0].problem.is_some(), "ein kaputtes Archiv wird gemeldet");
        assert!(matches!(daten.spiele_sicherung_zurueck(&basis, &liste[0].datei, 30), Err(Fehler::Archiv { .. })));
        assert!(daten.wurzel.join("notiz.md").is_file(), "ein kaputtes Archiv verändert nichts");
        // Die kaputte zählt nicht als „unverändert“: Der nächste Start sichert trotzdem.
        assert!(daten.sichere(&basis, Anlass::Start, 30).unwrap().neu.is_some());
    }

    #[test]
    fn standardordner_je_nach_ort() {
        let u = Umgebung { vorgabe: None, exe_ordner: Some("S:/App".into()), merkdatei: None, dokumente: Some("C:/Nutzer/Dokumente".into()) };
        let ort = |pfad: &str, art| Datenort { pfad: pfad.into(), art };
        assert_eq!(standard_sicherungsordner(&u, &ort("S:/App/Kaiserreich-Daten", Ortsart::Stick)), PathBuf::from("S:/App").join(STANDARD_ORDNER));
        assert_eq!(standard_sicherungsordner(&u, &ort("C:/Nutzer/Dokumente/Kaiserreich", Ortsart::Standard)), PathBuf::from("C:/Nutzer/Dokumente").join(STANDARD_ORDNER));
        assert_eq!(standard_sicherungsordner(&u, &ort("D:/Welten", Ortsart::Gewaehlt)), PathBuf::from("C:/Nutzer/Dokumente").join(STANDARD_ORDNER));
        assert_eq!(standard_sicherungsordner(&u, &ort("T:/probe", Ortsart::Vorgabe)), PathBuf::from("T:/probe-Sicherungen"));
        let e = Sicherungseinstellung { behalten: 1, ordner: Some("relativ/ordner".into()), ..Default::default() }.bereinigt();
        assert_eq!((e.behalten, e.ordner), (BEHALTEN_MIN, None));
    }
}
