//! „Ehemalig“ an einer Mitgliedschaft (0.4.8).
//!
//! In der Datei steht der Haken gesammelt im Kopf und nicht an der Angabe:
//!
//! ```yaml
//! ehemalig:
//! - feld: mitgliedschaft
//!   wert: 3f8k2m9x7q1ab
//!   rolle: Botin
//! ```
//!
//! Eine ältere App (bis 0.4.7) wirft an einer Angabe weg, was sie nicht
//! kennt. Unbekannte Angaben im Kopf lässt sie dagegen stehen. So geht der
//! Haken nicht verloren, wenn sie den Artikel speichert. Geschrieben wird
//! er immer aus den vorhandenen Angaben: Fehlt eine geheime Mitgliedschaft
//! in der Fassung eines Spielers, fehlt auch ihr Haken.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::kopf::{Angabe, Feld, Kopf, Wert};

const SCHLUESSEL: &str = "ehemalig";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Merk {
    pub feld: String,
    pub wert: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rolle: Option<String>,
}

fn texte(w: &Wert) -> Vec<String> {
    match w {
        Wert::Text(t) => vec![t.trim().to_string()],
        Wert::Liste(l) => l.iter().map(|t| t.trim().to_string()).collect(),
        _ => Vec::new(),
    }
}

/// Alle ehemaligen Mitgliedschaften eines Artikels.
pub fn sammle(kopf: &Kopf) -> Vec<Merk> {
    let mut aus = Vec::new();
    for (feld, inhalt) in &kopf.felder {
        let Feld::Angaben(liste) = inhalt else { continue };
        for a in liste.iter().filter(|a| a.ehemalig) {
            aus.extend(texte(&a.wert).into_iter().map(|wert| Merk { feld: feld.clone(), wert, rolle: a.rolle.clone() }));
        }
    }
    aus
}

/// Setzt die Haken an die passenden Angaben: erst mit gleicher Rolle, sonst
/// über den Wert allein (eine ältere App kann die Rolle geändert haben).
/// Was es nicht mehr gibt, fällt weg.
pub fn setze(kopf: &mut Kopf, merke: Vec<Merk>) {
    let mut offen = Vec::new();
    for genau in [true, false] {
        for m in if genau { merke.clone() } else { std::mem::take(&mut offen) } {
            let Some(feld) = kopf.felder.get_mut(&m.feld) else { continue };
            if !einzeln(feld, &m.wert) {
                continue;
            }
            let Feld::Angaben(liste) = feld else { continue };
            let passt = |a: &&mut Angabe| !a.ehemalig && texte(&a.wert) == [m.wert.trim()] && (!genau || a.rolle == m.rolle);
            match liste.iter_mut().find(passt) {
                Some(a) => a.ehemalig = true,
                None if genau => offen.push(m),
                None => {}
            }
        }
    }
}

/// Macht aus Listen einzelne Angaben, damit jede ihren Haken tragen kann.
/// `false`, wenn der Wert in dem Feld gar nicht vorkommt.
fn einzeln(feld: &mut Feld, wert: &str) -> bool {
    let schlicht = |wert: &Wert| Angabe { wert: wert.clone(), zeit: None, sicht: None, rolle: None, ehemalig: false };
    let liste = match &*feld {
        Feld::Einfach(w) => vec![schlicht(w)],
        Feld::Angaben(l) => l.clone(),
    };
    if !liste.iter().any(|a| texte(&a.wert).iter().any(|t| t == wert.trim())) {
        return false;
    }
    let geteilt = liste.into_iter().flat_map(|a| match &a.wert {
        Wert::Liste(l) => l.iter().map(|t| Angabe { wert: Wert::Text(t.clone()), ..a.clone() }).collect(),
        _ => vec![a],
    });
    *feld = Feld::Angaben(geteilt.collect());
    true
}

/// Beim Lesen: aus dem Kopf an die Angaben.
pub(super) fn nimm_aus_kopf(kopf: &mut Kopf) {
    let Some(merke) = kopf.weitere.get(SCHLUESSEL).and_then(|w| serde_json::from_value::<Vec<Merk>>(w.clone()).ok()) else { return };
    kopf.weitere.remove(SCHLUESSEL);
    setze(kopf, merke);
}

