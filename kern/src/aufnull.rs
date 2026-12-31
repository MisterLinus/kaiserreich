//! „Auf Null“ (0.6.19): Ein Charakter beginnt von vorn und behält seinen Besitz.
//!
//! Was die Regeln geben, fällt weg. Was jemand von Hand eingetragen hat,
//! bleibt da, wirkt aber nicht, bis es wieder eingeschaltet wird: Freie
//! Einträge, Formeln und Stufen tragen dafür `genullt`, alles andere liegt so
//! lange in `ausgeschaltet`. Was vorher schon ruhte, trägt es nicht und bleibt
//! auch bei „Alle wieder einschalten“ aus.

use std::collections::BTreeSet;

use crate::bogen::{Ausgeschaltet, Bogen};

/// Der Bogen danach. Name, Bild, Gegenstände, Notizen, Kampagne, Begleiter und
/// alles, was hier nicht steht, bleibt.
pub fn auf_null(b: &Bogen) -> Bogen {
    let mut neu = b.clone();
    // Was ein Aufstieg brachte, etwa ein Buff mit seinen Zahlen, geht mit ihm.
    let vom_aufstieg: BTreeSet<&str> = b.aufstiege.iter().flat_map(|a| &a.dazu).map(String::as_str).collect();
    neu.wahl.clear();
    neu.grundwerte.clear();
    neu.proben.clear();
    neu.aufstiege.clear();
    neu.uebernommen.clear();
    neu.verbraucht.clear();
    neu.pruefliste.clear();
    neu.faehigkeiten.clear();
    neu.schutz.clear();
    // Leben und Mana sind wieder voll. Ein eigener Vorrat ist kein Regelwert.
    // Geld auch nicht: Es ging hier bis 0.6.22 verloren.
    neu.vorraete.retain(|v| !v.name.is_empty() || v.id.starts_with("geld:"));

    // Was verdeckt war, bleibt es auch hier: Sonst reiste seine Kennung zum Spieler.
    let mut lege = |a: Ausgeschaltet| {
        if !neu.ausgeschaltet.iter().any(|x| x.id == a.id) {
            neu.ausgeschaltet.push(a);
        }
    };
    for w in b.wahl.iter().filter(|w| w.von_hand && !vom_aufstieg.contains(w.id.as_str())) {
        lege(Ausgeschaltet { id: format!("wahl-{}", w.id), verdeckt: w.verdeckt, wahl: Some(crate::bogen::Wahl { seit_level: 0, ..w.clone() }), ..Default::default() });
    }
    for f in b.faehigkeiten.iter().filter(|f| !matches!(f.art.as_str(), "zauber" | "kampfkunst") && !vom_aufstieg.contains(f.id.as_str())) {
        lege(Ausgeschaltet { id: format!("faehigkeit-{}", f.id), verdeckt: f.verdeckt, faehigkeit: Some(f.clone()), ..Default::default() });
    }
    // Eine Wahl aus den Regeln fällt mit dem weg, was sie gab (0.6.23).
    for s in b.schutz.iter().filter(|s| s.aus.is_empty()) {
        lege(Ausgeschaltet { id: format!("schutz-{}", s.id), verdeckt: s.verdeckt, schutz: Some(s.clone()), ..Default::default() });
    }
    neu.abweichungen.retain(|a| !vom_aufstieg.contains(a.id.as_str()));
    for a in neu.abweichungen.iter_mut().filter(|a| !a.ruht) {
        (a.ruht, a.genullt) = (true, true);
    }
    for f in neu.formeln.iter_mut().filter(|f| !f.ruht) {
        (f.ruht, f.genullt) = (true, true);
    }
    for s in neu.seiten.iter_mut().flat_map(|s| &mut s.stufen).filter(|s| s.geschafft) {
        (s.geschafft, s.genullt) = (false, true);
    }
    neu
}

#[cfg(test)]
#[path = "aufnull_tests.rs"]
mod tests;
