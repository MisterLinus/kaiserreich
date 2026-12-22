//! Wo welches Bild benutzt wird.
//!
//! Durchsucht alle Textdateien eines Arbeitsbereichs (Artikel, Stammbäume,
//! Kalender, Einstellungen) nach Pfaden, die auf ein Bild im Medienordner
//! zeigen. Es wird nur gelesen; gelöscht oder geändert wird nichts.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::Serialize;

use super::Wiki;
use crate::archiv;
use crate::fehler::Ergebnis;

const BILDENDUNGEN: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "svg", "avif", "bmp"];

/// Eine Stelle, an der ein Bild benutzt wird.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, PartialOrd, Ord)]
pub struct Stelle {
    pub titel: String,
    /// Bei einem Artikel seine Kennung, sonst nichts.
    pub kennung: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bildverwendung {
    /// Pfad im Medienordner.
    pub bild: String,
    pub stellen: Vec<Stelle>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct Bildverwendungen {
    /// So viele Bilder liegen im Medienordner.
    pub bilder: usize,
    pub benutzt: Vec<Bildverwendung>,
    /// Bilder, die nirgends vorkommen, mit ihrer Größe in Byte.
    pub unbenutzt: Vec<(String, u64)>,
}

impl Bildverwendungen {
    /// Wo dieses eine Bild benutzt wird.
    pub fn von(&self, bild: &str) -> Vec<Stelle> {
        let bild = normalisiere(bild);
        self.benutzt.iter().find(|b| b.bild == bild).map(|b| b.stellen.clone()).unwrap_or_default()
    }
}

/// Musik und Videos, die neben Bildern im Medienordner liegen können.
const WEITERE_MEDIEN: &[&str] = &["mp3", "ogg", "wav", "flac", "m4a", "mp4", "webm", "mov", "m4v"];

/// Alle Pfade im Text, die auf eine Mediendatei zeigen (Bild, Musik, Video),
/// so geschrieben wie im Medienordner. Für das Spielerpaket (Schritt 10).
pub(crate) fn medienpfade(text: &str) -> Vec<String> {
    let grenze = |c: char| c.is_whitespace() || "\"'()[]<>=,;|`*".contains(c);
    let ist_medium = |w: &str| {
        ist_bild(w) || Path::new(w).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).is_some_and(|e| WEITERE_MEDIEN.contains(&e.as_str()))
    };
    let mut aus = Vec::new();
    for wort in text.split(grenze) {
        let wort = wort.trim_start_matches(':').trim_end_matches(['.', ':']);
        if !wort.is_empty() && ist_medium(wort) {
            aus.push(normalisiere(wort));
        }
    }
    aus
}

pub(super) fn ist_bild(pfad: &str) -> bool {
    Path::new(pfad).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).is_some_and(|e| BILDENDUNGEN.contains(&e.as_str()))
}

/// Macht aus einer Fundstelle einen Pfad im Medienordner.
fn normalisiere(roh: &str) -> String {
    let mut p = roh.trim().replace('\\', "/").replace("%20", " ");
    while p.contains("//") {
        p = p.replace("//", "/");
    }
    while let Some(rest) = p.strip_prefix("./") {
        p = rest.to_string();
    }
    p.strip_prefix("medien/").map(str::to_string).unwrap_or(p)
}

/// Alle Zeichenfolgen im Text, die wie ein Bildpfad aussehen.
fn bildpfade(text: &str) -> Vec<String> {
    let grenze = |c: char| c.is_whitespace() || "\"'()[]<>=,;|`*".contains(c);
    let mut aus = Vec::new();
    for wort in text.split(grenze) {
        // YAML schreibt `bild: pfad`; ein Doppelpunkt am Anfang gehört nicht dazu.
        let wort = wort.trim_start_matches(':').trim_end_matches(['.', ':']);
        if !wort.is_empty() && ist_bild(wort) {
            aus.push(normalisiere(wort));
        }
    }
    aus
}

impl Wiki<'_> {
    /// Wo welches Bild des Medienordners benutzt wird. `bereich` ist der
    /// Ordner des Arbeitsbereichs; alle Textdateien darin werden gelesen.
    pub fn bildverwendungen(&self, bereich: &Path) -> Ergebnis<Bildverwendungen> {
        let medien_rel = self.medien.strip_prefix(bereich).ok().map(|p| p.to_string_lossy().replace('\\', "/"));
        let bilder: Vec<archiv::Datei> = archiv::sammle(self.medien, &|_| false)?.into_iter().filter(|d| ist_bild(&d.rel)).collect();
        let nach_datei: HashMap<std::path::PathBuf, (&str, &str)> = self
            .verzeichnis
            .eintraege()
            .map(|e| (self.verzeichnis.ordner().join(&e.datei), (e.titel.as_str(), e.kennung.als_str())))
            .collect();
        let texte = archiv::sammle(bereich, &|rel| medien_rel.as_deref() == Some(rel))?;
        let mut stellen: BTreeMap<String, Vec<Stelle>> = BTreeMap::new();
        for t in texte.iter().filter(|t| t.ist_text()) {
            let Ok(text) = crate::ablage::lies_text(&t.pfad) else { continue };
            let stelle = match nach_datei.get(&t.pfad) {
                Some((titel, kennung)) => Stelle { titel: titel.to_string(), kennung: Some(kennung.to_string()) },
                None => Stelle { titel: t.rel.clone(), kennung: None },
            };
            for pfad in bildpfade(&text) {
                let liste = stellen.entry(pfad).or_default();
                if !liste.contains(&stelle) {
                    liste.push(stelle.clone());
                }
            }
        }
        let mut aus = Bildverwendungen { bilder: bilder.len(), ..Default::default() };
        for b in bilder {
            match stellen.remove(&b.rel) {
                Some(mut s) => {
                    s.sort();
                    aus.benutzt.push(Bildverwendung { bild: b.rel, stellen: s });
                }
                None => aus.unbenutzt.push((b.rel, b.groesse)),
            }
        }
        Ok(aus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn findet_bildpfade_in_allen_schreibweisen() {
        let text = "bild: kanka/eins.webp\n![Karte](karten/Groß%20Reich.png) und <img data-medien=\"medien/drei.JPG\">\nrahmen = 'rahmen\\\\vier.png'\nkein bild.md";
        assert_eq!(bildpfade(text), vec!["kanka/eins.webp", "karten/Groß Reich.png", "drei.JPG", "rahmen/vier.png"]);
    }
}
