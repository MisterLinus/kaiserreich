//! Die Spiele neben Kaiserle (0.6.24): Höher oder Tiefer, Charakterraten,
//! Zeitstrahl und Blindranking.
//!
//! Wie bei Kaiserle wählt immer die App der Spielleitung das Material: Nur sie
//! weiß, was wirklich alle sehen dürfen. Ihr [`Spieleplan`] liegt in
//! `spieleplan.dat`, die Spieler bekommen eine [`Spielefassung`] in
//! `spiele.dat`. Beide sind verschlossen wie die Dateien von Kaiserle, dessen
//! eigene Datei unverändert bleibt.
//!
//! Gespielt wird in [`stand`], gewertet in [`rangliste`].

use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::aufbau::Aufbau;
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::krypto;
use crate::raetsel::{Raetselart, Raetselplan, VORRAT, hex, oeffne_datei, sperre_pflege, tag_plus, verschliesse, wuerfle};
use crate::wiki::suche::grundform;
use crate::wiki::{Verzeichnis, Wiki};

pub mod blind;
pub mod rangliste;
pub mod stand;
pub mod tages;
pub mod zuege;

/// Der ganze Plan, nur bei der Spielleitung.
pub const PLANDATEI: &str = "spieleplan.dat";
/// Was ein Spieler bekommt.
pub const SPIELERDATEI: &str = "spiele.dat";
/// Eine Woche mehr als nötig, damit nicht jeden Tag eine neue Fassung hinausgeht.
const AUFFUELLEN: i64 = VORRAT + 7;
/// So viele Tage vor dem Spieltag stehen die Werte fest. Wer länger nicht
/// abgeglichen hat, spielt so trotzdem dasselbe wie die anderen.
pub const FEST_AB: i64 = 7;
/// So viele Artikel hat eine Runde „Höher oder Tiefer“.
pub const KARTEN: usize = 20;
/// So oft wird neu gemischt, bis der Mindestabstand überall stimmt.
const MISCHEN: usize = 40;

// ---------- Was es zu vergleichen gibt ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gruppe {
    Charaktere,
    Orte,
    Voelker,
    Organisationen,
    Familien,
    Ereignisse,
}

impl Gruppe {
    pub const ALLE: [Gruppe; 6] = [Gruppe::Charaktere, Gruppe::Orte, Gruppe::Voelker, Gruppe::Organisationen, Gruppe::Familien, Gruppe::Ereignisse];

