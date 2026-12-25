//! Kalender der Spielwelt: ihre Regeln, ein gemeinsamer Tageszähler und die
//! Umrechnung zwischen ihnen.
//!
//! Jeder Tag der Welt hat eine **Tageszahl**. Die Tageszahl 0 ist der erste
//! Tag des Jahres 1 im Grundkalender, also in einem Kalender ohne
//! `beginnt`. Jeder andere Kalender sagt mit `beginnt`, auf welchen Tag eines
//! anderen Kalenders sein eigener erster Tag des Jahres 1 fällt. Daraus ergibt
//! sich, wie seine Tage gezählt werden; umgerechnet wird immer über die
//! Tageszahl.
//!
//! Ein Kalender zählt entweder **rückwärts** wie der Augustiuskalender: Auf
//! das Jahr 1 vor der Zeitenwende folgt das Jahr 1 danach, ein Jahr 0 gibt es
//! nicht. Oder er zählt nur **vorwärts** ab seinem ersten gültigen Tag und
//! kennt nichts davor. Ein vorwärts zählender Kalender darf in **Epochen**
//! gleicher Länge zählen: Das Jahr 3001 heißt dann „1 2E“.
//!
//! Die Regeln stehen im Kopf des Kalenderartikels unter `kalender`. Fehlen
//! sie, liest die App einen Kalender aus Kanka aus seinen Kanka-Daten.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::kennung::Kennung;
use crate::zeit::Weltdatum;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Monat {
    pub name: String,
    pub tage: u16,
    /// Farbe des Monats in der Kalenderansicht (ein CSS-Farbwert).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub farbe: Option<String>,
}

/// Ein Mond. Er ist voll, wenn seit dem 1. Tag des Jahres 1 seines
/// Kalenders (plus `versatz` Tage) ein Vielfaches seines Zyklus vergangen ist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mond {
    pub name: String,
    /// Tage von Vollmond zu Vollmond.
    pub zyklus: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub farbe: Option<String>,
    #[serde(default, skip_serializing_if = "ist_null_i64")]
    pub versatz: i64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nur_spielleitung: bool,
    /// Spieler und Gruppen, die den geheimen Mond trotzdem sehen (Schritt 9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freigabe: Option<crate::sicht::Freigabe>,
    /// Ein Bild des Mondes im Medienordner; die Ansicht schneidet es rund aus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bild: Option<String>,
}

fn ist_null_i64(z: &i64) -> bool {
    *z == 0
}

/// Ein Fest, das am selben Tag des Jahres wiederkehrt: jedes Jahr oder in
/// einem eigenen Abstand (0.5.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fest {
    pub name: String,
    pub monat: u16,
    #[serde(default = "eins")]
    pub tag: u16,
    /// Wie viele Tage es dauert.
    #[serde(default = "eins", skip_serializing_if = "ist_eins")]
    pub tage: u16,
    /// Alle wie viele Jahre es wiederkehrt.
    #[serde(default = "eins_u32", skip_serializing_if = "ist_eins_u32")]
    pub alle_jahre: u32,
    /// Das Jahr, in dem es zum ersten Mal ist. Davor steht es in keinem Jahr.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ab: Option<Weltdatum>,
    /// Das Jahr, nach dem es das Fest nicht mehr gibt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bis: Option<Weltdatum>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nur_spielleitung: bool,
    /// Spieler und Gruppen, die das geheime Fest trotzdem sehen (Schritt 9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freigabe: Option<crate::sicht::Freigabe>,
}

fn eins_u32() -> u32 {
    1
}

fn ist_eins_u32(z: &u32) -> bool {
    *z == 1
}

fn ist_eins(z: &u16) -> bool {
    *z == 1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Jahreszeit {
    pub name: String,
    /// Monat und Tag, an dem sie beginnt.
    pub monat: u16,
    #[serde(default = "eins")]
    pub tag: u16,
}

fn eins() -> u16 {
    1
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Zaehlung {
    /// Jahre vor und nach der Zeitenwende, ohne Jahr 0.
    #[default]
    Rueckwaerts,
    /// Nur Jahre ab dem ersten gültigen Tag.
    Vorwaerts,
}

/// Der Tag eines anderen Kalenders, auf den der erste Tag des Jahres 1 fällt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bezugstag {
    pub kalender: Kennung,
    pub datum: Weltdatum,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Epochen {
    /// Jahre je Epoche.
    pub jahre: u32,
    /// Was hinter der Nummer der Epoche steht, etwa „E“ für „3E“.
    #[serde(default = "epochenzeichen")]
    pub zeichen: String,
    /// Die Epoche eines Datums, bei dem keine dasteht.
    #[serde(default = "eins")]
    pub ohne_angabe: u16,
}

fn epochenzeichen() -> String {
    "E".into()
}

/// Jahresnamen, die sich wiederholen: „Jahr der Ernte, Jahr der Sonne, …“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rhythmus {
    pub name: String,
    pub jahre: Vec<String>,
    /// Das Jahr, das den ersten Namen trägt.
    #[serde(default = "eins_i32")]
    pub ab: i32,
    /// Steht unter dem Namen von Charakteren bei Geburt und Tod.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unter_namen: bool,
}

fn eins_i32() -> i32 {
    1
}

/// Die Regeln eines Kalenders, wie sie im Kopf des Kalenderartikels stehen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kalenderregeln {
    pub monate: Vec<Monat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wochentage: Vec<String>,
    /// Der Wochentag (ab 0) des ersten Tages im Jahr 1.
    #[serde(default, skip_serializing_if = "ist_null")]
    pub erster_wochentag: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jahreszeiten: Vec<Jahreszeit>,
    /// Namen einzelner Jahre, etwa „Siegesjahr“.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", deserialize_with = "jahresnamen_lesen")]
    pub jahresnamen: BTreeMap<i32, String>,
    #[serde(default)]
    pub zaehlung: Zaehlung,
    /// Nur beim Vorwärtszählen: der früheste gültige Tag. Ohne Angabe der
    /// erste Tag des Jahres 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erster_tag: Option<Weltdatum>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beginnt: Option<Bezugstag>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epochen: Option<Epochen>,
    /// Wie ein Jahr geschrieben wird, `{}` steht für die Zahl.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jahr: Option<String>,
    /// Wie ein Jahr vor der Zeitenwende geschrieben wird.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jahr_vor: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rhythmen: Vec<Rhythmus>,
    /// Die Monde der Welt. Sie stehen beim Grundkalender und gelten für alle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub monde: Vec<Mond>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feste: Vec<Fest>,
    /// Bilder hinter der Jahres- und der Monatsansicht, im Medienordner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bild_jahr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bild_monat: Option<String>,
}

/// Jahresnamen; die Jahre dürfen als Text dastehen, wie YAML und JSON sie
/// als Schlüssel schreiben.
fn jahresnamen_lesen<'de, D: serde::Deserializer<'de>>(d: D) -> Result<BTreeMap<i32, String>, D::Error> {
    let roh = BTreeMap::<String, String>::deserialize(d)?;
    roh.into_iter().map(|(k, v)| k.trim().parse::<i32>().map(|j| (j, v)).map_err(|_| serde::de::Error::custom(format!("„{k}“ ist kein Jahr")))).collect()
}

fn ist_null(z: &usize) -> bool {
    *z == 0
}

impl Kalenderregeln {
    /// Liest die Regeln aus dem Kopf eines Artikels: aus `kalender`, sonst aus
    /// den Kanka-Daten eines Kalenders.
    pub fn aus_kopf(weitere: &serde_json::Map<String, Value>, herkunft: &serde_json::Map<String, Value>) -> Option<Self> {
        if let Some(w) = weitere.get("kalender") {
            return serde_json::from_value(w.clone()).ok();
        }
        herkunft.get("daten").filter(|d| ist_kanka_kalender(d)).map(Self::aus_kanka)
    }

