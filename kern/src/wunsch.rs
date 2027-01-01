//! Wunsch-Grundwerte (0.6.26): Sind diese Grundwerte zu erreichen, und wie?
//!
//! Fest stehen Volk, Klasse und alles, was schon gewählt ist. Gesucht wird
//! über die Kaufpunkte, die Herkunft, falls sie noch fehlt, weitere
//! Eigenschaften und die freien Grundwertwahlen bis zum Ziel-Level. Die Suche
//! rechnet jeden Grundwert mit einer kleinen Formel nach, und jeder gezeigte
//! Weg geht danach durch den Rechner und den Prüfknopf. Was die Formel nicht
//! abbildet, steht in `offen`: Dann heißt es „nichts gefunden“ statt „nicht
//! möglich“.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::{Lauf, TAEGLICH, ganz, immer};
use crate::bogen::{Aufstieg, Bogen, Punkte, Wahl};
use crate::bogenpruefung::{Gruppe, befunde};
use crate::bruch::Bruch;
use crate::kennung::Kennung;
use crate::regelwerk::{Eintrag, Regelwerk};

/// Mehr zeigt die App nicht.
const WEGE: usize = 3;
/// Mehr freie Wahlen zugleich durchsucht sie nicht.
const PLAETZE: usize = 8;
/// So viele Zusammenstellungen je Gruppe von Eigenschaften.
const SAETZE: usize = 20_000;
/// So viele Grundwerte und Arten freier Wahlen fasst eine Wirkung.
const GRUNDWERTE: usize = 12;
const ARTEN: usize = 8;
/// So viele Stände prüft die Suche genau, wenn sie den nächstliegenden sucht.
const NAHE: usize = 300;

/// Ein Grundwertpunkt, den man sich auf einem Level aussucht.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Levelwahl {
    pub level: u32,
    pub id: String,
    pub minus: bool,
}

/// Ein Grundwert am Ende eines Weges.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wegwert {
    pub id: String,
    /// Gekaufte Punkte.
    pub punkte: i64,
    /// Auf dem Ziel-Level.
    pub wert: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weg {
    pub ziel: u32,
    /// Leer, wenn die Herkunft schon feststeht oder keine hilft.
    pub herkunft: String,
    /// Was an Eigenschaften dazukommt.
    pub eigenschaften: Vec<String>,
    pub wahlen: Vec<Levelwahl>,
    pub werte: Vec<Wegwert>,
    pub kosten: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Ergebnis {
    pub ziel: u32,
    /// So viele Kaufpunkte gibt es bis zum Ziel-Level.
    pub punkte: i64,
    pub wege: Vec<Weg>,
    /// Der nächstliegende Stand, wenn es keinen Weg gibt.
    pub naechster: Option<Weg>,
    /// Woran es scheitert.
    pub gruende: Vec<String>,
    /// Was nicht mitgeprüft ist. Nur wenn das leer ist, gilt „nicht möglich“.
    pub offen: Vec<String>,
}

/// Ein Grundwert, soweit er schon feststeht.
struct Lage {
    id: String,
    name: String,
    wunsch: Option<i64>,
    /// Ab hier kosten Punkte.
    kaufstart: i64,
    kauf_hoechstens: Option<i64>,
    /// Startwert, Herkunft und Eigenschaften.
    beginn: i64,
    /// Mit allem zusammen bei der Erstellung.
    anfang: Option<i64>,
    /// Was auf Leveln von selbst kommt.
    spaeter: i64,
    /// Schon getroffene Wahlen auf späteren Leveln.
    gewaehlt: i64,
    deckel: Option<i64>,
    /// Dauerhafte freie Einträge.
    danach: Vec<(String, Bruch)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Platz {
    level: u32,
    nur: Vec<String>,
    /// Der höhere Deckel für den, der hier gewählt wird.
    deckel: Option<i64>,
    minus: bool,
}

/// Was ein Satz neuer Eigenschaften mit den Grundwerten macht. Klein und
/// kopierbar, denn davon vergleicht die Suche Hunderttausende.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
struct Wirkt {
    /// Je Grundwert: Herkunft, sofort, später.
    je: [[i8; 3]; GRUNDWERTE],
    /// Wie viele freie Wahlen jeder Art dazukommen, siehe `Suche::arten`.
    plaetze: [u8; ARTEN],
}

impl Wirkt {
    fn und(mut self, b: &Wirkt) -> Wirkt {
        for (x, y) in self.je.iter_mut().flatten().zip(b.je.iter().flatten()) {
            *x = x.saturating_add(*y);
        }
        for (x, y) in self.plaetze.iter_mut().zip(b.plaetze) {
            *x = x.saturating_add(y);
        }
        self
    }

    fn an(&self, i: usize) -> (i64, i64, i64) {
        let [a, b, c] = self.je[i].map(i64::from);
        (a, b, c)
    }
}

/// Einträge als Stellen in der Liste der Möglichkeiten.
#[derive(Debug, Clone, Copy, Default)]
struct Satz {
    wer: u128,
    /// Womit sie sich nicht vertragen.
    feinde: u128,
    wirkt: Wirkt,
}

impl Satz {
    fn und(&self, b: &Satz) -> Option<Satz> {
        (self.feinde & b.wer == 0 && self.wer & (b.feinde | b.wer) == 0).then(|| Satz { wer: self.wer | b.wer, feinde: self.feinde | b.feinde, wirkt: self.wirkt.und(&b.wirkt) })
    }

    fn zahl(&self) -> usize {
        self.wer.count_ones() as usize
    }
}

/// Was ein Grundwert mit diesen Wahlen braucht: Punkte, Kosten, Wert.
type Kauf = (i64, i64, i64);

struct Suche<'a> {
    l: Lauf<'a>,
    lagen: Vec<Lage>,
    frei: Vec<Platz>,
    /// Die Arten freier Wahlen, die neue Eigenschaften bringen.
    arten: Vec<Platz>,
    budget: i64,
    offen: BTreeSet<String>,
}

fn rund(b: Bruch) -> Option<i64> {
    let n = b.gerundet();
    (ganz(n) == b).then_some(n)
}

/// Der Bogen mit allen Leveln bis zum Ziel.
fn auf_level(b: &Bogen, ziel: u32) -> Bogen {
    let mut aus = b.clone();
    for l in 0..=ziel {
        if !aus.aufstiege.iter().any(|a| a.level == l) {
            aus.aufstiege.push(Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() });
        }
    }
    aus.aufstiege.sort_by_key(|a| a.level);
    aus
}

