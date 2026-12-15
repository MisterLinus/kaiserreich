//! Prüflauf über einen Kanka-Export (Phase 2, Schritt 1).
//!
//! Zählt Felder, Typen und Statuswerte, findet, was beim Umwandeln des
//! Textes Schwierigkeiten macht, prüft Verweise und Bilder auf fehlende
//! Ziele und zeigt, welche Sichtbarkeiten vorkommen. Dazu kommt ein
//! Vorschlag, welcher Kanka-Typ in welche Kategorie wandert. Es wird nichts
//! geschrieben; das Ergebnis ist ein Bericht.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

use serde::Deserialize;
use serde_json::Value;

use super::html::{self, Marke};
use crate::aufbau::Aufbau;
use super::{Eintrag, Export, modul_zu_verweis, modulname, wahr};

/// Marken, die sich ohne Weiteres in Markdown ausdrücken lassen.
const SCHLICHTE_MARKEN: &[&str] = &[
    "p", "br", "hr", "h1", "h2", "h3", "h4", "h5", "h6", "strong", "b", "em", "i", "ul", "ol", "li", "span", "a", "blockquote",
];

/// Die Sichtbarkeiten von Kanka, nach ihrer Nummer.
pub fn sichtbarkeit(nr: Option<u64>) -> &'static str {
    match nr {
        Some(1) => "Alle",
        Some(2) => "Nur Admin",
        Some(3) => "Admin und Ersteller",
        Some(4) => "Nur Ersteller",
        Some(5) => "Mitglieder",
        None => "ohne Angabe",
        Some(_) => "unbekannt",
    }
}

// ---------- Zuordnung ----------

/// Eine Regel: Einträge eines Kanka-Ordners mit diesen Typen oder diesen
/// Namen wandern in diese Kategorie. Namen gehen vor Typen. Ohne Typen und
/// Namen gilt die Regel für alle übrigen des Ordners.
#[derive(Debug, Clone, Deserialize)]
pub struct Regel {
    pub modul: String,
    #[serde(default)]
    pub typen: Vec<String>,
    #[serde(default)]
    pub namen: Vec<String>,
    pub kategorie: String,
    pub unter: String,
    /// Unsicherer Vorschlag, den Linus prüfen sollte.
    #[serde(default)]
    pub pruefen: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Zuordnung {
    #[serde(default, rename = "regel")]
    pub regeln: Vec<Regel>,
    #[serde(default, rename = "feld")]
    pub felder: Vec<Feldregel>,
    #[serde(default, rename = "status")]
    pub status: Vec<Statusregel>,
    #[serde(default, rename = "umleitung")]
    pub umleitungen: Vec<Umleitung>,
    #[serde(default, rename = "umbenennung")]
    pub umbenennungen: Vec<Umbenennung>,
}

/// Der Eintrag „von“ bekommt beim Import den Titel „nach“.
#[derive(Debug, Clone, Deserialize)]
pub struct Umbenennung {
    pub modul: String,
    pub von: String,
    pub nach: String,
}

/// Verweise auf den Eintrag `von` zeigen beim Import auf den Eintrag `nach`.
/// Beide behalten ihren eigenen Artikel.
#[derive(Debug, Clone, Deserialize)]
pub struct Umleitung {
    pub modul: String,
    pub von: String,
    pub nach: String,
}

/// Was eine Kanka-Statusnummer bedeutet. Mit `unter` gilt die Regel nur für
/// Einträge, die in diese Unter-Kategorie wandern, und geht dort vor.
#[derive(Debug, Clone, Deserialize)]
pub struct Statusregel {
    pub modul: String,
    pub nummer: u64,
    pub wert: String,
    #[serde(default)]
    pub unter: Option<String>,
    /// Feld im Aufbau, in das der Wert kommt.
    #[serde(default = "statusfeld")]
    pub feld: String,
}

fn statusfeld() -> String {
    "status".into()
}

/// Ein Kanka-Feld, das beim Import in ein Feld des Aufbaus wandert.
#[derive(Debug, Clone, Deserialize)]
pub struct Feldregel {
    pub modul: String,
    /// Pfad im Kanka-Eintrag, etwa `sex` oder `character_races[].race_id`.
    pub kanka: String,
    /// Kennung des Feldes im Aufbau.
    pub feld: String,
}

/// So heißt ein Eintrag ohne Typ in Regeln und Bericht.
pub const OHNE_TYP: &str = "(ohne)";

impl Zuordnung {
    pub fn aus_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Die erste passende Regel, zuerst nach Name, dann nach Typ. Beides
    /// vergleicht sie ohne Groß- und Kleinschreibung.
    /// Der neue Titel eines Eintrags, wenn die Zuordnung ihn umbenennt.
    /// Verglichen wird ohne Groß- und Kleinschreibung.
    pub fn neuer_titel(&self, modul: &str, name: &str) -> Option<&str> {
        self.umbenennungen.iter().find(|u| u.modul == modul && u.von.trim().eq_ignore_ascii_case(name.trim())).map(|u| u.nach.trim()).filter(|n| !n.is_empty())
    }

    pub fn fuer(&self, modul: &str, typ: Option<&str>, name: &str) -> Option<&Regel> {
        self.nach_name(modul, name).or_else(|| {
            let typ = typ.unwrap_or(OHNE_TYP).to_lowercase();
            let hier = || self.regeln.iter().filter(move |r| r.modul == modul);
            hier().find(|r| r.typen.iter().any(|t| t.to_lowercase() == typ)).or_else(|| hier().find(|r| r.typen.is_empty() && r.namen.is_empty()))
        })
    }

    /// Die Bedeutung einer Statusnummer für einen Eintrag, der in diese Unter-Kategorie wandert.
    pub fn status_fuer(&self, modul: &str, nummer: u64, unter: Option<&str>) -> Option<&Statusregel> {
        let hier = || self.status.iter().filter(move |r| r.modul == modul && r.nummer == nummer);
        hier()
            .find(|r| r.unter.as_deref().is_some_and(|u| unter.is_some_and(|x| x.eq_ignore_ascii_case(u))))
            .or_else(|| hier().find(|r| r.unter.is_none()))
    }

    fn nach_name(&self, modul: &str, name: &str) -> Option<&Regel> {
        let name = name.trim().to_lowercase();
        self.regeln.iter().find(|r| r.modul == modul && r.namen.iter().any(|n| n.trim().to_lowercase() == name))
    }
}

// ---------- Bericht ----------

/// Eine Stelle, die auffällt: welcher Eintrag und was.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fund {
    pub eintrag: String,
    pub was: String,
}

#[derive(Debug, Clone, Default)]
pub struct Modulzahl {
    pub modul: String,
    pub eintraege: usize,
    pub privat: usize,
    pub mit_text: usize,
    pub abschnitte: usize,
    pub vorlagen: usize,
    pub mit_bild: usize,
}

#[derive(Debug, Clone)]
pub struct Zuordnungszeile {
    pub modul: String,
    pub typ: String,
    /// Über die Namensliste zugeordnet statt über den Typ.
    pub nach_name: bool,
    pub anzahl: usize,
    pub ziel: Option<(String, String, bool)>,
}

