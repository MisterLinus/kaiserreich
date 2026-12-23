//! Die private Lese-Ecke: Favoriten, eigene Ordner, Notizen und Spitznamen
//! zu Artikeln eines Arbeitsbereichs.
//!
//! Sie gehört dem jeweiligen Nutzer und liegt getrennt von den Artikeln in
//! `lese-ecke/<nutzer>.toml` im Arbeitsbereich. Kein Import und kein Abgleich
//! schreibt dort hinein. In Phase 2 gibt es nur den Nutzer `admin`; die
//! Spieler bekommen in Phase 3 je eine eigene Datei daneben.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::artikel::kopf::jetzt;
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::kennung::Kennung;
use crate::wiki::suche::grundform;
use crate::wiki::{Kurz, Wiki};

pub const ORDNER: &str = "lese-ecke";
/// Der Nutzer der Adminversion.
pub const ADMIN: &str = "admin";

/// Ein eigener Ordner mit Artikeln.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Leseordner {
    pub name: String,
    /// Nur für eine Weile, etwa für einen Spielabend; lässt sich mit einem
    /// Klick auflösen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub voruebergehend: bool,
    #[serde(default)]
    pub artikel: Vec<String>,
}

/// Eine eigene Notiz zu einem Artikel. Ein Artikel kann beliebig viele haben.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Notiz {
    /// Feste Kennung der Notiz; fehlt sie, vergibt die App eine.
    #[serde(default)]
    pub id: String,
    /// Der Artikel, zu dem die Notiz gehört; leer bei einer freien Notiz.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub artikel: String,
    /// Die Präsentation, zu deren Folie die Notiz gehört (Schritt 11);
    /// leer bei anderen Notizen.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub praesentation: String,
    /// Die Folie, ab 0 gezählt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folie: Option<u32>,
    pub text: String,
    /// Für den Admin einsehbar. Übertragen wird erst in Phase 3.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fuer_admin: bool,
    pub geaendert: Timestamp,
}

/// Alles, was in der Lese-Ecke eines Nutzers liegt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeseEcke {
    #[serde(default = "formatversion")]
    pub formatversion: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub favoriten: Vec<String>,
    /// Spitznamen je Artikelkennung. Die Suche findet sie wie Titel.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub spitznamen: BTreeMap<String, Vec<String>>,
    #[serde(default, rename = "ordner", skip_serializing_if = "Vec::is_empty")]
    pub ordner: Vec<Leseordner>,
    #[serde(default, rename = "notiz", skip_serializing_if = "Vec::is_empty")]
    pub notizen: Vec<Notiz>,
}

fn formatversion() -> u32 {
    FORMATVERSION
}

impl Default for LeseEcke {
    fn default() -> Self {
        Self { formatversion: FORMATVERSION, favoriten: Vec::new(), spitznamen: BTreeMap::new(), ordner: Vec::new(), notizen: Vec::new() }
    }
}

fn ohne_doppelte(liste: &mut Vec<String>) {
    let mut gesehen = Vec::new();
    liste.retain(|k| Kennung::parse(k).is_ok() && !gesehen.contains(k) && {
        gesehen.push(k.clone());
        true
    });
}

impl LeseEcke {
    /// Die Texte der eigenen Notizen je Artikel, für die Suche.
    pub fn notizen_je_artikel(&self) -> BTreeMap<String, Vec<String>> {
        let mut aus: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for n in self.notizen.iter().filter(|n| !n.artikel.is_empty()) {
            aus.entry(n.artikel.clone()).or_default().push(n.text.clone());
        }
        aus
    }

    /// Leeres fällt weg, Doppeltes auch. Eine Notiz behält ihren Zeitpunkt,
    /// solange sich Text und Freigabe nicht ändern.
    pub fn bereinigt(mut self, vorher: &LeseEcke) -> Self {
        self.formatversion = FORMATVERSION;
        ohne_doppelte(&mut self.favoriten);
        self.spitznamen = std::mem::take(&mut self.spitznamen)
            .into_iter()
            .filter(|(k, _)| Kennung::parse(k).is_ok())
            .map(|(k, namen)| (k, crate::wiki::verlinkung::sauber(&namen)))
            .filter(|(_, namen)| !namen.is_empty())
            .collect();
        for o in &mut self.ordner {
            o.name = o.name.trim().to_string();
            ohne_doppelte(&mut o.artikel);
        }
        self.ordner.retain(|o| !o.name.is_empty());
        let mut namen = Vec::new();
        self.ordner.retain(|o| {
            let g = grundform(&o.name);
            !namen.contains(&g) && {
                namen.push(g);
                true
            }
        });
        let mut notizen: Vec<Notiz> = Vec::new();
        for mut n in std::mem::take(&mut self.notizen) {
            n.text = n.text.trim().to_string();
            n.artikel = n.artikel.trim().to_string();
            n.praesentation = n.praesentation.trim().to_string();
            if n.text.is_empty() || (!n.artikel.is_empty() && Kennung::parse(&n.artikel).is_err()) {
                continue;
            }
            if n.praesentation.is_empty() || Kennung::parse(&n.praesentation).is_err() {
                n.praesentation.clear();
                n.folie = None;
            }
            if n.id.trim().is_empty() || notizen.iter().any(|x| x.id == n.id) {
                n.id = Kennung::neu().als_str().to_string();
            }
            match vorher.notizen.iter().find(|a| a.id == n.id) {
                Some(alt) if alt.text == n.text && alt.fuer_admin == n.fuer_admin => n.geaendert = alt.geaendert,
                _ => n.geaendert = jetzt(),
            }
            notizen.push(n);
        }
        self.notizen = notizen;
        self
    }
}

