//! Rechnet einen Charakterbogen nach dem Regelwerk aus (0.6.1).
//!
//! Alle Zahlen und Formeln kommen aus dem [`Regelwerk`]. Fest im Programm
//! stehen nur diese Kennungen, unter denen es nachsieht:
//!
//! - Liste `zahl`: `grundwert_start`, `grundwert_hoechstens`, `kaufpunkte`,
//!   `kosten_grundwert`, `probe_hoechstens`, `kosten_probe`,
//!   `punkte_je_level`, `ungeuebt`, `probe_wuerfel`, `probe_immer_erfolg`,
//!   `probe_immer_fehlschlag`, und je Vorrat `start_<Vorrat>_fest` und
//!   `<Vorrat>_je_level`. Der Würfel am Anfang hat so viele Seiten wie der
//!   feste Teil, aufgerundet. Dazu, wenn es sie gibt: `wuerfel_bonus` (Tabelle
//!   nach Level, die Seiten beim Sonderzuwachs), `grundwert_kauf_hoechstens`,
//!   `anzahl_<art>` (so viele Skills oder geübte Waffen zu Beginn, mehr gibt
//!   eine Wirkung auf `wahl:<art>`), `hoechstens_<art>_<gruppe>` und
//!   `unterschied_<art>_<gruppe>_<gruppe>` für das Aussuchen.
//! - Liste `wert`: `waffenangriff` für die Attacke mit einer Waffe und
//!   `regeneration_<Vorrat>` in Prozent.
//!
//! **Ziele einer Wirkung:** die Kennung eines Grundwerts, eines berechneten
//! Werts, eines Vorrats, einer Probe oder einer `zahl` je Level;
//! `gruppe:<Gruppe>` für alle Werte oder Proben darin; `deckel:<Wert>`;
//! `punkte:<Probengruppe>`; `bonus:<Vorrat>` für den Sonderzuwachs eines
//! Levels; `merkmal:<Name>`; `wahl:<was>` für etwas, das man sich aussucht.
//! Für den Kampf (0.6.3, siehe [`kampf`](crate::kampf)): `gibt:<Eintrag>` mit
//! `hat`, `kosten:<Vorrat>` mit `mal`, `aktionsart:<Eintrag>` mit `statt`.
//!
//! **Was jemand gewählt hat**, steht in `gewaehlt` des Levels, in der Form
//! `<was>:<welches>`: `zuwachs:`, `bonus:`, `punkte:`, `wahlpunkte:`,
//! `grundwert:`, `grundwert_minus:`, `kampfwert:`, `vorteil:`,
//! `grundwertvorteil:`. Würfe tragen dasselbe in `wofuer`, der am Anfang
//! `start:<Vorrat>`. Level 0 ist die Erstellung.
//!
//! **Reihenfolge:** Formel oder fester Wert der Regeln, Boni, Prozente,
//! danach die Abweichungen des Bogens in derselben Folge, einmal runden,
//! Deckel, zuletzt `fest`. Ein übernommener Wert gilt statt alldem.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::bogen::{Abweichung, Aufstieg, Bogen, Gegenstand, Punkte, Wahl, Wurf};
use crate::bruch::Bruch;
use crate::regelwerk::{Eintrag, Glied, Regelwerk, Wirkung};

/// Kennungen, die eine Formel nennen darf, ohne dass es einen Eintrag gibt.
pub const EIGENE: [&str; 2] = ["level", "level_seit"];
const ARTEN: [&str; 10] = ["plus", "mal", "setzt", "mindestens", "fest", "formel", "statt", "vorteil", "nachteil", "hat"];
/// Mehr Vorteil als doppelter gibt es nicht.
const HOECHSTER_VORTEIL: i64 = 2;

/// Ein Bestandteil einer Zahl.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Teil {
    /// Was es ist, etwa „0,5 × Kraft 13“ oder „fester Wert“.
    pub text: String,
    /// Woher es kommt, etwa der Name des Volks.
    pub quelle: String,
    /// Der Beitrag, so wie er gelesen wird: „+6,5“, „× 2“, „= 20“.
    pub zahl: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rechenwert {
    pub id: String,
    pub name: String,
    pub gruppe: String,
    pub zahl: i64,
    /// Vor dem Runden und dem Deckel.
    pub genau: String,
    pub teile: Vec<Teil>,
    /// Der Deckel, wenn er greift.
    pub gedeckelt: Option<i64>,
    /// Aus einem alten Bogen und nicht nachgerechnet.
    pub uebernommen: bool,
    /// Vorteil (über null) oder Nachteil auf Würfe damit.
    pub vorteil: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Probenwert {
    pub id: String,
    pub name: String,
    pub gruppe: String,
    /// Die drei Werte, auf die gewürfelt wird: Name und Zahl.
    pub werte: Vec<(String, i64)>,
    pub punkte: i64,
    pub vorteil: i64,
    /// Woher Punkte und Vorteile kommen.
    pub teile: Vec<Teil>,
    /// Wie oft sie gelingt, in Zehntelprozent.
    pub chance: u32,
}

/// Ein Vorrat an Punkten zum Verteilen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Budget {
    pub id: String,
    pub name: String,
    pub hat: i64,
    pub ausgegeben: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Merkmal {
    pub name: String,
    pub quellen: Vec<String>,
}

/// Ein Wurf, mit dem ein Charakter beginnt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Startwurf {
    /// Wie im Bogen, etwa `start:leben`.
    pub wofuer: String,
    pub name: String,
    pub seiten: i64,
    pub ergebnis: Option<i64>,
}

/// Was der nächste Punkt in einem Grundwert oder einer Probe kostet.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Preis {
    pub gekauft: i64,
    /// Worauf gesteigert wird, samt dem Gekauften: ohne Eigenschaften und alles, was später kommt (0.6.4).
    pub wert: i64,
    /// Wie viele Punkte bei der Erstellung verfallen, weil mehr nicht geht (0.6.4).
    pub verfaellt: i64,
    /// Fehlt, wenn dort nichts mehr dazugeht.
    pub naechster: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Rechnung {
    pub level: u32,
    pub werte: Vec<Rechenwert>,
    pub proben: Vec<Probenwert>,
    pub budgets: Vec<Budget>,
    pub merkmale: Vec<Merkmal>,
    /// Was man sich aussuchen darf: wie oft erlaubt, wie oft gewählt.
    pub wahlen: Vec<Budget>,
    pub startwuerfe: Vec<Startwurf>,
    pub preise: BTreeMap<String, Preis>,
}

impl Rechnung {
    pub fn wert(&self, id: &str) -> Option<&Rechenwert> {
        self.werte.iter().find(|w| w.id == id)
    }

    /// Alles in einer Liste aus Kennung, Name und Anzeige, zum Vergleichen.
    pub fn uebersicht(&self) -> Vec<(String, String, String)> {
        let vorteil = |v: i64| match v {
            0 => String::new(),
            v if v > 0 => format!(", {}Vorteil", if v > 1 { "2x " } else { "" }),
            v => format!(", {}Nachteil", if v < -1 { "2x " } else { "" }),
        };
        let mut aus: Vec<_> = self.werte.iter().map(|w| (w.id.clone(), w.name.clone(), format!("{}{}", w.zahl, vorteil(w.vorteil)))).collect();
        aus.extend(self.proben.iter().map(|p| {
            let werte: Vec<String> = p.werte.iter().map(|w| w.1.to_string()).collect();
            (format!("probe:{}", p.id), p.name.clone(), format!("{}, {} Punkte{}, {} %", werte.join("/"), p.punkte, vorteil(p.vorteil), dezimal(Bruch::neu(i64::from(p.chance), 10).unwrap_or_default())))
        }));
        aus.extend(self.budgets.iter().map(|b| (format!("budget:{}", b.id), b.name.clone(), format!("{} von {}", b.ausgegeben, b.hat))));
        aus.extend(self.wahlen.iter().map(|b| (format!("wahl:{}", b.id), format!("Freie Wahl: {}", b.name), b.hat.to_string())));
        aus.extend(self.merkmale.iter().map(|m| (format!("merkmal:{}", m.name), m.name.clone(), "ja".into())));
        aus
    }
}