    pub fn wort(self) -> &'static str {
        match self {
            Gruppe::Charaktere => "charaktere",
            Gruppe::Orte => "orte",
            Gruppe::Voelker => "voelker",
            Gruppe::Organisationen => "organisationen",
            Gruppe::Familien => "familien",
            Gruppe::Ereignisse => "ereignisse",
        }
    }

    /// Kategorie, dazugehörige und ausgenommene Unter-Kategorien. Ohne
    /// dazugehörige gelten alle.
    fn auswahl(self) -> (&'static str, &'static [&'static str], &'static [&'static str]) {
        match self {
            Gruppe::Charaktere => (Raetselart::Charakter.auswahl().0, Raetselart::Charakter.auswahl().1, &[]),
            Gruppe::Orte => (Raetselart::Ort.auswahl().0, Raetselart::Ort.auswahl().1, &[]),
            Gruppe::Voelker => ("voelker", &[], &[]),
            Gruppe::Organisationen => ("organisationen", &[], &[]),
            Gruppe::Familien => ("familien", &[], &["Stammbäume"]),
            Gruppe::Ereignisse => ("ereignisse", &[], &[]),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Messung {
    /// Wörter im Haupttext.
    Laenge,
    /// Andere Artikel, die auf ihn verweisen.
    Erwaehnungen,
    Geburt,
    Tod,
}

impl Messung {
    pub fn wort(self) -> &'static str {
        match self {
            Messung::Laenge => "laenge",
            Messung::Erwaehnungen => "erwaehnungen",
            Messung::Geburt => "geburt",
            Messung::Tod => "tod",
        }
    }

    pub fn ist_jahr(self) -> bool {
        matches!(self, Messung::Geburt | Messung::Tod)
    }

    /// Weit genug auseinander, dass die Frage fair ist.
    pub fn abstand(self, a: i64, b: i64) -> bool {
        if self.ist_jahr() {
            // Ein Jahr 0 gibt es nicht: Auf -1 folgt 1.
            let stelle = |j: i64| if j < 0 { j + 1 } else { j };
            return (stelle(a) - stelle(b)).abs() >= 2;
        }
        a != b && (a - b).abs() * 10 >= a.max(b)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thema {
    pub messung: Messung,
    pub gruppe: Gruppe,
}

impl Thema {
    /// Alle 14 Vergleiche.
    pub fn alle() -> Vec<Thema> {
        let mut aus = Vec::new();
        for messung in [Messung::Laenge, Messung::Erwaehnungen] {
            aus.extend(Gruppe::ALLE.map(|gruppe| Thema { messung, gruppe }));
        }
        aus.extend([Messung::Geburt, Messung::Tod].map(|messung| Thema { messung, gruppe: Gruppe::Charaktere }));
        aus
    }

    pub fn wort(self) -> String {
        format!("{}-{}", self.messung.wort(), self.gruppe.wort())
    }

    pub fn aus_wort(wort: &str) -> Option<Thema> {
        Self::alle().into_iter().find(|t| t.wort() == wort)
    }

    fn wert(self, s: &Stueck) -> Option<i64> {
        if s.gruppe != Some(self.gruppe) {
            return None;
        }
        match self.messung {
            Messung::Laenge => Some(i64::from(s.woerter)).filter(|n| *n > 0),
            Messung::Erwaehnungen => Some(i64::from(s.erwaehnungen)).filter(|n| *n > 0),
            Messung::Geburt => s.beginn.map(i64::from),
            Messung::Tod => s.ende.map(i64::from),
        }
    }
}

/// Ein Artikel, den alle sehen dürfen, mit dem, was alle an ihm sehen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stueck {
    pub titel: String,
    pub typ: String,
    pub unter: String,
    pub gruppe: Option<Gruppe>,
    pub woerter: u32,
    pub erwaehnungen: u32,
    /// Im Standardkalender.
    pub beginn: Option<i32>,
    pub ende: Option<i32>,
    pub bild: bool,
}

pub type Stoff = BTreeMap<String, Stueck>;

/// `offen` ist die Sicht eines Zuschauers auf `wiki`.
pub fn stoff(wiki: &Wiki, offen: &Verzeichnis, aufbau: &Aufbau) -> Stoff {
    let gruppen: Vec<(Gruppe, &str, Vec<String>, Vec<String>)> = Gruppe::ALLE
        .iter()
        .filter_map(|g| {
            let (typ, dabei, ohne) = g.auswahl();
            let k = aufbau.kategorie(typ)?;
            // Unter-Kategorien können umbenannt sein.
            let heute = |l: &[&str]| l.iter().map(|u| k.unter_heute(u).to_string()).collect();
            Some((*g, typ, heute(dabei), heute(ohne)))
        })
        .collect();
    let mut aus = Stoff::new();
    for e in offen.eintraege() {
        let unter = e.unter.clone().unwrap_or_default();
        let gruppe = gruppen.iter().find(|(_, typ, dabei, ohne)| *typ == e.typ && (dabei.is_empty() || dabei.contains(&unter)) && !ohne.contains(&unter)).map(|(g, ..)| *g);
        let woerter = gruppe.and_then(|_| crate::raetsel::haupttext(wiki.verzeichnis, offen, &e.kennung)).map_or(0, |(w, _)| w);
        let erwaehnt: HashSet<_> = offen.rueckverweise(&e.kennung).iter().map(|(k, _)| k).filter(|k| **k != e.kennung).collect();
        let jahr = |d: Option<crate::zeit::Weltdatum>| d.and_then(|d| wiki.standardjahr(&d, e.kalender.as_ref()));
        let stueck = Stueck {
            titel: e.titel.clone(),
            typ: e.typ.clone(),
            unter,
            gruppe,
            woerter,
            erwaehnungen: erwaehnt.len() as u32,
            beginn: jahr(e.beginn),
            ende: jahr(e.ende),
            bild: e.bild.as_ref().is_some_and(|b| !b.trim().is_empty()),
        };
        aus.insert(e.kennung.als_str().to_string(), stueck);
    }
    aus
}

// ---------- Der Plan der Spielleitung ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stufe {
    Leicht,
    Mittel,
    Schwer,
}

pub const STUFEN: [Stufe; 3] = [Stufe::Leicht, Stufe::Mittel, Stufe::Schwer];

impl Stufe {
    pub fn punkte(self) -> u32 {
        self as u32 + 1
    }
}

/// Eine Runde „Höher oder Tiefer“: Kennung und Wert, in fester Reihenfolge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hoeherrunde {
    pub thema: String,
    pub karten: Vec<(String, i64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ratebild {
    pub kennung: String,
    /// Bei „Leicht“ vier Kennungen, eine davon ist die Lösung.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub antworten: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Spieltag {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hoeher: Option<Hoeherrunde>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub raten: BTreeMap<Stufe, Ratebild>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spieleplan {
    /// Damit verschließen die Apps ihre Ergebnisse (Hex).
    schluessel: String,
    pub tage: BTreeMap<String, Spieltag>,
    /// Welche Themen in dieser Runde schon dran waren.
    #[serde(default)]
    themen: BTreeSet<String>,
    /// Welche Artikel ein Thema schon hatte.
    #[serde(default)]
    gezeigt: BTreeMap<String, BTreeSet<String>>,
    /// Wer in dieser Runde schon zu erraten war.
    #[serde(default)]
    gesichter: BTreeSet<String>,
}

impl Default for Spieleplan {
    fn default() -> Self {
        Self { schluessel: hex(&krypto::zufall::<32>()), tage: BTreeMap::new(), themen: BTreeSet::new(), gezeigt: BTreeMap::new(), gesichter: BTreeSet::new() }
    }
}

pub(crate) fn mische<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, wuerfle(i + 1));
    }
}

/// Was die Auswahl eines Tages bestimmt.
struct Umstand<'a> {
    stoff: &'a Stoff,
    /// „Nicht als Rätsel verwenden“, derselbe Haken wie bei Kaiserle.
    aus: &'a BTreeSet<String>,
    kaiserle: &'a Raetselplan,
    heute: &'a str,
}

