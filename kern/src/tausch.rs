//! Viele Dateien eines Datenordners in einem Zug austauschen, etwa beim
//! Zurückspielen einer Sicherung.
//!
//! Erst wird alles Neue vollständig in einen Nebenordner geschrieben. Geht
//! dabei etwas schief, etwa weil der Stick voll ist, bleibt der
//! Datenordner unberührt. Erst danach wird getauscht: Was weichen muss,
//! wandert in einen zweiten Nebenordner, das Neue an seinen Platz. Beides
//! sind nur Umbenennungen auf demselben Datenträger. Scheitert eine davon,
//! wird alles Getauschte zurückgestellt. Gemischte Stände gibt es so nicht.
//!
//! Die Nebenordner liegen unter `.app` im Datenordner. Dieser Ordner kommt
//! in keine Sicherung und keinen Export.

use std::fs;
use std::path::{Path, PathBuf};

use crate::ablage;
use crate::archiv;
use crate::fehler::{Ergebnis, Fehler};

const VORSATZ: &str = "tausch-";

pub(crate) struct Tausch {
    wurzel: PathBuf,
    ordner: PathBuf,
}

impl Tausch {
    /// Legt die Nebenordner an. Reste eines früheren, abgebrochenen
    /// Tauschs, in denen nichts Verdrängtes liegt, räumt er dabei weg.
    pub(crate) fn beginne(wurzel: &Path) -> Ergebnis<Self> {
        let app = wurzel.join(".app");
        for alt in fs::read_dir(&app).into_iter().flatten().flatten() {
            let name = alt.file_name().to_string_lossy().into_owned();
            let verdraengt = alt.path().join("alt");
            let leer = archiv::sammle(&verdraengt, &|_| false).map(|d| d.is_empty()).unwrap_or(false);
            if name.starts_with(VORSATZ) && leer {
                let _ = fs::remove_dir_all(alt.path());
            }
        }
        let ordner = app.join(format!("{VORSATZ}{}", crate::kennung::AbsatzId::neu()));
        fs::create_dir_all(ordner.join("neu")).map_err(Fehler::datei(&ordner))?;
        Ok(Self { wurzel: wurzel.to_path_buf(), ordner })
    }

    /// Wohin das Neue geschrieben wird, bevor es an seinen Platz kommt.
    pub(crate) fn neu(&self) -> PathBuf {
        self.ordner.join("neu")
    }

    /// Wohin eine Datei mit diesem Pfad ab dem Datenordner vorher kommt.
    pub(crate) fn platz(&self, rel: &str) -> PathBuf {
        self.neu().join(rel)
    }

    /// Tauscht: Alles unter [`Tausch::neu`] kommt an seinen Platz im
    /// Datenordner, und die Dateien in `entfernen` verschwinden. Scheitert
    /// ein Schritt, ist danach alles wie vorher.
    pub(crate) fn vollziehe(self, entfernen: &[String]) -> Ergebnis<()> {
        let neu = archiv::sammle(&self.neu(), &|_| false)?;
        let alt_ordner = self.ordner.join("alt");
        let mut weg: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut her: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut tausche = || -> Ergebnis<()> {
            let raus = entfernen.iter().map(String::as_str).chain(neu.iter().map(|d| d.rel.as_str()));
            for rel in raus {
                let hier = self.wurzel.join(rel);
                let dort = alt_ordner.join(rel);
                if !hier.is_file() || dort.exists() {
                    continue;
                }
                if let Some(o) = dort.parent() {
                    fs::create_dir_all(o).map_err(Fehler::datei(o))?;
                }
                ablage::probe_scheitern().and_then(|_| fs::rename(&hier, &dort)).map_err(Fehler::datei(&hier))?;
                weg.push((hier, dort));
            }
            for d in &neu {
                let hier = self.wurzel.join(&d.rel);
                if let Some(o) = hier.parent() {
                    fs::create_dir_all(o).map_err(Fehler::datei(o))?;
                }
                ablage::probe_scheitern().and_then(|_| fs::rename(&d.pfad, &hier)).map_err(Fehler::datei(&hier))?;
                her.push((d.pfad.clone(), hier));
            }
            Ok(())
        };
        let ergebnis = tausche();
        ablage::vermerke_aenderung();
        if let Err(fehler) = ergebnis {
            // Zurück auf den Stand von vorher, in umgekehrter Reihenfolge.
            for (dort, hier) in her.iter().rev() {
                let _ = fs::rename(hier, dort);
            }
            for (hier, dort) in weg.iter().rev() {
                let _ = fs::rename(dort, hier);
            }
            return Err(fehler);
        }
        let _ = fs::remove_dir_all(&self.ordner);
        // Hat erst der Tausch den Ordner .app angelegt, verschwindet er wieder.
        if let Some(app) = self.ordner.parent() {
            let _ = fs::remove_dir(app);
        }
        Ok(())
    }
}

