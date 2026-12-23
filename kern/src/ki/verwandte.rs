//! Welche Artikel mit einem geprüften zu tun haben, der stärkste zuerst.
//!
//! Gelesen wird nur der geprüfte Artikel selbst, alles andere steht schon im
//! Verzeichnis. Schlagworte zählen nie: Sie können Titel geheimer Artikel
//! enthalten.

use std::collections::HashMap;

use super::akte::Grund;
use crate::aufbau::Feldart;
use crate::fehler::Ergebnis;
use crate::kennung::Kennung;
use crate::wiki::verlinkung::{Namensindex, nennungen};
use crate::wiki::{Eintrag, Wiki, listen, vergleich};

/// Mehr Artikel gehen neben dem geprüften nie mit.
pub const HOECHSTENS: usize = 15;

#[derive(Debug, Clone, PartialEq)]
pub struct Verwandt {
    pub kennung: Kennung,
    pub titel: String,
    pub punkte: u32,
    /// Der stärkste Grund.
    pub grund: Grund,
}

fn punkte(grund: Grund) -> u32 {
    match grund {
        Grund::Geprueft | Grund::Gewaehlt => 0,
        Grund::Beziehung => 5,
        Grund::Verweis => 4,
        Grund::Erwaehnung | Grund::Oberartikel => 3,
        Grund::Unterartikel | Grund::Name => 2,
    }
}

/// Wohin Beziehungen und Verweis-Felder eines Artikels zeigen.
fn bezuege(wiki: &Wiki, e: &Eintrag) -> Vec<Kennung> {
    let felder = wiki.aufbau.kategorie(&e.typ).map(|k| k.felder.as_slice()).unwrap_or_default();
    let ist_verweis = |feld: &str| felder.iter().any(|f| f.kennung == feld && f.art == Feldart::Verweis);
    let aus_feldern = e.such.felder.iter().filter(|(feld, _)| ist_verweis(feld)).flat_map(|(_, werte)| werte).filter_map(|w| Kennung::parse(w).ok());
    e.such.beziehungen.iter().map(|b| b.ziel.clone()).chain(aus_feldern).map(|k| wiki.verzeichnis.echt(&k).clone()).collect()
}

/// Alle verwandten Artikel, so wie `wiki` sie sieht. Leer, wenn es den
/// Artikel darin nicht gibt.
pub fn verwandte(wiki: &Wiki, index: &Namensindex, kennung: &Kennung) -> Ergebnis<Vec<Verwandt>> {
    let Some(e) = wiki.verzeichnis.finde(kennung) else { return Ok(Vec::new()) };
    let selbst = &e.kennung;
    let mut gruende: HashMap<Kennung, Vec<Grund>> = HashMap::new();
    let mut nimm = |k: &Kennung, grund: Grund| {
        let k = wiki.verzeichnis.echt(k);
        if k != selbst {
            let schon = gruende.entry(k.clone()).or_default();
            // Jeder Grund zählt je Artikel einmal, auch in beiden Richtungen.
            if !schon.contains(&grund) {
                schon.push(grund);
            }
        }
    };
    bezuege(wiki, e).iter().for_each(|k| nimm(k, Grund::Beziehung));
    wiki.verzeichnis.eintraege().filter(|x| bezuege(wiki, x).contains(selbst)).for_each(|x| nimm(&x.kennung, Grund::Beziehung));
    e.verweise.iter().for_each(|v| nimm(&v.ziel, Grund::Verweis));
    wiki.verzeichnis.rueckverweise(selbst).iter().for_each(|(k, _)| nimm(k, Grund::Erwaehnung));
    if let Some(ober) = &e.uebergeordnet {
        nimm(ober, Grund::Oberartikel);
    }
    wiki.kinder_von(selbst).iter().filter_map(|k| Kennung::parse(&k.kennung).ok()).for_each(|k| nimm(&k, Grund::Unterartikel));
    let texte: Vec<String> = wiki.verzeichnis.lies(selbst)?.absaetze.into_iter().map(|a| a.text).filter(|t| !listen::ist_liste(t)).collect();
    nennungen(index, Some(selbst), &texte).iter().flat_map(|f| &f.ziele).for_each(|k| nimm(k, Grund::Name));

    let mut aus: Vec<Verwandt> = gruende
        .into_iter()
        .filter_map(|(k, gruende)| {
            let titel = wiki.verzeichnis.finde(&k)?.titel.clone();
            // Bei gleich vielen Punkten gilt der zuerst gefundene Grund.
            let grund = gruende.iter().copied().reduce(|a, b| if punkte(b) > punkte(a) { b } else { a })?;
            Some(Verwandt { kennung: k, titel, punkte: gruende.iter().map(|g| punkte(*g)).sum(), grund })
        })
        .collect();
    aus.sort_by(|a, b| b.punkte.cmp(&a.punkte).then_with(|| vergleich(&a.titel, &b.titel)).then_with(|| a.kennung.cmp(&b.kennung)));
    Ok(aus)
}