impl Arbeitsbereich {
    fn lese_ecke_datei(&self, nutzer: &str) -> std::path::PathBuf {
        self.ordner.join(ORDNER).join(format!("{nutzer}.toml"))
    }

    /// Die Lese-Ecke eines Nutzers; ohne Datei ist sie leer.
    pub fn lese_ecke(&self, nutzer: &str) -> Ergebnis<LeseEcke> {
        let datei = self.lese_ecke_datei(nutzer);
        if !datei.is_file() {
            return Ok(LeseEcke::default());
        }
        let ecke: LeseEcke = toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund: e.to_string() })?;
        format::pruefe_version(ecke.formatversion)?;
        Ok(ecke)
    }

    pub fn speichere_lese_ecke(&self, nutzer: &str, ecke: LeseEcke) -> Ergebnis<LeseEcke> {
        // Lässt sich die alte nicht lesen, bleibt sie, wie sie ist.
        let vorher = self.lese_ecke(nutzer)?;
        let ecke = ecke.bereinigt(&vorher);
        let text = toml::to_string(&ecke).map_err(|e| Fehler::EinstellungUnlesbar { pfad: self.lese_ecke_datei(nutzer), grund: e.to_string() })?;
        let datei = self.lese_ecke_datei(nutzer);
        if let Some(eltern) = datei.parent() {
            crate::platte::create_dir_all(eltern).map_err(Fehler::datei(eltern))?;
        }
        ablage::schreibe_atomar(&datei, text.as_bytes())?;
        Ok(ecke)
    }

    /// Schreibt eine Lese-Ecke, wie sie aus der Cloud kommt (Schritt 12e):
    /// Die Zeitpunkte der Notizen bleiben, wie sie sind. Leer löscht die Datei.
    pub fn schreibe_lese_ecke(&self, nutzer: &str, ecke: &LeseEcke) -> Ergebnis<()> {
        let datei = self.lese_ecke_datei(nutzer);
        // Eine unlesbare wird weder ersetzt noch gelöscht.
        self.lese_ecke(nutzer)?;
        if ecke == &LeseEcke::default() {
            if datei.is_file() {
                crate::platte::remove_file(&datei).map_err(Fehler::datei(&datei))?;
            }
            return Ok(());
        }
        let text = toml::to_string(ecke).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund: e.to_string() })?;
        if let Some(eltern) = datei.parent() {
            crate::platte::create_dir_all(eltern).map_err(Fehler::datei(eltern))?;
        }
        ablage::schreibe_atomar(&datei, text.as_bytes())
    }
}

/// Die Lese-Ecke zum Anzeigen: die gespeicherten Angaben und die Artikel
/// dazu. Gelöschte Artikel fehlen in `artikel`, bleiben aber gespeichert.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Leseansicht {
    #[serde(flatten)]
    pub ecke: LeseEcke,
    pub artikel: BTreeMap<String, Kurz>,
    /// Die Namen der Präsentationen, zu deren Folien es Notizen gibt.
    pub praesentationen: BTreeMap<String, String>,
}

impl Leseansicht {
    /// Ergänzt die Namen der Präsentationen, die der Betrachter sehen darf.
    pub fn mit_praesentationen(mut self, bereich: &crate::datenordner::Arbeitsbereich, betrachter: &crate::sicht::Betrachter) -> Self {
        if self.ecke.notizen.iter().any(|n| !n.praesentation.is_empty()) {
            let namen = bereich.praesentationsnamen(betrachter);
            self.praesentationen = self.ecke.notizen.iter().filter_map(|n| namen.get_key_value(&n.praesentation)).map(|(k, v)| (k.clone(), v.clone())).collect();
        }
        self
    }
}

impl Wiki<'_> {
    pub fn leseansicht(&self, ecke: LeseEcke) -> Leseansicht {
        let kennungen = ecke
            .favoriten
            .iter()
            .chain(ecke.ordner.iter().flat_map(|o| &o.artikel))
            .chain(ecke.notizen.iter().map(|n| &n.artikel).filter(|k| !k.is_empty()))
            .chain(ecke.spitznamen.keys());
        let artikel = kennungen.filter_map(|k| self.verzeichnis.finde_str(k).map(|e| (k.clone(), self.kurz(e)))).collect();
        Leseansicht { ecke, artikel, praesentationen: BTreeMap::new() }
    }
}