    /// Ein Kalender aus Kanka: Monate, Wochentage, Jahreszeiten und
    /// Jahresnamen. Er zählt rückwärts und beginnt am Tag des Grundkalenders.
    pub fn aus_kanka(daten: &Value) -> Self {
        let text = |v: &Value| v.as_str().unwrap_or_default().trim().to_string();
        let monate = daten["months"]
            .as_array()
            .map(|m| m.iter().map(|x| Monat { name: text(&x["name"]), tage: x["length"].as_u64().unwrap_or(0).min(10_000) as u16, farbe: None }).collect())
            .unwrap_or_default();
        let wochentage = daten["weekdays"].as_array().map(|w| w.iter().map(text).collect()).unwrap_or_default();
        let jahreszeiten = daten["seasons"]
            .as_array()
            .map(|j| {
                j.iter()
                    .map(|x| Jahreszeit {
                        name: text(&x["name"]),
                        monat: x["month"].as_u64().unwrap_or(1).max(1) as u16,
                        tag: x["day"].as_u64().unwrap_or(1).max(1) as u16,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let jahresnamen = daten["years"]
            .as_object()
            .map(|j| j.iter().filter_map(|(k, v)| Some((k.trim().parse::<i32>().ok()?, text(v)))).filter(|(_, n)| !n.is_empty()).collect())
            .unwrap_or_default();
        let monde = daten["moons"]
            .as_array()
            .map(|m| {
                m.iter()
                    .filter_map(|x| {
                        let zyklus = x["fullmoon"].as_u64().or_else(|| x["fullmoon"].as_str()?.trim().parse().ok())?;
                        Some(Mond {
                            name: text(&x["name"]),
                            zyklus: zyklus.min(u64::from(u32::MAX)) as u32,
                            farbe: Some(text(&x["colour"])).filter(|f| !f.is_empty()),
                            versatz: x["offset"].as_i64().unwrap_or(0),
                            nur_spielleitung: false,
                            freigabe: None,
                            bild: None,
                        })
                    })
                    .filter(|m| m.zyklus > 0 && !m.name.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        Self { monate, wochentage, jahreszeiten, jahresnamen, monde, ..Default::default() }
    }

    /// Was an den Regeln nicht stimmt, in Worten.
    pub fn maengel(&self) -> Vec<String> {
        let mut aus = Vec::new();
        if self.monate.is_empty() {
            aus.push("Der Kalender braucht mindestens einen Monat.".into());
        }
        for (i, m) in self.monate.iter().enumerate() {
            if m.name.trim().is_empty() {
                aus.push(format!("Monat {} hat keinen Namen.", i + 1));
            }
            if m.tage == 0 {
                aus.push(format!("Monat {} hat keine Tage.", i + 1));
            }
        }
        if !self.wochentage.is_empty() && self.erster_wochentag >= self.wochentage.len() {
            aus.push("Den gewählten ersten Wochentag gibt es nicht.".into());
        }
        for j in &self.jahreszeiten {
            if !self.gibt_es(j.monat, j.tag) {
                aus.push(format!("Die Jahreszeit „{}“ beginnt an einem Tag, den es nicht gibt.", j.name));
            }
        }
        if let Some(e) = &self.epochen {
            if e.jahre == 0 {
                aus.push("Eine Epoche braucht mindestens ein Jahr.".into());
            }
            if e.ohne_angabe == 0 {
                aus.push("Die Epoche für Daten ohne Angabe muss 1 oder mehr sein.".into());
            }
        }
        for m in &self.monde {
            if m.name.trim().is_empty() {
                aus.push("Ein Mond hat keinen Namen.".into());
            }
            if m.zyklus == 0 {
                aus.push(format!("Der Mond „{}“ braucht einen Zyklus von mindestens einem Tag.", m.name));
            }
        }
        for f in &self.feste {
            if f.name.trim().is_empty() {
                aus.push("Ein Fest hat keinen Namen.".into());
            }
            if !self.gibt_es(f.monat, f.tag) {
                aus.push(format!("Das Fest „{}“ beginnt an einem Tag, den es nicht gibt.", f.name));
            }
            if f.tage == 0 {
                aus.push(format!("Das Fest „{}“ dauert keinen Tag.", f.name));
            }
            if f.alle_jahre == 0 {
                aus.push(format!("Das Fest „{}“ braucht einen Abstand von mindestens einem Jahr.", f.name));
            }
            if f.alle_jahre > 1 && f.ab.is_none() {
                aus.push(format!("Beim Fest „{}“ fehlt das Jahr, in dem es zum ersten Mal ist. Davon zählt die App alle {} Jahre weiter.", f.name, f.alle_jahre));
            }
            let zaehler = Kalender::neu(None, "", Self { epochen: self.epochen.clone(), zaehlung: self.zaehlung, ..Self::default() });
            for d in f.ab.iter().chain(&f.bis) {
                if d.monat.is_some() {
                    aus.push(format!("Beim Fest „{}“ gehört zum ersten und letzten Mal nur ein Jahr, kein ganzes Datum.", f.name));
                }
                if d.jahr == 0 && zaehler.rueckwaerts() {
                    aus.push(format!("Beim Fest „{}“ steht das Jahr 0, das es in diesem Kalender nicht gibt.", f.name));
                }
            }
            if let (Some(ab), Some(bis)) = (&f.ab, &f.bis)
                && zaehler.jahr_von(bis) < zaehler.jahr_von(ab)
            {
                aus.push(format!("Das Fest „{}“ endet, bevor es zum ersten Mal ist.", f.name));
            }
        }
        for r in &self.rhythmen {
            if r.jahre.iter().all(|j| j.trim().is_empty()) {
                aus.push(format!("Der Jahresrhythmus „{}“ hat keine Jahresnamen.", r.name));
            }
        }
        if self.rhythmen.iter().filter(|r| r.unter_namen).count() > 1 {
            aus.push("Nur ein Jahresrhythmus kann unter dem Namen stehen.".into());
        }
        aus
    }

    fn gibt_es(&self, monat: u16, tag: u16) -> bool {
        monat >= 1 && tag >= 1 && self.monate.get(usize::from(monat) - 1).is_some_and(|m| tag <= m.tage)
    }
}

/// Ein Kalender aus einer Kalender-Datei: Regeln und wahlweise ein neuer Name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kalendervorlage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(flatten)]
    pub regeln: Kalenderregeln,
}

/// Liest aus einer Kalender-Datei (YAML) den Eintrag eines Kalenders: unter
/// seiner Kennung oder seinem bisherigen Namen. Keiner, wenn er fehlt.
pub fn aus_datei(text: &str, kennung: &str, titel: &str) -> Result<Option<Kalendervorlage>, String> {
    let wurzel: Value = serde_saphyr::from_str(text).map_err(|f| format!("Die Kalender-Datei ist nicht lesbar: {f}"))?;
    let Some(alle) = wurzel.as_object() else {
        return Err("Die Kalender-Datei braucht je Kalender einen Abschnitt mit seiner Kennung oder seinem Namen.".into());
    };
    let gleich = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
    let Some(eintrag) = alle.iter().find(|(k, _)| gleich(k, kennung)).or_else(|| alle.iter().find(|(k, _)| gleich(k, titel))).map(|(_, v)| v) else {
        return Ok(None);
    };
    serde_json::from_value(eintrag.clone()).map(Some).map_err(|f| format!("Der Abschnitt zu „{titel}“ ist nicht lesbar: {f}"))
}

/// Ob Kanka-Daten die eines Kalenders sind: Sie haben Monate.
pub fn ist_kanka_kalender(daten: &Value) -> bool {
    daten["months"].is_array()
}

/// Ein Kalender, bereit zum Rechnen.
#[derive(Debug, Clone, PartialEq)]
pub struct Kalender {
    pub kennung: Option<Kennung>,
    pub name: String,
    pub regeln: Kalenderregeln,
    /// Die Tageszahl des ersten Tages im Jahr 1.
    pub null: i64,
}

/// Ein Kalender, umgerechnet auf einen Tag oder eine Spanne.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Umrechnung {
    pub kalender: String,
    pub kennung: Option<String>,
    pub text: String,
    pub wochentag: Option<String>,
    pub jahreszeit: Option<String>,
    /// Der Name des Jahres, etwa „Siegesjahr“.
    pub jahresname: Option<String>,
    /// Die Jahresrhythmen: „Tierkreis: Jahr des Drachen“.
    pub rhythmen: Vec<String>,
}

impl Kalender {
    pub fn neu(kennung: Option<Kennung>, name: impl Into<String>, regeln: Kalenderregeln) -> Self {
        Self { kennung, name: name.into(), regeln, null: 0 }
    }

    pub fn jahreslaenge(&self) -> i64 {
        self.regeln.monate.iter().map(|m| i64::from(m.tage)).sum::<i64>().max(1)
    }

    fn rueckwaerts(&self) -> bool {
        self.regeln.zaehlung == Zaehlung::Rueckwaerts
    }

    fn epochen(&self) -> Option<&Epochen> {
        self.regeln.epochen.as_ref().filter(|e| !self.rueckwaerts() && e.jahre > 0)
    }

    /// Das Jahr eines Datums durchgezählt, bei Epochen über alle Epochen.
    pub fn jahr_von(&self, d: &Weltdatum) -> i64 {
        match self.epochen() {
            Some(e) => (i64::from(d.epoche.unwrap_or(e.ohne_angabe).max(1)) - 1) * i64::from(e.jahre) + i64::from(d.jahr),
            None => i64::from(d.jahr),
        }
    }

    /// Fortlaufende Nummer eines Jahres: 0 ist das Jahr 1.
    pub fn index(&self, jahr: i64) -> i64 {
        if self.rueckwaerts() && jahr < 0 { jahr } else { jahr - 1 }
    }

    /// Ob ein Fest in dem Jahr mit dieser fortlaufenden Nummer ist. Gezählt
    /// wird über die Zeitenwende hinweg ohne Jahr 0 (0.5.3).
    pub fn ist_festjahr(&self, f: &Fest, index: i64) -> bool {
        let nummer = |d: &Weltdatum| self.index(self.jahr_von(d));
        let ab = f.ab.as_ref().map(nummer);
        ab.is_none_or(|a| index >= a)
            && f.bis.as_ref().map(nummer).is_none_or(|b| index <= b)
            && (index - ab.unwrap_or(0)).rem_euclid(i64::from(f.alle_jahre.max(1))) == 0
    }

    /// Wann ein Fest ab dem Tag `heute` wieder ist: das Jahr, und ob es gerade
    /// läuft. Ohne `heute` das erste Mal. Nichts, wenn es das Fest nicht mehr
    /// gibt (0.5.8).
    pub fn naechstes_fest(&self, f: &Fest, heute: Option<i64>) -> Option<(Weltdatum, bool)> {
        let nummer = |d: &Weltdatum| self.index(self.jahr_von(d));
        let abstand = i64::from(f.alle_jahre.max(1));
        let ab = f.ab.as_ref().map(nummer);
        let bis = f.bis.as_ref().map(nummer);
        let beginn = |i: i64| self.tageszahl_roh(self.jahr_aus_index(i), f.monat, f.tag);
        let ende = |i: i64| beginn(i) + i64::from(f.tage.max(1)) - 1;
        // Ein langes Fest kann schon im Vorjahr begonnen haben.
        let frueh = heute.map(|t| (t - self.null).div_euclid(self.jahreslaenge()) - 1 - i64::from(f.tage) / self.jahreslaenge());
        let erstes = self.erster_tag().map(|t| (t - self.null).div_euclid(self.jahreslaenge()));
        let start = [frueh, ab, erstes].into_iter().flatten().max().unwrap_or(0);
        let mut i = start + (ab.unwrap_or(0) - start).rem_euclid(abstand);
        while heute.is_some_and(|t| ende(i) < t) || self.erster_tag().is_some_and(|t| ende(i) < t) {
            i += abstand;
        }
        if bis.is_some_and(|b| i > b) {
            return None;
        }
        let jahr = i32::try_from(self.jahr_aus_index(i)).ok()?;
        let d = match self.epochen() {
            // Durchgezählt wieder in Epoche und Jahr der Epoche.
            Some(e) => {
                let (lang, voll) = (i64::from(e.jahre), i64::from(jahr) - 1);
                Weltdatum::jahr(i32::try_from(voll.rem_euclid(lang) + 1).ok()?).in_epoche(u16::try_from(voll.div_euclid(lang) + 1).ok())
            }
            None => Weltdatum::jahr(jahr),
        };
        Some((d, heute.is_some_and(|t| beginn(i) <= t)))
    }

    pub fn jahr_aus_index(&self, index: i64) -> i64 {
        if self.rueckwaerts() && index < 0 { index } else { index + 1 }
    }

    fn tage_vor(&self, monat: u16) -> i64 {
        self.regeln.monate.iter().take(usize::from(monat).saturating_sub(1)).map(|m| i64::from(m.tage)).sum()
    }

    /// Der erste Tag, den ein vorwärts zählender Kalender kennt.
    pub fn erster_tag(&self) -> Option<i64> {
        if self.rueckwaerts() {
            return None;
        }
        let d = self.regeln.erster_tag.unwrap_or(Weltdatum::tag(1, 1, 1).in_epoche(self.epochen().map(|_| 1)));
        Some(self.tageszahl_roh(self.jahr_von(&d), d.monat.unwrap_or(1), d.tag.unwrap_or(1)))
    }

    /// Die Tageszahl eines Tages, ohne Prüfung; `jahr` durchgezählt wie bei
    /// [`Kalender::jahr_von`].
    pub fn tageszahl_roh(&self, jahr: i64, monat: u16, tag: u16) -> i64 {
        self.null + self.index(jahr) * self.jahreslaenge() + self.tage_vor(monat) + i64::from(tag) - 1
    }

    /// Ob es das Datum in diesem Kalender gibt. Sonst sagt der Fehler, warum.
    pub fn pruefe(&self, d: &Weltdatum) -> Result<(), String> {
        if self.rueckwaerts() && d.jahr == 0 {
            return Err("Ein Jahr 0 gibt es nicht: Auf das Jahr 1 vor der Zeitenwende folgt das Jahr 1 danach.".into());
        }
        if let Some(e) = self.epochen() {
            if d.jahr < 1 || d.jahr as i64 > i64::from(e.jahre) {
                return Err(format!(
                    "Ein Jahr einer Epoche liegt zwischen 1 und {}. Gib die Epoche dazu an, etwa „{} 2{}“.",
                    e.jahre,
                    d.jahr.max(1),
                    e.zeichen
                ));
            }
        } else if d.epoche.is_some() {
            return Err(format!("{} zählt nicht in Epochen.", self.name));
        }
        if let Some(m) = d.monat {
            let Some(monat) = self.regeln.monate.get(usize::from(m).wrapping_sub(1)) else {
                return Err(format!("{} hat nur {} Monate.", self.name, self.regeln.monate.len()));
            };
            if let Some(t) = d.tag.filter(|t| *t > monat.tage) {
                return Err(format!("Der {} hat nur {} Tage, einen {t}. gibt es nicht.", monat.name, monat.tage));
            }
        }
        if let Some(erster) = self.erster_tag() {
            let (_, ende) = self.spanne_roh(d);
            if ende < erster {
                let anfang = self.datum(erster).map(|d| self.in_worten(&d)).unwrap_or_default();
                return Err(format!("{} beginnt erst am {anfang}.", self.name));
            }
        }
        Ok(())
    }

    fn spanne_roh(&self, d: &Weltdatum) -> (i64, i64) {
        let jahr = self.jahr_von(d);
        match (d.monat, d.tag) {
            (Some(m), Some(t)) => {
                let x = self.tageszahl_roh(jahr, m, t);
                (x, x)
            }
            (Some(m), None) => {
                let tage = self.regeln.monate.get(usize::from(m) - 1).map_or(1, |x| i64::from(x.tage));
                let x = self.tageszahl_roh(jahr, m, 1);
                (x, x + tage - 1)
            }
            _ => {
                let x = self.tageszahl_roh(jahr, 1, 1);
                (x, x + self.jahreslaenge() - 1)
            }
        }
    }

    /// Erster und letzter Tag, den ein (vielleicht ungenaues) Datum meint.
    /// Bei einem vorwärts zählenden Kalender beginnt die Spanne nie vor
    /// seinem ersten Tag.
    pub fn spanne(&self, d: &Weltdatum) -> Result<(i64, i64), String> {
        self.pruefe(d)?;
        let (a, e) = self.spanne_roh(d);
        Ok((self.erster_tag().map_or(a, |x| a.max(x)), e))
    }

    /// Die Tageszahl eines genauen Datums.
    pub fn tageszahl(&self, d: &Weltdatum) -> Result<i64, String> {
        self.spanne(d).map(|(a, _)| a)
    }

    /// Das Datum zu einer Tageszahl; keines, wenn der Kalender da noch nicht
    /// zählt.
    pub fn datum(&self, tageszahl: i64) -> Option<Weltdatum> {
        if self.erster_tag().is_some_and(|x| tageszahl < x) || self.regeln.monate.is_empty() {
            return None;
        }
        let laenge = self.jahreslaenge();
        let index = (tageszahl - self.null).div_euclid(laenge);
        let mut rest = (tageszahl - self.null).rem_euclid(laenge);
        let mut monat = 1u16;
        for m in &self.regeln.monate {
            if rest < i64::from(m.tage) {
                break;
            }
            rest -= i64::from(m.tage);
            monat += 1;
        }
        let jahr = self.jahr_aus_index(index);
        let tag = (rest + 1) as u16;
        Some(match self.epochen() {
            Some(e) => {
                let je = i64::from(e.jahre);
                Weltdatum::tag(((jahr - 1).rem_euclid(je) + 1) as i32, monat, tag).in_epoche(Some(((jahr - 1).div_euclid(je) + 1) as u16))
            }
            None => Weltdatum::tag(jahr as i32, monat, tag),
        })
    }

    /// Volle Jahre von einem genauen Tag bis zu einem anderen.
    pub fn jahre_zwischen(&self, von: &Weltdatum, bis: &Weltdatum) -> i64 {
        let jahre = self.index(self.jahr_von(bis)) - self.index(self.jahr_von(von));
        if (bis.monat, bis.tag) < (von.monat, von.tag) { jahre - 1 } else { jahre }
    }

    pub fn wochentag(&self, tageszahl: i64) -> Option<&str> {
        let n = self.regeln.wochentage.len() as i64;
        (n > 0).then(|| self.regeln.wochentage[(self.regeln.erster_wochentag as i64 + tageszahl - self.null).rem_euclid(n) as usize].as_str())
    }

    /// Die Jahreszeit eines Tages; vor der ersten gilt noch die letzte des
    /// Vorjahres.
    pub fn jahreszeit(&self, monat: u16, tag: u16) -> Option<&str> {
        let mut liste: Vec<&Jahreszeit> = self.regeln.jahreszeiten.iter().collect();
        liste.sort_by_key(|j| (j.monat, j.tag));
        liste.iter().rev().find(|j| (j.monat, j.tag) <= (monat, tag)).or(liste.last()).map(|j| j.name.as_str())
    }

    pub fn jahresname(&self, jahr: i64) -> Option<&str> {
        i32::try_from(jahr).ok().and_then(|j| self.regeln.jahresnamen.get(&j)).map(String::as_str)
    }

    /// Die Namen eines Jahres in allen Rhythmen, mit dem Rhythmus.
    pub fn rhythmen(&self, jahr: i64) -> Vec<(&Rhythmus, &str)> {
        self.regeln
            .rhythmen
            .iter()
            .filter_map(|r| {
                let namen: Vec<&String> = r.jahre.iter().filter(|j| !j.trim().is_empty()).collect();
                if namen.is_empty() {
                    return None;
                }
                let stelle = (self.index(jahr) - self.index(i64::from(r.ab))).rem_euclid(namen.len() as i64);
                Some((r, namen[stelle as usize].as_str()))
            })
            .collect()
    }

    /// Der Jahresname, der unter dem Namen von Charakteren steht.
    pub fn rhythmus_unter_namen(&self, jahr: i64) -> Option<&str> {
        self.rhythmen(jahr).into_iter().find(|(r, _)| r.unter_namen).map(|(_, n)| n)
    }

    /// „1252 n.d.g.K“, „200 v.d.g.K“, „425 3E“ oder „Tam Tam-317“.
    pub fn jahr_in_worten(&self, d: &Weltdatum) -> String {
        let fuelle = |muster: &str, zahl: String| if muster.contains("{}") { muster.replacen("{}", &zahl, 1) } else { format!("{zahl} {muster}") };
        if self.rueckwaerts() {
            return if d.jahr < 0 {
                fuelle(self.regeln.jahr_vor.as_deref().unwrap_or("{} v.d.g.K"), d.jahr.unsigned_abs().to_string())
            } else {
                fuelle(self.regeln.jahr.as_deref().unwrap_or("{} n.d.g.K"), d.jahr.max(1).to_string())
            };
        }
        let zahl = match self.epochen() {
            Some(e) => format!("{} {}{}", d.jahr, d.epoche.unwrap_or(e.ohne_angabe), e.zeichen),
            None => d.jahr.to_string(),
        };
        fuelle(self.regeln.jahr.as_deref().unwrap_or("{}"), zahl)
    }

    pub fn monatsname(&self, monat: u16) -> String {
        self.regeln
            .monate
            .get(usize::from(monat).wrapping_sub(1))
            .map(|m| m.name.clone())
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| format!("Monat {monat}"))
    }

    /// „3. Demes 788 n.d.g.K“, „Demes 788 n.d.g.K“ oder „788 n.d.g.K“.
    pub fn in_worten(&self, d: &Weltdatum) -> String {
        let jahr = self.jahr_in_worten(d);
        match (d.monat, d.tag) {
            (Some(m), Some(t)) => format!("{t}. {} {jahr}", self.monatsname(m)),
            (Some(m), None) => format!("{} {jahr}", self.monatsname(m)),
            _ => jahr,
        }
    }

    /// Eine Spanne von Tagen in diesem Kalender, so genau wie `genau`
    /// (`2` Tag, `1` Monat, `0` Jahr). Liegt sie vor seinem Beginn, steht
    /// das da.
    fn spanne_in_worten(&self, (a, e): (i64, i64), genau: u8) -> String {
        let (Some(von), bis) = (self.datum(a), self.datum(e)) else {
            return match self.datum(e) {
                Some(_) => format!("teils vor dem Beginn von {}", self.name),
                None => format!("vor dem Beginn von {}", self.name),
            };
        };
        let bis = bis.unwrap_or(von);
        let kuerze = |d: Weltdatum| match genau {
            0 => Weltdatum::jahr(d.jahr).in_epoche(d.epoche),
            1 => Weltdatum::monat(d.jahr, d.monat.unwrap_or(1)).in_epoche(d.epoche),
            _ => d,
        };
        let (v, b) = (kuerze(von), kuerze(bis));
        if v == b { self.in_worten(&v) } else { format!("{} bis {}", self.in_worten(&v), self.in_worten(&b)) }
    }

    /// Wie eine Spanne in diesem Kalender heißt, mit Wochentag, Jahreszeit
    /// und Jahresnamen, wenn sie ein einzelner Tag ist.
    pub fn umrechnung(&self, spanne: (i64, i64), genau: u8) -> Umrechnung {
        let tag = (spanne.0 == spanne.1).then(|| self.datum(spanne.0)).flatten();
        let jahr = self.datum(spanne.0).zip(self.datum(spanne.1)).filter(|(a, b)| self.jahr_von(a) == self.jahr_von(b)).map(|(a, _)| self.jahr_von(&a));
        Umrechnung {
            kalender: self.name.clone(),
            kennung: self.kennung.as_ref().map(|k| k.als_str().to_string()),
            text: self.spanne_in_worten(spanne, genau),
            wochentag: tag.and_then(|_| self.wochentag(spanne.0)).map(str::to_string),
            jahreszeit: tag.and_then(|d| self.jahreszeit(d.monat?, d.tag?)).map(str::to_string),
            jahresname: jahr.and_then(|j| self.jahresname(j)).map(str::to_string),
            rhythmen: jahr.map(|j| self.rhythmen(j).into_iter().map(|(r, n)| format!("{}: {n}", r.name)).collect()).unwrap_or_default(),
        }
    }

    /// Die Monde dieses Kalenders, die an diesem Tag voll sind.
    pub fn vollmonde(&self, tageszahl: i64) -> impl Iterator<Item = (usize, &Mond)> {
        self.regeln.monde.iter().enumerate().filter(move |(_, m)| m.zyklus > 0 && (tageszahl - self.null - m.versatz).rem_euclid(i64::from(m.zyklus)) == 0)
    }

    /// Der erste Vollmond eines Mondes an oder nach einem Tag.
    pub fn naechster_vollmond(&self, mond: &Mond, ab: i64) -> i64 {
        let z = i64::from(mond.zyklus.max(1));
        let basis = self.null + mond.versatz;
        ab + (basis - ab).rem_euclid(z)
    }

    /// Liest ein Datum, wie es in diesem Kalender heißt: „3. Demes 788“,
    /// „Demes 788 n.d.g.K“, „22. Ova 425 3E“, „1. Monat der Paarung Tam
    /// Tam-317“, oder in Zahlen wie „22.3.1252“.
    pub fn lies(&self, text: &str) -> Result<Weltdatum, String> {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = self.mit_e(&text);
        if let Ok(d) = Weltdatum::parse(&text) {
            return Ok(d);
        }
        let klein = text.to_lowercase();
        let (tag, rest) = match klein.split_once(". ").or_else(|| klein.split_once('.')) {
            Some((t, r)) if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) => (t.parse::<u16>().ok(), r.trim_start().to_string()),
            _ => (None, klein.clone()),
        };
        // Der längste passende Monatsname zuerst („Monat des Tam Tam“ vor „Monat“).
        let mut namen: Vec<(usize, String)> =
            self.regeln.monate.iter().enumerate().map(|(i, m)| (i + 1, m.name.trim().to_lowercase())).filter(|(_, n)| !n.is_empty()).collect();
        namen.sort_by_key(|(_, n)| std::cmp::Reverse(n.chars().count()));
        // Heißen zwei Monate gleich, ist ein Name allein nicht eindeutig (B-44).
        if let Some((_, n)) = namen.iter().find(|(_, n)| rest.starts_with(n.as_str()))
            && namen.iter().filter(|(_, m)| m == n).count() > 1
        {
            let nummern: Vec<String> = namen.iter().filter(|(_, m)| m == n).map(|(i, _)| i.to_string()).collect();
            return Err(format!(
                "In {} heißen mehrere Monate „{}“ (Monat {}). Schreib das Datum in Zahlen, etwa „3.{}.788“.",
                self.name,
                self.monatsname(nummern[0].parse().unwrap_or(1)),
                nummern.join(" und "),
                nummern[0]
            ));
        }
        let Some((monat, jahrtext)) = namen.iter().find(|(_, n)| rest.starts_with(n.as_str())).map(|(m, n)| (*m as u16, rest[n.len()..].trim().to_string()))
        else {
            return Err(format!("„{text}“ ist kein Datum in {}. Schreib etwa „3. {} 788“ oder „3.1.788“.", self.name, self.monatsname(1)));
        };
        let jahr = self.lies_jahr(&jahrtext).ok_or_else(|| format!("In „{text}“ fehlt ein Jahr, das {} kennt.", self.name))?;
        let d = Weltdatum { jahr: jahr.jahr, monat: Some(monat), tag, epoche: jahr.epoche };
        self.pruefe(&d)?;
        Ok(d)
    }

    /// Schreibt ein eigenes Epochenzeichen („425 3Ä“, „425 3 Ep“) als „3E“,
    /// so wie der Kern Epochen liest (B-44).
    fn mit_e(&self, text: &str) -> String {
        let Some(ep) = self.epochen() else { return text.to_string() };
        let zeichen = ep.zeichen.trim().to_lowercase();
        if zeichen.is_empty() || zeichen == "e" {
            return text.to_string();
        }
        let klein = text.to_lowercase();
        let Some(ohne) = klein.strip_suffix(zeichen.as_str()) else { return text.to_string() };
        let ohne = ohne.trim_end();
        let ziffern = ohne.len() - ohne.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        if ziffern == 0 || !ohne[..ohne.len() - ziffern].ends_with(char::is_whitespace) {
            return text.to_string();
        }
        // Der Rest behält seine Schreibweise; nur das Zeichen wird ersetzt.
        let behalten = text.char_indices().nth(ohne.chars().count()).map_or(text.len(), |(i, _)| i);
        format!("{}E", &text[..behalten])
    }

    /// Liest ein Jahr: „788“, „788 n.d.g.K“, „200 v.d.g.K“, „425 3E“, „Tam Tam-317“.
    fn lies_jahr(&self, text: &str) -> Option<Weltdatum> {
        let text = self.mit_e(text.trim());
        let text = text.as_str();
        let ohne = |muster: &str| -> Option<String> {
            let (vor, nach) = muster.split_once("{}")?;
            let (vor, nach) = (vor.trim().to_lowercase(), nach.trim().to_lowercase());
            if vor.is_empty() && nach.is_empty() {
                return None;
            }
            let t = text.to_lowercase();
            let t = if vor.is_empty() { t.as_str() } else { t.strip_prefix(vor.as_str())? };
            let t = if nach.is_empty() { t } else { t.trim_end().strip_suffix(nach.as_str())? };
            Some(t.trim().to_string())
        };
        if self.rueckwaerts()
            && let Some(t) = ohne(self.regeln.jahr_vor.as_deref().unwrap_or("{} v.d.g.K"))
        {
            let n: i32 = t.parse().ok()?;
            return (n > 0).then(|| Weltdatum::jahr(-n));
        }
        let t = ohne(self.regeln.jahr.as_deref().unwrap_or("{} n.d.g.K")).unwrap_or_else(|| text.to_string());
        let d = Weltdatum::parse(&t).ok()?;
        (d.monat.is_none()).then_some(d)
    }

    /// Ein zufälliger Tag im Jahr des Datums, nie vor `nicht_vor` und nie
    /// nach `nicht_nach` (die Geburt nie nach dem Tod, B-45).
    pub fn zufallstag(&self, jahr: &Weltdatum, nicht_vor: Option<i64>, nicht_nach: Option<i64>, zufall: usize) -> Result<Weltdatum, String> {
        let (a, e) = self.spanne(&Weltdatum::jahr(jahr.jahr).in_epoche(jahr.epoche))?;
        let a = nicht_vor.map_or(a, |n| a.max(n));
        let e = nicht_nach.map_or(e, |n| e.min(n));
        if a > e {
            return Err(format!("{} hat in diesem Jahr keinen passenden Tag.", self.name));
        }
        self.datum(a + (zufall % (e - a + 1) as usize) as i64).ok_or_else(|| format!("{} hat in diesem Jahr keinen passenden Tag.", self.name))
    }
}

/// Wie genau ein Datum ist: 2 Tag, 1 Monat, 0 Jahr.
pub fn genauigkeit(d: &Weltdatum) -> u8 {
    match (d.monat, d.tag) {
        (Some(_), Some(_)) => 2,
        (Some(_), None) => 1,
        _ => 0,
    }
}

/// Alle Kalender eines Wikis, mit aufgelöstem Beginn.
#[derive(Debug, Clone, Default)]
pub struct Kalenderwerk {
    pub kalender: Vec<Kalender>,
}

impl Kalenderwerk {
    /// Legt fest, wo jeder Kalender beginnt. Ein Kalender, dessen Bezug sich
    /// nicht auflösen lässt (etwa im Kreis), beginnt am Tag 0.
    pub fn neu(mut kalender: Vec<Kalender>) -> Self {
        let mut null: HashMap<Option<Kennung>, i64> = HashMap::new();
        for _ in 0..=kalender.len() {
            let mut neu = false;
            for i in 0..kalender.len() {
                if null.contains_key(&kalender[i].kennung) {
                    continue;
                }
                let wert = match &kalender[i].regeln.beginnt {
                    None => Some(0),
                    Some(b) => kalender.iter().find(|k| k.kennung.as_ref() == Some(&b.kalender)).filter(|k| null.contains_key(&k.kennung)).and_then(|bezug| {
                        let mut bezug = bezug.clone();
                        bezug.null = null[&bezug.kennung];
                        bezug.spanne(&b.datum).ok().map(|(a, _)| a)
                    }),
                };
                if let Some(w) = wert {
                    null.insert(kalender[i].kennung.clone(), w);
                    neu = true;
                }
            }
            if !neu {
                break;
            }
        }
        for k in &mut kalender {
            k.null = null.get(&k.kennung).copied().unwrap_or(0);
        }
        Self { kalender }
    }

    pub fn finde(&self, kennung: &Kennung) -> Option<&Kalender> {
        self.kalender.iter().find(|k| k.kennung.as_ref() == Some(kennung))
    }

    /// Der Kalender, der die Monde der Welt führt: der Grundkalender, sonst
    /// der erste mit Monden.
    pub fn mondkalender(&self) -> Option<&Kalender> {
        let mit = |k: &&Kalender| !k.regeln.monde.is_empty();
        self.kalender.iter().filter(mit).find(|k| k.regeln.beginnt.is_none()).or_else(|| self.kalender.iter().find(mit))
    }

    /// Die Monde, die an einem Tag voll sind; ohne die geheimen, wenn
    /// `spielleitung` nicht gesetzt ist.
    pub fn vollmonde(&self, tageszahl: i64, spielleitung: bool) -> Vec<&Mond> {
        self.mondkalender().map(|k| k.vollmonde(tageszahl).map(|(_, m)| m).filter(|m| spielleitung || !m.nur_spielleitung).collect()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Erfundene Kalender mit dem Aufbau der Weltkalender: zehn Monate mit
    /// 403 Tagen, einer in Epochen, einer mit fünf Monaten, der am 5. Tag des
    /// 8. Monats beginnt.
    fn werk() -> Kalenderwerk {
        let laengen = [41, 38, 40, 41, 40, 41, 40, 41, 40, 41];
        let monate = |p: &str| laengen.iter().enumerate().map(|(i, t)| Monat { name: format!("{p}{}", i + 1), tage: *t, farbe: None }).collect::<Vec<_>>();
        let grund = Kalender::neu(
            Some(Kennung::parse("grund0001").unwrap()),
            "Grundkalender",
            Kalenderregeln {
                monate: monate("G"),
                wochentage: (1..=7).map(|i| format!("W{i}")).collect(),
                erster_wochentag: 5,
                jahreszeiten: vec![
                    Jahreszeit { name: "Frühling".into(), monat: 1, tag: 1 },
                    Jahreszeit { name: "Sommer".into(), monat: 3, tag: 1 },
                    Jahreszeit { name: "Herbst".into(), monat: 6, tag: 1 },
                    Jahreszeit { name: "Winter".into(), monat: 8, tag: 1 },
                ],
                jahresnamen: BTreeMap::from([(1, "Siegesjahr".into())]),
                rhythmen: vec![Rhythmus {
                    name: "Tiere".into(),
                    jahre: vec!["Jahr des Bären".into(), "Jahr des Drachen".into(), "Jahr der Eule".into()],
                    ab: 1,
                    unter_namen: true,
                }],
                ..Default::default()
            },
        );
        let epochen = Kalender::neu(
            Some(Kennung::parse("epoch0001").unwrap()),
            "Epochenkalender",
            Kalenderregeln {
                monate: monate("E"),
                wochentage: (1..=7).map(|i| format!("V{i}")).collect(),
                erster_wochentag: 5,
                zaehlung: Zaehlung::Vorwaerts,
                beginnt: Some(Bezugstag { kalender: Kennung::parse("grund0001").unwrap(), datum: Weltdatum::tag(-5173, 1, 1) }),
                epochen: Some(Epochen { jahre: 3000, zeichen: "E".into(), ohne_angabe: 3 }),
                ..Default::default()
            },
        );
        let fuenf = Kalender::neu(
            Some(Kennung::parse("fuenf0001").unwrap()),
            "Fünfer",
            Kalenderregeln {
                monate: [("Paarung", 118), ("Blüte", 79), ("Sommer", 121), ("Regen", 82), ("Fest", 3)]
                    .iter()
                    .map(|(n, t)| Monat { name: (*n).into(), tage: *t, farbe: None })
                    .collect(),
                wochentage: (1..=14).map(|i| format!("T{i}")).collect(),
                zaehlung: Zaehlung::Vorwaerts,
                erster_tag: Some(Weltdatum::tag(0, 5, 1)),
                beginnt: Some(Bezugstag { kalender: Kennung::parse("grund0001").unwrap(), datum: Weltdatum::tag(935, 8, 5) }),
                jahr: Some("F-{}".into()),
                ..Default::default()
            },
        );
        Kalenderwerk::neu(vec![fuenf, epochen, grund])
    }

    fn k<'a>(w: &'a Kalenderwerk, kennung: &str) -> &'a Kalender {
        w.finde(&Kennung::parse(kennung).unwrap()).unwrap()
    }

    fn um(w: &Kalenderwerk, von: &str, nach: &str, d: Weltdatum) -> Option<Weltdatum> {
        k(w, nach).datum(k(w, von).tageszahl(&d).unwrap())
    }

    #[test]
    fn bezugstage_und_gegenwart() {
        let w = werk();
        let heute = Weltdatum::tag(1252, 3, 22);
        assert_eq!(um(&w, "grund0001", "epoch0001", heute), Some(Weltdatum::tag(425, 3, 22).in_epoche(Some(3))));
        assert_eq!(um(&w, "grund0001", "fuenf0001", heute), Some(Weltdatum::tag(317, 3, 22)));
        assert_eq!(um(&w, "grund0001", "fuenf0001", Weltdatum::tag(1227, 8, 6)), Some(Weltdatum::tag(293, 1, 2)));
        assert_eq!(um(&w, "grund0001", "fuenf0001", Weltdatum::tag(1226, 8, 5)), Some(Weltdatum::tag(292, 1, 1)));
        assert_eq!(um(&w, "grund0001", "fuenf0001", Weltdatum::tag(1227, 8, 4)), Some(Weltdatum::tag(292, 5, 3)));
        assert_eq!(um(&w, "grund0001", "fuenf0001", Weltdatum::tag(935, 8, 2)), Some(Weltdatum::tag(0, 5, 1)), "die Gründungstage sind Jahr 0");
        assert_eq!(um(&w, "grund0001", "fuenf0001", Weltdatum::tag(935, 8, 1)), None, "davor zählt der Kalender nicht");
        assert_eq!(um(&w, "grund0001", "fuenf0001", Weltdatum::tag(935, 7, 6)), None, "ein Tag im alten Regenmonat liegt vor dem Beginn");
        assert_eq!(um(&w, "grund0001", "epoch0001", Weltdatum::tag(-5173, 1, 1)), Some(Weltdatum::tag(1, 1, 1).in_epoche(Some(1))));
        assert_eq!(um(&w, "grund0001", "epoch0001", Weltdatum::tag(-5174, 10, 41)), None);
    }

    #[test]
    fn neujahr_und_monatsgrenzen_in_jedem_jahr() {
        let w = werk();
        for jahr in (-5000..=5000).step_by(7).filter(|j| *j != 0) {
            let neujahr = Weltdatum::tag(jahr, 1, 1);
            let e = um(&w, "grund0001", "epoch0001", neujahr).unwrap();
            assert_eq!((e.monat, e.tag), (Some(1), Some(1)), "Neujahr {jahr}");
            if jahr >= 935 {
                let f = um(&w, "grund0001", "fuenf0001", Weltdatum::tag(jahr, 8, 5)).unwrap();
                assert_eq!((f.jahr, f.monat, f.tag), (jahr - 934, Some(1), Some(1)), "5. Tag im 8. Monat {jahr}");
            }
        }
        // Monatsgrenzen (U-15): Auf den letzten Tag jedes Monats folgt der
        // erste des nächsten, in jedem Kalender und über Jahresgrenzen.
        for kal in &w.kalender {
            let jahre: Vec<Weltdatum> = match kal.regeln.zaehlung {
                Zaehlung::Rueckwaerts => vec![Weltdatum::jahr(-2), Weltdatum::jahr(-1), Weltdatum::jahr(1), Weltdatum::jahr(1252)],
                Zaehlung::Vorwaerts if kal.epochen().is_some() => vec![Weltdatum::jahr(3000).in_epoche(Some(1)), Weltdatum::jahr(425).in_epoche(Some(3))],
                Zaehlung::Vorwaerts => vec![Weltdatum::jahr(1), Weltdatum::jahr(317)],
            };
            for jahr in jahre {
                for (i, m) in kal.regeln.monate.iter().enumerate() {
                    let monat = i as u16 + 1;
                    let letzter = Weltdatum { monat: Some(monat), tag: Some(m.tage), ..jahr };
                    let t = kal.tageszahl(&letzter).unwrap_or_else(|f| panic!("{} {letzter}: {f}", kal.name));
                    let danach = kal.datum(t + 1).unwrap();
                    if (i + 1) < kal.regeln.monate.len() {
                        assert_eq!((danach.monat, danach.tag), (Some(monat + 1), Some(1)), "{}: nach {letzter}", kal.name);
                        assert_eq!(kal.jahr_von(&danach), kal.jahr_von(&letzter), "{}: dasselbe Jahr nach {letzter}", kal.name);
                    } else {
                        assert_eq!((danach.monat, danach.tag), (Some(1), Some(1)), "{}: Neujahr nach {letzter}", kal.name);
                        let nr = |d: &Weltdatum| kal.index(kal.jahr_von(d));
                        assert_eq!(nr(&danach), nr(&letzter) + 1, "{}: das nächste Jahr nach {letzter}", kal.name);
                    }
                }
            }
        }
    }

    #[test]
    fn hin_und_zurueck_fuer_zehntausend_tage() {
        let w = werk();
        let mut x: u64 = 0x2545F4914F6CDD1D;
        for _ in 0..10_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let tageszahl = (x % 4_000_000) as i64 - 2_000_000;
            for kal in &w.kalender {
                if let Some(d) = kal.datum(tageszahl) {
                    assert_eq!(kal.tageszahl(&d), Ok(tageszahl), "{} {d}", kal.name);
                    for ziel in &w.kalender {
                        if let Some(z) = ziel.datum(tageszahl) {
                            assert_eq!(kal.datum(ziel.tageszahl(&z).unwrap()), Some(d));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn nennt_das_naechste_mal() {
        let kal = |zaehlung, epochen| {
            Kalender::neu(None, "", Kalenderregeln { monate: vec![Monat { name: "A".into(), tage: 10, farbe: None }, Monat { name: "B".into(), tage: 10, farbe: None }], zaehlung, epochen, ..Default::default() })
        };
        let fest = |w: serde_json::Value| {
            let mut v = serde_json::json!({ "name": "Fest", "monat": 2, "tag": 5 });
            v.as_object_mut().unwrap().extend(w.as_object().unwrap().clone());
            serde_json::from_value::<Fest>(v).unwrap()
        };
        let k = kal(Zaehlung::Rueckwaerts, None);
        let am = |j: i64, m: u16, t: u16| Some(k.tageszahl_roh(j, m, t));
        let wann = |f: serde_json::Value, heute| k.naechstes_fest(&fest(f), heute).map(|(d, laeuft)| (d.jahr, laeuft));
        // Jedes Jahr: davor, am Tag selbst und danach.
        assert_eq!(wann(serde_json::json!({}), am(1252, 1, 1)), Some((1252, false)));
        assert_eq!(wann(serde_json::json!({}), am(1252, 2, 5)), Some((1252, true)));
        assert_eq!(wann(serde_json::json!({}), am(1252, 2, 6)), Some((1253, false)));
        // Alle zehn Jahre seit -458, über die Zeitenwende ohne Jahr 0 (E-246).
        assert_eq!(wann(serde_json::json!({ "alle_jahre": 10, "ab": -458 }), am(1252, 1, 1)), Some((1253, false)));
        assert_eq!(wann(serde_json::json!({ "alle_jahre": 10, "ab": -458 }), am(-500, 1, 1)), Some((-458, false)));
        assert_eq!(wann(serde_json::json!({ "alle_jahre": 10, "ab": -458 }), None), Some((-458, false)));
        assert_eq!(wann(serde_json::json!({ "bis": 1251 }), am(1252, 1, 1)), None, "vorbei");
        // Es beginnt im alten Jahr und dauert ins neue.
        assert_eq!(wann(serde_json::json!({ "tage": 10 }), am(1253, 1, 2)), Some((1252, true)));
        // Dasselbe Ergebnis wie die Kalenderansicht, Jahr für Jahr.
        for (alle, ab) in [(1, None), (3, Some(-7)), (7, Some(4)), (20, Some(-1))] {
            let f = fest(match ab {
                Some(a) => serde_json::json!({ "alle_jahre": alle, "ab": a }),
                None => serde_json::json!({}),
            });
            for index in -15..40 {
                let heute = k.tageszahl_roh(k.jahr_aus_index(index), 1, 1);
                let gesucht = (index..index + 60).find(|i| k.ist_festjahr(&f, *i)).unwrap();
                assert_eq!(i64::from(k.naechstes_fest(&f, Some(heute)).unwrap().0.jahr), k.jahr_aus_index(gesucht), "{alle} {ab:?} {index}");
            }
        }
        let e = kal(Zaehlung::Vorwaerts, Some(Epochen { jahre: 100, zeichen: "E".into(), ohne_angabe: 1 }));
        let f = fest(serde_json::json!({ "alle_jahre": 20, "ab": "90 1E" }));
        assert_eq!(e.naechstes_fest(&f, Some(e.tageszahl_roh(95, 1, 1))).unwrap().0, Weltdatum::jahr(10).in_epoche(Some(2)));
    }

    #[test]
    fn feste_mit_eigenen_abstaenden() {
        let regeln = |fest: Value, dazu: Value| -> Kalenderregeln {
            let mut f = serde_json::json!({ "name": "F", "monat": 1 });
            f.as_object_mut().unwrap().extend(fest.as_object().unwrap().clone());
            let mut r = serde_json::json!({ "monate": [{ "name": "A", "tage": 10 }], "feste": [f] });
            r.as_object_mut().unwrap().extend(dazu.as_object().unwrap().clone());
            serde_json::from_value(r).unwrap()
        };
        let ohne = || serde_json::json!({});
        let jahre = |r: &Kalenderregeln, von: i64, bis: i64| {
            let k = Kalender::neu(None, "K", r.clone());
            (von..=bis).filter(|i| k.ist_festjahr(&r.feste[0], *i)).map(|i| k.jahr_aus_index(i)).collect::<Vec<_>>()
        };
        // Ohne Angaben bleibt ein Fest jährlich und wird genau so wieder geschrieben.
        let alt = regeln(ohne(), ohne());
        assert_eq!(jahre(&alt, -2, 2), [-2, -1, 1, 2, 3]);
        let text = serde_json::to_string(&alt.feste[0]).unwrap();
        assert!(!text.contains("alle_jahre") && !text.contains("ab") && !text.contains("bis"), "{text}");

        // Alle fünf Jahre über die Zeitenwende: Ein Jahr 0 gibt es nicht.
        let wende = regeln(serde_json::json!({ "alle_jahre": 5, "ab": -8, "bis": "13" }), ohne());
        assert!(wende.maengel().is_empty(), "{:?}", wende.maengel());
        assert_eq!(jahre(&wende, -30, 40), [-8, -3, 3, 8, 13]);

        // Mit Epochen zählt es über die Epochen weiter.
        let ep = regeln(
            serde_json::json!({ "alle_jahre": 20, "ab": "90 1E", "bis": "40 2E" }),
            serde_json::json!({ "zaehlung": "vorwaerts", "epochen": { "jahre": 100, "ohne_angabe": 1 } }),
        );
        assert!(ep.maengel().is_empty(), "{:?}", ep.maengel());
        assert_eq!(jahre(&ep, 0, 300), [90, 110, 130]);

        for (falsch, wort) in [
            (serde_json::json!({ "alle_jahre": 10 }), "zum ersten Mal"),
            (serde_json::json!({ "alle_jahre": 0 }), "mindestens einem Jahr"),
            (serde_json::json!({ "ab": 20, "bis": 10 }), "endet"),
            (serde_json::json!({ "ab": 0 }), "Jahr 0"),
            (serde_json::json!({ "ab": "3-01-02" }), "kein ganzes Datum"),
        ] {
            let m = regeln(falsch.clone(), ohne()).maengel();
            assert!(m.iter().any(|x| x.contains(wort)), "{falsch}: {m:?}");
        }
    }

    #[test]
    fn kein_jahr_null_und_wochentage_ohne_luecke() {
        let w = werk();
        let g = k(&w, "grund0001");
        let letzter_vorher = g.tageszahl(&Weltdatum::tag(-1, 10, 41)).unwrap();
        assert_eq!(g.datum(letzter_vorher + 1), Some(Weltdatum::tag(1, 1, 1)));
        assert_eq!(letzter_vorher + 1, 0);
        assert!(g.pruefe(&Weltdatum::jahr(0)).unwrap_err().contains("Jahr 0"));
        assert!(g.pruefe(&Weltdatum::tag(0, 1, 1)).is_err());
        assert_eq!(g.wochentag(0), Some("W6"), "der erste Tag ist der eingestellte Wochentag");
        assert_eq!(g.wochentag(letzter_vorher), Some("W5"));
        assert_eq!(g.wochentag(7), Some("W6"));
        let f = k(&w, "fuenf0001");
        assert_eq!(f.wochentag(f.null), Some("T1"));
        assert_eq!(f.wochentag(f.null + 14), Some("T1"));
        assert_eq!(f.wochentag(f.null - 1), Some("T14"), "auch die Gründungstage haben Wochentage");
        // Ohne Lücke (U-15): Jeder Tag rund um die Zeitenwende ist genau der
        // nächste Wochentag des Vortags.
        let nummer = |kal: &Kalender, t: i64| -> usize { kal.wochentag(t).unwrap()[1..].parse().unwrap() };
        for t in -1000..1000 {
            assert_eq!(nummer(g, t + 1), nummer(g, t) % 7 + 1, "Tag {t}");
        }
        for t in f.null - 5..f.null + 500 {
            assert_eq!(nummer(f, t + 1), nummer(f, t) % 14 + 1, "Tam-Tam-Tag {t}");
        }
        let e = k(&w, "epoch0001");
        for t in [-100_000, -1, 0, 1, 12_345] {
            let gw: usize = g.wochentag(t).unwrap()[1..].parse().unwrap();
            let ew: usize = e.wochentag(t).unwrap()[1..].parse().unwrap();
            assert_eq!(gw, ew, "beide stehen am selben Platz der Woche");
        }
    }

    #[test]
    fn tage_die_es_nicht_gibt() {
        let w = werk();
        let g = k(&w, "grund0001");
        assert!(g.pruefe(&Weltdatum::tag(1200, 1, 41)).is_ok());
        assert!(g.pruefe(&Weltdatum::tag(1200, 2, 39)).unwrap_err().contains("38 Tage"));
        assert!(g.pruefe(&Weltdatum::tag(1200, 11, 1)).is_err());
        let f = k(&w, "fuenf0001");
        assert!(f.pruefe(&Weltdatum::tag(0, 5, 3)).is_ok());
        assert!(f.pruefe(&Weltdatum::tag(0, 4, 82)).unwrap_err().contains("beginnt erst"));
        assert!(f.pruefe(&Weltdatum::tag(-1, 1, 1)).is_err());
        assert!(f.pruefe(&Weltdatum::tag(1, 5, 4)).unwrap_err().contains("3 Tage"));
        let e = k(&w, "epoch0001");
        assert!(e.pruefe(&Weltdatum::jahr(3001)).is_err());
        assert!(e.pruefe(&Weltdatum::jahr(3000).in_epoche(Some(1))).is_ok());
        assert!(e.pruefe(&Weltdatum::jahr(0)).is_err());
        assert!(g.pruefe(&Weltdatum::jahr(5).in_epoche(Some(1))).is_err(), "ohne Epochen keine Epoche");
    }

    #[test]
    fn epochen_folgen_aufeinander() {
        let w = werk();
        let e = k(&w, "epoch0001");
        let ende = e.tageszahl(&Weltdatum::tag(3000, 10, 41).in_epoche(Some(1))).unwrap();
        assert_eq!(e.datum(ende + 1), Some(Weltdatum::tag(1, 1, 1).in_epoche(Some(2))));
        assert_eq!(e.in_worten(&e.datum(ende + 1).unwrap()), "1. E1 1 2E");
        assert_eq!(e.jahr_von(&Weltdatum::jahr(1).in_epoche(Some(2))), 3001);
        // Alte Daten ohne Epoche liegen in der eingestellten Epoche.
        assert_eq!(e.tageszahl(&Weltdatum::tag(425, 3, 22)), e.tageszahl(&Weltdatum::tag(425, 3, 22).in_epoche(Some(3))));
    }

    #[test]
    fn in_worten_und_umrechnung() {
        let w = werk();
        let g = k(&w, "grund0001");
        assert_eq!(g.in_worten(&Weltdatum::tag(788, 6, 3)), "3. G6 788 n.d.g.K");
        assert_eq!(g.in_worten(&Weltdatum::jahr(-200)), "200 v.d.g.K");
        let f = k(&w, "fuenf0001");
        assert_eq!(f.in_worten(&Weltdatum::tag(317, 3, 22)), "22. Sommer F-317");
        let tag = g.spanne(&Weltdatum::tag(1, 1, 1)).unwrap();
        let u = g.umrechnung(tag, 2);
        assert_eq!(u.text, "1. G1 1 n.d.g.K");
        assert_eq!(u.wochentag.as_deref(), Some("W6"));
        assert_eq!(u.jahreszeit.as_deref(), Some("Frühling"));
        assert_eq!(u.jahresname.as_deref(), Some("Siegesjahr"));
        assert_eq!(u.rhythmen, ["Tiere: Jahr des Bären"]);
        assert_eq!(g.rhythmus_unter_namen(2), Some("Jahr des Drachen"));
        assert_eq!(g.rhythmus_unter_namen(-1), Some("Jahr der Eule"), "über die Zeitenwende ohne Lücke");
        assert_eq!(g.jahreszeit(1, 1), Some("Frühling"));
        assert_eq!(g.jahreszeit(9, 3), Some("Winter"));
        let jahr = g.spanne(&Weltdatum::jahr(1252)).unwrap();
        assert_eq!(f.umrechnung(jahr, 0).text, "F-317 bis F-318");
        assert_eq!(k(&w, "epoch0001").umrechnung(jahr, 0).text, "425 3E");
        let frueh = g.spanne(&Weltdatum::jahr(900)).unwrap();
        assert_eq!(f.umrechnung(frueh, 0).text, "vor dem Beginn von Fünfer");
    }

    #[test]
    fn eigene_epochenzeichen_und_gleiche_monatsnamen() {
        // B-44: Ein eigenes Epochenzeichen versteht die Eingabe ebenso wie „E“.
        let w = werk();
        let mut e = k(&w, "epoch0001").clone();
        e.regeln.epochen.as_mut().unwrap().zeichen = "Ä".into();
        assert_eq!(e.jahr_in_worten(&Weltdatum::jahr(425).in_epoche(Some(3))), "425 3Ä");
        let erwartet = Weltdatum::tag(425, 3, 22).in_epoche(Some(3));
        assert_eq!(e.lies("22. E3 425 3Ä"), Ok(erwartet));
        assert_eq!(e.lies("22.3.425 3Ä"), Ok(erwartet));
        assert_eq!(e.lies("22.3.425 3ä"), Ok(erwartet), "auch klein");
        e.regeln.epochen.as_mut().unwrap().zeichen = "Ep".into();
        assert_eq!(e.lies("22. E3 425 3 Ep"), Ok(erwartet), "mit Leerzeichen");
        assert_eq!(e.lies("22.3.425 3Ep"), Ok(erwartet));
        // Heißen zwei Monate gleich, ist der Name allein nicht eindeutig.
        let mut g = k(&w, "grund0001").clone();
        g.regeln.monate[4].name = "G1".into();
        let fehler = g.lies("3. G1 788").unwrap_err();
        assert!(fehler.contains("mehrere Monate") && fehler.contains("1 und 5"), "{fehler}");
        assert_eq!(g.lies("3.5.788"), Ok(Weltdatum::tag(788, 5, 3)), "in Zahlen geht es");
    }

    #[test]
    fn aus_einer_datei() {
        let text = "# Kalender\nkanka123:\n  name: Neuer Name\n  monate:\n  - { name: Eins, tage: 41 }\n  zaehlung: vorwaerts\n  erster_tag: 0-01-01\n  beginnt: { kalender: grund0001, datum: -5173-01-01 }\n  epochen: { jahre: 3000, ohne_angabe: 3 }\n  jahresnamen: { 1: Siegesjahr }\n  rhythmen:\n  - { name: Tiere, jahre: [Bär, Drache], ab: 1, unter_namen: true }\nAnderer Kalender:\n  monate: [{ name: X, tage: 3 }]\n";
        let v = aus_datei(text, "kanka123", "Alter Name").unwrap().unwrap();
        assert_eq!(v.name.as_deref(), Some("Neuer Name"));
        assert_eq!(v.regeln.zaehlung, Zaehlung::Vorwaerts);
        assert_eq!(v.regeln.erster_tag, Some(Weltdatum::tag(0, 1, 1)));
        assert_eq!(v.regeln.beginnt.as_ref().unwrap().datum, Weltdatum::tag(-5173, 1, 1));
        assert_eq!(v.regeln.epochen.as_ref().unwrap().zeichen, "E");
        assert_eq!(v.regeln.jahresnamen.get(&1).map(String::as_str), Some("Siegesjahr"));
        assert!(v.regeln.rhythmen[0].unter_namen);
        assert_eq!(aus_datei(text, "fremd0001", "anderer kalender").unwrap().unwrap().regeln.monate[0].tage, 3, "über den Namen");
        assert_eq!(aus_datei(text, "fremd0001", "Niemand").unwrap(), None);
        assert!(aus_datei("- nur eine Liste", "x", "y").is_err());
    }

    #[test]
    fn aus_kanka() {
        let daten = serde_json::json!({
            "months": [{"name": "Eins", "length": 41}, {"name": "Zwei", "length": 38}],
            "weekdays": ["A", "B"],
            "seasons": [{"name": "Frühling", "month": 1, "day": 1}],
            "years": {"1": "Siegesjahr", "x": "falsch"}
        });
        let r = Kalenderregeln::aus_kanka(&daten);
        assert_eq!(r.monate, [Monat { name: "Eins".into(), tage: 41, farbe: None }, Monat { name: "Zwei".into(), tage: 38, farbe: None }]);
        assert_eq!(r.wochentage, ["A", "B"]);
        assert_eq!(r.jahresnamen.get(&1).map(String::as_str), Some("Siegesjahr"));
        assert_eq!(r.zaehlung, Zaehlung::Rueckwaerts);
        assert!(r.maengel().is_empty());
        assert!(Kalenderregeln::default().maengel()[0].contains("mindestens einen Monat"));
    }
}