impl Umstand<'_> {
    /// Der Haken wirkt wie bei Kaiserle erst ab dem nächsten Tag.
    fn gesperrt(&self, tag: &str, k: &str) -> bool {
        tag > self.heute && self.aus.contains(k)
    }

    fn kaiserle_am(&self, tag: &str) -> Option<&str> {
        self.kaiserle.tage.get(tag)?.get(&Raetselart::Charakter).map(|l| l.kennung.as_str())
    }

    /// Alle, die zu erraten sind: mit Bild und mit einem Namen, den kein
    /// anderer Charakter trägt.
    fn gesichter(&self) -> BTreeSet<&str> {
        let mut namen: BTreeMap<String, u32> = BTreeMap::new();
        let charaktere = || self.stoff.iter().filter(|(_, s)| s.gruppe == Some(Gruppe::Charaktere));
        for (_, s) in charaktere() {
            *namen.entry(grundform(&s.titel)).or_default() += 1;
        }
        charaktere().filter(|(k, s)| s.bild && !self.aus.contains(*k) && namen[&grundform(&s.titel)] == 1).map(|(k, _)| k.as_str()).collect()
    }
}

impl Spieleplan {
    /// Bringt den Plan auf den Stand des Stoffs und füllt den Vorrat auf.
    /// Was nicht mehr alle sehen dürfen, wird überall ersetzt, auch heute.
    pub fn pflege(&mut self, stoff: &Stoff, kaiserle: &Raetselplan, heute: &str) {
        let lage = Umstand { stoff, aus: &kaiserle.ausgeschlossen, kaiserle, heute };
        self.tage = self.tage.split_off(&tag_plus(heute, -14));
        let gesichter = lage.gesichter();
        let fest_bis = tag_plus(heute, FEST_AB);
        let kommende: Vec<String> = self.tage.range(heute.to_string()..).map(|(t, _)| t.clone()).collect();
        for tag in &kommende {
            self.pflege_hoeher(&lage, tag, *tag > fest_bis);
            self.pflege_raten(&lage, &gesichter, tag);
        }
        let letzter = self.tage.keys().next_back().cloned().unwrap_or_default();
        if letzter < tag_plus(heute, VORRAT) {
            for n in 0..=AUFFUELLEN {
                let tag = tag_plus(heute, n);
                if !self.tage.contains_key(&tag) {
                    self.tage.insert(tag.clone(), Spieltag::default());
                    self.setze_hoeher(&lage, &tag, None);
                    for stufe in STUFEN {
                        self.setze_gesicht(&lage, &gesichter, &tag, stufe);
                    }
                }
            }
        }
    }

