//! Kacheln eines Charakterbogens als Datei (0.6.22): Formen, Pfade, Effekte
//! und Zähler sichern und an einem anderen Bogen wieder einlesen.
//!
//! Eine eingelesene Kachel bekommt neue Kennungen und ist ausgeschaltet. Was
//! die Regeln nicht kennen, fällt heraus und wird genannt.

use serde::{Deserialize, Serialize};

use crate::bogen::{ABWEICHUNGSARTEN, Bogen, Seite};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::regelwerk::Regelwerk;

/// Diese Kacheln gehen in eine Datei.
pub const ARTEN: [&str; 4] = ["effekte", "form", "pfad", "zaehler"];
/// Größer ist keine solche Datei.
pub const GROESSTE: u64 = 4 * 1024 * 1024;
const HOECHSTENS: usize = 200;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Datei {
    kaiserreich_kacheln: u32,
    kacheln: Vec<Seite>,
}

/// Was beim Einlesen ankäme.
#[derive(Debug, Serialize)]
pub struct Kachelvorschau {
    pub datei: String,
    pub kacheln: Vec<Seite>,
    /// Was nicht mitkommt oder auffällt.
    pub hinweise: Vec<String>,
}

fn fehler(grund: impl Into<String>) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

/// Die genannten Kacheln als Datei. Verdecktes bleibt draußen.
pub fn schreibe(b: &Bogen, ids: &[String]) -> Ergebnis<String> {
    let mut kacheln: Vec<Seite> = b.seiten.iter().filter(|s| ids.contains(&s.id) && ARTEN.contains(&s.art.as_str()) && !s.verdeckt && !s.geheim).cloned().collect();
    if kacheln.is_empty() {
        return Err(fehler("Es ist keine Kachel ausgewählt, die sich sichern lässt."));
    }
    kacheln.iter_mut().for_each(saeubere);
    serde_json::to_string_pretty(&Datei { kaiserreich_kacheln: 1, kacheln }).map_err(|e| fehler(e.to_string()))
}

/// Nimmt heraus, was nur zu einem Bogen gehört.
fn saeubere(s: &mut Seite) {
    (s.mappe, s.von, s.ziel) = Default::default();
    (s.geheim, s.verdeckt) = (false, false);
    s.stufen.retain(|x| !x.verdeckt);
    for x in &mut s.stufen {
        (x.geschafft, x.genullt) = (false, false);
        x.faehigkeiten.retain(|f| !f.verdeckt);
        x.wirkung.retain(|a| !a.verdeckt);
    }
    s.zeilen.retain(|z| !z.verdeckt);
}

