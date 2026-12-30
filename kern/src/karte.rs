//! Die Landkarte einer Kampagne (0.6.20).
//!
//! Ein Bild, darüber Provinzen mit ihren Besitzern, Orte und Figuren. Alles
//! liegt an der Kampagne. Jede zeigt höchstens eine Karte; gespeichert ist es
//! eine Liste, damit später eine zweite möglich ist.
//!
//! **Orte auf dem Bild** stehen in Hundertsteln eines Prozents von links oben,
//! also von 0 bis [`GANZ`]. So passen sie zu jeder Größe des Bildes.
//!
//! **Was Spieler sehen.** Zu ihnen geht nur [`Kartensicht`], Feld für Feld
//! gebaut. Alles ist verdeckt, bis die Spielleitung es öffnet, auch die Karte
//! selbst. Ein Besitzer heißt dort nach seiner Stelle auf der Karte, nie nach
//! seiner Kennung hier: Sonst ließe sich ein Unbekannter wiedererkennen.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::bogen::{Weitere, leer, teil};
use crate::reise::{Reiseart, Weg, Zuschlag};

/// Die ganze Breite oder Höhe des Bildes.
pub const GANZ: i64 = 10_000;
/// So heißt für Spieler ein Besitzer, den sie nicht kennen.
pub const UNBEKANNT: &str = "?";
/// Die Arten von Orten. Zu jeder gehört ein Zeichen.
pub const ORTSARTEN: [&str; 6] = ["hauptstadt", "stadt", "hafen", "festung", "dorf", "sonstiges"];

teil!(
    /// Wem Provinzen gehören.
    Besitzer {
        id: String,
        kennung: String,
        name: String,
        /// `#rrggbb`
        farbe: String,
        wappen: String,
        /// Die Spieler wissen nicht, wer das ist: Sie sehen ein Fragezeichen.
        unbekannt: bool,
        /// Was sie dann statt des Wappens sehen.
        wappen_spieler: String,
        /// Kennung seiner Fraktion. Geheim.
        fraktion: String,
    }
);

teil!(
    Provinz {
        id: String,
        kennung: String,
        name: String,
        /// Die `id` eines [`Besitzer`]s, leer für niemanden.
        besitzer: String,
        /// Je Fläche ein Ring aus Punkten, als `x,y x,y …`.
        umriss: Vec<String>,
        /// Kennungen der angrenzenden Provinzen.
        nachbarn: Vec<String>,
        landschaft: String,
        bedeutung: String,
        /// Sie liegt in einem eigenen Kästchen, das nicht zum Maßstab der
        /// Karte gehört (0.6.21). Nur für die Spielleitung.
        kaestchen: bool,
        offen: bool,
        /// Nur für die Spielleitung.
        notiz: String,
    }
);

teil!(
    Ort {
        id: String,
        kennung: String,
        name: String,
        /// Eine aus [`ORTSARTEN`].
        art: String,
        /// Kennung oder `id` der Provinz, in der er liegt.
        provinz: String,
        /// 0 heißt unbekannt.
        einwohner: i64,
        /// Je Zeile einer.
        stichpunkte: String,
        /// Als `Arbeitsbereich/Kennung`.
        artikel: String,
        x: i64,
        y: i64,
        offen: bool,
        /// Nur für die Spielleitung.
        notiz: String,
    }
);

teil!(
    /// Eine Figur auf der Karte. Sie steht, wo die Spielleitung sie hinsetzt.
    Pin {
        id: String,
        kennung: String,
        name: String,
        bild: String,
        x: i64,
        y: i64,
        offen: bool,
        /// Nur für die Spielleitung.
        notiz: String,
    }
);

teil!(
    /// Das Zeichen einer Art von Orten. Die `id` ist die Art.
    Ortszeichen {
        id: String,
        bild: String,
    }
);

teil!(
    /// Eine Provinz wechselte den Besitzer. Nur für die Spielleitung.
    Wechsel {
        id: String,
        am: i64,
        /// Der Tag der Handlung, wie er da in der Kampagne stand.
        tag: String,
        provinz: String,
        von: String,
        nach: String,
    }
);

teil!(
    Karte {
        id: String,
        name: String,
        bild: String,
        breite_km: i64,
        /// Ob Spieler mit einem Platz sie sehen.
        offen: bool,
        ortszeichen: Vec<Ortszeichen>,
        kartenbesitzer: Vec<Besitzer>,
        provinzen: Vec<Provinz>,
        orte: Vec<Ort>,
        pins: Vec<Pin>,
        wechsel: Vec<Wechsel>,
        /// Wege, Tempo und Zuschläge (0.6.21). Nur für die Spielleitung.
        wege: Vec<Weg>,
        reisearten: Vec<Reiseart>,
        zuschlaege: Vec<Zuschlag>,
    }
);

impl Karte {
    /// Alle Bilder, die sie nennt.
    pub(crate) fn dateien(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.bild)
            .chain(self.ortszeichen.iter().map(|z| &z.bild))
            .chain(self.kartenbesitzer.iter().flat_map(|b| [&b.wappen, &b.wappen_spieler]))
            .chain(self.pins.iter().map(|p| &p.bild))
    }

    /// Dieselben Stellen, zum Umbenennen.
    pub(crate) fn dateien_mut(&mut self) -> impl Iterator<Item = &mut String> {
        std::iter::once(&mut self.bild)
            .chain(self.ortszeichen.iter_mut().map(|z| &mut z.bild))
            .chain(self.kartenbesitzer.iter_mut().flat_map(|b| [&mut b.wappen, &mut b.wappen_spieler]))
            .chain(self.pins.iter_mut().map(|p| &mut p.bild))
    }
}

