//! Alte Ordner übernehmen (0.5.2).
//!
//! Bis 0.5.1 blieben Artikel manchmal in einem Ordner ohne Arbeitsbereich
//! liegen, wenn ein PC umbenannte oder löschte, während ein anderer schrieb.
//! Die App zeigt solche Ordner nirgends. Hier findet sie sie und legt ihre
//! Dateien auf Wunsch in einen Arbeitsbereich. Es geht nichts verloren: Gibt
//! es einen Artikel zweimal, gilt die neuere Fassung mit der engeren
//! Sichtbarkeit beider, die ältere liegt bei den ersetzten.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::ablage;
use crate::archiv;
use crate::artikel::{Artikel, mit_engerer_sicht};
use crate::dateiname::freier_pfad;
use crate::datenordner::{ARBEITSBEREICH_DATEI, Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};

const ARTIKEL: &str = "artikel";

/// Ein Ordner mit Artikeln, die kein Arbeitsbereich zeigt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AlterOrdner {
    pub ordner: String,
    pub artikel: usize,
    /// Kennung des Arbeitsbereichs, zu dem er wohl gehört.
    pub vorschlag: Option<String>,
}

/// Was beim Übernehmen geschähe oder geschah.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Ordneruebernahme {
    /// Artikel, die es im Arbeitsbereich noch nicht gibt.
    pub neu: usize,
    /// Der alte Ordner hat die neuere Fassung.
    pub neuer: usize,
    /// Der Arbeitsbereich hat die neuere Fassung.
    pub aelter: usize,
    pub gleich: usize,
    /// Andere Dateien, etwa Bilder, die hinzukommen.
    pub andere: usize,
}

struct Fassung {
    pfad: PathBuf,
    text: String,
    artikel: Artikel,
}

fn ist_text_artikel(rel: &str) -> bool {
    rel.starts_with("artikel/") && rel.ends_with(".md")
}

fn lies_fassungen(ordner: &Path) -> Ergebnis<BTreeMap<String, Fassung>> {
    let mut aus = BTreeMap::new();
    for d in archiv::sammle(&ordner.join(ARTIKEL), &|_| false)?.into_iter().filter(|d| d.rel.ends_with(".md")) {
        let text = ablage::lies_text(&d.pfad)?;
        if let Ok(artikel) = Artikel::lies(&text) {
            aus.insert(artikel.kopf.id.to_string(), Fassung { pfad: d.pfad, text, artikel });
        }
    }
    Ok(aus)
}

