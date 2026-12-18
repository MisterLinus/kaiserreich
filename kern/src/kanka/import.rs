//! Import eines Kanka-Exports in einen Arbeitsbereich (Phase 2, Schritt 3).
//!
//! Jeder Kanka-Eintrag wird zu einem Artikel mit der festen Kennung
//! `kanka<Nummer>`. Dadurch erkennt ein späterer Import denselben Eintrag
//! wieder. Was der Import tut:
//!
//! * Neue Einträge legt er direkt an.
//! * Hat sich ein Eintrag in Kanka seit dem letzten Import geändert oder ist
//!   er dort verschwunden, kommt er auf die Prüfliste. Erst die Entscheidung
//!   („Übernehmen“ oder „Behalten“) ändert den Artikel.
//! * Unveränderte Einträge fasst er nicht an, auch wenn der Artikel in der
//!   App bearbeitet wurde.
//!
//! Alles, was zum Import gehört, liegt im Ordner `kanka` des Arbeitsbereichs:
//! die Zuordnung, der Stand des letzten Imports, die Prüfliste mit den
//! neuen Fassungen und der Importbericht. Der Export selbst wird nur gelesen.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::html::Verweis;
use super::markdown::{self, klartext, maskiere};
use super::pruefung::{Regel, Zuordnung};
use super::{Eintrag, Export, modulname, wahr};
use crate::ablage;
use crate::artikel::{AbsatzAngaben, Absatz, Angabe, Artikel, Beziehung, Feld, Wert};
use crate::aufbau::{Aufbau, Feldart, Kategorie};
use crate::dateiname::{dateiname, freier_pfad};
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};
use crate::papierkorb;
use crate::sicht::Sicht;
use crate::zeit::{Weltdatum, Zeitraum};

/// Ordner im Arbeitsbereich mit allem, was zum Kanka-Import gehört.
pub const ORDNER: &str = "kanka";
pub const ZUORDNUNG: &str = "zuordnung.toml";
pub const BERICHT: &str = "importbericht.md";
const STAND: &str = "stand.json";
const PRUEFLISTE: &str = "pruefliste.json";
/// Neue Fassungen geänderter Einträge, bis über sie entschieden ist.
const NEU: &str = "neu";
/// Unterordner im Medienordner für die Bilder aus Kanka.
const MEDIEN: &str = "kanka";
const FORMATVERSION: u32 = 1;

/// Module, deren besondere Daten (Monate, Monde, Marker …) im Artikel
/// mitkommen, bis sie in einer späteren Phase eine eigene Ansicht haben.
const MIT_DATEN: &[&str] = &["calendars", "timelines", "maps"];

/// Kanka-Erinnerungen: 2 Geburt, 3 Tod, 5 Gründung.
const GEBURT: u64 = 2;
const TOD: u64 = 3;
const GRUENDUNG: u64 = 5;

/// Was beim Import gerade geschieht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Umwandeln,
    Bilder,
    Schreiben,
}

/// Stand des letzten Imports: was zuletzt aus Kanka kam.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Stand {
    formatversion: u32,
    #[serde(default)]
    letzter_import: Option<Timestamp>,
    #[serde(default)]
    export: Option<String>,
    /// Nach Kennung des Artikels.
    #[serde(default)]
    eintraege: BTreeMap<String, Merk>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Merk {
    /// Fingerabdruck der Fassung, die zuletzt aus Kanka kam.
    fingerabdruck: String,
    /// In Kanka entfernt, Linus hat den Artikel behalten.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    entfernt_behalten: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fallart {
    /// In Kanka geändert.
    Aenderung,
    /// In Kanka entfernt.
    Entfernung,
}

/// Ein Punkt der Prüfliste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prueffall {
    pub kennung: String,
    pub titel: String,
    pub kategorie: String,
    pub art: Fallart,
    /// Pfad des Artikels in der App, ab dem Arbeitsbereich. Fehlt, wenn er
    /// dort gelöscht wurde.
    pub datei: Option<String>,
    /// Fingerabdruck der neuen Fassung (nur bei Änderungen).
    #[serde(default)]
    pub fingerabdruck: Option<String>,
}

/// Beide Fassungen eines Punkts der Prüfliste, als Text der Artikeldatei.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Vergleich {
    pub alt: Option<String>,
    pub neu: Option<String>,
}

/// Zahlen einer Kategorie im Importbericht.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Zahlen {
    pub neu: usize,
    pub unveraendert: usize,
    pub zur_pruefung: usize,
}

/// Was ein Import getan hat.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Importergebnis {
    pub je_kategorie: BTreeMap<String, Zahlen>,
    pub neu: usize,
    pub unveraendert: usize,
    pub geaendert: usize,
    pub entfernt: usize,
    pub uebersprungen: usize,
    pub bilder_kopiert: usize,
    pub bilder_vorhanden: usize,
    pub handarbeit: usize,
    /// Unveränderte Artikel, in denen jetzt Beiträge gekennzeichnet sind.
    pub beitraege_nachgetragen: usize,
    pub bericht: PathBuf,
}

/// Stand des Imports für die Oberfläche.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Importstand {
    pub aufbau: bool,
    pub zuordnung: bool,
    pub letzter_import: Option<Timestamp>,
    pub export: Option<String>,
    pub artikel: usize,
    pub offen: usize,
    pub bericht: Option<String>,
}

/// Was der Import für Handarbeit festhält, je Abschnitt des Berichts.
#[derive(Default)]
struct Notizen {
    ohne_kategorie: Vec<String>,
    verweise_ohne_ziel: Vec<String>,
    feldverweise_ohne_ziel: Vec<String>,
    umleitungen: Vec<String>,
    weitere_daten: Vec<String>,
    abschnittsorte: Vec<String>,
    bilder_fehlen: Vec<String>,
    felder_ohne_aufbau: BTreeMap<String, usize>,
    unlesbar: Vec<String>,
    ohne_datei: Vec<String>,
}

/// Ein Kanka-Eintrag, wie er als Artikel aussähe.
struct Vorlage {
    artikel: Artikel,
    /// Ordner unter `artikel`, etwa `Lebewesen/NPC`.
    ordner: PathBuf,
    kategorie: String,
    bilder: Vec<(PathBuf, String)>,
    fingerabdruck: String,
}

struct Ziel {
    kennung: Kennung,
}

/// Alles, was zum Umwandeln eines Eintrags gebraucht wird.
struct Kontext<'a> {
    export: &'a Export,
    zuordnung: &'a Zuordnung,
    aufbau: &'a Aufbau,
    /// Eigene Nummer je Ordner → Nummer über alle Ordner.
    nach_eigener: HashMap<(&'a str, u64), u64>,
    /// Alle Einträge, die zu Artikeln werden, nach Nummer.
    ziele: HashMap<u64, Ziel>,
    /// Kanka-Titel aller Einträge, auch der nicht übernommenen.
    titel: HashMap<u64, String>,
    umleitung: HashMap<u64, u64>,
}

/// Die feste Kennung des Artikels zu einem Kanka-Eintrag.
pub fn kennung_fuer(entity: u64) -> Kennung {
    Kennung::parse(&format!("kanka{entity}")).expect("kanka und Ziffern sind eine gültige Kennung")
}

