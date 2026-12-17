//! Der Fehlerbericht: Was schiefgeht, landet in einer Datei auf diesem
//! Gerät. Nichts davon geht ins Internet.
//!
//! Die Datei liegt unter `.app/fehlerbericht.jsonl` im Datenordner und hat
//! je Zeile einen Eintrag. Sie gehört nicht zu Sicherung und Export und
//! bleibt auch bei eingeschalteter Verschlüsselung lesbar, denn sie muss
//! sich schon vor der Anmeldung schreiben lassen. Deshalb stehen darin nur
//! Meldungen und Dateipfade, nie Inhalte aus den Welten.
//!
//! Alles hier ist so gebaut, dass es selbst nie abstürzt: Der Bericht wird
//! auch geschrieben, während die App gerade abstürzt.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use crate::artikel::kopf::jetzt;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};

pub const DATEI: &str = "fehlerbericht.jsonl";
const GESEHEN: &str = "fehlerbericht-gesehen.txt";
/// So viele Einträge bleiben. Ältere fallen heraus.
pub const HOECHSTENS: usize = 300;
const MELDUNG_MAX: usize = 2_000;
const DETAILS_MAX: usize = 8_000;

/// Sorgt dafür, dass zwei Fäden die Datei nicht zugleich umschreiben.
static SCHREIBEN: Mutex<()> = Mutex::new(());

/// Woher ein Fehler stammt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quelle {
    /// Ein Fehler in der Oberfläche (im Fenster).
    Oberflaeche,
    /// Ein Fehler beim Lesen, Schreiben, Sichern oder Aktualisieren.
    Kern,
    /// Die App ist abgestürzt.
    Absturz,
    /// Ein Eintrag des ausführlichen Protokolls (Debug-Menü). Kein Fehler.
    Protokoll,
}

impl Quelle {
    fn name(self) -> &'static str {
        match self {
            Quelle::Oberflaeche => "Oberfläche",
            Quelle::Kern => "Kern",
            Quelle::Absturz => "Absturz",
            Quelle::Protokoll => "Protokoll",
        }
    }
}

fn eins() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Eintrag {
    /// Wann der Fehler zuletzt auftrat.
    pub zeit: Timestamp,
    /// Version der App, in der er auftrat.
    pub version: String,
    pub quelle: Quelle,
    pub meldung: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub details: String,
    /// Wie oft derselbe Fehler direkt hintereinander auftrat.
    #[serde(default = "eins")]
    pub anzahl: u32,
}

fn gekuerzt(text: &str, hoechstens: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= hoechstens {
        return text.to_string();
    }
    let mut kurz: String = text.chars().take(hoechstens).collect();
    kurz.push_str(" …");
    kurz
}

/// Der Fehlerbericht eines Datenordners.
#[derive(Debug, Clone)]
pub struct Fehlerbericht {
    ordner: PathBuf,
}

impl Datenordner {
    pub fn fehlerbericht(&self) -> Fehlerbericht {
        Fehlerbericht { ordner: self.wurzel.join(".app") }
    }
}

impl Fehlerbericht {
    pub fn datei(&self) -> PathBuf {
        self.ordner.join(DATEI)
    }

    /// Alle Einträge, der neueste zuerst. Unlesbare Zeilen werden übergangen.
    pub fn lies(&self) -> Vec<Eintrag> {
        let Ok(text) = fs::read_to_string(self.datei()) else { return Vec::new() };
        let mut eintraege: Vec<Eintrag> = text.lines().filter_map(|zeile| serde_json::from_str(zeile).ok()).collect();
        eintraege.reverse();
        eintraege
    }

    fn schreibe(&self, eintraege: &[Eintrag]) -> std::io::Result<()> {
        fs::create_dir_all(&self.ordner)?;
        let mut text = String::new();
        // In der Datei steht der älteste Eintrag oben.
        for eintrag in eintraege.iter().rev() {
            if let Ok(zeile) = serde_json::to_string(eintrag) {
                text.push_str(&zeile);
                text.push('\n');
            }
        }
        let hilfsdatei = self.ordner.join(format!(".{DATEI}.tmp"));
        let mut datei = fs::File::create(&hilfsdatei)?;
        datei.write_all(text.as_bytes())?;
        datei.sync_all()?;
        drop(datei);
        fs::rename(&hilfsdatei, self.datei())
    }