/// Eine Zahl, wie man sie auf Deutsch schreibt.
pub fn dezimal(b: Bruch) -> String {
    let Some(tausend) = b.mal(Bruch::ganz(1000)) else { return b.to_string() };
    let n = tausend.gerundet();
    let (ganz, rest) = (n.abs() / 1000, n.abs() % 1000);
    let mut text = if rest == 0 { ganz.to_string() } else { format!("{ganz},{rest:03}").trim_end_matches('0').to_string() };
    if n < 0 {
        text.insert(0, '−');
    }
    text
}

fn mit_vorzeichen(b: Bruch) -> String {
    if b < Bruch::NULL { dezimal(b) } else { format!("+{}", dezimal(b)) }
}

/// `probe:x` wird zu `x`.
pub(crate) fn ohne_vorsatz(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, r)| r)
}

fn ganz(n: i64) -> Bruch {
    Bruch::neu(n, 1).unwrap_or_default()
}

/// Eine Wirkung, die gerade gilt, mit ihrer Herkunft.
pub(crate) struct Aktiv<'a> {
    pub quelle: String,
    /// Aus welcher Liste der Regeln sie kommt.
    pub liste: &'a str,
    pub ab: u32,
    pub w: &'a Wirkung,
}

pub(crate) struct Lauf<'a> {
    pub r: &'a Regelwerk,
    pub b: &'a Bogen,
    pub level: u32,
    pub index: BTreeMap<&'a str, &'a Eintrag>,
    /// Auch die späterer Level: Wer fragt, nennt sein Level.
    pub wirkungen: Vec<Aktiv<'a>>,
    fertig: RefCell<BTreeMap<String, Rechenwert>>,
    laeuft: RefCell<BTreeSet<String>>,
}

/// Eine Zahl im Entstehen.
#[derive(Default)]
struct Summe {
    wert: Bruch,
    teile: Vec<Teil>,
    /// Punkte, die bei der Erstellung über dem Höchstwert lagen.
    verfaellt: i64,
}

impl Summe {
    fn plus(&mut self, text: impl Into<String>, quelle: impl Into<String>, b: Bruch) {
        self.wert = self.wert + b;
        self.teile.push(Teil { text: text.into(), quelle: quelle.into(), zahl: mit_vorzeichen(b) });
    }
    fn setze(&mut self, text: impl Into<String>, quelle: impl Into<String>, b: Bruch) {
        self.wert = b;
        self.teile.push(Teil { text: text.into(), quelle: quelle.into(), zahl: format!("= {}", dezimal(b)) });
    }
    fn mal(&mut self, text: impl Into<String>, quelle: impl Into<String>, b: Bruch) {
        self.wert = self.wert * b;
        self.teile.push(Teil { text: text.into(), quelle: quelle.into(), zahl: format!("× {}", dezimal(b)) });
    }
}

