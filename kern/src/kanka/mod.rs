//! Lesen eines Kanka-Exports (JSON, Kanka 4).
//!
//! Der Export wird ausschließlich gelesen. Nichts hier schreibt in den
//! Exportordner. Die Prüfung (Phase 2, Schritt 1) und später der Import
//! bauen auf diesem Leser auf.

pub mod html;
pub mod import;
pub mod markdown;
pub mod pruefung;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::fehler::{Ergebnis, Fehler};

/// Die Kanka-Ordner mit Einträgen, mit dem Namen, den Verweise im Text
/// tragen (`[character:123]`), und einer deutschen Bezeichnung.
pub const MODULE: &[(&str, &str, &str)] = &[
    ("characters", "character", "Charaktere"),
    ("creatures", "creature", "Kreaturen"),
    ("races", "race", "Völker"),
    ("locations", "location", "Orte"),
    ("maps", "map", "Karten"),
    ("families", "family", "Familien"),
    ("organisations", "organisation", "Organisationen"),
    ("events", "event", "Ereignisse"),
    ("abilities", "ability", "Fähigkeiten"),
    ("items", "item", "Gegenstände"),
    ("journals", "journal", "Journale"),
    ("calendars", "calendar", "Kalender"),
    ("timelines", "timeline", "Zeitleisten"),
    ("notes", "note", "Notizen"),
    ("quests", "quest", "Aufträge"),
    ("tags", "tag", "Schlagworte"),
];

/// Deutsche Bezeichnung eines Kanka-Ordners.
pub fn modulname(modul: &str) -> &str {
    MODULE.iter().find(|m| m.0 == modul).map(|m| m.2).unwrap_or(modul)
}

/// Der Ordner zu einem Verweisnamen wie `character`.
pub fn modul_zu_verweis(verweis: &str) -> Option<&'static str> {
    MODULE.iter().find(|m| m.1 == verweis).map(|m| m.0)
}

/// Ein Eintrag des Exports, so wie er in seiner Datei steht.
#[derive(Debug, Clone)]
pub struct Eintrag {
    pub modul: String,
    pub datei: PathBuf,
    pub roh: Value,
}

/// Ein Unterabschnitt (in Kanka „Post“).
#[derive(Debug, Clone)]
pub struct Abschnitt<'a> {
    pub name: &'a str,
    pub text: &'a str,
    pub sichtbarkeit: Option<u64>,
    pub position: Option<i64>,
}

impl Eintrag {
    pub fn entity(&self) -> &Value {
        &self.roh["entity"]
    }
    /// Die Nummer des Eintrags über alle Ordner hinweg. Auf sie zeigen die
    /// Verweise im Text.
    pub fn entity_id(&self) -> Option<u64> {
        self.entity()["id"].as_u64()
    }
    /// Die Nummer innerhalb des Ordners. Auf sie zeigen etwa Volk oder
    /// Familie eines Charakters.
    pub fn eigene_id(&self) -> Option<u64> {
        self.roh["id"].as_u64()
    }
    pub fn name(&self) -> &str {
        self.roh["name"].as_str().or_else(|| self.entity()["name"].as_str()).unwrap_or("")
    }
    pub fn typ(&self) -> Option<&str> {
        self.entity()["type"].as_str().or_else(|| self.roh["type"].as_str()).map(str::trim).filter(|t| !t.is_empty())
    }
    pub fn privat(&self) -> bool {
        geheim(&self.entity()["is_private"]) || geheim(&self.roh["is_private"])
    }
    pub fn text(&self) -> &str {
        self.entity()["entry"].as_str().or_else(|| self.roh["entry"].as_str()).unwrap_or("")
    }
    pub fn abschnitte(&self) -> Vec<Abschnitt<'_>> {
        let mut liste: Vec<Abschnitt> = self.entity()["posts"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| Abschnitt {
                name: p["name"].as_str().unwrap_or(""),
                text: p["entry"].as_str().unwrap_or(""),
                sichtbarkeit: sichtnummer(&p["visibility_id"]),
                position: p["position"].as_i64(),
            })
            .collect();
        liste.sort_by_key(|a| a.position.unwrap_or(i64::MAX));
        liste
    }
    pub fn status(&self) -> Option<u64> {
        self.entity()["status_id"].as_u64()
    }
    pub fn vorlage(&self) -> bool {
        wahr(&self.entity()["is_template"])
    }
}

/// Ob eine Angabe wie `is_private` „geheim“ heißt (B-37). Kanka schreibt
/// sie als `true`, `1` oder Text. Fehlt sie, ist nichts geheim. Eine
/// Schreibweise, die nicht klar „nein“ sagt, gilt im Zweifel als geheim.
pub fn geheim(wert: &Value) -> bool {
    match wert {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !matches!(s.trim().to_lowercase().as_str(), "" | "0" | "false" | "no" | "nein" | "public" | "öffentlich" | "all" | "alle"),
        _ => true,
    }
}