    fn pflege_hoeher(&mut self, lage: &Umstand, tag: &str, frisch: bool) {
        let Some(alt) = self.tage.get(tag).and_then(|t| t.hoeher.clone()) else {
            // Was heute entfiel, bleibt so; ein künftiger Tag bekommt noch etwas.
            if tag > lage.heute {
                self.setze_hoeher(lage, tag, None);
            }
            return;
        };
        let Some(thema) = Thema::aus_wort(&alt.thema) else { return self.setze_hoeher(lage, tag, None) };
        let mut runde = alt.clone();
        let wert = |k: &str| lage.stoff.get(k).filter(|_| !lage.gesperrt(tag, k)).and_then(|s| thema.wert(s));
        if frisch {
            for (k, w) in &mut runde.karten {
                *w = wert(k).unwrap_or(*w);
            }
        }
        let passt = |k: &[(String, i64)]| k.windows(2).all(|p| thema.messung.abstand(p[0].1, p[1].1));
        let mut gut = passt(&runde.karten);
        for i in 0..runde.karten.len() {
            if gut && wert(&runde.karten[i].0).is_none() {
                gut = self.ersetze_karte(lage, tag, thema, &mut runde.karten, i);
            }
        }
        if !gut {
            return self.setze_hoeher(lage, tag, Some(thema));
        }
        if runde != alt {
            self.tage.entry(tag.to_string()).or_default().hoeher = Some(runde);
        }
    }

    /// Tauscht eine einzelne Karte aus, damit wer schon spielt möglichst
    /// dasselbe behält.
    fn ersetze_karte(&mut self, lage: &Umstand, tag: &str, thema: Thema, karten: &mut [(String, i64)], i: usize) -> bool {
        let mut alle = self.kandidaten(lage, tag, thema);
        alle.retain(|(k, w)| {
            let neben = [i.checked_sub(1), Some(i + 1)].into_iter().flatten().filter_map(|n| karten.get(n));
            !karten.iter().any(|(x, _)| x == k) && neben.into_iter().all(|(_, x)| thema.messung.abstand(*w, *x))
        });
        let Some(neu) = alle.into_iter().next() else { return false };
        self.gezeigt.entry(thema.wort()).or_default().insert(neu.0.clone());
        karten[i] = neu;
        true
    }

    /// Gemischt, zuerst was das Thema noch nicht hatte.
    fn kandidaten(&self, lage: &Umstand, tag: &str, thema: Thema) -> Vec<(String, i64)> {
        let mut alle: Vec<(String, i64)> = lage.stoff.iter().filter(|(k, _)| !lage.gesperrt(tag, k)).filter_map(|(k, s)| Some((k.clone(), thema.wert(s)?))).collect();
        mische(&mut alle);
        let gezeigt = self.gezeigt.get(&thema.wort());
        alle.sort_by_key(|(k, _)| gezeigt.is_some_and(|g| g.contains(k)));
        alle
    }