#[derive(Debug, Default)]
pub struct Bericht {
    pub wurzel: String,
    pub kanka_version: Option<String>,
    pub module: Vec<Modulzahl>,
    /// Je Ordner: Feld (als Pfad) und wie viele Einträge es füllen.
    pub felder: BTreeMap<String, BTreeMap<String, usize>>,
    pub typen: BTreeMap<String, BTreeMap<String, usize>>,
    pub status: BTreeMap<String, BTreeMap<String, usize>>,

    pub marken: BTreeMap<String, usize>,
    pub stile: BTreeMap<String, usize>,
    pub klassen: BTreeMap<String, usize>,
    /// Art der Schwierigkeit und betroffene Einträge.
    pub schwierigkeiten: BTreeMap<String, BTreeSet<String>>,

    pub verweise: usize,
    pub verweise_mit_anzeige: usize,
    pub verweise_je_art: BTreeMap<String, usize>,
    pub fehlende_ziele: Vec<Fund>,
    pub falsche_art: Vec<Fund>,
    pub doppelte_verweise: usize,
    pub eintraege_mit_doppelten: usize,
    pub erwaehnungen_ohne_ziel: usize,
    pub bezuege: BTreeMap<String, (usize, usize)>,
    pub fehlende_bezuege: Vec<Fund>,

    pub bilder: Vec<(String, usize)>,
    pub fehlende_bilder: Vec<Fund>,
    pub galerie_unbenutzt: usize,
    pub galerie_unbenutzt_groesse: u64,
    pub altbilder_unbenutzt: usize,

    pub sicht: Vec<(String, usize)>,
    pub privat_verlinkt: Vec<Fund>,
    pub privat_unter_oeffentlich: Vec<Fund>,

    pub zeiten: Vec<(String, usize)>,
    pub gleiche_namen: Vec<(String, Vec<String>)>,
    pub zuordnung: Vec<Zuordnungszeile>,
    /// Namen aus Namensregeln, die zu keinem Eintrag passen.
    pub namen_ohne_treffer: Vec<Fund>,
    /// Kanka-Feld, Ordner, Feld im Aufbau, wie viele Einträge es füllen.
    pub feldzahlen: Vec<(String, String, String, usize)>,
    /// Ordner, Statusnummer, Bedeutung (None: keine Regel), Anzahl.
    pub statuszahlen: Vec<(String, u64, Option<String>, usize)>,
    /// Was an Zuordnung und Aufbau nicht zusammenpasst. Nur mit Aufbau geprüft.
    pub aufbau_maengel: Option<Vec<String>>,
    pub unlesbar: Vec<Fund>,
}

fn plus<K: Ord>(karte: &mut BTreeMap<K, usize>, k: K) {
    *karte.entry(k).or_default() += 1;
}

fn bezeichnung(e: &Eintrag) -> String {
    format!("{} ({})", e.name(), modulname(&e.modul))
}

/// Zählt, welche Felder gefüllt sind, als Pfad wie `entity.posts[].name`.
fn felder(wert: &Value, pfad: &str, tiefe: usize, ziel: &mut BTreeMap<String, usize>, gesehen: &mut BTreeSet<String>) {
    match wert {
        Value::Object(o) => {
            for (k, v) in o {
                // Kanka liefert manche Listen doppelt, einmal in anderer Schreibweise.
                if matches!(k.as_str(), "created_at" | "updated_at" | "created_by" | "updated_by" | "deleted_at" | "deleted_by" | "characterRaces" | "characterFamilies" | "characterTraits" | "organisationMemberships") {
                    continue;
                }
                let p = if pfad.is_empty() { k.clone() } else { format!("{pfad}.{k}") };
                if tiefe < 3 {
                    felder(v, &p, tiefe + 1, ziel, gesehen);
                }
            }
        }
        Value::Array(a) => {
            for v in a {
                felder(v, &format!("{pfad}[]"), tiefe, ziel, gesehen);
            }
        }
        Value::Null | Value::Bool(false) => {}
        Value::String(s) if s.trim().is_empty() => {}
        _ => {
            // Je Eintrag zählt ein Feld nur einmal.
            if gesehen.insert(pfad.to_string()) {
                plus(ziel, pfad.to_string());
            }
        }
    }
}