impl Datenordner {
    /// Ordner, deren Arbeitsbereich noch lebt. Liegt einer doppelt da, gilt
    /// der mit den neueren Angaben; der andere ist ein alter Ordner.
    fn geltende_bereiche(&self) -> Ergebnis<(Vec<Arbeitsbereich>, BTreeSet<String>)> {
        let mut gelten: BTreeMap<String, Arbeitsbereich> = BTreeMap::new();
        let mut doppelt = BTreeSet::new();
        let stand = |b: &Arbeitsbereich| std::fs::metadata(b.ordner.join(ARBEITSBEREICH_DATEI)).and_then(|m| m.modified()).ok();
        for b in self.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
            let id = b.angaben.id.to_string();
            let weicht = match gelten.remove(&id) {
                Some(a) if stand(&a) >= stand(&b) => {
                    gelten.insert(id, a);
                    Some(b)
                }
                vorher => {
                    gelten.insert(id, b);
                    vorher
                }
            };
            doppelt.extend(weicht.map(|w| w.ordnername()));
        }
        Ok((gelten.into_values().collect(), doppelt))
    }

    pub fn verwaiste_ordner(&self) -> Ergebnis<Vec<AlterOrdner>> {
        if !self.wurzel.is_dir() {
            return Ok(Vec::new());
        }
        let (bereiche, doppelt) = self.geltende_bereiche()?;
        let mut gefunden = Vec::new();
        for e in std::fs::read_dir(&self.wurzel).map_err(Fehler::datei(&self.wurzel))?.flatten() {
            let (pfad, ordner) = (e.path(), e.file_name().to_string_lossy().into_owned());
            // Beschädigte Angaben zeigt die App schon als Fehler am Arbeitsbereich.
            let bekannt = pfad.join(ARBEITSBEREICH_DATEI).exists() && !doppelt.contains(&ordner);
            if bekannt || ordner == crate::papierkorb::ORDNER || !pfad.join(ARTIKEL).is_dir() {
                continue;
            }
            let artikel = archiv::sammle(&pfad.join(ARTIKEL), &|_| false)?.iter().filter(|d| d.rel.ends_with(".md")).count();
            if artikel > 0 {
                gefunden.push((ordner, pfad, artikel));
            }
        }
        if gefunden.is_empty() {
            return Ok(Vec::new());
        }
        // Dieselben Artikel verraten, wohin ein Ordner gehört.
        let mut kennungen = Vec::new();
        for b in &bereiche {
            kennungen.push((b.angaben.id.to_string(), lies_fassungen(&b.ordner)?.into_keys().collect::<BTreeSet<_>>()));
        }
        let mut aus = Vec::new();
        for (ordner, pfad, artikel) in gefunden {
            let hier: BTreeSet<String> = lies_fassungen(&pfad)?.into_keys().collect();
            let vorschlag = Arbeitsbereich::lies(&pfad).ok().map(|b| b.angaben.id.to_string()).or_else(|| {
                kennungen.iter().map(|(id, da)| (da.intersection(&hier).count(), id)).filter(|(n, _)| *n > 0).max().map(|(_, id)| id.clone())
            });
            aus.push(AlterOrdner { ordner, artikel, vorschlag });
        }
        aus.sort_by(|a, b| a.ordner.cmp(&b.ordner));
        Ok(aus)
    }

    /// Übernimmt einen alten Ordner in einen Arbeitsbereich. Ohne `zeit` nur
    /// die Vorschau: Dann ändert sich nichts. Bricht es ab, macht ein zweiter
    /// Aufruf dort weiter.
    pub fn uebernimm_alten_ordner(&self, ordner: &str, bereich: &str, zeit: Option<u64>) -> Ergebnis<Ordneruebernahme> {
        if !self.verwaiste_ordner()?.iter().any(|a| a.ordner == ordner) {
            return Err(Fehler::OrdnerFehlt(ordner.to_string()));
        }
        let (bereiche, _) = self.geltende_bereiche()?;
        let ziel = bereiche.into_iter().find(|b| b.angaben.id.to_string() == bereich).ok_or(Fehler::BereichFehlt)?;
        let quelle = self.wurzel.join(ordner);
        let mut da = lies_fassungen(&ziel.ordner)?;
        let mut u = Ordneruebernahme::default();
        for d in archiv::sammle(&quelle, &|_| false)? {
            if d.rel == ARBEITSBEREICH_DATEI {
                continue;
            }
            let platz = ziel.ordner.join(&d.rel);
            let text = if ist_text_artikel(&d.rel) { Some(ablage::lies_text(&d.pfad)?) } else { None };
            let artikel = text.as_deref().and_then(|t| Artikel::lies(t).ok());
            if let (Some(alt), Some(artikel)) = (&text, artikel) {
                let id = artikel.kopf.id.to_string();
                match da.get(&id) {
                    None => {
                        u.neu += 1;
                        let pfad = if zeit.is_some() { verschiebe(&d.pfad, &platz)? } else { d.pfad };
                        // Liegt er im alten Ordner noch einmal, zählt er gegen diese Fassung.
                        da.insert(id, Fassung { pfad, text: alt.clone(), artikel });
                    }
                    Some(f) if f.text == *alt => {
                        u.gleich += 1;
                        if zeit.is_some() {
                            entferne(&d.pfad)?;
                        }
                    }
                    Some(f) => {
                        let neuer = artikel.kopf.geaendert > f.artikel.kopf.geaendert;
                        *if neuer { &mut u.neuer } else { &mut u.aelter } += 1;
                        if let Some(zeit) = zeit {
                            let (gilt, weicht) = if neuer { (alt, &f.text) } else { (&f.text, alt) };
                            self.sichere_ersetzt(&f.pfad, weicht.as_bytes(), zeit)?;
                            let eng = mit_engerer_sicht(gilt, weicht);
                            if neuer || eng.is_some() {
                                ablage::schreibe_atomar(&f.pfad, eng.as_ref().unwrap_or(gilt).as_bytes())?;
                            }
                            entferne(&d.pfad)?;
                        }
                    }
                }
            } else if !platz.exists() {
                u.andere += 1;
                if zeit.is_some() {
                    verschiebe(&d.pfad, &platz)?;
                }
            } else if let Some(zeit) = zeit {
                let alt = ablage::lies_bytes(&d.pfad)?;
                if alt != ablage::lies_bytes(&platz)? {
                    self.sichere_ersetzt(&platz, &alt, zeit)?;
                }
                entferne(&d.pfad)?;
            }
        }
        if zeit.is_some() {
            let angaben = quelle.join(ARBEITSBEREICH_DATEI);
            if angaben.is_file() {
                entferne(&angaben)?;
            }
            super::raeume_leeren_ordner(&quelle);
        }
        Ok(u)
    }

    fn sichere_ersetzt(&self, pfad: &Path, bytes: &[u8], zeit: u64) -> Ergebnis<()> {
        let rel = pfad.strip_prefix(&self.wurzel).unwrap_or(pfad).to_string_lossy().replace('\\', "/");
        self.lege_beiseite(crate::kennung::Kennung::neu().to_string(), &rel, bytes, zeit, true)
    }
}

