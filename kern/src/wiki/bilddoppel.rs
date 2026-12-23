//! Bilddoppel (0.4.3): Bilder mit demselben Inhalt, von denen eines nirgends
//! benutzt wird. Sie kommen nur auf Wunsch und gesammelt in den Papierkorb.
//!
//! Im Zweifel bleibt ein Bild liegen: Als benutzt gilt es schon, wenn irgendwo
//! im Datenordner sein Dateiname steht, gleich in welchem Ordner. Und von
//! jedem Inhalt bleibt immer mindestens ein Bild übrig.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};

use super::Wiki;
use super::bilder::ist_bild;
use crate::ablage;
use crate::archiv::{self, Datei};
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::Ergebnis;
use crate::ki::bildangaben;
use crate::ki::ordner::Kiordner;
use crate::papierkorb::ORDNER as PAPIERKORB;

/// Ein überzähliges Bild und das gleiche, das bleibt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bilddoppel {
    /// Pfad im Medienordner.
    pub bild: String,
    pub bleibt: String,
    /// Wo die Datei des bleibenden Bilds liegt, für die Vorschau.
    pub vorschau: String,
    pub groesse: u64,
}

fn dateiname(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

/// Ein Name, der in jedem Text als ein Wort steht.
fn ist_schlicht(name: &str) -> bool {
    name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

fn prozentform(name: &str) -> String {
    name.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02x}") })
        .collect()
}

/// Alle Texte, in denen ein Bild vorkommen kann.
struct Fundtexte {
    worte: HashSet<String>,
    texte: Vec<String>,
}

impl Fundtexte {
    fn nimm(&mut self, text: &str) {
        let text = text.to_lowercase();
        self.worte.extend(text.split(|c: char| !(c.is_ascii_alphanumeric() || "-_.".contains(c))).filter(|w| w.contains('.')).map(|w| w.trim_matches('.').to_string()));
        self.texte.push(text);
    }

    fn enthaelt(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        if ist_schlicht(&name) {
            return self.worte.contains(name.trim_matches('.'));
        }
        let formen = [name.replace(' ', "%20"), prozentform(&name), name];
        self.texte.iter().any(|t| formen.iter().any(|f| t.contains(f.as_str())))
    }
}

/// Was die Spielleitung zu einem Bild angenommen hat, gilt danach für das
/// bleibende. Klemmt das, bleibt alles liegen.
fn ziehe_angaben_um(bereich: &Arbeitsbereich, datenordner: Option<&Path>, doppel: &[Bilddoppel]) -> Ergebnis<()> {
    // Gehört der Ordner der KI einem Arbeitsbereich, gibt es keine Angaben.
    let Some(ordner) = datenordner.and_then(|d| Kiordner::neu(&Datenordner::neu(d)).ok()) else { return Ok(()) };
    let id = &bereich.angaben.id;
    if !ordner.bildangaben(id).exists() {
        return Ok(());
    }
    doppel.iter().try_for_each(|d| bildangaben::uebertrage(&ordner, id, &d.bild, &d.bleibt))
}

impl Wiki<'_> {
    /// Bilder, die es doppelt gibt und die niemand benutzt. `datenordner` ist
    /// der Grundordner aller Arbeitsbereiche: Auch Hauptmenü, Profile und
    /// andere Welten werden nach dem Namen durchsucht. Nur gelesen.
    pub fn bilddoppel(&self, bereich: &Arbeitsbereich, datenordner: Option<&Path>) -> Ergebnis<Vec<Bilddoppel>> {
        let bilder: Vec<Datei> = archiv::sammle(self.medien, &|_| false)?.into_iter().filter(|d| ist_bild(&d.rel)).collect();
        let mut nach_groesse: BTreeMap<u64, Vec<&Datei>> = BTreeMap::new();
        for b in &bilder {
            // Verschlüsselte Dateien sind etwas größer als ihr Inhalt.
            let klar = if crate::krypto::datei_ist_verschluesselt(&b.pfad) { crate::krypto::klartextgroesse(b.groesse) } else { None };
            nach_groesse.entry(klar.unwrap_or(b.groesse)).or_default().push(b);
        }
        let mut gleiche: BTreeMap<[u8; 32], Vec<&Datei>> = BTreeMap::new();
        for b in nach_groesse.into_values().filter(|g| g.len() > 1).flatten() {
            gleiche.entry(Sha256::digest(ablage::lies_bytes(&b.pfad)?).into()).or_default().push(b);
        }
        gleiche.retain(|_, g| g.len() > 1);
        if gleiche.is_empty() {
            return Ok(Vec::new());
        }

        let mut funde = Fundtexte { worte: HashSet::new(), texte: Vec::new() };
        // Im eigenen Arbeitsbereich zählt jeder Text; lässt sich einer nicht
        // lesen, wird nichts vorgeschlagen.
        let ohne_medien = |rel: &str| rel == "medien";
        for t in archiv::sammle(&bereich.ordner, &ohne_medien)?.iter().filter(|t| t.ist_text()) {
            // Der Zettel eines Bündels nennt keine Bilder, die noch hier liegen.
            funde.nimm(&ablage::lies_text(&t.pfad)?);
        }
        if let Some(wurzel) = datenordner {
            let eigener = bereich.ordner.strip_prefix(wurzel).ok().map(|p| p.to_string_lossy().replace('\\', "/"));
            let weg = |rel: &str| Some(rel) == eigener.as_deref() || rel == PAPIERKORB || rel == crate::ki::ordner::ORDNER || rel.ends_with("/medien");
            for t in archiv::sammle(wurzel, &weg)?.iter().filter(|t| t.ist_text()) {
                if let Ok(text) = ablage::lies_text(&t.pfad) {
                    funde.nimm(&text);
                }
            }
        }

        let mut aus = Vec::new();
        for gruppe in gleiche.into_values() {
            let (benutzt, mut frei): (Vec<&Datei>, Vec<&Datei>) = gruppe.into_iter().partition(|b| funde.enthaelt(dateiname(&b.rel)));
            // Benutzt niemand eines davon, bleibt das mit dem kürzesten Namen.
            frei.sort_by_key(|b| (b.rel.chars().count(), b.rel.clone()));
            let bleibt = match benutzt.first() {
                Some(b) => b.rel.clone(),
                None => frei.remove(0).rel.clone(),
            };
            aus.extend(frei.into_iter().map(|b| Bilddoppel { bild: b.rel.clone(), bleibt: bleibt.clone(), vorschau: self.medien.join(&bleibt).to_string_lossy().into_owned(), groesse: b.groesse }));
        }
        aus.sort_by(|a, b| a.bild.cmp(&b.bild));
        Ok(aus)
    }

    /// Legt die gezeigten Bilddoppel als einen Eintrag in den Papierkorb.
    /// Vorher wird neu gesucht: Was inzwischen benutzt wird, bleibt liegen.
    /// Liefert den Eintrag und die Zahl der Bilder.
    pub fn raeume_bilddoppel(&self, bereich: &Arbeitsbereich, datenordner: Option<&Path>, gezeigt: &[String]) -> Ergebnis<Option<(String, usize)>> {
        let gezeigt: HashSet<&str> = gezeigt.iter().map(String::as_str).collect();
        let doppel: Vec<Bilddoppel> = self.bilddoppel(bereich, datenordner)?.into_iter().filter(|d| gezeigt.contains(d.bild.as_str())).collect();
        if doppel.is_empty() {
            return Ok(None);
        }
        ziehe_angaben_um(bereich, datenordner, &doppel)?;
        let weg: Vec<String> = doppel.into_iter().map(|d| d.bild).collect();
        let name = if weg.len() == 1 { "1 doppeltes Bild".to_string() } else { format!("{} doppelte Bilder", weg.len()) };
        let id = bereich.papierkorb().wirf_bilder_weg(self.medien, &weg, &name)?;
        Ok(Some((id, weg.len())))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::datenordner::Art;
    use crate::wiki::Verzeichnis;

    #[test]
    fn raeumt_nur_ungenutzte_doppel_weg_und_holt_sie_zurueck() {
        let t = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(t.path());
        let b = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let medien = b.medien_ordner();
        let bild = |rel: &str, inhalt: &[u8]| {
            let p = medien.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, inhalt).unwrap();
        };
        bild("kanka/burg.png", b"BURG");
        bild("kanka/burg-1a2b3c4d.png", b"BURG");
        bild("menue.png", b"BURG");
        bild("folie.png", b"BURG");
        bild("korb.png", b"BURG");
        bild("Großes Tor (alt).png", b"BURG");
        bild("Altes Tor.png", b"BURG");
        bild("frei/eins.png", b"FREI");
        bild("frei/eins-kopie.png", b"FREI");
        bild("allein.png", b"NURX");
        fs::create_dir_all(b.artikel_ordner()).unwrap();
        fs::write(b.artikel_ordner().join("Burg.md"), "![x](KANKA/Burg.png)\n![y](Gro%C3%9Fes%20Tor%20%28alt%29.png)").unwrap();
        fs::create_dir_all(b.ordner.join("praesentationen")).unwrap();
        fs::write(b.ordner.join("praesentationen/a.toml"), "bild = 'folie.png'").unwrap();
        fs::create_dir_all(b.ordner.join("papierkorb/x/inhalt")).unwrap();
        fs::write(b.ordner.join("papierkorb/x/inhalt/Alt.md"), "bild: korb.png").unwrap();
        fs::create_dir_all(t.path().join("hauptmenue")).unwrap();
        fs::write(t.path().join("hauptmenue/menue.toml"), "bild = \"medien/menue.png\"").unwrap();

        let aufbau = b.aufbau().unwrap();
        let v = Verzeichnis::neu(b.artikel_ordner());
        let w = Wiki::neu(&v, &aufbau, &medien);
        let funde = w.bilddoppel(&b, Some(t.path())).unwrap();
        let namen: Vec<&str> = funde.iter().map(|d| d.bild.as_str()).collect();
        assert_eq!(namen, ["Altes Tor.png", "frei/eins-kopie.png", "kanka/burg-1a2b3c4d.png"]);
        assert_eq!(funde[1].bleibt, "frei/eins.png", "von jedem Inhalt bleibt eins");

        // Inzwischen benutzt: bleibt liegen, auch wenn es gezeigt wurde.
        fs::write(b.artikel_ordner().join("Tor.md"), "bild: Altes Tor.png").unwrap();
        let alle: Vec<String> = funde.iter().map(|d| d.bild.clone()).collect();
        let (id, zahl) = w.raeume_bilddoppel(&b, Some(t.path()), &alle).unwrap().unwrap();
        assert_eq!(zahl, 2);
        assert!(medien.join("Altes Tor.png").is_file() && !medien.join("frei/eins-kopie.png").exists());
        assert!(w.bilddoppel(&b, Some(t.path())).unwrap().is_empty());
        let eintrag = daten.papierkorb().unwrap().into_iter().find(|e| e.id == id).unwrap();
        assert_eq!((eintrag.name.as_str(), eintrag.art), ("2 doppelte Bilder", crate::papierkorb::Art::Bilder));

        // Ein Platz ist inzwischen belegt: Nichts wird überschrieben.
        bild("frei/eins-kopie.png", b"NEUES");
        daten.stelle_wieder_her(&id).unwrap();
        assert_eq!(fs::read(medien.join("frei/eins-kopie.png")).unwrap(), b"NEUES");
        assert_eq!(fs::read(medien.join("kanka/burg-1a2b3c4d.png")).unwrap(), b"BURG");
        assert_eq!(fs::read_dir(medien.join("frei")).unwrap().count(), 3);
        assert!(!daten.papierkorb().unwrap().iter().any(|e| e.id == id));
    }

    #[test]
    fn beschreibung_bleibt_am_bleibenden_bild() {
        let t = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(t.path());
        let b = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let (medien, id) = (b.medien_ordner(), &b.angaben.id);
        fs::create_dir_all(&medien).unwrap();
        fs::create_dir_all(b.artikel_ordner()).unwrap();
        for (name, inhalt) in [("burg.png", "BURG"), ("burg-kopie.png", "BURG"), ("tor.png", "TOR"), ("tor-kopie.png", "TOR")] {
            fs::write(medien.join(name), inhalt).unwrap();
        }
        fs::write(b.artikel_ordner().join("Burg.md"), "bild: burg.png\n![x](tor.png)").unwrap();
        let aufbau = b.aufbau().unwrap();
        let v = Verzeichnis::neu(b.artikel_ordner());
        let w = Wiki::neu(&v, &aufbau, &medien);
        let ordner = Kiordner::neu(&daten).unwrap();
        let raeume = |bild: &str| w.raeume_bilddoppel(&b, Some(t.path()), &[bild.to_string()]);

        // Ohne Angaben geschieht nichts, auch keine leere Datei entsteht.
        let (eintrag, _) = raeume("burg-kopie.png").unwrap().unwrap();
        assert!(!t.path().join(crate::ki::ordner::ORDNER).exists());
        daten.stelle_wieder_her(&eintrag).unwrap();

        let angabe = |text: &str| bildangaben::Bildangabe {
            pruefwert: "aa".into(), beschreibung: text.into(), schlagworte: Vec::new(), artikel: Vec::new(), modell: None, akte: None, geaendert: jiff::Timestamp::now(), entfernt: false, weitere: Default::default(),
        };
        for (bild, text) in [("burg-kopie.png", "Eine Burg."), ("tor-kopie.png", "Ein Tor."), ("tor.png", "Das Tor von Ebrunn.")] {
            bildangaben::uebernimm(&ordner, id, bild, angabe(text)).unwrap();
        }
        let (eintrag, _) = raeume("burg-kopie.png").unwrap().unwrap();
        let text = |bild: &str| bildangaben::lies(&ordner, id).unwrap().bilder.get(bild).map(|a| a.beschreibung.clone());
        assert_eq!(text("burg.png").as_deref(), Some("Eine Burg."));
        assert_eq!((text("tor.png").as_deref(), text("burg-kopie.png").as_deref()), (Some("Das Tor von Ebrunn."), Some("Eine Burg.")));
        daten.stelle_wieder_her(&eintrag).unwrap();
        raeume("tor-kopie.png").unwrap().unwrap();
        assert_eq!(text("tor.png").as_deref(), Some("Das Tor von Ebrunn."), "die eigene bleibt");

        // Lassen sich die Angaben nicht lesen, bleibt das Bild liegen.
        fs::write(ordner.bildangaben(id), "{").unwrap();
        let grund = raeume("burg-kopie.png").unwrap_err().to_string();
        assert!(grund.contains("beiseitelegen") && !grund.contains("ki-verwaltung"), "{grund}");
        assert!(medien.join("burg-kopie.png").is_file());
        bildangaben::lege_beiseite(&ordner, id).unwrap();
        raeume("burg-kopie.png").unwrap().unwrap();
        assert!(!medien.join("burg-kopie.png").exists());
    }
}
