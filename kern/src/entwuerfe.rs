//! Rettungsentwürfe des Editors.
//!
//! Was im Editor noch nicht gespeichert ist, liegt hier, damit es einen
//! Absturz oder einen fehlgeschlagenen Speichervorgang übersteht. Die Dateien
//! liegen im Datenordner unter `entwuerfe/<Arbeitsbereich>/<Kennung>.json`
//! und werden in einer verschlüsselten Welt mitverschlüsselt. Ein Entwurf
//! verschwindet erst, wenn der Editor erfolgreich gespeichert hat oder du ihn
//! verwirfst. Ältere als 30 Tage räumt die App weg.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;

pub const ORDNER: &str = "entwuerfe";
const HALTBAR: Duration = Duration::from_secs(30 * 24 * 60 * 60);

impl Datenordner {
    fn entwurfsdatei(&self, bereich: &str, kennung: &str) -> Ergebnis<PathBuf> {
        let kennung = Kennung::parse(kennung)?;
        if bereich.is_empty() || !bereich.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(Fehler::Fenster { grund: "Unbekannter Arbeitsbereich.".into() });
        }
        Ok(self.wurzel.join(ORDNER).join(bereich).join(format!("{}.json", kennung.als_str())))
    }

    /// Hält einen Entwurf fest. Gleicher Inhalt wird nicht neu geschrieben.
    pub fn merke_entwurf(&self, bereich: &str, kennung: &str, inhalt: &str) -> Ergebnis<()> {
        let datei = self.entwurfsdatei(bereich, kennung)?;
        if ablage::lies_text(&datei).is_ok_and(|alt| alt == inhalt) {
            return Ok(());
        }
        ablage::schreibe_atomar(&datei, inhalt.as_bytes())
    }

    /// Der festgehaltene Entwurf, falls es einen gibt.
    pub fn entwurf_von(&self, bereich: &str, kennung: &str) -> Ergebnis<Option<String>> {
        let datei = self.entwurfsdatei(bereich, kennung)?;
        if !datei.is_file() {
            return Ok(None);
        }
        ablage::lies_text(&datei).map(Some)
    }

    /// Vergisst einen Entwurf, etwa nach erfolgreichem Speichern.
    pub fn vergiss_entwurf(&self, bereich: &str, kennung: &str) -> Ergebnis<()> {
        let datei = self.entwurfsdatei(bereich, kennung)?;
        if datei.is_file() {
            ablage::entferne(&datei).map_err(Fehler::datei(&datei))?;
        }
        if let Some(ordner) = datei.parent() {
            let _ = crate::platte::remove_dir(ordner);
            if let Some(oben) = ordner.parent() {
                let _ = crate::platte::remove_dir(oben);
            }
        }
        Ok(())
    }

    /// Räumt Entwürfe weg, die älter als 30 Tage sind. Liefert, wie viele.
    pub fn raeume_entwuerfe_auf(&self) -> usize {
        let grenze = SystemTime::now().checked_sub(HALTBAR).unwrap_or(SystemTime::UNIX_EPOCH);
        let Ok(dateien) = crate::archiv::sammle(&self.wurzel.join(ORDNER), &|_| false) else { return 0 };
        dateien.into_iter().filter(|d| d.geaendert.is_some_and(|z| z < grenze)).filter(|d| ablage::entferne(&d.pfad).is_ok()).count()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use super::*;

    #[test]
    fn entwurf_merken_holen_vergessen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        assert_eq!(daten.entwurf_von("welt1", "kaiser001").unwrap(), None);
        daten.merke_entwurf("welt1", "kaiser001", "{\"titel\":\"Kaiser\"}").unwrap();
        assert_eq!(daten.entwurf_von("welt1", "kaiser001").unwrap().as_deref(), Some("{\"titel\":\"Kaiser\"}"));
        daten.vergiss_entwurf("welt1", "kaiser001").unwrap();
        assert_eq!(daten.entwurf_von("welt1", "kaiser001").unwrap(), None);
        assert!(!daten.wurzel.join(ORDNER).exists(), "leere Ordner verschwinden");
        assert!(daten.merke_entwurf("../boese", "kaiser001", "x").is_err(), "kein Weg nach draußen");
    }

    #[test]
    fn alte_entwuerfe_verschwinden_nach_30_tagen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        daten.merke_entwurf("welt1", "alt000001", "alt").unwrap();
        daten.merke_entwurf("welt1", "neu000001", "neu").unwrap();
        let alt = daten.entwurfsdatei("welt1", "alt000001").unwrap();
        fs::OpenOptions::new().write(true).open(&alt).unwrap().set_modified(SystemTime::now() - Duration::from_secs(31 * 24 * 60 * 60)).unwrap();
        assert_eq!(daten.raeume_entwuerfe_auf(), 1);
        assert!(daten.entwurf_von("welt1", "alt000001").unwrap().is_none());
        assert!(daten.entwurf_von("welt1", "neu000001").unwrap().is_some());
    }
}
