//! Der Bildschirmschoner: nach einer Weile ohne Maus und Tastatur zeigt die
//! App Bilder im Wechsel, ohne Ton. Dieser Teil des Kerns bewahrt die
//! Einstellungen auf und verwaltet die eigenen Bilder im Ordner
//! `bildschirmschoner` des Datenordners.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::dateiname::{dateiname, freier_pfad};
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::hauptmenue::{Medienart, dateien, endung, medienart};
use crate::papierkorb::Art;

pub const ORDNER: &str = "bildschirmschoner";
pub const MINUTEN_MIN: u32 = 1;
pub const MINUTEN_MAX: u32 = 240;

fn wahr() -> bool {
    true
}
fn standard_minuten() -> u32 {
    15
}

/// Was der Bildschirmschoner zeigt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quelle {
    /// Die Hintergründe des Hauptmenüs.
    #[default]
    Hauptmenue,
    /// Die eigenen Bilder aus dem Ordner `bildschirmschoner`.
    Eigene,
}

/// Abschnitt `[bildschirmschoner]` der Einstellungen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bildschirmschoner {
    #[serde(default = "wahr")]
    pub an: bool,
    /// Minuten ohne Maus und Tastatur, bis er erscheint.
    #[serde(default = "standard_minuten")]
    pub minuten: u32,
    #[serde(default)]
    pub quelle: Quelle,
    /// Ob bewegte Effekte über den Bildern laufen.
    #[serde(default = "wahr")]
    pub effekte: bool,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Bildschirmschoner {
    fn default() -> Self {
        Self { an: true, minuten: standard_minuten(), quelle: Quelle::default(), effekte: true, weitere: toml::Table::new() }
    }
}

impl Bildschirmschoner {
    pub fn bereinigt(mut self) -> Self {
        self.minuten = self.minuten.clamp(MINUTEN_MIN, MINUTEN_MAX);
        self
    }
}

impl Datenordner {
    pub fn schoner_ordner(&self) -> PathBuf {
        self.wurzel.join(ORDNER)
    }

    /// Die eigenen Bilder und Videos für den Bildschirmschoner, nach Namen sortiert.
    pub fn schoner_bilder(&self) -> Vec<(PathBuf, Medienart)> {
        dateien(&self.schoner_ordner()).into_iter().filter_map(|pfad| medienart(&pfad).map(|art| (pfad, art))).collect()
    }

    /// Kopiert ein Bild oder Video in den Ordner des Bildschirmschoners.
    /// Die Ursprungsdatei bleibt unberührt.
    pub fn uebernimm_schoner_bild(&self, quelle: &Path) -> Ergebnis<PathBuf> {
        if !quelle.is_file() || medienart(quelle).is_none() {
            return Err(Fehler::KeinBild(quelle.to_path_buf()));
        }
        self.stelle_wurzel_sicher()?;
        let ordner = self.schoner_ordner();
        fs::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let stamm = quelle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let ziel = freier_pfad(&ordner, &dateiname(&stamm), &endung(quelle));
        crate::ablage::uebernimm(quelle, &ziel, crate::ablage::Zustand::WieAmPlatz)?;
        crate::effekte::uebernimm(quelle, &ziel);
        Ok(ziel)
    }

    /// Speichert die Effekte zu einem Hintergrund des Hauptmenüs oder einem
    /// eigenen Bild des Bildschirmschoners. Andere Dateien bekommen keine.
    pub fn speichere_effekte(&self, bild: &Path, effekte: Vec<crate::effekte::Effekt>) -> Ergebnis<Vec<crate::effekte::Effekt>> {
        let bekannt = self.schoner_bilder().iter().any(|(p, _)| p == bild) || self.bereiche()?.iter().flat_map(|b| b.menue_hintergruende()).any(|h| h.pfad == bild);
        if !bekannt {
            return Err(Fehler::KeinHintergrund);
        }
        crate::effekte::speichere(bild, effekte)
    }

    /// Verschiebt ein eigenes Bild des Bildschirmschoners in den Papierkorb.
    pub fn loesche_schoner_bild(&self, pfad: &Path) -> Ergebnis<String> {
        if pfad.parent() != Some(self.schoner_ordner().as_path()) || !pfad.is_file() {
            return Err(Fehler::NichtLoeschbar);
        }
        self.wirf_weg(pfad, Art::Schonerbild)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigene_bilder_uebernehmen_und_loeschen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        assert!(daten.schoner_bilder().is_empty());
        let quelle = tmp.path().join("Nacht über dem Reich.JPG");
        fs::write(&quelle, b"bild").unwrap();
        fs::write(tmp.path().join("notiz.txt"), b"x").unwrap();
        assert!(matches!(daten.uebernimm_schoner_bild(&tmp.path().join("notiz.txt")), Err(Fehler::KeinBild(_))));

        let erstes = daten.uebernimm_schoner_bild(&quelle).unwrap();
        let zweites = daten.uebernimm_schoner_bild(&quelle).unwrap();
        assert_eq!(erstes.file_name().unwrap(), "Nacht über dem Reich.jpg");
        assert_eq!(zweites.file_name().unwrap(), "Nacht über dem Reich (2).jpg");
        assert!(quelle.is_file(), "das Original bleibt, wo es ist");
        assert_eq!(daten.schoner_bilder().len(), 2);

        assert!(matches!(daten.loesche_schoner_bild(&quelle), Err(Fehler::NichtLoeschbar)));
        let id = daten.loesche_schoner_bild(&erstes).unwrap();
        assert_eq!(daten.schoner_bilder().len(), 1);
        let korb = daten.papierkorb().unwrap();
        assert_eq!((korb[0].art, korb[0].bereich.as_deref()), (Art::Schonerbild, None));
        assert_eq!(daten.stelle_wieder_her(&id).unwrap(), erstes);

        let e = Bildschirmschoner { minuten: 0, ..Default::default() }.bereinigt();
        assert_eq!(e.minuten, MINUTEN_MIN);
        assert_eq!(Bildschirmschoner { minuten: 9999, ..Default::default() }.bereinigt().minuten, MINUTEN_MAX);
    }
}