    fn ziehe(&self, lage: &Umstand, tag: &str, thema: Thema) -> Option<Vec<(String, i64)>> {
        for _ in 0..MISCHEN {
            let mut rest = self.kandidaten(lage, tag, thema);
            if rest.len() < KARTEN {
                return None;
            }
            let mut karten: Vec<(String, i64)> = Vec::with_capacity(KARTEN);
            while karten.len() < KARTEN {
                let Some(i) = rest.iter().position(|(_, w)| karten.last().is_none_or(|(_, l)| thema.messung.abstand(*w, *l))) else { break };
                karten.push(rest.remove(i));
            }
            if karten.len() == KARTEN {
                mische_erhaltend(&mut karten, thema.messung);
                return Some(karten);
            }
        }
        None
    }

    /// Lost ein Thema und seine Artikel aus, oder nur neue Artikel zu `thema`.
    fn setze_hoeher(&mut self, lage: &Umstand, tag: &str, thema: Option<Thema>) {
        let davor = self.tage.get(&tag_plus(tag, -1)).and_then(|t| t.hoeher.as_ref()).map(|h| h.thema.clone());
        let mut themen = Thema::alle();
        mische(&mut themen);
        // Erst was diese Runde noch fehlt, zuletzt das von gestern.
        themen.sort_by_key(|t| (Some(t.wort()) == davor, self.themen.contains(&t.wort())));
        if let Some(t) = thema {
            themen.retain(|x| *x != t);
            themen.insert(0, t);
        }
        let gefunden = themen.into_iter().find_map(|t| Some((t, self.ziehe(lage, tag, t)?)));
        let runde = gefunden.map(|(t, karten)| {
            let wort = t.wort();
            if !self.themen.insert(wort.clone()) && thema.is_none() {
                self.themen = BTreeSet::from([wort.clone()]);
            }
            let gezeigt = self.gezeigt.entry(wort.clone()).or_default();
            // Ist fast alles gezeigt, beginnt das Thema von vorn.
            if karten.iter().any(|(k, _)| gezeigt.contains(k)) {
                gezeigt.clear();
            }
            gezeigt.extend(karten.iter().map(|(k, _)| k.clone()));
            Hoeherrunde { thema: wort, karten }
        });
        self.tage.entry(tag.to_string()).or_default().hoeher = runde;
    }

    fn pflege_raten(&mut self, lage: &Umstand, gesichter: &BTreeSet<&str>, tag: &str) {
        let ist_heute = tag == lage.heute;
        for stufe in STUFEN {
            let da = self.tage.get(tag).and_then(|t| t.raten.get(&stufe)).cloned();
            let Some(mut bild) = da else {
                if !ist_heute {
                    self.setze_gesicht(lage, gesichter, tag, stufe);
                }
                continue;
            };
            let sichtbar = |k: &str| lage.stoff.get(k).is_some_and(|s| s.gruppe == Some(Gruppe::Charaktere));
            let taugt = lage.stoff.get(&bild.kennung).is_some_and(|s| s.bild) && sichtbar(&bild.kennung) && !lage.gesperrt(tag, &bild.kennung) && (ist_heute || lage.kaiserle_am(tag) != Some(&bild.kennung));
            if !taugt {
                self.gesichter.remove(&bild.kennung);
                self.setze_gesicht(lage, gesichter, tag, stufe);
                continue;
            }
            if stufe != Stufe::Leicht || bild.antworten.iter().all(|k| k == &bild.kennung || sichtbar(k) && !lage.gesperrt(tag, k)) && self.namen_verschieden(lage, &bild.antworten) {
                continue;
            }
            // Nur eine falsche Antwort ist weg: Das Bild bleibt.
            bild.antworten = self.antworten(lage, gesichter, tag, &bild.kennung);
            if bild.antworten.is_empty() {
                self.setze_gesicht(lage, gesichter, tag, stufe);
            } else if let Some(t) = self.tage.get_mut(tag) {
                t.raten.insert(stufe, bild);
            }
        }
    }

    fn namen_verschieden(&self, lage: &Umstand, kennungen: &[String]) -> bool {
        let namen: HashSet<String> = kennungen.iter().filter_map(|k| lage.stoff.get(k)).map(|s| grundform(&s.titel)).collect();
        namen.len() == 4
    }