impl<'a> Lauf<'a> {
    pub(crate) fn neu(r: &'a Regelwerk, b: &'a Bogen) -> Self {
        let index: BTreeMap<&str, &Eintrag> = r.eintraege.iter().map(|e| (e.id.as_str(), e)).collect();
        let level = b
            .uebernommen
            .iter()
            .find(|u| u.ziel == "level")
            .and_then(|u| u.zahl)
            .map_or_else(|| b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0), |z| u32::try_from(z.gerundet()).unwrap_or(0));
        // (Eintrag, nur Nebenklasse)
        let mut quellen: Vec<(&Eintrag, bool)> = Vec::new();
        let nimm = |e: &'a Eintrag, neben: bool, quellen: &mut Vec<(&'a Eintrag, bool)>| {
            if !quellen.iter().any(|(x, n)| x.id == e.id && *n == neben) {
                quellen.push((e, neben));
            }
        };
        for w in &b.wahl {
            let Some(e) = index.get(w.vorlage.as_str()).copied() else { continue };
            let neben = w.art.starts_with("neben");
            nimm(e, neben, &mut quellen);
            if e.liste == "unterklasse" {
                for k in e.bezug.iter().filter_map(|k| index.get(k.as_str())).filter(|k| k.liste == "klasse") {
                    nimm(k, neben, &mut quellen);
                }
            }
        }
        let klassen = |neben: bool| quellen.iter().filter(move |(e, n)| e.liste == "klasse" && *n == neben).map(|(e, _)| e.id.as_str()).next();
        if let (Some(eine), Some(andere)) = (klassen(false), klassen(true)) {
            if let Some(k) = r.liste("kombination").find(|k| eine != andere && k.bezug.len() == 2 && k.bezug.iter().any(|x| x == eine) && k.bezug.iter().any(|x| x == andere)) {
                nimm(k, false, &mut quellen);
            }
        }
        r.liste("stufe").for_each(|e| nimm(e, false, &mut quellen));
        for g in b.gegenstaende.iter().filter(|g| g.angelegt) {
            if let Some(e) = index.get(g.vorlage.as_str()) {
                nimm(e, false, &mut quellen);
            }
        }
        let wirkungen = quellen
            .iter()
            .flat_map(|(e, neben)| {
                e.wirkungen.iter().filter_map(move |w| {
                    let ab = if *neben { w.ab_level_neben? } else { w.ab_level };
                    let wann = if ab > 0 { format!(", Level {ab}") } else { String::new() };
                    let quelle = if e.liste == "stufe" { e.name.clone() } else { format!("{}{wann}", e.name) };
                    Some(Aktiv { quelle, liste: &e.liste, ab, w })
                })
            })
            .collect();
        Self { r, b, level, index, wirkungen, fertig: RefCell::default(), laeuft: RefCell::default() }
    }

    pub(crate) fn name(&self, id: &str) -> String {
        self.index.get(id).map_or_else(|| id.to_string(), |e| e.name.clone())
    }

    pub(crate) fn zahl(&self, id: &str) -> Option<Bruch> {
        let e = self.index.get(id).filter(|e| e.liste == "zahl")?;
        (!e.formel.is_empty()).then(|| e.formel.iter().filter(|g| g.von.is_empty()).fold(Bruch::NULL, |s, g| s + g.faktor))
    }

    pub(crate) fn aus_tabelle(e: &Eintrag, stelle: Bruch) -> Option<Bruch> {
        e.tabelle.iter().filter(|z| z.ab <= stelle).max_by_key(|z| z.ab).map(|z| z.wert)
    }

    /// Die Wirkungen auf ein Ziel, die auf diesem Level gelten.
    fn auf(&self, ziel: &'a str, art: &'static str, level: u32) -> impl Iterator<Item = &Aktiv<'a>> {
        self.wirkungen.iter().filter(move |a| a.w.ziel == ziel && a.w.art == art && a.ab <= level)
    }

    fn gewaehlt(&self, was: &str, bis: u32) -> Vec<u32> {
        self.b.aufstiege.iter().filter(|a| a.level <= bis).flat_map(|a| a.gewaehlt.iter().filter(|g| *g == was).map(|_| a.level)).collect()
    }

    /// Alle Wahlen mit diesem Anfang: Level und was gewählt wurde.
    fn gewaehlte(&self, vorsatz: &str) -> Vec<(u32, &'a str)> {
        self.b.aufstiege.iter().filter(|a| a.level <= self.level).flat_map(|a| a.gewaehlt.iter().filter_map(|g| Some((a.level, g.strip_prefix(vorsatz)?)))).collect()
    }

    fn staerke(&self, a: &Aktiv, level: u32) -> (Bruch, String) {
        let seit = i64::from(level) - i64::from(a.ab.max(1)) + 1;
        let (mal, name) = match a.w.je.as_str() {
            "" => return (a.w.wert, String::new()),
            "level" => (ganz(i64::from(level)), format!("Level {level}")),
            "level_seit" => (ganz(seit.max(0)), format!("{} Level", seit.max(0))),
            id => (self.von(id, level, true), format!("{} {}", self.name(id), dezimal(self.von(id, level, true)))),
        };
        (a.w.wert * mal, format!("{} × {name}", dezimal(a.w.wert)))
    }

    /// Der Wert, den eine Formel nennt. `jetzt` nimmt Zeitweiliges mit.
    pub(crate) fn von(&self, id: &str, level: u32, jetzt: bool) -> Bruch {
        if let Some(p) = id.strip_prefix("probe:") {
            return ganz(self.probenpunkte(p).0);
        }
        match id {
            "" => Bruch::ganz(1),
            "level" | "level_seit" => ganz(i64::from(level)),
            _ => match self.index.get(id).map(|e| e.liste.as_str()) {
                Some("grundwert") => ganz(self.uebernommene_summe(id, &[id], level, jetzt).unwrap_or_else(|| self.grundwert(id, level, jetzt)).wert.gerundet()),
                Some("wert") => ganz(self.wert(id).map_or(0, |w| w.zahl)),
                _ => Bruch::NULL,
            },
        }
    }

    fn abweichungen(&self, ziel: &str, level: u32, jetzt: bool, s: &mut Summe) {
        self.abweichungen_auf(&[ziel], level, jetzt, false, s);
    }

    /// Mit `nur_besondere` zählen bloß die aus Besonderheiten.
    fn abweichungen_auf(&self, ziele: &[&str], level: u32, jetzt: bool, nur_besondere: bool, s: &mut Summe) {
        let von_dingen = self.b.gegenstaende.iter().filter(|g| g.angelegt).flat_map(|g| g.wirkung.iter().map(move |a| (a, g.name.as_str())));
        let von_stufen = self.b.seiten.iter().flat_map(|x| &x.stufen).filter(|x| x.geschafft).flat_map(|x| x.wirkung.iter().map(move |a| (a, x.titel.as_str())));
        let von_begleitern = self.b.begleiter.iter().filter(|x| !x.ruht).flat_map(|x| x.wirkung.iter().map(move |a| (a, x.name.as_str())));
        let alle: Vec<(&Abweichung, &str)> =
            self.b.abweichungen.iter().map(|a| (a, "")).chain(von_dingen).chain(von_stufen).chain(von_begleitern).filter(|(a, _)| ziele.contains(&a.ziel.as_str()) && (!nur_besondere || !a.besonderheit.is_empty()) && !a.ruht && a.seit_level <= level && (jetzt || !a.zeitweilig)).collect();
        for art in ["setzt", "plus", "mal"] {
            for (a, woher) in alle.iter().filter(|(a, _)| a.art == art) {
                let quelle = if a.grund.is_empty() { (*woher).to_string() } else { a.grund.clone() };
                let text = if a.zeitweilig { "zeitweilig" } else if a.besonderheit.is_empty() { "Abweichung" } else { "Besonderheit" };
                match art {
                    "setzt" => s.setze(text, quelle, a.wert),
                    "plus" => s.plus(text, quelle, a.wert),
                    _ => s.mal(text, quelle, a.wert),
                }
            }
        }
    }

    /// Ein Grundwert, wie er auf diesem Level war. `jetzt` nimmt Zeitweiliges mit.
    fn grundwert(&self, id: &'a str, level: u32, jetzt: bool) -> Summe {
        let mut s = Summe::default();
        let gesetzt: Vec<_> = self.auf(id, "setzt", level).collect();
        match gesetzt.last() {
            Some(a) => s.setze("Startwert", &a.quelle, a.w.wert),
            None => s.setze("Startwert", "", self.zahl("grundwert_start").unwrap_or_default()),
        }
        let beginn = s.wert;
        // Wie bei der Erstellung: erst die Herkunft, darauf wird gesteigert, und
        // die Eigenschaften kommen zuletzt obendrauf (0.6.4).
        for a in self.auf(id, "plus", 0).filter(|a| a.liste == "herkunft") {
            s.plus("", &a.quelle, a.w.wert);
        }
        let gekauft: i64 = self.b.grundwerte.iter().filter(|p| p.id == id).map(|p| p.punkte).sum();
        if gekauft != 0 {
            s.plus("gesteigert", "Erstellung", ganz(gekauft));
        }
        let mut spaeter: Vec<(String, String, Bruch)> = Vec::new();
        for a in self.auf(id, "plus", level).filter(|a| a.ab > 0 || a.liste != "herkunft") {
            let (wert, text) = if a.w.je == id { (a.w.wert, String::new()) } else { self.staerke(a, level) };
            if a.ab == 0 { s.plus(text, &a.quelle, wert) } else { spaeter.push((text, a.quelle.clone(), wert)) }
        }
        for (vorsatz, wert) in [("grundwert:", 1), ("grundwert_minus:", -1)] {
            for l in self.gewaehlt(&format!("{vorsatz}{id}"), level) {
                if l == 0 { s.plus("gewählt", "Erstellung", ganz(wert)) } else { spaeter.push(("gewählt".into(), format!("Level {l}"), ganz(wert))) }
            }
        }
        // Bei der Erstellung ist samt Eigenschaften früher Schluss als später
        // (0.6.4). Was ein Volk schon mitbringt, bleibt.
        let deckel = self.wirkungen.iter().filter(|a| a.ab <= level && a.w.art == "setzt" && a.w.ziel.strip_prefix("deckel:") == Some(id)).map(|a| a.w.wert).max().or(self.zahl("grundwert_hoechstens"));
        let anfang = self.zahl("grundwert_kauf_hoechstens").map(|h| h.max(beginn));
        if let Some(h) = anfang.filter(|h| s.wert > *h) {
            s.verfaellt = (s.wert - h).gerundet();
            s.plus(format!("höchstens {} bei der Erstellung", dezimal(h)), "", h - s.wert);
        }
        // Was über Level dazukommt, hört am Deckel auf.
        for (text, quelle, wert) in spaeter {
            let platz = deckel.map_or(wert, |d| if s.wert + wert > d { (d - s.wert).max(Bruch::NULL) } else { wert });
            let text = if platz == wert { text } else { "am Deckel".into() };
            s.plus(text, quelle, platz);
        }
        self.abweichungen(id, level, jetzt, &mut s);
        s
    }

    fn formel(&self, id: &str, glieder: &[Glied], level: u32, jetzt: bool, s: &mut Summe) {
        let ersatz: Vec<_> = self.wirkungen.iter().filter(|a| a.w.ziel == id && a.w.art == "statt" && a.ab <= level).collect();
        for g in glieder {
            let tausch = ersatz.iter().find(|a| a.w.statt == g.von && !g.von.is_empty());
            let von = tausch.map_or(g.von.as_str(), |a| a.w.je.as_str());
            let wert = self.von(von, level, jetzt);
            let quelle = tausch.map(|a| a.quelle.clone()).unwrap_or_default();
            match von {
                "" => s.plus("fest", quelle, g.faktor),
                "level" => s.plus(format!("{} × Level {level}", dezimal(g.faktor)), quelle, g.faktor * wert),
                _ => s.plus(format!("{} × {} {}", dezimal(g.faktor), self.name(ohne_vorsatz(von)), dezimal(wert)), quelle, g.faktor * wert),
            }
        }
    }

    /// Wendet `setzt`, `plus`, `mindestens` und `mal` der Regeln an.
    fn regeln(&self, ziele: &[&str], level: u32, s: &mut Summe) {
        let auf = |art: &'static str| self.wirkungen.iter().filter(move |a| a.w.art == art && a.ab <= level && ziele.contains(&a.w.ziel.as_str()));
        if let Some(a) = auf("setzt").last() {
            s.setze("fester Wert", &a.quelle, self.staerke(a, level).0);
        }
        for a in auf("plus") {
            let (wert, text) = self.staerke(a, level);
            s.plus(text, &a.quelle, wert);
        }
        for a in auf("mindestens") {
            let wert = self.staerke(a, level).0;
            if wert > s.wert {
                s.setze("mindestens", &a.quelle, wert);
            }
        }
        for a in auf("mal") {
            s.mal("", &a.quelle, a.w.wert);
        }
    }

    /// Der Vorteil auf ein Ziel, bei Proben höchstens doppelt, bei Grundwerten
    /// und Kampfwerten höchstens einfach (0.6.4). Beides hebt sich auf.
    fn vorteil(&self, hoechstens: i64, ziele: &[&str], gewaehlt: &[(u32, String)], teile: &mut Vec<Teil>) -> i64 {
        let mut summe = 0;
        for a in self.wirkungen.iter().filter(|a| a.ab <= self.level && ziele.contains(&a.w.ziel.as_str())) {
            let (n, text) = match a.w.art.as_str() {
                "vorteil" => (a.w.wert.gerundet().max(1), "Vorteil"),
                "nachteil" => (-a.w.wert.gerundet().max(1), "Nachteil"),
                _ => continue,
            };
            summe += n;
            teile.push(Teil { text: text.into(), quelle: a.quelle.clone(), zahl: if n.abs() > 1 { format!("{}x", n.abs()) } else { String::new() } });
        }
        for (l, _) in gewaehlt {
            summe += 1;
            teile.push(Teil { text: "Vorteil".into(), quelle: if *l == 0 { "gewählt".into() } else { format!("gewählt, Level {l}") }, zahl: String::new() });
        }
        summe.clamp(-hoechstens, hoechstens)
    }

    /// Auf welchen Leveln etwas gewählt ist.
    fn gewaehlt_auf(&self, vorsatz: &str, id: &str) -> Vec<(u32, String)> {
        self.gewaehlt(&format!("{vorsatz}{id}"), self.level).into_iter().map(|l| (l, id.to_string())).collect()
    }

    fn uebernommen(&self, id: &str) -> Option<(Bruch, &'a str)> {
        self.b.uebernommen.iter().find(|u| u.ziel == id).and_then(|u| Some((u.zahl?, u.quelle.as_str())))
    }

    /// Eine Zahl aus einem alten Bogen mit den Besonderheiten obendrauf (0.6.6).
    /// Andere Abweichungen stecken schon in ihr.
    fn uebernommene_summe(&self, id: &str, ziele: &[&str], level: u32, jetzt: bool) -> Option<Summe> {
        let (wert, quelle) = self.uebernommen(id)?;
        let mut s = Summe::default();
        s.setze("übernommen", quelle, wert);
        self.abweichungen_auf(ziele, level, jetzt, true, &mut s);
        Some(s)
    }

    /// Runden, Deckel, `fest` und Übernommenes.
    fn schliesse_ab(&self, e: &Eintrag, id: &str, mut s: Summe, deckel: bool) -> Rechenwert {
        let genau = s.wert;
        let mut zahl = match e.runden.as_str() {
            "ab" => genau.abgerundet(),
            "auf" => genau.aufgerundet(),
            _ => genau.gerundet(),
        };
        let hoechstens = e.deckel.map(|d| {
            let auf_ziel = |a: &&Aktiv| a.ab <= self.level && a.w.art == "setzt" && a.w.ziel.strip_prefix("deckel:") == Some(e.id.as_str());
            self.wirkungen.iter().filter(auf_ziel).map(|a| a.w.wert).max().unwrap_or(d).gerundet()
        });
        let gedeckelt = hoechstens.filter(|h| deckel && zahl > *h);
        zahl = gedeckelt.unwrap_or(zahl);
        if let Some(a) = self.wirkungen.iter().filter(|a| a.ab <= self.level && a.w.art == "fest" && a.w.ziel == e.id).last() {
            s.setze("immer", &a.quelle, a.w.wert);
            zahl = a.w.wert.gerundet();
        }
        // Bei einer Waffe zählt auch, was auf alle Waffen wirkt.
        let uebernommen = self.uebernommene_summe(id, &[e.id.as_str(), id], self.level, true);
        let ist_uebernommen = uebernommen.is_some();
        if let Some(u) = uebernommen {
            zahl = u.wert.gerundet();
            s.teile = u.teile;
        }
        let mut vorteile = Vec::new();
        let gruppe = format!("gruppe:{}", e.gruppe);
        let vorteil = self.vorteil(1, &[e.id.as_str(), gruppe.as_str()], &self.gewaehlt_auf("grundwertvorteil:", &e.id), &mut vorteile);
        s.teile.extend(vorteile);
        Rechenwert { id: id.into(), name: e.name.clone(), gruppe: e.gruppe.clone(), zahl, genau: dezimal(genau), teile: s.teile, gedeckelt: gedeckelt.filter(|_| !ist_uebernommen), uebernommen: ist_uebernommen, vorteil }
    }

    /// Ein berechneter Wert. `None`, wenn er sich selbst braucht.
    fn wert(&self, id: &str) -> Option<Rechenwert> {
        if let Some(w) = self.fertig.borrow().get(id) {
            return Some(w.clone());
        }
        let e = self.index.get(id).copied()?;
        if !self.laeuft.borrow_mut().insert(id.into()) {
            return None;
        }
        let mut s = Summe::default();
        let eigene: Vec<_> = self.wirkungen.iter().filter(|a| a.w.ziel == id && a.w.art == "formel" && a.ab <= self.level).collect();
        self.formel(id, eigene.last().map_or(&e.formel, |a| &a.w.glieder), self.level, true, &mut s);
        self.boni(e, &mut s);
        let w = self.schliesse_ab(e, id, s, true);
        self.laeuft.borrow_mut().remove(id);
        self.fertig.borrow_mut().insert(id.into(), w.clone());
        Some(w)
    }

    fn boni(&self, e: &Eintrag, s: &mut Summe) {
        let gruppe = format!("gruppe:{}", e.gruppe);
        let ziele = [e.id.as_str(), gruppe.as_str()];
        self.regeln(if e.gruppe.is_empty() { &ziele[..1] } else { &ziele }, self.level, s);
        for l in self.gewaehlt(&format!("kampfwert:{}", e.id), self.level) {
            s.plus("gewählt", format!("Level {l}"), Bruch::ganz(1));
        }
        self.abweichungen(&e.id, self.level, true, s);
    }

    fn waffe(&self, g: &Gegenstand) -> Option<Rechenwert> {
        self.waffe_mit(g, self.b.wahl.iter().any(|w| w.art == "geuebt" && w.vorlage == g.vorlage))
    }

    fn waffe_mit(&self, g: &Gegenstand, geuebt: bool) -> Option<Rechenwert> {
        let e = self.index.get("waffenangriff").copied()?;
        let kennung = format!("waffe:{}", g.id);
        let waffe = self.index.get(g.vorlage.as_str()).copied().filter(|w| w.liste == "waffe");
        // Eine Waffe ohne Regeln trifft, wie es für sie eingetragen ist.
        if waffe.is_none() && self.uebernommen(&kennung).is_none() && !self.b.abweichungen.iter().any(|a| a.ziel == kennung && !a.ruht) {
            return None;
        }
        let mut s = Summe::default();
        if let Some(w) = waffe {
            self.formel("waffenangriff", &w.formel, self.level, true, &mut s);
        }
        if waffe.is_some() && !geuebt {
            s.plus("ungeübt", "", self.zahl("ungeuebt").unwrap_or_default());
        }
        self.boni(e, &mut s);
        self.abweichungen(&kennung, self.level, true, &mut s);
        let mut w = self.schliesse_ab(e, &kennung, s, true);
        w.name = format!("{}: {}", e.name, if g.name.is_empty() { waffe.map_or("Waffe", |w| w.name.as_str()) } else { &g.name });
        Some(w)
    }

    pub(crate) fn wurf(&self, level: u32, wofuer: &str) -> Option<i64> {
        self.b.aufstiege.iter().filter(|a| a.level == level).flat_map(|a| &a.wuerfe).find(|w| w.wofuer == wofuer).map(|w| w.ergebnis)
    }

    /// Was ein Level an Leben oder Mana bringt.
    pub(crate) fn zuwachs(&self, id: &str, level: u32) -> Option<Bruch> {
        let kennung = format!("{id}_je_level");
        let e = self.index.get(kennung.as_str()).copied()?;
        let mut s = Summe::default();
        if e.tabelle.is_empty() {
            self.formel(&kennung, &e.formel, level, false, &mut s);
        } else {
            let tausch = self.wirkungen.iter().find(|a| a.w.ziel == kennung && a.w.art == "statt" && a.ab <= level && a.w.statt == e.tabelle_nach);
            let nach = tausch.map_or(e.tabelle_nach.as_str(), |a| a.w.je.as_str());
            s.wert = Self::aus_tabelle(e, self.von(nach, level, false)).unwrap_or_default();
        }
        self.regeln(&[&kennung], level, &mut s);
        Some(ganz(s.wert.gerundet()))
    }

    fn vorrat(&self, e: &'a Eintrag) -> Option<Rechenwert> {
        let id = e.id.as_str();
        let mut s = Summe::default();
        if let Some(a) = self.auf(id, "setzt", self.level).last() {
            s.setze("Startwert", &a.quelle, a.w.wert);
        }
        // Wer damit gar nicht erst beginnt, bekommt auch keinen Anfangswurf.
        if s.wert > Bruch::NULL {
            if let Some(f) = self.index.get(format!("start_{id}_fest").as_str()) {
                let mut anfang = Summe::default();
                self.formel(&f.id, &f.formel, 0, false, &mut anfang);
                let wert = if f.runden == "ab" { anfang.wert.abgerundet() } else { anfang.wert.gerundet() };
                s.plus(anfang.teile.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join(" + "), "Erstellung", ganz(wert));
            }
            if let Some(w) = self.wurf(0, &format!("start:{id}")) {
                s.plus("gewürfelt", "Erstellung", ganz(w));
            }
        }
        // Aufeinanderfolgende gleiche Zuwächse stehen in einer Zeile.
        let mut reihe: Vec<(u32, u32, Bruch)> = Vec::new();
        for level in 1..=self.level {
            if self.gewaehlt(&format!("zuwachs:{id}"), level).contains(&level) {
                let wert = self.wurf(level, &format!("zuwachs:{id}")).map(ganz).or_else(|| self.zuwachs(id, level)).unwrap_or_default();
                match reihe.last_mut() {
                    Some((_, bis, w)) if *bis + 1 == level && *w == wert => *bis = level,
                    _ => reihe.push((level, level, wert)),
                }
            }
        }
        for (von, bis, wert) in reihe {
            let anzahl = i64::from(bis - von + 1);
            let (text, quelle) = if von == bis { ("Zuwachs".into(), format!("Level {von}")) } else { (format!("{anzahl} × {}", dezimal(wert)), format!("Level {von} bis {bis}")) };
            s.plus(text, quelle, wert * ganz(anzahl));
        }
        let bonus = format!("bonus:{id}");
        for l in self.gewaehlt(&bonus, self.level) {
            for a in self.wirkungen.iter().filter(|a| a.w.ziel == bonus && a.w.art == "plus" && a.ab == l) {
                s.plus("", &a.quelle, a.w.wert);
            }
            if let Some(w) = self.wurf(l, &bonus) {
                s.plus("gewürfelt", format!("Level {l}"), ganz(w));
            }
        }
        for a in self.auf(id, "plus", self.level) {
            let (wert, text) = self.staerke(a, self.level);
            s.plus(text, &a.quelle, wert);
        }
        for a in self.auf(id, "mal", self.level) {
            s.mal("", &a.quelle, a.w.wert);
        }
        self.abweichungen(id, self.level, true, &mut s);
        let da = !s.teile.is_empty() || self.uebernommen(id).is_some();
        let mut w = self.schliesse_ab(e, id, s, true);
        w.zahl = w.zahl.max(0);
        da.then_some(w)
    }

    /// Punkte in einer Probe, gekauft und geschenkt.
    fn probenpunkte(&self, id: &str) -> (i64, Vec<Teil>) {
        let mut s = Summe::default();
        let gekauft: i64 = self.b.proben.iter().filter(|p| p.id == id).map(|p| p.punkte).sum();
        if gekauft != 0 {
            s.plus("verteilt", "", ganz(gekauft));
        }
        let gruppe = self.index.get(id).map(|e| format!("gruppe:{}", e.gruppe)).unwrap_or_default();
        for a in self.wirkungen.iter().filter(|a| a.w.art == "plus" && a.ab <= self.level && (a.w.ziel == id || a.w.ziel == gruppe)) {
            // Nur feste Boni: Ein Grundwert könnte selbst von Proben abhängen.
            s.plus("geschenkt", &a.quelle, a.w.wert);
        }
        self.abweichungen(id, self.level, true, &mut s);
        let mut punkte = s.wert.gerundet();
        if let Some(h) = self.zahl("probe_hoechstens") {
            punkte = punkte.min(h.gerundet().max(gekauft));
        }
        if let Some(u) = self.uebernommene_summe(id, &[id], self.level, true) {
            punkte = u.wert.gerundet();
            s.teile = u.teile;
        }
        (punkte.max(0), s.teile)
    }

    fn probe(&self, e: &'a Eintrag) -> Probenwert {
        let (punkte, mut teile) = self.probenpunkte(&e.id);
        let gruppe = format!("gruppe:{}", e.gruppe);
        let vorteil = self.vorteil(HOECHSTER_VORTEIL, &[&e.id, &gruppe], &self.gewaehlt_auf("vorteil:", &e.id), &mut teile);
        let mut wuerfe = Vec::new();
        let mut gesehen = BTreeSet::new();
        // Ein Volk oder eine Klasse kann einen der drei Werte austauschen.
        let bezug: Vec<&str> = e.bezug.iter().map(|id| self.wirkungen.iter().find(|a| a.w.art == "statt" && a.ab <= self.level && a.w.statt == *id && (a.w.ziel == e.id || a.w.ziel == gruppe)).map_or(id.as_str(), |a| a.w.je.as_str())).collect();
        for id in &bezug {
            let mut eigene = Vec::new();
            let auf_wert = self.vorteil(1, &[id], &self.gewaehlt_auf("grundwertvorteil:", id), &mut eigene);
            if gesehen.insert(id) {
                teile.extend(eigene.into_iter().map(|t| Teil { text: format!("{} auf {}", t.text, self.name(id)), ..t }));
            }
            wuerfe.push((self.von(id, self.level, true).gerundet(), (vorteil + auf_wert).clamp(-HOECHSTER_VORTEIL, HOECHSTER_VORTEIL)));
        }
        let regel = |id: &str, sonst: i64| self.zahl(id).map_or(sonst, Bruch::gerundet);
        let seiten = regel("probe_wuerfel", 20).clamp(2, 100);
        let chance = chance(&wuerfe, punkte, seiten, regel("probe_immer_erfolg", 0), regel("probe_immer_fehlschlag", seiten + 1));
        Probenwert { id: e.id.clone(), name: e.name.clone(), gruppe: e.gruppe.clone(), werte: bezug.iter().zip(&wuerfe).map(|(id, w)| (self.name(id), w.0)).collect(), punkte, vorteil, teile, chance }
    }

    /// Was die Punkte von `von` bis `bis` kosten.
    pub(crate) fn kosten(&self, tabelle: &str, von: i64, bis: i64) -> i64 {
        let Some(e) = self.index.get(tabelle) else { return bis - von };
        (von + 1..=bis).map(|n| Self::aus_tabelle(e, ganz(n)).map_or(1, Bruch::gerundet)).sum()
    }

    fn gekauft(liste: &[Punkte], id: &str) -> i64 {
        liste.iter().filter(|p| p.id == id).map(|p| p.punkte).sum()
    }

    /// Worauf Grundwerte gekauft werden: Volk und Herkunft, vor den Eigenschaften.
    pub(crate) fn kaufstart(&self, id: &'a str) -> i64 {
        let start = self.auf(id, "setzt", 0).last().map(|a| a.w.wert).or(self.zahl("grundwert_start")).unwrap_or_default();
        let herkunft = self.b.wahl.iter().filter(|w| w.art == "herkunft").filter_map(|w| self.index.get(w.vorlage.as_str()));
        herkunft.flat_map(|e| &e.wirkungen).filter(|w| w.ziel == id && w.art == "plus").fold(start, |s, w| s + w.wert).gerundet()
    }

    fn preise(&self) -> BTreeMap<String, Preis> {
        let mut aus = BTreeMap::new();
        let grenze = |id: &str| self.zahl(id).map(Bruch::gerundet);
        for g in self.r.liste("grundwert") {
            let gekauft = Self::gekauft(&self.b.grundwerte, &g.id);
            let jetzt = self.kaufstart(&g.id) + gekauft;
            let voll = grenze("grundwert_kauf_hoechstens").or(grenze("grundwert_hoechstens")).is_some_and(|h| jetzt >= h);
            aus.insert(g.id.clone(), Preis { gekauft, wert: jetzt, verfaellt: self.grundwert(&g.id, 0, false).verfaellt, naechster: (!voll).then(|| self.kosten("kosten_grundwert", jetzt, jetzt + 1)) });
        }
        for p in self.r.liste("probe") {
            let gekauft = Self::gekauft(&self.b.proben, &p.id);
            let voll = grenze("probe_hoechstens").is_some_and(|h| gekauft >= h);
            aus.insert(p.id.clone(), Preis { gekauft, wert: gekauft, verfaellt: 0, naechster: (!voll).then(|| self.kosten("kosten_probe", gekauft, gekauft + 1)) });
        }
        aus
    }

    fn startwuerfe(&self) -> Vec<Startwurf> {
        let mut aus = Vec::new();
        for v in self.r.liste("vorrat") {
            let beginnt = self.auf(&v.id, "setzt", self.level).last().is_some_and(|a| a.w.wert > Bruch::NULL) && self.auf(&v.id, "fest", self.level).next().is_none();
            let Some(f) = self.index.get(format!("start_{}_fest", v.id).as_str()).filter(|_| beginnt) else { continue };
            let mut fest = Summe::default();
            self.formel(&f.id, &f.formel, 0, false, &mut fest);
            let wofuer = format!("start:{}", v.id);
            aus.push(Startwurf { name: v.name.clone(), seiten: fest.wert.aufgerundet().max(1), ergebnis: self.wurf(0, &wofuer), wofuer });
        }
        aus
    }

    fn budgets(&self) -> Vec<Budget> {
        let mut aus = Vec::new();
        if let Some(hat) = self.zahl("kaufpunkte") {
            let ausgegeben = self
                .r
                .liste("grundwert")
                .map(|g| {
                    let start = self.kaufstart(&g.id);
                    self.kosten("kosten_grundwert", start, start + Self::gekauft(&self.b.grundwerte, &g.id))
                })
                .sum();
            aus.push(Budget { id: "kaufpunkte".into(), name: self.name("kaufpunkte"), hat: hat.gerundet(), ausgegeben });
        }
        for g in self.r.liste("probengruppe") {
            let ziel = format!("punkte:{}", g.id);
            let mut s = Summe::default();
            self.regeln(&[&ziel], self.level, &mut s);
            let je = self.zahl("punkte_je_level").unwrap_or_default();
            s.wert = s.wert + je * ganz(self.gewaehlt(&ziel, self.level).len() as i64);
            for _ in self.gewaehlt(&format!("wahlpunkte:{}", g.id), self.level) {
                s.wert = self.wirkungen.iter().filter(|a| a.w.ziel == "wahl:punkte" && a.ab <= self.level).fold(s.wert, |x, a| x + a.w.wert);
            }
            let ausgegeben = self.r.liste("probe").filter(|p| p.gruppe == g.id).map(|p| self.kosten("kosten_probe", 0, Self::gekauft(&self.b.proben, &p.id))).sum();
            aus.push(Budget { id: g.id.clone(), name: g.name.clone(), hat: s.wert.gerundet(), ausgegeben });
        }
        aus
    }

    /// Was man sich bis zu diesem Level aussuchen darf.
    pub(crate) fn wahlen(&self, level: u32) -> Vec<Budget> {
        let mut erlaubt: BTreeMap<&str, i64> = BTreeMap::new();
        for e in self.r.liste("zahl") {
            if let (Some(art), Some(n)) = (e.id.strip_prefix("anzahl_"), self.zahl(&e.id)) {
                erlaubt.insert(art, n.gerundet());
            }
        }
        for a in self.wirkungen.iter().filter(|a| a.w.art == "plus") {
            if let Some(was) = a.w.ziel.strip_prefix("wahl:") {
                // Hier zählt, wie oft man eine Gruppe wählt, nicht wie viele Punkte es bringt.
                let wert = if was == "punkte" { 1 } else { self.staerke(a, level).0.gerundet() };
                // Was erst später kommt, steht mit null da: Zu früh gewählt fällt so auf.
                *erlaubt.entry(was).or_default() += if a.ab <= level { wert } else { 0 };
            }
        }
        let gewaehlt = |was: &str| {
            let vorsatz = if was == "punkte" { "wahlpunkte:".to_string() } else { format!("{was}:") };
            let stufen = self.gewaehlte(&vorsatz).iter().filter(|(l, _)| *l <= level).count();
            // Eigene Kampfkünste und Buffs stehen bei den Fähigkeiten.
            let eigene = self.b.faehigkeiten.iter().filter(|f| f.art == was).count();
            (stufen + self.b.wahl.iter().filter(|w| w.art == was && !w.von_hand).count() + eigene) as i64
        };
        erlaubt.into_iter().map(|(was, hat)| Budget { id: was.into(), name: was.replace('_', " "), hat, ausgegeben: gewaehlt(was) }).filter(|b| b.hat != 0 || b.ausgegeben != 0).collect()
    }
}