// ---------- Umrisse ----------

/// Macht aus Punkten in Prozent einen Ring. `None`, wenn es keine Fläche ist
/// oder ein Punkt neben dem Bild liegt.
pub fn ring(punkte: &[(f64, f64)]) -> Option<String> {
    let gut = |p: &f64| p.is_finite() && (0.0..=100.0).contains(p);
    if punkte.len() < 3 || !punkte.iter().all(|(x, y)| gut(x) && gut(y)) {
        return None;
    }
    Some(punkte.iter().map(|(x, y)| format!("{},{}", hundertstel(*x), hundertstel(*y))).collect::<Vec<_>>().join(" "))
}

pub fn hundertstel(prozent: f64) -> i64 {
    ((prozent * 100.0).round() as i64).clamp(0, GANZ)
}

/// Die Punkte eines Rings, wieder in Prozent.
pub fn punkte(ring: &str) -> Vec<(f64, f64)> {
    ring.split(' ').filter_map(|p| p.split_once(',')).filter_map(|(x, y)| Some((x.parse::<i64>().ok()? as f64 / 100.0, y.parse::<i64>().ok()? as f64 / 100.0))).collect()
}

// ---------- Was ein Spieler sieht ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Besitzersicht {
    pub id: String,
    pub name: String,
    pub farbe: String,
    pub wappen: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Provinzsicht {
    pub id: String,
    pub name: String,
    pub besitzer: String,
    pub umriss: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ortsicht {
    pub id: String,
    pub name: String,
    pub art: String,
    /// Fehlt, wenn sie unbekannt ist.
    #[serde(skip_serializing_if = "leer")]
    pub einwohner: i64,
    #[serde(skip_serializing_if = "leer")]
    pub stichpunkte: String,
    #[serde(skip_serializing_if = "leer")]
    pub artikel: String,
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pinsicht {
    pub id: String,
    pub name: String,
    pub bild: String,
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zeichensicht {
    pub id: String,
    pub bild: String,
}

/// Eine Karte, wie sie zu einem Spieler geht.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kartensicht {
    pub id: String,
    pub name: String,
    pub bild: String,
    pub ortszeichen: Vec<Zeichensicht>,
    pub kartenbesitzer: Vec<Besitzersicht>,
    pub provinzen: Vec<Provinzsicht>,
    pub orte: Vec<Ortsicht>,
    pub pins: Vec<Pinsicht>,
}

impl Kartensicht {
    pub(crate) fn dateien(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.bild).chain(self.ortszeichen.iter().map(|z| &z.bild)).chain(self.kartenbesitzer.iter().map(|b| &b.wappen)).chain(self.pins.iter().map(|p| &p.bild))
    }
}

/// Was ein Spieler von dieser Karte bekommt. `None`, solange sie verdeckt ist.
/// `artikel` liefert einen Verweis nur, wenn er den Artikel sehen darf.
pub fn sicht(k: &Karte, artikel: &dyn Fn(&str) -> String) -> Option<Kartensicht> {
    if !k.offen || k.verdeckt {
        return None;
    }
    let mut besitzer: Vec<(&str, Besitzersicht)> = vec![];
    let mut provinzen = vec![];
    for p in k.provinzen.iter().filter(|p| p.offen && !p.verdeckt) {
        // Nur wer eine sichtbare Provinz hält, kommt vor.
        let bei = match k.kartenbesitzer.iter().find(|b| b.id == p.besitzer && !b.verdeckt) {
            None => String::new(),
            Some(b) => match besitzer.iter().find(|(id, _)| *id == b.id) {
                Some((_, s)) => s.id.clone(),
                None => {
                    let id = format!("b{}", besitzer.len() + 1);
                    let (name, wappen) = if b.unbekannt { (UNBEKANNT, &b.wappen_spieler) } else { (b.name.as_str(), &b.wappen) };
                    besitzer.push((&b.id, Besitzersicht { id: id.clone(), name: name.into(), farbe: b.farbe.clone(), wappen: wappen.clone() }));
                    id
                }
            },
        };
        provinzen.push(Provinzsicht { id: p.id.clone(), name: p.name.clone(), besitzer: bei, umriss: p.umriss.clone() });
    }
    let orte: Vec<Ortsicht> = k
        .orte
        .iter()
        .filter(|o| o.offen && !o.verdeckt)
        .map(|o| Ortsicht { id: o.id.clone(), name: o.name.clone(), art: o.art.clone(), einwohner: o.einwohner.max(0), stichpunkte: o.stichpunkte.clone(), artikel: artikel(&o.artikel), x: o.x, y: o.y })
        .collect();
    // Schon das Zeichen einer Art verriete, dass es so einen Ort gibt.
    let arten: BTreeSet<&str> = orte.iter().map(|o| o.art.as_str()).collect();
    Some(Kartensicht {
        id: k.id.clone(),
        name: k.name.clone(),
        bild: k.bild.clone(),
        ortszeichen: k.ortszeichen.iter().filter(|z| arten.contains(z.id.as_str())).map(|z| Zeichensicht { id: z.id.clone(), bild: z.bild.clone() }).collect(),
        kartenbesitzer: besitzer.into_iter().map(|(_, s)| s).collect(),
        provinzen,
        pins: k.pins.iter().filter(|p| p.offen && !p.verdeckt).map(|p| Pinsicht { id: p.id.clone(), name: p.name.clone(), bild: p.bild.clone(), x: p.x, y: p.y }).collect(),
        orte,
    })
}

#[cfg(test)]
#[path = "karte_tests.rs"]
mod tests;