    fn setze_gesicht(&mut self, lage: &Umstand, gesichter: &BTreeSet<&str>, tag: &str, stufe: Stufe) {
        let heutige: HashSet<String> = self.tage.get(tag).into_iter().flat_map(|t| &t.raten).filter(|(s, _)| **s != stufe).map(|(_, b)| b.kennung.clone()).collect();
        let frei = |runde: &BTreeSet<String>| -> Vec<String> {
            gesichter.iter().filter(|k| !runde.contains(**k) && !heutige.contains(**k) && lage.kaiserle_am(tag) != Some(**k)).map(|k| k.to_string()).collect()
        };
        let mut wahl = frei(&self.gesichter);
        if wahl.is_empty() {
            // Alle waren dran: von vorn, aber nicht gleich mit den letzten.
            self.gesichter.clear();
            wahl = frei(&self.gesichter);
            let zuletzt: HashSet<String> =
                self.tage.range(..tag.to_string()).rev().flat_map(|(_, t)| t.raten.values()).map(|b| b.kennung.clone()).take(gesichter.len() / 4).collect();
            if wahl.iter().any(|k| !zuletzt.contains(k)) {
                wahl.retain(|k| !zuletzt.contains(k));
            }
        }
        let neu = (!wahl.is_empty()).then(|| wahl.swap_remove(wuerfle(wahl.len()))).and_then(|kennung| {
            let antworten = if stufe == Stufe::Leicht { self.antworten(lage, gesichter, tag, &kennung) } else { Vec::new() };
            (stufe != Stufe::Leicht || !antworten.is_empty()).then_some(Ratebild { kennung, antworten })
        });
        let Some(t) = self.tage.get_mut(tag) else { return };
        match neu {
            Some(b) => {
                self.gesichter.insert(b.kennung.clone());
                t.raten.insert(stufe, b);
            }
            None => {
                t.raten.remove(&stufe);
            }
        }
    }

    /// Vier verschiedene Namen, die Lösung dabei. Leer, wenn es nicht genug
    /// gibt. Am liebsten aus derselben Unter-Kategorie.
    fn antworten(&self, lage: &Umstand, gesichter: &BTreeSet<&str>, tag: &str, kennung: &str) -> Vec<String> {
        let unter = lage.stoff.get(kennung).map(|s| s.unter.clone()).unwrap_or_default();
        // Die Lösungen der anderen Stufen stehen hier nie zur Wahl.
        let andere: HashSet<&str> = self.tage.get(tag).into_iter().flat_map(|t| t.raten.values()).map(|b| b.kennung.as_str()).collect();
        let mut falsch: Vec<&str> = gesichter.iter().copied().filter(|k| *k != kennung && !andere.contains(k)).collect();
        mische(&mut falsch);
        falsch.sort_by_key(|k| lage.stoff.get(*k).is_none_or(|s| s.unter != unter));
        let mut aus: Vec<String> = falsch.into_iter().take(3).map(str::to_string).collect();
        if aus.len() < 3 {
            return Vec::new();
        }
        aus.push(kennung.to_string());
        mische(&mut aus);
        aus
    }

    /// Was alle bekommen. Vergangene Tage bleiben zu Hause.
    pub fn fassung(&self, stoff: &Stoff, aus: &BTreeSet<String>, heute: &str, ranglisten: Option<rangliste::Ranglisten>) -> Spielefassung {
        let mut artikel: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        for (k, s) in stoff {
            artikel.entry(s.typ.clone()).or_default().entry(s.unter.clone()).or_default().push(k.clone());
        }
        let charaktere = stoff.iter().filter(|(_, s)| s.gruppe == Some(Gruppe::Charaktere)).map(|(k, _)| k.clone()).collect();
        Spielefassung {
            schluessel: self.schluessel.clone(),
            tage: self.tage.range(heute.to_string()..).map(|(t, x)| (t.clone(), x.clone())).collect(),
            charaktere,
            karten: zeitkarten(stoff, aus),
            artikel,
            ranglisten,
            mehr: tages::Mehr::default(),
        }
    }
}