pub fn pruefe(export: &Export, zuordnung: &Zuordnung, aufbau: Option<&Aufbau>) -> Bericht {
    let mut b = Bericht { wurzel: export.wurzel.display().to_string(), kanka_version: export.kanka_version.clone(), ..Default::default() };
    b.unlesbar = export.unlesbar.iter().map(|(p, g)| Fund { eintrag: p.display().to_string(), was: g.clone() }).collect();

    // Verzeichnisse: Entity-Nummer und Nummer im Ordner.
    let mut nach_entity: HashMap<u64, &Eintrag> = HashMap::new();
    let mut nach_eigener: HashMap<(&str, u64), &Eintrag> = HashMap::new();
    for e in &export.eintraege {
        if let Some(id) = e.entity_id() {
            nach_entity.insert(id, e);
        }
        if let Some(id) = e.eigene_id() {
            nach_eigener.insert((e.modul.as_str(), id), e);
        }
    }

    let mut benutzte_galerie: BTreeSet<&str> = BTreeSet::new();
    let mut benutzte_altbilder: BTreeSet<String> = BTreeSet::new();
    let mut sicht: BTreeMap<String, usize> = BTreeMap::new();
    let mut zeiten: BTreeMap<String, usize> = BTreeMap::new();
    let mut bilder: BTreeMap<String, usize> = BTreeMap::new();
    let mut namen: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut zuordnung_zahl: BTreeMap<(String, String, bool), usize> = BTreeMap::new();
    let mut feldzahl: BTreeMap<(String, String), usize> = BTreeMap::new();
    // Kategorie, Feld, Ordner und Kanka-Feld, wo ein Eintrag das Feld wirklich füllt.
    let mut gebraucht: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    let mut statuszahl: BTreeMap<(String, u64, Option<String>), usize> = BTreeMap::new();
    // Kategorie, Feld und Wert jedes vorkommenden Status.
    let mut statuswerte: BTreeSet<(String, String, String)> = BTreeSet::new();

    for modul in export.module() {
        let mut zahl = Modulzahl { modul: modul.to_string(), ..Default::default() };
        let mut felder_hier: BTreeMap<String, usize> = BTreeMap::new();
        for e in export.im_modul(modul) {
            zahl.eintraege += 1;
            zahl.privat += e.privat() as usize;
            zahl.mit_text += !e.text().trim().is_empty() as usize;
            zahl.vorlagen += e.vorlage() as usize;
            let abschnitte = e.abschnitte();
            zahl.abschnitte += abschnitte.len();
            felder(&e.roh, "", 0, &mut felder_hier, &mut BTreeSet::new());
            plus(b.typen.entry(modul.to_string()).or_default(), e.typ().unwrap_or(OHNE_TYP).to_string());
            plus(b.status.entry(modul.to_string()).or_default(), e.status().map(|s| s.to_string()).unwrap_or_else(|| "ohne".into()));
            let nach_name = zuordnung.nach_name(modul, e.name()).is_some();
            plus(&mut zuordnung_zahl, (modul.to_string(), e.typ().unwrap_or(OHNE_TYP).to_string(), nach_name));
            let ziel = zuordnung.fuer(modul, e.typ(), e.name());
            if let Some(nr) = e.status() {
                let regel = zuordnung.status_fuer(modul, nr, ziel.map(|r| r.unter.as_str()));
                plus(&mut statuszahl, (modul.to_string(), nr, regel.map(|r| r.wert.clone())));
                if let (Some(z), Some(st)) = (ziel, regel) {
                    statuswerte.insert((z.kategorie.clone(), st.feld.clone(), st.wert.clone()));
                }
            }
            for f in zuordnung.felder.iter().filter(|f| f.modul == modul) {
                if gefuellt(&e.roh, &f.kanka) {
                    plus(&mut feldzahl, (modul.to_string(), f.kanka.clone()));
                    if let Some(r) = ziel {
                        gebraucht.insert((r.kategorie.clone(), f.feld.clone(), modul.to_string(), f.kanka.clone()));
                    }
                }
            }
            namen.entry(e.name().trim().to_lowercase()).or_default().push(bezeichnung(e));
            let wer = bezeichnung(e);

            // Text und Abschnitte.
            let mut texte: Vec<(&str, Option<u64>)> = vec![(e.text(), None)];
            texte.extend(abschnitte.iter().map(|a| (a.text, a.sichtbarkeit)));
            for a in &abschnitte {
                plus(&mut sicht, format!("Unterabschnitte: {}", sichtbarkeit(a.sichtbarkeit)));
            }
            let mut ziele_hier: BTreeMap<u64, usize> = BTreeMap::new();
            for (text, _) in &texte {
                pruefe_html(text, &wer, &mut b);
                for v in html::verweise(text) {
                    b.verweise += 1;
                    b.verweise_mit_anzeige += v.anzeige.is_some() as usize;
                    plus(&mut b.verweise_je_art, v.art.clone());
                    *ziele_hier.entry(v.id).or_default() += 1;
                    match nach_entity.get(&v.id) {
                        None => b.fehlende_ziele.push(Fund { eintrag: wer.clone(), was: format!("[{}:{}{}]", v.art, v.id, v.anzeige.as_ref().map(|a| format!("|{a}")).unwrap_or_default()) }),
                        Some(ziel) => {
                            if modul_zu_verweis(&v.art) != Some(ziel.modul.as_str()) {
                                b.falsche_art.push(Fund { eintrag: wer.clone(), was: format!("[{}:{}] zeigt auf {}", v.art, v.id, bezeichnung(ziel)) });
                            }
                            if !e.privat() && ziel.privat() {
                                b.privat_verlinkt.push(Fund { eintrag: wer.clone(), was: bezeichnung(ziel) });
                            }
                        }
                    }
                }
            }
            let doppelt: usize = ziele_hier.values().filter(|z| **z > 1).map(|z| z - 1).sum();
            b.doppelte_verweise += doppelt;
            b.eintraege_mit_doppelten += (doppelt > 0) as usize;

            for m in e.entity()["mentions"].as_array().into_iter().flatten() {
                if m["target_id"].as_u64().is_some_and(|t| !nach_entity.contains_key(&t)) {
                    b.erwaehnungen_ohne_ziel += 1;
                }
            }

            // Bezüge über Nummern.
            let mut bezug = |name: &str, id: Option<u64>, ziel_modul: Option<&str>| {
                let Some(id) = id else { return };
                let da = nach_entity.contains_key(&id) || ziel_modul.is_some_and(|m| nach_eigener.contains_key(&(m, id)));
                let z = b.bezuege.entry(name.to_string()).or_default();
                z.0 += 1;
                if !da {
                    z.1 += 1;
                    b.fehlende_bezuege.push(Fund { eintrag: wer.clone(), was: format!("{name} {id}") });
                }
            };
            bezug("Übergeordneter Eintrag", e.entity()["parent_id"].as_u64(), Some(modul));
            for l in e.entity()["entityLocations"].as_array().into_iter().flatten() {
                bezug("Ort des Eintrags", l["location_id"].as_u64(), Some("locations"));
            }
            for p in e.entity()["posts"].as_array().into_iter().flatten() {
                bezug("Ort eines Unterabschnitts", p["location_id"].as_u64(), Some("locations"));
            }
            for r in e.roh["character_races"].as_array().into_iter().flatten() {
                bezug("Volk eines Charakters", r["race_id"].as_u64(), Some("races"));
                if wahr(&r["is_private"]) {
                    plus(&mut sicht, "Volk eines Charakters: privat".into());
                }
            }
            for f in e.roh["character_families"].as_array().into_iter().flatten() {
                bezug("Familie eines Charakters", f["family_id"].as_u64(), Some("families"));
                if wahr(&f["is_private"]) {
                    plus(&mut sicht, "Familie eines Charakters: privat".into());
                }
            }
            for o in e.roh["organisation_memberships"].as_array().into_iter().flatten() {
                bezug("Mitgliedschaft", o["organisation_id"].as_u64(), Some("organisations"));
                plus(&mut sicht, format!("Mitgliedschaften: {}", if wahr(&o["is_private"]) { "privat" } else { "öffentlich" }));
            }
            for r in e.entity()["relationships"].as_array().into_iter().flatten() {
                bezug("Beziehung", r["target_id"].as_u64(), None);
                plus(&mut sicht, format!("Beziehungen: {}", sichtbarkeit(r["visibility_id"].as_u64())));
            }
            bezug("Ort einer Karte", e.roh["location_id"].as_u64().filter(|_| modul == "maps"), Some("locations"));
            for m in e.roh["markers"].as_array().into_iter().flatten() {
                bezug("Markierung auf einer Karte", m["entity_id"].as_u64(), None);
                plus(&mut sicht, format!("Markierungen auf Karten: {}", sichtbarkeit(m["visibility_id"].as_u64())));
            }
            for c in e.roh["itemCreators"].as_array().into_iter().flatten() {
                bezug("Schöpfer eines Gegenstands", c["creator_id"].as_u64(), None);
            }
            bezug("Verfasser eines Journals", e.roh["author_id"].as_u64(), None);

            // Übergeordnet privat, selbst öffentlich.
            if let Some(eltern) = e.entity()["parent_id"].as_u64().and_then(|p| nach_entity.get(&p).or_else(|| nach_eigener.get(&(modul, p)))) {
                if eltern.privat() && !e.privat() {
                    b.privat_unter_oeffentlich.push(Fund { eintrag: wer.clone(), was: bezeichnung(eltern) });
                }
            }
            if wahr(&e.entity()["is_attributes_private"]) {
                plus(&mut sicht, "Eigenschaften des Eintrags: privat".into());
            }
            if modul == "characters" && !wahr(&e.roh["is_personality_visible"]) {
                plus(&mut sicht, "Persönlichkeit eines Charakters: verborgen".into());
            }
            plus(&mut sicht, format!("Einträge: {}", if e.privat() { "privat" } else { "öffentlich" }));

            // Daten.
            for r in e.entity()["reminders"].as_array().into_iter().flatten() {
                plus(&mut zeiten, "Kalenderdaten (Geburt, Tod und andere)".into());
                plus(&mut sicht, format!("Kalenderdaten: {}", sichtbarkeit(r["visibility_id"].as_u64())));
                if r["year"].as_i64().is_some_and(|j| j < 0) {
                    plus(&mut zeiten, "davon mit negativem Jahr (vor dem Großen Krieg)".into());
                }
                if r["year"].as_i64() == Some(0) {
                    plus(&mut zeiten, "davon mit Jahr 0".into());
                }
                if r["calendar_id"].as_u64().is_some_and(|k| !nach_eigener.contains_key(&("calendars", k))) {
                    plus(&mut zeiten, "davon mit unbekanntem Kalender".into());
                }
            }
            if e.roh["date"].as_str().is_some_and(|d| !d.trim().is_empty()) {
                plus(&mut zeiten, format!("Freitext-Datum bei {}", modulname(modul)));
            }

            // Bilder.
            let galerie_bild = |uuid: &str, art: &str, b: &mut Bericht, bilder: &mut BTreeMap<String, usize>| {
                plus(bilder, art.to_string());
                match export.galerie.get(uuid) {
                    Some(g) if g.datei.is_some() => {}
                    Some(_) => b.fehlende_bilder.push(Fund { eintrag: wer.clone(), was: format!("{art}: Bilddatei fehlt in der Galerie") }),
                    None => b.fehlende_bilder.push(Fund { eintrag: wer.clone(), was: format!("{art}: nicht in der Galerie") }),
                }
            };
            if let Some(uuid) = e.entity()["image_uuid"].as_str() {
                zahl.mit_bild += 1;
                benutzte_galerie.insert(export.galerie.get_key_value(uuid).map(|(k, _)| k.as_str()).unwrap_or(""));
                galerie_bild(uuid, "Hauptbild", &mut b, &mut bilder);
            }
            if let Some(uuid) = e.entity()["header_uuid"].as_str() {
                benutzte_galerie.insert(export.galerie.get_key_value(uuid).map(|(k, _)| k.as_str()).unwrap_or(""));
                galerie_bild(uuid, "Kopfbild", &mut b, &mut bilder);
            }
            for pfad in [e.entity()["image_path"].as_str(), e.entity()["header_image"].as_str()].into_iter().flatten() {
                plus(&mut bilder, "Altbild (Ordner w)".into());
                let pfad = pfad.trim_start_matches('/').to_string();
                if export.altbilder.contains_key(&pfad) {
                    benutzte_altbilder.insert(pfad);
                } else {
                    b.fehlende_bilder.push(Fund { eintrag: wer.clone(), was: format!("Altbild fehlt: {pfad}") });
                }
            }
            for (text, _) in &texte {
                for (uuid, _) in export.galerie.iter().filter(|(u, _)| text.contains(u.as_str())) {
                    benutzte_galerie.insert(uuid);
                    plus(&mut bilder, "Galeriebild im Text".into());
                }
            }
        }
        b.felder.insert(modul.to_string(), felder_hier);
        b.module.push(zahl);
    }

    for g in export.galerie.values().filter(|g| !g.ordner) {
        plus(&mut sicht, format!("Galeriebilder: {}", sichtbarkeit(g.sichtbarkeit)));
    }
    for (uuid, g) in &export.galerie {
        if !g.ordner && !benutzte_galerie.contains(uuid.as_str()) {
            b.galerie_unbenutzt += 1;
            b.galerie_unbenutzt_groesse += g.datei.unwrap_or(0);
        }
    }
    b.altbilder_unbenutzt = export.altbilder.keys().filter(|k| !benutzte_altbilder.contains(*k)).count();
    bilder.insert("Galerie insgesamt".into(), export.galerie.values().filter(|g| !g.ordner).count());
    bilder.insert("Galerie: Bilddatei fehlt".into(), export.galerie.values().filter(|g| !g.ordner && g.datei.is_none()).count());
    bilder.insert("Dateien im Ordner w".into(), export.altbilder.len());

    b.sicht = sicht.into_iter().collect();
    b.zeiten = zeiten.into_iter().collect();
    b.bilder = bilder.into_iter().collect();
    b.gleiche_namen = namen.into_iter().filter(|(_, v)| v.len() > 1).map(|(_, v)| (v[0].rsplit_once(" (").map(|x| x.0.to_string()).unwrap_or_default(), v)).collect();
    for liste in [&mut b.fehlende_ziele, &mut b.falsche_art, &mut b.fehlende_bezuege, &mut b.fehlende_bilder, &mut b.privat_verlinkt, &mut b.privat_unter_oeffentlich] {
        liste.sort();
        liste.dedup();
    }
    // Zuordnung in der Reihenfolge der Ordner, je Ordner nach Anzahl.
    for modul in export.module() {
        let mut zeilen: Vec<Zuordnungszeile> = zuordnung_zahl
            .iter()
            .filter(|((m, _, _), _)| m == modul)
            .map(|((m, t, nach_name), n)| {
                let regel = if *nach_name {
                    // Alle Einträge dieser Zeile hat eine Namensregel erfasst; welche, zeigt das erste Ziel.
                    export.im_modul(m).find(|e| e.typ().unwrap_or(OHNE_TYP) == t && zuordnung.nach_name(m, e.name()).is_some()).and_then(|e| zuordnung.nach_name(m, e.name()))
                } else {
                    zuordnung.fuer(m, (t != OHNE_TYP).then_some(t.as_str()), "")
                };
                Zuordnungszeile { modul: m.clone(), typ: t.clone(), nach_name: *nach_name, anzahl: *n, ziel: regel.map(|r| (r.kategorie.clone(), r.unter.clone(), r.pruefen)) }
            })
            .collect();
        zeilen.sort_by(|a, b| b.anzahl.cmp(&a.anzahl).then(a.typ.cmp(&b.typ)));
        b.zuordnung.extend(zeilen);
    }
    for r in &zuordnung.regeln {
        for n in &r.namen {
            if !export.im_modul(&r.modul).any(|e| e.name().trim().to_lowercase() == n.trim().to_lowercase()) {
                b.namen_ohne_treffer.push(Fund { eintrag: modulname(&r.modul).to_string(), was: n.clone() });
            }
        }
    }
    b.feldzahlen = zuordnung.felder.iter().map(|f| (f.kanka.clone(), f.modul.clone(), f.feld.clone(), feldzahl.get(&(f.modul.clone(), f.kanka.clone())).copied().unwrap_or(0))).collect();
    b.statuszahlen = statuszahl.into_iter().map(|((m, nr, w), n)| (m, nr, w, n)).collect();
    b.aufbau_maengel = aufbau.map(|a| {
        let mut m = passt_zum_aufbau(a, zuordnung, &gebraucht);
        for (kat, feld, wert) in &statuswerte {
            let Some(k) = a.kategorie_namens(kat) else { continue };
            match k.felder.iter().find(|f| &f.kennung == feld) {
                None => m.push(format!("Das Feld „{feld}“ für den Status fehlt in {} im Aufbau.", k.name)),
                Some(f) if !f.optionen.iter().any(|o| o == wert) => m.push(format!("Der Status „{wert}“ fehlt in {} unter den Werten von {}.", k.name, f.name)),
                _ => {}
            }
        }
        m.dedup();
        m
    });
    b
}

