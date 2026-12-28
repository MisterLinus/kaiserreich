//! Die Ergebnisse vergangener Tage von „Kaiserle“ im Datenordner der
//! Spielleitung (0.6.13). Sie stehen damit in jeder Sicherung, und eine
//! spätere Rangliste kann darauf aufbauen.
//!
//! Aufgehoben wird nur, wer an welchem Tag gelöst hat und in wie vielen
//! Zügen. Weder Tipps noch Lösungen stehen darin.

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};

pub const ORDNER: &str = "kaiserle";
const DATEI: &str = "ergebnisse.json";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zeile {
    pub bereich: String,
    pub art: String,
    pub tag: String,
    pub konto: String,
    pub geloest: bool,
    pub zuege: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ergebnisliste {
    pub formatversion: u32,
    /// An diesem Tag zuletzt geholt.
    #[serde(default)]
    pub bis: String,
    #[serde(default)]
    pub zeilen: Vec<Zeile>,
}

impl Default for Ergebnisliste {
    fn default() -> Self {
        Self { formatversion: 1, bis: String::new(), zeilen: vec![] }
    }
}

impl Ergebnisliste {
    /// Legt ein Ergebnis dazu. Das erste eines Tages gilt, wie beim Dienst.
    pub fn lege(&mut self, bereich: &str, art: &str, tag: &str, konto: &str, geloest: bool, zuege: u32) {
        if !self.zeilen.iter().any(|z| z.bereich == bereich && z.art == art && z.tag == tag && z.konto == konto) {
            self.zeilen.push(Zeile { bereich: bereich.into(), art: art.into(), tag: tag.into(), konto: konto.into(), geloest, zuege });
        }
    }
}

impl Datenordner {
    pub fn kaiserle_ergebnisse(&self) -> Ergebnis<Ergebnisliste> {
        let pfad = self.wurzel.join(ORDNER).join(DATEI);
        if !pfad.is_file() {
            return Ok(Ergebnisliste::default());
        }
        serde_json::from_str(&ablage::lies_text(&pfad)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad, grund: format!("Zeile {}, Spalte {}", e.line(), e.column()) })
    }

    pub fn speichere_kaiserle_ergebnisse(&self, e: &Ergebnisliste) -> Ergebnis<()> {
        crate::bogen::schreibe_verschluesselt(self, &self.wurzel.join(ORDNER).join(DATEI), &serde_json::to_string(e).expect("immer schreibbar"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn das_erste_ergebnis_eines_tages_bleibt() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path());
        let mut e = d.kaiserle_ergebnisse().unwrap();
        e.lege("welt", "ort", "2026-01-05", "tinka", true, 3);
        e.lege("welt", "ort", "2026-01-05", "tinka", false, 6);
        e.lege("welt", "ort", "2026-01-06", "tinka", false, 6);
        d.speichere_kaiserle_ergebnisse(&e).unwrap();
        let da = d.kaiserle_ergebnisse().unwrap();
        assert_eq!((da.zeilen.len(), da.zeilen[0].zuege, da.zeilen[0].geloest), (2, 3, true));
    }
}
