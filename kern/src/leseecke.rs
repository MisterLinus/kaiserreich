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
use serde_json::Value;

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
/// Beim Spieler: hier liegen die Ordner, die die Spielleitung mit ihm teilt.
pub const GETEILT: &str = "geteilt";
pub const GETEILT_DATEI: &str = "ordner.json";

/// Angaben, die diese Version nicht kennt (0.5.7). Sie bleiben beim Speichern
/// erhalten, damit eine ältere App nichts löscht, was eine neuere angelegt hat.
/// Leere Werte fallen weg, denn TOML kennt sie nicht.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Weitere(pub BTreeMap<String, Value>);

impl Weitere {
    fn ist_leer(&self) -> bool {
        self.0.is_empty()
    }
}

/// Verweise in Notizen und Texten stehen als `[[Titel|kennung]]` (0.5.7).
/// Liefert zu jedem Stück Text den Verweis, der darauf folgt.
fn stuecke(text: &str) -> Vec<(&str, Option<(&str, &str)>)> {
    let mut aus = Vec::new();
    let (mut rest, mut ab) = (text, 0);
    while let Some(i) = rest[ab..].find("[[").map(|i| i + ab) {
        let Some(ende) = rest[i..].find("]]").map(|j| i + j) else { break };
        match rest[i + 2..ende].rsplit_once('|') {
            Some((titel, k)) if !titel.contains("[[") && Kennung::parse(k).is_ok() => {
                aus.push((&rest[..i], Some((titel, k))));
                rest = &rest[ende + 2..];
                ab = 0;
            }
            _ => ab = i + 2,
        }
    }
    aus.push((rest, None));
    aus
}

/// Die Artikel, auf die ein Text verweist.
pub fn verweise(text: &str) -> Vec<String> {
    stuecke(text).into_iter().filter_map(|(_, v)| v.map(|(_, k)| k.to_string())).collect()
}

/// Der Text, wie man ihn liest: Statt der Verweise stehen ihre Titel da.
pub fn lesbar(text: &str) -> String {
    stuecke(text).into_iter().flat_map(|(t, v)| [t, v.map_or("", |(titel, _)| titel)]).collect()
}

impl<'de> Deserialize<'de> for Weitere {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        fn ohne_leere(w: Value) -> Option<Value> {
            match w {
                Value::Null => None,
                Value::Array(a) => Some(Value::Array(a.into_iter().filter_map(ohne_leere).collect())),
                Value::Object(o) => Some(Value::Object(o.into_iter().filter_map(|(k, w)| Some((k, ohne_leere(w)?))).collect())),
                w => Some(w),
            }
        }
        let alle = BTreeMap::<String, Value>::deserialize(d)?;
        Ok(Self(alle.into_iter().filter_map(|(k, w)| Some((k, ohne_leere(w)?))).collect()))
    }
}

/// Ein Baustein der Lese-Ecke oder der Startseite des Wikis (0.5.7). Art,
/// Breite und Darstellung sind Text: Was eine neuere Version dazu erfindet,
/// macht die Datei hier nicht unlesbar.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Baustein {
    pub id: String,
    /// `favoriten`, `ordner` (alle), `ordnerinhalt` (einer), `notizen`,
    /// `spitznamen`, `zuletzt`, `oft`, `neu` oder `text`.
    pub art: String,
    /// `ganz`, sonst halb.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub breite: String,
    /// `klein` oder `gross` für Kacheln, sonst eine Liste.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub darstellung: String,
    /// So viele Einträge höchstens, 0 heißt alle.
    #[serde(skip_serializing_if = "ist_null")]
    pub anzahl: u32,
    /// Eigene Überschrift, leer für die übliche.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub titel: String,
    /// Eingeklappt.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub zu: bool,
    /// Der Name des Ordners bei `ordnerinhalt`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ordner: String,
    /// Der Inhalt bei `text`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

fn ist_null(n: &u32) -> bool {
    *n == 0
}

/// So viele Bausteine hat eine Seite höchstens.
pub const HOECHSTENS_BAUSTEINE: usize = 12;