/// Wie oft drei Würfe zusammen gelingen, in Zehntelprozent. Je Wurf der
/// Zielwert und der Vorteil. Was fehlt, gleichen Punkte aus. Zeigt ein Würfel
/// `immer_fehlschlag` oder mehr, misslingt die Probe; sonst gelingt sie, wenn
/// einer `immer_erfolg` oder weniger zeigt.
fn chance(wuerfe: &[(i64, i64)], punkte: i64, seiten: i64, immer_erfolg: i64, immer_fehlschlag: i64) -> u32 {
    let punkte = usize::try_from(punkte).unwrap_or(0);
    // Wahrscheinlichkeit je Summe, die fehlt, ohne besonderen Erfolg; und die mit einem.
    let (mut offen, mut sicher) = (vec![1.0_f64], 0.0_f64);
    for (ziel, vorteil) in wuerfe {
        let k = vorteil.unsigned_abs() as i32 + 1;
        let anteil = |n: i64| (n as f64 / seiten as f64).powi(k);
        let mut fehlt = vec![0.0; seiten as usize + 1];
        let (mut gut, mut alle) = (0.0, 0.0);
        for zahl in 1..=seiten.min(immer_fehlschlag - 1) {
            let p = if *vorteil < 0 { anteil(zahl) - anteil(zahl - 1) } else { anteil(seiten - zahl + 1) - anteil(seiten - zahl) };
            alle += p;
            if zahl <= immer_erfolg { gut += p } else { fehlt[(zahl - ziel).clamp(0, seiten) as usize] += p }
        }
        sicher = sicher * alle + offen.iter().sum::<f64>() * gut;
        let mut neu = vec![0.0; offen.len() + fehlt.len()];
        for (i, a) in offen.iter().enumerate() {
            for (j, b) in fehlt.iter().enumerate() {
                neu[i + j] += a * b;
            }
        }
        offen = neu;
    }
    ((sicher + offen.iter().take(punkte + 1).sum::<f64>()) * 1000.0).round() as u32
}

