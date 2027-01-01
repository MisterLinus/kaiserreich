//! Spielen (0.6.24): der Stand je Konto und was die Oberfläche davon sieht.
//!
//! Lösungen, Werte und Jahre verlassen den Kern erst, wenn sie aufgedeckt
//! sind, auch bei der Spielleitung.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::blind::Blindstand;
use super::{Kartenart, STUFEN, Spielefassung, Spieltag, Stufe, Thema, Zeitkarte, zuege};
use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::krypto;
use crate::raetsel::{self, ARTEN, Statistik, aus_hex, hex, tag_plus, werte_aus, wuerfle};

/// Was beim Dienst ein eigenes Fach hat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Spielart {
    Hoeher,
    Leicht,
    Mittel,
    Schwer,
    Zeitstrahl,
    Wettlauf,
    Jahr,
    Vierer,
}

pub const SPIELARTEN: [Spielart; 8] =
    [Spielart::Hoeher, Spielart::Leicht, Spielart::Mittel, Spielart::Schwer, Spielart::Zeitstrahl, Spielart::Wettlauf, Spielart::Jahr, Spielart::Vierer];

impl Spielart {
    pub fn wort(self) -> &'static str {
        match self {
            Spielart::Hoeher => "hoeher",
            Spielart::Leicht => "raten-leicht",
            Spielart::Mittel => "raten-mittel",
            Spielart::Schwer => "raten-schwer",
            Spielart::Zeitstrahl => "zeitstrahl",
            Spielart::Wettlauf => "wettlauf",
            Spielart::Jahr => "jahr",
            Spielart::Vierer => "vierer",
        }
    }

    /// Seit 0.6.25. Eine App mit 0.6.24 kennt diese Wörter nicht.
    fn ist_neu(self) -> bool {
        matches!(self, Spielart::Wettlauf | Spielart::Jahr | Spielart::Vierer)
    }

    pub fn stufe(self) -> Option<Stufe> {
        STUFEN.into_iter().find(|s| Spielart::von(*s) == self)
    }

    pub fn von(s: Stufe) -> Self {
        match s {
            Stufe::Leicht => Spielart::Leicht,
            Stufe::Mittel => Spielart::Mittel,
            Stufe::Schwer => Spielart::Schwer,
        }
    }
}

/// Unter diesem Namen kennt der Dienst das Spiel. Lesen kann er nichts davon.
pub fn fach(bereich: &str, art: Spielart) -> String {
    format!("{bereich}-{}", art.wort())
}

/// Ein Tagesspiel, angefangen oder beendet. So geht es auch zum Dienst.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tagesspiel {
    /// Höher oder Tiefer: jede Antwort, wahr für „höher“.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub schritte: Vec<bool>,
    /// Charakterraten: der genannte Name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub antwort: String,
    /// Die Spiele von 0.6.25: jeder Zug ([`super::zuege`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub zuege: Vec<String>,
    /// Zu welchem Rätsel die Züge gehören.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub raetsel: String,
    pub punkte: u32,
    /// Alles richtig.
    pub geloest: bool,
    pub fertig: bool,
    /// Damit war das ganze Tagesspiel beendet, bei Charakterraten also die
    /// letzte der drei Stufen.
    pub ganz: bool,
}