fn vertraegt(a: &Eintrag, b: &Eintrag) -> bool {
    a.id != b.id && !a.schliesst_aus.contains(&b.id) && !b.schliesst_aus.contains(&a.id)
}

impl<'a> Suche<'a> {
    fn neu(r: &'a Regelwerk, grund: &'a Bogen, ziel: u32, wunsch: &BTreeMap<String, i64>) -> Self {
        let l = Lauf::neu(r, grund);
        let mut offen = BTreeSet::new();
        let ids: BTreeSet<&str> = r.liste("grundwert").map(|e| e.id.as_str()).collect();
        let lagen = r
            .liste("grundwert")
            .map(|g| {
                let id = g.id.as_str();
                let summe = |bis: bool| -> Bruch { l.auf(id, "plus", ziel).filter(|a| (a.ab == 0) == bis).fold(Bruch::NULL, |s, a| s + if a.w.je == id { a.w.wert } else { l.staerke(a, ziel).0 }) };
                if l.auf(id, "plus", ziel).any(|a| ids.contains(a.w.je.as_str()) || a.ab > 0 && a.w.wert < Bruch::NULL) {
                    offen.insert(format!("„{}“ hängt von einer Regel ab, die die Suche nicht nachrechnet.", g.name));
                }
                let start = l.auf(id, "setzt", ziel).last().map_or(l.zahl("grundwert_start").unwrap_or_default(), |a| a.w.wert).gerundet();
                let wahl = |vorsatz: &str, null: bool| l.gewaehlte(vorsatz).iter().filter(|(x, w)| *w == id && (*x == 0) == null).count() as i64;
                let gesetzt = l.wirkungen.iter().filter(|a| a.ab <= ziel && a.w.art == "setzt" && a.w.ziel.strip_prefix("deckel:") == Some(id)).map(|a| a.w.wert).max();
                // Ein Deckel, den eine schon getroffene Wahl hebt.
                let da: Vec<u32> = l.gewaehlte("grundwert:").iter().filter(|(_, w)| *w == id).map(|(x, _)| *x).collect();
                let deckel = gesetzt.or(l.zahl("grundwert_hoechstens")).map(|d| d.gerundet().max(da.iter().filter_map(|x| wahldeckel(&l, *x)).max().unwrap_or(0)));
                let kauf_hoechstens = l.kauf_hoechstens(id);
                Lage {
                    id: id.into(),
                    name: g.name.clone(),
                    wunsch: wunsch.get(id).copied(),
                    kaufstart: l.kaufstart(id),
                    kauf_hoechstens,
                    beginn: start + summe(true).gerundet() + wahl("grundwert:", true) - wahl("grundwert_minus:", true),
                    anfang: kauf_hoechstens.map(|h| h.max(start)),
                    spaeter: summe(false).gerundet(),
                    gewaehlt: wahl("grundwert:", false) - wahl("grundwert_minus:", false),
                    deckel,
                    danach: ["setzt", "plus", "mal"]
                        .into_iter()
                        .flat_map(|art| l.freie().filter(move |(a, ..)| a.art == art && a.ziel == id && !a.zeitweilig && a.id != TAEGLICH && a.seit_level <= ziel).map(|(a, ..)| (a.art.clone(), a.wert)).collect::<Vec<_>>())
                        .collect(),
                }
            })
            .collect();
        let mut frei: Vec<Platz> = Vec::new();
        for a in l.wirkungen.iter().filter(|a| a.w.art == "plus" && a.ab <= ziel) {
            let minus = match a.w.ziel.as_str() {
                "wahl:grundwert" => false,
                "wahl:grundwert_minus" => true,
                _ => continue,
            };
            for _ in 0..l.staerke(a, ziel).0.gerundet().max(0) {
                frei.push(Platz { level: a.ab, nur: a.w.nur.clone(), deckel: wahldeckel(&l, a.ab), minus });
            }
        }
        // Schon getroffene Wahlen belegen je einen Platz, den spätesten, der passt.
        for (vorsatz, minus) in [("grundwert:", false), ("grundwert_minus:", true)] {
            for (level, id) in l.gewaehlte(vorsatz) {
                let passt = |p: &Platz| p.minus == minus && p.level <= level && (p.nur.is_empty() || p.nur.iter().any(|n| n == id));
                if let Some(i) = (0..frei.len()).filter(|i| passt(&frei[*i])).max_by_key(|i| (frei[*i].level, !frei[*i].nur.is_empty())) {
                    frei.remove(i);
                }
            }
        }
        let budget = l.budgets().0.iter().find(|x| x.id == "kaufpunkte").map_or(0, |x| x.hat);
        Self { l, lagen, frei, arten: vec![], budget, offen }
    }

