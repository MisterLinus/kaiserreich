//! Was in der Testversion wirklich gelaufen ist (0.5.0, Schritt 2). Die Haken
//! im Testprotokoll setzt ein Mensch, diese Liste schreibt die App selbst.
//!
//! Ein Lauf steht schon beim Beginn in `Testprotokoll/laeufe.json`. Endet die
//! App mittendrin, heißt er beim nächsten Start „unterbrochen“.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::artikel::kopf::jetzt;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ausgang {
    Laeuft,
    Fertig,
    Abgebrochen,
    Gescheitert,
    /// Die App endete, bevor der Lauf zu Ende war.
    Unterbrochen,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lauf {
    pub id: String,
    pub schritt: u32,
    pub was: String,
    pub wann: Timestamp,
    pub ausgang: Ausgang,
    /// Zum Beispiel, wie viele Dateien sich geändert haben oder warum es
    /// nicht ging.
    #[serde(default)]
    pub angaben: String,
}

static ZUGRIFF: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone)]
pub struct Laufbuch {
    datei: PathBuf,
}

impl Laufbuch {
    pub fn neu(wurzel: &Path) -> Self {
        Self { datei: wurzel.join("Testprotokoll").join("laeufe.json") }
    }

    fn lies(&self) -> Ergebnis<Vec<Lauf>> {
        if !self.datei.is_file() {
            return Ok(Vec::new());
        }
        serde_json::from_str(&ablage::lies_text(&self.datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: self.datei.clone(), grund: e.to_string() })
    }

    fn aendere(&self, tu: impl FnOnce(&mut Vec<Lauf>)) -> Ergebnis<()> {
        let _hier = ZUGRIFF.lock().unwrap_or_else(|e| e.into_inner());
        let mut alle = self.lies()?;
        let vorher = alle.clone();
        tu(&mut alle);
        if alle == vorher { Ok(()) } else { ablage::schreibe_atomar(&self.datei, &serde_json::to_vec_pretty(&alle).expect("immer schreibbar")) }
    }

    /// Alle Läufe dieses Schritts, der neueste zuerst.
    pub fn laeufe(&self, schritt: u32) -> Ergebnis<Vec<Lauf>> {
        Ok(self.lies()?.into_iter().rev().filter(|l| l.schritt == schritt).collect())
    }

    /// Die Läufe aller Schritte, der neueste zuerst.
    pub fn alle(&self) -> Ergebnis<Vec<Lauf>> {
        Ok(self.lies()?.into_iter().rev().collect())
    }

    pub fn beginne(&self, schritt: u32, was: &str) -> Ergebnis<String> {
        let id = Kennung::neu().als_str().to_owned();
        let lauf = Lauf { id: id.clone(), schritt, was: was.into(), wann: jetzt(), ausgang: Ausgang::Laeuft, angaben: String::new() };
        self.aendere(|alle| alle.push(lauf)).map(|()| id)
    }

    pub fn beende(&self, id: &str, ausgang: Ausgang, angaben: &str) -> Ergebnis<()> {
        self.aendere(|alle| {
            if let Some(l) = alle.iter_mut().find(|l| l.id == id) {
                l.ausgang = ausgang;
                l.angaben = crate::ki::schwaerze(angaben);
            }
        })
    }

    /// Beim Start der App.
    pub fn raeume_auf(&self) -> Ergebnis<()> {
        self.aendere(|alle| alle.iter_mut().filter(|l| l.ausgang == Ausgang::Laeuft).for_each(|l| l.ausgang = Ausgang::Unterbrochen))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jeder_lauf_steht_da_auch_ein_unterbrochener() {
        let tmp = tempfile::tempdir().unwrap();
        let buch = Laufbuch::neu(tmp.path());
        assert!(buch.laeufe(2).unwrap().is_empty());
        let a = buch.beginne(2, "auffrischen").unwrap();
        buch.beende(&a, Ausgang::Abgebrochen, "").unwrap();
        buch.beginne(2, "zuruecksetzen").unwrap();
        buch.beginne(3, "anderes").unwrap();
        assert_eq!(buch.laeufe(2).unwrap()[0].ausgang, Ausgang::Laeuft);
        assert_eq!(buch.alle().unwrap().iter().map(|l| l.schritt).collect::<Vec<_>>(), [3, 2, 2]);
        buch.raeume_auf().unwrap();
        let l: Vec<_> = buch.laeufe(2).unwrap().into_iter().map(|l| (l.was, l.ausgang)).collect();
        assert_eq!(l, [("zuruecksetzen".into(), Ausgang::Unterbrochen), ("auffrischen".into(), Ausgang::Abgebrochen)]);
    }
}