/// Prüft eine Datei und zeigt, was dazukäme. Geschrieben wird nichts.
pub fn lies(r: &Regelwerk, bytes: &[u8], datei: &str) -> Ergebnis<Kachelvorschau> {
    let text = std::str::from_utf8(bytes).map_err(|_| fehler("Die Datei ist keine Kacheldatei."))?;
    let gelesen: Datei = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| fehler("Die Datei ist keine Kacheldatei."))?;
    match gelesen.kaiserreich_kacheln {
        0 => return Err(fehler("Die Datei ist keine Kacheldatei.")),
        1 => {}
        _ => return Err(fehler("Die Datei stammt aus einer neueren Version. Aktualisiere zuerst die App.")),
    }
    let mut hinweise = Vec::new();
    let mut kacheln = Vec::new();
    for mut s in gelesen.kacheln.into_iter().take(HOECHSTENS) {
        if !ARTEN.contains(&s.art.as_str()) {
            hinweise.push(format!("„{}“ ist keine Form, kein Pfad, kein Effekt und kein Zähler und bleibt draußen.", s.titel));
            continue;
        }
        saeubere(&mut s);
        let neu = || Kennung::neu().to_string();
        s.id = neu();
        s.zeilen.iter_mut().for_each(|z| z.id = neu());
        for x in &mut s.stufen {
            x.id = neu();
            let titel = x.titel.clone();
            let kennt = |id: &str, listen: &[&str]| r.eintrag(id).is_some_and(|e| listen.contains(&e.liste.as_str()));
            x.wirkung.retain(|a| {
                let gut = kennt(&a.ziel, &["grundwert", "wert", "vorrat", "probe"]) && ABWEICHUNGSARTEN.contains(&a.art.as_str());
                if !gut {
                    hinweise.push(format!("„{titel}“ ändert „{}“. Das kennen deine Regeln nicht, es bleibt draußen.", a.ziel));
                }
                gut
            });
            for a in &mut x.wirkung {
                (a.id, a.besonderheit, a.von) = (neu(), String::new(), String::new());
                // Alles Eingelesene ist neu und kommt auf alte Zahlen obendrauf.
                (a.obendrauf, a.ruht, a.genullt) = (true, false, false);
            }
            x.nach_schlaf_voll.retain(|v| kennt(v, &["vorrat"]));
            for f in &mut x.faehigkeiten {
                f.id = neu();
                let name = f.name.clone();
                f.kosten.retain(|k| {
                    let gut = kennt(&k.vorrat, &["vorrat"]);
                    if !gut {
                        hinweise.push(format!("Die Kosten von „{name}“ nennen einen Vorrat, den deine Regeln nicht kennen."));
                    }
                    gut
                });
                if !f.vorlage.is_empty() && r.eintrag(&f.vorlage).is_none() {
                    hinweise.push(format!("„{name}“ verweist auf einen Eintrag, den deine Regeln nicht kennen."));
                    f.vorlage.clear();
                }
            }
        }
        kacheln.push(s);
    }
    if kacheln.is_empty() {
        return Err(fehler("In der Datei steht keine Kachel, die sich einlesen lässt."));
    }
    Ok(Kachelvorschau { datei: datei.into(), kacheln, hinweise })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regelwerk::tests::garten;

    fn bogen() -> Bogen {
        let mut b = Bogen::neu("Rosa");
        b.seiten = serde_json::from_value(serde_json::json!([
            { "id": "f", "art": "form", "titel": "Zweite Form", "mappe": "m", "stufen": [
                { "id": "t", "titel": "Dornenform", "geschafft": true, "deckel_plus": 1, "kosten_mal": "1/2", "nach_schlaf_voll": ["saft"], "wirkung": [{ "id": "a", "ziel": "hieb", "art": "plus", "wert": 2 }, { "id": "b", "ziel": "gibtsnicht", "art": "plus", "wert": 1 }],
                  "faehigkeiten": [{ "id": "w", "art": "eigen", "name": "Welle", "kosten": [{ "vorrat": "saft", "menge": 25 }], "felder": { "Schaden": "4W10+22" } }] },
                { "id": "g", "titel": "Geheime Form", "verdeckt": true } ] },
            { "id": "n", "art": "notiz", "titel": "Tagebuch", "text": "privat" },
            { "id": "z", "art": "zaehler", "titel": "Zähler", "zeilen": [{ "id": "y", "name": "Pfeile", "aktuell": 7, "hoechstens": 20 }] }
        ])).unwrap();
        b
    }

    #[test]
    fn eine_form_geht_als_datei_hinaus_und_kommt_an() {
        let r = garten();
        let b = bogen();
        let text = schreibe(&b, &["f".into(), "z".into(), "n".into()]).unwrap();
        assert!(!text.contains("Geheime Form") && !text.contains("privat"));
        let v = lies(&r, text.as_bytes(), "form.json").unwrap();
        assert_eq!(v.kacheln.iter().map(|s| s.art.as_str()).collect::<Vec<_>>(), ["form", "zaehler"]);
        let form = &v.kacheln[0].stufen[0];
        assert_eq!((form.deckel_plus, form.geschafft, form.wirkung.len(), form.wirkung[0].obendrauf), (1, false, 1, true));
        assert_eq!(form.nach_schlaf_voll, ["saft"]);
        assert_eq!(form.faehigkeiten[0].felder["Schaden"], "4W10+22");
        assert_eq!(v.hinweise.len(), 1);
        assert_ne!(v.kacheln[0].id, "f");
        assert_ne!(form.id, "t");
        assert_eq!(v.kacheln[1].zeilen[0].name, "Pfeile");
    }

    #[test]
    fn fremde_dateien_werden_abgelehnt() {
        let r = garten();
        for text in ["", "{}", "[]", r#"{"kacheln":[]}"#, r#"{"kaiserreich_kacheln":1,"kacheln":[]}"#, r#"{"kaiserreich_kacheln":2,"kacheln":[{"art":"form"}]}"#, r#"{"kaiserreich_kacheln":1,"kacheln":[{"art":"artikel","titel":"X"}]}"#] {
            assert!(lies(&r, text.as_bytes(), "x.json").is_err(), "{text}");
        }
        assert!(schreibe(&bogen(), &["n".into()]).is_err());
    }
}
