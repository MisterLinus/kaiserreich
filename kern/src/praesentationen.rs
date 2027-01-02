//! Präsentationen eines Arbeitsbereichs: PowerPoint-Dateien (.pptx) und PDF.
//!
//! Jede Präsentation liegt in einem eigenen Ordner, damit sie mit allem, was
//! dazugehört, in den Papierkorb und wieder zurück wandert:
//!
//! ```text
//! <Arbeitsbereich>/praesentationen/
//!   ordnung.toml                 Ordner und Reihenfolge
//!   <Kennung>/
//!     praesentation.toml         Name, Geheimnisstufe, Verweise auf Folien
//!     praesentation.pptx         die Datei selbst (oder praesentation.pdf)
//! ```
//!
//! Angesehen, bearbeitet und vorgeführt wird in der Oberfläche mit DeckCraft.
//! Der Kern legt nur ab, ordnet und merkt sich die Verweise.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::artikel::kopf::jetzt;
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::kennung::Kennung;
use crate::papierkorb::Art;
use crate::sicht::Sicht;
use crate::wiki::suche::grundform;
use crate::wiki::{Kurz, Wiki};

pub mod spielerkopie;

pub const ORDNER: &str = "praesentationen";
pub(crate) const ORDNUNG: &str = "ordnung.toml";
pub(crate) const ANGABEN: &str = "praesentation.toml";
pub(crate) const DATEI: &str = "praesentation";

/// Welche Art Datei eine Präsentation ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dateiart {
    Pptx,
    Pdf,
}

impl Dateiart {
    pub fn endung(self) -> &'static str {
        match self {
            Dateiart::Pptx => "pptx",
            Dateiart::Pdf => "pdf",
        }
    }

    /// Erkennt die Art an Endung und Inhalt. Eine .pptx ist ein ZIP-Archiv,
    /// eine PDF beginnt mit „%PDF“. Alles andere nimmt die App nicht an.
    pub fn erkenne(name: &str, daten: &[u8]) -> Option<Dateiart> {
        let endung = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
        match endung.as_str() {
            "pptx" if daten.starts_with(b"PK\x03\x04") => Some(Dateiart::Pptx),
            "pdf" if daten.starts_with(b"%PDF") => Some(Dateiart::Pdf),
            _ => None,
        }
    }
}

/// Ein Verweis auf einen Wiki-Artikel, gesetzt per Klick auf eine Folie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Folienverweis {
    /// Die Folie, von 0 an gezählt.
    pub folie: u32,
    pub artikel: String,
    /// Wo auf der Folie, in Prozent von links und von oben.
    pub x: f64,
    pub y: f64,
}

/// Was neben der Datei über eine Präsentation gespeichert ist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Angaben {
    #[serde(default = "formatversion")]
    pub formatversion: u32,
    pub name: String,
    pub art: Dateiart,
    /// Wer sie sehen darf. Die Freigabe an Spieler folgt in Phase 3.
    #[serde(default)]
    pub sicht: Sicht,
    pub hinzugefuegt: Timestamp,
    pub geaendert: Timestamp,
    /// Kennungen von Artikeln, zu denen sie von Hand dazugelegt ist (0.6.28).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beigelegt: Vec<String>,
    #[serde(default, rename = "verweis", skip_serializing_if = "Vec::is_empty")]
    pub verweise: Vec<Folienverweis>,
    /// Unbekanntes aus neueren Versionen bleibt erhalten.
    #[serde(flatten)]
    pub weitere: toml::Table,
}

fn formatversion() -> u32 {
    FORMATVERSION
}

/// Ein Ordner mit Präsentationen in fester Reihenfolge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Praesentationsordner {
    pub name: String,
    #[serde(default)]
    pub praesentationen: Vec<String>,
}

/// Ordner und Reihenfolge. Was nirgends steht, kommt ans Ende ohne Ordner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ordnung {
    #[serde(default = "formatversion")]
    pub formatversion: u32,
    #[serde(default, rename = "ordner", skip_serializing_if = "Vec::is_empty")]
    pub ordner: Vec<Praesentationsordner>,
    /// Präsentationen ohne Ordner, in dieser Reihenfolge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ohne_ordner: Vec<String>,
}

impl Default for Ordnung {
    fn default() -> Self {
        Self { formatversion: FORMATVERSION, ordner: Vec::new(), ohne_ordner: Vec::new() }
    }
}