fn saubere_bausteine(liste: &mut Vec<Baustein>) {
    let kuerze = |s: &str, n: usize| s.trim().chars().take(n).collect::<String>();
    let mut gesehen: Vec<String> = Vec::new();
    liste.retain_mut(|b| {
        b.titel = kuerze(&b.titel, 80);
        b.text = kuerze(&b.text, 4000);
        b.ordner = b.ordner.trim().to_string();
        // Jeden Baustein gibt es einmal, nur Texte und verschiedene Ordner mehrfach.
        if b.id.trim().is_empty() || gesehen.contains(&b.id) {
            b.id = Kennung::neu().als_str().to_string();
        }
        let schluessel = match b.art.as_str() {
            "text" => b.id.clone(),
            "ordnerinhalt" => format!("ordnerinhalt:{}", grundform(&b.ordner)),
            art => format!("art:{art}"),
        };
        !b.art.is_empty() && !gesehen.contains(&schluessel) && {
            gesehen.push(schluessel);
            gesehen.push(b.id.clone());
            true
        }
    });
    liste.truncate(HOECHSTENS_BAUSTEINE);
}

/// Mit wem die Spielleitung einen Ordner teilt (0.6.5). Teilen gibt nie
/// etwas Geheimes frei: Jeder Spieler bekommt nur die Artikel, die er ohnehin
/// sehen darf.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Teilen {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alle: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spieler: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gruppen: Vec<String>,
    /// Wie der Ordner bei den Spielern heißt; leer heißt wie hier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

impl Teilen {
    fn mit_niemandem(&self) -> bool {
        !self.alle && self.spieler.is_empty() && self.gruppen.is_empty()
    }

    /// Ist der Ordner für diesen Spieler? Die Spielleitung hat ihn selbst.
    pub fn gilt_fuer(&self, betrachter: &crate::sicht::Betrachter) -> bool {
        match betrachter {
            crate::sicht::Betrachter::Spieler { konto, gruppen } => {
                self.alle || self.spieler.iter().any(|s| s == konto.als_str()) || gruppen.iter().any(|g| self.gruppen.iter().any(|x| x == g.als_str()))
            }
            _ => false,
        }
    }
}

/// Ein geteilter Ordner, wie er beim Spieler ankommt: nur, was er sehen darf.
/// Mit wem er sonst geteilt ist und wie er bei der Spielleitung heißt, steht
/// nicht darin.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Geteilt {
    pub name: String,
    pub beschreibung: String,
    pub farbe: String,
    pub symbol: String,
    pub titelbild: String,
    pub sortierung: String,
    pub ansicht: String,
    pub artikel: Vec<String>,
}

/// Ein eigener Ordner mit Artikeln.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Leseordner {
    pub name: String,
    /// Nur für eine Weile, etwa für einen Spielabend; lässt sich mit einem
    /// Klick auflösen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub voruebergehend: bool,
    /// Der Name des Ordners, in dem dieser liegt (0.5.1). Ältere Versionen
    /// kennen die Angabe nicht; speichern sie, stehen alle Ordner wieder auf
    /// einer Ebene.
    #[serde(default, rename = "in", skip_serializing_if = "Option::is_none")]
    pub darin: Option<String>,
    #[serde(default)]
    pub artikel: Vec<String>,
    /// Wie der Ordner aussieht (0.5.7): Farbe und Symbol des Zeichens.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub farbe: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub symbol: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub beschreibung: String,
    /// Der Artikel im Ordner, dessen Bild ihn schmückt.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub titelbild: String,
    /// `name` oder `geaendert`, sonst die eigene Reihenfolge.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sortierung: String,
    /// `liste`, sonst Kacheln.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ansicht: String,
    /// Nur bei der Spielleitung: mit wem sie ihn teilt (0.6.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teilen: Option<Teilen>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Bringt die Verschachtelung in Ordnung: Jeder Ordner liegt höchstens in
/// einem, den es gibt, und nie in sich selbst, auch nicht über Umwege. Was
/// nicht stimmt, rückt auf die oberste Ebene, damit nichts unsichtbar wird.
pub fn ordne_ebenen(ordner: &mut [Leseordner]) {
    let namen: BTreeMap<String, String> = ordner.iter().map(|o| (grundform(&o.name), o.name.clone())).collect();
    for o in ordner.iter_mut() {
        o.darin = o.darin.take().and_then(|d| namen.get(&grundform(d.trim())).cloned());
    }
    for i in 0..ordner.len() {
        let mut gesehen = vec![grundform(&ordner[i].name)];
        let mut oben = ordner[i].darin.clone();
        while let Some(d) = oben {
            let g = grundform(&d);
            if gesehen.contains(&g) {
                ordner[i].darin = None;
                break;
            }
            oben = ordner.iter().find(|o| grundform(&o.name) == g).and_then(|o| o.darin.clone());
            gesehen.push(g);
        }
    }
}