#[cfg(test)]
mod tests {
    use super::super::plan::tests::{k, mit_welt};
    use super::*;
    use crate::wiki::tests::artikel;

    fn finde(wiki: &Wiki, verlinkung: &crate::wiki::verlinkung::Verlinkung, kennung: &str) -> Vec<(String, u32, Grund)> {
        let index = Namensindex::neu(wiki.verzeichnis, verlinkung);
        verwandte(wiki, &index, &k(kennung)).unwrap().into_iter().map(|v| (v.titel, v.punkte, v.grund)).collect()
    }

    #[test]
    fn punkte_zaehlen_zusammen_und_der_staerkste_grund_gilt() {
        let text = "Sie kennt [Kurt](artikel:kurt00001), [Zora](artikel:zora00001) und [Niemand](artikel:niemand01). Im Nordreiche war sie nie, [sie](artikel:probe0001) blieb.";
        let kopf = "uebergeordnet: eishafen1\nschlagworte: [Karte des Nordens]\nfelder:\n  volk:\n  - eisvolk01\n  alter: altstadt1\nbeziehungen:\n- art: ehe\n  ziel: kurt00001\n";
        let dateien = [
            ("Probe.md", artikel("probe0001", "Probe", "lebewesen", "NPC", kopf, text)),
            ("Kind.md", artikel("kind00001", "Kind", "lebewesen", "NPC", "uebergeordnet: probe0001\nbeziehungen:\n- art: elternteil\n  ziel: probe0001\n", "[Mutter](artikel:probe0001)")),
        ];
        mit_welt(&dateien, |w| {
            let alle = finde(w.voll, w.verlinkung, "probe0001");
            let soll = [("Kind", 10, Grund::Beziehung), ("Kurt", 9, Grund::Beziehung), ("Eisvolk", 5, Grund::Beziehung), ("Zora", 4, Grund::Verweis), ("Eishafen", 3, Grund::Oberartikel), ("Nordreich", 2, Grund::Name)];
            assert_eq!(alle, soll.map(|(t, p, g)| (t.to_string(), p, g)), "Textfelder und Schlagworte zählen nicht");
            // Aus der Gegenrichtung.
            let kurt = finde(w.voll, w.verlinkung, "kurt00001");
            assert!(kurt.contains(&("Probe".into(), 8, Grund::Beziehung)), "{kurt:?}");
        });
    }

    #[test]
    fn gleichstand_nach_titel_und_offen_ohne_geheimes() {
        let geheim = artikel("geheim001", "Aal", "welt", "Orte", "", "[P](artikel:probe0001)").replace("sicht: alle", "sicht: spielleiter");
        let dateien = [
            ("Probe.md", artikel("probe0001", "Probe", "welt", "Orte", "", "[a](artikel:zora00001) [b](artikel:kurt00001) [c](artikel:berta0001) [d](artikel:geheim001)")),
            ("Aal.md", geheim),
        ];
        mit_welt(&dateien, |w| {
            let titel = |wiki: &Wiki| finde(wiki, w.verlinkung, "probe0001").into_iter().map(|v| v.0).collect::<Vec<_>>();
            assert_eq!(titel(w.voll), ["Aal", "Berta", "Kurt", "Zora"]);
            assert_eq!(titel(w.offen), ["Berta", "Kurt", "Zora"]);
            assert!(finde(w.offen, w.verlinkung, "geheim001").is_empty(), "den gibt es dort nicht");
        });
    }

    #[test]
    fn alte_kennung_eines_zusammengefuehrten_artikels_zaehlt() {
        let dateien = [
            ("Probe.md", artikel("probe0001", "Probe", "welt", "Orte", "", "[a](artikel:alt000001)")),
            ("Neu.md", artikel("neu000001", "Neu", "welt", "Orte", "frueher:\n- kennung: alt000001\n  titel: Alt\n", "")),
        ];
        mit_welt(&dateien, |w| {
            assert_eq!(finde(w.voll, w.verlinkung, "probe0001"), [("Neu".to_string(), 4, Grund::Verweis)]);
            assert_eq!(finde(w.voll, w.verlinkung, "alt000001"), [("Probe".to_string(), 3, Grund::Erwaehnung)]);
        });
    }
}