/// Eine Präsentation, wie die Oberfläche sie bekommt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Praesentation {
    pub id: String,
    pub name: String,
    pub art: Dateiart,
    pub nur_spielleitung: bool,
    /// Wer sie außer der Spielleitung sieht (Schritt 9).
    pub freigabe: Option<crate::sicht::Freigabe>,
    /// Wo die Datei liegt, zum Laden über die Medien-Adresse.
    pub datei: PathBuf,
    pub groesse: u64,
    pub hinzugefuegt: Timestamp,
    pub geaendert: Timestamp,
    pub verweise: Vec<Folienverweis>,
}

/// Alle Präsentationen eines Bereichs, geordnet.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Uebersicht {
    pub ordner: Vec<Ordneransicht>,
    pub ohne_ordner: Vec<Praesentation>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ordneransicht {
    pub name: String,
    pub praesentationen: Vec<Praesentation>,
}

/// Eine Präsentation, die unter einem Artikel steht (0.6.28).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Artikelpraesentation {
    pub id: String,
    pub name: String,
    pub art: Dateiart,
    pub nur_spielleitung: bool,
    /// Die erste Folie, die auf den Artikel verweist, von 0 an gezählt.
    pub folie: Option<u32>,
    /// Von Hand dazugelegt. Nur so lässt sie sich dort auch entfernen.
    pub beigelegt: bool,
}

/// Eine Präsentation mit den Artikeln ihrer Verweise.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Praesentationsansicht {
    #[serde(flatten)]
    pub praesentation: Praesentation,
    /// Die Artikel der Verweise. Gelöschte fehlen hier.
    pub artikel: std::collections::BTreeMap<String, Kurz>,
}

/// Die Links der Folien, gemerkt, solange die Datei dieselbe bleibt: Sie zu
/// lesen dauert bei einer großen Datei länger als einen Artikel zu öffnen.
fn folienlinks(p: &Praesentation) -> Arc<Vec<spielerkopie::Folienlinks>> {
    type Stand = (Timestamp, u64, Option<std::time::SystemTime>);
    static GEMERKT: Mutex<BTreeMap<PathBuf, (Stand, Arc<Vec<spielerkopie::Folienlinks>>)>> = Mutex::new(BTreeMap::new());
    let stand = (p.geaendert, p.groesse, fs::metadata(&p.datei).and_then(|m| m.modified()).ok());
    let gemerkt = || GEMERKT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, links)) = gemerkt().get(&p.datei).filter(|(s, _)| *s == stand) {
        return links.clone();
    }
    let Ok(daten) = ablage::lies_bytes(&p.datei) else { return Default::default() };
    let links = Arc::new(spielerkopie::folienlinks(&daten).unwrap_or_default());
    gemerkt().insert(p.datei.clone(), (stand, links.clone()));
    links
}

fn gueltige_id(id: &str) -> Ergebnis<()> {
    Kennung::parse(id).map(|_| ()).map_err(|_| Fehler::PraesentationFehlt)
}

impl Ordnung {
    /// Ordner ohne Namen fallen weg, gleich benannte werden zu einem, und jede
    /// Präsentation steht nur einmal.
    fn bereinigt(mut self) -> Self {
        self.formatversion = FORMATVERSION;
        let mut gesehen: Vec<String> = Vec::new();
        let mut namen = Vec::new();
        let mut ordner: Vec<Praesentationsordner> = Vec::new();
        for mut o in std::mem::take(&mut self.ordner) {
            o.name = o.name.trim().to_string();
            if o.name.is_empty() {
                continue;
            }
            o.praesentationen.retain(|p| {
                Kennung::parse(p).is_ok() && !gesehen.contains(p) && {
                    gesehen.push(p.clone());
                    true
                }
            });
            let g = grundform(&o.name);
            match namen.iter().position(|n| *n == g) {
                Some(i) => ordner[i].praesentationen.append(&mut o.praesentationen),
                None => {
                    namen.push(g);
                    ordner.push(o);
                }
            }
        }
        self.ordner = ordner;
        self.ohne_ordner.retain(|p| {
            Kennung::parse(p).is_ok() && !gesehen.contains(p) && {
                gesehen.push(p.clone());
                true
            }
        });
        self
    }
}