/// Eine eigene Notiz zu einem Artikel. Ein Artikel kann beliebig viele haben.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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
    /// Steht in der Lese-Ecke immer oben (0.5.7).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub oben: bool,
    #[serde(flatten)]
    pub weitere: Weitere,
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
    /// Die eigenen Kommentare eines Spielers (0.5.3). Ändern lassen sie sich
    /// nur über [`Arbeitsbereich::merke_eigenen_kommentar`].
    #[serde(default, rename = "kommentar", skip_serializing_if = "Vec::is_empty")]
    pub kommentare: Vec<crate::kommentare::Eigener>,
    /// Die eigene Anordnung der Lese-Ecke (0.5.7). Fehlt sie, gilt die übliche.
    #[serde(default, rename = "baustein", skip_serializing_if = "Option::is_none")]
    pub bausteine: Option<Vec<Baustein>>,
    /// Die eigenen Bausteine auf der Startseite des Wikis.
    #[serde(default, rename = "startbaustein", skip_serializing_if = "Option::is_none")]
    pub startbausteine: Option<Vec<Baustein>>,
    /// Was der Nutzer fürs Lesen in dieser Welt eingestellt hat (0.5.7), etwa
    /// Schriftgröße und Sortierung. Steht hier, damit es mit ihm reist.
    #[serde(default, skip_serializing_if = "Weitere::ist_leer")]
    pub lesen: Weitere,
    #[serde(flatten)]
    pub weitere: Weitere,
}

fn formatversion() -> u32 {
    FORMATVERSION
}