    /// Was ein Eintrag mit den Grundwerten macht. `None`, wenn die Suche es
    /// nicht nachrechnen kann.
    fn wirkt(&mut self, e: &Eintrag, ziel: u32) -> Option<Wirkt> {
        let mut aus = Wirkt::default();
        let gehoben = e.liste == "herkunft";
        for w in e.wirkungen.iter().chain(immer(e)) {
            let grundwert = self.lagen.iter().position(|g| g.id == w.ziel);
            if w.ziel.strip_prefix("deckel:").is_some_and(|d| d == "wahl:grundwert" || self.lagen.iter().any(|g| g.id == d)) {
                return None;
            }
            let wahl = matches!(w.ziel.as_str(), "wahl:grundwert" | "wahl:grundwert_minus");
            if grundwert.is_none() && !wahl || matches!(w.art.as_str(), "vorteil" | "nachteil") || w.ab_level > ziel {
                continue;
            }
            if w.art != "plus" || !w.je.is_empty() || w.ab_level > 0 && w.wert < Bruch::NULL {
                return None;
            }
            let n = rund(w.wert).and_then(|n| i8::try_from(n).ok())?;
            match grundwert {
                Some(i) if gehoben && w.ab_level == 0 => aus.je[i][0] += n,
                Some(i) if w.ab_level == 0 => aus.je[i][1] += n,
                Some(i) => aus.je[i][2] += n,
                None => {
                    let art = Platz { level: w.ab_level, nur: w.nur.clone(), deckel: wahldeckel(&self.l, w.ab_level), minus: w.ziel.ends_with("minus") };
                    let stelle = self.arten.iter().position(|a| *a == art).unwrap_or_else(|| {
                        self.arten.push(art);
                        self.arten.len() - 1
                    });
                    *aus.plaetze.get_mut(stelle)? += u8::try_from(n).ok()?;
                }
            }
        }
        Some(aus)
    }

    /// Alle freien Wahlen, die dieser Satz und der Bogen zusammen haben.
    fn plaetze(&self, w: &Wirkt) -> Vec<Platz> {
        let dazu = self.arten.iter().zip(w.plaetze).flat_map(|(a, n)| std::iter::repeat_n(a.clone(), n.into()));
        self.frei.iter().cloned().chain(dazu).collect()
    }

    /// Der Wert mit `p` gekauften Punkten, oder `None`, wenn etwas davon nicht
    /// geht oder verfiele. `hier` sind die Wahlen, die auf ihn fallen.
    fn wert(&self, g: &Lage, d: (i64, i64, i64), hier: &[&Platz], p: i64) -> Option<i64> {
        if p > 0 && g.kauf_hoechstens.is_some_and(|h| g.kaufstart + d.0 + p > h) {
            return None;
        }
        let zaehle = |null: bool| hier.iter().filter(|x| (x.level == 0) == null).map(|x| if x.minus { -1 } else { 1 }).sum::<i64>();
        let s0 = g.beginn + d.0 + d.1 + p + zaehle(true);
        if g.anfang.is_some_and(|h| s0 > h) {
            return None;
        }
        let deckel = g.deckel.map(|x| x.max(hier.iter().filter_map(|x| x.deckel).max().unwrap_or(0)));
        let dazu = |s: i64, n: i64| deckel.map_or(s + n, |x| if s + n > x { s.max(x) } else { s + n });
        let s = dazu(dazu(s0, g.spaeter + d.2), g.gewaehlt);
        let n = zaehle(false);
        if n > 0 && deckel.is_some_and(|x| s + n > x) {
            return None;
        }
        let mut w = ganz(s + n);
        for (art, wert) in &g.danach {
            w = match art.as_str() {
                "setzt" => *wert,
                "plus" => w + *wert,
                _ => w * *wert,
            };
        }
        Some(w.gerundet())
    }

    /// Alle sinnvollen Käufe, aufsteigend. Ohne Wunsch wird nichts gekauft.
    fn kaeufe(&self, g: &Lage, d: (i64, i64, i64), hier: &[&Platz]) -> Vec<Kauf> {
        let start = g.kaufstart + d.0;
        let hoechstens = if g.wunsch.is_none() { 0 } else { g.kauf_hoechstens.or(g.deckel).map_or(40, |h| (h - start).max(0)) };
        (0..=hoechstens).filter_map(|p| Some((p, self.l.kosten("kosten_grundwert", start, start + p), self.wert(g, d, hier, p)?))).collect()
    }
}