    /// Hält einen Fehler fest. Tritt derselbe Fehler direkt noch einmal
    /// auf, wird nur gezählt. Gibt es den Datenordner noch nicht, wird
    /// nichts angelegt und nichts festgehalten.
    pub fn melde(&self, quelle: Quelle, meldung: &str, details: &str) {
        let Some(wurzel) = self.ordner.parent() else { return };
        if !wurzel.is_dir() {
            return;
        }
        let _sperre = SCHREIBEN.lock().unwrap_or_else(|e| e.into_inner());
        let (meldung, details) = (gekuerzt(meldung, MELDUNG_MAX), gekuerzt(details, DETAILS_MAX));
        if meldung.is_empty() && details.is_empty() {
            return;
        }
        let mut eintraege = self.lies();
        match eintraege.first_mut() {
            Some(letzter) if letzter.quelle == quelle && letzter.meldung == meldung && letzter.details == details => {
                letzter.anzahl = letzter.anzahl.saturating_add(1);
                letzter.zeit = jetzt();
            }
            _ => eintraege.insert(0, Eintrag { zeit: jetzt(), version: crate::APP_VERSION.to_string(), quelle, meldung, details, anzahl: 1 }),
        }
        eintraege.truncate(HOECHSTENS);
        let _ = self.schreibe(&eintraege);
    }

    /// Leert den Bericht.
    pub fn leere(&self) -> Ergebnis<()> {
        let _sperre = SCHREIBEN.lock().unwrap_or_else(|e| e.into_inner());
        let datei = self.datei();
        match fs::remove_file(&datei) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(quelle) => Err(Fehler::Datei { pfad: datei, quelle }),
        }
    }

    /// Bis wann der Bericht zuletzt angesehen wurde.
    pub fn gesehen_bis(&self) -> Option<Timestamp> {
        fs::read_to_string(self.ordner.join(GESEHEN)).ok()?.trim().parse().ok()
    }

    /// Wie viele Abstürze es gab, seit der Bericht zuletzt angesehen wurde.
    pub fn neue_abstuerze(&self) -> usize {
        let bis = self.gesehen_bis();
        self.lies().iter().filter(|e| e.quelle == Quelle::Absturz && bis.is_none_or(|b| e.zeit > b)).count()
    }

    /// Merkt sich, dass der Bericht bis jetzt angesehen wurde.
    pub fn merke_gesehen(&self) {
        if self.ordner.is_dir() {
            let _ = fs::write(self.ordner.join(GESEHEN), jetzt().to_string());
        }
    }

    /// Der ganze Bericht als Text, zum Speichern oder Weitergeben.
    pub fn als_text(&self) -> String {
        let eintraege = self.lies();
        let mut text = format!(
            "Fehlerbericht von {} {}\nErstellt: {}\nSystem: {} ({})\nEinträge: {}\n",
            crate::APP_NAME,
            crate::APP_VERSION,
            ortszeit(jetzt()),
            std::env::consts::OS,
            std::env::consts::ARCH,
            eintraege.len()
        );
        for e in &eintraege {
            let oft = if e.anzahl > 1 { format!(", {} Mal", e.anzahl) } else { String::new() };
            text.push_str(&format!("\n[{}] {} (Version {}{oft})\n{}\n", ortszeit(e.zeit), e.quelle.name(), e.version, e.meldung));
            if !e.details.is_empty() {
                text.push_str(&e.details);
                text.push('\n');
            }
        }
        text
    }

    /// Speichert den Bericht als Textdatei an einen gewählten Ort.
    pub fn speichere_als(&self, ziel: &Path) -> Ergebnis<()> {
        fs::write(ziel, self.als_text()).map_err(Fehler::datei(ziel))
    }
}