impl Default for LeseEcke {
    fn default() -> Self {
        Self { formatversion: FORMATVERSION, favoriten: Vec::new(), spitznamen: BTreeMap::new(), ordner: Vec::new(), notizen: Vec::new(), kommentare: Vec::new(), bausteine: None, startbausteine: None, lesen: Weitere::default(), weitere: Weitere::default() }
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
            aus.entry(n.artikel.clone()).or_default().push(lesbar(&n.text));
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
        ordne_ebenen(&mut self.ordner);
        for o in &mut self.ordner {
            o.beschreibung = o.beschreibung.trim().chars().take(300).collect();
            if let Some(t) = &mut o.teilen {
                t.name = t.name.trim().chars().take(80).collect();
                ohne_doppelte(&mut t.spieler);
                ohne_doppelte(&mut t.gruppen);
            }
            // Ein eigener Name bleibt auch ohne Empfänger stehen.
            o.teilen = o.teilen.take().filter(|t| !t.mit_niemandem() || !t.name.is_empty());
            // Ein Titelbild kommt nur aus dem Ordner selbst.
            if !o.artikel.contains(&o.titelbild) {
                o.titelbild.clear();
            }
        }
        for liste in [&mut self.bausteine, &mut self.startbausteine].into_iter().flatten() {
            saubere_bausteine(liste);
        }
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
        self.kommentare = vorher.kommentare.clone();
        // Gehört zur Anzeige und nie in die Datei.
        self.weitere.0.remove("geteilt");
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

    /// Speichert, was ein Fenster aus dem Stand `vorher` gemacht hat. Haben ein
    /// anderes Fenster oder die Cloud inzwischen etwas geändert, bleibt beides:
    /// Sonst löschte ein Fenster still die Notiz aus dem anderen.
    pub fn aendere_lese_ecke(&self, nutzer: &str, vorher: &LeseEcke, ecke: LeseEcke) -> Ergebnis<LeseEcke> {
        let jetzt = self.lese_ecke(nutzer)?;
        // Kommentare ändert das Fenster hier nie.
        let vorher = LeseEcke { formatversion: jetzt.formatversion, kommentare: jetzt.kommentare.clone(), ..vorher.clone() };
        let ecke = if vorher == jetzt { ecke } else { crate::cloud::ecke(&vorher, &ecke, &jetzt) };
        self.speichere_lese_ecke(nutzer, ecke)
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

impl Arbeitsbereich {
    /// Die Ordner, die die Spielleitung mit diesem Spieler teilt. `heute`
    /// nennt zu einer Kennung den Artikel, unter dem sie jetzt steht, falls
    /// der Spieler ihn sieht. Ein Ordner ohne einen Artikel für ihn fehlt,
    /// samt Namen.
    pub fn geteilte_ordner(&self, betrachter: &crate::sicht::Betrachter, heute: &dyn Fn(&str) -> Option<String>) -> Vec<Geteilt> {
        let Ok(ecke) = self.lese_ecke(ADMIN) else { return Vec::new() };
        let mut aus = Vec::new();
        for o in ecke.ordner {
            let Some(t) = o.teilen.filter(|t| t.gilt_fuer(betrachter)) else { continue };
            let mut artikel: Vec<String> = o.artikel.iter().filter_map(|k| heute(k)).collect();
            ohne_doppelte(&mut artikel);
            if artikel.is_empty() {
                continue;
            }
            aus.push(Geteilt {
                name: if t.name.is_empty() { o.name } else { t.name },
                beschreibung: o.beschreibung,
                farbe: o.farbe,
                symbol: o.symbol,
                titelbild: heute(&o.titelbild).unwrap_or_default(),
                sortierung: o.sortierung,
                ansicht: o.ansicht,
                artikel,
            });
        }
        aus
    }

    /// Beim Spieler: die geteilten Ordner, wie sie ankamen.
    pub fn angekommene_ordner(&self) -> Vec<Geteilt> {
        ablage::lies_text(&self.ordner.join(GETEILT).join(GETEILT_DATEI)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
}

/// Die Lese-Ecke zum Anzeigen: die gespeicherten Angaben und die Artikel
/// dazu. Gelöschte Artikel fehlen in `artikel`, bleiben aber gespeichert.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Leseansicht {
    #[serde(flatten)]
    pub ecke: LeseEcke,
    pub artikel: BTreeMap<String, Kurz>,
    /// Die Schlagworte der Artikel in Ordnern, für den Filter ihrer Seite
    /// (0.5.1); nur die, die der Betrachter sehen darf.
    pub schlagworte: BTreeMap<String, Vec<String>>,
    /// Die Namen der Präsentationen, zu deren Folien es Notizen gibt.
    pub praesentationen: BTreeMap<String, String>,
    /// Ordner, die die Spielleitung mit diesem Spieler teilt (0.6.5).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub geteilt: Vec<Geteilt>,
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
    /// Ergänzt die geteilten Ordner samt ihren Artikeln. Was der Betrachter
    /// nicht sieht, steht auch hier nicht.
    pub fn mit_geteilten(&self, mut ansicht: Leseansicht, geteilt: Vec<Geteilt>) -> Leseansicht {
        for k in geteilt.iter().flat_map(|g| &g.artikel) {
            if let Some(e) = self.verzeichnis.finde_str(k) {
                ansicht.artikel.entry(k.clone()).or_insert_with(|| self.kurz(e));
                if !e.such.schlagworte.is_empty() {
                    ansicht.schlagworte.entry(k.clone()).or_insert_with(|| e.such.schlagworte.clone());
                }
            }
        }
        ansicht.geteilt = geteilt;
        ansicht
    }

    pub fn leseansicht(&self, ecke: LeseEcke) -> Leseansicht {
        let kennungen = ecke
            .favoriten
            .iter()
            .chain(ecke.ordner.iter().flat_map(|o| &o.artikel))
            .chain(ecke.notizen.iter().map(|n| &n.artikel).filter(|k| !k.is_empty()))
            .chain(ecke.spitznamen.keys());
        let texte = ecke.notizen.iter().map(|n| &n.text).chain([&ecke.bausteine, &ecke.startbausteine].into_iter().flatten().flatten().map(|b| &b.text));
        let genannt: Vec<String> = texte.flat_map(|t| verweise(t)).collect();
        let kennungen = kennungen.chain(&genannt);
        let artikel = kennungen.filter_map(|k| self.verzeichnis.finde_str(k).map(|e| (k.clone(), self.kurz(e)))).collect();
        let schlagworte = ecke
            .ordner
            .iter()
            .flat_map(|o| &o.artikel)
            .filter_map(|k| self.verzeichnis.finde_str(k).map(|e| (k.clone(), e.such.schlagworte.clone())))
            .filter(|(_, s)| !s.is_empty())
            .collect();
        Leseansicht { ecke, artikel, schlagworte, praesentationen: BTreeMap::new(), geteilt: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ordner(name: &str, darin: Option<&str>) -> Leseordner {
        Leseordner { name: name.into(), voruebergehend: false, darin: darin.map(Into::into), artikel: vec!["hafen0001".into()], ..Leseordner::default() }
    }

    #[test]
    fn ordner_liegen_nie_in_sich_selbst_und_nie_im_leeren() {
        let ecke = LeseEcke {
            ordner: vec![ordner("A", Some("c")), ordner("B", Some("A")), ordner("C", Some("B")), ordner("D", Some("D")), ordner("E", Some("weg")), ordner("F", Some(" e"))],
            ..LeseEcke::default()
        }
        .bereinigt(&LeseEcke::default());
        let ebenen: Vec<_> = ecke.ordner.iter().map(|o| (o.name.as_str(), o.darin.as_deref())).collect();
        assert_eq!(ebenen, [("A", None), ("B", Some("A")), ("C", Some("B")), ("D", None), ("E", None), ("F", Some("E"))]);
        assert!(ecke.ordner.iter().all(|o| o.artikel.len() == 1));
    }

    #[test]
    fn zwei_fenster_loeschen_sich_keine_notiz() {
        let tmp = tempfile::tempdir().unwrap();
        let d = crate::datenordner::Datenordner::neu(tmp.path().to_path_buf());
        let b = d.lege_arbeitsbereich_an("Probe", crate::datenordner::Art::Welt).unwrap();
        let notiz = |text: &str| Notiz { id: String::new(), artikel: "hafen0001".into(), praesentation: String::new(), folie: None, text: text.into(), fuer_admin: false, geaendert: jetzt(), ..Notiz::default() };
        let texte = |e: &LeseEcke| e.notizen.iter().map(|n| n.text.clone()).collect::<Vec<_>>();
        let anfang = b.aendere_lese_ecke(ADMIN, &LeseEcke::default(), LeseEcke { notizen: vec![notiz("Alt")], ..LeseEcke::default() }).unwrap();

        // Fenster 1 schreibt eine Notiz, Fenster 2 kennt sie nicht und merkt einen Artikel.
        let mut eins = anfang.clone();
        eins.notizen.push(notiz("Aus Fenster 1"));
        b.aendere_lese_ecke(ADMIN, &anfang, eins).unwrap();
        let zwei = LeseEcke { favoriten: vec!["hafen0001".into()], ..anfang.clone() };
        let stand = b.aendere_lese_ecke(ADMIN, &anfang, zwei).unwrap();
        assert_eq!(texte(&stand), ["Alt", "Aus Fenster 1"]);
        assert_eq!(stand.favoriten, ["hafen0001"]);

        // Was ein Fenster selbst löscht, ist weg, auch wenn es veraltet ist.
        let stand = b.aendere_lese_ecke(ADMIN, &anfang, LeseEcke { notizen: Vec::new(), ..anfang.clone() }).unwrap();
        assert_eq!(texte(&stand), ["Aus Fenster 1"]);
        assert_eq!(b.lese_ecke(ADMIN).unwrap(), stand);
    }

    /// So liest und schreibt 0.5.0: ohne die Angabe „in“.
    #[derive(Serialize, Deserialize)]
    struct AlterOrdner {
        name: String,
        #[serde(default)]
        artikel: Vec<String>,
    }
    #[derive(Serialize, Deserialize)]
    struct AlteEcke {
        formatversion: u32,
        ordner: Vec<AlterOrdner>,
    }

    #[test]
    fn eine_aeltere_version_verliert_nur_die_ebenen() {
        let neu = LeseEcke { ordner: vec![ordner("A", None), ordner("B", Some("A"))], ..LeseEcke::default() };
        let alt: AlteEcke = toml::from_str(&toml::to_string(&neu).unwrap()).unwrap();
        let zurueck: LeseEcke = toml::from_str(&toml::to_string(&alt).unwrap()).unwrap();
        assert_eq!(zurueck.ordner, vec![ordner("A", None), ordner("B", None)]);
    }

    #[test]
    fn bausteine_ordner_und_unbekanntes_ueberstehen_das_speichern() {
        let tmp = tempfile::tempdir().unwrap();
        let b = crate::datenordner::Datenordner::neu(tmp.path().to_path_buf()).lege_arbeitsbereich_an("Probe", crate::datenordner::Art::Welt).unwrap();
        std::fs::create_dir_all(b.ordner.join(ORDNER)).unwrap();
        // So könnte eine neuere Version schreiben.
        let datei = b.ordner.join(ORDNER).join("admin.toml");
        std::fs::write(&datei, "formatversion = 1\nzukunft = \"bleibt\"\n[[ordner]]\nname = \"Abend\"\nartikel = [\"hafen0001\"]\nfarbe = \"#aa3300\"\nsymbol = \"stern\"\ntitelbild = \"hafen0001\"\nduft = 7\n[ordner.tiefer]\nwert = true\n[[notiz]]\nid = \"n1\"\ntext = \"Hallo\"\ngeaendert = \"2026-12-20T10:00:00Z\"\noben = true\nlaut = 3\n[[baustein]]\nid = \"b1\"\nart = \"kristallkugel\"\nbreite = \"drittel\"\nglanz = \"matt\"\n").unwrap();
        let mut e = b.lese_ecke(ADMIN).unwrap();
        assert!(e.notizen[0].oben);
        e.favoriten.push("hafen0001".into());
        // Der Weg über die Oberfläche ist JSON.
        let e: LeseEcke = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
        b.speichere_lese_ecke(ADMIN, e.clone()).unwrap();
        let da = b.lese_ecke(ADMIN).unwrap();
        assert_eq!(da, e, "nichts geht verloren");
        assert_eq!(da.weitere.0["zukunft"], "bleibt");
        assert_eq!((&da.ordner[0].weitere.0["duft"], &da.ordner[0].weitere.0["tiefer"]["wert"]), (&Value::from(7), &Value::from(true)));
        assert_eq!(da.bausteine.as_ref().unwrap()[0].weitere.0["glanz"], "matt");
        // Ein leerer Wert, den TOML nicht kennt, hält das Speichern nicht auf.
        let mut j = serde_json::to_value(&da).unwrap();
        j["leer"] = Value::Null;
        b.speichere_lese_ecke(ADMIN, serde_json::from_value(j).unwrap()).unwrap();
    }

    #[test]
    fn verweise_in_notizen_werden_gefunden_und_lesbar() {
        let t = "Frag [[Der [alte] Müller|hafen0001]] nach [[nichts]] und [[Burg|x y]], dann [[Tor|berta0001]].";
        assert_eq!(verweise(t), ["hafen0001", "berta0001"]);
        assert_eq!(lesbar(t), "Frag Der [alte] Müller nach [[nichts]] und [[Burg|x y]], dann Tor.");
        assert_eq!(lesbar("ä [[ offen [[Tor|berta0001]]"), "ä [[ offen Tor");
        assert_eq!(lesbar("[["), "[[");
    }

    #[test]
    fn bausteine_werden_bereinigt_und_eine_leere_anordnung_bleibt_leer() {
        let art = |art: &str| Baustein { art: art.into(), ..Baustein::default() };
        let ordner = |o: &str| Baustein { ordner: o.into(), ..art("ordnerinhalt") };
        let e = LeseEcke { bausteine: Some(vec![art("favoriten"), art("favoriten"), ordner("A"), ordner(" a "), ordner("B"), art("text"), art("text"), art("")]), startbausteine: Some(Vec::new()), ..LeseEcke::default() };
        let e = e.bereinigt(&LeseEcke::default());
        let arten: Vec<_> = e.bausteine.as_ref().unwrap().iter().map(|b| b.art.as_str()).collect();
        assert_eq!(arten, ["favoriten", "ordnerinhalt", "ordnerinhalt", "text", "text"]);
        let text = toml::to_string(&e).unwrap();
        let wieder: LeseEcke = toml::from_str(&text).unwrap();
        assert_eq!(wieder.startbausteine, Some(Vec::new()), "alles ausgeblendet ist etwas anderes als die übliche Anordnung");
        let viele = LeseEcke { bausteine: Some(vec![art("text"); 30]), ..LeseEcke::default() }.bereinigt(&LeseEcke::default());
        assert_eq!(viele.bausteine.unwrap().len(), HOECHSTENS_BAUSTEINE);
    }
}
