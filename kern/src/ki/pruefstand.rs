//! Was wann geprüft wurde (0.5.0, ab Schritt 5). Keine eigene Datei: Der
//! Prüfstand ergibt sich aus den fertigen Akten der Art `Widerspruch`.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::Serialize;

use super::akte::{Akte, Aktenstand, Art, Grund, Mitgeschickt};
use super::plan::Welt;
use crate::kennung::Kennung;
use crate::wiki::absatz::fassung;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pruefstand {
    pub artikel: Kennung,
    pub titel: String,
    pub wann: Timestamp,
    pub art: Art,
    /// Das Modell, das geantwortet hat.
    pub modell: String,
    /// Der Artikel hat noch die geprüfte Fassung.
    pub aktuell: bool,
    pub akte: Kennung,
}

/// Je Artikel die neueste Prüfung, die jüngste zuerst. Geprüft ist nur der
/// Artikel, um den es ging, nicht die mitgeschickten. Gelöschte fehlen.
pub fn pruefstand(welt: &Welt, akten: &[Akte]) -> Vec<Pruefstand> {
    let voll = welt.voll.verzeichnis;
    let wann = |a: &Akte| a.beendet.unwrap_or(a.begonnen);
    let mut neueste: BTreeMap<&Kennung, (&Akte, &Mitgeschickt)> = BTreeMap::new();
    for akte in akten.iter().filter(|a| a.stand == Aktenstand::Fertig && a.wunsch.art == Art::Widerspruch && a.wunsch.bereich == welt.bereich) {
        let Some(m) = akte.artikel.iter().find(|m| m.grund == Grund::Geprueft) else { continue };
        // Ist er in einem anderen aufgegangen, zählt er zu dem.
        let platz = neueste.entry(voll.echt(&m.kennung)).or_insert((akte, m));
        if wann(platz.0) < wann(akte) {
            *platz = (akte, m);
        }
    }
    let mut aus: Vec<Pruefstand> = neueste
        .into_iter()
        .filter_map(|(kennung, (akte, m))| {
            let jetzt = voll.lies(kennung).and_then(|a| fassung(&a));
            Some(Pruefstand {
                artikel: kennung.clone(),
                titel: voll.finde(kennung)?.titel.clone(),
                wann: wann(akte),
                art: akte.wunsch.art,
                modell: akte.bericht.as_ref().map_or(&akte.modell, |b| &b.modell).clone(),
                aktuell: jetzt.is_ok_and(|f| f == m.fassung),
                akte: akte.id.clone(),
            })
        })
        .collect();
    aus.sort_by(|a, b| b.wann.cmp(&a.wann));
    aus
}

#[cfg(test)]
mod tests {
    use super::super::plan::tests::{k, mit_welt};
    use super::super::plan::Welt;
    use super::*;
    use crate::wiki::tests::artikel;

    fn akte(w: &Welt, id: &str, geprueft: &str, wann: &str) -> Akte {
        let fassung = |x: &str| w.voll.verzeichnis.lies(&k(x)).map(|a| super::fassung(&a).unwrap()).unwrap_or_default();
        let mit = |x: &str, grund: &str| serde_json::json!({ "kennung": x, "titel": "Damals", "grund": grund, "geheim": false, "fassung": fassung(x) });
        serde_json::from_value(serde_json::json!({
            "format": 1, "id": id, "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "bestellt", "blick": "alles",
            "wunsch": { "bereich": "bereich000001", "art": "widerspruch", "profil": "wiki-lektor", "artikel": geprueft }, "begonnen": "2026-01-01T00:00:00Z", "beendet": wann, "stand": "fertig", "hoechstens": 5,
            "artikel": [mit(geprueft, "geprueft"), mit("turm00001", "verweis")], "ausgelassen": [], "entscheidungen": [],
            "bericht": { "modell": "geantwortet", "zusammenfassung": "", "funde": [], "vorschlaege": [], "bilder": [], "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 } }
        }))
        .unwrap()
    }

    #[test]
    fn je_artikel_gilt_die_neueste_pruefung() {
        let dateien = [
            ("Tor.md", artikel("tor000001", "Tor", "welt", "Orte", "frueher:\n- kennung: pforte001\n  titel: Pforte\n", "Alt.")),
            ("Turm.md", artikel("turm00001", "Turm", "welt", "Orte", "", "Hoch.")),
            ("Wall.md", artikel("wall00001", "Wall", "welt", "Orte", "", "Breit.")),
        ];
        mit_welt(&dateien, |w| {
            let mut akten = vec![
                akte(w, "aktea00000002", "tor000001", "2026-12-02T00:00:00Z"),
                akte(w, "aktea00000001", "pforte001", "2026-12-01T00:00:00Z"),
                akte(w, "aktea00000003", "wall00001", "2026-12-03T00:00:00Z"),
                akte(w, "aktea00000004", "gibtsnicht", "2026-12-04T00:00:00Z"),
            ];
            // Was nicht fertig wurde, etwas anderes war oder woanders hingehört, prüft nichts.
            for (i, aendern) in [(|a: &mut Akte| a.stand = Aktenstand::Abgebrochen) as fn(&mut Akte), |a| a.wunsch.art = Art::Eigener, |a| a.wunsch.bereich = k("anderer00001")].iter().enumerate() {
                let mut a = akte(w, &format!("aktea000001{i}0"), "tor000001", "2026-12-09T00:00:00Z");
                aendern(&mut a);
                akten.push(a);
            }
            let zeilen = |akten: &[Akte]| pruefstand(w, akten).into_iter().map(|p| (p.artikel.to_string(), p.titel, p.akte.to_string(), p.aktuell)).collect::<Vec<_>>();
            let soll = |tor: bool| vec![("wall00001".to_string(), "Wall".to_string(), "aktea00000003".to_string(), true), ("tor000001".into(), "Tor".into(), "aktea00000002".into(), tor)];
            assert_eq!(zeilen(&akten), soll(true), "der Turm ging nur mit, der letzte ist gelöscht");
            assert_eq!(pruefstand(w, &akten)[0].modell, "geantwortet");
            akten.reverse();
            assert_eq!(zeilen(&akten), soll(true), "die Reihenfolge der Akten ist gleich");

            let datei = w.voll.verzeichnis.datei(&k("tor000001")).unwrap();
            let text = std::fs::read_to_string(&datei).unwrap();
            std::fs::write(&datei, text.replace("Alt.", "Neu.")).unwrap();
            assert_eq!(zeilen(&akten), soll(false), "seit der Prüfung geändert");
            std::fs::write(&datei, "kaputt").unwrap();
            assert_eq!(zeilen(&akten), soll(false), "unlesbar gilt als geändert");
        });
    }
}
