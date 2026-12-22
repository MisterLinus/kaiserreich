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
use crate::sicht::Sicht;
use crate::zeit::Zeitraum;

const SCHLUESSEL: &str = "ehemalig";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Merk {
    pub feld: String,
    pub wert: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rolle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zeit: Option<Zeitraum>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sicht: Option<Sicht>,
    /// Die wievielte Angabe mit diesem Wert es ist, ab 0, und wie viele es
    /// davon gibt. Steht nur da, wenn der Wert mehrfach vorkommt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stelle: Option<(usize, usize)>,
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
        let einzeln: Vec<(String, &Angabe)> = liste.iter().flat_map(|a| texte(&a.wert).into_iter().map(move |t| (t, a))).collect();
        for (i, (wert, a)) in einzeln.iter().enumerate().filter(|(_, (_, a))| a.ehemalig) {
            let anzahl = einzeln.iter().filter(|(t, _)| t == wert).count();
            let nummer = einzeln[..i].iter().filter(|(t, _)| t == wert).count();
            aus.push(Merk { feld: feld.clone(), wert: wert.clone(), rolle: a.rolle.clone(), zeit: a.zeit.clone(), sicht: a.sicht.clone(), stelle: (anzahl > 1).then_some((nummer, anzahl)) });
        }
    }
    aus
}

/// Setzt die Haken an die passenden Angaben. Eine ältere App kann Rolle,
/// Zeit oder Sicht geändert oder Zeilen entfernt haben. Gibt es den Wert nur
/// einmal, ist die Zuordnung klar. Sonst muss sie eindeutig sein: Im Zweifel
/// fällt der Haken weg, statt an der falschen Mitgliedschaft zu stehen, wo er
/// auch etwas Geheimes verraten könnte.
pub fn setze(kopf: &mut Kopf, merke: Vec<Merk>) {
    for m in merke {
        let Some(feld) = kopf.felder.get_mut(&m.feld) else { continue };
        if !einzeln(feld, &m.wert) {
            continue;
        }
        let Feld::Angaben(liste) = feld else { continue };
        let mut gleiche: Vec<&mut Angabe> = liste.iter_mut().filter(|a| texte(&a.wert) == [m.wert.trim()]).collect();
        let (nummer, anzahl) = m.stelle.unwrap_or((0, 1));
        let genau = |a: &Angabe| a.rolle == m.rolle && a.zeit == m.zeit && a.sicht == m.sicht;
        let vollzaehlig = gleiche.len() == anzahl;
        let ziel = if vollzaehlig && (anzahl == 1 || gleiche.get(nummer).is_some_and(|a| genau(a))) {
            Some(nummer)
        } else {
            let treffer: Vec<usize> = (0..gleiche.len()).filter(|i| genau(gleiche[*i])).collect();
            match treffer[..] {
                [einer] => Some(einer),
                [] if vollzaehlig => Some(nummer).filter(|n| gleiche.get(*n).is_some_and(|a| a.sicht == m.sicht)),
                _ => None,
            }
        };
        if let Some(a) = ziel.and_then(|n| gleiche.get_mut(n)) {
            a.ehemalig = true;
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
    fn haken_bleibt_an_der_richtigen_von_mehreren() {
        let runde = |felder: &str, i: usize| {
            let mut a = artikel(felder);
            let Feld::Angaben(l) = a.kopf.felder.get_mut("mitgliedschaft").unwrap() else { panic!() };
            l[i].ehemalig = true;
            let text = a.schreibe().unwrap();
            assert_eq!(Artikel::lies(&text).unwrap(), a, "{text}");
            text
        };
        // Erst aktuell, dann ehemalig: mit Zeit, ohne jeden Unterschied, und geheim.
        runde("felder:\n  mitgliedschaft:\n  - wert: bund00001\n    zeit: { von: 1240 }\n  - wert: bund00001\n    zeit: { von: 1200, bis: 1210 }\n", 1);
        runde("felder:\n  mitgliedschaft:\n  - wert: bund00001\n  - wert: bund00001\n", 1);
        let text = runde("felder:\n  mitgliedschaft:\n  - wert: bund00001\n  - wert: bund00001\n    sicht: spielleiter\n", 1);
        let spieler = Artikel::lies(&text).unwrap().fuer_im(&Betrachter::Zuschauer, &|_| Some(true)).unwrap().schreibe().unwrap();
        assert!(spieler.contains("bund00001") && !spieler.contains("ehemalig"), "die offene Mitgliedschaft ist nicht ehemalig: {spieler}");

        // In einer älteren App umgestellt: Der Haken wandert mit, nie zur offenen Zeile.
        let kopf = &text[text.find("ehemalig:").unwrap()..text.rfind("---").unwrap()];
        let merk = |k: &str| k.lines().take_while(|z| z.starts_with("ehemalig") || z.starts_with(['-', ' '])).map(|z| format!("{z}\n")).collect::<String>();
        let a = artikel(&format!("felder:\n  mitgliedschaft:\n  - wert: bund00001\n    sicht: spielleiter\n  - wert: bund00001\n{}", merk(kopf)));
        assert_eq!(haken(&a), [true, false]);
        // Dort die ehemalige entfernt: Die übrige bleibt aktuell.
        let a = artikel(&format!("felder:\n  mitgliedschaft:\n  - wert: bund00001\n    rolle: Erbe\n{}", merk(kopf)));
        assert_eq!(haken(&a), [false]);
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
