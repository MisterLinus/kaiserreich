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
//! `gruppe:<Gruppe>` für alle Werte oder Proben darin; `deckel:<Wert>`,
//! `deckel:wahl:grundwert` für den auf diesem Level gewählten Grundwert;
//! `punkte:<Probengruppe>`; `bonus:<Vorrat>` für den Sonderzuwachs eines
//! Levels; `merkmal:<Name>`; `wahl:<was>` für etwas, das man sich aussucht.
//! `doppelt:<art>` erlaubt, so viele Einträge dieser Art zweimal zu wählen
//! (0.6.11), mit `nur` nur aus diesen Gruppen.
//! Nur unter `bedingt` eines Eintrags (0.6.21): `bringt:<Eintrag>` legt einen
//! Eintrag dazu, mit `nur` bloß für diese ersten Klassen; `geuebt:<Waffe>`;
//! `wurf:<Vorrat>` mit `je` als Würfel, etwa `w4`, für jeden Aufstieg; und für
//! die Kampfansicht `kampf:schild` und `kampf:bonusschaden`. `je` darf dort
//! `anzahl:<art>` sein: so viel ist aus dieser Liste gewählt.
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

#[path = "wunsch.rs"]
pub mod wunsch;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::bogen::{Abweichung, Aufstieg, Bogen, Formel, Gegenstand, Punkte, Wahl, Wurf};
use crate::bruch::Bruch;
use crate::regelwerk::{Eintrag, Glied, Regelschutz, Regelwerk, Wirkung};

/// Kennungen, die eine Formel nennen darf, ohne dass es einen Eintrag gibt.
/// Der Wert, mit dem waffenlose Angriffe treffen.
pub const OHNE_WAFFE: &str = "at";
/// Unter dieser Kennung steht der tägliche Wurf (0.6.26) in den freien Einträgen.
pub const TAEGLICH: &str = "taeglich";
pub const EIGENE: [&str; 2] = ["level", "level_seit"];
const TAEGLICHES_ZIEL: &str = "taeglich:grundwert";
const ARTEN: [&str; 10] = ["plus", "mal", "setzt", "mindestens", "fest", "formel", "statt", "vorteil", "nachteil", "hat"];
/// Mehr Vorteil als doppelter gibt es nicht.
const HOECHSTER_VORTEIL: i64 = 2;

/// Ein Bestandteil einer Zahl.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Teil {
    /// Was es ist, etwa „0,5 × Kraft 13“ oder „fester Wert“.
    pub text: String,
    /// Woher es kommt, etwa der Name des Volks.
    pub quelle: String,
    /// Der Beitrag, so wie er gelesen wird: „+6,5“, „× 2“, „= 20“.
    pub zahl: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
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

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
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
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Budget {
    pub id: String,
    pub name: String,
    pub hat: i64,
    pub ausgegeben: i64,
    /// Darf nur aus diesen gewählt werden, Einträge oder Gruppen (0.6.19). Leer: aus allen.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nur: Vec<String>,
    /// Gilt die Einschränkung nur für einen Teil: aus welchen, und wie viele
    /// ganz frei sind (0.6.21).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teils: Option<(Vec<String>, i64)>,
}

/// Wie viele aus einer Gruppe gewählt sind und höchstens dürfen (0.6.21).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gruppengrenze {
    pub art: String,
    pub gruppe: String,
    /// Wie die Regeln die Grenze nennen.
    pub name: String,
    pub hat: i64,
    pub hoechstens: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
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
    /// Bei Proben: wie viele Punkte man höchstens kaufen kann. Fehlt, wenn die Regeln keine Grenze nennen (0.6.18).
    pub hoechstens: Option<i64>,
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
    /// Was nur eine eigene Formel kennt, etwa der Höchstwert eines Zählers (0.6.11).
    pub eigene: Vec<Rechenwert>,
    /// Eigene Formeln, die nicht rechnen, mit dem Grund. Sie gelten dann nicht.
    pub formelfehler: Vec<Formelfehler>,
    /// Resistenzen, Immunitäten und Schwächen aus den Regeln (0.6.21).
    pub schutz: Vec<Rechenschutz>,
    /// Schutz, den man sich aussuchen darf, auch schon gewählter (0.6.23).
    pub schutzwahlen: Vec<Schutzwahl>,
    /// Waffen, mit denen Volk oder Klasse von selbst geübt sind (0.6.21).
    pub geuebt: Vec<Merkmal>,
    /// Was von früheren Leveln noch fehlt (0.6.21).
    pub nachholbar: Vec<Nachholbar>,
    /// Die Klasse rechnet die Attacke ohne Waffe anders als der alte Bogen, und
    /// niemand hat entschieden, was gilt (0.6.22): die alte Zahl und die Formel.
    pub formelfrage: Option<(i64, i64)>,
    pub grenzen: Vec<Gruppengrenze>,
    /// Was ein Eintrag von selbst mitbringt, als Kennung und Herkunft (0.6.21).
    pub gebracht: Vec<(String, String)>,
    /// Fremde Kampfkünste, die gerade noch wählbar sind (0.6.21).
    pub fremde: Vec<String>,
    /// Ein Bonus, der jeden Tag neu auf einen ausgewürfelten Grundwert fällt (0.6.26).
    pub taeglich: Option<Tageswurf>,
}

/// Was der tägliche Wurf bringt. `ziele` steht in der Reihenfolge des Würfels.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Tageswurf {
    /// Kennung des Eintrags, der ihn mitbringt.
    pub von: String,
    pub name: String,
    pub wert: i64,
    pub ziele: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rechenschutz {
    pub art: String,
    pub name: String,
    pub text: String,
    pub quellen: Vec<String>,
}

/// Eine Resistenz oder Ähnliches zum Aussuchen (0.6.23).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Schutzwahl {
    /// Wie in [`Schutz::aus`](crate::bogen::Schutz): `Eintrag/Level`, ab dem
    /// zweiten Platz `Eintrag/Level/2` und so weiter.
    pub aus: String,
    pub art: String,
    pub name: String,
    /// Was noch zu haben ist, samt dem Gewählten.
    pub auswahl: Vec<String>,
    /// Leer: noch nichts.
    pub gewaehlt: String,
    pub quelle: String,
}

/// Ein Wurf, den es bei jedem Aufstieg dazugibt (0.6.21).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Levelwurf {
    /// Wie im Bogen, etwa `wurf:mana`.
    pub wofuer: String,
    pub name: String,
    pub anzahl: i64,
    pub seiten: i64,
    pub quelle: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Nachholbar {
    pub level: u32,
    /// `punkte`: Die Probengruppe fehlt. `offen`: Punkte aus den Leveln vor
    /// dem Einlesen, die noch keiner Gruppe zugeteilt sind. Sonst, wofür der Wurf ist.
    pub was: String,
    pub punkte: i64,
    pub wurf: Option<Levelwurf>,
}

/// Eine eigene Formel, die sich nicht rechnen lässt (0.6.11).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Formelfehler {
    /// Kennung der Formel am Bogen.
    pub id: String,
    pub ziel: String,
    pub text: String,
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
        let art = |a: &str| match a {
            "immunitaet" => "Immunität",
            "schwaeche" => "Schwäche",
            _ => "Resistenz",
        };
        aus.extend(self.schutz.iter().map(|s| (format!("schutz:{}:{}", s.art, s.name), format!("{}: {}", art(&s.art), s.name), if s.text.is_empty() { "ja".into() } else { s.text.clone() })));
        aus.extend(self.geuebt.iter().map(|m| (format!("geuebt:{}", m.name), format!("Geübt mit: {}", m.name), "ja".into())));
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
    /// Kennung des Eintrags.
    pub von: &'a str,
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
    /// Was nur die Kampfansicht nennt, mit seiner Bedingung (0.6.21).
    pub im_kampf: Vec<(&'a str, Aktiv<'a>)>,
    /// Schutz, der gerade gilt, mit seiner Herkunft (0.6.21).
    schutz: Vec<(String, &'a Regelschutz)>,
    /// Schutz zum Aussuchen: Herkunft, Kennung des Eintrags (0.6.23).
    schutz_zur_wahl: Vec<(String, &'a str, &'a Regelschutz)>,
    /// Was von selbst dazukommt, und wodurch (0.6.21).
    /// Dazu das Level, ab dem es gilt.
    pub gebracht: Vec<(&'a Eintrag, &'a Eintrag, u32)>,
    fertig: RefCell<BTreeMap<String, Rechenwert>>,
    laeuft: RefCell<BTreeSet<String>>,
}

/// Welche freien Einträge gerade zählen.
#[derive(Clone, Copy)]
enum Wovon {
    Allem,
    Besonderheiten,
    /// Was außer den Besonderheiten auf eine Zahl aus einem alten Bogen kommt
    /// (0.6.22): die Form, in der er gerade ist, und alles mit `obendrauf`.
    Dazu,
    /// Alles andere.
    OhneDazu,
}

impl Wovon {
    /// `form`: Der Eintrag gehört zu einer zweiten Form.
    fn zaehlt(self, a: &Abweichung, form: bool) -> bool {
        match self {
            Wovon::Allem => true,
            Wovon::Besonderheiten => !form && !a.besonderheit.is_empty(),
            Wovon::Dazu => form || a.obendrauf && a.besonderheit.is_empty(),
            Wovon::OhneDazu => !Wovon::Dazu.zaehlt(a, form),
        }
    }
}