impl Arbeitsbereich {
    pub fn praesentationen_ordner(&self) -> PathBuf {
        self.ordner.join(ORDNER)
    }

    fn praesentation_ordner(&self, id: &str) -> Ergebnis<PathBuf> {
        gueltige_id(id)?;
        let ordner = self.praesentationen_ordner().join(id);
        if !ordner.join(ANGABEN).is_file() {
            return Err(Fehler::PraesentationFehlt);
        }
        Ok(ordner)
    }

    pub(crate) fn lies_angaben(&self, id: &str) -> Ergebnis<Angaben> {
        let datei = self.praesentation_ordner(id)?.join(ANGABEN);
        let angaben: Angaben =
            toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund: e.to_string() })?;
        format::pruefe_version(angaben.formatversion)?;
        Ok(angaben)
    }

    fn schreibe_angaben(&self, id: &str, angaben: &Angaben) -> Ergebnis<()> {
        let datei = self.praesentationen_ordner().join(id).join(ANGABEN);
        let text = toml::to_string(angaben).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund: e.to_string() })?;
        ablage::schreibe_atomar(&datei, text.as_bytes())
    }

    /// Wer eine Präsentation sehen darf (Schritt 11).
    pub fn praesentationssicht(&self, id: &str) -> Ergebnis<Sicht> {
        Ok(self.lies_angaben(id)?.sicht)
    }

    /// Die Namen der Präsentationen, die der Betrachter sehen darf, etwa
    /// für Notizen zu Folien in der Lese-Ecke.
    pub fn praesentationsnamen(&self, betrachter: &crate::sicht::Betrachter) -> std::collections::BTreeMap<String, String> {
        let Ok(u) = self.praesentationen() else { return Default::default() };
        u.ordner
            .into_iter()
            .flat_map(|o| o.praesentationen)
            .chain(u.ohne_ordner)
            .filter(|p| self.praesentationssicht(&p.id).is_ok_and(|s| betrachter.darf_sehen(&s)))
            .map(|p| (p.id, p.name))
            .collect()
    }

    pub(crate) fn praesentation(&self, id: &str) -> Ergebnis<Praesentation> {
        let a = self.lies_angaben(id)?;
        let datei = self.praesentationen_ordner().join(id).join(format!("{DATEI}.{}", a.art.endung()));
        let groesse = crate::krypto::inhaltsgroesse(&datei).unwrap_or(0);
        Ok(Praesentation {
            id: id.to_string(),
            name: a.name,
            art: a.art,
            nur_spielleitung: a.sicht != Sicht::Alle,
            freigabe: a.sicht.freigabe(),
            datei,
            groesse,
            hinzugefuegt: a.hinzugefuegt,
            geaendert: a.geaendert,
            verweise: a.verweise,
        })
    }

    /// Ordner und Reihenfolge; ohne Datei ist alles leer.
    pub fn praesentationsordnung(&self) -> Ergebnis<Ordnung> {
        let datei = self.praesentationen_ordner().join(ORDNUNG);
        if !datei.is_file() {
            return Ok(Ordnung::default());
        }
        let ordnung: Ordnung =
            toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund: e.to_string() })?;
        format::pruefe_version(ordnung.formatversion)?;
        Ok(ordnung)
    }

    /// Speichert Ordner und Reihenfolge. Liefert die bereinigte Ordnung.
    pub fn speichere_praesentationsordnung(&self, ordnung: Ordnung) -> Ergebnis<Ordnung> {
        let ordnung = ordnung.bereinigt();
        let ordner = self.praesentationen_ordner();
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let datei = ordner.join(ORDNUNG);
        let text = toml::to_string(&ordnung).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund: e.to_string() })?;
        ablage::schreibe_atomar(&datei, text.as_bytes())?;
        Ok(ordnung)
    }

    /// Alle Präsentationen in ihrer Ordnung. Was in keinem Ordner steht,
    /// etwa nach dem Zurückholen aus dem Papierkorb, steht am Ende ohne
    /// Ordner, das zuerst hinzugefügte zuerst.
    pub fn praesentationen(&self) -> Ergebnis<Uebersicht> {
        let ordnung = self.praesentationsordnung()?;
        let mut vorhanden: Vec<Praesentation> = match fs::read_dir(self.praesentationen_ordner()) {
            Ok(eintraege) => {
                eintraege.flatten().filter(|e| e.path().is_dir()).filter_map(|e| self.praesentation(&e.file_name().to_string_lossy()).ok()).collect()
            }
            Err(_) => Vec::new(),
        };
        let mut nimm = |id: &String| vorhanden.iter().position(|p| &p.id == id).map(|i| vorhanden.remove(i));
        let ordner = ordnung
            .ordner
            .iter()
            .map(|o| Ordneransicht { name: o.name.clone(), praesentationen: o.praesentationen.iter().filter_map(&mut nimm).collect() })
            .collect();
        let mut ohne_ordner: Vec<Praesentation> = ordnung.ohne_ordner.iter().filter_map(&mut nimm).collect();
        vorhanden.sort_by(|a, b| a.hinzugefuegt.cmp(&b.hinzugefuegt).then(a.id.cmp(&b.id)));
        ohne_ordner.extend(vorhanden);
        Ok(Uebersicht { ordner, ohne_ordner })
    }

    /// Die Präsentationen, die der Betrachter sehen darf (Schritt 11). Die
    /// Spielleitung sieht alle. Alle anderen sehen nur ihre, ohne Ordner,
    /// in denen nichts für sie liegt, ohne die Freigaben anderer und ohne
    /// Verweise (die zeigt erst die Präsentation selbst, gefiltert).
    pub fn praesentationen_fuer(&self, betrachter: &crate::sicht::Betrachter) -> Ergebnis<Uebersicht> {
        let mut u = self.praesentationen()?;
        if betrachter.ist_spielleiter() {
            return Ok(u);
        }
        let sieht = |p: &Praesentation| self.praesentationssicht(&p.id).is_ok_and(|s| betrachter.darf_sehen(&s));
        let fuer_ihn = |p: &mut Praesentation| {
            p.freigabe = None;
            p.verweise.clear();
        };
        for o in &mut u.ordner {
            o.praesentationen.retain(sieht);
            o.praesentationen.iter_mut().for_each(fuer_ihn);
        }
        u.ordner.retain(|o| !o.praesentationen.is_empty());
        u.ohne_ordner.retain(sieht);
        u.ohne_ordner.iter_mut().for_each(fuer_ihn);
        Ok(u)
    }

    /// Legt eine Präsentation ab, wahlweise gleich in einen Ordner. Liefert
    /// ihre Kennung.
    pub fn lege_praesentation_ab(&self, name: &str, daten: &[u8], ordner: Option<&str>) -> Ergebnis<String> {
        let art = Dateiart::erkenne(name, daten).ok_or_else(|| Fehler::KeinePraesentation(name.to_string()))?;
        let id = Kennung::neu().als_str().to_string();
        let ziel = self.praesentationen_ordner().join(&id);
        crate::platte::create_dir_all(&ziel).map_err(Fehler::datei(&ziel))?;
        let anzeige = name.rsplit_once('.').map(|(n, _)| n).unwrap_or(name).trim();
        let angaben = Angaben {
            formatversion: FORMATVERSION,
            name: if anzeige.is_empty() { "Präsentation".to_string() } else { anzeige.to_string() },
            art,
            sicht: Sicht::Spielleiter,
            hinzugefuegt: jetzt(),
            geaendert: jetzt(),
            beigelegt: Vec::new(),
            verweise: Vec::new(),
            weitere: toml::Table::new(),
        };
        ablage::schreibe_atomar(&ziel.join(format!("{DATEI}.{}", art.endung())), daten).and_then(|()| self.schreibe_angaben(&id, &angaben)).inspect_err(
            |_| {
                let _ = crate::platte::remove_dir_all(&ziel);
            },
        )?;
        let mut ordnung = self.praesentationsordnung()?;
        match ordner.map(str::trim).filter(|o| !o.is_empty()) {
            Some(name) => match ordnung.ordner.iter_mut().find(|o| grundform(&o.name) == grundform(name)) {
                Some(o) => o.praesentationen.push(id.clone()),
                None => ordnung.ordner.push(Praesentationsordner { name: name.to_string(), praesentationen: vec![id.clone()] }),
            },
            None => ordnung.ohne_ordner.push(id.clone()),
        }
        self.speichere_praesentationsordnung(ordnung)?;
        Ok(id)
    }

    /// Ersetzt die Datei einer Präsentation, etwa nach dem Bearbeiten. Die
    /// Art bleibt, wie sie ist.
    pub fn speichere_praesentationsdatei(&self, id: &str, daten: &[u8]) -> Ergebnis<Praesentation> {
        let mut angaben = self.lies_angaben(id)?;
        let name = format!("{DATEI}.{}", angaben.art.endung());
        if Dateiart::erkenne(&name, daten) != Some(angaben.art) {
            return Err(Fehler::KeinePraesentation(angaben.name));
        }
        ablage::schreibe_atomar(&self.praesentationen_ordner().join(id).join(name), daten)?;
        angaben.geaendert = jetzt();
        self.schreibe_angaben(id, &angaben)?;
        self.praesentation(id)
    }

    /// Ändert Name, Geheimnisstufe und Verweise. Verweise auf ungültige
    /// Kennungen fallen weg.
    pub fn aendere_praesentation(&self, id: &str, name: &str, nur_spielleitung: bool, verweise: Vec<Folienverweis>) -> Ergebnis<Praesentation> {
        self.aendere_praesentation_frei(id, name, nur_spielleitung, None, verweise)
    }

    /// Wie [`Datenordner::aendere_praesentation`], mit Freigabe für
    /// bestimmte Spieler und Gruppen (Schritt 9). Ohne Freigabe bleibt eine
    /// bisherige Auswahl stehen.
    pub fn aendere_praesentation_frei(&self, id: &str, name: &str, nur_spielleitung: bool, freigabe: Option<&crate::sicht::Freigabe>, verweise: Vec<Folienverweis>) -> Ergebnis<Praesentation> {
        let mut angaben = self.lies_angaben(id)?;
        let name = name.trim();
        if name.is_empty() {
            return Err(Fehler::NameLeer);
        }
        let verweise: Vec<Folienverweis> = verweise
            .into_iter()
            .filter(|v| Kennung::parse(&v.artikel).is_ok() && v.x.is_finite() && v.y.is_finite())
            .map(|v| Folienverweis { x: v.x.clamp(0.0, 100.0), y: v.y.clamp(0.0, 100.0), ..v })
            .collect();
        let sicht = Sicht::nach_wahl(Some(&angaben.sicht), nur_spielleitung, freigabe).unwrap_or(Sicht::Alle);
        if angaben.name != name || angaben.sicht != sicht || angaben.verweise != verweise {
            angaben.name = name.to_string();
            angaben.sicht = sicht;
            angaben.verweise = verweise;
            angaben.geaendert = jetzt();
            self.schreibe_angaben(id, &angaben)?;
        }
        self.praesentation(id)
    }

    /// Legt eine Präsentation von Hand zu einem Artikel oder nimmt sie dort weg (0.6.28).
    pub fn lege_praesentation_bei(&self, id: &str, artikel: &str, dabei: bool) -> Ergebnis<()> {
        let artikel = Kennung::parse(artikel)?;
        let mut angaben = self.lies_angaben(id)?;
        let war = angaben.beigelegt.iter().any(|a| a == artikel.als_str());
        if war == dabei {
            return Ok(());
        }
        angaben.beigelegt.retain(|a| a != artikel.als_str());
        if dabei {
            angaben.beigelegt.push(artikel.to_string());
        }
        angaben.geaendert = jetzt();
        self.schreibe_angaben(id, &angaben)
    }

    /// Die Präsentationen zu einem Artikel: auf einer Folie verweist eine
    /// Marke oder ein Link darauf, oder sie ist von Hand dazugelegt. Ob der
    /// Betrachter den Artikel sehen darf, prüft der Aufrufer.
    pub fn praesentationen_zu(&self, artikel: &str, betrachter: &crate::sicht::Betrachter) -> Ergebnis<Vec<Artikelpraesentation>> {
        let u = self.praesentationen()?;
        let mut aus = vec![];
        for p in u.ordner.into_iter().flat_map(|o| o.praesentationen).chain(u.ohne_ordner) {
            let angaben = self.lies_angaben(&p.id)?;
            if !betrachter.darf_sehen(&angaben.sicht) {
                continue;
            }
            // Eine Datei, die sich nicht lesen lässt, hat eben keine Links.
            let links = if p.art == Dateiart::Pptx { folienlinks(&p) } else { Default::default() };
            let versteckt = |f: u32| links.get(f as usize).is_some_and(|l| l.ausgeblendet);
            let marken = p.verweise.iter().filter(|v| v.artikel == artikel).map(|v| v.folie);
            let verlinkt = links.iter().enumerate().filter(|(_, l)| l.artikel.contains(artikel)).map(|(i, _)| i as u32);
            // Die Spielleitung landet nur dann auf einer ausgeblendeten Folie, wenn es keine andere gibt.
            let folie = marken.chain(verlinkt).filter(|f| betrachter.ist_spielleiter() || !versteckt(*f)).min_by_key(|f| (versteckt(*f), *f));
            let beigelegt = angaben.beigelegt.iter().any(|a| a == artikel);
            if folie.is_some() || beigelegt {
                aus.push(Artikelpraesentation { id: p.id, name: p.name, art: p.art, nur_spielleitung: p.nur_spielleitung, folie, beigelegt });
            }
        }
        Ok(aus)
    }

    /// Verschiebt eine Präsentation in den Papierkorb des Bereichs. Ihr Platz
    /// in der Ordnung bleibt, damit sie nach dem Zurückholen wieder dort steht.
    pub fn wirf_praesentation_weg(&self, id: &str) -> Ergebnis<String> {
        let ordner = self.praesentation_ordner(id)?;
        let name = self.lies_angaben(id)?.name;
        self.papierkorb().wirf_weg(&ordner, Art::Praesentation, &name)
    }
}