/// Ob ein Pfad wie `character_races[].race_id` im Eintrag einen Wert hat.
pub fn gefuellt(wert: &Value, pfad: &str) -> bool {
    let Some((kopf, rest)) = pfad.split_once('.').map(|(a, b)| (a, Some(b))).or(Some((pfad, None))) else { return false };
    let (name, liste) = match kopf.strip_suffix("[]") {
        Some(n) => (n, true),
        None => (kopf, false),
    };
    let teil = &wert[name];
    let weiter = |v: &Value| match rest {
        Some(r) => gefuellt(v, r),
        None => match v {
            Value::Null => false,
            Value::String(s) => !s.trim().is_empty(),
            Value::Array(a) => !a.is_empty(),
            _ => true,
        },
    };
    if liste { teil.as_array().is_some_and(|a| a.iter().any(weiter)) } else { weiter(teil) }
}

/// Prüft, ob jede Kategorie, Unter-Kategorie und jedes Feld der Zuordnung im Aufbau steht.
fn passt_zum_aufbau(aufbau: &Aufbau, zuordnung: &Zuordnung, gebraucht: &BTreeSet<(String, String, String, String)>) -> Vec<String> {
    let mut m = aufbau.maengel();
    let mut gemeldet = BTreeSet::new();
    for r in &zuordnung.regeln {
        match aufbau.kategorie_namens(&r.kategorie) {
            None => {
                if gemeldet.insert(r.kategorie.clone()) {
                    m.push(format!("Die Kategorie „{}“ aus der Zuordnung fehlt im Aufbau.", r.kategorie));
                }
            }
            Some(k) if !k.unter.iter().any(|u| u.to_lowercase() == r.unter.to_lowercase()) => {
                if gemeldet.insert(format!("{}/{}", r.kategorie, r.unter)) {
                    m.push(format!("Die Unter-Kategorie „{}“ fehlt in {} im Aufbau.", r.unter, k.name));
                }
            }
            _ => {}
        }
    }
    // Ein Feld muss nur dort stehen, wo ein Eintrag es wirklich mitbringt.
    for (kat, feld, modul, kanka) in gebraucht {
        if let Some(k) = aufbau.kategorie_namens(kat) {
            if !k.felder.iter().any(|x| &x.kennung == feld) && gemeldet.insert(format!("{}:{feld}", k.name)) {
                m.push(format!("Das Feld „{feld}“ (aus Kanka {} {kanka}) fehlt in {} im Aufbau.", modulname(modul), k.name));
            }
        }
    }
    m
}

