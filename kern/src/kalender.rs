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
            .map(|m| m.iter().map(|x| Monat { name: text(&x["name"]), tage: x["length"].as_u64().unwrap_or(0).min(10_000) as u16 }).collect())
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
        Self { monate, wochentage, jahreszeiten, jahresnamen, ..Default::default() }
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
    fn index(&self, jahr: i64) -> i64 {
        if self.rueckwaerts() && jahr < 0 { jahr } else { jahr - 1 }
    }

    fn jahr_aus_index(&self, index: i64) -> i64 {
        if self.rueckwaerts() && index < 0 { index } else { index + 1 }
    }

    fn tage_vor(&self, monat: u16) -> i64 {
        self.regeln.monate.iter().take(usize::from(monat).saturating_sub(1)).map(|m| i64::from(m.tage)).sum()
    }

    fn erster_tag(&self) -> Option<i64> {
        if self.rueckwaerts() {
            return None;
        }
        let d = self.regeln.erster_tag.unwrap_or(Weltdatum::tag(1, 1, 1).in_epoche(self.epochen().map(|_| 1)));
        Some(self.tageszahl_roh(self.jahr_von(&d), d.monat.unwrap_or(1), d.tag.unwrap_or(1)))
    }

    fn tageszahl_roh(&self, jahr: i64, monat: u16, tag: u16) -> i64 {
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

    /// Ein zufälliger Tag im Jahr des Datums, nie vor `nicht_vor`.
    pub fn zufallstag(&self, jahr: &Weltdatum, nicht_vor: Option<i64>, zufall: usize) -> Result<Weltdatum, String> {
        let (a, e) = self.spanne(&Weltdatum::jahr(jahr.jahr).in_epoche(jahr.epoche))?;
        let a = nicht_vor.map_or(a, |n| a.max(n));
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
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Erfundene Kalender mit dem Aufbau der Weltkalender: zehn Monate mit
    /// 403 Tagen, einer in Epochen, einer mit fünf Monaten, der am 5. Tag des
    /// 8. Monats beginnt.
    fn werk() -> Kalenderwerk {
        let laengen = [41, 38, 40, 41, 40, 41, 40, 41, 40, 41];
        let monate = |p: &str| laengen.iter().enumerate().map(|(i, t)| Monat { name: format!("{p}{}", i + 1), tage: *t }).collect::<Vec<_>>();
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
                    .map(|(n, t)| Monat { name: (*n).into(), tage: *t })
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
        assert_eq!(r.monate, [Monat { name: "Eins".into(), tage: 41 }, Monat { name: "Zwei".into(), tage: 38 }]);
        assert_eq!(r.wochentage, ["A", "B"]);
        assert_eq!(r.jahresnamen.get(&1).map(String::as_str), Some("Siegesjahr"));
        assert_eq!(r.zaehlung, Zaehlung::Rueckwaerts);
        assert!(r.maengel().is_empty());
        assert!(Kalenderregeln::default().maengel()[0].contains("mindestens einen Monat"));
    }
}