/// Ein Ergebnis auf dem Weg zum Dienst.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Brief {
    pub name: String,
    pub spiel: Tagesspiel,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Eigenes {
    pub spiel: Tagesspiel,
    /// Der Dienst hat genau diesen Stand.
    pub gesendet: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kartenverweis {
    pub kennung: String,
    pub art: Kartenart,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Runde {
    /// Von früh nach spät.
    pub gelegt: Vec<Kartenverweis>,
    pub aktuell: Option<Kartenverweis>,
    pub punkte: u32,
    /// Wohin die letzte Karte fälschlich kam.
    pub falsch: Option<usize>,
    pub fertig: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zeitstand {
    pub runde: Option<Runde>,
    pub rekord: u32,
    /// Was der Dienst je Tag schon hat.
    pub gemeldet: BTreeMap<String, u32>,
    /// Die beste Runde je Monat, die noch zu melden ist.
    pub offen: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bereichsstand {
    /// Tag, Spiel.
    pub tage: BTreeMap<String, BTreeMap<Spielart, Eigenes>>,
    /// Ebenso die Spiele von 0.6.25. Getrennt, weil eine App mit 0.6.24 sonst
    /// den ganzen Stand nicht lesen könnte.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub neue: BTreeMap<String, BTreeMap<Spielart, Eigenes>>,
    /// Bis zu welchem Tag dieses Gerät mit dem Dienst abgeglichen ist.
    pub abgeglichen: String,
    pub zeit: Zeitstand,
    pub blind: Blindstand,
}

/// Was jemand auf diesem Gerät gespielt hat, je Arbeitsbereich.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spielestand {
    pub bereiche: BTreeMap<String, Bereichsstand>,
}

/// Was die App über einen Artikel nachschlägt.
pub struct Nachschlag<'a> {
    pub titel: &'a dyn Fn(&str) -> Option<String>,
    pub jahr: &'a dyn Fn(i32) -> String,
}

impl Nachschlag<'_> {
    pub(super) fn name(&self, k: &str) -> String {
        (self.titel)(k).unwrap_or_else(|| "Nicht mehr da".into())
    }
}

pub(super) fn nein<T>(grund: &str) -> Ergebnis<T> {
    Err(Fehler::Raetsel { grund: grund.to_string() })
}

impl Bereichsstand {
    pub fn spiel(&self, tag: &str, art: Spielart) -> Option<&Tagesspiel> {
        self.mein(tag, art).map(|e| &e.spiel)
    }

    pub fn mein(&self, tag: &str, art: Spielart) -> Option<&Eigenes> {
        if art.ist_neu() { &self.neue } else { &self.tage }.get(tag)?.get(&art)
    }

    /// Ob seit `ab` etwas auf den Weg zum Dienst wartet.
    pub fn wartet(&self, ab: &str) -> bool {
        [&self.tage, &self.neue].into_iter().any(|t| t.range(ab.to_string()..).any(|(_, a)| a.values().any(|e| !e.gesendet)))
    }

    pub(super) fn eigenes(&mut self, tag: &str, art: Spielart) -> &mut Eigenes {
        if art.ist_neu() { &mut self.neue } else { &mut self.tage }.entry(tag.into()).or_default().entry(art).or_default()
    }

    /// „Höher“ oder „tiefer“. `schritt` ist die Frage, die die Seite zeigt:
    /// Ein doppelter Klick beantwortet nicht versehentlich die nächste.
    pub fn entscheide(&mut self, tag: &Spieltag, datum: &str, schritt: usize, hoeher: bool) -> Ergebnis<()> {
        let Some(runde) = &tag.hoeher else { return nein("Dieses Spiel gibt es heute nicht.") };
        let e = self.eigenes(datum, Spielart::Hoeher);
        if e.spiel.fertig {
            return nein("Das hast du heute schon beendet.");
        }
        if e.spiel.schritte.len() != schritt {
            return Ok(());
        }
        let (Some(a), Some(b)) = (runde.karten.get(schritt), runde.karten.get(schritt + 1)) else { return nein("Diese Frage gibt es nicht.") };
        e.spiel.schritte.push(hoeher);
        let richtig = (b.1 > a.1) == hoeher;
        e.spiel.punkte += u32::from(richtig);
        e.spiel.geloest = richtig && schritt + 2 == runde.karten.len();
        e.spiel.fertig = !richtig || e.spiel.geloest;
        e.spiel.ganz = e.spiel.fertig;
        e.gesendet = false;
        Ok(())
    }

    /// Der eine Versuch bei Charakterraten. Zwei Artikel mit demselben Namen
    /// zählen als derselbe.
    pub fn rate(&mut self, tag: &Spieltag, datum: &str, stufe: Stufe, kennung: &str, f: &Spielefassung, n: &Nachschlag) -> Ergebnis<()> {
        let Some(bild) = tag.raten.get(&stufe) else { return nein("Dieses Bild gibt es heute nicht.") };
        let erlaubt = if stufe == Stufe::Leicht { bild.antworten.iter().any(|k| k == kennung) } else { f.charaktere.iter().any(|k| k == kennung) };
        let (true, Some(name)) = (erlaubt, (n.titel)(kennung)) else { return nein("Diesen Namen gibt es hier nicht zu raten.") };
        if self.spiel(datum, Spielart::von(stufe)).is_some_and(|s| s.fertig) {
            return nein("Das hast du heute schon beendet.");
        }
        let ganz = STUFEN.iter().filter(|s| **s != stufe && tag.raten.contains_key(s)).all(|s| self.spiel(datum, Spielart::von(*s)).is_some_and(|x| x.fertig));
        let geloest = kennung == bild.kennung;
        let punkte = if geloest { stufe.punkte() } else { 0 };
        *self.eigenes(datum, Spielart::von(stufe)) = Eigenes { spiel: Tagesspiel { antwort: name, punkte, geloest, fertig: true, ganz, ..Default::default() }, gesendet: false };
        Ok(())
    }

    /// Übernimmt, was der Dienst hat: Fertiges gilt immer, sonst was weiter ist.
    pub fn uebernimm(&mut self, tag: &str, art: Spielart, fremd: &Tagesspiel) {
        if art == Spielart::Zeitstrahl {
            if fremd.fertig {
                self.zeit.gemeldet.insert(tag.into(), fremd.punkte);
                self.zeit.rekord = self.zeit.rekord.max(fremd.punkte);
            }
            return;
        }
        let meins = self.eigenes(tag, art);
        if fremd.fertig || !meins.spiel.fertig && (fremd.schritte.len(), fremd.zuege.len()) >= (meins.spiel.schritte.len(), meins.spiel.zuege.len()) {
            *meins = Eigenes { spiel: fremd.clone(), gesendet: true };
        }
    }

    // ---------- Zeitstrahl ----------

    /// Eine neue Runde. Eine laufende endet damit, ihr Ergebnis zählt.
    pub fn beginne_zeitstrahl(&mut self, f: &Spielefassung, heute: &str) -> Ergebnis<()> {
        if f.karten.len() < 2 {
            return nein("Für den Zeitstrahl gibt es noch zu wenige Karten.");
        }
        if let Some(r) = self.zeit.runde.take().filter(|r| !r.fertig) {
            self.zeit.werte(r.punkte, heute);
        }
        let mut r = Runde::default();
        r.gelegt.extend(ziehe(f, &r));
        r.aktuell = ziehe(f, &r);
        self.zeit.runde = Some(r);
        Ok(())
    }

    /// Legt die offene Karte an `stelle`: 0 heißt vor die erste.
    pub fn lege(&mut self, f: &Spielefassung, stelle: usize, punkte: u32, heute: &str) -> Ergebnis<()> {
        self.bereinige(f);
        let Some(r) = self.zeit.runde.as_mut().filter(|r| !r.fertig) else { return nein("Gerade läuft keine Runde.") };
        // Doppelter Klick: Diese Karte liegt schon.
        if r.punkte != punkte {
            return Ok(());
        }
        let Some(karte) = r.aktuell.clone().filter(|_| stelle <= r.gelegt.len()) else { return nein("Diese Stelle gibt es nicht.") };
        let Some(jahr) = jahr_von(f, &karte) else { return nein("Diese Karte gibt es nicht mehr.") };
        let liegt = |i: usize| r.gelegt.get(i).and_then(|k| jahr_von(f, k));
        let davor = stelle.checked_sub(1).and_then(liegt).is_none_or(|j| j <= jahr);
        let danach = liegt(stelle).is_none_or(|j| jahr <= j);
        if !(davor && danach) {
            r.falsch = Some(stelle);
            r.fertig = true;
        } else {
            r.gelegt.insert(stelle, karte);
            r.punkte += 1;
            r.aktuell = ziehe(f, r);
            r.fertig = r.aktuell.is_none();
        }
        if r.fertig {
            let punkte = r.punkte;
            self.zeit.werte(punkte, heute);
        }
        Ok(())
    }

    /// Nimmt heraus, was nicht mehr alle sehen dürfen. Die Punkte bleiben.
    pub fn bereinige(&mut self, f: &Spielefassung) {
        let Some(r) = self.zeit.runde.as_mut() else { return };
        r.gelegt.retain(|k| jahr_von(f, k).is_some());
        r.gelegt.sort_by_key(|k| jahr_von(f, k));
        if r.aktuell.as_ref().is_some_and(|k| jahr_von(f, k).is_none()) {
            r.aktuell = if r.fertig { None } else { ziehe(f, r) };
            r.falsch = None;
            r.fertig |= r.aktuell.is_none();
        }
    }
}

fn jahr_von(f: &Spielefassung, k: &Kartenverweis) -> Option<i32> {
    f.karten.iter().find(|z| z.kennung == k.kennung && z.art == k.art).map(|z| z.jahr)
}

/// Zieht zuerst ein Jahr und dann eine Karte daraus: So überwiegen die dicht
/// belegten Jahre nicht.
fn ziehe(f: &Spielefassung, r: &Runde) -> Option<Kartenverweis> {
    let mut jahre: BTreeMap<i32, Vec<&Zeitkarte>> = BTreeMap::new();
    for k in f.karten.iter().filter(|k| !r.gelegt.iter().any(|g| g.kennung == k.kennung && g.art == k.art)) {
        jahre.entry(k.jahr).or_default().push(k);
    }
    let karten = jahre.values().nth(wuerfle(jahre.len()))?;
    let k = karten[wuerfle(karten.len())];
    Some(Kartenverweis { kennung: k.kennung.clone(), art: k.art })
}

impl Zeitstand {
    fn bestes(&self, monat: &str) -> u32 {
        self.gemeldet.iter().filter(|(t, _)| t.starts_with(monat)).map(|(_, p)| *p).max().unwrap_or(0)
    }

    fn werte(&mut self, punkte: u32, heute: &str) {
        let monat = heute.get(..7).unwrap_or(heute);
        self.rekord = self.rekord.max(punkte);
        if punkte > self.bestes(monat) {
            let da = self.offen.entry(monat.into()).or_default();
            *da = punkte.max(*da);
        }
    }

    /// Was zu melden ist, mit dem Tag dafür. Der Dienst behält je Tag das
    /// erste Ergebnis. Ist heute schon vergeben, kommt der Rekord auf einen
    /// freien Tag derselben Woche im selben Monat, sonst wartet er.
    pub fn zu_melden(&mut self, heute: &str, nachfrist: i64) -> Vec<(String, u32)> {
        let frueh = tag_plus(heute, -nachfrist);
        self.offen = std::mem::take(&mut self.offen).into_iter().filter(|(m, p)| *p > self.bestes(m)).collect();
        // Ein alter Monat, für den kein Tag mehr offen ist, lässt sich nicht nachreichen.
        self.offen.retain(|m, _| m.as_str() >= frueh.get(..7).unwrap_or_default());
        let frei = |monat: &str| (0..=nachfrist).map(|n| tag_plus(heute, -n)).find(|t| t.starts_with(monat) && !self.gemeldet.contains_key(t));
        self.offen.iter().filter_map(|(m, p)| Some((frei(m)?, *p))).collect()
    }
}

// ---------- Ansicht ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lage {
    /// Der Vorrat ist leer, oder heute entfällt es.
    Fehlt,
    Offen,
    Angefangen,
    Fertig,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wertansicht {
    pub kennung: String,
    pub titel: String,
    /// Fehlt, solange er zu raten ist.
    pub wert: Option<String>,
    /// Ob die Antwort dazu stimmte; beim ersten Artikel gibt es keine.
    pub richtig: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hoeheransicht {
    pub lage: Lage,
    pub messung: &'static str,
    pub gruppe: &'static str,
    pub punkte: u32,
    pub hoechstens: usize,
    pub geloest: bool,
    /// Alle bisher gezeigten, der letzte ist die offene Frage.
    pub karten: Vec<Wertansicht>,
}

pub fn hoeher(tag: Option<&Spieltag>, spiel: Option<&Tagesspiel>, n: &Nachschlag) -> Hoeheransicht {
    let mut a = Hoeheransicht { lage: Lage::Fehlt, messung: "", gruppe: "", punkte: 0, hoechstens: super::KARTEN - 1, geloest: false, karten: vec![] };
    let Some((runde, thema)) = tag.and_then(|t| t.hoeher.as_ref()).and_then(|h| Some((h, Thema::aus_wort(&h.thema)?))) else { return a };
    let leer = Tagesspiel::default();
    let s = spiel.unwrap_or(&leer);
    a.lage = if s.fertig { Lage::Fertig } else if s.schritte.is_empty() { Lage::Offen } else { Lage::Angefangen };
    (a.messung, a.gruppe, a.punkte, a.geloest, a.hoechstens) = (thema.messung.wort(), thema.gruppe.wort(), s.punkte, s.geloest, runde.karten.len() - 1);
    let offen = s.schritte.len();
    // Nach dem Ende kommt keine weitere Frage.
    let zeigen = offen + if s.fertig { 1 } else { 2 };
    a.karten = runde
        .karten
        .iter()
        .take(zeigen)
        .enumerate()
        .map(|(i, (k, w))| Wertansicht {
            kennung: k.clone(),
            titel: n.name(k),
            wert: (i <= offen).then(|| if thema.messung.ist_jahr() { (n.jahr)(*w as i32) } else { w.to_string() }),
            // Falsch war höchstens die letzte Antwort.
            richtig: (i > 0 && i <= offen).then_some(i as u32 <= s.punkte),
        })
        .collect();
    a
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Antwort {
    pub kennung: String,
    pub titel: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rateansicht {
    pub stufe: Stufe,
    pub lage: Lage,
    pub punkte: u32,
    pub hoechstens: u32,
    /// Nur bei „Leicht“.
    pub antworten: Vec<Antwort>,
    pub geloest: bool,
    pub antwort: Option<String>,
    /// Erst nach der Antwort.
    pub loesung: Option<Antwort>,
}

pub fn raten(tag: Option<&Spieltag>, stand: &Bereichsstand, datum: &str, n: &Nachschlag) -> Vec<Rateansicht> {
    STUFEN
        .into_iter()
        .map(|stufe| {
            let mut a = Rateansicht { stufe, lage: Lage::Fehlt, punkte: 0, hoechstens: stufe.punkte(), antworten: vec![], geloest: false, antwort: None, loesung: None };
            let Some(bild) = tag.and_then(|t| t.raten.get(&stufe)) else { return a };
            let nenne = |k: &String| Antwort { kennung: k.clone(), titel: n.name(k) };
            a.antworten = bild.antworten.iter().map(nenne).collect();
            a.lage = Lage::Offen;
            if let Some(s) = stand.spiel(datum, Spielart::von(stufe)).filter(|s| s.fertig) {
                (a.lage, a.punkte, a.geloest, a.antwort, a.loesung) = (Lage::Fertig, s.punkte, s.geloest, Some(s.antwort.clone()), Some(nenne(&bild.kennung)));
            }
            a
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kartenansicht {
    pub kennung: String,
    pub art: Kartenart,
    pub titel: String,
    /// Fehlt, solange die Karte nicht liegt.
    pub jahr: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Zeitansicht {
    /// Genug Karten für eine Runde.
    pub moeglich: bool,
    pub laeuft: bool,
    pub fertig: bool,
    pub vollstaendig: bool,
    pub punkte: u32,
    pub rekord: u32,
    pub gelegt: Vec<Kartenansicht>,
    pub aktuell: Option<Kartenansicht>,
    /// Nach einem Fehler: wohin sie kam und wohin sie gehört.
    pub falsch: Option<usize>,
    pub richtig: Option<usize>,
}

pub fn zeitstrahl(f: &Spielefassung, z: &Zeitstand, n: &Nachschlag) -> Zeitansicht {
    let mut a = Zeitansicht { moeglich: f.karten.len() >= 2, rekord: z.rekord, ..Default::default() };
    let Some(r) = &z.runde else { return a };
    let zeige = |k: &Kartenverweis, offen: bool| Kartenansicht { kennung: k.kennung.clone(), art: k.art, titel: n.name(&k.kennung), jahr: jahr_von(f, k).filter(|_| offen).map(|j| (n.jahr)(j)) };
    (a.laeuft, a.fertig, a.punkte, a.falsch) = (!r.fertig, r.fertig, r.punkte, r.falsch);
    a.gelegt = r.gelegt.iter().map(|k| zeige(k, true)).collect();
    a.aktuell = r.aktuell.as_ref().map(|k| zeige(k, r.fertig));
    a.vollstaendig = r.fertig && r.falsch.is_none();
    a.richtig = r.falsch.and(r.aktuell.as_ref()).and_then(|k| jahr_von(f, k)).map(|j| r.gelegt.iter().filter(|g| jahr_von(f, g).is_some_and(|x| x < j)).count());
    a
}

// ---------- Die Seite „Spiele“ ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tageszeile {
    pub lage: Lage,
    pub erledigt: u32,
    pub von: u32,
}

fn zeile(lagen: &[Lage]) -> Tageszeile {
    let da: Vec<Lage> = lagen.iter().copied().filter(|l| *l != Lage::Fehlt).collect();
    let erledigt = da.iter().filter(|l| **l == Lage::Fertig).count();
    let lage = if da.is_empty() {
        Lage::Fehlt
    } else if erledigt == da.len() {
        Lage::Fertig
    } else if erledigt > 0 || da.contains(&Lage::Angefangen) {
        Lage::Angefangen
    } else {
        Lage::Offen
    };
    Tageszeile { lage, erledigt: erledigt as u32, von: da.len() as u32 }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Uebersicht {
    pub kaiserle: Tageszeile,
    pub hoeher: Tageszeile,
    pub raten: Tageszeile,
    pub wettlauf: Tageszeile,
    pub jahr: Tageszeile,
    pub vierer: Tageszeile,
    pub serie: u32,
    pub laengste: u32,
    pub zeitstrahl: Zeitansicht,
    pub blind_laeuft: bool,
    pub blind_listen: usize,
}

/// Kaiserles Stand steht in einer eigenen Datei, seine Regeln gelten unverändert.
pub struct Kaiserle<'a> {
    pub fassung: Option<&'a raetsel::Fassung>,
    pub stand: &'a raetsel::Spielstand,
}

impl Kaiserle<'_> {
    fn heute(&self, bereich: &str, tag: &str) -> Tageszeile {
        let lagen: Vec<Lage> = ARTEN
            .iter()
            .map(|art| {
                if !self.fassung.and_then(|f| f.tage.get(tag)).is_some_and(|t| t.contains_key(art)) {
                    return Lage::Fehlt;
                }
                match self.stand.spiel(bereich, tag, *art) {
                    Some(s) if s.fertig => Lage::Fertig,
                    Some(s) if !s.tipps.is_empty() => Lage::Angefangen,
                    _ => Lage::Offen,
                }
            })
            .collect();
        zeile(&lagen)
    }

    /// Ganz beendet: beide Rätsel, oder das eine, wenn das andere entfiel.
    fn beendet(&self, bereich: &str, tag: &str) -> bool {
        let entfiel = |art| {
            self.stand.ohne.get(bereich).and_then(|o| o.get(&art)).is_some_and(|o| o.contains(tag)) || self.fassung.and_then(|f| f.tage.get(tag)).is_some_and(|t| !t.contains_key(&art))
        };
        let fertig = |art| self.stand.spiel(bereich, tag, art).is_some_and(|s| s.fertig);
        ARTEN.iter().any(|a| fertig(*a)) && ARTEN.iter().all(|a| fertig(*a) || entfiel(*a))
    }
}

/// Die gemeinsame Serie: Tage, an denen mindestens ein Tagesspiel beendet ist.
fn serie(k: &Kaiserle, s: &Bereichsstand, bereich: &str, heute: &str) -> Statistik {
    let kaiserle = k.stand.spiele.get(bereich).into_iter().flat_map(|t| t.keys()).filter(|t| k.beendet(bereich, t));
    let andere = s.tage.iter().chain(&s.neue).filter(|(_, a)| a.values().any(|e| e.spiel.fertig && e.spiel.ganz)).map(|(t, _)| t);
    let tage: std::collections::BTreeSet<&String> = kaiserle.chain(andere).collect();
    werte_aus(tage.into_iter().map(|t| (t.as_str(), Some(1))), heute, |_| false)
}

pub fn uebersicht(f: &Spielefassung, s: &Bereichsstand, k: &Kaiserle, bereich: &str, tag: &str, n: &Nachschlag) -> Uebersicht {
    let heute = f.tage.get(tag);
    let serie = serie(k, s, bereich, tag);
    let h = hoeher(heute, s.spiel(tag, Spielart::Hoeher), n);
    let (w, j, v) = (zuege::wettlauf(f, s, tag, n), zuege::jahr(f, s, tag, n), zuege::vierer(f, s, tag));
    let gefunden = v.gruppen.iter().filter(|g| g.gefunden).count();
    let zeige = |lage: Lage, erledigt: usize, von: usize| if lage == Lage::Fehlt { zeile(&[]) } else { Tageszeile { lage, erledigt: erledigt as u32, von: von as u32 } };
    Uebersicht {
        kaiserle: k.heute(bereich, tag),
        hoeher: if h.lage == Lage::Fehlt { zeile(&[]) } else { Tageszeile { lage: h.lage, erledigt: h.punkte, von: h.hoechstens as u32 } },
        raten: zeile(&raten(heute, s, tag, n).iter().map(|r| r.lage).collect::<Vec<_>>()),
        wettlauf: zeige(w.lage, w.stufen, w.hoechstens),
        jahr: zeige(j.lage, j.beantwortet.len(), j.von),
        vierer: zeige(v.lage, gefunden, 4),
        serie: serie.serie,
        laengste: serie.laengste,
        zeitstrahl: zeitstrahl(f, &s.zeit, n),
        blind_laeuft: s.blind.lauf.is_some(),
        blind_listen: s.blind.listen.len(),
    }
}

// ---------- Über den Dienst ----------

fn zweck(bereich: &str, tag: &str, art: Spielart) -> Vec<u8> {
    format!("kaiserreich-spiel\0{bereich}\0{tag}\0{}", art.wort()).into_bytes()
}

impl Spielefassung {
    pub fn verschliesse_brief(&self, bereich: &str, tag: &str, art: Spielart, brief: &Brief) -> Option<String> {
        Some(hex(&krypto::versiegle(&self.ergebnisschluessel()?, &serde_json::to_vec(brief).ok()?, &zweck(bereich, tag, art))))
    }

    pub fn oeffne_brief(&self, bereich: &str, tag: &str, art: Spielart, daten: &str) -> Option<Brief> {
        serde_json::from_slice(&krypto::entsiegle(&self.ergebnisschluessel()?, &aus_hex(daten)?, &zweck(bereich, tag, art))?).ok()
    }
}

// ---------- Auf diesem Gerät ----------

impl Datenordner {
    fn spielestandpfad(&self, konto: &str) -> std::path::PathBuf {
        self.wurzel.join(".app").join("spiele").join("stand").join(format!("{konto}.json"))
    }

    pub fn lies_spielestand(&self, konto: &str) -> Spielestand {
        ablage::lies_bytes(&self.spielestandpfad(konto)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn schreibe_spielestand(&self, konto: &str, stand: &Spielestand) -> Ergebnis<()> {
        let pfad = self.spielestandpfad(konto);
        if let Some(o) = pfad.parent() {
            crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
        }
        ablage::schreibe_atomar(&pfad, &serde_json::to_vec(stand).expect("immer schreibbar"))
    }
}
