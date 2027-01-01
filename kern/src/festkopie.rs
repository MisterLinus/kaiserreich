//! Ein bearbeitbarer Bogen aus einer festen Fassung (0.6.26).
//!
//! Das Original bleibt, wie es ist. Die Kopie liegt im Baukasten, gehört dem,
//! der sie anlegt, und rechnet wie jeder lebende Bogen nach den heutigen
//! Regeln. Was sich dadurch ändert, steht vor dem Anlegen da.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bogen::{Bogen, Bogenordner, Schreiber};
use crate::fehler::Ergebnis;
use crate::kennung::Kennung;
use crate::rechner::{self, Budget, Merkmal, Probenwert, Rechenschutz, Rechenwert, Rechnung};
use crate::regelwerk::Regelwerk;
use crate::spielerwelt::Festteil;

/// Name, damals, heute.
pub type Abweichung = (String, String, String);

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Kopievorschau {
    pub werte: Vec<Abweichung>,
    /// Was der Charakter hat und die heutigen Regeln nicht mehr kennen.
    pub fehlt: Vec<String>,
}

/// Was von der festgehaltenen Rechnung zum Vergleichen nötig ist. Ältere
/// Fassungen kennen manches davon nicht.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Damals {
    werte: Vec<Rechenwert>,
    proben: Vec<Probenwert>,
    budgets: Vec<Budget>,
    wahlen: Vec<Budget>,
    merkmale: Vec<Merkmal>,
    schutz: Vec<Rechenschutz>,
    geuebt: Vec<Merkmal>,
}

/// Der Bogen der Kopie, noch ohne Bilder.
pub fn kopie(teil: &Festteil, besitzer: &str, name: &str) -> Bogen {
    let mut b = Bogen {
        id: Kennung::neu(),
        name: name.into(),
        besitzer: besitzer.into(),
        art: "baukasten".into(),
        zustand: String::new(),
        blume: false,
        kampagnen: vec![],
        kampagnenwerte: vec![],
        blog: vec![],
        bucheintraege: vec![],
        blattnotizen: vec![],
        abgaben: vec![],
        antraege: vec![],
        lebenslauf: vec![],
        anhaenge: vec![],
        buch: BTreeMap::new(),
        ersetzt: vec![],
        ..teil.bogen.clone()
    };
    b.ohne_beutebuch();
    // Ein Werkzeug der alten Kampagne gibt es ohne sie nicht.
    b.bausteine.retain(|x| !x.id.starts_with("werkzeug:"));
    // Ihr Lebenslauf beginnt neu: Diese Level hat sie nie selbst erreicht.
    b.aufstiege.iter_mut().for_each(|a| a.am = -1);
    b
}

/// Rechnet die Kopie nach `r` und nennt alles, was anders ist als damals.
pub fn vorschau(r: &Regelwerk, teil: &Festteil) -> Kopievorschau {
    let b = kopie(teil, "", &teil.bogen.name);
    let heute = rechner::rechne(r, &b).uebersicht();
    let d: Damals = serde_json::from_value(teil.rechnung.clone()).unwrap_or_default();
    let damals = Rechnung { werte: d.werte, proben: d.proben, budgets: d.budgets, wahlen: d.wahlen, merkmale: d.merkmale, schutz: d.schutz, geuebt: d.geuebt, ..Default::default() }.uebersicht();
    let mut fehlt: Vec<String> = vec![];
    let hat = crate::bogenreise::kennungen_in(&b);
    for e in teil.regeln.iter().filter(|e| hat.contains(&e.id) && r.eintrag(&e.id).is_none()) {
        if !fehlt.contains(&e.name) {
            fehlt.push(e.name.clone());
        }
    }
    Kopievorschau { werte: crate::kampagne::vergleiche(&damals, &heute), fehlt }
}

/// Legt die Kopie samt ihren Bildern an. `bild` liest eines der festen Fassung.
pub fn lege_an(boegen: &Bogenordner, teil: &Festteil, besitzer: &str, name: &str, bild: &dyn Fn(&str) -> Option<Vec<u8>>, s: Schreiber) -> Ergebnis<Bogen> {
    let mut b = kopie(teil, besitzer, name);
    let id = b.id.clone();
    let felder = std::iter::once(&mut b.bild).chain(b.gegenstaende.iter_mut().map(|g| &mut g.bild)).chain(b.begleiter.iter_mut().map(|x| &mut x.bild));
    for feld in felder.filter(|f| !f.is_empty()) {
        *feld = match bild(feld) {
            Some(bytes) => boegen.lege_bild(&id, &bytes)?,
            None => String::new(),
        };
    }
    boegen.speichere(None, &b, s)
}

#[cfg(test)]
#[path = "festkopie_tests.rs"]
mod tests;
