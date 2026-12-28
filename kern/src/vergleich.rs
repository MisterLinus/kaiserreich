//! Werkzeuge fürs Balancing (0.6.16), nur für die Spielleitung: Bögen
//! nebeneinander und erfundene Musterfiguren über alle Level.
//!
//! Beides rechnet mit demselben Rechner wie der Bogen ([`rechner::rechne`])
//! und schreibt nichts.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::bogen::{Bogen, Wurf};
use crate::bruch::Bruch;
use crate::rechner::{self, Figurwahl, Lauf, Teil};
use crate::regelwerk::Regelwerk;

/// So viel steht höchstens nebeneinander.
pub const HOECHSTENS: usize = 4;
/// Weiter rechnet kein Vergleich, auch wenn eine Regelzeile mehr verspricht.
const LEVELGRENZE: u32 = 100;
/// So weit gehen die Grundregeln, auch ohne Leveltabelle.
const LETZTES_LEVEL: u32 = 20;

/// Ein Wert eines Bogens, so wie er dort steht.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vergleichswert {
    pub id: String,
    pub name: String,
    pub gruppe: String,
    /// `wert`, `probe`, `punkte`, `wahl` oder `merkmal`.
    pub art: &'static str,
    pub text: String,
    /// `hand`, `formel` oder `alt` (aus einem alten Bogen), `folge`, wenn nur
    /// ein anderer solcher Wert hineinspielt, sonst leer.
    pub eigen: &'static str,
    /// Was ohne alles von Hand hier stünde. Leer, wenn es dasselbe ist.
    pub ohne: String,
}

/// Der Bogen ohne das, was jemand von Hand dazutat.
fn ohne_eigenes(b: &Bogen) -> Bogen {
    let mut aus = b.clone();
    aus.abweichungen.clear();
    aus.formeln.clear();
    aus.gegenstaende.iter_mut().for_each(|g| g.wirkung.clear());
    aus.seiten.iter_mut().flat_map(|s| &mut s.stufen).for_each(|s| s.wirkung.clear());
    aus.begleiter.iter_mut().for_each(|x| x.wirkung.clear());
    aus
}

/// Alle Werte eines Bogens zum Danebenstellen, und sein Level.
pub fn bogenwerte(r: &Regelwerk, b: &Bogen) -> (u32, Vec<Vergleichswert>) {
    let hat = rechner::rechne(r, b);
    let ohne: BTreeMap<String, String> = rechner::rechne(r, &ohne_eigenes(b)).uebersicht().into_iter().map(|(id, _, text)| (id, text)).collect();
    let von_hand = |t: &[Teil]| t.iter().any(|t| matches!(t.text.as_str(), "Abweichung" | "Besonderheit" | "zeitweilig"));
    let mut waffen: BTreeMap<String, u32> = BTreeMap::new();
    let werte = hat
        .uebersicht()
        .into_iter()
        .map(|(id, name, text)| {
            let (vor, kurz) = id.split_once(':').unwrap_or(("", &id));
            let wert = hat.wert(&id);
            let probe = hat.proben.iter().find(|p| vor == "probe" && p.id == kurz);
            let (art, gruppe) = match (wert, probe, vor) {
                (Some(w), ..) => ("wert", w.gruppe.clone()),
                (_, Some(p), _) => ("probe", p.gruppe.clone()),
                (.., "budget") => ("punkte", String::new()),
                (.., "wahl") => ("wahl", String::new()),
                _ => ("merkmal", String::new()),
            };
            let ohne = ohne.get(&id).cloned().unwrap_or_else(|| "–".into());
            let teile: &[Teil] = wert.map(|w| &w.teile[..]).or(probe.map(|p| &p.teile[..])).unwrap_or_default();
            // Eine Formel, die ruht oder nicht rechnet, gilt auf dem Bogen auch nicht.
            let formel = |ziel: &str| b.formeln.iter().any(|f| f.ziel == ziel && !f.ruht && !f.glieder.is_empty() && !hat.formelfehler.iter().any(|x| x.id == f.id));
            let eigen = if von_hand(teile) {
                "hand"
            } else if wert.is_some_and(|w| w.uebernommen) {
                "alt"
            } else if formel(&id) || (probe.is_some() && formel(kurz)) {
                "formel"
            } else if ohne != text {
                "folge"
            } else {
                ""
            };
            // Dieselbe Waffe gehört in dieselbe Zeile, egal unter welcher
            // Kennung sie an welchem Bogen liegt.
            let id = if vor == "waffe" {
                let n = waffen.entry(name.clone()).and_modify(|n| *n += 1).or_insert(1);
                format!("waffe:{name}/{n}")
            } else {
                id
            };
            Vergleichswert { name, gruppe, art, eigen, ohne: if ohne == text { String::new() } else { ohne }, text, id }
        })
        .collect();
    (hat.level, werte)
}

/// Das letzte Level nach diesen Regeln. Eine Kampagne kann weiter reichen.
pub fn letztes_level(r: &Regelwerk) -> u32 {
    let zeilen = r.liste("stufe").flat_map(|e| e.id.rsplit('-').next().and_then(|n| n.parse().ok()).into_iter().chain(e.wirkungen.iter().map(|w| w.ab_level)));
    zeilen.filter(|l| *l <= LEVELGRENZE).max().unwrap_or_default().max(LETZTES_LEVEL)
}