/// Trägt in einem unverändert gebliebenen Artikel nach, wo Kanka-Posts als
/// Beiträge beginnen. Nur Absätze mit gleicher ID und gleichem Text bekommen
/// das Kennzeichen; der Text und der Änderungszeitpunkt bleiben, wie sie sind.
/// Liefert 1, wenn der Artikel etwas bekam.
fn trage_beitraege_nach(pfad: &Path, vorlage: &Artikel) -> Ergebnis<usize> {
    let starts: Vec<&AbsatzId> = vorlage.kopf.absaetze.iter().filter(|(_, x)| x.beitrag).map(|(id, _)| id).collect();
    if starts.is_empty() {
        return Ok(0);
    }
    let mut artikel = Artikel::lies_datei(pfad)?;
    if artikel.kopf.absaetze.values().any(|x| x.beitrag) {
        return Ok(0);
    }
    let mut neu = false;
    for id in starts {
        let text_vorlage = vorlage.absaetze.iter().find(|a| a.id.as_ref() == Some(id)).map(|a| a.text.as_str());
        let passt = artikel.absaetze.iter().any(|a| a.id.as_ref() == Some(id) && Some(a.text.as_str()) == text_vorlage);
        if passt {
            artikel.kopf.absaetze.entry(id.clone()).or_default().beitrag = true;
            neu = true;
        }
    }
    if !neu {
        return Ok(0);
    }
    artikel.raeume_auf();
    ablage::schreibe_atomar(pfad, artikel.schreibe()?.as_bytes())?;
    Ok(1)
}

/// Fingerabdruck eines Artikels ohne seine Zeitstempel. Die Kennzeichen für
/// Beiträge zählen nicht mit: Sie kamen erst später dazu und sollen ältere
/// Importe nicht als geändert erscheinen lassen.
pub fn fingerabdruck(artikel: &Artikel) -> String {
    let mut a = artikel.clone();
    a.kopf.erstellt = Timestamp::UNIX_EPOCH;
    a.kopf.geaendert = Timestamp::UNIX_EPOCH;
    for x in a.kopf.absaetze.values_mut() {
        x.beitrag = false;
    }
    a.kopf.absaetze.retain(|_, x| !x.ist_leer());
    let text = a.schreibe().unwrap_or_default();
    Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

fn zeitpunkt(wert: &Value) -> Option<Timestamp> {
    let t: Timestamp = wert.as_str()?.parse().ok()?;
    Timestamp::from_second(t.as_second()).ok()
}

/// Ein Kanka-Datum. Ein Jahr 0 gibt es nicht, es wird zum Jahr 1.
fn datum(r: &Value) -> Option<Weltdatum> {
    let jahr = i32::try_from(r["year"].as_i64()?).ok()?;
    let jahr = if jahr == 0 { 1 } else { jahr };
    let klein = |w: &Value| w.as_u64().and_then(|z| u16::try_from(z).ok()).filter(|z| *z >= 1);
    Some(match (klein(&r["month"]), klein(&r["day"])) {
        (Some(m), Some(t)) => Weltdatum::tag(jahr, m, t),
        (Some(m), None) => Weltdatum::monat(jahr, m),
        _ => Weltdatum::jahr(jahr),
    })
}

/// Zu welchem Ordner eine Nummer gehört, die unter diesem Schlüssel steht.
/// `None`: Es ist die Nummer über alle Ordner.
fn ordner_der_nummer(schluessel: &str) -> Option<&'static str> {
    match schluessel {
        "race_id" => Some("races"),
        "family_id" => Some("families"),
        "organisation_id" => Some("organisations"),
        "location_id" => Some("locations"),
        "calendar_id" => Some("calendars"),
        _ => None,
    }
}

/// Alle Werte unter einem Pfad wie `character_races[].race_id`, je mit dem
/// Listeneintrag, in dem sie stehen (für Rolle und Sichtbarkeit).
fn werte<'a>(wurzel: &'a Value, pfad: &str) -> Vec<(&'a Value, Option<&'a Value>)> {
    let mut stand: Vec<(&Value, Option<&Value>)> = vec![(wurzel, None)];
    for teil in pfad.split('.') {
        let (name, liste) = match teil.strip_suffix("[]") {
            Some(n) => (n, true),
            None => (teil, false),
        };
        let mut naechste = Vec::new();
        for (w, element) in stand {
            let unter = &w[name];
            if liste {
                naechste.extend(unter.as_array().into_iter().flatten().map(|x| (x, Some(x))));
            } else if !unter.is_null() {
                naechste.push((unter, element));
            }
        }
        stand = naechste;
    }
    stand
}

impl<'a> Kontext<'a> {
    fn neu(export: &'a Export, zuordnung: &'a Zuordnung, aufbau: &'a Aufbau, notizen: &mut Notizen) -> Self {
        let mut k = Kontext { export, zuordnung, aufbau, nach_eigener: HashMap::new(), ziele: HashMap::new(), titel: HashMap::new(), umleitung: HashMap::new() };
        for e in &export.eintraege {
            let Some(entity) = e.entity_id() else { continue };
            if let Some(eigene) = e.eigene_id() {
                k.nach_eigener.insert((e.modul.as_str(), eigene), entity);
            }
            let titel = k.titel_von(e);
            k.titel.insert(entity, titel);
            if k.kategorie_fuer(e).is_some() {
                k.ziele.insert(entity, Ziel { kennung: kennung_fuer(entity) });
            }
        }
        for u in &zuordnung.umbenennungen {
            if !export.im_modul(&u.modul).any(|e| klartext(e.name()).eq_ignore_ascii_case(u.von.trim())) {
                notizen.umleitungen.push(format!("Umbenennung „{}“ in „{}“ ({}): kein passender Eintrag gefunden.", u.von, u.nach, modulname(&u.modul)));
            }
        }
        for u in &zuordnung.umleitungen {
            let finde = |name: &str| {
                export.im_modul(&u.modul).filter(|e| klartext(e.name()).eq_ignore_ascii_case(name.trim())).filter_map(Eintrag::entity_id).collect::<Vec<_>>()
            };
            match (finde(&u.von).as_slice(), finde(&u.nach).as_slice()) {
                ([von], [nach]) => {
                    k.umleitung.insert(*von, *nach);
                }
                (von, nach) => notizen.umleitungen.push(format!(
                    "„{}“ nach „{}“ ({}): {} und {} passende Einträge gefunden, nötig ist je genau einer.",
                    u.von,
                    u.nach,
                    modulname(&u.modul),
                    von.len(),
                    nach.len()
                )),
            }
        }
        k
    }

    /// Der Titel eines Eintrags, nach der Umbenennungsliste.
    fn titel_von(&self, e: &Eintrag) -> String {
        let titel = klartext(e.name());
        self.zuordnung.neuer_titel(&e.modul, &titel).map(str::to_string).unwrap_or(titel)
    }

    fn kategorie_fuer(&self, e: &Eintrag) -> Option<(&'a Regel, &'a Kategorie)> {
        let regel = self.zuordnung.fuer(&e.modul, e.typ(), e.name())?;
        Some((regel, self.aufbau.kategorie_namens(&regel.kategorie)?))
    }

    /// Wohin ein Verweis auf diese Nummer zeigt, nach der Umleitungsliste.
    fn ziel(&self, entity: u64) -> Option<&Ziel> {
        self.ziele.get(self.umleitung.get(&entity).unwrap_or(&entity))
    }

    fn nummer(&self, schluessel: &str, wert: u64) -> u64 {
        match ordner_der_nummer(schluessel) {
            Some(ordner) => self.nach_eigener.get(&(ordner, wert)).copied().unwrap_or(0),
            None => wert,
        }
    }

    fn bild_aus_galerie(&self, uuid: &str) -> Result<(PathBuf, String), String> {
        let g = self.export.galerie.get(uuid).ok_or_else(|| format!("Galeriebild {uuid} steht nicht in der Galerie"))?;
        if g.datei.is_none() {
            return Err(format!("Die Datei zum Galeriebild „{}“ fehlt im Export", g.name));
        }
        let datei = format!("{uuid}.{}", g.endung);
        Ok((self.export.wurzel.join("gallery").join(&datei), format!("{MEDIEN}/{datei}")))
    }

    fn altbild(&self, pfad: &str) -> Result<(PathBuf, String), String> {
        let pfad = pfad.trim_start_matches('/');
        if !self.export.altbilder.contains_key(pfad) {
            return Err(format!("Das Bild {pfad} fehlt im Export"));
        }
        Ok((self.export.wurzel.join(pfad), format!("{MEDIEN}/{pfad}")))
    }

