//! Reisen auf der Landkarte (0.6.21): Wege, Reisearten, Dauer, Ankunft.
//!
//! Die Spielleitung klickt Stationen an, die App rechnet Kilometer und Tage.
//! Einen Weg sucht sie nicht: Zwischen zwei Stationen muss einer eingetragen
//! sein. Nur wer fliegt, kommt auch ohne aus; dann misst sie die Luftlinie auf
//! dem Bild und nennt sie geschätzt.
//!
//! Alles hier ist geheim. Nichts davon steht in der
//! [`Kartensicht`](crate::karte::Kartensicht), und Reisen speichert die App
//! gar nicht: Übrig bleibt höchstens ein Termin.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bogen::{Weitere, leer, teil};
use crate::bruch::Bruch;
use crate::kalender::Kalender;
use crate::karte::{GANZ, Karte, Ort};
use crate::machtapparat::{tag, verschoben};

/// Worauf man reist, mit dem Wort für die Anzeige.
pub const WEGARTEN: [(&str, &str); 6] = [("strasse", "Straße"), ("pfad", "Pfad"), ("gebirge", "Gebirge"), ("wasserweg", "Wasserweg"), ("see", "See"), ("luft", "Luft")];

teil!(
    /// Ein Weg zwischen zwei Orten. Er gilt in beide Richtungen.
    Weg {
        id: String,
        kennung: String,
        /// Kennung oder `id` eines Orts.
        von: String,
        nach: String,
        km: i64,
        /// Eine aus [`WEGARTEN`].
        art: String,
        notiz: String,
    }
);

teil!(
    /// Wie jemand reist, in Kilometern am Tag. 0 heißt: geht dort nicht.
    Reiseart {
        id: String,
        kennung: String,
        name: String,
        strasse: i64,
        pfad: i64,
        gebirge: i64,
        wasserweg: i64,
        see: i64,
        luft: i64,
    }
);

teil!(
    /// Tage, die unterwegs dazukommen können.
    Zuschlag {
        id: String,
        kennung: String,
        name: String,
        wann: String,
        tage: i64,
    }
);

impl Reiseart {
    /// Kilometer am Tag auf dieser Art Weg.
    pub fn tempo(&self, art: &str) -> i64 {
        match art {
            "strasse" => self.strasse,
            "pfad" => self.pfad,
            "gebirge" => self.gebirge,
            "wasserweg" => self.wasserweg,
            "see" => self.see,
            "luft" => self.luft,
            _ => 0,
        }
        .max(0)
    }
}

/// Ob ein Weg diesen Ort meint.
fn meint(o: &Ort, wer: &str) -> bool {
    !wer.is_empty() && (o.id == wer || o.kennung == wer)
}

pub(crate) fn ort<'a>(k: &'a Karte, wer: &str) -> Option<&'a Ort> {
    k.orte.iter().find(|o| meint(o, wer))
}

/// Das andere Ende, wenn der Weg hier beginnt oder aufhört.
fn anderes<'a>(k: &'a Karte, w: &Weg, hier: &Ort) -> Option<&'a Ort> {
    let (a, b) = (ort(k, &w.von)?, ort(k, &w.nach)?);
    if a.id == b.id { None } else if a.id == hier.id { Some(b) } else if b.id == hier.id { Some(a) } else { None }
}

fn weganzeige(art: &str) -> &str {
    WEGARTEN.iter().find(|(w, _)| *w == art).map_or("diesem Weg", |(_, a)| a)
}

/// Liegt der Ort in einem Kästchen, das nicht zum Maßstab der Karte gehört?
fn im_kaestchen(k: &Karte, o: &Ort) -> bool {
    k.provinzen.iter().any(|p| p.kaestchen && !o.provinz.is_empty() && (p.id == o.provinz || p.kennung == o.provinz))
}

