//! Frühere Fassungen der Artikel (0.6.13). Jedes „Fertig“ im Editor hebt
//! auf, was davor im Artikel stand. Zu sehen ist davon vorerst nichts: Eine
//! Historie kann später nur zeigen, was bis dahin gesammelt wurde.
//!
//! ```text
//! artikelfassungen/<Arbeitsbereich>/<Artikel>/<Zeit>-<Kennung>.json
//! ```
//!
//! Je Fassung eine eigene Datei: So kommen sich zwei Geräte der
//! Spielleitung nie in die Quere. Der Ordner bleibt bei der Spielleitung, in
//! keinem Paket für Spieler steht etwas daraus.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;

pub const ORDNER: &str = "artikelfassungen";
/// Ab hier rät die App, einmal nachzusehen. Eine Obergrenze gibt es nicht.
pub const WARNUNG_AB: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fassung {
    pub formatversion: u32,
    /// Bis wann diese Fassung galt, in Sekunden seit 1970.
    pub bis: u64,
    /// Wer sie abgelöst hat: das Konto, bei der Spielleitung leer.
    #[serde(default)]
    pub von: String,
    /// Die Datei des Artikels, wie sie war.
    pub inhalt: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Umfang {
    pub anzahl: usize,
    pub bytes: u64,
    pub warnen: bool,
}

fn ordner(daten: &Datenordner, bereich: &str, artikel: &str) -> Ergebnis<PathBuf> {
    // Beides muss eine Kennung sein, sonst führte ein Pfad woandershin.
    let (b, a) = (Kennung::parse(bereich)?, Kennung::parse(artikel)?);
    Ok(daten.wurzel.join(ORDNER).join(b.als_str()).join(a.als_str()))
}

impl Datenordner {
    /// Hebt eine abgelöste Fassung auf. Steht im Artikel noch dasselbe, geschieht nichts.
    pub fn hebe_fassung_auf(&self, bereich: &str, artikel: &str, vorher: &str, nachher: &str, von: &str, jetzt: u64) -> Ergebnis<bool> {
        if vorher == nachher {
            return Ok(false);
        }
        let ziel = ordner(self, bereich, artikel)?;
        crate::platte::create_dir_all(&ziel).map_err(Fehler::datei(&ziel))?;
        let f = Fassung { formatversion: 1, bis: jetzt, von: von.into(), inhalt: vorher.into() };
        crate::bogen::schreibe_verschluesselt(self, &ziel.join(format!("{jetzt:012}-{}.json", Kennung::neu())), &serde_json::to_string(&f).expect("immer schreibbar"))?;
        Ok(true)
    }

    /// Die früheren Fassungen eines Artikels, die älteste zuerst.
    pub fn fassungen(&self, bereich: &str, artikel: &str) -> Ergebnis<Vec<Fassung>> {
        let mut dateien: Vec<PathBuf> = std::fs::read_dir(ordner(self, bereich, artikel)?).into_iter().flatten().flatten().map(|d| d.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        dateien.sort();
        Ok(dateien.iter().filter_map(|p| serde_json::from_str(&ablage::lies_text(p).ok()?).ok()).collect())
    }

    /// Wie viele es sind und wie viel Platz sie belegen.
    pub fn umfang_der_fassungen(&self) -> Umfang {
        fn zaehle(p: &Path, u: &mut Umfang) {
            for d in std::fs::read_dir(p).into_iter().flatten().flatten() {
                match d.metadata() {
                    Ok(m) if m.is_dir() => zaehle(&d.path(), u),
                    Ok(m) => (u.anzahl, u.bytes) = (u.anzahl + 1, u.bytes + m.len()),
                    Err(_) => {}
                }
            }
        }
        let mut u = Umfang::default();
        zaehle(&self.wurzel.join(ORDNER), &mut u);
        u.warnen = u.bytes >= WARNUNG_AB;
        u
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_was_sich_geaendert_hat_wird_aufgehoben() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path());
        let (b, a) = (Kennung::neu().to_string(), Kennung::neu().to_string());
        assert!(!d.hebe_fassung_auf(&b, &a, "Rüben", "Rüben", "", 5).unwrap(), "ohne Änderung nichts");
        assert_eq!(d.umfang_der_fassungen(), Umfang::default());
        assert!(d.hebe_fassung_auf(&b, &a, "Rüben", "Kohl", "", 10).unwrap());
        assert!(d.hebe_fassung_auf(&b, &a, "Kohl", "Lauch", "tinka", 9).unwrap());
        assert!(d.hebe_fassung_auf(&b, &a, "Lauch", "Rüben", "", 10).unwrap(), "zwei in derselben Sekunde bleiben beide");
        let f = d.fassungen(&b, &a).unwrap();
        assert_eq!((f.len(), f[0].inhalt.as_str(), f[0].von.as_str(), f[0].bis), (3, "Kohl", "tinka", 9));
        let u = d.umfang_der_fassungen();
        assert!(u.anzahl == 3 && u.bytes > 0 && !u.warnen);
        assert!(d.hebe_fassung_auf("../raus", &a, "x", "y", "", 1).is_err(), "nur Kennungen werden zu Ordnern");
    }

    #[test]
    fn sie_reisen_zwischen_den_geraeten_der_spielleitung() {
        assert!(crate::geraete::gehoert_dazu(&format!("{ORDNER}/bereich/artikel/1.json")));
    }
}