    /// Wandelt einen Eintrag in einen Artikel. `None` heißt: Er wird nicht übernommen.
    fn wandle(&self, e: &Eintrag, notizen: &mut Notizen) -> Option<Vorlage> {
        let entity = e.entity_id()?;
        let titel = self.titel_von(e);
        let wer = format!("{titel} ({})", modulname(&e.modul));
        let Some((regel, kategorie)) = self.kategorie_fuer(e) else {
            notizen.ohne_kategorie.push(wer);
            return None;
        };
        let mut a = Artikel::neu(titel.clone(), kategorie.kennung.clone());
        let k = &mut a.kopf;
        k.id = kennung_fuer(entity);
        k.unter = Some(kategorie.unter_heute(&regel.unter).to_string()).filter(|u| !u.trim().is_empty());
        k.sicht = if e.privat() { Sicht::Spielleiter } else { Sicht::Alle };
        k.stand = self.aufbau.start_stand.clone().or_else(|| self.aufbau.staende.first().cloned());
        k.uebergeordnet = e.entity()["parent_id"].as_u64().and_then(|p| self.ziele.get(&p)).map(|z| z.kennung.clone());
        if let Some(t) = zeitpunkt(&e.entity()["created_at"]) {
            k.erstellt = t;
        }
        if let Some(t) = zeitpunkt(&e.entity()["updated_at"]).or_else(|| zeitpunkt(&e.entity()["created_at"])) {
            k.geaendert = t;
        }

        let mut herkunft = Map::new();
        herkunft.insert("entity".into(), json!(entity));
        herkunft.insert("ordner".into(), json!(e.modul));
        if let Some(n) = e.eigene_id() {
            herkunft.insert("nummer".into(), json!(n));
        }

        // Bilder.
        let mut bilder = Vec::new();
        let mut bild = |uuid: Option<&str>, pfad: Option<&str>, notizen: &mut Notizen| -> Option<String> {
            let ergebnis = match (uuid, pfad) {
                (Some(u), _) => self.bild_aus_galerie(u),
                (None, Some(p)) => self.altbild(p),
                (None, None) => return None,
            };
            match ergebnis {
                Ok((quelle, ziel)) => {
                    bilder.push((quelle, ziel.clone()));
                    Some(ziel)
                }
                Err(grund) => {
                    notizen.bilder_fehlen.push(format!("{wer}: {grund}"));
                    None
                }
            }
        };
        let ent = e.entity();
        k.bild = bild(ent["image_uuid"].as_str(), ent["image_path"].as_str(), notizen);
        k.kopfbild = bild(ent["header_uuid"].as_str(), ent["header_image"].as_str(), notizen);
        if let (Some(x), Some(y)) = (ent["focus_x"].as_f64(), ent["focus_y"].as_f64()) {
            herkunft.insert("bildmitte".into(), json!({ "x": x, "y": y }));
        }

        // Zeit aus den Kalenderdaten.
        let mut von = None;
        let mut bis = None;
        let mut kalender = None;
        let mut weitere_daten = Vec::new();
        for r in ent["reminders"].as_array().into_iter().flatten() {
            let Some(d) = datum(r) else { continue };
            let typ = r["type_id"].as_u64();
            let passt = match typ {
                Some(GEBURT | GRUENDUNG) if von.is_none() => {
                    von = Some(d);
                    true
                }
                Some(TOD) if bis.is_none() => {
                    bis = Some(d);
                    true
                }
                None if e.modul == "events" && von.is_none() => {
                    von = Some(d);
                    true
                }
                _ => false,
            };
            let kal = r["calendar_id"].as_u64().map(|c| self.nummer("calendar_id", c)).and_then(|c| self.ziele.get(&c)).map(|z| z.kennung.clone());
            if passt {
                kalender = kalender.or(kal);
            } else {
                let anmerkung = r["comment"].as_str().map(klartext).filter(|c| !c.is_empty());
                weitere_daten.push(json!({ "datum": d.to_string(), "art": typ, "anmerkung": anmerkung }));
            }
        }
        if von.is_some() || bis.is_some() {
            k.zeit = Some(Zeitraum { von, bis, kalender });
        }
        if !weitere_daten.is_empty() {
            notizen.weitere_daten.push(format!("{wer}: {} weitere Kalenderdaten, abgelegt unter herkunft", weitere_daten.len()));
            herkunft.insert("kalenderdaten".into(), Value::Array(weitere_daten));
        }

        // Felder nach der Zuordnung.
        for regel in self.zuordnung.felder.iter().filter(|r| r.modul == e.modul) {
            let def = kategorie.felder.iter().find(|f| f.kennung == regel.feld);
            if def.is_none() {
                *notizen.felder_ohne_aufbau.entry(format!("{} in {}", regel.feld, kategorie.name)).or_default() += 1;
            }
            let verweis = def.is_some_and(|d| d.art == Feldart::Verweis);
            let schluessel = regel.kanka.rsplit('.').next().unwrap_or("");
            let mut angaben = Vec::new();
            for (w, element) in werte(&e.roh, &regel.kanka) {
                let wert = if verweis {
                    let Some(nr) = w.as_u64() else { continue };
                    match self.ziel(self.nummer(schluessel, nr)) {
                        Some(z) => z.kennung.to_string(),
                        None => {
                            notizen.feldverweise_ohne_ziel.push(format!("{wer}: Feld {} zeigt auf Nummer {nr}", regel.feld));
                            continue;
                        }
                    }
                } else {
                    match w {
                        Value::String(s) => klartext(s),
                        Value::Number(n) => n.to_string(),
                        _ => continue,
                    }
                };
                if wert.is_empty() {
                    continue;
                }
                let rolle = element.and_then(|x| x["role"].as_str()).map(klartext).filter(|r| !r.is_empty());
                let sicht = element.filter(|x| wahr(&x["is_private"])).map(|_| Sicht::Spielleiter);
                angaben.push(Angabe { wert: Wert::Text(wert), zeit: None, sicht, rolle });
            }
            if angaben.is_empty() {
                continue;
            }
            let schlicht = angaben.iter().all(|a| a.rolle.is_none() && a.sicht.is_none());
            let feld = match (def.is_some_and(|d| d.mehrfach), schlicht) {
                (_, false) => Feld::Angaben(angaben),
                (true, true) => Feld::Einfach(Wert::Liste(angaben.into_iter().map(|a| match a.wert {
                    Wert::Text(t) => t,
                    _ => String::new(),
                }).collect())),
                (false, true) => Feld::Einfach(angaben.swap_remove(0).wert),
            };
            k.felder.insert(regel.feld.clone(), feld);
        }
        if let Some(nr) = e.status()
            && let Some(st) = self.zuordnung.status_fuer(&e.modul, nr, Some(&regel.unter))
        {
            k.felder.insert(st.feld.clone(), Feld::Einfach(Wert::Text(st.wert.clone())));
        }

        // Beziehungen.
        for r in ent["relationships"].as_array().into_iter().flatten() {
            let Some(ziel) = r["target_id"].as_u64().and_then(|t| self.ziel(t)) else {
                notizen.feldverweise_ohne_ziel.push(format!("{wer}: Beziehung ohne Ziel"));
                continue;
            };
            let sicht = r["visibility_id"].as_u64().filter(|v| *v != 1).map(|_| Sicht::Spielleiter);
            k.beziehungen.push(Beziehung {
                art: "eigenes".into(),
                ziel: ziel.kennung.clone(),
                name: r["relation"].as_str().map(klartext).filter(|n| !n.is_empty()),
                zeit: None,
                sicht,
            });
        }

        // Text und Unterabschnitte.
        let mut verlinkt: HashSet<u64> = HashSet::new();
        let mut bloecke: Vec<(String, bool)> = Vec::new();
        let mut beitraege: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        let mut verweis_ohne_ziel = Vec::new();
        {
            let mut wandle_text = |html_text: &str, geheim: bool, bloecke: &mut Vec<(String, bool)>| {
                let mut link = |v: &Verweis| -> String {
                    let name = v.anzeige.as_deref().map(klartext).filter(|n| !n.is_empty()).or_else(|| self.titel.get(&v.id).cloned()).unwrap_or_default();
                    match self.ziel(v.id) {
                        None => {
                            verweis_ohne_ziel.push(format!("[{}:{}] „{}“", v.art, v.id, name));
                            maskiere(&name)
                        }
                        Some(z) => {
                            let ziel_nr = self.umleitung.get(&v.id).copied().unwrap_or(v.id);
                            if verlinkt.insert(ziel_nr) {
                                format!("[{}](artikel:{})", maskiere(&name), z.kennung)
                            } else {
                                maskiere(&name)
                            }
                        }
                    }
                };
                bloecke.extend(markdown::zu_markdown(html_text, &mut link).into_iter().map(|b| (b, geheim)));
            };
            wandle_text(e.text(), false, &mut bloecke);
            let mut orte = Vec::new();
            for p in e.abschnitte() {
                let geheim = p.sichtbarkeit.is_some_and(|s| s != 1);
                let name = klartext(p.name);
                let start = bloecke.len();
                if !name.is_empty() {
                    bloecke.push((format!("## {}", maskiere(&name)), geheim));
                }
                wandle_text(p.text, geheim, &mut bloecke);
                // Jeder Kanka-Post ist ein Beitrag, der mit seinem ersten Absatz beginnt.
                if bloecke.len() > start {
                    beitraege.insert(start);
                }
            }
            for p in ent["posts"].as_array().into_iter().flatten() {
                if let Some(ort) = p["location_id"].as_u64().map(|o| self.nummer("location_id", o)).and_then(|o| self.ziele.get(&o)) {
                    orte.push(json!({ "abschnitt": klartext(p["name"].as_str().unwrap_or("")), "ort": ort.kennung.to_string() }));
                }
            }
            if !orte.is_empty() {
                notizen.abschnittsorte.push(format!("{wer}: {} Unterabschnitte mit Ort", orte.len()));
                herkunft.insert("abschnittsorte".into(), Value::Array(orte));
            }
        }
        for v in verweis_ohne_ziel {
            notizen.verweise_ohne_ziel.push(format!("{wer}: {v}"));
        }
        for (i, (text, geheim)) in bloecke.into_iter().enumerate() {
            let id = AbsatzId::parse(&format!("ka{:04}", i + 1)).expect("gültige Absatz-ID");
            if geheim || beitraege.contains(&i) {
                let sicht = geheim.then_some(Sicht::Spielleiter);
                k.absaetze.insert(id.clone(), AbsatzAngaben { sicht, zeit: None, beitrag: beitraege.contains(&i) });
            }
            a.absaetze.push(Absatz { id: Some(id), text });
        }

        // Besondere Daten von Kalendern, Zeitleisten und Karten.
        if MIT_DATEN.contains(&e.modul.as_str()) {
            let mut daten = e.roh.as_object().cloned().unwrap_or_default();
            daten.remove("entity");
            let roh = serde_json::to_string(&daten).unwrap_or_default();
            for (uuid, g) in self.export.galerie.iter().filter(|(u, g)| !g.ordner && roh.contains(u.as_str())) {
                match self.bild_aus_galerie(uuid) {
                    Ok(b) => bilder.push(b),
                    Err(grund) => notizen.bilder_fehlen.push(format!("{wer}: {grund} ({})", g.name)),
                }
            }
            a.kopf.herkunft.insert("kanka".into(), Value::Object(herkunft));
            a.kopf.herkunft.insert("daten".into(), Value::Object(daten));
        } else {
            a.kopf.herkunft.insert("kanka".into(), Value::Object(herkunft));
        }

        let mut ordner = PathBuf::from(dateiname(&kategorie.name));
        if let Some(u) = &a.kopf.unter {
            ordner.push(dateiname(u));
        }
        let fingerabdruck = fingerabdruck(&a);
        Some(Vorlage { artikel: a, ordner, kategorie: kategorie.name.clone(), bilder, fingerabdruck })
    }
}