/// Hebt eine Regel den Deckel für das, was auf diesem Level gewählt wird?
fn wahldeckel(l: &Lauf, level: u32) -> Option<i64> {
    l.wirkungen.iter().filter(|a| a.ab > 0 && a.ab == level && a.w.art == "setzt" && a.w.ziel == "deckel:wahl:grundwert").map(|a| a.w.wert.gerundet()).max()
}

/// Je Grundwert, Wirkung darauf, freien Wahlen und Auswahl davon alle Käufe.
type Tafel = HashMap<(usize, (i64, i64, i64), [u8; ARTEN], usize), Vec<Kauf>>;

/// Eine Verteilung: Fehlbetrag, Kosten, je Grundwert die Plätze und der Kauf.
struct Verteilung {
    fehlt: i64,
    kosten: i64,
    je: Vec<(usize, Kauf)>,
}

/// Verteilt Plätze und Punkte am günstigsten. Ohne `naehe` nur, wenn jeder
/// Wunsch erfüllt ist, egal was es kostet; sonst der kleinste Fehlbetrag, den
/// die Punkte hergeben.
fn verteile(s: &Suche, w: &Wirkt, plaetze: &[Platz], tafel: &mut Tafel, naehe: bool) -> Option<Verteilung> {
    let alle = 1usize << plaetze.len();
    let muss: usize = plaetze.iter().enumerate().filter(|(_, p)| p.minus).map(|(i, _)| 1 << i).sum();
    // (belegte Plätze, Fehlbetrag) → (Kosten, Weg dorthin)
    let mut stand: BTreeMap<(usize, i64), (i64, Vec<(usize, Kauf)>)> = BTreeMap::from([((0, 0), (0, vec![]))]);
    for (i, g) in s.lagen.iter().enumerate() {
        let mut moeglich: Vec<(usize, i64, Kauf)> = vec![];
        for sub in 0..alle {
            let hier: Vec<&Platz> = (0..plaetze.len()).filter(|n| sub >> n & 1 == 1).map(|n| &plaetze[n]).collect();
            if hier.iter().any(|p| !(p.nur.is_empty() || p.nur.contains(&g.id)) || g.wunsch.is_none() && !p.minus) {
                continue;
            }
            let schluessel = (i, w.an(i), w.plaetze, sub);
            let kaeufe = tafel.entry(schluessel).or_insert_with(|| s.kaeufe(g, w.an(i), &hier));
            let Some(wunsch) = g.wunsch else {
                moeglich.extend(kaeufe.first().map(|k| (sub, 0, *k)));
                continue;
            };
            if naehe {
                let mut bisher = i64::MAX;
                for k in kaeufe.iter() {
                    let fehlt = (wunsch - k.2).max(0);
                    if fehlt < bisher {
                        bisher = fehlt;
                        moeglich.push((sub, fehlt, *k));
                    }
                }
            } else {
                moeglich.extend(kaeufe.iter().find(|k| k.2 >= wunsch).map(|k| (sub, 0, *k)));
            }
        }
        let mut neu: BTreeMap<(usize, i64), (i64, Vec<(usize, Kauf)>)> = BTreeMap::new();
        for ((belegt, fehlt), (kosten, weg)) in &stand {
            for (sub, f, k) in moeglich.iter().filter(|(sub, ..)| sub & belegt == 0) {
                let gesamt = kosten + k.1;
                if naehe && gesamt > s.budget {
                    continue;
                }
                let platz = neu.entry((belegt | sub, fehlt + f)).or_insert((i64::MAX, vec![]));
                if gesamt < platz.0 {
                    *platz = (gesamt, weg.iter().copied().chain([(*sub, *k)]).collect());
                }
            }
        }
        stand = neu;
        if stand.is_empty() {
            return None;
        }
    }
    stand.into_iter().filter(|((belegt, _), _)| belegt & muss == muss).min_by_key(|((belegt, fehlt), (kosten, _))| (*fehlt, *kosten, belegt.count_ones())).map(|((_, fehlt), (kosten, je))| Verteilung { fehlt, kosten, je })
}

fn weg(s: &Suche, ziel: u32, eintraege: &[&Eintrag], plaetze: &[Platz], v: &Verteilung) -> Weg {
    let mut aus = Weg { ziel, kosten: v.kosten, ..Default::default() };
    for e in eintraege {
        if e.liste == "herkunft" { aus.herkunft = e.id.clone() } else { aus.eigenschaften.push(e.id.clone()) }
    }
    for (g, (sub, k)) in s.lagen.iter().zip(&v.je) {
        aus.werte.push(Wegwert { id: g.id.clone(), punkte: k.0, wert: k.2 });
        aus.wahlen.extend(plaetze.iter().enumerate().filter(|(n, _)| sub >> n & 1 == 1).map(|(_, p)| Levelwahl { level: p.level, id: g.id.clone(), minus: p.minus }));
    }
    aus.wahlen.sort_by(|a, b| (a.level, a.minus, &a.id).cmp(&(b.level, b.minus, &b.id)));
    aus
}