fn pruefe_html(text: &str, wer: &str, b: &mut Bericht) {
    let marken: Vec<Marke> = html::marken(text);
    for m in marken.iter().filter(|m| !m.schliessend) {
        plus(&mut b.marken, m.name.clone());
        let mut arten: Vec<String> = Vec::new();
        let mut schwer = |art: &str| arten.push(art.to_string());
        match m.name.as_str() {
            "table" => schwer("Tabellen"),
            "img" => schwer("Eingebettete Bilder"),
            "iframe" | "video" | "audio" | "embed" | "object" => schwer("Eingebettete Medien"),
            "font" => schwer("Veraltete Schriftmarke <font>"),
            "u" | "ins" => schwer("Unterstrichen (<u>, <ins>)"),
            "div" => schwer("Blöcke <div>"),
            "blockquote" => schwer("Zitatblöcke"),
            "h1" => schwer("Überschrift der obersten Stufe <h1>"),
            "a" => {
                if m.attribut("href").is_some_and(|h| h.starts_with("http")) {
                    schwer("Links nach außen");
                }
            }
            n if !SCHLICHTE_MARKEN.contains(&n) && !matches!(n, "thead" | "tbody" | "tr" | "td" | "th") => schwer(&format!("Seltene Marke <{n}>")),
            _ => {}
        }
        if let Some(stil) = m.attribut("style") {
            for e in html::stil_eigenschaften(stil) {
                if matches!(e.as_str(), "color" | "background-color" | "background" | "font-size" | "font-family") {
                    schwer(&format!("Fremdformatierung: {e}"));
                }
                plus(&mut b.stile, e);
            }
        }
        for art in arten {
            b.schwierigkeiten.entry(art).or_default().insert(wer.to_string());
        }
        if let Some(klasse) = m.attribut("class") {
            for k in klasse.split_whitespace() {
                plus(&mut b.klassen, k.to_string());
            }
        }
    }
}

// ---------- Ausgabe ----------

fn liste(aus: &mut String, funde: &[Fund], hoechstens: usize) {
    for f in funde.iter().take(hoechstens) {
        let _ = writeln!(aus, "- {}: {}", f.eintrag, f.was);
    }
    if funde.len() > hoechstens {
        let _ = writeln!(aus, "- … und {} weitere", funde.len() - hoechstens);
    }
    if funde.is_empty() {
        let _ = writeln!(aus, "- keine");
    }
}