impl Drop for Tausch {
    /// Ein Tausch, der nicht vollzogen wurde, hinterlässt nichts. Nach einem
    /// gescheiterten bleibt das Verdrängte liegen, falls das Zurückstellen
    /// selbst nicht ganz gelang.
    fn drop(&mut self) {
        let alt = self.ordner.join("alt");
        let leer = archiv::sammle(&alt, &|_| false).map(|d| d.is_empty()).unwrap_or(true);
        if leer {
            let _ = fs::remove_dir_all(&self.ordner);
        // Hat erst der Tausch den Ordner .app angelegt, verschwindet er wieder.
        if let Some(app) = self.ordner.parent() {
            let _ = fs::remove_dir(app);
        }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lies(p: &Path) -> String {
        fs::read_to_string(p).unwrap()
    }

    #[test]
    fn tauscht_alles_oder_nichts() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("Daten");
        fs::create_dir_all(w.join("a")).unwrap();
        fs::write(w.join("a/eins.md"), "alt eins").unwrap();
        fs::write(w.join("a/zwei.md"), "alt zwei").unwrap();
        fs::write(w.join("weg.md"), "verschwindet").unwrap();

        // Scheitert der Tausch mittendrin, ist alles wie vorher.
        let t = Tausch::beginne(&w).unwrap();
        fs::create_dir_all(t.platz("a")).unwrap();
        fs::write(t.platz("a/eins.md"), "neu eins").unwrap();
        fs::write(t.platz("a/zwei.md"), "neu zwei").unwrap();
        fs::write(t.platz("drei.md"), "neu drei").unwrap();
        ablage::scheitere_nach(Some(4));
        assert!(t.vollziehe(&["weg.md".into()]).is_err());
        ablage::scheitere_nach(None);
        assert_eq!(lies(&w.join("a/eins.md")), "alt eins");
        assert_eq!(lies(&w.join("a/zwei.md")), "alt zwei");
        assert_eq!(lies(&w.join("weg.md")), "verschwindet");
        assert!(!w.join("drei.md").exists());

        // Gelingt er, liegt das Neue da und nichts bleibt zurück.
        let t = Tausch::beginne(&w).unwrap();
        fs::create_dir_all(t.platz("a")).unwrap();
        fs::write(t.platz("a/eins.md"), "neu eins").unwrap();
        fs::write(t.platz("drei.md"), "neu drei").unwrap();
        t.vollziehe(&["weg.md".into()]).unwrap();
        assert_eq!(lies(&w.join("a/eins.md")), "neu eins");
        assert_eq!(lies(&w.join("a/zwei.md")), "alt zwei");
        assert_eq!(lies(&w.join("drei.md")), "neu drei");
        assert!(!w.join("weg.md").exists());
        assert!(!w.join(".app").exists(), "keine Nebenordner bleiben zurück");
    }
}