/// Eine Zahl im Entstehen.
#[derive(Default)]
struct Summe {
    wert: Bruch,
    teile: Vec<Teil>,
    /// Punkte, die bei der Erstellung über dem Höchstwert lagen.
    verfaellt: i64,
    /// Wie viel davon nur an Grundwerten liegt, die eine Form oder ein neuer
    /// Eintrag hebt (0.6.22). Darum steigt auch eine Zahl aus einem alten Bogen.
    gehoben: Bruch,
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

/// Was ein Eintrag immer bewirkt, aber eine ältere App nicht versteht (0.6.21).
fn immer(e: &Eintrag) -> impl Iterator<Item = &Wirkung> {
    e.bedingt.iter().filter(|b| b.bei == "immer").flat_map(|b| &b.wirkungen)
}

/// Auf welchem Level etwas aus einem Eintrag gilt. `None`: hier gar nicht.
fn ab_wann(index: &BTreeMap<&str, &Eintrag>, e: &Eintrag, neben: u8, ab_level: u32, ab_level_neben: Option<u32>) -> Option<u32> {
    // Eine Kampagne kann die Stufen der Klasse auf eigene Level legen (0.6.12).
    let verlegt = |tabelle: &str, stufe: u32| index.get(tabelle).and_then(|t| t.tabelle.iter().find(|z| z.ab == ganz(i64::from(stufe)))).and_then(|z| u32::try_from(z.wert.gerundet()).ok());
    match neben {
        0 if ab_level > 0 && matches!(e.liste.as_str(), "klasse" | "unterklasse") => Some(verlegt("klassenstufen", ab_level).unwrap_or(ab_level)),
        0 if ab_level > 0 && e.liste == "volk" => Some(verlegt("volksstufen", ab_level).unwrap_or(ab_level)),
        0 => Some(ab_level),
        n => {
            let stufe = ab_level_neben?;
            let tabelle = format!("nebenstufen_{}", n + 1);
            // Eine eigene Tabelle für Unterklassen geht vor: So kann ihre
            // Stufe auf einem anderen Level liegen als die der Klasse.
            let eigene = format!("{tabelle}_{}", e.liste);
            let tabelle = if index.contains_key(eigene.as_str()) { eigene } else { tabelle };
            // Nennt die Kampagne für diese Stufe kein Level, gibt es sie dort nicht.
            if index.contains_key(tabelle.as_str()) { verlegt(&tabelle, stufe) } else { Some(stufe) }
        }
    }
}

/// `w4` hat vier Seiten.
pub(crate) fn wuerfelseiten(je: &str) -> Option<i64> {
    je.strip_prefix('w')?.parse().ok().filter(|n| (2..=1000).contains(n))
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
        // (Eintrag, Klassenplatz): 0 ist die erste Klasse, 1 die Nebenklasse,
        // 2 und 3 die dritte und vierte Klasse einer Kampagne (0.6.12).
        let mut quellen: Vec<(&Eintrag, u8)> = Vec::new();
        let nimm = |e: &'a Eintrag, neben: u8, quellen: &mut Vec<(&'a Eintrag, u8)>| {
            if !quellen.iter().any(|(x, n)| x.id == e.id && *n == neben) {
                quellen.push((e, neben));
            }
        };
        for w in &b.wahl {
            let Some(e) = index.get(w.vorlage.as_str()).copied() else { continue };
            let neben = klassenplatz(&w.art);
            nimm(e, neben, &mut quellen);
            if e.liste == "unterklasse" {
                for k in e.bezug.iter().filter_map(|k| index.get(k.as_str())).filter(|k| k.liste == "klasse") {
                    nimm(k, neben, &mut quellen);
                }
            }
        }
        let klassen = |neben: u8| quellen.iter().filter(move |(e, n)| e.liste == "klasse" && *n == neben).map(|(e, _)| e.id.as_str()).next();
        // Wo man sich die Boni der Klassenpaare aussucht, kommt keiner von selbst.
        if let (Some(eine), Some(andere), false) = (klassen(0), klassen(1), index.contains_key("kombination_waehlen")) {
            if let Some(k) = r.liste("kombination").find(|k| eine != andere && k.bezug.len() == 2 && k.bezug.iter().any(|x| x == eine) && k.bezug.iter().any(|x| x == andere)) {
                nimm(k, 0, &mut quellen);
            }
        }
        r.liste("stufe").for_each(|e| nimm(e, 0, &mut quellen));
        for g in b.gegenstaende.iter().filter(|g| g.angelegt) {
            if let Some(e) = index.get(g.vorlage.as_str()) {
                nimm(e, 0, &mut quellen);
            }
        }
        // Entfallenes hält nur noch fest, was es festgehalten hat (0.6.11).
        let entfallen: BTreeSet<&str> = b.wahl.iter().filter(|w| w.entfallen).map(|w| w.vorlage.as_str()).filter(|v| !b.wahl.iter().any(|x| x.vorlage == *v && !x.entfallen)).collect();
        // Auf welchem Level etwas gewählt wurde, 0 bei der Erstellung (0.6.19).
        // „Je Level seit dem Erhalt“ zählt erst danach.
        let mut seit: BTreeMap<&str, u32> = BTreeMap::new();
        for w in &b.wahl {
            let auf = b.aufstiege.iter().filter(|a| a.dazu.contains(&w.id)).map(|a| a.level).min().unwrap_or(w.seit_level);
            seit.entry(w.vorlage.as_str()).and_modify(|l| *l = auf.min(*l)).or_insert(auf);
        }
        // Was ein Eintrag von selbst mitbringt (0.6.21): Hat jemand schon eines davon, gilt das.
        let erste: Option<&str> = quellen.iter().find(|(e, n)| e.liste == "klasse" && *n == 0).map(|(e, _)| e.id.as_str());
        let gebracht: Vec<(&Eintrag, &Eintrag, u32)> = quellen
            .iter()
            .filter(|(e, n)| *n == 0 && !entfallen.contains(e.id.as_str()))
            .filter_map(|(e, neben)| {
                let alle: Vec<(&Wirkung, &Eintrag)> = immer(e).filter_map(|w| Some((w, index.get(w.ziel.strip_prefix("bringt:")?).copied()?))).collect();
                if alle.iter().any(|(_, x)| b.wahl.iter().any(|w| w.vorlage == x.id)) {
                    return None;
                }
                alle.into_iter().find(|(w, _)| w.nur.is_empty() || erste.is_some_and(|k| w.nur.iter().any(|n| n == k))).and_then(|(w, x)| Some((x, *e, ab_wann(&index, e, *neben, w.ab_level, w.ab_level_neben)?)))
            })
            .collect();
        for (e, ..) in gebracht.iter().copied() {
            nimm(e, 0, &mut quellen);
        }
        let mit_schild = b.gegenstaende.iter().any(|g| g.angelegt && (g.art == "schild" || index.get(g.vorlage.as_str()).is_some_and(|e| e.liste == "schild")));
        let (mut wirkungen, mut im_kampf, mut schutz, mut schutz_zur_wahl) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (e, neben) in &quellen {
            let nur_fest = entfallen.contains(e.id.as_str());
            // Mitgebrachtes wirkt nie früher, als es mitgebracht wird.
            let erst = gebracht.iter().find(|(x, ..)| x.id == e.id).map_or(0, |(.., ab)| *ab);
            let herkunft = |ab: u32| if e.liste == "stufe" || ab == 0 { e.name.clone() } else { format!("{}, Level {ab}", e.name) };
            let aktiv = |w: &'a Wirkung| {
                let ab = ab_wann(&index, e, *neben, w.ab_level, w.ab_level_neben)?.max(erst);
                if w.je == "level_seit" && ab == 0 && !matches!(e.liste.as_str(), "volk" | "klasse" | "unterklasse") {
                    if let Some(l) = seit.get(e.id.as_str()) {
                        return Some(Aktiv { quelle: e.name.clone(), liste: &e.liste, von: &e.id, ab: l + 1, w });
                    }
                }
                Some(Aktiv { quelle: herkunft(ab), liste: &e.liste, von: &e.id, ab, w })
            };
            wirkungen.extend(e.wirkungen.iter().filter(|w| !nur_fest || w.art == "fest").filter_map(aktiv));
            if nur_fest {
                continue;
            }
            for x in &e.bedingt {
                match x.bei.as_str() {
                    "immer" => wirkungen.extend(x.wirkungen.iter().filter_map(aktiv)),
                    "schild" if mit_schild => wirkungen.extend(x.wirkungen.iter().filter_map(aktiv)),
                    "kampfbeginn" | "kampf" => im_kampf.extend(x.wirkungen.iter().filter_map(aktiv).map(|a| (x.bei.as_str(), a))),
                    _ => {}
                }
            }
            for s in e.schutz.iter().filter(|s| s.bei.is_empty() || s.bei == "schild" && mit_schild) {
                if let Some(ab) = ab_wann(&index, e, *neben, s.ab_level, s.ab_level_neben).map(|ab| ab.max(erst)).filter(|ab| *ab <= level) {
                    if s.auswahl.is_empty() {
                        schutz.push((herkunft(ab), s));
                    } else {
                        schutz_zur_wahl.push((herkunft(ab), e.id.as_str(), s));
                    }
                }
            }
        }
        Self { r, b, level, index, wirkungen, im_kampf, schutz, schutz_zur_wahl, gebracht, fertig: RefCell::default(), laeuft: RefCell::default() }
    }

    /// Wie viele Punkte es auf diesem Level für eine Probengruppe gibt. Mit
    /// einer Tabelle nach dem Level ändert sich das unterwegs (0.6.12).
    pub(crate) fn punkte_je(&self, level: u32) -> Bruch {
        match self.index.get("punkte_je_level") {
            Some(e) if !e.tabelle.is_empty() => Self::aus_tabelle(e, ganz(i64::from(level))).unwrap_or_default(),
            _ => self.zahl("punkte_je_level").unwrap_or_default(),
        }
    }

    /// Ob jedes Level allen Vorräten ihren Zuwachs gibt, statt einem nach Wahl (0.6.12).
    pub(crate) fn zuwachs_fest(&self) -> bool {
        self.zahl("zuwachs_fest").is_some_and(|z| z > Bruch::NULL)
    }

    /// Wie viele Einträge einer Art doppelt gewählt sein dürfen und aus
    /// welchen Gruppen (0.6.11). Ohne Gruppen: aus allen.
    pub(crate) fn doppelt_erlaubt(&self, art: &str) -> (i64, Vec<String>) {
        let ziel = format!("doppelt:{art}");
        let da: Vec<&Aktiv> = self.wirkungen.iter().filter(|a| a.ab <= self.level && a.w.ziel == ziel && a.w.art == "plus").collect();
        (da.iter().map(|a| a.w.wert.gerundet()).sum(), da.iter().flat_map(|a| a.w.nur.iter().map(|g| g.to_lowercase())).collect())
    }

    /// Ob dieser Eintrag ein zweites Mal gewählt sein darf.
    pub(crate) fn darf_doppelt(&self, e: &Eintrag, art: &str) -> bool {
        let (n, gruppen) = self.doppelt_erlaubt(art);
        n > 0 && (gruppen.is_empty() || gruppen.contains(&e.gruppe.to_lowercase()))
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

    pub(crate) fn staerke(&self, a: &Aktiv, level: u32) -> (Bruch, String) {
        let seit = i64::from(level) - i64::from(a.ab.max(1)) + 1;
        let (mal, name) = match a.w.je.as_str() {
            "" => return (a.w.wert, String::new()),
            "level" => (ganz(i64::from(level)), format!("Level {level}")),
            "level_seit" => (ganz(seit.max(0)), format!("{} Level", seit.max(0))),
            // Je Gewähltem aus einer Liste (0.6.21).
            id if id.starts_with("anzahl:") => {
                let n = self.b.wahl.iter().filter(|w| w.art == id[7..] && !w.entfallen).map(|w| w.vorlage.as_str()).collect::<BTreeSet<_>>().len() as i64;
                (ganz(n), n.to_string())
            }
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
                Some("grundwert") => ganz(self.grundwert_da(id, level, jetzt, true)),
                Some("wert") => ganz(self.wert(id).map_or(0, |w| w.zahl)),
                _ => Bruch::NULL,
            },
        }
    }

    /// Ein Grundwert, wie er gilt. Ohne `dazu` so, wie er ohne Form und neue
    /// Einträge wäre.
    fn grundwert_da(&self, id: &'a str, level: u32, jetzt: bool, dazu: bool) -> i64 {
        match self.uebernommene_summe(id, &[id], level, jetzt, 0) {
            Some((s, ohne)) => if dazu { s.wert } else { ohne },
            None => self.grundwert_mit(id, level, jetzt, if dazu { Wovon::Allem } else { Wovon::OhneDazu }).wert,
        }
        .gerundet()
    }

    /// Um wie viel ein Grundwert gerade durch Formen und neue Einträge höher ist.
    fn gehoben(&self, von: &str, level: u32) -> Bruch {
        match self.index.get_key_value(von).filter(|(_, e)| e.liste == "grundwert") {
            Some((id, _)) => ganz(self.grundwert_da(id, level, true, true) - self.grundwert_da(id, level, true, false)),
            None => Bruch::NULL,
        }
    }

    /// Alle freien Einträge, die gerade wirken: der Eintrag, woher er kommt und
    /// ob er zu einer Form gehört.
    fn freie(&self) -> impl Iterator<Item = (&'a Abweichung, &'a str, bool)> {
        let b = self.b;
        let von_dingen = b.gegenstaende.iter().filter(|g| g.angelegt).flat_map(|g| g.wirkung.iter().map(move |a| (a, g.name.as_str(), false)));
        let stufen = move |form: bool| b.seiten.iter().filter(move |x| (x.art == "form") == form).flat_map(|x| &x.stufen).filter(|x| x.geschafft).flat_map(move |x| x.wirkung.iter().map(move |a| (a, x.titel.as_str(), form)));
        let von_begleitern = b.begleiter.iter().filter(|x| !x.ruht).flat_map(|x| x.wirkung.iter().map(move |a| (a, x.name.as_str(), false)));
        b.abweichungen.iter().map(|a| (a, "", false)).chain(von_dingen).chain(stufen(false)).chain(von_begleitern).chain(stufen(true)).filter(|(a, ..)| !a.ruht && (a.id != TAEGLICH || self.taeglich().is_some()))
    }

    /// Der tägliche Wurf (0.6.26), wenn er ihn hat. Der Würfel hat eine Seite je Grundwert.
    fn taeglich(&self) -> Option<Tageswurf> {
        let a = self.wirkungen.iter().find(|a| a.w.ziel == TAEGLICHES_ZIEL && a.ab <= self.level)?;
        let ziele = self.r.liste("grundwert").map(|e| e.id.clone()).collect();
        Some(Tageswurf { von: a.von.into(), name: self.name(a.von), wert: a.w.wert.gerundet(), ziele })
    }

    /// Die Form, in der er gerade ist. Aus mehreren Kacheln können es mehrere sein.
    pub(crate) fn formen(&self) -> impl Iterator<Item = &'a crate::bogen::Stufe> {
        self.b.seiten.iter().filter(|x| x.art == "form").flat_map(|x| &x.stufen).filter(|x| x.geschafft)
    }

    fn abweichungen(&self, ziel: &str, level: u32, jetzt: bool, s: &mut Summe) {
        self.abweichungen_auf(&[ziel], level, jetzt, Wovon::Allem, s);
    }

    fn abweichungen_auf(&self, ziele: &[&str], level: u32, jetzt: bool, wovon: Wovon, s: &mut Summe) {
        let alle: Vec<(&Abweichung, &str)> = self.freie().filter(|(a, _, form)| wovon.zaehlt(a, *form) && ziele.contains(&a.ziel.as_str()) && a.seit_level <= level && (jetzt || !a.zeitweilig)).map(|(a, w, _)| (a, w)).collect();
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
        self.grundwert_mit(id, level, jetzt, Wovon::Allem)
    }

    fn grundwert_mit(&self, id: &'a str, level: u32, jetzt: bool, wovon: Wovon) -> Summe {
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
        // Hebt eine Regel den Deckel nur für den Grundwert, der auf ihrem Level
        // gewählt wird, gilt der höhere ab da für diesen (0.6.22).
        let gewaehlt_auf = self.gewaehlt(&format!("grundwert:{id}"), level);
        let eigener = self.wirkungen.iter().filter(|a| a.w.art == "setzt" && a.w.ziel == "deckel:wahl:grundwert" && a.ab > 0 && gewaehlt_auf.contains(&a.ab)).map(|a| a.w.wert).max();
        let deckel = deckel.max(eigener.filter(|_| deckel.is_some()));
        let anfang = self.kauf_hoechstens(id).map(|h| ganz(h).max(beginn));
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
        self.abweichungen_auf(&[id], level, jetzt, wovon, &mut s);
        s
    }

    fn formel(&self, id: &str, glieder: &[Glied], level: u32, jetzt: bool, s: &mut Summe) {
        let ersatz: Vec<_> = self.wirkungen.iter().filter(|a| a.w.ziel == id && a.w.art == "statt" && a.ab <= level).collect();
        for g in glieder {
            let tausch = ersatz.iter().find(|a| a.w.statt == g.von && !g.von.is_empty());
            let von = tausch.map_or(g.von.as_str(), |a| a.w.je.as_str());
            let wert = self.von(von, level, jetzt);
            if jetzt {
                s.gehoben = s.gehoben + g.faktor * self.gehoben(von, level);
            }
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
        // Von Hand vergeben (0.6.22). Älteres kann keinen Vorteil nennen, deshalb
        // zählt es auch bei Zahlen aus einem alten Bogen.
        for (a, woher, _) in self.freie().filter(|(a, ..)| ziele.contains(&a.ziel.as_str()) && a.seit_level <= self.level) {
            let n = a.wert.gerundet().max(1);
            let (n, text) = match a.art.as_str() {
                "vorteil" => (n, "Vorteil"),
                "nachteil" => (-n, "Nachteil"),
                _ => continue,
            };
            summe += n;
            let quelle = if a.grund.is_empty() { woher.to_string() } else { a.grund.clone() };
            teile.push(Teil { text: text.into(), quelle, zahl: if n.abs() > 1 { format!("{}x", n.abs()) } else { String::new() } });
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

    /// Eine Zahl aus einem alten Bogen mit den Besonderheiten obendrauf (0.6.6),
    /// zuletzt die Form, in der er gerade ist, und neue Einträge (0.6.22). Ältere
    /// Abweichungen können schon in ihr stecken. `gehoben` ist, was sie durch
    /// höhere Grundwerte steigt. Dazu, was sie ohne all das wäre.
    fn uebernommene_summe(&self, id: &str, ziele: &[&str], level: u32, jetzt: bool, gehoben: i64) -> Option<(Summe, Bruch)> {
        let (wert, quelle) = self.uebernommen(id)?;
        let mut s = Summe::default();
        s.setze("übernommen", quelle, wert);
        self.abweichungen_auf(ziele, level, jetzt, Wovon::Besonderheiten, &mut s);
        let ohne = s.wert;
        if gehoben != 0 {
            s.plus("", "andere Grundwerte", ganz(gehoben));
        }
        self.abweichungen_auf(ziele, level, jetzt, Wovon::Dazu, &mut s);
        Some((s, ohne))
    }

    /// Was angelegte Ausrüstung über ihre Regeln an einer Zahl aus einem alten
    /// Bogen ändert, wenn es dort noch nicht drinsteckt (0.6.22), etwa die
    /// Formel eines Schilds. `mit` ist die Rechnung mit ihr.
    fn durch_dinge(&self, e: &Eintrag, id: &str, mit: i64, runde: impl Fn(Bruch) -> i64) -> i64 {
        let gilt = |g: &Gegenstand| g.angelegt && !g.vorlage.is_empty() && g.regeln_obendrauf.iter().any(|z| z == id);
        if e.liste != "wert" || id != e.id || self.uebernommen(id).is_none() || !self.b.gegenstaende.iter().any(gilt) {
            return 0;
        }
        let mut b = self.b.clone();
        // Seine eigenen Wirkungen zählen für sich, deshalb geht nur die Vorlage weg.
        b.gegenstaende.iter_mut().filter(|g| gilt(g)).for_each(|g| {
            g.vorlage.clear();
            g.art.clear();
        });
        let ohne = Lauf::neu(self.r, &b);
        mit - ohne.roh(e).map_or(mit, |s| runde(s.wert))
    }

    /// Runden, Deckel, `fest` und Übernommenes.
    fn schliesse_ab(&self, e: &Eintrag, id: &str, mut s: Summe, deckel: bool) -> Rechenwert {
        let genau = s.wert;
        let runde = |b: Bruch| match e.runden.as_str() {
            "ab" => b.abgerundet(),
            "auf" => b.aufgerundet(),
            _ => b.gerundet(),
        };
        let mut zahl = runde(genau);
        let gehoben = zahl - runde(genau - s.gehoben) + self.durch_dinge(e, id, zahl, runde);
        // Eine Form kann die Obergrenze der Kampfwerte anheben (0.6.22).
        let mehr = if e.gruppe == "kampfwert" { self.formen().map(|f| f.deckel_plus).max().unwrap_or(0) } else { 0 };
        let hoechstens = e.deckel.map(|d| {
            let auf_ziel = |a: &&Aktiv| a.ab <= self.level && a.w.art == "setzt" && a.w.ziel.strip_prefix("deckel:") == Some(e.id.as_str());
            self.wirkungen.iter().filter(auf_ziel).map(|a| a.w.wert).max().unwrap_or(d).gerundet() + mehr
        });
        let mut gedeckelt = hoechstens.filter(|h| deckel && zahl > *h);
        zahl = gedeckelt.unwrap_or(zahl);
        if let Some(a) = self.wirkungen.iter().filter(|a| a.ab <= self.level && a.w.art == "fest" && a.w.ziel == e.id).last() {
            s.setze("immer", &a.quelle, a.w.wert);
            zahl = a.w.wert.gerundet();
        }
        // Bei einer Waffe zählt auch, was auf alle Waffen wirkt.
        let uebernommen = self.uebernommene_summe(id, &[e.id.as_str(), id], self.level, true, gehoben);
        let ist_uebernommen = uebernommen.is_some();
        if let Some((u, ohne)) = uebernommen {
            zahl = u.wert.gerundet();
            // Was dazukommt, hebt nicht über den Deckel. Was schon darüber lag, bleibt.
            gedeckelt = hoechstens.filter(|_| deckel).map(|h| h.max(ohne.gerundet())).filter(|h| zahl > *h);
            zahl = gedeckelt.unwrap_or(zahl);
            s.teile = u.teile;
        }
        let mut vorteile = Vec::new();
        let gruppe = format!("gruppe:{}", e.gruppe);
        // Bei einer Waffe auch, was nur für sie gilt.
        let ziele = [e.id.as_str(), gruppe.as_str(), id];
        let vorteil = self.vorteil(1, if id == e.id { &ziele[..2] } else { &ziele }, &self.gewaehlt_auf("grundwertvorteil:", &e.id), &mut vorteile);
        s.teile.extend(vorteile);
        Rechenwert { id: id.into(), name: e.name.clone(), gruppe: e.gruppe.clone(), zahl, genau: dezimal(genau), teile: s.teile, gedeckelt, uebernommen: ist_uebernommen, vorteil }
    }

    // ---------- Eigene Formeln (0.6.11) ----------

    /// Die eigene Formel für ein Ziel, wenn sie gilt und rechnet.
    pub(crate) fn eigene_formel(&self, ziel: &str) -> Option<&'a Formel> {
        self.b.formeln.iter().rev().find(|f| f.ziel == ziel && !f.ruht && !f.glieder.is_empty()).filter(|f| self.formelfehler(f).is_none())
    }

    /// Wovon ein Ziel abhängt: nach der eigenen Formel, sonst nach den Regeln.
    fn haengt_ab_von(&self, ziel: &str) -> Vec<&'a str> {
        let eigen = self.b.formeln.iter().rev().find(|f| f.ziel == ziel && !f.ruht && !f.glieder.is_empty());
        let glieder: &[Glied] = match (eigen, self.index.get(ziel)) {
            (Some(f), _) => &f.glieder,
            (None, Some(e)) => self.wirkungen.iter().filter(|a| a.w.ziel == ziel && a.w.art == "formel" && a.ab <= self.level).last().map_or(&e.formel, |a| &a.w.glieder),
            _ => &[],
        };
        glieder.iter().map(|g| g.von.as_str()).filter(|v| !v.is_empty()).collect()
    }

    /// Warum eine eigene Formel nicht rechnet: Sie nennt etwas, das es nicht
    /// gibt, oder braucht am Ende sich selbst.
    pub(crate) fn formelfehler(&self, f: &Formel) -> Option<String> {
        for g in &f.glieder {
            let da = match g.von.as_str() {
                "" | "level" => true,
                v => match v.strip_prefix("probe:") {
                    Some(p) => self.index.get(p).is_some_and(|e| e.liste == "probe"),
                    None => self.index.get(v).is_some_and(|e| matches!(e.liste.as_str(), "grundwert" | "wert")),
                },
            };
            if !da {
                return Some(format!("Sie nennt „{}“, das es in den Regeln nicht gibt.", g.von));
            }
        }
        let (mut offen, mut gesehen): (Vec<&str>, BTreeSet<&str>) = (f.glieder.iter().map(|g| g.von.as_str()).collect(), BTreeSet::new());
        while let Some(v) = offen.pop() {
            if v == f.ziel {
                return Some("Sie braucht am Ende ihren eigenen Wert.".into());
            }
            if gesehen.insert(v) {
                offen.extend(self.haengt_ab_von(v));
            }
        }
        None
    }

    /// Rechnet eine eigene Formel aus. Jeder Teil nennt sie als Herkunft.
    fn rechne_eigene(&self, f: &Formel, s: &mut Summe) {
        let quelle = if f.grund.trim().is_empty() { "Eigene Formel".to_string() } else { format!("Eigene Formel: {}", f.grund.trim()) };
        for g in &f.glieder {
            let wert = self.von(&g.von, self.level, true);
            s.gehoben = s.gehoben + g.faktor * self.gehoben(&g.von, self.level);
            match g.von.as_str() {
                "" => s.plus("fest", &quelle, g.faktor),
                "level" => s.plus(format!("{} × Level {}", dezimal(g.faktor), self.level), &quelle, g.faktor * wert),
                v => s.plus(format!("{} × {} {}", dezimal(g.faktor), self.name(ohne_vorsatz(v)), dezimal(wert)), &quelle, g.faktor * wert),
            }
        }
    }

    /// Was nur eine eigene Formel kennt: alles, dessen Ziel kein Wert der Regeln und keine Waffe ist.
    fn eigene_werte(&self) -> Vec<Rechenwert> {
        let mut aus: Vec<Rechenwert> = Vec::new();
        for f in self.b.formeln.iter().rev().filter(|f| !f.ruht && !f.glieder.is_empty() && !f.ziel.starts_with("waffe:") && !self.index.contains_key(f.ziel.as_str())) {
            if aus.iter().any(|w| w.id == f.ziel) || self.formelfehler(f).is_some() {
                continue;
            }
            let mut s = Summe::default();
            self.rechne_eigene(f, &mut s);
            self.abweichungen(&f.ziel, self.level, true, &mut s);
            aus.push(Rechenwert { id: f.ziel.clone(), name: f.grund.clone(), gruppe: "eigen".into(), zahl: s.wert.gerundet(), genau: dezimal(s.wert), teile: s.teile, gedeckelt: None, uebernommen: false, vorteil: 0 });
        }
        aus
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
        let w = self.roh(e).map(|s| self.schliesse_ab(e, id, s, true));
        self.laeuft.borrow_mut().remove(id);
        let w = w?;
        self.fertig.borrow_mut().insert(id.into(), w.clone());
        Some(w)
    }

    /// Ein berechneter Wert, bevor gerundet und gedeckelt wird.
    fn roh(&self, e: &Eintrag) -> Option<Summe> {
        let id = self.index.get_key_value(e.id.as_str()).map(|(k, _)| *k)?;
        let mut s = Summe::default();
        let eigene: Vec<_> = self.wirkungen.iter().filter(|a| a.w.ziel == id && a.w.art == "formel" && a.ab <= self.level).collect();
        match self.eigene_formel(id) {
            Some(f) => self.rechne_eigene(f, &mut s),
            None => self.formel(id, eigene.last().map_or(&e.formel, |a| &a.w.glieder), self.level, true, &mut s),
        }
        self.boni(e, &mut s);
        Some(s)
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
        self.waffe_mit(g, self.b.wahl.iter().any(|w| w.art == "geuebt" && w.vorlage == g.vorlage) || self.von_selbst_geuebt(&g.vorlage))
    }

    /// Ob Volk oder Klasse mit dieser Waffe schon geübt sind (0.6.21).
    fn von_selbst_geuebt(&self, waffe: &str) -> bool {
        self.wirkungen.iter().any(|a| a.ab <= self.level && a.w.art == "hat" && a.w.ziel.strip_prefix("geuebt:") == Some(waffe))
    }

    /// Würfe, die es bei jedem Aufstieg zu einem Vorrat dazugibt (0.6.21): Wirkung, Vorrat, Seiten.
    pub(crate) fn levelwuerfe(&self) -> impl Iterator<Item = (&Aktiv<'a>, &'a str, i64)> {
        self.wirkungen.iter().filter(|a| a.w.art == "plus").filter_map(|a| Some((a, a.w.ziel.strip_prefix("wurf:")?, wuerfelseiten(&a.w.je)?)))
    }

    fn formelfrage(&self) -> Option<(i64, i64)> {
        let alt = self.b.uebernommen.iter().find(|u| u.ziel == OHNE_WAFFE && !u.bleibt)?.zahl?.gerundet();
        if !self.wirkungen.iter().any(|a| a.w.ziel == OHNE_WAFFE && a.w.art == "formel" && a.ab <= self.level) {
            return None;
        }
        let mut b = crate::altbogen::ohne_obendrauf(self.b);
        b.uebernommen.retain(|u| u.ziel != OHNE_WAFFE);
        let neu = Lauf::neu(self.r, &b).wert(OHNE_WAFFE)?.zahl;
        (neu != alt).then_some((alt, neu))
    }

    /// Setzt in einem Schaden Level und Grundwerte ein (0.6.22). `None`, wenn
    /// es nichts zu rechnen gibt oder sich etwas nicht lesen lässt.
    pub(crate) fn schaden(&self, text: &str) -> Option<String> {
        let s = crate::schaden::lies(text).filter(|s| s.rechnet())?;
        s.rechne(|name| {
            let n = name.to_lowercase();
            if matches!(n.as_str(), "lvl" | "level") {
                return Some(ganz(i64::from(self.level)));
            }
            let e = self.r.liste("grundwert").find(|e| e.name.to_lowercase() == n || e.andere_namen.iter().any(|a| a.to_lowercase() == n))?;
            Some(self.von(&e.id, self.level, true))
        })
    }

    /// Was ein waffenloser Angriff an Schaden macht: nach der Klasse, sonst wie
    /// ein Faustschlag (0.6.22). Die Formel, wie sie in den Regeln steht.
    pub(crate) fn waffenlos(&self) -> String {
        let klasse = self.wirkungen.iter().filter(|a| a.ab <= self.level && a.w.art == "hat").filter_map(|a| a.w.ziel.strip_prefix("waffenlos:")).last();
        klasse.map_or_else(|| self.faustschlag(), String::from)
    }

    pub(crate) fn faustschlag(&self) -> String {
        self.r.liste("waffe").find(|e| e.gruppe.to_lowercase() == "waffenlos").and_then(|e| e.felder.get("Schaden").cloned()).unwrap_or_default()
    }

    /// Was bei vergangenen Aufstiegen liegen blieb (0.6.21).
    fn nachholbar(&self, offen: i64) -> Vec<Nachholbar> {
        let start = crate::altbogen::startstand(self.b).unwrap_or(0);
        let da = |level: u32, vorsatz: &str| self.b.aufstiege.iter().any(|a| a.level == level && a.gewaehlt.iter().any(|g| g.starts_with(vorsatz)));
        let mut aus = Vec::new();
        if offen > 0 {
            aus.push(Nachholbar { level: start, was: "offen".into(), punkte: offen, ..Default::default() });
        }
        for level in start + 1..=self.level {
            let punkte = self.punkte_je(level).gerundet();
            if punkte > 0 && !da(level, "punkte:") {
                aus.push(Nachholbar { level, was: "punkte".into(), punkte, ..Default::default() });
            }
            for (a, vorrat, seiten) in self.levelwuerfe().filter(|(a, ..)| a.ab.max(1) <= level) {
                if self.wurf(level, &a.w.ziel).is_none() {
                    aus.push(Nachholbar { level, was: a.w.ziel.clone(), punkte: 0, wurf: Some(Levelwurf { wofuer: a.w.ziel.clone(), name: self.name(vorrat), anzahl: a.w.wert.gerundet(), seiten, quelle: a.quelle.clone() }) });
                }
            }
        }
        aus
    }

    /// Wie viele je Gruppe erlaubt sind: `hoechstens_<art>_<gruppe>`, dazu, was
    /// eine Wahl nur aus dieser Gruppe gibt (0.6.19).
    pub(crate) fn grenzen(&self) -> Vec<Gruppengrenze> {
        let aus = self.r.liste("zahl").filter_map(|z| {
            let (art, gruppe) = z.id.strip_prefix("hoechstens_")?.split_once('_')?;
            let grund = self.zahl(&z.id)?.gerundet();
            let ziel = format!("wahl:{art}");
            let mehr: i64 = self.wirkungen.iter().filter(|a| a.ab > 0 && a.ab <= self.level && a.w.ziel == ziel && a.w.art == "plus" && a.w.nur.len() == 1 && a.w.nur[0].to_lowercase() == gruppe).map(|a| a.w.wert.gerundet()).sum();
            let hat = self.b.wahl.iter().filter(|w| w.art == art && !w.von_hand).filter(|w| self.index.get(w.vorlage.as_str()).is_some_and(|e| e.gruppe.to_lowercase() == gruppe)).count() as i64;
            let gruppe = self.r.liste(art).find(|e| e.gruppe.to_lowercase() == gruppe).map_or_else(|| gruppe.to_string(), |e| e.gruppe.clone());
            Some(Gruppengrenze { art: art.into(), gruppe, name: z.name.clone(), hat, hoechstens: grund + mehr })
        });
        aus.collect()
    }

    /// Ob diese Kampfkunst zu Volk oder Klasse gehört oder für alle da ist.
    fn ist_eigene_kunst(&self, e: &Eintrag) -> bool {
        e.bezug.is_empty() || self.b.wahl.iter().any(|x| e.bezug.contains(&x.vorlage))
    }

    /// Ob eine Wahl „nur aus …“ diese Kampfkunst zulässt (0.6.21). Eine Klasse
    /// meint auch die ihrer Unterklassen, eine Gruppe nur, was anderen gehört.
    pub(crate) fn kunst_passt(&self, nur: &[String], e: &Eintrag) -> bool {
        if self.wirkungen.iter().any(|a| a.ab <= self.level && a.w.ziel.strip_prefix("gibt:") == Some(e.id.as_str())) || !e.ist_waehlbar() {
            return false;
        }
        nur.iter().any(|n| {
            let gehoert = e.bezug.iter().any(|b| b == n || self.index.get(b.as_str()).is_some_and(|k| k.bezug.contains(n)));
            *n == e.id || gehoert || (n.to_lowercase() == e.gruppe.to_lowercase() && !self.ist_eigene_kunst(e))
        })
    }

    /// Verteilt die gewählten Kampfkünste, die sonst nicht erlaubt wären, auf die
    /// Wahlen „nur aus …“. Zurück kommt, was nirgends hineinpasst, und welche
    /// dieser Wahlen noch frei sind.
    pub(crate) fn fremde_kuenste(&self) -> (Vec<&'a Eintrag>, Vec<&'a [String]>) {
        let von_selbst: BTreeSet<&str> = self.r.eintraege.iter().flat_map(|e| &e.wirkungen).filter_map(|w| w.ziel.strip_prefix("gibt:")).collect();
        let plaetze: Vec<&'a [String]> = self
            .wirkungen
            .iter()
            .filter(|a| a.ab <= self.level && a.w.art == "plus" && a.w.ziel == "wahl:kampfkunst" && !a.w.nur.is_empty())
            .flat_map(|a| std::iter::repeat_n(a.w.nur.as_slice(), usize::try_from(a.w.wert.gerundet()).unwrap_or(0)))
            .collect();
        let fremd: Vec<&'a Eintrag> = self
            .b
            .wahl
            .iter()
            .filter(|w| w.art == "kampfkunst" && !w.von_hand && !w.entfallen)
            .filter_map(|w| self.index.get(w.vorlage.as_str()).copied())
            .filter(|e| e.liste == "kampfkunst" && (von_selbst.contains(e.id.as_str()) || !self.ist_eigene_kunst(e)))
            .collect();
        // Wer wo sitzt. Ist ein Platz belegt, rückt sein Inhaber, wenn er kann.
        fn setze(i: usize, passt: &dyn Fn(usize, usize) -> bool, sitz: &mut [Option<usize>], gesehen: &mut [bool]) -> bool {
            for p in 0..sitz.len() {
                if gesehen[p] || !passt(i, p) {
                    continue;
                }
                gesehen[p] = true;
                if sitz[p].is_none_or(|j| setze(j, passt, sitz, gesehen)) {
                    sitz[p] = Some(i);
                    return true;
                }
            }
            false
        }
        let passt = |i: usize, p: usize| self.kunst_passt(plaetze[p], fremd[i]);
        let mut sitz = vec![None; plaetze.len()];
        let uebrig = (0..fremd.len()).filter(|i| !setze(*i, &passt, &mut sitz, &mut vec![false; plaetze.len()])).map(|i| fremd[i]).collect();
        (uebrig, plaetze.iter().zip(&sitz).filter(|(_, s)| s.is_none()).map(|(p, _)| *p).collect())
    }

    /// Welche Kampfkünste diese Wahl zulässt, ohne die schon gewählten.
    pub(crate) fn kuenste_aus(&self, nur: &[String]) -> Vec<String> {
        self.r.liste("kampfkunst").filter(|e| self.kunst_passt(nur, e) && !self.b.wahl.iter().any(|w| w.art == "kampfkunst" && w.vorlage == e.id)).map(|e| e.id.clone()).collect()
    }

    /// Der Schutz aus den Regeln. Derselbe aus mehreren Quellen steht einmal da.
    fn schutz(&self) -> Vec<Rechenschutz> {
        let mut aus: Vec<Rechenschutz> = Vec::new();
        for (quelle, s) in &self.schutz {
            match aus.iter_mut().find(|x| x.art == s.art && x.name == s.name && x.text == s.text) {
                Some(x) => x.quellen.push(quelle.clone()),
                None => aus.push(Rechenschutz { art: s.art.clone(), name: s.name.clone(), text: s.text.clone(), quellen: vec![quelle.clone()] }),
            }
        }
        for (quelle, w, s) in self.schutzwahl().into_iter().filter(|(_, w, _)| !w.gewaehlt.is_empty()) {
            match aus.iter_mut().find(|x| x.art == w.art && x.name == w.gewaehlt && x.text == s.text) {
                Some(x) => x.quellen.push(quelle),
                None => aus.push(Rechenschutz { art: w.art, name: w.gewaehlt, text: s.text.clone(), quellen: vec![quelle] }),
            }
        }
        aus
    }

    /// Was die Regeln zum Aussuchen geben (0.6.23), je Platz eines. Was in
    /// einer gleichnamigen Auswahl schon gewählt ist, auch bei einem anderen
    /// Eintrag, zählt und steht nicht noch einmal zur Wahl.
    fn schutzwahl(&self) -> Vec<(String, Schutzwahl, &'a Regelschutz)> {
        let mut alle: Vec<(String, Schutzwahl, &'a Regelschutz)> = Vec::new();
        for (quelle, von, s) in &self.schutz_zur_wahl {
            let anzahl = s.anzahl.max(1);
            for n in 1..=anzahl {
                let aus = if n == 1 { format!("{von}/{}", s.ab_level) } else { format!("{von}/{}/{n}", s.ab_level) };
                let vergeben = |name: &str| alle.iter().any(|(_, w, x)| x.art == s.art && x.name == s.name && w.gewaehlt == name);
                let gewaehlt = self.b.schutz.iter().find(|x| x.aus == aus && x.art == s.art && s.auswahl.contains(&x.name) && !vergeben(&x.name)).map(|x| x.name.clone()).unwrap_or_default();
                let name = if anzahl == 1 { s.name.clone() } else { format!("{} {n} von {anzahl}", s.name) };
                alle.push((quelle.clone(), Schutzwahl { aus, art: s.art.clone(), name, auswahl: Vec::new(), gewaehlt, quelle: quelle.clone() }, *s));
            }
        }
        let vergeben: Vec<(&str, &str, String, String)> = alle.iter().map(|(_, w, s)| (s.art.as_str(), s.name.as_str(), w.aus.clone(), w.gewaehlt.clone())).collect();
        for (_, w, s) in &mut alle {
            w.auswahl = s.auswahl.iter().filter(|n| !vergeben.iter().any(|(art, name, aus, g)| *art == s.art && *name == s.name && *aus != w.aus && g == *n)).cloned().collect();
        }
        alle
    }

    fn waffe_mit(&self, g: &Gegenstand, geuebt: bool) -> Option<Rechenwert> {
        let e = self.index.get("waffenangriff").copied()?;
        let kennung = format!("waffe:{}", g.id);
        let waffe = self.index.get(g.vorlage.as_str()).copied().filter(|w| w.liste == "waffe");
        // Eine Waffe ohne Regeln trifft, wie es für sie eingetragen ist.
        let eigen = self.eigene_formel(&kennung);
        if waffe.is_none() && eigen.is_none() && self.uebernommen(&kennung).is_none() && !self.b.abweichungen.iter().any(|a| a.ziel == kennung && !a.ruht) {
            return None;
        }
        let mut s = Summe::default();
        // Der Faustschlag trifft mit der Attacke ohne Waffe, ob geübt oder nicht (0.6.22).
        if let (None, Some(at)) = (eigen, waffe.filter(|w| w.formel.is_empty() && w.gruppe.to_lowercase() == "waffenlos").and_then(|_| self.wert(OHNE_WAFFE))) {
            s.setze("", at.name, ganz(at.zahl));
            self.abweichungen(&kennung, self.level, true, &mut s);
            let mut w = self.schliesse_ab(e, &kennung, s, false);
            w.name = format!("{}: {}", e.name, if g.name.is_empty() { waffe.map_or("Waffe", |w| w.name.as_str()) } else { &g.name });
            return Some(w);
        }
        match (eigen, waffe) {
            (Some(f), _) => self.rechne_eigene(f, &mut s),
            (None, Some(w)) => self.formel("waffenangriff", &w.formel, self.level, true, &mut s),
            _ => {}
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
        // Ein Vorrat, den es erst ab einem Level gibt (0.6.12): `<Vorrat>_ab_level`.
        if self.zahl(&format!("{id}_ab_level")).is_some_and(|ab| ganz(i64::from(self.level)) < ab) && self.uebernommen(id).is_none() {
            return None;
        }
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
            if self.zuwachs_fest() || self.gewaehlt(&format!("zuwachs:{id}"), level).contains(&level) {
                let wert = self.wurf(level, &format!("zuwachs:{id}")).map(ganz).or_else(|| self.zuwachs(id, level)).unwrap_or_default();
                // Ohne Wahl zählt nur, was das Level wirklich gibt: Sonst stünde jeder Vorrat mit null da.
                if self.zuwachs_fest() && wert == Bruch::NULL {
                    continue;
                }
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
        for (a, vorrat, seiten) in self.levelwuerfe().filter(|(_, v, _)| *v == id) {
            let wuerfe: Vec<i64> = (a.ab.max(1)..=self.level).filter_map(|l| self.wurf(l, &a.w.ziel)).collect();
            if !wuerfe.is_empty() && vorrat == id {
                s.plus(format!("{} × {}W{seiten} gewürfelt", wuerfe.len(), a.w.wert.gerundet()), &a.quelle, ganz(wuerfe.iter().sum()));
            }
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
        if let Some((u, ohne)) = self.uebernommene_summe(id, &[id], self.level, true, 0) {
            let hoechstens = self.zahl("probe_hoechstens").map(|h| h.max(ohne).gerundet());
            punkte = u.wert.gerundet();
            punkte = hoechstens.map_or(punkte, |h| punkte.min(h));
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

    /// Wie hoch ein Grundwert bei der Erstellung gehen darf. Der eigene
    /// Höchstwert eines Volks gilt auch da, wenn er niedriger ist (0.6.19).
    pub(crate) fn kauf_hoechstens(&self, id: &str) -> Option<i64> {
        let deckel = self.wirkungen.iter().filter(|a| a.ab == 0 && a.w.art == "setzt" && a.w.ziel.strip_prefix("deckel:") == Some(id)).map(|a| a.w.wert).max();
        self.zahl("grundwert_kauf_hoechstens").into_iter().chain(deckel).min().map(Bruch::gerundet)
    }

    fn preise(&self) -> BTreeMap<String, Preis> {
        let mut aus = BTreeMap::new();
        let grenze = |id: &str| self.zahl(id).map(Bruch::gerundet);
        for g in self.r.liste("grundwert") {
            let gekauft = Self::gekauft(&self.b.grundwerte, &g.id);
            let jetzt = self.kaufstart(&g.id) + gekauft;
            let voll = self.kauf_hoechstens(&g.id).or(grenze("grundwert_hoechstens")).is_some_and(|h| jetzt >= h);
            aus.insert(g.id.clone(), Preis { gekauft, wert: jetzt, verfaellt: self.grundwert(&g.id, 0, false).verfaellt, naechster: (!voll).then(|| self.kosten("kosten_grundwert", jetzt, jetzt + 1)), hoechstens: None });
        }
        for p in self.r.liste("probe") {
            let gekauft = Self::gekauft(&self.b.proben, &p.id);
            // Auch Geschenktes und Übernommenes zählt: Darüber hinaus brächte ein Punkt nichts (0.6.21).
            let hoechstens = grenze("probe_hoechstens").map(|h| gekauft + (h - gekauft.max(self.probenpunkte(&p.id).0)).max(0));
            let voll = hoechstens.is_some_and(|h| gekauft >= h);
            aus.insert(p.id.clone(), Preis { gekauft, wert: gekauft, verfaellt: 0, naechster: (!voll).then(|| self.kosten("kosten_probe", gekauft, gekauft + 1)), hoechstens });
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

    /// Bei einem Bogen aus einer alten Datei: was in dieser Gruppe schon
    /// verteilt war, als er eingelesen wurde. Das sind die Punkte seiner
    /// Proben, soweit die Regeln sie nicht schenken und sie nicht erst in der
    /// App dazukamen (die feste Zahl zieht bei jedem Aufstieg mit). Die Regeln
    /// können mehr vorsehen: Der Rest bleibt offen.
    fn damals_vergeben(&self, gruppe: &str) -> i64 {
        let Some(start) = crate::altbogen::startstand(self.b) else { return 0 };
        let ziel = format!("gruppe:{gruppe}");
        self.r
            .liste("probe")
            .filter(|p| p.gruppe == gruppe)
            .filter_map(|p| Some((p, self.b.uebernommen.iter().find(|u| u.ziel == p.id)?.zahl?.gerundet())))
            .map(|(p, punkte)| {
                let geschenkt: Bruch = self.wirkungen.iter().filter(|a| a.w.art == "plus" && a.ab <= start && (a.w.ziel == p.id || a.w.ziel == ziel)).fold(Bruch::default(), |s, a| s + a.w.wert);
                self.kosten("kosten_probe", 0, (punkte - geschenkt.gerundet() - Self::gekauft(&self.b.proben, &p.id)).max(0))
            })
            .sum()
    }

    /// Dazu, wie viele Punkte aus einem alten Bogen noch keiner Gruppe zugeteilt sind (0.6.21).
    fn budgets(&self) -> (Vec<Budget>, i64) {
        let (mut aus, mut ohne_gruppe) = (Vec::new(), 0);
        // Mit einer Tabelle nach dem Level kommen die Punkte erst unterwegs (0.6.12).
        let kaufpunkte = match self.index.get("kaufpunkte") {
            Some(e) if !e.tabelle.is_empty() => Self::aus_tabelle(e, ganz(i64::from(self.level))),
            _ => self.zahl("kaufpunkte"),
        };
        if let Some(hat) = kaufpunkte {
            let ausgegeben = self
                .r
                .liste("grundwert")
                .map(|g| {
                    let start = self.kaufstart(&g.id);
                    self.kosten("kosten_grundwert", start, start + Self::gekauft(&self.b.grundwerte, &g.id))
                })
                .sum();
            aus.push(Budget { id: "kaufpunkte".into(), name: self.name("kaufpunkte"), hat: hat.gerundet(), ausgegeben, nur: vec![], teils: None });
        }
        // Bei einem Bogen aus einer alten Datei (0.6.12): Verteilt ist, was in
        // ihm steht. Wohin die Punkte der Level davor gingen, sagt er nicht: Sie
        // decken zuerst, was eine Gruppe über Start und Klasse hinaus trägt. Was
        // dann noch übrig ist, ist offen und steht bei der Gruppe, in der schon
        // am meisten verteilt ist.
        let start = crate::altbogen::startstand(self.b).map(|s| s.min(self.level));
        let mut gruppen: Vec<(Budget, i64, i64)> = Vec::new();
        for g in self.r.liste("probengruppe") {
            let ziel = format!("punkte:{}", g.id);
            let hat = |level: u32| {
                let mut s = Summe::default();
                self.regeln(&[&ziel], level, &mut s);
                s.wert = self.gewaehlt(&ziel, level).into_iter().fold(s.wert, |summe, l| summe + self.punkte_je(l));
                for _ in self.gewaehlt(&format!("wahlpunkte:{}", g.id), level) {
                    s.wert = self.wirkungen.iter().filter(|a| a.w.ziel == "wahl:punkte" && a.ab <= level).fold(s.wert, |x, a| x + a.w.wert);
                }
                s.wert.gerundet()
            };
            let ausgegeben: i64 = self.r.liste("probe").filter(|p| p.gruppe == g.id).map(|p| self.kosten("kosten_probe", 0, Self::gekauft(&self.b.proben, &p.id))).sum();
            gruppen.push((Budget { id: g.id.clone(), name: g.name.clone(), hat: hat(self.level), ausgegeben, nur: vec![], teils: None }, start.map_or(0, &hat), start.map_or(0, |_| self.damals_vergeben(&g.id))));
        }
        if let Some(s) = start {
            let ohne_wahl = |l: &u32| !self.b.aufstiege.iter().any(|a| a.level == *l && a.gewaehlt.iter().any(|g| g.starts_with("punkte:")));
            let mut frei: i64 = (1..=s).filter(ohne_wahl).map(|l| self.punkte_je(l).gerundet()).sum();
            let mut dazu = vec![0; gruppen.len()];
            for (i, (_, hatte, damals)) in gruppen.iter().enumerate() {
                dazu[i] = (damals - hatte).clamp(0, frei);
                frei -= dazu[i];
            }
            // Wohin sie sollen, lässt sich aussuchen, je Level eine Gruppe (0.6.21).
            for (_, g) in self.gewaehlte("offen:") {
                if let Some(i) = gruppen.iter().position(|x| x.0.id == g) {
                    let n = self.punkte_je(s.max(1)).gerundet().clamp(0, frei);
                    dazu[i] += n;
                    frei -= n;
                }
            }
            ohne_gruppe = frei;
            if frei > 0 {
                // Bei Gleichstand die erste: `max_by_key` nähme die letzte.
                let meiste = gruppen.iter().map(|g| g.2).max().unwrap_or(0);
                if let Some(i) = gruppen.iter().position(|g| g.2 == meiste) {
                    dazu[i] += frei;
                }
            }
            for (i, (b, hatte, damals)) in gruppen.iter_mut().enumerate() {
                b.hat += dazu[i];
                // Trägt der alte Bogen noch mehr, ist das seine Sache und kein Minus.
                b.ausgegeben += (*damals).min(*hatte + dazu[i]);
            }
        }
        aus.extend(gruppen.into_iter().map(|g| g.0));
        (aus, ohne_gruppe)
    }

    /// Worauf eine freie Wahl beschränkt ist. Kommt auch nur eine davon ohne
    /// Einschränkung, steht wieder alles offen: Welche gemeint ist, weiß niemand.
    fn nur_aus(&self, was: &str, level: u32) -> Vec<String> {
        if self.zahl(&format!("anzahl_{was}")).is_some_and(|n| n > Bruch::NULL) {
            return Vec::new();
        }
        let ziel = format!("wahl:{was}");
        let alle: Vec<&Aktiv> = self.wirkungen.iter().filter(|a| a.w.art == "plus" && a.w.ziel == ziel && a.ab <= level).collect();
        if alle.iter().any(|a| a.w.nur.is_empty()) {
            return Vec::new();
        }
        alle.iter().flat_map(|a| &a.w.nur).collect::<BTreeSet<_>>().into_iter().cloned().collect()
    }

    /// Aus welchen Gruppen ein Teil einer Wahl kommen muss, und wie viele frei sind.
    fn teils_aus(&self, was: &str, level: u32) -> Option<(Vec<String>, i64)> {
        let ziel = format!("wahl:{was}");
        let alle: Vec<&Aktiv> = self.wirkungen.iter().filter(|a| a.w.art == "plus" && a.w.ziel == ziel && a.ab <= level).collect();
        let nur: BTreeSet<&String> = alle.iter().flat_map(|a| &a.w.nur).collect();
        let frei: i64 = alle.iter().filter(|a| a.w.nur.is_empty()).map(|a| a.w.wert.gerundet()).sum::<i64>() + self.zahl(&format!("anzahl_{was}")).map_or(0, Bruch::gerundet);
        (!nur.is_empty() && frei > 0).then(|| (nur.into_iter().cloned().collect(), frei))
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
            (stufen + self.b.wahl.iter().filter(|w| w.art == was && !w.von_hand && !(was == "geuebt" && self.von_selbst_geuebt(&w.vorlage))).count() + eigene) as i64
        };
        erlaubt.into_iter().map(|(was, hat)| Budget { id: was.into(), name: was.replace('_', " "), hat, ausgegeben: gewaehlt(was), nur: self.nur_aus(was, level), teils: self.teils_aus(was, level) }).filter(|b| b.hat != 0 || b.ausgegeben != 0).collect()
    }
}

/// An welchem Klassenplatz etwas Gewähltes steht: 0 für die erste Klasse und
/// alles andere, 1 für die Nebenklasse, 2 und 3 für `…3` und `…4`.
pub(crate) fn klassenplatz(art: &str) -> u8 {
    match art.strip_prefix("neben") {
        None => 0,
        Some(rest) => rest.chars().last().and_then(|c| c.to_digit(10)).map_or(1, |n| n.saturating_sub(1).clamp(1, 9) as u8),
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
/// Was dieser Charakter von selbst dazubekommt, je mit der Kennung dessen, was
/// es mitbringt (0.6.21).
pub fn gebracht(r: &Regelwerk, b: &Bogen) -> Vec<(String, String)> {
    Lauf::neu(r, b).gebracht.iter().map(|(e, von, _)| (e.id.clone(), von.id.clone())).collect()
}

pub fn rechne(r: &Regelwerk, b: &Bogen) -> Rechnung {
    let mut aus = rechne_roh(r, b);
    // Ein Bogen aus einer alten Datei trägt seine Zahlen als feste Werte, nicht
    // als verteilte Punkte (0.6.12). Was bis zu seinem Level zu wählen und zu
    // kaufen war, gilt deshalb als erledigt.
    if let Some(start) = crate::altbogen::startstand(b) {
        let mut damals = b.clone();
        damals.aufstiege.retain(|a| a.level <= start);
        damals.proben.clear();
        damals.grundwerte.clear();
        let basis = rechne_roh(r, &damals);
        // Punkte für Proben zählt der Lauf selbst aus den Zahlen der Datei.
        // Alles andere, etwa Kaufpunkte und Wahlen, gilt bis dahin als vergeben.
        for x in aus.budgets.iter_mut().filter(|x| !r.liste("probengruppe").any(|g| g.id == x.id)) {
            if let Some(alt) = basis.budgets.iter().find(|y| y.id == x.id) {
                x.ausgegeben += (alt.hat - alt.ausgegeben).max(0);
            }
        }
    }
    aus
}

fn rechne_roh(r: &Regelwerk, b: &Bogen) -> Rechnung {
    let l = Lauf::neu(r, b);
    // Der tägliche Wurf hebt alles, nur nicht, wie viel Leben und Mana jemand hat (0.6.26).
    let ohne_wurf = b.abweichungen.iter().any(|a| a.id == TAEGLICH).then(|| {
        let mut ohne = b.clone();
        ohne.abweichungen.retain(|a| a.id != TAEGLICH);
        ohne
    });
    let ruhig = ohne_wurf.as_ref().map(|o| Lauf::neu(r, o));
    let mut werte = Vec::new();
    for g in r.liste("grundwert") {
        werte.push(l.schliesse_ab(g, &g.id, l.grundwert(&g.id, l.level, true), false));
    }
    werte.extend(r.liste("wert").filter(|e| e.id != "waffenangriff").filter_map(|e| l.wert(&e.id)).filter(|w| !w.teile.is_empty()));
    werte.extend(b.gegenstaende.iter().filter(|g| g.art == "waffe" || l.index.get(g.vorlage.as_str()).is_some_and(|e| e.liste == "waffe")).filter_map(|g| l.waffe(g)));
    for v in r.liste("vorrat") {
        let Some(w) = ruhig.as_ref().unwrap_or(&l).vorrat(v) else { continue };
        if let Some(p) = l.wert(&format!("regeneration_{}", v.id)).filter(|p| !p.teile.is_empty()) {
            let id = format!("schlaf:{}", v.id);
            let alt = l.uebernommen(&id);
            let anteil = |prozent: i64| ganz(w.zahl) * Bruch::neu(prozent, 100).unwrap_or_default();
            // Neue Boni auf den Schlaf kommen auf die alte Zahl obendrauf (0.6.22).
            let dazu = alt.map_or(0, |_| {
                let ohne = crate::altbogen::ohne_schlafboni(b, &p.id);
                p.zahl - Lauf::neu(r, &ohne).wert(&p.id).map_or(0, |x| x.zahl)
            });
            let genau = alt.map_or_else(|| anteil(p.zahl), |a| a.0 + anteil(dazu));
            let teile = match alt {
                Some((wert, quelle)) => {
                    let mut teile = vec![Teil { text: "übernommen".into(), quelle: quelle.into(), zahl: format!("= {}", dezimal(wert)) }];
                    if dazu != 0 {
                        teile.push(Teil { text: format!("{dazu:+} % von {}", w.zahl), quelle: p.name.clone(), zahl: dezimal(anteil(dazu)) });
                    }
                    teile
                }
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
    let mut merkmale: Vec<Merkmal> = merkmale.into_iter().map(|(name, quellen)| Merkmal { name: name.into(), quellen }).collect();
    // Ausgesuchte Boni eines Klassenpaars (0.6.12): Der erste steht im ersten
    // Feld des Eintrags, der zweite im zweiten.
    for (n, vorsatz) in [(0, "kombination1:"), (1, "kombination2:")] {
        for (level, id) in l.gewaehlte(vorsatz) {
            let Some(e) = l.index.get(id) else { continue };
            let text = e.felder.values().nth(n).cloned().unwrap_or_default();
            merkmale.push(Merkmal { name: format!("{}, Bonus {}: {text}", e.name, n + 1), quellen: vec![format!("Level {level}")] });
        }
    }
    let mut geuebt: Vec<Merkmal> = Vec::new();
    for a in l.wirkungen.iter().filter(|a| a.ab <= l.level && a.w.art == "hat") {
        let Some(e) = a.w.ziel.strip_prefix("geuebt:").and_then(|id| l.index.get(id)) else { continue };
        match geuebt.iter_mut().find(|m| m.name == e.name) {
            Some(m) => m.quellen.push(a.quelle.clone()),
            None => geuebt.push(Merkmal { name: e.name.clone(), quellen: vec![a.quelle.clone()] }),
        }
    }
    let (budgets, ohne_gruppe) = l.budgets();
    let frei = l.fremde_kuenste().1;
    let fremde = l.r.liste("kampfkunst").filter(|_| !frei.is_empty()).filter(|e| frei.iter().any(|nur| l.kunst_passt(nur, e))).map(|e| e.id.clone()).collect();
    Rechnung {
        level: l.level,
        schutz: l.schutz(),
        schutzwahlen: l.schutzwahl().into_iter().map(|(_, w, _)| w).collect(),
        geuebt,
        nachholbar: l.nachholbar(ohne_gruppe),
        formelfrage: l.formelfrage(),
        grenzen: l.grenzen(),
        gebracht: l.gebracht.iter().filter(|(.., ab)| *ab <= l.level).map(|(e, von, _)| (e.id.clone(), von.name.clone())).collect(),
        fremde,
        taeglich: l.taeglich(),
        werte,
        proben: r.liste("probe").map(|p| l.probe(p)).collect(),
        budgets,
        merkmale,
        wahlen: l.wahlen(l.level),
        startwuerfe: l.startwuerfe(),
        preise: l.preise(),
        eigene: l.eigene_werte(),
        formelfehler: b.formeln.iter().filter(|f| !f.ruht && !f.glieder.is_empty()).filter_map(|f| Some(Formelfehler { id: f.id.clone(), ziel: f.ziel.clone(), text: l.formelfehler(f)? })).collect(),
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
        Some(("deckel", "wahl:grundwert")) => true,
        Some(("taeglich", "grundwert")) => w.art == "plus" && wuerfelseiten(&w.je) == Some(r.liste("grundwert").count() as i64),
        Some(("deckel", id)) => matches!(liste(id), Some("grundwert" | "wert")),
        Some(("punkte", id)) => liste(id) == Some("probengruppe"),
        Some(("bonus", id)) => liste(id) == Some("vorrat"),
        // Der Schaden waffenloser Angriffe, etwa `waffenlos:1W6+0,3×MB+LVL` (0.6.22).
        Some(("waffenlos", was)) => crate::schaden::lies(was).is_some(),
        Some(("merkmal" | "wahl" | "doppelt", was)) => !was.trim().is_empty(),
        Some(("gibt" | "aktionsart", id)) => matches!(liste(id), Some("kampfkunst" | "kampftechnik" | "zauber" | "faehigkeit")),
        Some(("kosten", id)) => liste(id) == Some("vorrat"),
        _ => false,
    };
    if !gut {
        return Err(format!("Eine Wirkung hat kein gültiges Ziel („{}“).", w.ziel));
    }
    if (w.ziel.starts_with("merkmal:") || w.ziel.starts_with("gibt:") || w.ziel.starts_with("waffenlos:")) != (w.art == "hat") {
        return Err("„hat“ gehört zu einem Merkmal oder zu etwas, das jemand bekommt.".into());
    }
    if w.ziel.starts_with("kosten:") && w.art != "mal" {
        return Err("Kosten lassen sich nur malnehmen.".into());
    }
    if let Some(id) = w.ziel.strip_prefix("aktionsart:") {
        let gut = |a: &str| crate::kampf::AKTIONSARTEN.contains(&a);
        return if w.art == "statt" && gut(&w.je) { Ok(()) } else { Err(format!("Für „{id}“ fehlt die neue Aktionsart.")) };
    }
    if w.ziel == TAEGLICHES_ZIEL {
        return Ok(());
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

/// Dasselbe für eine Wirkung unter `bedingt` (0.6.21). Dort gibt es mehr Ziele.
pub fn pruefe_bedingt(r: &Regelwerk, w: &Wirkung) -> Result<(), String> {
    let liste = |id: &str| r.eintrag(id).map(|e| e.liste.as_str());
    let gut = match w.ziel.split_once(':') {
        Some(("bringt", id)) => w.art == "hat" && r.eintrag(id).is_some(),
        Some(("geuebt", id)) => w.art == "hat" && liste(id) == Some("waffe"),
        Some(("wurf", id)) => w.art == "plus" && liste(id) == Some("vorrat") && wuerfelseiten(&w.je).is_some(),
        Some(("kampf", "schild" | "bonusschaden")) => w.art == "plus" && (w.je.is_empty() || EIGENE.contains(&w.je.as_str()) || w.je.starts_with("anzahl:")),
        _ => return pruefe_wirkung(r, w),
    };
    if gut { Ok(()) } else { Err(format!("Eine Wirkung unter einer Bedingung passt nicht („{}“).", w.ziel)) }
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