/// Gibt, wo die Datei jetzt liegt.
fn verschiebe(von: &Path, nach: &Path) -> Ergebnis<PathBuf> {
    let eltern = nach.parent().unwrap_or(nach);
    crate::platte::create_dir_all(eltern).map_err(Fehler::datei(eltern))?;
    let teil = |t: Option<&std::ffi::OsStr>| t.unwrap_or_default().to_string_lossy().into_owned();
    let platz = if nach.exists() { freier_pfad(eltern, &teil(nach.file_stem()), &teil(nach.extension())) } else { nach.to_path_buf() };
    ablage::vermerke_aenderung();
    ablage::benenne_um(von, &platz).map_err(Fehler::datei(von))?;
    Ok(platz)
}

fn entferne(pfad: &Path) -> Ergebnis<()> {
    ablage::entferne(pfad).map_err(Fehler::datei(pfad))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::Art;

    fn text(id: &str, tag: u8, sicht: &str, inhalt: &str) -> String {
        format!("---\nkaiserreich: 1\nid: {id}\ntitel: Hafen\ntyp: welt\nsicht: {sicht}\nerstellt: \"2026-01-01T00:00:00Z\"\ngeaendert: \"2026-01-0{tag}T00:00:00Z\"\n---\n\n<!--^gr0001-->\n{inhalt}\n")
    }

    fn lege(d: &Datenordner, rel: &str, inhalt: &str) {
        let p = d.wurzel.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, inhalt).unwrap();
    }

    fn lies(d: &Datenordner, rel: &str) -> String {
        std::fs::read_to_string(d.wurzel.join(rel)).unwrap()
    }

    #[test]
    fn uebernimmt_alles_und_verliert_nichts() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path());
        let reich = d.lege_arbeitsbereich_an("Reich", Art::Welt).unwrap().angaben.id.to_string();
        d.lege_arbeitsbereich_an("Anderes", Art::Welt).unwrap();
        assert!(d.verwaiste_ordner().unwrap().is_empty());
        lege(&d, "Reich/artikel/Hafen.md", &text("hafen0001", 2, "alle", "Reich zwei"));
        lege(&d, "Reich/artikel/Turm.md", &text("turm00001", 5, "alle", "Reich fünf"));
        lege(&d, "Reich/artikel/Gleich.md", &text("gleich001", 2, "alle", "Gleich"));
        lege(&d, "Reich/medien/a.png", "bild");
        // Derselbe Dateiname, aber ein anderer Artikel.
        lege(&d, "Reich/artikel/Neu.md", &text("anderer01", 2, "alle", "Anderer"));
        lege(&d, "Welt/artikel/Hafen.md", &text("hafen0001", 4, "alle", "Welt vier"));
        lege(&d, "Welt/artikel/Turm.md", &text("turm00001", 3, "spielleiter", "Welt drei"));
        lege(&d, "Welt/artikel/Gleich.md", &text("gleich001", 2, "alle", "Gleich"));
        lege(&d, "Welt/artikel/Neu.md", &text("neu000001", 2, "alle", "Neu"));
        lege(&d, "Welt/medien/a.png", "anderes bild");
        lege(&d, "Welt/medien/b.png", "b");
        // Kein Artikel, kein alter Ordner.
        lege(&d, "Sonstiges/notiz.txt", "x");

        let alte = d.verwaiste_ordner().unwrap();
        assert_eq!(alte, [AlterOrdner { ordner: "Welt".into(), artikel: 4, vorschlag: Some(reich.clone()) }]);
        let soll = Ordneruebernahme { neu: 1, neuer: 1, aelter: 1, gleich: 1, andere: 1 };
        assert_eq!(d.uebernimm_alten_ordner("Welt", &reich, None).unwrap(), soll);
        assert_eq!(d.verwaiste_ordner().unwrap(), alte, "die Vorschau ändert nichts");
        assert!(d.geraete_ersetzt().is_empty());

        assert_eq!(d.uebernimm_alten_ordner("Welt", &reich, Some(7)).unwrap(), soll);
        assert!(!d.wurzel.join("Welt").exists());
        assert!(lies(&d, "Reich/artikel/Hafen.md").contains("Welt vier"));
        let turm = lies(&d, "Reich/artikel/Turm.md");
        assert!(turm.contains("Reich fünf") && turm.contains("spielleiter"), "die engere Sichtbarkeit bleibt: {turm}");
        assert!(lies(&d, "Reich/artikel/Neu.md").contains("Anderer"));
        assert!(lies(&d, "Reich/artikel/Neu (2).md").contains("Neu"));
        assert_eq!(lies(&d, "Reich/medien/a.png"), "bild");
        assert_eq!(lies(&d, "Reich/medien/b.png"), "b");
        let mut ersetzt: Vec<_> = d.geraete_ersetzt().into_iter().map(|e| (e.pfad, lies(&d, &e.ablage))).collect();
        ersetzt.sort();
        assert_eq!(ersetzt.len(), 3);
        assert!(ersetzt[0].0 == "Reich/artikel/Hafen.md" && ersetzt[0].1.contains("Reich zwei"));
        assert!(ersetzt[1].0 == "Reich/artikel/Turm.md" && ersetzt[1].1.contains("Welt drei"));
        assert_eq!(ersetzt[2], ("Reich/medien/a.png".into(), "anderes bild".into()));
        assert!(d.verwaiste_ordner().unwrap().is_empty());
    }

    #[test]
    fn nimmt_nur_wirklich_alte_ordner() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path());
        let id = d.lege_arbeitsbereich_an("Reich", Art::Welt).unwrap().angaben.id.to_string();
        lege(&d, "Reich/artikel/Hafen.md", &text("hafen0001", 2, "alle", "x"));
        for falsch in ["Reich", "..", "gibt es nicht"] {
            assert!(d.uebernimm_alten_ordner(falsch, &id, Some(1)).is_err(), "{falsch}");
        }
        assert!(d.wurzel.join("Reich/artikel/Hafen.md").is_file());
    }

    /// Nur der Unterordner mit den Artikeln, einer davon zweimal: Im
    /// Arbeitsbereich steht danach jeder einmal.
    #[test]
    fn ein_artikel_kommt_nicht_doppelt_an() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path());
        let id = d.lege_arbeitsbereich_an("Reich", Art::Welt).unwrap().angaben.id.to_string();
        lege(&d, "Reich/artikel/Hafen.md", &text("hafen0001", 2, "alle", "x"));
        lege(&d, "Alt/artikel/Hafen.md", &text("hafen0001", 2, "alle", "x"));
        lege(&d, "Alt/artikel/Turm.md", &text("turm00001", 2, "spielleiter", "alt"));
        lege(&d, "Alt/artikel/Turm (2).md", &text("turm00001", 5, "alle", "neu"));
        let vorschau = d.uebernimm_alten_ordner("Alt", &id, None).unwrap();
        let u = d.uebernimm_alten_ordner("Alt", &id, Some(1)).unwrap();
        assert_eq!(vorschau, u);
        assert_eq!((u.neu, u.neuer + u.aelter, u.gleich), (1, 1, 1));
        let bereich = d.arbeitsbereich(&id).unwrap();
        assert_eq!(std::fs::read_dir(bereich.ordner.join("artikel")).unwrap().count(), 2);
        let turm = lies_fassungen(&bereich.ordner).unwrap().remove("turm00001").unwrap();
        assert!(turm.text.contains("neu") && turm.text.contains("spielleiter"), "{}", turm.text);
        assert_eq!(d.geraete_ersetzt().len(), 1);
        assert!(!d.wurzel.join("Alt").exists());
    }

    /// Bis 0.5.1 konnte derselbe Arbeitsbereich unter zwei Namen daliegen.
    #[test]
    fn doppelter_bereich_ist_der_mit_den_aelteren_angaben() {
        let tmp = tempfile::tempdir().unwrap();
        let d = Datenordner::neu(tmp.path());
        let id = d.lege_arbeitsbereich_an("Reich", Art::Welt).unwrap().angaben.id.to_string();
        lege(&d, "Alt/artikel/Hafen.md", &text("hafen0001", 2, "alle", "x"));
        std::fs::copy(d.wurzel.join("Reich/arbeitsbereich.toml"), d.wurzel.join("Alt/arbeitsbereich.toml")).unwrap();
        let f = std::fs::File::options().write(true).open(d.wurzel.join("Alt/arbeitsbereich.toml")).unwrap();
        f.set_modified(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000)).unwrap();
        drop(f);
        assert_eq!(d.verwaiste_ordner().unwrap(), [AlterOrdner { ordner: "Alt".into(), artikel: 1, vorschlag: Some(id.clone()) }]);
        d.uebernimm_alten_ordner("Alt", &id, Some(1)).unwrap();
        assert!(!d.wurzel.join("Alt").exists());
        assert_eq!(d.arbeitsbereiche().unwrap().len(), 1);
        assert!(d.wurzel.join("Reich/artikel/Hafen.md").is_file());
    }
}