/// Beim Schreiben: von den Angaben in den Kopf.
pub(super) fn lege_in_kopf(kopf: &Kopf, wert: &mut Value) {
    let merke = sammle(kopf);
    if !merke.is_empty()
        && let (Value::Object(map), Ok(liste)) = (wert, serde_json::to_value(merke))
    {
        map.insert(SCHLUESSEL.into(), liste);
    }
}

#[cfg(test)]
mod tests {
    use super::super::Artikel;
    use super::*;
    use crate::sicht::Betrachter;

    fn artikel(felder: &str) -> Artikel {
        Artikel::lies(&format!("---\nkaiserreich: 1\nid: anna00001\ntitel: Anna\ntyp: lebewesen\nsicht: alle\nerstellt: 2026-01-01T00:00:00Z\ngeaendert: 2026-01-01T00:00:00Z\n{felder}---\n\nText.\n")).unwrap()
    }
    fn haken(a: &Artikel) -> Vec<bool> {
        match &a.kopf.felder["mitgliedschaft"] {
            Feld::Angaben(l) => l.iter().map(|a| a.ehemalig).collect(),
            Feld::Einfach(_) => Vec::new(),
        }
    }

    #[test]
    fn haken_ueberlebt_lesen_und_schreiben() {
        let a = artikel("felder:\n  mitgliedschaft:\n  - wert: bund00001\n    rolle: Botin\n  - wert: bund00001\n  - wert: orden0001\nehemalig:\n- feld: mitgliedschaft\n  wert: bund00001\n  rolle: Botin\n");
        assert_eq!(haken(&a), [true, false, false], "nur die Mitgliedschaft mit der passenden Rolle");
        assert!(!a.kopf.weitere.contains_key(SCHLUESSEL));
        let text = a.schreibe().unwrap();
        assert_eq!(Artikel::lies(&text).unwrap(), a);
        assert!(!artikel("felder:\n  mitgliedschaft: [bund00001]\n").schreibe().unwrap().contains(SCHLUESSEL), "ohne Haken bleibt die Datei wie bisher");
    }

    #[test]
    fn haken_ueberlebt_eine_aeltere_app() {
        // 0.4.7 macht aus Angaben ohne Rolle und Zeit eine schlichte Liste und
        // lässt den unbekannten Eintrag im Kopf stehen.
        let merk = "ehemalig:\n- feld: mitgliedschaft\n  wert: bund00001\n";
        assert_eq!(haken(&artikel(&format!("felder:\n  mitgliedschaft:\n  - orden0001\n  - bund00001\n{merk}"))), [false, true]);
        assert_eq!(haken(&artikel(&format!("felder:\n  mitgliedschaft: bund00001\n{merk}"))), [true]);
        assert_eq!(haken(&artikel(&format!("felder:\n  mitgliedschaft:\n  - wert: bund00001\n    rolle: Neu\n{merk}"))), [true], "Rolle dort geändert");
        // Dort entfernt: Der Haken fällt weg, das Feld bleibt unberührt.
        let weg = artikel(&format!("felder:\n  mitgliedschaft: [orden0001]\n{merk}"));
        assert!(matches!(weg.kopf.felder["mitgliedschaft"], Feld::Einfach(_)));
        assert!(!weg.schreibe().unwrap().contains(SCHLUESSEL));
    }

    #[test]
    fn geheime_mitgliedschaft_verraet_sich_nicht() {
        let a = artikel("felder:\n  mitgliedschaft:\n  - wert: bund00001\n    sicht: spielleiter\n  - wert: orden0001\nehemalig:\n- feld: mitgliedschaft\n  wert: bund00001\n- feld: mitgliedschaft\n  wert: orden0001\n- feld: mitgliedschaft\n  wert: geheim001\n");
        let text = a.fuer_im(&Betrachter::Zuschauer, &|_| Some(true)).unwrap().schreibe().unwrap();
        assert!(text.contains("orden0001") && text.contains("ehemalig"));
        assert!(!text.contains("bund00001") && !text.contains("geheim001"));
        // Eine offene Mitgliedschaft in einem geheimen Artikel fehlt samt Haken.
        let text = a.fuer_im(&Betrachter::Zuschauer, &|k| Some(k != "orden0001")).unwrap().schreibe().unwrap();
        assert!(!text.contains("orden0001") && !text.contains("ehemalig"));
    }
}
