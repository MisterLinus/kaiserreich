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
    /// Legt Ergebnisse dazu. Das erste eines Tages gilt, wie beim Dienst.
    pub fn lege_dazu(&mut self, neue: Vec<Zeile>) {
        let schluessel = |z: &Zeile| (z.bereich.clone(), z.art.clone(), z.tag.clone(), z.konto.clone());
        let mut da: std::collections::HashSet<_> = self.zeilen.iter().map(schluessel).collect();
        self.zeilen.extend(neue.into_iter().filter(|z| da.insert(schluessel(z))));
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
        let z = |tag: &str, geloest, zuege| Zeile { bereich: "welt".into(), art: "ort".into(), tag: tag.into(), konto: "tinka".into(), geloest, zuege };
        e.lege_dazu(vec![z("2026-01-05", true, 3), z("2026-01-05", false, 6)]);
        e.lege_dazu(vec![z("2026-01-05", false, 6), z("2026-01-06", false, 6)]);
        d.speichere_kaiserle_ergebnisse(&e).unwrap();
        let da = d.kaiserle_ergebnisse().unwrap();
        assert_eq!((da.zeilen.len(), da.zeilen[0].zuege, da.zeilen[0].geloest), (2, 3, true));
    }
}