impl Wiki<'_> {
    /// Eine Präsentation mit den Artikeln, auf die ihre Folien verweisen.
    pub fn praesentationsansicht(&self, bereich: &Arbeitsbereich, id: &str) -> Ergebnis<Praesentationsansicht> {
        let praesentation = bereich.praesentation(id)?;
        let artikel = praesentation.verweise.iter().filter_map(|v| self.verzeichnis.finde_str(&v.artikel).map(|e| (v.artikel.clone(), self.kurz(e)))).collect();
        Ok(Praesentationsansicht { praesentation, artikel })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::{Art as Bereichsart, Datenordner};

    const PPTX: &[u8] = b"PK\x03\x04erfundene Folien";
    const PDF: &[u8] = b"%PDF-1.7 erfunden";

    fn bereich() -> (tempfile::TempDir, Arbeitsbereich) {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Datenordner::neu(tmp.path());
        let bereich = ordner.lege_arbeitsbereich_an("Probewelt", Bereichsart::Welt).unwrap();
        (tmp, bereich)
    }

    #[test]
    fn ablegen_ordnen_aendern_und_wegwerfen() {
        let (_tmp, b) = bereich();
        assert_eq!(b.praesentationen().unwrap(), Uebersicht { ordner: vec![], ohne_ordner: vec![] });

        // Nur PPTX und PDF, am Inhalt erkannt.
        for (name, daten) in [("alt.ppt", PPTX), ("falsch.pptx", PDF), ("bild.png", PPTX), ("ohne", PPTX)] {
            assert!(matches!(b.lege_praesentation_ab(name, daten, None), Err(Fehler::KeinePraesentation(_))), "{name}");
        }
        let a = b.lege_praesentation_ab("Sitzung 1.pptx", PPTX, Some("Abende")).unwrap();
        let c = b.lege_praesentation_ab("Karte.PDF", PDF, None).unwrap();
        let d = b.lege_praesentation_ab("Sitzung 2.pptx", PPTX, Some(" abende ")).unwrap();
        let u = b.praesentationen().unwrap();
        assert_eq!(u.ordner.len(), 1, "gleicher Ordner trotz anderer Schreibung");
        assert_eq!(u.ordner[0].praesentationen.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Sitzung 1", "Sitzung 2"]);
        assert_eq!(u.ohne_ordner[0].art, Dateiart::Pdf);
        assert!(u.ohne_ordner[0].nur_spielleitung, "neu ist sie geheim");
        assert_eq!(ablage::lies_bytes(&u.ohne_ordner[0].datei).unwrap(), PDF);

        // Reihenfolge und Ordner frei; Doppeltes und Unsinn fallen weg.
        let ordnung = Ordnung {
            formatversion: 1,
            ordner: vec![
                Praesentationsordner { name: "Abende".into(), praesentationen: vec![d.clone(), a.clone(), d.clone()] },
                Praesentationsordner { name: "  ".into(), praesentationen: vec![c.clone()] },
                Praesentationsordner { name: "Leer".into(), praesentationen: vec!["kaputt".into()] },
            ],
            ohne_ordner: vec![a.clone(), c.clone()],
        };
        let gespeichert = b.speichere_praesentationsordnung(ordnung).unwrap();
        assert_eq!(gespeichert.ordner.len(), 2);
        assert_eq!(gespeichert.ordner[0].praesentationen, [d.clone(), a.clone()]);
        assert!(gespeichert.ordner[1].praesentationen.is_empty(), "ein leerer Ordner bleibt");
        // Gleich benannte Ordner werden zu einem; keine Präsentation verliert ihren Ordner.
        let doppelt = Ordnung {
            formatversion: 1,
            ordner: vec![
                Praesentationsordner { name: "Abende".into(), praesentationen: vec![a.clone()] },
                Praesentationsordner { name: " abende ".into(), praesentationen: vec![d.clone(), a.clone()] },
            ],
            ohne_ordner: vec![c.clone()],
        };
        let eins = b.speichere_praesentationsordnung(doppelt).unwrap();
        assert_eq!(eins.ordner, [Praesentationsordner { name: "Abende".into(), praesentationen: vec![a.clone(), d.clone()] }]);
        assert_eq!(eins.ohne_ordner, [c.clone()]);
        b.speichere_praesentationsordnung(gespeichert.clone()).unwrap();
        assert_eq!(gespeichert.ohne_ordner, std::slice::from_ref(&c));

        // Datei ersetzen, nur in derselben Art.
        assert!(b.speichere_praesentationsdatei(&a, PDF).is_err());
        let neu = b.speichere_praesentationsdatei(&a, b"PK\x03\x04bearbeitet").unwrap();
        assert_eq!(ablage::lies_bytes(&neu.datei).unwrap(), b"PK\x03\x04bearbeitet");

        // Name, Sicht und Verweise.
        let artikel = Kennung::neu().als_str().to_string();
        let v =
            vec![Folienverweis { folie: 2, artikel: artikel.clone(), x: 120.0, y: 30.0 }, Folienverweis { folie: 0, artikel: "kein".into(), x: 1.0, y: 1.0 }];
        let p = b.aendere_praesentation(&a, " Erster Abend ", false, v).unwrap();
        assert_eq!((p.name.as_str(), p.nur_spielleitung, p.verweise.len()), ("Erster Abend", false, 1));
        assert_eq!(p.verweise[0].x, 100.0);
        assert!(matches!(b.aendere_praesentation(&a, " ", true, vec![]), Err(Fehler::NameLeer)));

        // Papierkorb und zurück: der Platz in der Ordnung bleibt.
        let eintrag = b.wirf_praesentation_weg(&a).unwrap();
        assert_eq!(b.praesentationen().unwrap().ordner[0].praesentationen.len(), 1);
        assert!(matches!(b.wirf_praesentation_weg(&a), Err(Fehler::PraesentationFehlt)));
        b.papierkorb().stelle_wieder_her(&eintrag).unwrap();
        let u = b.praesentationen().unwrap();
        assert_eq!(u.ordner[0].praesentationen.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Sitzung 2", "Erster Abend"]);
        assert_eq!(u.ordner[0].praesentationen[1].verweise.len(), 1, "die Verweise kommen mit zurück");
        assert!(matches!(b.aendere_praesentation("../x", "a", true, vec![]), Err(Fehler::PraesentationFehlt)));
    }

    #[test]
    fn am_artikel_steht_was_auf_ihn_verweist() {
        use crate::sicht::Betrachter;
        let (_tmp, b) = bereich();
        let anna = Betrachter::Spieler { konto: Kennung::parse("annaanna").unwrap(), gruppen: vec![] };
        let marke = |folie, artikel: &str| Folienverweis { folie, artikel: artikel.into(), x: 1.0, y: 1.0 };
        // Folie 1 (ab 0) ist ausgeblendet, Folie 2 hat einen Link auf „offenoffen“.
        let abend = b.lege_praesentation_ab("Abend.pptx", &spielerkopie::tests::beispiel("geheimgeheim", "offenoffen"), None).unwrap();
        let karte = b.lege_praesentation_ab("Karte.pdf", PDF, None).unwrap();
        let kurz = |artikel: &str, wer: &Betrachter| b.praesentationen_zu(artikel, wer).unwrap().into_iter().map(|p| (p.name, p.folie, p.beigelegt)).collect::<Vec<_>>();
        assert_eq!(kurz("offenoffen", &Betrachter::Spielleiter), [("Abend".to_string(), Some(2), false)]);
        assert!(kurz("offenoffen", &anna).is_empty(), "nicht freigegeben, also auch kein Name");
        b.aendere_praesentation(&abend, "Abend", false, vec![marke(1, "nurdort01"), marke(1, "offenoffen")]).unwrap();
        assert_eq!(kurz("offenoffen", &anna), [("Abend".to_string(), Some(2), false)]);
        assert_eq!(kurz("nurdort01", &Betrachter::Spielleiter), [("Abend".to_string(), Some(1), false)]);
        assert!(kurz("nurdort01", &anna).is_empty(), "die Folie ist ausgeblendet");
        assert!(kurz("niemand01", &Betrachter::Spielleiter).is_empty());
        // Von Hand dazulegen und wieder wegnehmen; anderes Ändern lässt es stehen.
        b.lege_praesentation_bei(&karte, "offenoffen", true).unwrap();
        b.lege_praesentation_bei(&karte, "offenoffen", true).unwrap();
        b.aendere_praesentation(&karte, "Große Karte", true, vec![]).unwrap();
        assert_eq!(kurz("offenoffen", &Betrachter::Spielleiter)[1], ("Große Karte".to_string(), None, true));
        assert_eq!(kurz("offenoffen", &anna).len(), 1);
        b.lege_praesentation_bei(&karte, "offenoffen", false).unwrap();
        assert_eq!(kurz("offenoffen", &Betrachter::Spielleiter).len(), 1);
        assert!(b.lege_praesentation_bei(&karte, "../x", true).is_err());
        b.wirf_praesentation_weg(&abend).unwrap();
        assert!(kurz("offenoffen", &Betrachter::Spielleiter).is_empty());
    }

    #[test]
    fn spieler_sehen_nur_ihre_praesentationen() {
        use crate::sicht::{Betrachter, Freigabe};
        let (_tmp, b) = bereich();
        let k = |s: &str| Kennung::parse(s).unwrap();
        let geheim = b.lege_praesentation_ab("Geheimplan.pdf", PDF, Some("Nur SL")).unwrap();
        let offen = b.lege_praesentation_ab("Abend.pptx", PPTX, Some("Abende")).unwrap();
        b.aendere_praesentation(&offen, "Abend", false, vec![Folienverweis { folie: 0, artikel: "kurt00001".into(), x: 1.0, y: 1.0 }]).unwrap();
        let anna = b.lege_praesentation_ab("Anna.pdf", PDF, None).unwrap();
        let freigabe = Freigabe { spieler: vec![k("annaanna")], gruppen: vec![k("runde0001")] };
        b.aendere_praesentation_frei(&anna, "Für Anna", true, Some(&freigabe), vec![]).unwrap();

        let alle = b.praesentationen_fuer(&Betrachter::Spielleiter).unwrap();
        assert_eq!(alle.ordner.len(), 2);
        assert_eq!(alle, b.praesentationen().unwrap());

        let namen = |u: &Uebersicht| u.ordner.iter().flat_map(|o| &o.praesentationen).chain(&u.ohne_ordner).map(|p| p.name.clone()).collect::<Vec<_>>();
        let bena = b.praesentationen_fuer(&Betrachter::Spieler { konto: k("benabena"), gruppen: vec![] }).unwrap();
        assert_eq!(namen(&bena), ["Abend"]);
        assert_eq!(bena.ordner.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(), ["Abende"], "der Ordner „Nur SL“ fehlt");
        assert!(bena.ordner[0].praesentationen[0].verweise.is_empty());
        let in_runde = b.praesentationen_fuer(&Betrachter::Spieler { konto: k("carlcarl"), gruppen: vec![k("runde0001")] }).unwrap();
        assert_eq!(namen(&in_runde), ["Abend", "Für Anna"]);
        assert!(in_runde.ohne_ordner[0].freigabe.is_none(), "wer sonst freigegeben ist, sieht er nicht");
        assert_eq!(namen(&b.praesentationen_fuer(&Betrachter::Zuschauer).unwrap()), ["Abend"]);
        let _ = geheim;
    }
}
