//! Formatversion und automatische Anpassung älterer Daten.
//!
//! Jede Datei, die die App schreibt, trägt die Formatversion. Liest die App
//! eine ältere Version, hebt sie die Daten Schritt für Schritt auf den
//! aktuellen Stand. Liest sie eine neuere Version, fasst sie nichts an und
//! bittet um ein Update.
//!
//! Neue Version einführen: [`FORMATVERSION`] erhöhen und in
//! [`KOPF_SCHRITTE`] hinten einen Schritt anhängen, der einen Kopf von der
//! bisherigen auf die neue Version umbaut. Bestehende Schritte nie ändern.

use serde_json::{Map, Value};

use crate::fehler::{Ergebnis, Fehler};

/// Aktuelle Version des Datenformats (Artikel, Arbeitsbereich, Datenordner).
pub const FORMATVERSION: u32 = 1;

/// Ein Schritt baut den Kopf eines Artikels von Version n auf n + 1 um.
pub type Schritt = fn(&mut Map<String, Value>);

/// Schritt an Stelle 0 führt von Version 1 auf 2, und so weiter.
const KOPF_SCHRITTE: &[Schritt] = &[];

/// Prüft eine gelesene Version gegen die bekannte.
pub fn pruefe_version(gefunden: u32) -> Ergebnis<()> {
    if gefunden > FORMATVERSION {
        Err(Fehler::FormatZuNeu { gefunden, bekannt: FORMATVERSION })
    } else {
        Ok(())
    }
}

/// Hebt einen Artikelkopf auf die aktuelle Version. Gibt zurück, ob etwas
/// umgebaut wurde.
pub fn hebe_kopf_an(kopf: &mut Map<String, Value>) -> Ergebnis<bool> {
    hebe_an(kopf, KOPF_SCHRITTE, "kaiserreich")
}

fn hebe_an(daten: &mut Map<String, Value>, schritte: &[Schritt], feld: &str) -> Ergebnis<bool> {
    let ziel = schritte.len() as u32 + 1;
    let gefunden = match daten.get(feld) {
        None => 1,
        Some(v) => v
            .as_u64()
            .and_then(|z| u32::try_from(z).ok())
            .filter(|z| *z >= 1)
            .ok_or_else(|| Fehler::KopfUnlesbar(format!("„{feld}“ muss die Formatversion als Zahl ab 1 sein")))?,
    };
    if gefunden > ziel {
        return Err(Fehler::FormatZuNeu { gefunden, bekannt: ziel });
    }
    for schritt in &schritte[(gefunden - 1) as usize..] {
        schritt(daten);
    }
    daten.insert(feld.to_string(), Value::from(ziel));
    Ok(gefunden < ziel)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn v1_nach_v2(d: &mut Map<String, Value>) {
        if let Some(name) = d.remove("name") {
            d.insert("titel".into(), name);
        }
    }

    fn v2_nach_v3(d: &mut Map<String, Value>) {
        d.entry("tags").or_insert(json!([]));
    }

    const PROBE: &[Schritt] = &[v1_nach_v2, v2_nach_v3];

    fn map(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn alte_daten_werden_schrittweise_angehoben() {
        let mut alt = map(json!({"kaiserreich": 1, "name": "Abendröte"}));
        assert!(hebe_an(&mut alt, PROBE, "kaiserreich").unwrap());
        assert_eq!(Value::Object(alt), json!({"kaiserreich": 3, "titel": "Abendröte", "tags": []}));

        let mut mittel = map(json!({"kaiserreich": 2, "titel": "Abendröte"}));
        assert!(hebe_an(&mut mittel, PROBE, "kaiserreich").unwrap());
        assert_eq!(mittel["tags"], json!([]));
    }

    #[test]
    fn aktuelle_daten_bleiben_wie_sie_sind() {
        let mut neu = map(json!({"kaiserreich": 3, "titel": "X", "tags": ["a"]}));
        let vorher = neu.clone();
        assert!(!hebe_an(&mut neu, PROBE, "kaiserreich").unwrap());
        assert_eq!(neu, vorher);
    }

    #[test]
    fn neuere_daten_werden_nicht_angefasst() {
        let mut zukunft = map(json!({"kaiserreich": 9, "titel": "X"}));
        let vorher = zukunft.clone();
        assert!(matches!(hebe_an(&mut zukunft, PROBE, "kaiserreich"), Err(Fehler::FormatZuNeu { gefunden: 9, bekannt: 3 })));
        assert_eq!(zukunft, vorher);
        assert!(pruefe_version(FORMATVERSION + 1).is_err());
        assert!(pruefe_version(FORMATVERSION).is_ok());
    }

    #[test]
    fn unsinnige_version_wird_gemeldet() {
        let mut kaputt = map(json!({"kaiserreich": "eins"}));
        assert!(matches!(hebe_an(&mut kaputt, PROBE, "kaiserreich"), Err(Fehler::KopfUnlesbar(_))));
    }
}