/// Die Luftlinie, auf 10 km gerundet. `hoehe` ist die Höhe des Bildes, wenn
/// seine Breite 1 ist.
fn luftlinie(k: &Karte, a: &Ort, b: &Ort, hoehe: f64) -> Option<i64> {
    if k.breite_km <= 0 || !hoehe.is_finite() || hoehe <= 0.0 || im_kaestchen(k, a) || im_kaestchen(k, b) {
        return None;
    }
    let (dx, dy) = ((a.x - b.x) as f64 / GANZ as f64, (a.y - b.y) as f64 / GANZ as f64 * hoehe);
    Some(((dx.hypot(dy) * k.breite_km as f64 / 10.0).round() as i64 * 10).max(10))
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Etappenwunsch {
    pub von: String,
    pub nach: String,
    /// `id` der Reiseart.
    pub art: String,
    /// `id` des Wegs, wenn es mehrere gibt. Sonst nimmt die App den schnellsten.
    pub weg: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Reisewunsch {
    pub aufbruch: String,
    pub etappen: Vec<Etappenwunsch>,
    /// Die `id`s der angehakten Zuschläge.
    pub zuschlaege: Vec<String>,
    /// Die Höhe des Kartenbilds, wenn seine Breite 1 ist.
    pub hoehe: f64,
}

/// Ein Weg, der für eine Etappe in Frage kommt.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Wegwahl {
    pub weg: String,
    pub name: String,
    pub km: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Etappe {
    pub von: String,
    pub nach: String,
    /// Leer bei einer gemessenen Luftlinie.
    pub weg: String,
    pub wegart: String,
    pub km: i64,
    /// Selbst auf dem Bild gemessen.
    pub geschaetzt: bool,
    /// So lange dauert sie genau, etwa „3,4“.
    pub tage: String,
    pub auswahl: Vec<Wegwahl>,
    pub fehler: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Reise {
    pub etappen: Vec<Etappe>,
    pub km: i64,
    pub geschaetzt: bool,
    /// Fehlt, solange eine Etappe nicht geht.
    pub tage: Option<i64>,
    pub ankunft: String,
    /// Warum es keinen Ankunftstag gibt.
    pub fehler: String,
}

fn als_tage(b: Bruch) -> String {
    let zehntel = b.mal(Bruch::ganz(10)).map_or(0, Bruch::aufgerundet);
    if zehntel % 10 == 0 { (zehntel / 10).to_string() } else { format!("{},{}", zehntel / 10, zehntel % 10) }
}

fn etappe(k: &Karte, w: &Etappenwunsch, hoehe: f64) -> (Etappe, Option<(String, Bruch)>) {
    let mut aus = Etappe::default();
    let (Some(a), Some(b)) = (ort(k, &w.von), ort(k, &w.nach)) else {
        aus.fehler = "Ein Ort dieser Etappe ist nicht mehr auf der Karte.".into();
        return (aus, None);
    };
    (aus.von, aus.nach) = (a.name.clone(), b.name.clone());
    let Some(art) = k.reisearten.iter().find(|r| r.id == w.art) else {
        aus.fehler = "Wähle eine Reiseart.".into();
        return (aus, None);
    };
    let direkte: Vec<&Weg> = k.wege.iter().filter(|x| x.km > 0 && anderes(k, x, a).is_some_and(|z| z.id == b.id)).collect();
    let mut moeglich: Vec<(&Weg, Bruch)> = direkte.iter().filter_map(|x| Some((*x, Bruch::neu(x.km, art.tempo(&x.art)).filter(|_| art.tempo(&x.art) > 0)?))).collect();
    moeglich.sort_by(|a, b| a.1.cmp(&b.1));
    aus.auswahl = moeglich.iter().map(|(x, _)| Wegwahl { weg: x.id.clone(), name: weganzeige(&x.art).into(), km: x.km }).collect();
    if let Some((x, tage)) = moeglich.iter().find(|(x, _)| x.id == w.weg).or(moeglich.first()) {
        (aus.weg, aus.wegart, aus.km, aus.tage) = (x.id.clone(), x.art.clone(), x.km, als_tage(*tage));
        return (aus, Some((art.id.clone(), *tage)));
    }
    if art.luft > 0 {
        if let Some((km, tage)) = luftlinie(k, a, b, hoehe).and_then(|km| Some((km, Bruch::neu(km, art.luft)?))) {
            (aus.wegart, aus.km, aus.tage, aus.geschaetzt) = ("luft".into(), km, als_tage(tage), true);
            return (aus, Some((art.id.clone(), tage)));
        }
        aus.fehler = if im_kaestchen(k, a) || im_kaestchen(k, b) {
            format!("Zwischen {} und {} lässt sich nichts messen: Ein Ort liegt in einem eigenen Kästchen der Karte. Trag einen Weg ein.", a.name, b.name)
        } else {
            "Die App kann nicht messen, solange die Breite der Karte in Kilometern fehlt. Trag sie oder einen Weg ein.".into()
        };
        return (aus, None);
    }
    aus.fehler = if direkte.is_empty() {
        format!("Zwischen {} und {} ist kein Weg eingetragen. Klick eine Station dazwischen an oder trag den Weg ein.", a.name, b.name)
    } else {
        let mut arten: Vec<&str> = direkte.iter().map(|x| weganzeige(&x.art)).collect();
        arten.dedup();
        format!("{} kommt hier nicht voran. Zwischen {} und {} gibt es nur: {}.", art.name, a.name, b.name, arten.join(", "))
    };
    (aus, None)
}

/// Rechnet eine Reise durch. Die Tage je Reiseart werden addiert und dann
/// aufgerundet. Ändert nichts.
pub fn reise(k: &Karte, w: &Reisewunsch, kal: Option<&Kalender>) -> Reise {
    let mut aus = Reise::default();
    let mut je_art: BTreeMap<String, Bruch> = BTreeMap::new();
    let mut ganz = !w.etappen.is_empty();
    for e in &w.etappen {
        let (e, dauer) = etappe(k, e, w.hoehe);
        match dauer.and_then(|(art, t)| Some((je_art.get(&art).copied().unwrap_or(Bruch::NULL).plus(t)?, art))) {
            Some((t, art)) => drop(je_art.insert(art, t)),
            None => ganz = false,
        }
        aus.km += e.km;
        aus.geschaetzt |= e.geschaetzt;
        aus.etappen.push(e);
    }
    if !ganz {
        return aus;
    }
    let dazu: i64 = k.zuschlaege.iter().filter(|z| w.zuschlaege.contains(&z.id)).map(|z| z.tage.max(0)).sum();
    let tage = je_art.values().map(|t| t.aufgerundet()).sum::<i64>() + dazu;
    aus.tage = Some(tage);
    match kal {
        None => aus.fehler = "In deinem Wiki gibt es noch keinen Kalender. Ohne ihn kennt die App keinen Ankunftstag.".into(),
        Some(_) if w.aufbruch.trim().is_empty() => aus.fehler = "Trag den Tag des Aufbruchs ein.".into(),
        Some(kal) => match tag(kal, &w.aufbruch).and_then(|_| verschoben(kal, &w.aufbruch, tage)) {
            Ok(a) => aus.ankunft = a,
            Err(e) => aus.fehler = e,
        },
    }
    aus
}

/// Wohin es von einem Ort aus direkt geht, und wie lange je Reiseart.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Ziel {
    pub weg: String,
    pub ort: String,
    pub name: String,
    pub wegart: String,
    pub km: i64,
    /// Name der Reiseart und volle Tage, die schnellste zuerst.
    pub tage: Vec<(String, i64)>,
}

pub fn ziele(k: &Karte, von: &str) -> Vec<Ziel> {
    let Some(hier) = ort(k, von) else { return vec![] };
    let mut aus: Vec<Ziel> = k
        .wege
        .iter()
        .filter(|w| w.km > 0)
        .filter_map(|w| {
            let dort = anderes(k, w, hier)?;
            let mut tage: Vec<(String, i64)> = k.reisearten.iter().filter_map(|r| Some((r.name.clone(), Bruch::neu(w.km, r.tempo(&w.art)).filter(|_| r.tempo(&w.art) > 0)?.aufgerundet()))).collect();
            tage.sort_by_key(|(_, t)| *t);
            Some(Ziel { weg: w.id.clone(), ort: dort.id.clone(), name: dort.name.clone(), wegart: weganzeige(&w.art).into(), km: w.km, tage })
        })
        .collect();
    aus.sort_by(|a, b| (a.name.to_lowercase(), a.km).cmp(&(b.name.to_lowercase(), b.km)));
    aus
}

#[cfg(test)]
#[path = "reise_tests.rs"]
mod tests;