/// Wie gut jede Waffe der Regeln träfe: als Geübter und so, wie es gerade ist
/// (0.6.4). Dieselbe Rechnung wie auf dem Bogen.
pub fn angriffe(r: &Regelwerk, b: &Bogen) -> BTreeMap<String, (i64, i64)> {
    let l = Lauf::neu(r, b);
    r.liste("waffe")
        .filter_map(|e| {
            // Trägt er sie schon, zählt auch, was nur für diese eine gilt.
            let g = b.gegenstaende.iter().find(|g| g.vorlage == e.id && g.angelegt).cloned().unwrap_or_else(|| Gegenstand { art: "waffe".into(), vorlage: e.id.clone(), ..Default::default() });
            Some((e.id.clone(), (l.waffe_mit(&g, true)?.zahl, l.waffe(&g)?.zahl)))
        })
        .collect()
}

/// Was jeder Schild der Regeln aus dem Wert machte, den er umstellt, meist die
/// Parade (0.6.4). Unter dem leeren Namen steht derselbe Wert ohne Schild.
pub fn schilde(r: &Regelwerk, b: &Bogen) -> BTreeMap<String, Rechenwert> {
    let da: BTreeSet<&str> = r.liste("schild").map(|e| e.id.as_str()).collect();
    let mut ohne = b.clone();
    ohne.gegenstaende.retain(|g| g.art != "schild" && !da.contains(g.vorlage.as_str()));
    let ziel = |e: &Eintrag| e.wirkungen.iter().find(|w| w.art == "formel" && w.ab_level == 0).map(|w| w.ziel.clone());
    let mit = |e: &Eintrag| {
        let mut b = ohne.clone();
        b.gegenstaende.push(Gegenstand { art: "schild".into(), vorlage: e.id.clone(), name: e.name.clone(), angelegt: true, ..Default::default() });
        Some((e.id.clone(), Lauf::neu(r, &b).wert(&ziel(e)?)?))
    };
    let leer = r.liste("schild").find_map(ziel).and_then(|z| Some((String::new(), Lauf::neu(r, &ohne).wert(&z)?)));
    r.liste("schild").filter_map(mit).chain(leer).collect()
}

