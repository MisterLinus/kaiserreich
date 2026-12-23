//! Vorlagen: eigene Aufträge zum Wiederverwenden (0.5.0, ab Schritt 6), je
//! eine Datei unter `ki-verwaltung/vorlagen`.

use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::abgewiesen;
use super::akte::FORMAT;
use super::ordner::{Alle, Kiordner, lies, lies_benannte};
use super::profile::{ergaenze, ist_kennung};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::platte;

fn erstes() -> u32 {
    FORMAT
}

/// Eine neue kommt ohne `id`, `format` und `geaendert` aus der Oberfläche.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vorlage {
    #[serde(default = "erstes")]
    pub format: u32,
    #[serde(default = "Kennung::neu")]
    pub id: Kennung,
    pub name: String,
    /// Mit welchem Profil sie zuletzt gespeichert wurde.
    pub profil: String,
    pub text: String,
    #[serde(default = "Timestamp::now")]
    pub geaendert: Timestamp,
    #[serde(flatten)]
    pub weitere: Map<String, Value>,
}

/// So lang dürfen Name und Text werden, in Zeichen.
const NAME: usize = 80;
const TEXT: usize = 20_000;

fn datei(ordner: &Kiordner, id: &Kennung) -> PathBuf {
    ordner.vorlagen().join(format!("{id}.json"))
}

/// Nach dem Namen geordnet.
pub fn alle(ordner: &Kiordner) -> Ergebnis<Alle<Vorlage>> {
    let mut alle = lies_benannte(&ordner.vorlagen(), |v: &Vorlage| v.id.als_str())?;
    alle.werte.sort_by_cached_key(|v| (v.name.to_lowercase(), v.id.clone()));
    Ok(alle)
}

/// Legt eine Vorlage an oder ändert die mit ihrer Kennung. Eine unlesbare
/// Datei wird nicht überschrieben.
pub fn speichere(ordner: &Kiordner, mut vorlage: Vorlage) -> Ergebnis<Vorlage> {
    vorlage.name = vorlage.name.split_whitespace().collect::<Vec<_>>().join(" ");
    vorlage.text = vorlage.text.trim().to_string();
    if vorlage.name.is_empty() || vorlage.text.is_empty() {
        return Err(abgewiesen("Eine Vorlage braucht einen Namen und einen Text."));
    }
    for (was, text, hoechstens) in [("Der Name", &vorlage.name, NAME), ("Der Text", &vorlage.text, TEXT)] {
        if text.chars().count() > hoechstens {
            return Err(abgewiesen(format!("{was} ist zu lang. Erlaubt sind {hoechstens} Zeichen.")));
        }
    }
    if !ist_kennung(&vorlage.profil) {
        return Err(abgewiesen("Wähle zuerst ein Profil."));
    }
    let datei = datei(ordner, &vorlage.id);
    (vorlage.format, vorlage.geaendert) = (FORMAT, Timestamp::now());
    if datei.exists() {
        ergaenze(&mut vorlage.weitere, lies::<Vorlage>(&datei)?.weitere);
    }
    ordner.schreibe(&datei, &vorlage)?;
    Ok(vorlage)
}

/// Eine Datei aus einer neueren App bleibt liegen.
pub fn entferne(ordner: &Kiordner, id: &Kennung) -> Ergebnis<()> {
    let datei = datei(ordner, id);
    if !datei.exists() {
        return Err(abgewiesen("Diese Vorlage gibt es nicht mehr."));
    }
    if let Err(f @ (Fehler::Gesperrt | Fehler::FormatZuNeu { .. })) = lies::<Vorlage>(&datei) {
        return Err(f);
    }
    platte::remove_file(&datei).map_err(Fehler::datei(&datei))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn neue_vorlage_bekommt_kennung_und_format() {
        let v: Vorlage = serde_json::from_value(json!({ "name": "Kürzen", "profil": "wiki-lektor", "text": "Fasse zusammen." })).unwrap();
        assert_eq!((v.format, v.weitere.len()), (FORMAT, 0));
        let gespeichert = json!({ "format": 1, "id": "vorlage000001", "name": "Kürzen", "profil": "wiki-lektor", "text": "Fasse zusammen.", "geaendert": "2026-12-23T18:00:00Z", "von_morgen": 7 });
        assert_eq!(json!(serde_json::from_value::<Vorlage>(gespeichert.clone()).unwrap()), gespeichert, "Unbekanntes bleibt");
        assert!(serde_json::from_value::<Vorlage>(json!({ "id": "../x", "name": "", "profil": "", "text": "" })).is_err());
    }

    #[test]
    fn vorlagen_speichern_aendern_entfernen() {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&crate::datenordner::Datenordner::neu(tmp.path())).unwrap();
        assert!(alle(&ordner).unwrap().werte.is_empty());
        let neu = |name: &str, text: &str| serde_json::from_value::<Vorlage>(json!({ "name": name, "profil": "wiki-lektor", "text": text })).unwrap();
        let mut b = neu(" Zusammen\nfassen ", " Fasse zusammen. ");
        b.weitere.insert("von_morgen".into(), 7.into());
        let b = speichere(&ordner, b).unwrap();
        assert_eq!((b.name.as_str(), b.text.as_str()), ("Zusammen fassen", "Fasse zusammen."));
        let a = speichere(&ordner, neu("ablauf", "Prüfe den Ablauf.")).unwrap();
        assert_eq!(alle(&ordner).unwrap().werte, [a.clone(), b.clone()]);

        let geaendert = speichere(&ordner, Vorlage { text: "Kürzer.".into(), weitere: Map::new(), ..b.clone() }).unwrap();
        assert_eq!((geaendert.weitere.clone(), geaendert.id == b.id, geaendert.geaendert >= b.geaendert), (b.weitere.clone(), true, true));
        assert_eq!(alle(&ordner).unwrap().werte, [a.clone(), geaendert]);

        for falsch in [neu(" ", "x"), neu("x", "\n"), neu(&"x".repeat(81), "x"), neu("x", &"x".repeat(20_001)), Vorlage { profil: "../x".into(), ..neu("x", "x") }] {
            assert!(speichere(&ordner, falsch).is_err());
        }
        entferne(&ordner, &b.id).unwrap();
        assert!(entferne(&ordner, &b.id).is_err());

        // Falsch benannt, beschädigt oder neuer: genannt und nicht angerührt.
        std::fs::write(ordner.vorlagen().join("vorlage000009.json"), json!(a).to_string()).unwrap();
        let morgen = json!({ "format": 2, "id": "vorlage000001", "name": "x", "profil": "wiki-lektor", "text": "x" });
        std::fs::write(datei(&ordner, &Kennung::parse("vorlage000001").unwrap()), morgen.to_string()).unwrap();
        let da = alle(&ordner).unwrap();
        assert_eq!((da.werte, da.unlesbar), (vec![a.clone()], vec!["vorlage000001.json".to_string(), "vorlage000009.json".into()]));
        let id = Kennung::parse("vorlage000001").unwrap();
        assert!(speichere(&ordner, Vorlage { id: id.clone(), ..a }).is_err() && entferne(&ordner, &id).is_err());
        assert_eq!(std::fs::read_to_string(datei(&ordner, &id)).unwrap(), morgen.to_string());
    }
}