/// Eine erfundene Figur, an der nur die Wahl zählt: überall gleich viele
/// Punkte, der Zuwachs reihum verteilt und jeder Wurf im Durchschnitt.
pub fn musterfigur(r: &Regelwerk, f: &Figurwahl) -> Bogen {
    let mut b = rechner::figur(r, f);
    // Im Schnitt fällt eine halbe Zahl. Über alle Würfe eines Vorrats geht es
    // auf. Jeder zählt für sich: Sonst hinge das Mana am Würfel fürs Leben.
    let mut summen: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut schnitt = move |wofuer: &str, seiten: i64| {
        let (halbe, vergeben) = summen.entry(wofuer.rsplit(':').next().unwrap_or_default().into()).or_default();
        *halbe += seiten + 1;
        let jetzt = *halbe / 2 - *vergeben;
        *vergeben += jetzt;
        jetzt
    };
    let beginn: BTreeMap<String, i64> = rechner::rechne(r, &b).startwuerfe.into_iter().map(|w| (w.wofuer, w.seiten)).collect();
    // Ab hier wird neu gewählt, wohin ein Sonderzuwachs geht.
    let vorraete: Vec<&str> = r.liste("vorrat").map(|v| v.id.as_str()).collect();
    let mut sonder: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for a in Lauf::neu(r, &b).wirkungen.iter().filter(|a| a.w.art == "plus") {
        if let Some(v) = a.w.ziel.strip_prefix("bonus:").filter(|v| vorraete.contains(v)) {
            let hier = sonder.entry(a.ab).or_default();
            if !hier.iter().any(|x| x == v) {
                hier.push(v.into());
            }
        }
    }
    let mut dran = 0;
    for a in &mut b.aufstiege {
        if a.level == 0 {
            a.wuerfe.retain(|w| beginn.contains_key(&w.wofuer));
            a.wuerfe.iter_mut().for_each(|w| w.ergebnis = schnitt(&w.wofuer, beginn[&w.wofuer]));
            continue;
        }
        a.gewaehlt.retain(|g| !g.starts_with("bonus:"));
        let Some(hier) = sonder.get(&a.level).filter(|h| !h.is_empty()) else { continue };
        let ziel = format!("bonus:{}", hier[dran % hier.len()]);
        dran += 1;
        let seiten = r.eintrag("wuerfel_bonus").and_then(|e| Lauf::aus_tabelle(e, Bruch::neu(a.level.into(), 1)?)).map_or(0, Bruch::gerundet);
        if seiten > 0 {
            a.wuerfe.push(Wurf { wofuer: ziel.clone(), ergebnis: schnitt(&ziel, seiten), ..Default::default() });
        }
        a.gewaehlt.push(ziel);
    }
    b
}

/// Ein Wert aller Musterfiguren über alle Level.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Musterzeile {
    pub id: String,
    pub name: String,
    pub gruppe: String,
    /// `wert`, `probe` (wie oft sie gelingt, in Zehntelprozent), `punkte` zum
    /// Verteilen oder `wahl`, die frei ist. Die letzten beiden rechnet die Figur nicht mit.
    pub art: &'static str,
    /// Je Figur und Level. Leer, wo die Figur den Wert nicht hat.
    pub zahlen: Vec<Vec<Option<i64>>>,
    /// Vorteil über, Nachteil unter null, ebenso je Figur und Level.
    pub vorteil: Vec<Vec<i64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Muster {
    /// Das letzte Level der gewählten Regeln.
    pub level: u32,
    pub zeilen: Vec<Musterzeile>,
}

/// Rechnet jede Figur auf jedem Level aus. Das Level der Wahl zählt nicht.
pub fn muster(r: &Regelwerk, figuren: &[Figurwahl]) -> Muster {
    let ende = letztes_level(r);
    let figuren = &figuren[..figuren.len().min(HOECHSTENS)];
    let leer = || (vec![vec![None; ende as usize + 1]; figuren.len()], vec![vec![0; ende as usize + 1]; figuren.len()]);
    let mut zeilen: Vec<Musterzeile> = Vec::new();
    let mut wo: BTreeMap<(&'static str, String), usize> = BTreeMap::new();
    for (n, f) in figuren.iter().enumerate() {
        for level in 0..=ende {
            let e = rechner::rechne(r, &musterfigur(r, &Figurwahl { level, ..f.clone() }));
            let mut setze = |art: &'static str, id: &str, name: &str, gruppe: &str, zahl: i64, vorteil: i64| {
                let i = *wo.entry((art, id.into())).or_insert_with(|| {
                    let (zahlen, vorteil) = leer();
                    zeilen.push(Musterzeile { id: id.into(), name: name.into(), gruppe: gruppe.into(), art, zahlen, vorteil });
                    zeilen.len() - 1
                });
                zeilen[i].zahlen[n][level as usize] = Some(zahl);
                zeilen[i].vorteil[n][level as usize] = vorteil;
            };
            for w in &e.werte {
                // Jede Figur hat ihre eigene Waffe, die Zeile ist für alle dieselbe.
                let name = if w.id.starts_with("waffe:") { format!("{} mit der gewählten Waffe", w.name.split(": ").next().unwrap_or_default()) } else { w.name.clone() };
                setze("wert", &w.id, &name, &w.gruppe, w.zahl, w.vorteil);
            }
            e.proben.iter().for_each(|p| setze("probe", &p.id, &p.name, &p.gruppe, p.chance.into(), p.vorteil));
            e.budgets.iter().for_each(|b| setze("punkte", &b.id, &b.name, "", b.hat, 0));
            e.wahlen.iter().for_each(|b| setze("wahl", &b.id, &b.name, "", b.hat, 0));
        }
    }
    Muster { level: ende, zeilen }
}

#[cfg(test)]
#[path = "vergleich_tests.rs"]
mod tests;