fn relativ(bereich: &Arbeitsbereich, pfad: &Path) -> String {
    pfad.strip_prefix(&bereich.ordner).unwrap_or(pfad).components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

fn lies_json<T: for<'de> Deserialize<'de> + Default>(datei: &Path) -> Ergebnis<T> {
    if !datei.is_file() {
        return Ok(T::default());
    }
    serde_json::from_str(&ablage::lies_text(datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei.to_path_buf(), grund: e.to_string() })
}

fn schreibe_json<T: Serialize>(datei: &Path, wert: &T) -> Ergebnis<()> {
    let text = serde_json::to_string_pretty(wert).expect("immer als JSON schreibbar");
    ablage::schreibe_atomar(datei, text.as_bytes())
}

impl Arbeitsbereich {
    pub fn kanka_ordner(&self) -> PathBuf {
        self.ordner.join(ORDNER)
    }

    pub fn medien_ordner(&self) -> PathBuf {
        self.ordner.join("medien")
    }

    /// Die Zuordnung für den Kanka-Import, falls schon hinterlegt.
    pub fn kanka_zuordnung(&self) -> Ergebnis<Option<Zuordnung>> {
        let datei = self.kanka_ordner().join(ZUORDNUNG);
        if !datei.is_file() {
            return Ok(None);
        }
        Zuordnung::aus_toml(&ablage::lies_text(&datei)?).map(Some).map_err(|e| Fehler::ZuordnungUngueltig(e.to_string()))
    }

    /// Hinterlegt die Zuordnung, wenn sie lesbar ist.
    pub fn speichere_kanka_zuordnung(&self, text: &str) -> Ergebnis<()> {
        Zuordnung::aus_toml(text).map_err(|e| Fehler::ZuordnungUngueltig(e.to_string()))?;
        ablage::schreibe_atomar(&self.kanka_ordner().join(ZUORDNUNG), text.as_bytes())
    }

    fn kanka_stand_lesen(&self) -> Ergebnis<Stand> {
        lies_json(&self.kanka_ordner().join(STAND))
    }

    pub fn kanka_pruefliste(&self) -> Ergebnis<Vec<Prueffall>> {
        lies_json(&self.kanka_ordner().join(PRUEFLISTE))
    }

    pub fn kanka_importstand(&self) -> Ergebnis<Importstand> {
        let stand = self.kanka_stand_lesen()?;
        let bericht = self.kanka_ordner().join(BERICHT);
        Ok(Importstand {
            aufbau: !self.aufbau()?.kategorien.is_empty(),
            zuordnung: self.kanka_ordner().join(ZUORDNUNG).is_file(),
            letzter_import: stand.letzter_import,
            export: stand.export,
            artikel: stand.eintraege.len(),
            offen: self.kanka_pruefliste()?.len(),
            bericht: bericht.is_file().then(|| bericht.to_string_lossy().into_owned()),
        })
    }

    /// Alle Artikel des Bereichs nach Kennung. Unlesbare stehen in `unlesbar`.
    fn artikelverzeichnis(&self, unlesbar: &mut Vec<String>) -> HashMap<String, PathBuf> {
        let mut aus = HashMap::new();
        let mut stapel = vec![self.artikel_ordner()];
        while let Some(ordner) = stapel.pop() {
            for e in fs::read_dir(&ordner).into_iter().flatten().flatten() {
                let pfad = e.path();
                if pfad.is_dir() {
                    stapel.push(pfad);
                } else if pfad.extension().is_some_and(|x| x.eq_ignore_ascii_case("md")) {
                    match Artikel::lies_datei(&pfad) {
                        Ok(a) => {
                            aus.insert(a.kopf.id.to_string(), pfad);
                        }
                        Err(f) => unlesbar.push(format!("{}: {f}", relativ(self, &pfad))),
                    }
                }
            }
        }
        aus
    }

    /// Liest einen Kanka-Export in diesen Arbeitsbereich ein. Der Aufbau des
    /// Bereichs und die hinterlegte Zuordnung bestimmen, was wohin kommt.
    pub fn importiere_kanka(&self, export: &Export, abbruch: &AtomicBool, fortschritt: &mut dyn FnMut(Phase, u64, u64)) -> Ergebnis<Importergebnis> {
        let aufbau = self.aufbau()?;
        if aufbau.kategorien.is_empty() {
            return Err(Fehler::KankaVorbereitung("der Aufbau mit den Kategorien"));
        }
        let zuordnung = self.kanka_zuordnung()?.ok_or(Fehler::KankaVorbereitung("die Zuordnung"))?;
        let mut notizen = Notizen::default();
        let kontext = Kontext::neu(export, &zuordnung, &aufbau, &mut notizen);
        let mut stand = self.kanka_stand_lesen()?;
        stand.formatversion = FORMATVERSION;
        let verzeichnis = self.artikelverzeichnis(&mut notizen.unlesbar);
        let kanka = self.kanka_ordner();
        let neu_ordner = kanka.join(NEU);
        // Eine neue Prüfliste ersetzt die alte vollständig.
        if neu_ordner.is_dir() {
            fs::remove_dir_all(&neu_ordner).map_err(Fehler::datei(&neu_ordner))?;
        }
        let mut pruefliste: Vec<Prueffall> = Vec::new();
        let mut ergebnis = Importergebnis::default();
        let mut bilder: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut gesehen: HashSet<String> = HashSet::new();

        let gesamt = export.eintraege.len() as u64;
        for (i, e) in export.eintraege.iter().enumerate() {
            if abbruch.load(Ordering::Relaxed) {
                return Err(Fehler::Abgebrochen);
            }
            fortschritt(Phase::Umwandeln, i as u64, gesamt);
            if e.entity_id().is_none() || e.vorlage() {
                ergebnis.uebersprungen += 1;
                continue;
            }
            let Some(mut v) = kontext.wandle(e, &mut notizen) else {
                ergebnis.uebersprungen += 1;
                continue;
            };
            for (quelle, ziel) in v.bilder.drain(..) {
                bilder.insert(ziel, quelle);
            }
            let kennung = v.artikel.kopf.id.to_string();
            gesehen.insert(kennung.clone());
            let zahlen = ergebnis.je_kategorie.entry(v.kategorie.clone()).or_default();
            let vorhanden = verzeichnis.get(&kennung);
            let merk = stand.eintraege.get(&kennung);
            if merk.is_some_and(|m| m.fingerabdruck == v.fingerabdruck) {
                if let Some(pfad) = vorhanden {
                    ergebnis.beitraege_nachgetragen += trage_beitraege_nach(pfad, &v.artikel)?;
                }
                zahlen.unveraendert += 1;
                ergebnis.unveraendert += 1;
                if let Some(m) = stand.eintraege.get_mut(&kennung) {
                    m.entfernt_behalten = false;
                }
                continue;
            }
            match (vorhanden, merk) {
                (None, None) => {
                    let ordner = self.artikel_ordner().join(&v.ordner);
                    fs::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
                    let pfad = freier_pfad(&ordner, &dateiname(&v.artikel.kopf.titel), "md");
                    v.artikel.speichere_datei(&pfad)?;
                    stand.eintraege.insert(kennung, Merk { fingerabdruck: v.fingerabdruck, entfernt_behalten: false });
                    zahlen.neu += 1;
                    ergebnis.neu += 1;
                }
                (Some(pfad), None) if Artikel::lies_datei(pfad).map(|a| fingerabdruck(&a)).ok().as_deref() == Some(&v.fingerabdruck) => {
                    // Schon da und gleich, nur der Stand fehlte.
                    ergebnis.beitraege_nachgetragen += trage_beitraege_nach(pfad, &v.artikel)?;
                    stand.eintraege.insert(kennung, Merk { fingerabdruck: v.fingerabdruck, entfernt_behalten: false });
                    zahlen.unveraendert += 1;
                    ergebnis.unveraendert += 1;
                }
                (vorhanden, _) => {
                    ablage::schreibe_atomar(&neu_ordner.join(format!("{kennung}.md")), v.artikel.schreibe()?.as_bytes())?;
                    pruefliste.push(Prueffall {
                        kennung,
                        titel: v.artikel.kopf.titel.clone(),
                        kategorie: v.kategorie.clone(),
                        art: Fallart::Aenderung,
                        datei: vorhanden.map(|p| relativ(self, p)),
                        fingerabdruck: Some(v.fingerabdruck),
                    });
                    zahlen.zur_pruefung += 1;
                    ergebnis.geaendert += 1;
                }
            }
        }

        // In Kanka verschwunden.
        for (kennung, merk) in &stand.eintraege {
            if gesehen.contains(kennung) || merk.entfernt_behalten {
                continue;
            }
            let Some(pfad) = verzeichnis.get(kennung) else { continue };
            let artikel = Artikel::lies_datei(pfad).ok();
            pruefliste.push(Prueffall {
                kennung: kennung.clone(),
                titel: artikel.as_ref().map(|a| a.kopf.titel.clone()).unwrap_or_else(|| kennung.clone()),
                kategorie: artikel.and_then(|a| aufbau.kategorie(&a.kopf.typ).map(|k| k.name.clone())).unwrap_or_default(),
                art: Fallart::Entfernung,
                datei: Some(relativ(self, pfad)),
                fingerabdruck: None,
            });
            ergebnis.entfernt += 1;
        }
        // Weder in Kanka noch in der App: vergessen.
        stand.eintraege.retain(|k, _| gesehen.contains(k) || verzeichnis.contains_key(k));

        // Bilder.
        let medien = self.medien_ordner();
        let anzahl = bilder.len() as u64;
        for (i, (ziel, quelle)) in bilder.iter().enumerate() {
            if abbruch.load(Ordering::Relaxed) {
                return Err(Fehler::Abgebrochen);
            }
            fortschritt(Phase::Bilder, i as u64, anzahl);
            let ziel = medien.join(ziel);
            if ziel.is_file() {
                ergebnis.bilder_vorhanden += 1;
                continue;
            }
            if let Some(ordner) = ziel.parent() {
                fs::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
            }
            ablage::uebernimm(quelle, &ziel, ablage::Zustand::WieAmPlatz)?;
            ergebnis.bilder_kopiert += 1;
        }

        fortschritt(Phase::Schreiben, 0, 1);
        pruefliste.sort_by(|a, b| a.kategorie.cmp(&b.kategorie).then_with(|| a.titel.to_lowercase().cmp(&b.titel.to_lowercase())));
        stand.letzter_import = Some(crate::artikel::kopf::jetzt());
        stand.export = Some(export.wurzel.to_string_lossy().into_owned());
        schreibe_json(&kanka.join(STAND), &stand)?;
        schreibe_json(&kanka.join(PRUEFLISTE), &pruefliste)?;
        ergebnis.bericht = kanka.join(BERICHT);
        ergebnis.handarbeit = notizen.anzahl();
        let bericht = bericht(&ergebnis, &notizen, export, &pruefliste);
        ablage::schreibe_atomar(&ergebnis.bericht, bericht.as_bytes())?;
        fortschritt(Phase::Schreiben, 1, 1);
        Ok(ergebnis)
    }

    /// Beide Fassungen eines Punkts der Prüfliste.
    pub fn kanka_vergleich(&self, kennung: &str) -> Ergebnis<Vergleich> {
        let fall = self.kanka_pruefliste()?.into_iter().find(|f| f.kennung == kennung).ok_or(Fehler::PrueffallFehlt)?;
        let alt = match &fall.datei {
            Some(d) if self.ordner.join(d).is_file() => Some(ablage::lies_text(&self.ordner.join(d))?),
            _ => None,
        };
        let neu_datei = self.kanka_ordner().join(NEU).join(format!("{kennung}.md"));
        let neu = if fall.art == Fallart::Aenderung { Some(ablage::lies_text(&neu_datei)?) } else { None };
        Ok(Vergleich { alt, neu })
    }

    /// Entscheidet über einen Punkt der Prüfliste. Übernehmen setzt die
    /// Fassung aus Kanka ein (bei einer Entfernung: Der Artikel kommt in den
    /// Papierkorb). Behalten lässt den Artikel, wie er ist. Liefert die
    /// verbleibende Prüfliste.
    pub fn kanka_entscheide(&self, kennung: &str, uebernehmen: bool) -> Ergebnis<Vec<Prueffall>> {
        let mut liste = self.kanka_pruefliste()?;
        let i = liste.iter().position(|f| f.kennung == kennung).ok_or(Fehler::PrueffallFehlt)?;
        let fall = liste[i].clone();
        let mut stand = self.kanka_stand_lesen()?;
        let kanka = self.kanka_ordner();
        let neu_datei = kanka.join(NEU).join(format!("{kennung}.md"));
        let alt_pfad = fall.datei.as_ref().map(|d| self.ordner.join(d)).filter(|p| p.is_file());
        match (fall.art, uebernehmen) {
            (Fallart::Aenderung, true) => {
                let mut neu = Artikel::lies_datei(&neu_datei)?;
                let pfad = match &alt_pfad {
                    Some(p) => {
                        // Was in der App festgelegt ist, bleibt: Kategorie, Gruppierung, Stand, Schlagworte, Bildausschnitt.
                        let alt = Artikel::lies_datei(p)?;
                        neu.kopf.typ = alt.kopf.typ;
                        neu.kopf.unter = alt.kopf.unter;
                        neu.kopf.uebergeordnet = alt.kopf.uebergeordnet;
                        neu.kopf.stand = alt.kopf.stand;
                        neu.kopf.tags = alt.kopf.tags;
                        neu.kopf.erstellt = alt.kopf.erstellt;
                        // Beziehungen aus der App, Rahmen und Stammbaum bleiben; neue aus Kanka kommen dazu.
                        let aus_kanka = std::mem::replace(&mut neu.kopf.beziehungen, alt.kopf.beziehungen);
                        for b in aus_kanka {
                            if !neu.kopf.beziehungen.iter().any(|x| x.art == b.art && x.ziel == b.ziel && x.name == b.name) {
                                neu.kopf.beziehungen.push(b);
                            }
                        }
                        neu.kopf.rahmen = alt.kopf.rahmen;
                        neu.kopf.stammbaum = alt.kopf.stammbaum;
                        if let Some(mitte) = alt.kopf.weitere.get("bildmitte") {
                            neu.kopf.weitere.insert("bildmitte".into(), mitte.clone());
                        }
                        p.clone()
                    }
                    None => {
                        let ordner = self.artikel_ordner().join(dateiname(&fall.kategorie));
                        fs::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
                        freier_pfad(&ordner, &dateiname(&neu.kopf.titel), "md")
                    }
                };
                neu.speichere_datei(&pfad)?;
                stand.eintraege.insert(kennung.into(), Merk { fingerabdruck: fall.fingerabdruck.clone().unwrap_or_default(), entfernt_behalten: false });
            }
            (Fallart::Aenderung, false) => {
                stand.eintraege.insert(kennung.into(), Merk { fingerabdruck: fall.fingerabdruck.clone().unwrap_or_default(), entfernt_behalten: false });
            }
            (Fallart::Entfernung, true) => {
                if let Some(p) = &alt_pfad {
                    self.papierkorb().wirf_weg(p, papierkorb::Art::Artikel, &fall.titel)?;
                }
                stand.eintraege.remove(kennung);
            }
            (Fallart::Entfernung, false) => {
                if let Some(m) = stand.eintraege.get_mut(kennung) {
                    m.entfernt_behalten = true;
                }
            }
        }
        if neu_datei.is_file() {
            crate::ablage::entferne(&neu_datei).map_err(Fehler::datei(&neu_datei))?;
        }
        liste.remove(i);
        schreibe_json(&kanka.join(STAND), &stand)?;
        schreibe_json(&kanka.join(PRUEFLISTE), &liste)?;
        Ok(liste)
    }
}

impl Notizen {
    fn anzahl(&self) -> usize {
        self.ohne_kategorie.len()
            + self.verweise_ohne_ziel.len()
            + self.feldverweise_ohne_ziel.len()
            + self.umleitungen.len()
            + self.bilder_fehlen.len()
            + self.unlesbar.len()
            + self.ohne_datei.len()
    }
}

fn bericht(e: &Importergebnis, n: &Notizen, export: &Export, pruefliste: &[Prueffall]) -> String {
    let mut w = String::new();
    let _ = writeln!(w, "# Importbericht Kanka\n");
    let _ = writeln!(w, "Erstellt am {} aus `{}`.\n", crate::artikel::kopf::jetzt().strftime("%d.%m.%Y um %H:%M UTC"), export.wurzel.display());
    let _ = writeln!(w, "## 1. Zahlen\n");
    let _ = writeln!(
        w,
        "- Neu angelegt: {}\n- Unverändert: {}{}\n- In Kanka geändert, auf der Prüfliste: {}\n- In Kanka entfernt, auf der Prüfliste: {}\n- Nicht übernommen: {}\n- Bilder kopiert: {}, schon vorhanden: {}\n",
        e.neu,
        e.unveraendert,
        if e.beitraege_nachgetragen > 0 { format!(" (davon {} mit nachgetragenen Beiträgen)", e.beitraege_nachgetragen) } else { String::new() },
        e.geaendert,
        e.entfernt,
        e.uebersprungen,
        e.bilder_kopiert,
        e.bilder_vorhanden
    );
    let _ = writeln!(w, "| Kategorie | neu | unverändert | zur Prüfung |\n|---|---:|---:|---:|");
    for (k, z) in &e.je_kategorie {
        let _ = writeln!(w, "| {k} | {} | {} | {} |", z.neu, z.unveraendert, z.zur_pruefung);
    }
    let _ = writeln!(w);
    if !pruefliste.is_empty() {
        let _ = writeln!(w, "## Prüfliste\n");
        for f in pruefliste {
            let art = match f.art {
                Fallart::Aenderung => "geändert",
                Fallart::Entfernung => "entfernt",
            };
            let _ = writeln!(w, "- {} ({}): in Kanka {art}", f.titel, f.kategorie);
        }
        let _ = writeln!(w);
    }
    let _ = writeln!(w, "## 2. Was Handarbeit braucht\n");
    let abschnitt = |w: &mut String, titel: &str, erklaerung: &str, liste: &[String]| {
        let _ = writeln!(w, "### {titel} ({})\n", liste.len());
        if !erklaerung.is_empty() {
            let _ = writeln!(w, "{erklaerung}\n");
        }
        if liste.is_empty() {
            let _ = writeln!(w, "- keine\n");
            return;
        }
        for z in liste {
            let _ = writeln!(w, "- {z}");
        }
        let _ = writeln!(w);
    };
    abschnitt(&mut w, "Verweise ohne Ziel", "Diese Verweise zeigen auf Einträge, die es im Export nicht gibt. Im Text steht nur ihr Anzeigetext; fehlt der, steht dort nichts.", &n.verweise_ohne_ziel);
    abschnitt(&mut w, "Bezüge ohne Ziel", "Felder und Beziehungen, deren Ziel nicht übernommen wurde. Sie fehlen im Artikel.", &n.feldverweise_ohne_ziel);
    abschnitt(&mut w, "Einträge ohne Kategorie", "Für sie passt keine Regel der Zuordnung. Sie wurden nicht übernommen.", &n.ohne_kategorie);
    abschnitt(&mut w, "Umleitungen, die nicht greifen", "", &n.umleitungen);
    abschnitt(&mut w, "Bilder, die fehlen", "", &n.bilder_fehlen);
    abschnitt(&mut w, "Artikel, die sich nicht lesen ließen", "Diese Dateien im Arbeitsbereich ließen sich nicht lesen. Der Import hat sie nicht angefasst.", &n.unlesbar);
    let _ = writeln!(w, "## 3. Zur Kenntnis\n");
    abschnitt(&mut w, "Weitere Kalenderdaten", "Kalenderdaten außer Geburt, Tod und Gründung (etwa eine Krönung) stehen im Artikel unter `herkunft`.", &n.weitere_daten);
    abschnitt(&mut w, "Unterabschnitte mit Ort", "Kanka kennt einen Ort je Unterabschnitt. Er steht im Artikel unter `herkunft`.", &n.abschnittsorte);
    if !n.felder_ohne_aufbau.is_empty() {
        let liste: Vec<String> = n.felder_ohne_aufbau.iter().map(|(f, z)| format!("{f}: {z} Einträge")).collect();
        abschnitt(&mut w, "Felder, die der Aufbau nicht kennt", "Sie wurden trotzdem übernommen.", &liste);
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::{Art, Datenordner};
    use std::sync::atomic::AtomicBool;

    const AUFBAU: &str = r#"
        formatversion = 1
        staende = ["Altstand", "Neu"]
        start_stand = "Altstand"

        [[kategorie]]
        kennung = "lebewesen"
        name = "Lebewesen"
        unter = ["NPC", "Sonstiges"]
        [[kategorie.feld]]
        kennung = "status"
        name = "Status"
        art = "auswahl"
        optionen = ["lebendig", "tot"]
        [[kategorie.feld]]
        kennung = "volk"
        name = "Volk"
        art = "verweis"
        ziel = ["voelker"]
        mehrfach = true
        [[kategorie.feld]]
        kennung = "mitgliedschaft"
        name = "Mitgliedschaft"
        art = "verweis"
        ziel = ["voelker"]
        mehrfach = true
        mit_rolle = true
        [[kategorie.feld]]
        kennung = "art"
        name = "Art"
        art = "text"

        [[kategorie]]
        kennung = "voelker"
        name = "Völker"
        unter = ["Sterbliche"]
    "#;

    const ZUORDNUNG: &str = r#"
        [[regel]]
        modul = "characters"
        kategorie = "Lebewesen"
        unter = "NPC"
        [[regel]]
        modul = "races"
        kategorie = "Völker"
        unter = "Sterbliche"
        [[regel]]
        modul = "organisations"
        kategorie = "Völker"
        unter = "Sterbliche"
        [[feld]]
        modul = "characters"
        kanka = "entity.type"
        feld = "art"
        [[feld]]
        modul = "characters"
        kanka = "character_races[].race_id"
        feld = "volk"
        [[feld]]
        modul = "characters"
        kanka = "organisation_memberships[].organisation_id"
        feld = "mitgliedschaft"
        [[status]]
        modul = "characters"
        nummer = 3
        wert = "tot"
        [[umleitung]]
        modul = "characters"
        von = "Bert"
        nach = "Bert der Zweite"
        [[umbenennung]]
        modul = "organisations"
        von = "orden"
        nach = "Der Graue Orden"
    "#;

    fn schreibe(ordner: &Path, modul: &str, datei: &str, wert: Value) {
        let o = ordner.join(modul);
        fs::create_dir_all(&o).unwrap();
        fs::write(o.join(datei), wert.to_string()).unwrap();
    }

    /// Ein kleiner erfundener Export.
    fn export(ordner: &Path, anna_text: &str, mit_bert: bool) -> Export {
        let _ = fs::remove_dir_all(ordner);
        fs::create_dir_all(ordner.join("gallery")).unwrap();
        fs::write(ordner.join("campaign.json"), "{}").unwrap();
        fs::write(ordner.join("gallery/bild-1.png"), b"PNG").unwrap();
        fs::write(ordner.join("gallery/bild-1.json"), r#"{"id": "bild-1", "ext": "png", "name": "Anna", "visibility_id": 1}"#).unwrap();
        schreibe(ordner, "characters", "anna.json", json!({
            "id": 1, "name": "Anna &amp; Co", "sex": "weiblich",
            "character_races": [{"race_id": 10}],
            "organisation_memberships": [{"organisation_id": 10, "role": "Hüterin", "is_private": 1}],
            "entity": {"id": 100, "type": "NPC", "is_private": false, "status_id": 3, "image_uuid": "bild-1",
                "created_at": "2024-12-16T20:40:35.000000Z", "entry": anna_text,
                "reminders": [{"type_id": 2, "year": 0, "month": 3, "day": 4, "calendar_id": 5}, {"type_id": 3, "year": -12}],
                "posts": [{"name": "Geheimes", "entry": "<p>Nur für die Spielleitung</p>", "visibility_id": 2, "position": 1}]}
        }));
        if mit_bert {
            schreibe(ordner, "characters", "bert.json", json!({"id": 2, "name": "Bert", "entity": {"id": 101, "type": "NPC", "is_private": true, "parent_id": 100, "entry": "<p>[character:100]</p>"}}));
        }
        schreibe(ordner, "characters", "bert2.json", json!({"id": 3, "name": "Bert der Zweite", "entity": {"id": 102, "type": "NPC", "is_private": false, "entry": ""}}));
        schreibe(ordner, "races", "elfen.json", json!({"id": 10, "name": "Elfen", "entity": {"id": 110, "type": "Volk", "is_private": false, "entry": "<p>Alt.</p>"}}));
        schreibe(ordner, "organisations", "orden.json", json!({"id": 10, "name": "Orden", "entity": {"id": 120, "type": "Orden", "is_private": false, "entry": ""}}));
        Export::lies(ordner).unwrap()
    }

    fn bereich(tmp: &Path) -> Arbeitsbereich {
        let daten = Datenordner::neu(tmp.join("Daten"));
        let b = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        b.speichere_aufbau(&Aufbau::aus_toml(AUFBAU).unwrap()).unwrap();
        b.speichere_kanka_zuordnung(ZUORDNUNG).unwrap();
        b
    }

    fn lies(b: &Arbeitsbereich, kennung: &str) -> Artikel {
        let mut unlesbar = Vec::new();
        Artikel::lies_datei(&b.artikelverzeichnis(&mut unlesbar)[kennung]).unwrap()
    }

    #[test]
    fn erster_import_legt_artikel_mit_allem_an() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let text = "<p>Anna kennt [character:101] und [character:101|den Bert], die [race:110|Elfen] und [location:999|einen Ort].</p>";
        let ex = export(&tmp.path().join("export"), text, true);
        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!((e.neu, e.unveraendert, e.geaendert, e.bilder_kopiert), (5, 0, 0, 1));

        let anna = lies(&b, "kanka100");
        assert_eq!(anna.kopf.titel, "Anna & Co");
        assert_eq!(lies(&b, "kanka120").kopf.titel, "Der Graue Orden", "umbenannt nach der Zuordnung");
        assert_eq!((anna.kopf.typ.as_str(), anna.kopf.unter.as_deref(), anna.kopf.stand.as_deref()), ("lebewesen", Some("NPC"), Some("Altstand")));
        assert_eq!(anna.kopf.sicht, Sicht::Alle);
        assert_eq!(anna.kopf.bild.as_deref(), Some("kanka/bild-1.png"));
        assert!(b.medien_ordner().join("kanka/bild-1.png").is_file());
        let zeit = anna.kopf.zeit.clone().unwrap();
        assert_eq!((zeit.von, zeit.bis), (Some(Weltdatum::tag(1, 3, 4)), Some(Weltdatum::jahr(-12))), "Jahr 0 wird 1");
        assert_eq!(anna.kopf.felder["status"], Feld::Einfach(Wert::Text("tot".into())));
        assert_eq!(anna.kopf.felder["art"], Feld::Einfach(Wert::Text("NPC".into())));
        assert_eq!(anna.kopf.felder["volk"], Feld::Einfach(Wert::Liste(vec!["kanka110".into()])));
        assert!(!anna.kopf.felder.contains_key("geschlecht"), "ohne Regel kein Feld");
        let Feld::Angaben(m) = &anna.kopf.felder["mitgliedschaft"] else { panic!() };
        assert_eq!((m[0].wert.clone(), m[0].rolle.as_deref(), &m[0].sicht), (Wert::Text("kanka120".into()), Some("Hüterin"), &Some(Sicht::Spielleiter)));
        // Bert ist umgeleitet, der zweite Verweis auf dasselbe Ziel bleibt Text, der fehlende Ort auch.
        assert_eq!(
            anna.absaetze[0].text,
            "Anna kennt [Bert](artikel:kanka102) und den Bert, die [Elfen](artikel:kanka110) und einen Ort."
        );
        assert_eq!(anna.absaetze[1].text, "## Geheimes");
        let geheim = anna.absaetze[2].id.clone().unwrap();
        assert_eq!(anna.kopf.absaetze[&geheim].sicht, Some(Sicht::Spielleiter));
        let post = anna.absaetze[1].id.clone().unwrap();
        assert!(anna.kopf.absaetze[&post].beitrag, "der Kanka-Post beginnt als Beitrag");
        assert!(!anna.kopf.absaetze[&geheim].beitrag);
        assert_eq!(anna.kopf.herkunft["kanka"]["entity"], json!(100));

        let bert = lies(&b, "kanka101");
        assert_eq!((bert.kopf.sicht.clone(), bert.kopf.uebergeordnet.as_ref().map(|k| k.to_string())), (Sicht::Spielleiter, Some("kanka100".into())));
        let bericht = fs::read_to_string(&e.bericht).unwrap();
        assert!(bericht.contains("[location:999] „einen Ort“"), "{bericht}");
    }

    #[test]
    fn erneuter_import_neu_direkt_aenderungen_und_entfernungen_auf_die_pruefliste() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let export_ordner = tmp.path().join("export");
        let ex = export(&export_ordner, "<p>Erste Fassung.</p>", true);
        b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();

        // In der App bearbeitet, in Kanka unverändert: bleibt still.
        let mut unlesbar = Vec::new();
        let pfad_elfen = b.artikelverzeichnis(&mut unlesbar)["kanka110"].clone();
        let mut elfen = Artikel::lies_datei(&pfad_elfen).unwrap();
        elfen.kopf.unter = Some("Eigene Gruppe".into());
        elfen.speichere_datei(&pfad_elfen).unwrap();

        // Zweiter Export: Anna geändert, Bert entfernt, ein Neuer dazu.
        let ex = export(&export_ordner, "<p>Zweite Fassung.</p>", false);
        schreibe(&export_ordner, "characters", "cora.json", json!({"id": 4, "name": "Cora", "entity": {"id": 103, "type": "NPC", "is_private": false, "entry": ""}}));
        let ex = Export::lies(&ex.wurzel).unwrap();
        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!((e.neu, e.unveraendert, e.geaendert, e.entfernt), (1, 3, 1, 1));
        let liste = b.kanka_pruefliste().unwrap();
        assert_eq!(liste.iter().map(|f| (f.kennung.as_str(), f.art)).collect::<Vec<_>>(), [("kanka100", Fallart::Aenderung), ("kanka101", Fallart::Entfernung)]);
        assert_eq!(lies(&b, "kanka100").absaetze[0].text, "Erste Fassung.", "noch nichts geändert");
        let v = b.kanka_vergleich("kanka100").unwrap();
        assert!(v.alt.unwrap().contains("Erste Fassung.") && v.neu.unwrap().contains("Zweite Fassung."));
        assert_eq!(lies(&b, "kanka110").kopf.unter.as_deref(), Some("Eigene Gruppe"));

        // Anna übernehmen: Text neu, der in der App gesetzte Stand bleibt.
        let pfad_anna = b.artikelverzeichnis(&mut unlesbar)["kanka100"].clone();
        let mut anna = Artikel::lies_datei(&pfad_anna).unwrap();
        anna.kopf.stand = Some("Neu".into());
        anna.kopf.weitere.insert("bildmitte".into(), json!({"x": 30.0, "y": 70.0}));
        anna.speichere_datei(&pfad_anna).unwrap();
        let rest = b.kanka_entscheide("kanka100", true).unwrap();
        assert_eq!(rest.len(), 1);
        let anna = lies(&b, "kanka100");
        assert_eq!((anna.absaetze[0].text.as_str(), anna.kopf.stand.as_deref()), ("Zweite Fassung.", Some("Neu")));
        assert_eq!(anna.kopf.weitere["bildmitte"], json!({"x": 30.0, "y": 70.0}), "der Bildausschnitt bleibt");
        // Bert behalten: bleibt und wird nicht wieder gefragt.
        assert!(b.kanka_entscheide("kanka101", false).unwrap().is_empty());
        assert!(matches!(b.kanka_entscheide("kanka101", false), Err(Fehler::PrueffallFehlt)));

        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!((e.neu, e.geaendert, e.entfernt, e.unveraendert), (0, 0, 0, 5));
        assert!(b.kanka_pruefliste().unwrap().is_empty());
        assert_eq!(lies(&b, "kanka101").kopf.titel, "Bert");
    }

    #[test]
    fn traegt_beitraege_in_frueheren_importen_nach() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ex = export(&tmp.path().join("export"), "<p>Text.</p>", true);
        b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        // So sah ein Import vor den Beiträgen aus: ohne Kennzeichen.
        let mut unlesbar = Vec::new();
        let pfad = b.artikelverzeichnis(&mut unlesbar)["kanka100"].clone();
        let mut alt = Artikel::lies_datei(&pfad).unwrap();
        for x in alt.kopf.absaetze.values_mut() {
            x.beitrag = false;
        }
        alt.speichere_datei(&pfad).unwrap();
        let geaendert = lies(&b, "kanka100").kopf.geaendert;

        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!((e.geaendert, e.beitraege_nachgetragen), (0, 1), "kein Fall für die Prüfliste");
        let anna = lies(&b, "kanka100");
        assert!(anna.kopf.absaetze.values().any(|x| x.beitrag));
        assert_eq!(anna.kopf.geaendert, geaendert, "der Änderungszeitpunkt bleibt");
        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!(e.beitraege_nachgetragen, 0, "nur einmal");
    }

    #[test]
    fn entfernt_uebernehmen_legt_in_den_papierkorb() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let export_ordner = tmp.path().join("export");
        b.importiere_kanka(&export(&export_ordner, "", true), &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        b.importiere_kanka(&export(&export_ordner, "", false), &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert!(b.kanka_entscheide("kanka101", true).unwrap().is_empty());
        let mut unlesbar = Vec::new();
        assert!(!b.artikelverzeichnis(&mut unlesbar).contains_key("kanka101"));
        assert_eq!(b.papierkorb().eintraege().len(), 1);
    }

    #[test]
    fn ohne_aufbau_oder_zuordnung_geht_es_nicht() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let b = daten.lege_arbeitsbereich_an("Leer", Art::Welt).unwrap();
        let ex = export(&tmp.path().join("export"), "", false);
        assert!(matches!(b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}), Err(Fehler::KankaVorbereitung(_))));
        assert!(matches!(b.speichere_kanka_zuordnung("[[regel]\nkaputt"), Err(Fehler::ZuordnungUngueltig(_))));
    }
}
