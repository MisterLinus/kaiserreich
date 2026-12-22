//! Die Filterleiste einer Kategorie oder Unter-Kategorie (0.4.2).
//!
//! Die Filter ergeben sich aus den Steckbrief-Feldern der Kategorie, dazu
//! Stand, Bild und Datum. Gezählt wird nur in dem Verzeichnis, das der
//! Betrachter ohnehin sieht: Geheime Artikel und Werte fehlen darin, also
//! auch in den Zahlen.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::suche::{Feldfilter, Filterwert, HOECHSTE_WERTE, grundform};
use super::verzeichnis::Eintrag;
use super::{Wiki, vergleich};
use crate::aufbau::Feldart;

/// Was gewählt ist. Alles muss zugleich gelten.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Merkmale {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stand: Option<String>,
    /// Mit Bild (`true`) oder ohne.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bild: Option<bool>,
    /// Mit Zeitangabe (`true`) oder ohne.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datum: Option<bool>,
    /// Feld → Wert, bei Verweisen die Kennung des Ziels.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub felder: BTreeMap<String, String>,
}

fn hat_bild(e: &Eintrag) -> bool {
    e.bild.as_deref().is_some_and(|b| !b.trim().is_empty())
}

fn hat_datum(e: &Eintrag) -> bool {
    e.beginn.is_some() || e.ende.is_some()
}

fn hat_wert(e: &Eintrag, feld: &str, gesucht: &str) -> bool {
    e.such.felder.iter().any(|(f, werte)| f == feld && werte.iter().any(|w| grundform(w.trim()) == gesucht))
}

/// Ein einzelner gewählter Filter.
#[derive(PartialEq)]
enum Punkt<'a> {
    Stand,
    Bild,
    Datum,
    Feld(&'a str),
}

impl Merkmale {
    pub fn ist_leer(&self) -> bool {
        *self == Self::default()
    }

    pub fn passt(&self, e: &Eintrag) -> bool {
        self.verfehlt(e, &self.formen()).is_empty()
    }

    fn formen(&self) -> Vec<(&str, String)> {
        self.felder.iter().map(|(f, w)| (f.as_str(), grundform(w.trim()))).collect()
    }

    /// Welche der gewählten Filter der Artikel nicht erfüllt.
    fn verfehlt<'a>(&self, e: &Eintrag, formen: &[(&'a str, String)]) -> Vec<Punkt<'a>> {
        let mut aus = Vec::new();
        if self.stand.as_ref().is_some_and(|s| e.stand.as_ref() != Some(s)) {
            aus.push(Punkt::Stand);
        }
        if self.bild.is_some_and(|b| b != hat_bild(e)) {
            aus.push(Punkt::Bild);
        }
        if self.datum.is_some_and(|d| d != hat_datum(e)) {
            aus.push(Punkt::Datum);
        }
        aus.extend(formen.iter().filter(|(f, w)| !hat_wert(e, f, w)).map(|(f, _)| Punkt::Feld(f)));
        aus
    }
}

/// Was die Filterleiste anbietet. Jede Zahl sagt, wie viele Artikel es wären,
/// wenn man diesen Wert statt des jetzigen im selben Filter wählt.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Listenfilter {
    pub felder: Vec<Feldfilter>,
    pub staende: Vec<Filterwert>,
    pub mit_bild: usize,
    pub ohne_bild: usize,
    pub mit_datum: usize,
    pub ohne_datum: usize,
}

#[derive(Default)]
struct Wertzahl {
    wert: String,
    /// In wie vielen Artikeln überhaupt.
    alle: usize,
    /// In wie vielen, die zu den übrigen Filtern passen.
    passend: usize,
}