/// Der Bogen mit diesem Weg. Level, die er noch nicht hat, bleiben weg.
fn mit(b: &Bogen, w: &Weg) -> Bogen {
    let mut aus = b.clone();
    for x in &w.werte {
        aus.grundwerte.retain(|p| p.id != x.id || p.punkte == 0);
        match aus.grundwerte.iter_mut().find(|p| p.id == x.id) {
            Some(p) => p.punkte = x.punkte,
            None if x.punkte > 0 => aus.grundwerte.push(Punkte { id: x.id.clone(), punkte: x.punkte, ..Default::default() }),
            None => {}
        }
    }
    let neu = w.eigenschaften.iter().map(|v| ("eigenschaft", v)).chain((!w.herkunft.is_empty()).then_some(("herkunft", &w.herkunft)));
    for (art, v) in neu.filter(|(art, v)| !b.wahl.iter().any(|x| x.art == *art && x.vorlage == **v)) {
        aus.wahl.push(Wahl { id: Kennung::neu().to_string(), art: art.into(), vorlage: v.clone(), ..Default::default() });
    }
    if w.wahlen.iter().any(|x| x.level == 0) && !aus.aufstiege.iter().any(|a| a.level == 0) {
        aus.aufstiege.insert(0, Aufstieg { id: "stufe-0".into(), ..Default::default() });
    }
    for x in &w.wahlen {
        if let Some(a) = aus.aufstiege.iter_mut().find(|a| a.level == x.level) {
            a.gewaehlt.push(format!("{}:{}", if x.minus { "grundwert_minus" } else { "grundwert" }, x.id));
        }
    }
    aus
}

/// Übernimmt einen Weg, soweit er jetzt schon gilt: Wahlen späterer Level
/// bleiben weg, und mehr Punkte, als es heute gibt, gibt er nicht aus.
pub fn uebernimm(r: &Regelwerk, b: &Bogen, w: &Weg) -> Bogen {
    let mut aus = mit(b, w);
    let zu_viel = |b: &Bogen| Lauf::neu(r, b).budgets().0.iter().any(|x| x.id == "kaufpunkte" && x.ausgegeben > x.hat);
    while zu_viel(&aus) {
        // Zuerst vom teuersten: So bleiben die meisten Punkte verteilt.
        let l = Lauf::neu(r, &aus);
        let Some(id) = aus.grundwerte.iter().filter(|p| p.punkte > 0 && r.eintrag(&p.id).is_some()).max_by_key(|p| r.eintrag(&p.id).map_or(0, |e| l.kaufstart(&e.id) + p.punkte)).map(|p| p.id.clone()) else { break };
        aus.grundwerte.iter_mut().filter(|p| p.id == id).for_each(|p| p.punkte -= 1);
    }
    aus
}

/// Was an einem Bogen nicht stimmt, als Texte zum Vergleichen.
fn schlimmes(r: &Regelwerk, b: &Bogen) -> BTreeSet<String> {
    befunde(r, b).into_iter().filter(|x| matches!(x.gruppe, Gruppe::Fehler | Gruppe::Grenze)).map(|x| x.text).collect()
}

/// Alle Sätze aus `pool` mit höchstens `hoechstens` Einträgen, die sich
/// vertragen, nach Größe.
fn saetze(pool: &[Satz], hoechstens: usize) -> (Vec<Vec<Satz>>, bool) {
    let mut aus = vec![vec![(Satz::default(), 0)]];
    let mut zahl = 1;
    for n in 0..hoechstens {
        let mut neu = vec![];
        for (satz, ab) in &aus[n] {
            neu.extend(pool.iter().enumerate().skip(*ab).filter_map(|(i, x)| Some((satz.und(x)?, i + 1))));
            if zahl + neu.len() > SAETZE {
                return (aus.into_iter().map(ohne_stelle).collect(), false);
            }
        }
        zahl += neu.len();
        aus.push(neu);
    }
    (aus.into_iter().map(ohne_stelle).collect(), true)
}

fn ohne_stelle(l: Vec<(Satz, usize)>) -> Vec<Satz> {
    l.into_iter().map(|x| x.0).collect()
}