/// Rechnet alles aus.
pub fn rechne(r: &Regelwerk, b: &Bogen) -> Rechnung {
    let l = Lauf::neu(r, b);
    let mut werte = Vec::new();
    for g in r.liste("grundwert") {
        werte.push(l.schliesse_ab(g, &g.id, l.grundwert(&g.id, l.level, true), false));
    }
    werte.extend(r.liste("wert").filter(|e| e.id != "waffenangriff").filter_map(|e| l.wert(&e.id)).filter(|w| !w.teile.is_empty()));
    werte.extend(b.gegenstaende.iter().filter(|g| g.art == "waffe" || l.index.get(g.vorlage.as_str()).is_some_and(|e| e.liste == "waffe")).filter_map(|g| l.waffe(g)));
    for v in r.liste("vorrat") {
        let Some(w) = l.vorrat(v) else { continue };
        if let Some(p) = l.wert(&format!("regeneration_{}", v.id)).filter(|p| !p.teile.is_empty()) {
            let id = format!("schlaf:{}", v.id);
            let alt = l.uebernommen(&id);
            let genau = alt.map_or_else(|| ganz(w.zahl) * Bruch::neu(p.zahl, 100).unwrap_or_default(), |a| a.0);
            let teile = match alt {
                Some((wert, quelle)) => vec![Teil { text: "übernommen".into(), quelle: quelle.into(), zahl: format!("= {}", dezimal(wert)) }],
                None => vec![Teil { text: format!("{} % von {}", p.zahl, w.zahl), quelle: p.name.clone(), zahl: dezimal(genau) }],
            };
            werte.push(Rechenwert { id, name: format!("{} bei Schlaf", v.name), gruppe: "vorrat".into(), zahl: genau.gerundet(), genau: dezimal(genau), teile, gedeckelt: None, uebernommen: alt.is_some(), vorteil: 0 });
        }
        werte.push(Rechenwert { gruppe: "vorrat".into(), ..w });
    }
    let mut merkmale: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for a in l.wirkungen.iter().filter(|a| a.ab <= l.level && a.w.art == "hat") {
        if let Some(m) = a.w.ziel.strip_prefix("merkmal:") {
            merkmale.entry(m).or_default().push(a.quelle.clone());
        }
    }
    Rechnung {
        level: l.level,
        werte,
        proben: r.liste("probe").map(|p| l.probe(p)).collect(),
        budgets: l.budgets(),
        merkmale: merkmale.into_iter().map(|(name, quellen)| Merkmal { name: name.into(), quellen }).collect(),
        wahlen: l.wahlen(l.level),
        startwuerfe: l.startwuerfe(),
        preise: l.preise(),
    }
}