/// Die gezogene Folge bevorzugt am Ende, was übrig blieb. Ein paar Tausche,
/// die den Abstand wahren, nehmen ihr dieses Muster.
fn mische_erhaltend(karten: &mut [(String, i64)], messung: Messung) {
    let passt = |k: &[(String, i64)], i: usize| [i.checked_sub(1).map(|v| (v, i)), Some((i, i + 1))].into_iter().flatten().all(|(a, b)| k.get(b).is_none_or(|y| messung.abstand(k[a].1, y.1)));
    for _ in 0..karten.len() * 5 {
        let (a, b) = (wuerfle(karten.len()), wuerfle(karten.len()));
        karten.swap(a, b);
        if !passt(karten, a) || !passt(karten, b) {
            karten.swap(a, b);
        }
    }
}

// ---------- Was jede App zum Spielen braucht ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kartenart {
    Geburt,
    Tod,
    Ereignis,
}

/// Eine Karte für den Zeitstrahl.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zeitkarte {
    pub kennung: String,
    pub art: Kartenart,
    pub jahr: i32,
}

/// Geburten, Todesfälle und Ereignisse. Wessen Name sein Jahr schon nennt,
/// ist nicht dabei.
fn zeitkarten(stoff: &Stoff, aus: &BTreeSet<String>) -> Vec<Zeitkarte> {
    let mut karten = Vec::new();
    for (k, s) in stoff.iter().filter(|(k, _)| !aus.contains(*k)) {
        let arten: &[(Kartenart, Option<i32>)] = match s.gruppe {
            Some(Gruppe::Charaktere) => &[(Kartenart::Geburt, s.beginn), (Kartenart::Tod, s.ende)],
            Some(Gruppe::Ereignisse) => &[(Kartenart::Ereignis, s.beginn)],
            _ => continue,
        };
        let verraten = |j: i32| s.titel.split(|c: char| !c.is_ascii_digit()).any(|z| z == j.unsigned_abs().to_string());
        karten.extend(arten.iter().filter_map(|(art, j)| Some(Zeitkarte { kennung: k.clone(), art: *art, jahr: (*j).filter(|j| !verraten(*j))? })));
    }
    karten
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spielefassung {
    schluessel: String,
    pub tage: BTreeMap<String, Spieltag>,
    /// Welche Namen es zu raten gibt.
    pub charaktere: Vec<String>,
    pub karten: Vec<Zeitkarte>,
    /// Alles, was alle sehen dürfen, je Kategorie und Unter-Kategorie.
    pub artikel: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranglisten: Option<rangliste::Ranglisten>,
    /// Die Tagesspiele von 0.6.25. Eine App mit 0.6.24 überliest sie.
    #[serde(skip_serializing_if = "tages::Mehr::ist_leer")]
    pub mehr: tages::Mehr,
}

impl Spielefassung {
    pub fn als_datei(&self) -> Vec<u8> {
        verschliesse(self, SPIELERDATEI)
    }

    pub(crate) fn ergebnisschluessel(&self) -> Option<krypto::Schluessel> {
        krypto::Schluessel::aus(&crate::raetsel::aus_hex(&self.schluessel)?)
    }

    pub fn alle_sehen(&self, kennung: &str) -> bool {
        self.artikel.values().flat_map(BTreeMap::values).any(|l| l.iter().any(|k| k == kennung))
    }
}

impl Arbeitsbereich {
    /// Fehlt die Datei, beginnt ein neuer Plan. Eine unlesbare wird nie überschrieben.
    pub fn spieleplan(&self) -> Ergebnis<Spieleplan> {
        let pfad = self.ordner.join(PLANDATEI);
        if !pfad.exists() {
            return Ok(Spieleplan::default());
        }
        oeffne_datei(&ablage::lies_bytes(&pfad)?, PLANDATEI).ok_or_else(|| Fehler::EinstellungUnlesbar { pfad, grund: "Der Plan der Spiele ist beschädigt.".into() })
    }

    /// Beim Spieler: die Fassung aus dem letzten Abgleich.
    pub fn spielefassung(&self) -> Option<Spielefassung> {
        oeffne_datei(&ablage::lies_bytes(&self.ordner.join(SPIELERDATEI)).ok()?, SPIELERDATEI)
    }
}

/// Zwei Geräte haben den Plan der Spiele verschieden gepflegt: Einer gilt
/// ganz. Haben sie ihn getrennt begonnen, ist es der ältere, denn mit seinem
/// Schlüssel sind schon Ergebnisse verschlossen. Falsch, wenn einer der Pläne
/// nicht lesbar ist; dann bleibt die Datei, wie sie ist.
pub(crate) fn vereine_plandatei(pfad: &std::path::Path, fremd: &[u8], hier_gilt: bool) -> Ergebnis<bool> {
    let _sperre = sperre_pflege();
    let lies = |b: &[u8]| oeffne_datei::<Spieleplan>(b, PLANDATEI);
    let (Some(hier), Some(dort)) = (ablage::lies_bytes(pfad).ok().and_then(|b| lies(&b)), lies(fremd)) else {
        return Ok(false);
    };
    let alter = |p: &Spieleplan| (p.tage.keys().next().cloned().unwrap_or_else(|| "9".into()), p.schluessel.clone());
    let hier_gilt = if hier.schluessel == dort.schluessel { hier_gilt } else { alter(&hier) < alter(&dort) };
    if !hier_gilt && hier != dort {
        ablage::schreibe_atomar(pfad, &verschliesse(&dort, PLANDATEI))?;
    }
    Ok(true)
}

impl Datenordner {
    fn spielepfad(&self, bereich: &Arbeitsbereich) -> std::path::PathBuf {
        self.wurzel.join(".app").join("spiele").join(format!("fassung-{}.dat", bereich.angaben.id))
    }

    /// Pflegt den Plan und legt die Fassung bereit, nach Kaiserle: Dessen
    /// Charakter des Tages darf hier nicht vorkommen. Ohne `welt` fehlen die
    /// Tagesspiele von 0.6.25; ein Fehler dort hält die übrigen nicht auf.
    pub fn bereite_spiele_fuer(&self, bereich: &Arbeitsbereich, stoff: &Stoff, welt: Option<&tages::Welt>, heute: &str) -> Ergebnis<Spielefassung> {
        let ranglisten = self.ranglisten(bereich.angaben.id.als_str(), heute);
        let _sperre = sperre_pflege();
        let kaiserle = bereich.raetselplan()?;
        let alt = bereich.spieleplan()?;
        let mut plan = alt.clone();
        plan.pflege(stoff, &kaiserle, heute);
        if plan != alt {
            ablage::schreibe_atomar(&bereich.ordner.join(PLANDATEI), &verschliesse(&plan, PLANDATEI))?;
        }
        let mut fassung = plan.fassung(stoff, &kaiserle.ausgeschlossen, heute, ranglisten);
        fassung.mehr = welt.and_then(|w| bereich.pflege_tagesspiele(w, stoff, &kaiserle.ausgeschlossen, heute).ok()).unwrap_or_default();
        let (pfad, bytes) = (self.spielepfad(bereich), fassung.als_datei());
        if ablage::lies_bytes(&pfad).ok().as_deref() != Some(bytes.as_slice()) {
            if let Some(o) = pfad.parent() {
                crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
            }
            ablage::schreibe_atomar(&pfad, &bytes)?;
        }
        Ok(fassung)
    }

    /// Ohne Spiele oder nach einem Fehler geht nichts Altes hinaus.
    pub(crate) fn raeume_spielefassung(&self, bereich: &Arbeitsbereich) {
        let _ = crate::platte::remove_file(self.spielepfad(bereich));
    }

    pub(crate) fn spielefassung_bytes(&self, bereich: &Arbeitsbereich) -> Option<Vec<u8>> {
        if !bereich.angaben.einstellungen.wiki.raetsel {
            return None;
        }
        ablage::lies_bytes(&self.spielepfad(bereich)).ok()
    }

    /// Dieselbe Fassung zum Spielen, ohne den Plan neu zu pflegen.
    pub fn bereitgelegte_spiele(&self, bereich: &Arbeitsbereich) -> Option<Spielefassung> {
        oeffne_datei(&self.spielefassung_bytes(bereich)?, SPIELERDATEI)
    }
}

#[cfg(test)]
mod tests;
