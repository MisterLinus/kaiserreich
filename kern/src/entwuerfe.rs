//! Rettungsentwürfe des Editors.
//!
//! Was im Editor noch nicht gespeichert ist, liegt hier, damit es einen
//! Absturz oder einen fehlgeschlagenen Speichervorgang übersteht. Die Dateien
//! liegen im Datenordner unter `entwuerfe/<Arbeitsbereich>/<Kennung>.json`
//! und werden in einer verschlüsselten Welt mitverschlüsselt. Ein Entwurf
//! verschwindet erst, wenn der Editor erfolgreich gespeichert hat oder du ihn
//! verwirfst, gleich wie alt er ist. Eine beschädigte Datei lässt sich beiseite
//! legen; gelöscht wird sie nie von selbst.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;

pub const ORDNER: &str = "entwuerfe";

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

    /// Welche Artikel eines Arbeitsbereichs einen Entwurf haben, mit der Zeit
    /// der letzten Änderung in Sekunden, die neuesten zuerst (0.6.10).
    pub fn entwuerfe_in(&self, bereich: &str) -> Ergebnis<Vec<(String, u64)>> {
        // Prüft zugleich den Namen des Arbeitsbereichs.
        let ordner = self.entwurfsdatei(bereich, Kennung::neu().als_str())?.parent().map(PathBuf::from).unwrap_or_default();
        let Ok(dateien) = std::fs::read_dir(&ordner) else { return Ok(Vec::new()) };
        let mut liste: Vec<(String, u64)> = dateien
            .flatten()
            .filter_map(|d| {
                let name = d.file_name().to_string_lossy().into_owned();
                let kennung = Kennung::parse(name.strip_suffix(".json")?).ok()?;
                let am = d.metadata().ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
                Some((kennung.als_str().to_string(), am))
            })
            .collect();
        liste.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Ok(liste)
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

    /// Legt eine beschädigte Entwurfsdatei beiseite: Sie bleibt, wie sie ist,
    /// unter `<Kennung>.beschaedigt-<Zeit>.json` im selben Ordner. Danach ist
    /// Platz für einen neuen Entwurf. Liefert den neuen Ort.
    pub fn lege_entwurf_beiseite(&self, bereich: &str, kennung: &str) -> Ergebnis<Option<PathBuf>> {
        let datei = self.entwurfsdatei(bereich, kennung)?;
        if !datei.is_file() {
            return Ok(None);
        }
        let mut zeit = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let ziel = loop {
            let ziel = datei.with_file_name(format!("{kennung}.beschaedigt-{zeit}.json"));
            if !ziel.exists() {
                break ziel;
            }
            zeit += 1;
        };
        ablage::benenne_um(&datei, &ziel).map_err(Fehler::datei(&datei))?;
        Ok(Some(ziel))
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
    fn auch_ein_alter_entwurf_bleibt_bis_zur_entscheidung() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        daten.merke_entwurf("welt1", "alt000001", "alt").unwrap();
        daten.merke_entwurf("welt1", "neu000001", "neu").unwrap();
        let alt = daten.entwurfsdatei("welt1", "alt000001").unwrap();
        fs::OpenOptions::new().write(true).open(&alt).unwrap().set_modified(SystemTime::now() - std::time::Duration::from_secs(400 * 24 * 60 * 60)).unwrap();
        for k in ["neu000001", "alt000001"] {
            assert!(daten.entwurf_von("welt1", k).unwrap().is_some(), "{k}");
        }
        assert!(alt.is_file());
    }

    #[test]
    fn eine_beschaedigte_datei_wird_beiseitegelegt_und_nie_geloescht() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        assert_eq!(daten.lege_entwurf_beiseite("welt1", "kaiser001").unwrap(), None);
        let datei = daten.entwurfsdatei("welt1", "kaiser001").unwrap();
        fs::create_dir_all(datei.parent().unwrap()).unwrap();
        let mut orte = Vec::new();
        for kaputt in [&[0xff, 0xfe, 0x00][..], &[0xff, 0x01][..]] {
            fs::write(&datei, kaputt).unwrap();
            assert!(daten.entwurf_von("welt1", "kaiser001").is_err());
            let ziel = daten.lege_entwurf_beiseite("welt1", "kaiser001").unwrap().unwrap();
            assert_eq!(fs::read(&ziel).unwrap(), kaputt, "der Inhalt bleibt, wie er war");
            assert!(!datei.exists());
            orte.push(ziel);
        }
        assert_ne!(orte[0], orte[1], "keine verdrängt die andere");
        // Danach geht es normal weiter, und die beiseitegelegten bleiben.
        daten.merke_entwurf("welt1", "kaiser001", "neu").unwrap();
        daten.vergiss_entwurf("welt1", "kaiser001").unwrap();
        assert!(orte.iter().all(|o| o.is_file()));
        assert!(daten.lege_entwurf_beiseite("../boese", "kaiser001").is_err());
    }

    #[test]
    fn liste_nennt_nur_entwuerfe() {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Datenordner::neu(tmp.path().join("Daten"));
        assert!(ordner.entwuerfe_in("welt").unwrap().is_empty());
        ordner.merke_entwurf("welt", "anna00001", "{}").unwrap();
        ordner.merke_entwurf("anders", "bert00001", "{}").unwrap();
        std::fs::write(ordner.wurzel.join("entwuerfe/welt/anna00001.beschaedigt-1.json"), "x").unwrap();
        assert_eq!(ordner.entwuerfe_in("welt").unwrap().into_iter().map(|e| e.0).collect::<Vec<_>>(), ["anna00001"]);
        assert!(ordner.entwuerfe_in("../welt").is_err());
    }
}