/// Sucht Wege zu den Wünschen auf dem Ziel-Level. `halt` sagt, wann Schluss ist.
pub fn suche(r: &Regelwerk, b: &Bogen, ziel: u32, wunsch: &BTreeMap<String, i64>, halt: &dyn Fn() -> bool) -> Ergebnis {
    let heute = b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0);
    let ziel = ziel.clamp(heute, heute.max(99));
    let mut aus = Ergebnis { ziel, ..Default::default() };
    let hat = |art: &str| b.wahl.iter().any(|w| w.art == art && !w.vorlage.is_empty());
    if !hat("volk") || !(hat("klasse") || hat("unterklasse")) {
        aus.offen.push("Wähle zuerst Volk und Klasse. Davon hängen die Grundwerte ab.".into());
        return aus;
    }
    if b.uebernommen.iter().any(|u| u.ziel == "level" || r.eintrag(&u.ziel).is_some_and(|e| e.liste == "grundwert")) {
        aus.offen.push("Die Grundwerte dieses Charakters stammen aus einem alten Bogen. Dafür kann die App keine Wege suchen.".into());
        return aus;
    }
    let mut grund = auf_level(b, ziel);
    grund.grundwerte.clear();
    let mut s = Suche::neu(r, &grund, ziel, wunsch);
    aus.punkte = s.budget;
    if s.lagen.iter().all(|g| g.wunsch.is_none()) {
        aus.offen.push("Trag mindestens einen Wunschwert ein.".into());
        return aus;
    }

    // ---- Was dazukommen könnte ----
    let da: Vec<&Eintrag> = b.wahl.iter().filter(|w| !w.entfallen).filter_map(|w| r.eintrag(&w.vorlage)).collect();
    let passt = |e: &Eintrag| !da.iter().any(|d| !vertraegt(d, e));
    let gewollt: Vec<bool> = s.lagen.iter().map(|g| g.wunsch.is_some()).collect();
    let hilft = |w: &Wirkt| w.plaetze.iter().any(|n| *n > 0) || w.je.iter().zip(&gewollt).any(|(d, g)| *g && d.iter().any(|n| *n > 0));
    let mut offen: BTreeSet<String> = std::mem::take(&mut s.offen);
    if s.lagen.len() > GRUNDWERTE {
        aus.offen.push("Diese Regeln haben mehr Grundwerte, als die Suche fasst.".into());
        return aus;
    }
    let mut alle: Vec<&Eintrag> = vec![];
    let mut wirkungen: Vec<Wirkt> = vec![];
    for e in r.liste("eigenschaft").chain(r.liste("herkunft").filter(|_| !hat("herkunft"))).filter(|e| e.ist_waehlbar() && passt(e)) {
        match s.wirkt(e, ziel) {
            Some(w) if alle.len() < 128 => {
                alle.push(e);
                wirkungen.push(w);
            }
            _ => drop(offen.insert(format!("„{}“ rechnet die Suche nicht mit.", e.name))),
        }
    }
    let feinde = |e: &Eintrag| -> u128 { alle.iter().enumerate().filter(|(_, x)| x.id != e.id && !vertraegt(x, e)).map(|(i, _)| 1 << i).sum() };
    let einzeln: Vec<Satz> = alle.iter().zip(&wirkungen).enumerate().map(|(i, (e, w))| Satz { wer: 1 << i, feinde: feinde(e), wirkt: *w }).collect();
    let heikle: u128 = einzeln.iter().filter(|x| x.feinde != 0).map(|x| x.wer).sum();
    // Anderes, das einen Grundwert heben könnte und noch zu wählen wäre.
    for (art, name) in [("skill", "Skills"), ("element", "Elemente"), ("kampfkunst", "Kampfkünste")] {
        if r.liste(art).any(|e| e.ist_waehlbar() && passt(e) && s.wirkt(e, ziel).is_none_or(|w| hilft(&w))) {
            offen.insert(format!("{name}, die Grundwerte ändern, rechnet die Suche nicht mit."));
        }
    }
    if crate::kampf::nebenklasse_ab(r).is_some_and(|ab| ab <= ziel) && !b.wahl.iter().any(|w| w.art.starts_with("neben")) {
        offen.insert("Die Nebenklasse steht noch nicht fest. Was sie an Grundwerten brächte, ist nicht dabei.".into());
    }
    let grenzen: BTreeMap<String, i64> = s.l.grenzen().into_iter().filter(|g| g.art == "eigenschaft").map(|g| (g.gruppe.to_lowercase(), (g.hoechstens - g.hat).max(0))).collect();
    let unterschiede: Vec<(String, String, i64)> = r
        .liste("zahl")
        .filter_map(|z| {
            let teile = <[&str; 3]>::try_from(z.id.strip_prefix("unterschied_")?.split('_').collect::<Vec<_>>()).ok()?;
            (teile[0] == "eigenschaft").then_some(())?;
            Some((teile[1].to_string(), teile[2].to_string(), s.l.zahl(&z.id)?.gerundet()))
        })
        .collect();
    let schon = |gruppe: &str| b.wahl.iter().filter(|w| w.art == "eigenschaft" && !w.von_hand).filter(|w| r.eintrag(&w.vorlage).is_some_and(|e| e.gruppe.to_lowercase() == gruppe)).count() as i64;
    let mut gruppen: BTreeMap<String, Vec<Satz>> = BTreeMap::new();
    for (e, x) in alle.iter().zip(&einzeln) {
        // Eine Herkunft ist keine Gruppe von Eigenschaften.
        let gruppe = if e.liste == "herkunft" { "=herkunft".into() } else { e.gruppe.to_lowercase() };
        if hilft(&x.wirkt) || unterschiede.iter().any(|(a, b, _)| *a == gruppe || *b == gruppe) {
            gruppen.entry(gruppe).or_default().push(*x);
        }
    }
    let mut namen: Vec<String> = vec![];
    let mut auswahl: Vec<Vec<Vec<Satz>>> = vec![];
    for (gruppe, pool) in gruppen {
        let hoechstens = if gruppe == "=herkunft" { 1 } else { grenzen.get(&gruppe).map_or(pool.len(), |n| *n as usize) };
        let (saetze, fertig) = saetze(&pool, hoechstens.min(pool.len()));
        if !fertig {
            offen.insert("Es gibt zu viele Eigenschaften, um alle Zusammenstellungen zu prüfen.".into());
        }
        namen.push(gruppe);
        auswahl.push(saetze);
    }
    let erlaubt = |zahlen: &[usize]| {
        let n = |gruppe: &str| schon(gruppe) + namen.iter().position(|x| x == gruppe).map_or(0, |i| zahlen[i] as i64);
        unterschiede.iter().all(|(a, b, d)| {
            let jetzt = (n(a) - n(b)).abs();
            // Was schon jetzt schief ist, muss der Weg nicht geraderücken, nur nicht verschlimmern.
            jetzt <= *d || jetzt <= (schon(a) - schon(b)).abs() && zahlen.iter().enumerate().all(|(i, z)| *z == 0 || namen[i] != *a && namen[i] != *b)
        })
    };

    // ---- Die Suche, kleinste Sätze zuerst ----
    let vorher = schlimmes(r, &grund);
    let (mut tafel, mut gesehen) = (Tafel::new(), HashSet::<Wirkt>::new());
    // Was nicht reicht, nach der Schätzung: Fehlbetrag, Größe, Kosten.
    let mut nahe: BTreeMap<(i64, usize, i64), Vec<Satz>> = BTreeMap::new();
    let mut naehe_zahl = 0;
    let mut einzelpreise: HashMap<(usize, (i64, i64, i64), [u8; ARTEN]), (i64, i64)> = HashMap::new();
    let mut hoechste: Vec<i64> = vec![i64::MIN; s.lagen.len()];
    let mut knapp: Option<i64> = None;
    let mut angehalten = false;
    let groesste: usize = auswahl.iter().map(|a| a.len() - 1).sum();
    let wer = |x: Satz| -> Vec<&Eintrag> { alle.iter().enumerate().filter(|(i, _)| x.wer >> i & 1 == 1).map(|(_, e)| *e).collect() };
    'groesse: for groesse in 0..=groesste {
        let mut treffer: Vec<(i64, usize, Weg, Vec<String>)> = vec![];
        let mut je_wirkung: HashMap<Wirkt, usize> = HashMap::new();
        // Alle Aufteilungen dieser Größe auf die Gruppen.
        let mut stapel: Vec<Vec<usize>> = vec![vec![]];
        let mut teilungen: Vec<Vec<usize>> = vec![];
        while let Some(t) = stapel.pop() {
            let rest = groesse - t.iter().sum::<usize>();
            if t.len() == auswahl.len() {
                if rest == 0 && erlaubt(&t) {
                    teilungen.push(t);
                }
                continue;
            }
            stapel.extend((0..=rest.min(auswahl[t.len()].len() - 1)).map(|n| t.iter().copied().chain([n]).collect()));
        }
        for teilung in teilungen {
            // Gruppe für Gruppe, Gleichwertiges zusammengelegt: gleiche Wirkung
            // und dieselben Einträge, die sich mit anderen nicht vertragen.
            let mut stand = vec![Satz::default()];
            for (i, (a, n)) in auswahl.iter().zip(&teilung).enumerate() {
                let letzte = i + 1 == auswahl.len();
                let mut je: HashMap<(Wirkt, u128), usize> = HashMap::new();
                let mut neu = vec![];
                for bisher in &stand {
                    if halt() {
                        angehalten = true;
                        break 'groesse;
                    }
                    for x in a[*n].iter().filter_map(|x| bisher.und(x)) {
                        let schon = je.entry((x.wirkt, if letzte { 0 } else { x.wer & heikle })).or_default();
                        *schon += 1;
                        if *schon <= WEGE {
                            neu.push(x);
                        }
                    }
                }
                stand = neu;
            }
            for satz in stand {
                let w = satz.wirkt;
                if gesehen.contains(&w) {
                    continue;
                }
                if halt() {
                    angehalten = true;
                    break 'groesse;
                }
                let plaetze = s.plaetze(&w);
                if plaetze.len() > PLAETZE || plaetze.iter().any(|p| p.minus && p.level > 0) {
                    offen.insert("Es gibt mehr freie Grundwertwahlen, als die Suche durchprobiert.".into());
                    gesehen.insert(w);
                    continue;
                }
                // Erst die Schätzung: jeder Wunsch für sich, als fiele jede freie
                // Wahl auf ihn. Reicht selbst das nicht, reicht es nie.
                let (mut kosten, mut fehlt) = (0, 0);
                for (i, g) in s.lagen.iter().enumerate() {
                    let Some(wunsch) = g.wunsch else { continue };
                    let (preis, hoch) = *einzelpreise.entry((i, w.an(i), w.plaetze)).or_insert_with(|| {
                        let hier: Vec<&Platz> = plaetze.iter().filter(|p| !p.minus && (p.nur.is_empty() || p.nur.contains(&g.id))).collect();
                        // Jede Auswahl davon, denn eine Wahl zu viel verfiele.
                        let alle: Vec<Kauf> = (0..1usize << hier.len()).flat_map(|sub| s.kaeufe(g, w.an(i), &(0..hier.len()).filter(|n| sub >> n & 1 == 1).map(|n| hier[n]).collect::<Vec<_>>())).collect();
                        let hoch = alle.iter().map(|k| k.2).max().unwrap_or(i64::MIN / 64);
                        (alle.iter().filter(|k| k.2 >= wunsch.min(hoch)).map(|k| k.1).min().unwrap_or(0), hoch)
                    });
                    hoechste[i] = hoechste[i].max(hoch);
                    kosten += preis;
                    fehlt += (wunsch - hoch).max(0);
                }
                let voll = if fehlt == 0 && kosten <= s.budget { verteile(&s, &w, &plaetze, &mut tafel, false) } else { None };
                match voll {
                    Some(v) if v.kosten <= s.budget => {
                        let n = je_wirkung.entry(w).or_default();
                        *n += 1;
                        // Ein paar Sätze mit derselben Wirkung, falls einer die Prüfung nicht besteht.
                        if *n <= WEGE {
                            let eintraege = wer(satz);
                            let ids = eintraege.iter().map(|e| e.id.clone()).collect();
                            treffer.push((v.kosten, v.je.iter().map(|x| x.0.count_ones() as usize).sum(), weg(&s, ziel, &eintraege, &plaetze, &v), ids));
                        }
                    }
                    andere => {
                        if fehlt == 0 {
                            let k = andere.map_or(kosten, |v| v.kosten);
                            knapp = Some(knapp.map_or(k, |x| x.min(k)));
                        }
                        nahe.entry((fehlt + (kosten - s.budget).max(0), groesse, kosten)).or_default().push(satz);
                        naehe_zahl += 1;
                        if naehe_zahl > 2 * NAHE {
                            let mut da = 0;
                            nahe.retain(|_, l| {
                                l.truncate(NAHE.saturating_sub(da));
                                da += l.len();
                                !l.is_empty()
                            });
                            naehe_zahl = da;
                        }
                        gesehen.insert(w);
                    }
                }
            }
        }
        treffer.sort_by(|a, b| (a.0, a.1, &a.3).cmp(&(b.0, b.1, &b.3)));
        for (_, _, w, ids) in treffer {
            if aus.wege.len() >= WEGE || halt() {
                break;
            }
            // Derselbe Weg mit einer Eigenschaft mehr hilft niemandem.
            let enthalten = aus.wege.iter().any(|x| x.eigenschaften.iter().chain([&x.herkunft]).filter(|e| !e.is_empty()).all(|e| ids.contains(e)));
            if !enthalten {
                if besteht(r, &grund, &w, wunsch, &vorher) {
                    aus.wege.push(w);
                } else {
                    offen.insert("Ein gefundener Weg hat die Regelprüfung nicht bestanden und steht deshalb nicht da.".into());
                }
            }
        }
        if aus.wege.len() >= WEGE {
            break;
        }
    }
    if aus.wege.is_empty() {
        if angehalten {
            offen.insert("Die Zeit hat nicht gereicht, um alles zu prüfen.".into());
        }
        let mut beste: Vec<(i64, usize, i64, Weg)> = vec![];
        for satz in nahe.into_values().flatten().take(NAHE) {
            if angehalten && beste.len() >= 20 {
                break;
            }
            let plaetze = s.plaetze(&satz.wirkt);
            if let Some(v) = verteile(&s, &satz.wirkt, &plaetze, &mut tafel, true) {
                beste.push((v.fehlt, satz.zahl(), v.kosten, weg(&s, ziel, &wer(satz), &plaetze, &v)));
            }
        }
        beste.sort_by_key(|x| (x.0, x.1, x.2));
        aus.naechster = beste.into_iter().map(|x| x.3).take(20).find(|w| besteht(r, &grund, w, &BTreeMap::new(), &vorher));
        for (g, hoch) in s.lagen.iter().zip(&hoechste) {
            if let Some(x) = g.wunsch.filter(|x| *hoch < *x && *hoch > i64::MIN) {
                aus.gruende.push(format!("„{}“ kommt auf Level {ziel} höchstens auf {hoch}, gewünscht ist {x}.", g.name));
            }
        }
        if aus.gruende.is_empty() {
            aus.gruende.push(match knapp {
                Some(k) => format!("Jeder Wert für sich ginge, zusammen reichen die Punkte nicht: Der günstigste Weg kostet {k}, es gibt {}.", s.budget),
                None => "Jeder Wert für sich ginge, aber nicht alle zusammen: Was den einen hebt, fehlt dem anderen.".into(),
            });
        }
        aus.offen = offen.into_iter().collect();
    }
    aus
}

/// Ob Rechner und Prüfknopf den Weg bestätigen.
fn besteht(r: &Regelwerk, grund: &Bogen, w: &Weg, wunsch: &BTreeMap<String, i64>, vorher: &BTreeSet<String>) -> bool {
    let b = mit(grund, w);
    let l = Lauf::neu(r, &b);
    let wert = |id: &str| r.eintrag(id).map_or(i64::MIN, |e| l.grundwert(&e.id, w.ziel, false).wert.gerundet());
    w.werte.iter().all(|x| wert(&x.id) == x.wert) && wunsch.iter().all(|(id, n)| wert(id) >= *n) && schlimmes(r, &b).is_subset(vorher)
}

#[cfg(test)]
#[path = "wunsch_tests.rs"]
mod tests;