fn ortszeit(zeit: Timestamp) -> String {
    zeit.to_zoned_datetime(TimeZone::system()).strftime("%d.%m.%Y %H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aufbau() -> (tempfile::TempDir, Fehlerbericht) {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        fs::create_dir_all(&daten.wurzel).unwrap();
        let bericht = daten.fehlerbericht();
        (tmp, bericht)
    }

    #[test]
    fn haelt_fehler_fest_neueste_zuerst() {
        let (_tmp, bericht) = aufbau();
        assert!(bericht.lies().is_empty());
        bericht.melde(Quelle::Kern, "Die Sicherung hat nicht geklappt.", "Zugriff verweigert");
        bericht.melde(Quelle::Oberflaeche, "TypeError: x ist nicht definiert", "bei App.svelte:12");
        let eintraege = bericht.lies();
        assert_eq!(eintraege.len(), 2);
        assert_eq!(eintraege[0].quelle, Quelle::Oberflaeche);
        assert_eq!(eintraege[1].meldung, "Die Sicherung hat nicht geklappt.");
        assert_eq!(eintraege[1].version, crate::APP_VERSION);
        assert!(bericht.datei().ends_with(".app/fehlerbericht.jsonl") || bericht.datei().ends_with(".app\\fehlerbericht.jsonl"));
    }

    #[test]
    fn derselbe_fehler_wird_gezaehlt_statt_wiederholt() {
        let (_tmp, bericht) = aufbau();
        for _ in 0..3 {
            bericht.melde(Quelle::Kern, "Stick voll", "");
        }
        bericht.melde(Quelle::Kern, "Etwas anderes", "");
        bericht.melde(Quelle::Kern, "Stick voll", "");
        let eintraege = bericht.lies();
        assert_eq!(eintraege.iter().map(|e| e.anzahl).collect::<Vec<_>>(), vec![1, 1, 3]);
    }

    #[test]
    fn bleibt_klein_und_kuerzt_lange_texte() {
        let (_tmp, bericht) = aufbau();
        for nr in 0..HOECHSTENS + 20 {
            bericht.melde(Quelle::Kern, &format!("Fehler {nr}"), "");
        }
        let eintraege = bericht.lies();
        assert_eq!(eintraege.len(), HOECHSTENS);
        assert_eq!(eintraege[0].meldung, format!("Fehler {}", HOECHSTENS + 19), "die neuesten bleiben");

        bericht.melde(Quelle::Oberflaeche, &"ä".repeat(MELDUNG_MAX + 500), &"x".repeat(DETAILS_MAX * 2));
        let lang = &bericht.lies()[0];
        assert_eq!(lang.meldung.chars().count(), MELDUNG_MAX + 2);
        assert!(lang.details.len() < DETAILS_MAX + 10);
    }

    #[test]
    fn ohne_datenordner_entsteht_nichts() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Gibt-es-nicht"));
        daten.fehlerbericht().melde(Quelle::Absturz, "Absturz", "");
        assert!(!daten.wurzel.exists(), "ein Fehler legt keinen Datenordner an");
        assert!(daten.fehlerbericht().lies().is_empty());
        daten.fehlerbericht().leere().unwrap();
    }

    #[test]
    fn kaputte_zeilen_stoeren_nicht() {
        let (_tmp, bericht) = aufbau();
        bericht.melde(Quelle::Kern, "Erster", "");
        let mut text = fs::read_to_string(bericht.datei()).unwrap();
        text.push_str("das ist keine Zeile des Berichts\n{\"halb\":\n");
        fs::write(bericht.datei(), text).unwrap();
        bericht.melde(Quelle::Kern, "Zweiter", "");
        let meldungen: Vec<String> = bericht.lies().into_iter().map(|e| e.meldung).collect();
        assert_eq!(meldungen, vec!["Zweiter", "Erster"]);
    }

    #[test]
    fn abstuerze_gelten_als_neu_bis_sie_angesehen_sind() {
        let (_tmp, bericht) = aufbau();
        bericht.melde(Quelle::Kern, "Kein Absturz", "");
        assert_eq!(bericht.neue_abstuerze(), 0);
        bericht.melde(Quelle::Absturz, "Die App ist abgestürzt.", "kern/src/lib.rs:1");
        assert_eq!(bericht.neue_abstuerze(), 1);
        std::thread::sleep(std::time::Duration::from_millis(5));
        bericht.merke_gesehen();
        assert_eq!(bericht.neue_abstuerze(), 0);
        assert_eq!(bericht.lies().len(), 2, "ansehen löscht nichts");
    }

    #[test]
    fn als_text_speichern_und_leeren() {
        let (tmp, bericht) = aufbau();
        bericht.melde(Quelle::Kern, "Die Datei ist weg.", "D:/Daten/Welt/artikel/Kaiser.md");
        bericht.melde(Quelle::Kern, "Die Datei ist weg.", "D:/Daten/Welt/artikel/Kaiser.md");
        let ziel = tmp.path().join("bericht.txt");
        bericht.speichere_als(&ziel).unwrap();
        let text = fs::read_to_string(&ziel).unwrap();
        assert!(text.starts_with("Fehlerbericht von Kaiserreich"));
        assert!(text.contains("Die Datei ist weg.") && text.contains("Kaiser.md") && text.contains("2 Mal"));
        bericht.leere().unwrap();
        assert!(bericht.lies().is_empty());
        assert!(bericht.als_text().contains("Einträge: 0"));
    }
}