// ---------- Prüfen ----------

/// Ob die App mit dieser Wirkung rechnen kann. Sonst der Grund.
pub fn pruefe_wirkung(r: &Regelwerk, w: &Wirkung) -> Result<(), String> {
    if !ARTEN.contains(&w.art.as_str()) {
        return Err(format!("Eine Wirkung hat die unbekannte Art „{}“.", w.art));
    }
    let liste = |id: &str| r.eintrag(id).map(|e| e.liste.as_str());
    let gut = match w.ziel.split_once(':') {
        None => matches!(liste(&w.ziel), Some("grundwert" | "wert" | "vorrat" | "probe")) || liste(&w.ziel) == Some("zahl") && w.ziel.ends_with("_je_level"),
        Some(("gruppe", g)) => r.eintraege.iter().any(|e| matches!(e.liste.as_str(), "wert" | "probe") && e.gruppe == g),
        Some(("deckel", id)) => matches!(liste(id), Some("grundwert" | "wert")),
        Some(("punkte", id)) => liste(id) == Some("probengruppe"),
        Some(("bonus", id)) => liste(id) == Some("vorrat"),
        Some(("merkmal" | "wahl", was)) => !was.trim().is_empty(),
        Some(("gibt" | "aktionsart", id)) => matches!(liste(id), Some("kampfkunst" | "kampftechnik" | "zauber" | "faehigkeit")),
        Some(("kosten", id)) => liste(id) == Some("vorrat"),
        _ => false,
    };
    if !gut {
        return Err(format!("Eine Wirkung hat kein gültiges Ziel („{}“).", w.ziel));
    }
    if (w.ziel.starts_with("merkmal:") || w.ziel.starts_with("gibt:")) != (w.art == "hat") {
        return Err("„hat“ gehört zu einem Merkmal oder zu etwas, das jemand bekommt.".into());
    }
    if w.ziel.starts_with("kosten:") && w.art != "mal" {
        return Err("Kosten lassen sich nur malnehmen.".into());
    }
    if let Some(id) = w.ziel.strip_prefix("aktionsart:") {
        let gut = |a: &str| crate::kampf::AKTIONSARTEN.contains(&a);
        return if w.art == "statt" && gut(&w.je) { Ok(()) } else { Err(format!("Für „{id}“ fehlt die neue Aktionsart.")) };
    }
    if !w.je.is_empty() && !EIGENE.contains(&w.je.as_str()) && !matches!(liste(&w.je), Some("grundwert" | "wert")) {
        return Err(format!("„{}“ lässt sich nicht malnehmen.", w.je));
    }
    if w.art == "statt" && (w.statt.is_empty() || w.je.is_empty()) {
        return Err("Beim Ersetzen fehlt, was ersetzt wird oder wodurch.".into());
    }
    if w.art == "formel" && w.glieder.is_empty() {
        return Err("Die Ersatzformel ist leer.".into());
    }
    Ok(())
}