impl<'a> Wiki<'a> {
    /// Die passenden Artikel aus `basis` und die Filter dazu.
    pub(super) fn filtere(&self, basis: &[&'a Eintrag], kategorie: &str, m: &Merkmale) -> (Vec<&'a Eintrag>, Listenfilter) {
        let formen = m.formen();
        let defs: Vec<_> = self
            .aufbau
            .kategorie(kategorie)
            .map(|k| k.felder.iter().filter(|f| !matches!(f.art, Feldart::Zahl | Feldart::Datum)).collect())
            .unwrap_or_default();
        let mut zahlen: Vec<HashMap<String, Wertzahl>> = defs.iter().map(|_| HashMap::new()).collect();
        let mut staende: HashMap<&str, usize> = HashMap::new();
        let mut aus = Listenfilter::default();
        let mut menge = Vec::new();
        for e in basis {
            let verfehlt = m.verfehlt(e, &formen);
            if verfehlt.is_empty() {
                menge.push(*e);
            }
            // Für einen Filter zählt der Artikel, wenn höchstens dieser nicht passt.
            let zaehlt = |p: Punkt| verfehlt.iter().all(|v| *v == p);
            if zaehlt(Punkt::Stand)
                && let Some(s) = &e.stand
            {
                *staende.entry(s).or_default() += 1;
            }
            if zaehlt(Punkt::Bild) {
                *(if hat_bild(e) { &mut aus.mit_bild } else { &mut aus.ohne_bild }) += 1;
            }
            if zaehlt(Punkt::Datum) {
                *(if hat_datum(e) { &mut aus.mit_datum } else { &mut aus.ohne_datum }) += 1;
            }
            for (def, zahl) in defs.iter().zip(&mut zahlen) {
                let Some((_, werte)) = e.such.felder.iter().find(|(f, _)| *f == def.kennung) else { continue };
                let passend = zaehlt(Punkt::Feld(&def.kennung));
                // Jeder Artikel zählt je Wert einmal.
                let mut schon = HashSet::new();
                for w in werte {
                    let form = grundform(w.trim());
                    if !schon.insert(form.clone()) {
                        continue;
                    }
                    let z = zahl.entry(form).or_insert_with(|| Wertzahl { wert: w.trim().to_string(), ..Default::default() });
                    z.alle += 1;
                    z.passend += usize::from(passend);
                }
            }
        }
        for (def, mut werte) in defs.iter().zip(zahlen) {
            let verweis = def.art == Feldart::Verweis;
            if verweis {
                // Verweise ins Leere sind kein Filter.
                werte.retain(|_, z| self.verzeichnis.finde_str(&z.wert).is_some());
            }
            // Lauter einmalige Freitexte (etwa „Alter“) taugen nicht als Filter.
            let gewaehlt = formen.iter().find(|(f, _)| *f == def.kennung).map(|(_, w)| w);
            let taugt = def.art == Feldart::Auswahl || verweis || def.vorschlaege || werte.values().any(|z| z.alle > 1);
            if gewaehlt.is_none() && (werte.is_empty() || werte.len() > HOECHSTE_WERTE || !taugt) {
                continue;
            }
            let mut liste: Vec<Filterwert> = werte
                .into_iter()
                .filter(|(form, z)| z.passend > 0 || gewaehlt == Some(form))
                .map(|(_, z)| {
                    let text = if verweis { self.verzeichnis.finde_str(&z.wert).map_or_else(String::new, |e| e.titel.clone()) } else { z.wert.clone() };
                    Filterwert { wert: z.wert, text, anzahl: z.passend }
                })
                .collect();
            liste.sort_by(|a, b| vergleich(&a.text, &b.text));
            aus.felder.push(Feldfilter { kennung: def.kennung.clone(), name: def.name.clone(), werte: liste });
        }
        // Die Stände in der Reihenfolge des Aufbaus, Unbekannte dahinter.
        let rang = |s: &str| self.aufbau.staende.iter().position(|x| x == s).unwrap_or(usize::MAX);
        let mut liste: Vec<(&str, usize)> = staende.into_iter().collect();
        liste.sort_by(|a, b| rang(a.0).cmp(&rang(b.0)).then_with(|| vergleich(a.0, b.0)));
        aus.staende = liste.into_iter().map(|(s, anzahl)| Filterwert { wert: s.into(), text: s.into(), anzahl }).collect();
        (menge, aus)
    }
}