/// Eine Kanka-Sichtbarkeit (`visibility_id`, 1 heißt „alle“). Fehlt sie,
/// ist sie `None` (für alle). Eine unlesbare Angabe wird 0, also geheim
/// (B-37).
pub fn sichtnummer(wert: &Value) -> Option<u64> {
    match wert {
        Value::Null => None,
        Value::Number(n) => Some(n.as_u64().unwrap_or(0)),
        Value::String(s) => Some(s.trim().parse().unwrap_or(0)),
        _ => Some(0),
    }
}

/// Kanka schreibt Wahrheitswerte mal als `true`, mal als `1`.
pub fn wahr(wert: &Value) -> bool {
    wert.as_bool().unwrap_or_else(|| wert.as_i64().is_some_and(|z| z != 0))
}

/// Ein Bild der Kanka-Galerie.
#[derive(Debug, Clone)]
pub struct Galeriebild {
    pub name: String,
    pub endung: String,
    pub ordner: bool,
    pub sichtbarkeit: Option<u64>,
    /// Größe der Bilddatei in Byte, falls sie im Export liegt.
    pub datei: Option<u64>,
}

/// Der ganze Export im Arbeitsspeicher.
#[derive(Debug, Default)]
pub struct Export {
    pub wurzel: PathBuf,
    pub kanka_version: Option<String>,
    pub eintraege: Vec<Eintrag>,
    pub galerie: BTreeMap<String, Galeriebild>,
    /// Alle Dateien unter `w/`, relativ zur Wurzel und mit `/`.
    pub altbilder: BTreeMap<String, u64>,
    /// Dateien, die sich nicht lesen ließen, mit Grund.
    pub unlesbar: Vec<(PathBuf, String)>,
}

impl Export {
    /// Liest einen entpackten Export. Schreibt nichts.
    pub fn lies(wurzel: &Path) -> Ergebnis<Self> {
        if !wurzel.join("campaign.json").is_file() && !wurzel.join("characters").is_dir() {
            return Err(Fehler::KeinKankaExport(wurzel.to_path_buf()));
        }
        let mut export = Export { wurzel: wurzel.to_path_buf(), ..Default::default() };
        if let Ok(info) = fs::read_to_string(wurzel.join("info.json")) {
            export.kanka_version = serde_json::from_str::<Value>(&info).ok().and_then(|v| v["kanka_version"].as_str().map(String::from));
        }
        for (modul, _, _) in MODULE {
            for datei in json_dateien(&wurzel.join(modul)) {
                match fs::read_to_string(&datei).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())) {
                    Ok(roh) => export.eintraege.push(Eintrag { modul: modul.to_string(), datei, roh }),
                    Err(grund) => export.unlesbar.push((datei, grund)),
                }
            }
        }
        let galerie = wurzel.join("gallery");
        for datei in json_dateien(&galerie) {
            let Ok(roh) = fs::read_to_string(&datei).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())) else {
                export.unlesbar.push((datei, "keine gültige JSON-Datei".into()));
                continue;
            };
            let Some(id) = roh["id"].as_str() else { continue };
            let endung = roh["ext"].as_str().unwrap_or("").to_string();
            let bilddatei = galerie.join(format!("{id}.{endung}"));
            export.galerie.insert(
                id.to_string(),
                Galeriebild {
                    name: roh["name"].as_str().unwrap_or("").to_string(),
                    ordner: wahr(&roh["is_folder"]),
                    sichtbarkeit: roh["visibility_id"].as_u64(),
                    datei: fs::metadata(&bilddatei).ok().filter(|m| m.is_file()).map(|m| m.len()),
                    endung,
                },
            );
        }
        let mut stapel = vec![wurzel.join("w")];
        while let Some(ordner) = stapel.pop() {
            for e in fs::read_dir(&ordner).into_iter().flatten().flatten() {
                let pfad = e.path();
                if pfad.is_dir() {
                    stapel.push(pfad);
                } else if let Ok(rel) = pfad.strip_prefix(wurzel) {
                    let rel = rel.to_string_lossy().replace('\\', "/");
                    export.altbilder.insert(rel, e.metadata().map(|m| m.len()).unwrap_or(0));
                }
            }
        }
        Ok(export)
    }

    /// Die Einträge eines Ordners.
    pub fn im_modul<'a>(&'a self, modul: &'a str) -> impl Iterator<Item = &'a Eintrag> + 'a {
        self.eintraege.iter().filter(move |e| e.modul == modul)
    }

    /// Alle Ordner, in denen Einträge liegen, in der Reihenfolge von [`MODULE`].
    pub fn module(&self) -> Vec<&'static str> {
        let da: BTreeSet<&str> = self.eintraege.iter().map(|e| e.modul.as_str()).collect();
        MODULE.iter().map(|m| m.0).filter(|m| da.contains(m)).collect()
    }
}

fn json_dateien(ordner: &Path) -> Vec<PathBuf> {
    let mut dateien: Vec<PathBuf> = fs::read_dir(ordner)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")))
        .collect();
    dateien.sort();
    dateien
}