impl Bericht {
    pub fn markdown(&self) -> String {
        let mut a = String::new();
        let w = &mut a;
        let gesamt: usize = self.module.iter().map(|m| m.eintraege).sum();
        let _ = writeln!(w, "# Prüfbericht Kanka-Export\n");
        let _ = writeln!(w, "Export: `{}`, Kanka-Version {}. Der Export wurde nur gelesen.\n", self.wurzel, self.kanka_version.as_deref().unwrap_or("unbekannt"));

        let _ = writeln!(w, "## 1. Überblick\n");
        let _ = writeln!(w, "| Kanka-Ordner | Einträge | davon privat | mit Text | Unterabschnitte | Vorlagen | mit Bild |\n|---|---:|---:|---:|---:|---:|---:|");
        for m in &self.module {
            let _ = writeln!(w, "| {} | {} | {} | {} | {} | {} | {} |", modulname(&m.modul), m.eintraege, m.privat, m.mit_text, m.abschnitte, m.vorlagen, m.mit_bild);
        }
        let s = |f: fn(&Modulzahl) -> usize| self.module.iter().map(f).sum::<usize>();
        let _ = writeln!(w, "| **Zusammen** | **{gesamt}** | **{}** | **{}** | **{}** | **{}** | **{}** |\n", s(|m| m.privat), s(|m| m.mit_text), s(|m| m.abschnitte), s(|m| m.vorlagen), s(|m| m.mit_bild));
        if !self.unlesbar.is_empty() {
            let _ = writeln!(w, "Nicht lesbare Dateien:\n");
            liste(w, &self.unlesbar, 50);
            let _ = writeln!(w);
        }

        let _ = writeln!(w, "## 2. Typen und Statuswerte je Ordner\n");
        let _ = writeln!(w, "Der Typ ist in Kanka ein freier Text. Die Namen der Statuswerte stehen nicht im Export, nur ihre Nummern.\n");
        for m in &self.module {
            let typen = &self.typen[&m.modul];
            let mut t: Vec<_> = typen.iter().collect();
            t.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            let _ = writeln!(w, "**{}** ({} Typen): {}\n", modulname(&m.modul), t.len(), t.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
            let status = &self.status[&m.modul];
            if status.keys().any(|k| k != "ohne") {
                let _ = writeln!(w, "Status: {}\n", status.iter().map(|(k, v)| format!("Nr. {k}: {v}").replace("Nr. ohne", "ohne")).collect::<Vec<_>>().join(", "));
            }
        }

        let _ = writeln!(w, "## 3. Zuordnung zu den Kategorien\n");
        let _ = writeln!(w, "Ein Fragezeichen heißt: unsicherer Vorschlag, bitte prüfen. „—“ heißt: keine Regel passt. „nach Namensliste“ heißt: zugeordnet über den Namen statt über den Typ.\n");
        let _ = writeln!(w, "| Kanka-Ordner | Kanka-Typ | Einträge | Kategorie | Unter-Kategorie |\n|---|---|---:|---|---|");
        for z in &self.zuordnung {
            let (k, u) = match &z.ziel {
                Some((k, u, p)) => (k.clone(), format!("{u}{}", if *p { " ?" } else { "" })),
                None => ("—".into(), "—".into()),
            };
            let typ = if z.nach_name { format!("{}, nach Namensliste", z.typ) } else { z.typ.clone() };
            let _ = writeln!(w, "| {} | {typ} | {} | {k} | {u} |", modulname(&z.modul), z.anzahl);
        }
        let mut je_kategorie: BTreeMap<&str, usize> = BTreeMap::new();
        for z in &self.zuordnung {
            *je_kategorie.entry(z.ziel.as_ref().map(|x| x.0.as_str()).unwrap_or("ohne Zuordnung")).or_default() += z.anzahl;
        }
        let unsicher: usize = self.zuordnung.iter().filter(|z| z.ziel.as_ref().is_none_or(|x| x.2)).map(|z| z.anzahl).sum();
        let _ = writeln!(w, "\nJe Kategorie: {}. Unsicher oder ohne Regel: {unsicher} Einträge.\n", je_kategorie.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
        if !self.namen_ohne_treffer.is_empty() {
            let _ = writeln!(w, "**Namen in der Zuordnung, die zu keinem Eintrag passen** ({}):\n", self.namen_ohne_treffer.len());
            liste(w, &self.namen_ohne_treffer, 100);
            let _ = writeln!(w);
        }
        if !self.feldzahlen.is_empty() {
            let _ = writeln!(w, "**Felder aus Kanka** (wie viele Einträge das Kanka-Feld füllen):\n");
            let _ = writeln!(w, "| Kanka-Ordner | Kanka-Feld | Feld im Aufbau | gefüllt |\n|---|---|---|---:|");
            for (kanka, modul, feld, n) in &self.feldzahlen {
                let _ = writeln!(w, "| {} | `{kanka}` | {feld} | {n} |", modulname(modul));
            }
            let _ = writeln!(w);
        }
        if !self.statuszahlen.is_empty() {
            let _ = writeln!(w, "**Statuswerte** (Kanka-Nummer und ihre Bedeutung):\n");
            let _ = writeln!(w, "| Kanka-Ordner | Nummer | Bedeutung | Einträge |\n|---|---:|---|---:|");
            for (modul, nr, wert, n) in &self.statuszahlen {
                let _ = writeln!(w, "| {} | {nr} | {} | {n} |", modulname(modul), wert.as_deref().unwrap_or("— (wird nicht übernommen)"));
            }
            let _ = writeln!(w);
        }
        match &self.aufbau_maengel {
            None => {}
            Some(m) if m.is_empty() => {
                let _ = writeln!(w, "**Abgleich mit dem Aufbau:** Alle Kategorien, Unter-Kategorien und Felder der Zuordnung stehen im Aufbau.\n");
            }
            Some(m) => {
                let _ = writeln!(w, "**Abgleich mit dem Aufbau: {} Mängel**\n", m.len());
                for x in m {
                    let _ = writeln!(w, "- {x}");
                }
                let _ = writeln!(w);
            }
        }

        let _ = writeln!(w, "## 4. Text: was beim Umwandeln Schwierigkeiten macht\n");
        let mut m: Vec<_> = self.marken.iter().collect();
        m.sort_by(|a, b| b.1.cmp(a.1));
        let _ = writeln!(w, "Vorkommende HTML-Marken: {}\n", m.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
        let mut st: Vec<_> = self.stile.iter().collect();
        st.sort_by(|a, b| b.1.cmp(a.1));
        let _ = writeln!(w, "Eigenschaften in style-Attributen: {}\n", if st.is_empty() { "keine".into() } else { st.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ") });
        let mut kl: Vec<_> = self.klassen.iter().collect();
        kl.sort_by(|a, b| b.1.cmp(a.1));
        let _ = writeln!(w, "Klassen: {}\n", if kl.is_empty() { "keine".into() } else { kl.iter().take(30).map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ") });
        for (art, eintraege) in &self.schwierigkeiten {
            let namen: Vec<&str> = eintraege.iter().map(String::as_str).collect();
            let gezeigt = namen.iter().take(40).copied().collect::<Vec<_>>().join(", ");
            let mehr = if namen.len() > 40 { format!(" … und {} weitere", namen.len() - 40) } else { String::new() };
            let _ = writeln!(w, "- **{art}** ({} Einträge): {gezeigt}{mehr}", namen.len());
        }
        let _ = writeln!(w);

        let _ = writeln!(w, "## 5. Verweise\n");
        let mut va: Vec<_> = self.verweise_je_art.iter().collect();
        va.sort_by(|a, b| b.1.cmp(a.1));
        let _ = writeln!(
            w,
            "{} Verweise im Text, davon {} mit eigenem Anzeigetext. Nach Art: {}.\n",
            self.verweise,
            self.verweise_mit_anzeige,
            va.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ")
        );
        let _ = writeln!(w, "Mehrfache Verweise auf dasselbe Ziel im selben Eintrag: {} in {} Einträgen (der Import behält je Ziel nur den ersten).\n", self.doppelte_verweise, self.eintraege_mit_doppelten);
        let _ = writeln!(w, "**Verweise auf Einträge, die es im Export nicht gibt** ({}):\n", self.fehlende_ziele.len());
        liste(w, &self.fehlende_ziele, 200);
        let _ = writeln!(w, "\n**Verweise, deren Art nicht zum Ziel passt** ({}):\n", self.falsche_art.len());
        liste(w, &self.falsche_art, 100);
        let _ = writeln!(w, "\nErwähnungen (Kankas eigene Liste der Verweise) ohne Ziel: {}\n", self.erwaehnungen_ohne_ziel);
        let _ = writeln!(w, "**Bezüge über Nummern** (Volk, Familie, Mitgliedschaft, Ort, übergeordneter Eintrag …):\n");
        let _ = writeln!(w, "| Bezug | Anzahl | ohne Ziel |\n|---|---:|---:|");
        for (name, (n, fehlt)) in &self.bezuege {
            let _ = writeln!(w, "| {name} | {n} | {fehlt} |");
        }
        let _ = writeln!(w, "\nBezüge ohne Ziel ({}):\n", self.fehlende_bezuege.len());
        liste(w, &self.fehlende_bezuege, 100);
        let _ = writeln!(w);

        let _ = writeln!(w, "## 6. Bilder\n");
        for (k, v) in &self.bilder {
            let _ = writeln!(w, "- {k}: {v}");
        }
        let _ = writeln!(w, "- Galeriebilder, die kein Eintrag als Haupt- oder Kopfbild nutzt und die kein Text nennt: {} ({:.1} MB)", self.galerie_unbenutzt, self.galerie_unbenutzt_groesse as f64 / 1_000_000.0);
        let _ = writeln!(w, "- Dateien im Ordner w, auf die nichts zeigt: {}\n", self.altbilder_unbenutzt);
        let _ = writeln!(w, "**Bilder, die fehlen** ({}):\n", self.fehlende_bilder.len());
        liste(w, &self.fehlende_bilder, 100);
        let _ = writeln!(w);

        let _ = writeln!(w, "## 7. Sichtbarkeiten\n");
        let _ = writeln!(w, "Die Nummern der Sichtbarkeit sind nach Kankas üblicher Bedeutung benannt (1 Alle, 2 Nur Admin, 3 Admin und Ersteller, 4 Nur Ersteller, 5 Mitglieder).\n");
        for (k, v) in &self.sicht {
            let _ = writeln!(w, "- {k}: {v}");
        }
        let _ = writeln!(w, "\n**Öffentliche Einträge, die auf private verweisen** ({}). Für die spätere Freigabe an Spieler wichtig: Der Verweis darf dort nicht zum privaten Eintrag führen.\n", self.privat_verlinkt.len());
        liste(w, &self.privat_verlinkt, 80);
        let _ = writeln!(w, "\n**Öffentliche Einträge unter einem privaten übergeordneten Eintrag** ({}):\n", self.privat_unter_oeffentlich.len());
        liste(w, &self.privat_unter_oeffentlich, 80);
        let _ = writeln!(w);

        let _ = writeln!(w, "## 8. Daten und Zeiten\n");
        for (k, v) in &self.zeiten {
            let _ = writeln!(w, "- {k}: {v}");
        }
        let _ = writeln!(w);

        let _ = writeln!(w, "## 9. Gleiche Namen\n");
        let _ = writeln!(w, "Wichtig für die Auto-Verlinkung und die Umschreibliste: {} Namen kommen mehrfach vor.\n", self.gleiche_namen.len());
        for (_, v) in self.gleiche_namen.iter().take(150) {
            let _ = writeln!(w, "- {}", v.join(" · "));
        }
        if self.gleiche_namen.len() > 150 {
            let _ = writeln!(w, "- … und {} weitere", self.gleiche_namen.len() - 150);
        }
        let _ = writeln!(w);

        let _ = writeln!(w, "## 10. Gefüllte Felder je Ordner\n");
        let _ = writeln!(w, "Wie viele Einträge ein Feld füllen. Zeitstempel und Ersteller sind weggelassen.\n");
        for m in &self.module {
            let _ = writeln!(w, "**{}** ({} Einträge)\n", modulname(&m.modul), m.eintraege);
            for (pfad, n) in &self.felder[&m.modul] {
                let _ = writeln!(w, "- `{pfad}`: {n}");
            }
            let _ = writeln!(w);
        }
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use std::path::Path;

    fn lege(wurzel: &Path, modul: &str, name: &str, wert: Value) {
        fs::create_dir_all(wurzel.join(modul)).unwrap();
        fs::write(wurzel.join(modul).join(format!("{name}.json")), wert.to_string()).unwrap();
    }

    /// Ein kleiner, ausgedachter Export.
    fn probe(wurzel: &Path) {
        fs::write(wurzel.join("info.json"), r#"{"kanka_version":"4.1"}"#).unwrap();
        lege(wurzel, "characters", "anna", json!({
            "id": 1, "name": "Anna", "is_private": 0, "is_personality_visible": true, "sex": "weiblich",
            "character_races": [{"race_id": 10, "is_private": false}],
            "character_families": [{"family_id": 99, "is_private": true}],
            "organisation_memberships": [],
            "entity": {"id": 100, "type": "NPC", "is_private": false, "image_uuid": "bild-1",
                "entry": "<p>Aus [race:110|den Bergen], kennt [character:101] und [character:101|Bert], <table><tr><td>x</td></tr></table> <span style=\"color: red\">rot</span> [location:999]</p>",
                "posts": [{"name": "Geheim", "entry": "<p>[race:110]</p>", "visibility_id": 2, "position": 1}],
                "reminders": [{"year": -200, "month": 1, "day": 1, "visibility_id": 1, "calendar_id": 5}]}
        }));
        lege(wurzel, "characters", "bert", json!({
            "id": 2, "name": "Bert", "is_private": 1, "is_personality_visible": false,
            "entity": {"id": 101, "type": "Spieler Charakter", "is_private": true, "entry": null, "image_path": "w/1/fehlt.png"}
        }));
        lege(wurzel, "races", "zwerge", json!({
            "id": 10, "name": "Zwerge", "is_private": 0,
            "entity": {"id": 110, "type": null, "is_private": false, "entry": "<p>[character:100|Anna]</p>"}
        }));
        lege(wurzel, "locations", "anna-ort", json!({
            "id": 20, "name": "Anna", "is_private": 0,
            "entity": {"id": 120, "type": "Stadt", "status_id": 6, "is_private": false, "parent_id": 777, "entry": "<p>[location:100]</p>"}
        }));
        fs::create_dir_all(wurzel.join("gallery")).unwrap();
        fs::write(wurzel.join("gallery/bild-1.json"), r#"{"id":"bild-1","ext":"png","name":"A","visibility_id":1}"#).unwrap();
        fs::write(wurzel.join("gallery/bild-1.png"), b"png").unwrap();
        fs::write(wurzel.join("gallery/bild-2.json"), r#"{"id":"bild-2","ext":"jpg","name":"B","visibility_id":2}"#).unwrap();
        fs::write(wurzel.join("gallery/bild-2.jpg"), b"jpg!").unwrap();
    }

    const REGELN: &str = r#"
        [[regel]]
        modul = "characters"
        typen = ["NPC"]
        kategorie = "Lebewesen"
        unter = "NPC"

        [[regel]]
        modul = "characters"
        kategorie = "Lebewesen"
        unter = "Sonstiges"
        pruefen = true

        [[regel]]
        modul = "races"
        namen = ["zwerge ", "Gibtsnicht"]
        kategorie = "Völker"
        unter = "Spielbar"

        [[feld]]
        modul = "characters"
        kanka = "character_races[].race_id"
        feld = "volk"

        [[feld]]
        modul = "characters"
        kanka = "sex"
        feld = "geschlecht"

        [[status]]
        modul = "locations"
        nummer = 6
        wert = "zerstört"

        [[status]]
        modul = "locations"
        nummer = 6
        unter = "stadt"
        wert = "Ruine"

        [[regel]]
        modul = "locations"
        kategorie = "Welt"
        unter = "Stadt"
    "#;

    const AUFBAU: &str = r#"
        [[kategorie]]
        kennung = "lebewesen"
        name = "Lebewesen"
        unter = ["NPC", "Sonstiges"]
        [[kategorie.feld]]
        kennung = "volk"
        name = "Volk"
        art = "verweis"
        ziel = ["voelker"]
        mehrfach = true

        [[kategorie]]
        kennung = "welt"
        name = "Welt"
        unter = ["Stadt"]
        [[kategorie.feld]]
        kennung = "status"
        name = "Status"
        art = "auswahl"
        optionen = ["zerstört"]

        [[kategorie]]
        kennung = "voelker"
        name = "Völker"
        unter = ["Nicht spielbar"]
    "#;

    #[test]
    fn pruefbericht_ueber_einen_kleinen_export() {
        let tmp = tempfile::tempdir().unwrap();
        probe(tmp.path());
        let vorher: Vec<_> = walk(tmp.path());
        let export = Export::lies(tmp.path()).unwrap();
        let b = pruefe(&export, &Zuordnung::aus_toml(REGELN).unwrap(), Some(&Aufbau::aus_toml(AUFBAU).unwrap()));
        assert_eq!(walk(tmp.path()), vorher, "der Export bleibt unberührt");

        assert_eq!(b.module.iter().map(|m| (m.modul.as_str(), m.eintraege)).collect::<Vec<_>>(), [("characters", 2), ("races", 1), ("locations", 1)]);
        assert_eq!(b.module[0].privat, 1);
        assert_eq!(b.typen["characters"]["NPC"], 1);
        assert_eq!(b.typen["races"][OHNE_TYP], 1);
        assert_eq!(b.felder["characters"]["entity.posts[].name"], 1);

        assert_eq!(b.verweise, 7);
        assert_eq!(b.verweise_mit_anzeige, 3);
        assert_eq!(b.fehlende_ziele, [Fund { eintrag: "Anna (Charaktere)".into(), was: "[location:999]".into() }]);
        assert_eq!(b.falsche_art.len(), 1, "[location:100] zeigt auf einen Charakter");
        assert_eq!((b.doppelte_verweise, b.eintraege_mit_doppelten), (2, 1), "Bert und das Volk doppelt");
        assert_eq!(b.privat_verlinkt, [Fund { eintrag: "Anna (Charaktere)".into(), was: "Bert (Charaktere)".into() }]);
        assert_eq!(b.bezuege["Familie eines Charakters"], (1, 1));
        assert_eq!(b.bezuege["Volk eines Charakters"], (1, 0));
        assert_eq!(b.bezuege["Übergeordneter Eintrag"], (1, 1));

        assert!(b.schwierigkeiten["Tabellen"].contains("Anna (Charaktere)"));
        assert!(b.schwierigkeiten["Fremdformatierung: color"].contains("Anna (Charaktere)"));
        assert_eq!(b.fehlende_bilder, [Fund { eintrag: "Bert (Charaktere)".into(), was: "Altbild fehlt: w/1/fehlt.png".into() }]);
        assert_eq!((b.galerie_unbenutzt, b.galerie_unbenutzt_groesse), (1, 4));

        assert!(b.sicht.contains(&("Unterabschnitte: Nur Admin".into(), 1)));
        assert!(b.sicht.contains(&("Familie eines Charakters: privat".into(), 1)));
        assert!(b.sicht.contains(&("Persönlichkeit eines Charakters: verborgen".into(), 1)));
        assert!(b.zeiten.contains(&("davon mit negativem Jahr (vor dem Großen Krieg)".into(), 1)));
        assert!(b.zeiten.contains(&("davon mit unbekanntem Kalender".into(), 1)));
        assert_eq!(b.gleiche_namen.len(), 1, "Anna als Charakter und als Ort");

        let npc = b.zuordnung.iter().find(|z| z.typ == "NPC").unwrap();
        assert_eq!(npc.ziel, Some(("Lebewesen".into(), "NPC".into(), false)));
        let sc = b.zuordnung.iter().find(|z| z.typ == "Spieler Charakter").unwrap();
        assert_eq!(sc.ziel, Some(("Lebewesen".into(), "Sonstiges".into(), true)), "die Regel ohne Typen fängt den Rest");
        let zwerge = b.zuordnung.iter().find(|z| z.modul == "races").unwrap();
        assert!(zwerge.nach_name, "der Name geht vor, ohne Rücksicht auf Groß- und Kleinschreibung und Leerzeichen");
        assert_eq!(zwerge.ziel, Some(("Völker".into(), "Spielbar".into(), false)));
        assert_eq!(b.namen_ohne_treffer, [Fund { eintrag: "Völker".into(), was: "Gibtsnicht".into() }]);
        assert_eq!(b.feldzahlen, [("character_races[].race_id".into(), "characters".into(), "volk".into(), 1), ("sex".into(), "characters".into(), "geschlecht".into(), 1)]);
        let maengel = b.aufbau_maengel.clone().unwrap();
        assert_eq!(b.statuszahlen, [("locations".into(), 6, Some("Ruine".into()), 1)], "die Regel für die Unter-Kategorie geht vor");
        assert!(maengel.iter().any(|m| m.contains("„Ruine“ fehlt in Welt")));
        assert_eq!(maengel.len(), 3, "{maengel:?}");
        assert!(maengel.iter().any(|m| m.contains("„Spielbar“ fehlt in Völker")));
        assert!(maengel.iter().any(|m| m.contains("„geschlecht“")));

        let text = b.markdown();
        for teil in ["# Prüfbericht Kanka-Export", "## 3. Zuordnung zu den Kategorien", "| Charaktere | Spieler Charakter | 1 | Lebewesen | Sonstiges ? |", "[location:999]"] {
            assert!(text.contains(teil), "{teil}");
        }
    }

    #[test]
    fn ohne_export_ein_klarer_fehler() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(matches!(Export::lies(tmp.path()), Err(crate::fehler::Fehler::KeinKankaExport(_))));
    }

    fn walk(wurzel: &Path) -> Vec<(String, Vec<u8>)> {
        let mut aus = Vec::new();
        let mut stapel = vec![wurzel.to_path_buf()];
        while let Some(o) = stapel.pop() {
            for e in fs::read_dir(o).unwrap().flatten() {
                if e.path().is_dir() {
                    stapel.push(e.path());
                } else {
                    aus.push((e.path().display().to_string(), fs::read(e.path()).unwrap()));
                }
            }
        }
        aus.sort();
        aus
    }
}