/// Findet eine Formel, die am Ende sich selbst braucht.
pub fn kreis(r: &Regelwerk, id: &str) -> Option<Vec<String>> {
    fn weiter<'a>(r: &'a Regelwerk, id: &'a str, weg: &mut Vec<&'a str>, start: &str) -> bool {
        let Some(e) = r.eintrag(id).filter(|e| e.liste == "wert") else { return false };
        weg.push(id);
        for g in &e.formel {
            if g.von == start || !weg.contains(&g.von.as_str()) && weiter(r, &g.von, weg, start) {
                return true;
            }
        }
        weg.pop();
        false
    }
    let mut weg = Vec::new();
    weiter(r, id, &mut weg, id).then(|| weg.into_iter().map(String::from).collect())
}

// ---------- Probefiguren ----------

/// Was sich jemand für eine Probefigur aussucht. Leeres wählt die App.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default)]
pub struct Figurwahl {
    pub level: u32,
    pub volk: String,
    pub unterklasse: String,
    pub nebenunterklasse: String,
    pub herkunft: String,
    pub eigenschaften: Vec<String>,
    pub waffe: String,
    pub ruestung: String,
    pub schild: String,
}

/// Eine erfundene Figur, damit man sieht, was die Regeln tun.
pub fn figur(r: &Regelwerk, f: &Figurwahl) -> Bogen {
    let name = |id: &str| r.eintrag(id).map(|e| e.name.clone()).unwrap_or_default();
    let mut b = Bogen::neu("");
    let teile: Vec<String> = [name(&f.volk), name(&f.unterklasse)].into_iter().filter(|n| !n.is_empty()).collect();
    b.name = format!("Probefigur Level {}{}{}", f.level, if teile.is_empty() { "" } else { ": " }, teile.join(", "));
    let mut nimm = |art: &str, id: &str| {
        if !id.is_empty() {
            b.wahl.push(Wahl { id: format!("{art}-{id}"), art: art.into(), vorlage: id.into(), ..Default::default() });
        }
    };
    nimm("volk", &f.volk);
    nimm("unterklasse", &f.unterklasse);
    nimm("nebenunterklasse", &f.nebenunterklasse);
    nimm("herkunft", &f.herkunft);
    f.eigenschaften.iter().for_each(|e| nimm("eigenschaft", e));
    nimm("geuebt", &f.waffe);
    b.grundwerte = r.liste("grundwert").map(|g| Punkte { id: g.id.clone(), punkte: 2, ..Default::default() }).collect();
    b.proben = r.liste("probe").map(|p| Punkte { id: p.id.clone(), punkte: 3, ..Default::default() }).collect();
    let vorraete: Vec<&str> = r.liste("vorrat").filter(|v| r.eintrag(&format!("{}_je_level", v.id)).is_some()).map(|v| v.id.as_str()).collect();
    b.aufstiege = (0..=f.level)
        .map(|level| {
            let mut a = Aufstieg { id: format!("stufe-{level}"), level, ..Default::default() };
            if level == 0 {
                a.wuerfe = vorraete.iter().map(|v| Wurf { wofuer: format!("start:{v}"), ergebnis: 3, ..Default::default() }).collect();
            } else if let Some(v) = vorraete.get(level as usize % vorraete.len().max(1)) {
                a.gewaehlt = vec![format!("zuwachs:{v}"), format!("bonus:{v}")];
            }
            a
        })
        .collect();
    for (art, id) in [("waffe", &f.waffe), ("ruestung", &f.ruestung), ("schild", &f.schild)] {
        if !id.is_empty() {
            b.gegenstaende.push(Gegenstand { id: art.into(), art: art.into(), vorlage: id.clone(), name: name(id), angelegt: true, ..Default::default() });
        }
    }
    b
}

/// Drei Figuren auf Level 0, 10 und 20. Sie benutzen, wo es geht, die
/// geänderten Einträge: Sonst zeigte der Vergleich davon nichts.
pub(crate) fn probefiguren(r: &Regelwerk, geaendert: &[&str]) -> Vec<Bogen> {
    if r.liste("grundwert").next().is_none() {
        return Vec::new();
    }
    let waehle = |liste: &str, n: usize| -> String {
        let alle: Vec<&Eintrag> = r.liste(liste).filter(|e| !e.nicht_waehlbar).collect();
        let neu: Vec<&&Eintrag> = alle.iter().filter(|e| geaendert.contains(&e.id.as_str())).collect();
        let e = neu.get(n).or(neu.last()).copied().or_else(|| alle.get(alle.len() * n / 3));
        e.map(|e| e.id.clone()).unwrap_or_default()
    };
    // Für eine geänderte Klasse eine ihrer Unterklassen.
    let unterklasse = |n: usize| {
        let klassen: Vec<&&str> = geaendert.iter().filter(|g| r.eintrag(g).is_some_and(|e| e.liste == "klasse")).collect();
        let passt = |e: &&Eintrag| klassen.get(n).or(klassen.last()).is_some_and(|k| e.bezug.iter().any(|b| b == **k));
        r.liste("unterklasse").find(passt).map_or_else(|| waehle("unterklasse", n), |e| e.id.clone())
    };
    // Für eine geänderte Kombination ihre zwei Klassen.
    let paar = r.liste("kombination").find(|k| geaendert.contains(&k.id.as_str())).filter(|k| k.bezug.len() == 2);
    let aus_klasse = |k: &str| r.liste("unterklasse").find(|u| u.bezug.iter().any(|b| b == k)).map(|u| u.id.clone()).unwrap_or_default();
    [0u32, 10, 20]
        .into_iter()
        .enumerate()
        .map(|(n, level)| {
            let (haupt, neben) = match paar.filter(|_| level == 20) {
                Some(k) => (aus_klasse(&k.bezug[0]), aus_klasse(&k.bezug[1])),
                None => (unterklasse(n), if level > 10 { waehle("unterklasse", 0) } else { String::new() }),
            };
            let eigenschaft = waehle("eigenschaft", n);
            figur(r, &Figurwahl { level, volk: waehle("volk", n), unterklasse: haupt, nebenunterklasse: neben, herkunft: waehle("herkunft", n), eigenschaften: vec![eigenschaft], waffe: waehle("waffe", n), ruestung: waehle("ruestung", n), schild: if n == 1 { waehle("schild", n) } else { String::new() } })
        })
        .collect()
}
