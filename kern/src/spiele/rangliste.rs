//! Ranglisten (0.6.24). Der Dienst kann die Ergebnisse nicht lesen, also
//! rechnet die App der Spielleitung aus dem, was sie aufgehoben hat
//! ([`crate::kaiserleliste`]), und verschickt nur Punkte und Zahlen: weder
//! einzelne Spieltage noch Tipps, Lösungen oder den laufenden Tag.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::datenordner::Datenordner;
use crate::kaiserleliste::{Ergebnisliste, Zeile};
use crate::raetsel::{VERSUCHE, tag_plus};

/// So viele stehen immer da, dazu der eigene Platz.
pub const BESTE: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Liste {
    Kaiserle,
    Hoeher,
    Raten,
    Zeitstrahl,
    Wettlauf,
    Jahr,
    Vierer,
}

/// Seit 0.6.25.
const NEUE: [Liste; 3] = [Liste::Wettlauf, Liste::Jahr, Liste::Vierer];

fn liste_von(art: &str) -> Option<Liste> {
    match art {
        "charakter" | "ort" => Some(Liste::Kaiserle),
        "hoeher" => Some(Liste::Hoeher),
        "raten-leicht" | "raten-mittel" | "raten-schwer" => Some(Liste::Raten),
        "zeitstrahl" => Some(Liste::Zeitstrahl),
        "wettlauf" => Some(Liste::Wettlauf),
        "jahr" => Some(Liste::Jahr),
        "vierer" => Some(Liste::Vierer),
        _ => None,
    }
}

/// Kaiserle: 5 Punkte im ersten Versuch bis 1 im fünften, ungelöst 0. Bei den
/// übrigen Spielen stehen die Punkte schon in der Zeile.
fn punkte(l: Liste, z: &Zeile) -> u32 {
    match l {
        Liste::Kaiserle if z.geloest => (VERSUCHE as u32 + 1).saturating_sub(z.zuege.max(1)),
        Liste::Kaiserle => 0,
        _ => z.zuege,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Wertung {
    pub konto: String,
    pub name: String,
    pub punkte: u32,
    /// Gelöste Rätsel; sie entscheiden nicht über den Platz.
    #[serde(default)]
    pub geloest: u32,
    /// Durchschnittliche Versuche der gelösten, in Hundertsteln. Nur Kaiserle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versuche: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Spielliste {
    pub monat: Vec<Wertung>,
    pub gesamt: Vec<Wertung>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ranglisten {
    /// Der letzte Tag, der mitzählt.
    pub bis: String,
    /// Für diesen Monat, etwa `2027-01`.
    pub monat: String,
    pub listen: BTreeMap<Liste, Spielliste>,
    /// Getrennt, weil eine App mit 0.6.24 diese Listen nicht kennt und sonst
    /// die ganze Fassung nicht lesen könnte.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub neue: BTreeMap<Liste, Spielliste>,
}

fn werte<'a>(l: Liste, zeilen: impl Iterator<Item = &'a Zeile>, namen: &BTreeMap<String, String>) -> Vec<Wertung> {
    let mut je: BTreeMap<&str, (Wertung, u32)> = BTreeMap::new();
    let mut gesehen: BTreeSet<(&str, &str, &str)> = BTreeSet::new();
    for z in zeilen {
        // Wessen Konto es nicht mehr gibt, steht nicht mehr da. Kein Ergebnis zählt doppelt.
        let Some(name) = namen.get(&z.konto) else { continue };
        if !gesehen.insert((&z.art, &z.tag, &z.konto)) {
            continue;
        }
        let (w, zuege) = je.entry(&z.konto).or_insert_with(|| (Wertung { konto: z.konto.clone(), name: name.clone(), ..Default::default() }, 0));
        let p = punkte(l, z);
        w.punkte = if l == Liste::Zeitstrahl { w.punkte.max(p) } else { w.punkte + p };
        w.geloest += u32::from(z.geloest);
        *zuege += if z.geloest { z.zuege } else { 0 };
    }
    let mut aus: Vec<Wertung> = je
        .into_values()
        .map(|(mut w, zuege)| {
            w.versuche = (l == Liste::Kaiserle && w.geloest > 0).then(|| (zuege * 100 + w.geloest / 2) / w.geloest);
            w
        })
        .collect();
    aus.sort_by(|a, b| b.punkte.cmp(&a.punkte).then_with(|| crate::wiki::vergleich(&a.name, &b.name)).then_with(|| a.konto.cmp(&b.konto)));
    aus
}

/// `namen` kennt alle Konten, die es noch gibt.
pub fn rechne(e: &Ergebnisliste, bereich: &str, namen: &BTreeMap<String, String>, heute: &str) -> Option<Ranglisten> {
    if e.bis.is_empty() {
        return None;
    }
    // Geholt wird immer nur, was am Tag des Holens schon vorbei war.
    let bis = tag_plus(e.bis.as_str().min(heute), -1);
    let monat = heute.get(..7).unwrap_or_default().to_string();
    let mut je: BTreeMap<Liste, Vec<&Zeile>> = [Liste::Kaiserle, Liste::Hoeher, Liste::Raten, Liste::Zeitstrahl].into_iter().chain(NEUE).map(|l| (l, Vec::new())).collect();
    for z in e.zeilen.iter().filter(|z| z.bereich == bereich && z.tag <= bis) {
        if let Some(l) = liste_von(&z.art) {
            je.entry(l).or_default().push(z);
        }
    }
    let (neue, listen) = je
        .into_iter()
        .map(|(l, z)| (l, Spielliste { monat: werte(l, z.iter().copied().filter(|z| z.tag.starts_with(&monat)), namen), gesamt: werte(l, z.iter().copied(), namen) }))
        .partition(|(l, _)| NEUE.contains(l));
    Some(Ranglisten { bis, monat, listen, neue })
}

// ---------- Ansicht ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Platz {
    pub platz: u32,
    pub ich: bool,
    #[serde(flatten)]
    pub wertung: Wertung,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tafel {
    pub bis: String,
    pub monat: Vec<Platz>,
    pub gesamt: Vec<Platz>,
}

/// Die besten zehn und der eigene Platz. Gleiche Punkte, gleicher Platz.
fn plaetze(w: &[Wertung], ich: &str) -> Vec<Platz> {
    let platz = |p: u32| 1 + w.iter().filter(|x| x.punkte > p).count() as u32;
    w.iter().enumerate().filter(|(i, x)| *i < BESTE || x.konto == ich).map(|(_, x)| Platz { platz: platz(x.punkte), ich: x.konto == ich, wertung: x.clone() }).collect()
}

/// Ein Monat, für den noch nicht gerechnet wurde, beginnt leer.
pub fn tafel(r: &Ranglisten, l: Liste, ich: &str, heute: &str) -> Tafel {
    let leer = Spielliste::default();
    let s = r.listen.get(&l).or_else(|| r.neue.get(&l)).unwrap_or(&leer);
    let monat = if heute.starts_with(&r.monat) { plaetze(&s.monat, ich) } else { Vec::new() };
    Tafel { bis: r.bis.clone(), monat, gesamt: plaetze(&s.gesamt, ich) }
}

impl Datenordner {
    /// Rechnet die Ranglisten eines Arbeitsbereichs, wenn schon Ergebnisse da sind.
    pub(super) fn ranglisten(&self, bereich: &str, heute: &str) -> Option<Ranglisten> {
        rechne(&self.kaiserle_ergebnisse().ok()?, bereich, &self.spielernamen(), heute)
    }
}
