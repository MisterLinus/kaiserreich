//! Der Prüfknopf (0.6.2): Was an einem Charakterbogen passt nicht zu den
//! Regeln, was ist damit nicht erreichbar, was fehlt noch?
//!
//! Er ändert nichts und sperrt nichts. Abweichungen mit Grund sind gewollt
//! und stehen für sich.
//!
//! **Die vermuteten Stellen (seit 0.6.3 mehrere).** Die App probiert
//! Berichtigungen aus: Punkte in einer Probe weniger, eine Eigenschaft weg,
//! ein anderes Volk. Zuerst sucht sie die wenigsten, nach denen alles
//! aufgeht, höchstens [`HOECHSTENS_ZUGLEICH`]. Dann fragt sie zu jeder, was
//! an ihrer Stelle genauso gut ginge. Gibt es nichts anderes, gilt die Stelle
//! als sicher, sonst stehen die wahrscheinlichsten da, zuletzt Geändertes
//! zuerst. Was mit derselben Berichtigung verschwindet, ist ein Folgefehler.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::Serialize;

use crate::bogen::{Bogen, Uebernommen};
use crate::bruch::Bruch;
use crate::rechner::{Lauf, Rechnung, dezimal, rechne};
use crate::regelwerk::{Eintrag, Regelwerk};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Gruppe {
    /// Passt nicht zusammen.
    Fehler,
    /// So nach den Regeln nicht zu erreichen.
    Grenze,
    /// Noch nicht gewählt oder verteilt.
    Offen,
    /// Bewusst anders, mit Grund.
    Abweichung,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Befund {
    pub gruppe: Gruppe,
    pub text: String,
    /// Worum es geht, etwa `budget:wissen`, `probe:p1`, `wahl:skill`,
    /// `level:3`, `wurf:start:leben`, `wert:at`.
    pub stelle: String,
    /// Was dahintersteckt, das Wahrscheinlichste zuerst.
    pub vermutungen: Vec<Vermutung>,
    /// Die Stelle des Befunds, von dem dieser nur die Folge ist.
    pub folge_von: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vermutung {
    pub stelle: String,
    pub text: String,
    /// Nichts anderes erklärt es genauso gut.
    pub sicher: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Bericht {
    pub befunde: Vec<Befund>,
    /// Was die App nicht beurteilen kann.
    pub ungeprueft: Vec<String>,
}

/// Je Art, aus welcher Liste ihre Einträge stammen.
fn liste_zu(art: &str) -> Option<&'static str> {
    Some(match art {
        "volk" => "volk",
        "klasse" | "nebenklasse" => "klasse",
        "unterklasse" | "nebenunterklasse" => "unterklasse",
        "herkunft" => "herkunft",
        "eigenschaft" => "eigenschaft",
        "skill" => "skill",
        "geuebt" => "waffe",
        "kampfkunst" => "kampfkunst",
        "element" => "element",
        _ => return None,
    })
}

/// So heißt eine Art in einem Satz.
fn artname(art: &str, mehrere: bool) -> String {
    let (eins, viele) = match art {
        "volk" => ("Volk", "Völker"),
        "klasse" => ("Klasse", "Klassen"),
        "nebenklasse" => ("Nebenklasse", "Nebenklassen"),
        "unterklasse" => ("Unterklasse", "Unterklassen"),
        "nebenunterklasse" => ("Unterklasse der Nebenklasse", "Unterklassen der Nebenklasse"),
        "herkunft" => ("Herkunft", "Herkünfte"),
        "eigenschaft" => ("Eigenschaft", "Eigenschaften"),
        "skill" => ("Skill", "Skills"),
        "geuebt" => ("geübte Waffe", "geübte Waffen"),
        "kampfkunst" => ("Kampfkunst", "Kampfkünste"),
        "element" => ("eigenes Element", "eigene Elemente"),
        "buff" => ("eigener Buff", "eigene Buffs"),
        "kampfkunsttausch" => ("Tausch einer Kampfkunst", "Tausche von Kampfkünsten"),
        "skilltausch" => ("Tausch eines Skills", "Tausche von Skills"),
        "vorteil" => ("frei gewählter Vorteil", "frei gewählte Vorteile"),
        "grundwert" => ("frei gewählter Grundwert", "frei gewählte Grundwerte"),
        "grundwert_minus" => ("Abzug bei einem Grundwert", "Abzüge bei Grundwerten"),
        "kampfwert" => ("frei gewählter Kampfwert", "frei gewählte Kampfwerte"),
        "grundwertvorteil" => ("Vorteil auf einen Grundwert", "Vorteile auf Grundwerte"),
        "punkte" => ("Gruppe für zusätzliche Probenpunkte", "Gruppen für zusätzliche Probenpunkte"),
        _ => return art.replace('_', " "),
    };
    if mehrere { viele } else { eins }.into()
}

fn anzahl(n: i64, eins: &str, viele: &str) -> String {
    if n == 1 { format!("1 {eins}") } else { format!("{n} {viele}") }
}

struct Pruefer<'a> {
    r: &'a Regelwerk,
    b: &'a Bogen,
    l: Lauf<'a>,
    e: Rechnung,
    namen: BTreeMap<&'a str, &'a Eintrag>,
    aus: Vec<Befund>,
    /// Bis zu welchem Level der Stand aus einer alten Datei stammt (0.6.12).
    start: Option<u32>,
    /// Was beim Einlesen schon verteilt und gewählt war: Es zählt nicht als
    /// Fehler und nicht als offen. Je Kennung `(hat, ausgegeben)`.
    damals: BTreeMap<String, (i64, i64)>,
}

impl<'a> Pruefer<'a> {
    fn neu(r: &'a Regelwerk, b: &'a Bogen) -> Self {
        let start = crate::altbogen::startstand(b);
        let mut damals = BTreeMap::new();
        if let Some(s) = start {
            let mut frueher = b.clone();
            frueher.aufstiege.retain(|a| a.level <= s);
            let e = rechne(r, &frueher);
            damals.extend(e.budgets.iter().map(|x| (format!("budget:{}", x.id), (x.hat, x.ausgegeben))));
            damals.extend(e.wahlen.iter().map(|x| (format!("wahl:{}", x.id), (x.hat, x.ausgegeben))));
        }
        Self { r, b, l: Lauf::neu(r, b), e: rechne(r, b), namen: r.eintraege.iter().map(|e| (e.id.as_str(), e)).collect(), aus: Vec::new(), start, damals }
    }

    fn name(&self, id: &str) -> String {
        self.namen.get(id).map_or_else(|| id.to_string(), |e| e.name.clone())
    }

    fn melde(&mut self, gruppe: Gruppe, stelle: impl Into<String>, text: impl Into<String>) {
        self.aus.push(Befund { gruppe, text: text.into(), stelle: stelle.into(), vermutungen: Vec::new(), folge_von: String::new() });
    }

    /// Ein Vorrat, wie ihn die App rechnet, ohne die Zahl aus dem alten Bogen.
    fn ohne_altes(&self, id: &str) -> Option<i64> {
        let ohne = Bogen { uebernommen: Vec::new(), ..self.b.clone() };
        rechne(self.r, &ohne).wert(id).map(|w| w.zahl)
    }

    fn grenze(&self, id: &str) -> Option<i64> {
        self.l.zahl(id).map(Bruch::gerundet)
    }

    /// Wie viel beim Einlesen zu viel (über null) oder noch offen (unter null) war.
    fn schon(&self, stelle: &str) -> i64 {
        self.damals.get(stelle).map_or(0, |(hat, aus)| aus - hat)
    }

    fn budgets(&mut self) {
        for mut b in self.e.budgets.clone() {
            let stelle = format!("budget:{}", b.id);
            // Seit dem Einlesen zählt nur, was dazugekommen ist.
            if let Some((hat, aus)) = self.damals.get(&stelle) {
                b.hat -= hat;
                b.ausgegeben -= aus;
            }
            let wo = if b.id == "kaufpunkte" { "bei den Grundwerten".into() } else { format!("bei „{}“", b.name) };
            match b.ausgegeben - b.hat {
                0 => {}
                n if n > 0 => self.melde(Gruppe::Fehler, stelle, format!("{} zu viel ausgegeben {wo}: {} statt {}.", anzahl(n, "Punkt", "Punkte"), b.ausgegeben, b.hat)),
                n => self.melde(Gruppe::Offen, stelle, format!("Noch {} zu verteilen {wo}.", anzahl(-n, "Punkt", "Punkte"))),
            }
        }
    }

    fn punkte(&mut self) {
        for (zeilen, liste, art) in [(&self.b.grundwerte, "grundwert", "grundwert"), (&self.b.proben, "probe", "probe")] {
            for p in zeilen {
                let stelle = format!("{art}:{}", p.id);
                if self.namen.get(p.id.as_str()).is_none_or(|e| e.liste != liste) {
                    let text = if p.punkte == 0 { continue } else { format!("{} stehen bei „{}“. Das gibt es in den Regeln nicht, sie zählen nicht mit.", anzahl(p.punkte, "Punkt", "Punkte"), p.id) };
                    self.melde(Gruppe::Fehler, stelle, text);
                } else if p.punkte < 0 {
                    self.melde(Gruppe::Fehler, stelle, format!("„{}“ hat weniger als null Punkte.", self.name(&p.id)));
                } else if art == "probe" && self.grenze("probe_hoechstens").is_some_and(|h| p.punkte > h) {
                    let h = self.grenze("probe_hoechstens").unwrap_or_default();
                    self.melde(Gruppe::Grenze, stelle, format!("„{}“ hat {} Punkte verteilt bekommen, möglich sind höchstens {h}.", self.name(&p.id), p.punkte));
                } else if art == "grundwert" && p.punkte > 0 {
                    let wert = self.l.kaufstart(&p.id) + p.punkte;
                    if let Some(h) = self.l.kauf_hoechstens(&p.id).filter(|h| wert > *h && p.punkte > 0) {
                        self.melde(Gruppe::Grenze, stelle, format!("„{}“ ist bei der Erstellung auf {wert} gekauft, möglich ist höchstens {h}.", self.name(&p.id)));
                    }
                }
            }
        }
    }

    fn wahl(&mut self) {
        let mut gesehen = BTreeSet::new();
        let mut doppelte = 0;
        for w in self.b.wahl.iter().filter(|w| !w.vorlage.is_empty()) {
            let Some(liste) = liste_zu(&w.art) else { continue };
            if w.von_hand && self.namen.get(w.vorlage.as_str()).is_some_and(|e| e.liste == liste) {
                let grund = if w.text.trim().is_empty() { String::new() } else { format!(": {}", w.text.trim()) };
                let wie = if !w.besonderheit.is_empty() { "kommt aus einer Besonderheit" } else if w.art == "geuebt" { "zusätzlich als geübt eingetragen" } else { "von der Spielleitung gegeben" };
                self.melde(Gruppe::Abweichung, format!("wahl:{}:{}", w.art, w.vorlage), format!("„{}“ {wie}{grund}.", self.name(&w.vorlage)));
                continue;
            }
            let stelle = format!("wahl:{}:{}", w.art, w.vorlage);
            let name = self.namen.get(w.vorlage.as_str()).map_or_else(|| if w.name.is_empty() { w.vorlage.clone() } else { w.name.clone() }, |e| e.name.clone());
            match self.namen.get(w.vorlage.as_str()) {
                Some(e) if e.liste == liste => {
                    if !e.ist_waehlbar() {
                        self.melde(Gruppe::Grenze, stelle.clone(), format!("„{name}“ ist nicht wählbar."));
                    }
                }
                _ => self.melde(Gruppe::Fehler, stelle.clone(), format!("„{name}“ gibt es in den Regeln nicht als {}. Es wirkt deshalb nicht.", artname(&w.art, false))),
            }
            if !gesehen.insert((w.art.as_str(), w.vorlage.as_str())) {
                // Manches darf zweimal dastehen (0.6.11).
                doppelte += 1;
                let darf = self.namen.get(w.vorlage.as_str()).is_some_and(|e| self.l.darf_doppelt(e, &w.art)) && doppelte <= self.l.doppelt_erlaubt(&w.art).0;
                if !darf {
                    self.melde(Gruppe::Fehler, stelle, format!("„{name}“ steht doppelt da und zählt nur einmal."));
                }
            }
        }
        let von = |art: &str| -> Vec<&str> { self.b.wahl.iter().filter(|w| w.art == art).map(|w| w.vorlage.as_str()).collect::<BTreeSet<_>>().into_iter().collect() };
        let klasse_von = |u: &str| self.namen.get(u).and_then(|e| e.bezug.first().map(String::as_str));
        let mut neue: Vec<(Gruppe, String, String)> = Vec::new();
        for art in ["volk", "unterklasse", "herkunft", "klasse", "nebenklasse", "nebenunterklasse"] {
            let von_hand: Vec<&str> = self.b.wahl.iter().filter(|w| w.art == art && w.von_hand).map(|w| w.vorlage.as_str()).collect();
            let da: Vec<&str> = von(art).into_iter().filter(|v| !von_hand.contains(v)).collect();
            if da.len() > 1 {
                let namen: Vec<String> = da.iter().map(|v| format!("„{}“", self.name(v))).collect();
                neue.push((Gruppe::Fehler, format!("wahl:{art}"), format!("Es gibt {} {}: {}.", da.len(), artname(art, true), namen.join(", "))));
            } else if da.is_empty() && von_hand.is_empty() && matches!(art, "volk" | "unterklasse" | "herkunft") && self.r.liste(art).next().is_some() {
                neue.push((Gruppe::Offen, format!("wahl:{art}"), format!("{} fehlt noch.", artname(art, false))));
            }
        }
        for (klasse, unter) in [("klasse", "unterklasse"), ("nebenklasse", "nebenunterklasse")] {
            if let (Some(k), Some(u)) = (von(klasse).first().copied(), von(unter).first().copied()) {
                if klasse_von(u).is_some_and(|x| x != k) {
                    neue.push((Gruppe::Fehler, format!("wahl:{unter}"), format!("„{}“ gehört nicht zur Klasse „{}“.", self.name(u), self.name(k))));
                }
            }
        }
        let haupt = von("unterklasse").first().and_then(|u| klasse_von(u)).or(von("klasse").first().copied());
        let neben = von("nebenunterklasse").first().and_then(|u| klasse_von(u)).or(von("nebenklasse").first().copied());
        if let Some(n) = neben {
            // Aus der eigenen Klasse geht auch, nur nicht dieselbe Unterklasse (0.6.19).
            if haupt == Some(n) && von("unterklasse").first() == von("nebenunterklasse").first() {
                let was = von("unterklasse").first().copied().unwrap_or(n);
                neue.push((Gruppe::Fehler, "wahl:nebenunterklasse".into(), format!("„{}“ ist zugleich Klasse und Nebenklasse.", self.name(was))));
            }
            if let Some(ab) = crate::kampf::nebenklasse_ab(self.r).filter(|ab| self.e.level < *ab) {
                neue.push((Gruppe::Grenze, "wahl:nebenunterklasse".into(), format!("Eine Nebenklasse gibt es erst ab Level {ab}, der Charakter ist auf Level {}.", self.e.level)));
            }
        }
        self.auswahlgrenzen(&mut neue);
        self.kampfkuenste(&mut neue);
        neue.into_iter().for_each(|(g, s, t)| self.melde(g, s, t));
    }

    /// Wie viele aus welcher Gruppe, und was einander ausschließt.
    fn auswahlgrenzen(&self, neue: &mut Vec<(Gruppe, String, String)>) {
        let je = |art: &str, gruppe: &str| -> Vec<&Eintrag> {
            self.b.wahl.iter().filter(|w| w.art == art && !w.von_hand).filter_map(|w| self.namen.get(w.vorlage.as_str()).copied()).filter(|e| e.gruppe.to_lowercase() == gruppe).collect()
        };
        for g in self.l.grenzen().iter().filter(|g| g.hat > g.hoechstens) {
            let namen: Vec<String> = je(&g.art, &g.gruppe.to_lowercase()).iter().map(|e| format!("„{}“", e.name)).collect();
            neue.push((Gruppe::Fehler, format!("wahl:{}", g.art), format!("{} sind {}, höchstens {} sind erlaubt: {}.", g.name.trim_start_matches("Höchstens "), g.hat, g.hoechstens, namen.join(", "))));
        }
        for z in self.r.liste("zahl") {
            let Some(n) = self.grenze(&z.id) else { continue };
            if let Some([art, eine, andere]) = z.id.strip_prefix("unterschied_").and_then(|r| <[&str; 3]>::try_from(r.split('_').collect::<Vec<_>>()).ok()) {
                let (a, b) = (je(art, eine).len() as i64, je(art, andere).len() as i64);
                if (a - b).abs() > n {
                    let soll = if n == 0 { "Es müssen gleich viele sein.".into() } else { format!("Erlaubt ist ein Unterschied von {n}.") };
                    neue.push((Gruppe::Fehler, format!("wahl:{art}"), format!("{}: {a} {eine} und {b} {andere}. {soll}", z.name)));
                }
            }
        }
    }

    /// Kampfkünste aus fremder Hand, und was es erst später gibt.
    fn kampfkuenste(&self, neue: &mut Vec<(Gruppe, String, String)>) {
        // Was eine Wahl „nur aus …“ zulässt, ist in Ordnung (0.6.21).
        for e in self.l.fremde_kuenste().0 {
            let stelle = format!("wahl:kampfkunst:{}", e.id);
            if self.r.eintraege.iter().flat_map(|e| &e.wirkungen).any(|w| w.ziel.strip_prefix("gibt:") == Some(e.id.as_str())) {
                neue.push((Gruppe::Fehler, stelle, format!("„{}“ gibt die Klasse von selbst, wählen kann man sie nicht.", e.name)));
            } else {
                let wem: Vec<String> = e.bezug.iter().map(|x| format!("„{}“", self.name(x))).collect();
                neue.push((Gruppe::Fehler, stelle, format!("Die Kampfkunst „{}“ gehört zu {}.", e.name, wem.join(" oder "))));
            }
        }
        for z in self.r.liste("zahl") {
            let (Some(n), Some((art, gruppe))) = (self.grenze(&z.id), z.id.strip_prefix("fruehestens_").and_then(|r| r.split_once('_'))) else { continue };
            let alle: Vec<&crate::bogen::Wahl> = self.b.wahl.iter().filter(|w| w.art == art && !w.von_hand).collect();
            let spaeter = |id: &str| self.b.aufstiege.iter().any(|a| a.level > 0 && a.dazu.iter().any(|d| d == id));
            for w in &alle {
                let Some(e) = self.namen.get(w.vorlage.as_str()).filter(|e| e.gruppe.to_lowercase() == gruppe) else { continue };
                // Steht bei den anderen, wann sie dazukamen, war dieser der erste.
                let vorher = alle.iter().filter(|x| x.id != w.id && (spaeter(&w.id) || !spaeter(&x.id))).count() as i64;
                if vorher + 1 < n {
                    neue.push((Gruppe::Fehler, format!("wahl:{art}:{}", e.id), format!("„{}“ ist ein {}. Den gibt es frühestens als {n}. {}.", e.name, e.gruppe, artname(art, false))));
                }
            }
        }
    }

    /// Gewähltes und Angelegtes mit seinem Eintrag: Stelle, Eintrag, angelegt.
    fn benutzt(&self) -> Vec<(String, &'a Eintrag, bool)> {
        let eintrag = |v: &str| self.namen.get(v).copied();
        // Womit jemand geübt ist, trägt er deshalb noch nicht.
        let wahl = self.b.wahl.iter().filter(|w| w.art != "geuebt").filter_map(|w| Some((format!("wahl:{}:{}", w.art, w.vorlage), eintrag(&w.vorlage)?, false)));
        let dinge = self.b.gegenstaende.iter().filter(|g| g.angelegt).filter_map(|g| Some((format!("gegenstand:{}", g.id), eintrag(&g.vorlage)?, true)));
        wahl.chain(dinge).collect()
    }

    /// Voraussetzungen und Unverträgliches aus den Regeln.
    fn bedingungen(&mut self) {
        let benutzt = self.benutzt();
        let mut neue = Vec::new();
        let von_hand: BTreeSet<String> = self.b.wahl.iter().filter(|w| w.von_hand).map(|w| format!("wahl:{}:{}", w.art, w.vorlage)).collect();
        let entfallen: BTreeSet<&str> = self.b.wahl.iter().filter(|w| w.entfallen).map(|w| w.vorlage.as_str()).collect();
        for (stelle, e, _) in benutzt.iter().filter(|b| !von_hand.contains(&b.0) && !entfallen.contains(b.1.id.as_str())) {
            for x in &e.schliesst_aus {
                let liste = x.strip_prefix("liste:");
                for (dort, _, _) in benutzt.iter().filter(|b| !von_hand.contains(&b.0)).filter(|(_, y, angelegt)| liste.map_or(y.id == *x, |l| *angelegt && y.liste == l)) {
                    let anderer = benutzt.iter().find(|b| b.0 == *dort).map_or("", |b| b.1.name.as_str());
                    neue.push((Gruppe::Fehler, dort.clone(), format!("„{}“ verträgt sich nicht mit „{anderer}“.", e.name)));
                }
            }
            if e.braucht.is_empty() {
                continue;
            }
            let mut ohne = self.b.clone();
            ohne.wahl.retain(|w| w.vorlage != e.id);
            ohne.gegenstaende.retain(|g| g.vorlage != e.id);
            let r = rechne(self.r, &ohne);
            let erfuellt = |b: &String| {
                if let Some(m) = b.strip_prefix("merkmal:") {
                    r.merkmale.iter().any(|x| x.name == m)
                } else if let Some((feld, soll)) = b.strip_prefix("feld:").and_then(|f| f.split_once('=')) {
                    benutzt.iter().any(|(_, y, _)| y.felder.get(feld).is_some_and(|w| w == soll))
                } else if let Some((wert, soll)) = b.split_once(">=") {
                    r.wert(wert).map_or(0, |w| w.zahl) >= soll.trim().parse().unwrap_or(0)
                } else {
                    benutzt.iter().any(|(_, y, _)| y.id == *b)
                }
            };
            if !e.braucht.iter().any(erfuellt) {
                let braucht: Vec<String> = e.braucht.iter().map(|b| self.bedingung(b)).collect();
                // Hält die Nebenklasse denselben Wert fest wie der Eintrag, gilt er mit ihr nicht mehr (0.6.11).
                let neben = self.b.wahl.iter().filter(|w| w.art.starts_with("neben")).filter_map(|w| self.namen.get(w.vorlage.as_str())).find(|n| {
                    n.wirkungen.iter().any(|x| x.art == "fest" && x.ab_level_neben.is_some() && e.wirkungen.iter().any(|y| y.art == "fest" && y.ziel == x.ziel && y.wert == x.wert))
                });
                match neben {
                    Some(n) => neue.push((Gruppe::Abweichung, stelle.clone(), format!("„{}“ gilt mit der Nebenklasse „{}“ nicht mehr. Der Bogen bleibt, wie er ist.", e.name, n.name))),
                    None => neue.push((Gruppe::Grenze, stelle.clone(), format!("„{}“ braucht {}.", e.name, braucht.join(" oder ")))),
                }
            }
        }
        // Vorteile, die nur für manche Gruppen gedacht sind.
        for a in &self.b.aufstiege {
            let hat: i64 = self.l.wahlen(a.level).iter().filter(|w| w.id == "vorteil").map(|w| w.hat).sum();
            let (mut begrenzt, mut gruppen) = (0, BTreeSet::new());
            for w in benutzt.iter().flat_map(|(_, e, _)| &e.wirkungen).filter(|w| w.ziel == "wahl:vorteil" && !w.nur.is_empty() && w.ab_level <= a.level) {
                begrenzt += w.wert.gerundet();
                gruppen.extend(w.nur.iter().map(String::as_str));
            }
            if begrenzt == 0 {
                continue;
            }
            let ausserhalb: Vec<(u32, &str)> = self
                .b
                .aufstiege
                .iter()
                .filter(|x| x.level <= a.level)
                .flat_map(|x| x.gewaehlt.iter().filter_map(|g| Some((x.level, g.strip_prefix("vorteil:")?))))
                .filter(|(_, p)| self.namen.get(p).is_some_and(|e| !gruppen.contains(e.gruppe.as_str())))
                .collect();
            if ausserhalb.len() as i64 > hat - begrenzt {
                let (level, probe) = ausserhalb[ausserhalb.len() - 1];
                let erlaubt: Vec<String> = gruppen.iter().map(|g| format!("„{}“", self.name(g))).collect();
                neue.push((Gruppe::Fehler, format!("level:{level}"), format!("Der Vorteil auf „{}“ (Level {level}) geht nicht: {} davon {} nur für {} gedacht.", self.name(probe), begrenzt, if begrenzt == 1 { "ist" } else { "sind" }, erlaubt.join(" und "))));
                break;
            }
        }
        // Doppelten Vorteil gibt es nur auf Proben (0.6.4): Ein selbst gewählter
        // auf einen Wert, der schon im Vorteil ist, bringt nichts.
        for w in &self.e.werte {
            let summe: i64 = w.teile.iter().map(|t| if t.text == "Vorteil" { 1 } else if t.text == "Nachteil" { -1 } else { 0 }).sum();
            if let Some(t) = w.teile.iter().rev().find(|t| t.text == "Vorteil" && t.quelle.starts_with("gewählt")).filter(|_| summe > 1) {
                let stelle = t.quelle.strip_prefix("gewählt, Level ").map_or_else(|| format!("grundwert:{}", w.id), |l| format!("level:{l}"));
                neue.push((Gruppe::Fehler, stelle, format!("„{}“ steht doppelt im Vorteil. Das geht nur bei Proben, hier zählt er einfach.", w.name)));
            }
        }
        // Vor den Aufstiegen ist früher Schluss, auch mit Eigenschaften (0.6.4).
        let zu_viel: Vec<(&str, i64)> = self.r.liste("grundwert").filter_map(|g| Some((g.id.as_str(), self.e.preise.get(&g.id)?.verfaellt))).filter(|(_, n)| *n > 0).collect();
        for (id, n) in zu_viel {
            let gekauft = self.l.kaufstart(id) + self.e.preise[id].gekauft;
            if let Some(h) = self.l.kauf_hoechstens(id).filter(|h| gekauft <= *h) {
                neue.push((Gruppe::Fehler, format!("grundwert:{id}"), format!("„{}“ käme bei der Erstellung mit allem zusammen auf {}. Vor dem ersten Aufstieg sind höchstens {h} möglich, {}.", self.name(id), h + n, if n == 1 { "1 Punkt verfällt".into() } else { format!("{n} Punkte verfallen") })));
            }
        }
        // Ein gewählter Punkt, der am Höchstwert verfällt.
        for w in &self.e.werte {
            for t in w.teile.iter().filter(|t| t.text == "am Deckel") {
                if let Some(level) = t.quelle.strip_prefix("Level ") {
                    neue.push((Gruppe::Grenze, format!("level:{level}"), format!("Der auf Level {level} gewählte Punkt in „{}“ verfällt, der Wert steht schon am Höchstwert.", w.name)));
                }
            }
        }
        neue.into_iter().for_each(|(g, s, t)| self.melde(g, s, t));
    }

    /// Eine Voraussetzung, wie man sie liest.
    fn bedingung(&self, b: &str) -> String {
        if let Some(m) = b.strip_prefix("merkmal:") {
            format!("„{m}“")
        } else if let Some((feld, soll)) = b.strip_prefix("feld:").and_then(|f| f.split_once('=')) {
            format!("{feld} „{soll}“")
        } else if let Some((wert, soll)) = b.split_once(">=") {
            format!("mindestens {} {}", soll.trim(), self.name(wert))
        } else {
            format!("„{}“", self.name(b))
        }
    }

    /// Was jemand sich aussuchen durfte, je Level mitgezählt.
    fn wahlen(&mut self) {
        let mut zu_viel = BTreeSet::new();
        let ab = self.start.map_or(0, |s| s + 1);
        for level in ab..=self.e.level {
            for mut w in self.l.wahlen(level) {
                // Was beim Einlesen schon zu viel war, gehört zum übernommenen Stand.
                w.ausgegeben -= self.schon(&format!("wahl:{}", w.id)).max(0);
                // Skills und geübte Waffen tragen kein Level, sie zählen nur am Ende.
                if w.ausgegeben <= w.hat || (liste_zu(&w.id).is_some() || w.id == "buff") && level < self.e.level || !zu_viel.insert(w.id.clone()) {
                    continue;
                }
                let bis = if level < self.e.level { format!(" bis Level {level}") } else { String::new() };
                let gab = if w.hat == 0 { "vorgesehen ist keiner".into() } else { format!("erlaubt {}", if w.hat == 1 { "ist 1".into() } else { format!("sind {}", w.hat) }) };
                self.melde(Gruppe::Fehler, format!("wahl:{}", w.id), format!("{}{bis}, {gab}.", anzahl(w.ausgegeben, &artname(&w.id, false), &artname(&w.id, true))));
            }
        }
        for w in self.e.wahlen.clone() {
            // Tauschen darf man, muss man aber nicht.
            let offen = (w.hat - w.ausgegeben) - (-self.schon(&format!("wahl:{}", w.id))).max(0);
            if offen > 0 && !w.id.ends_with("tausch") {
                let n = offen;
                self.melde(Gruppe::Offen, format!("wahl:{}", w.id), format!("Noch zu wählen: {}.", anzahl(n, &artname(&w.id, false), &artname(&w.id, true))));
            }
        }
        // Den Bonus eines Klassenpaars gibt es nur einmal (0.6.12).
        let mut paare = BTreeSet::new();
        for (level, g) in self.b.aufstiege.iter().flat_map(|a| a.gewaehlt.iter().map(move |g| (a.level, g))).filter(|(_, g)| g.starts_with("kombination")) {
            if !paare.insert(g.as_str()) {
                let (welcher, paar) = g.split_once(':').unwrap_or((g, ""));
                let text = format!("Auf Level {level} steht Bonus {} von „{}“ ein zweites Mal.", welcher.trim_start_matches("kombination"), self.name(paar));
                self.aus.push(Befund { gruppe: Gruppe::Fehler, text, stelle: format!("level:{level}"), vermutungen: Vec::new(), folge_von: String::new() });
            }
        }
        // Gewähltes, das die Regeln gar nicht vorsehen, zeigt `wahlen` nicht.
        let bekannt: BTreeSet<String> = self.e.wahlen.iter().map(|w| w.id.clone()).collect();
        for a in &self.b.aufstiege {
            for g in &a.gewaehlt {
                let (was, welches) = g.split_once(':').unwrap_or((g, ""));
                let art = if was == "wahlpunkte" { "punkte" } else { was };
                if !matches!(was, "zuwachs" | "bonus" | "punkte" | "offen") && !bekannt.contains(art) {
                    self.melde(Gruppe::Fehler, format!("wahl:{art}"), format!("Auf Level {} steht {} („{}“), dafür gibt es keinen Anlass.", a.level, artname(art, false), self.name(welches)));
                }
                if self.namen.get(welches).is_none() {
                    self.melde(Gruppe::Fehler, format!("level:{}", a.level), format!("Auf Level {} ist etwas gewählt, das es in den Regeln nicht gibt („{welches}“).", a.level));
                }
            }
        }
    }

    fn aufstiege(&mut self) {
        let mut je: BTreeMap<u32, u32> = BTreeMap::new();
        self.b.aufstiege.iter().for_each(|a| *je.entry(a.level).or_default() += 1);
        let bis = je.keys().max().copied().unwrap_or(0);
        for l in 1..=bis {
            match je.get(&l).copied().unwrap_or(0) {
                0 if self.start.is_some_and(|s| l < s) => {}
                0 => self.melde(Gruppe::Fehler, format!("level:{l}"), format!("Level {l} fehlt, obwohl der Charakter auf Level {bis} ist.")),
                1 => {}
                n => self.melde(Gruppe::Fehler, format!("level:{l}"), format!("Level {l} steht {n}-mal da.")),
            }
        }
        let start = self.start;
        for a in self.b.aufstiege.iter().filter(|a| a.level > 0 && !(start == Some(a.level) && a.gewaehlt.is_empty())) {
            for (was, eins, viele) in [("zuwachs:", "Zuwachs", "Zuwächse"), ("punkte:", "Gruppe für Probenpunkte", "Gruppen für Probenpunkte")] {
                let n = a.gewaehlt.iter().filter(|g| g.starts_with(was)).count() as i64;
                // Wo es nichts auszusuchen gibt, fehlt auch nichts (0.6.12).
                let entfaellt = if was == "zuwachs:" { self.l.zuwachs_fest() } else { self.l.punkte_je(a.level) <= Bruch::NULL };
                if n == 0 && entfaellt {
                    continue;
                }
                if n == 0 {
                    self.melde(Gruppe::Offen, format!("level:{}", a.level), format!("Auf Level {} fehlt noch: {eins}.", a.level));
                } else if n > 1 {
                    self.melde(Gruppe::Fehler, format!("level:{}", a.level), format!("Auf Level {} sind {} gewählt, erlaubt ist eine Wahl.", a.level, anzahl(n, eins, viele)));
                }
            }
            let moeglich = self.r.liste("stufe").flat_map(|e| &e.wirkungen).any(|w| w.ab_level == a.level && w.ziel.starts_with("bonus:"));
            let n = a.gewaehlt.iter().filter(|g| g.starts_with("bonus:")).count();
            if moeglich && n == 0 {
                self.melde(Gruppe::Offen, format!("level:{}", a.level), format!("Auf Level {} fehlt noch der Sonderzuwachs.", a.level));
            } else if n > usize::from(moeglich) {
                let text = if moeglich { "ist der Sonderzuwachs mehrfach gewählt" } else { "steht ein Sonderzuwachs, den es dort nicht gibt" };
                self.melde(Gruppe::Fehler, format!("level:{}", a.level), format!("Auf Level {} {text}.", a.level));
            }
        }
    }

    fn wuerfe(&mut self) {
        let anfang = if self.start.is_some() { Vec::new() } else { self.e.startwuerfe.clone() };
        for w in anfang {
            let stelle = format!("wurf:{}", w.wofuer);
            match w.ergebnis {
                None => self.melde(Gruppe::Offen, stelle, format!("Der Anfangswurf für {} fehlt noch (1W{}).", w.name, w.seiten)),
                Some(n) if !(1..=w.seiten).contains(&n) => self.melde(Gruppe::Grenze, stelle, format!("Der Anfangswurf für {} ist {n}, mit 1W{} geht das nicht.", w.name, w.seiten)),
                _ => {}
            }
        }
        for n in self.e.nachholbar.clone() {
            if let Some(w) = n.wurf {
                self.melde(Gruppe::Offen, format!("level:{}", n.level), format!("Auf Level {} fehlt noch der Wurf für {} ({}W{}, {}).", n.level, w.name, w.anzahl, w.seiten, w.quelle));
            }
        }
        for w in self.e.schutzwahlen.clone().into_iter().filter(|w| w.gewaehlt.is_empty()) {
            self.melde(Gruppe::Offen, format!("schutz:{}", w.aus), format!("„{}“ ({}) ist noch nicht ausgesucht.", w.name, w.quelle));
        }
        let bonus = self.namen.get("wuerfel_bonus").copied();
        for a in &self.b.aufstiege {
            for g in &a.gewaehlt {
                if let (Some(v), Some(e)) = (g.strip_prefix("bonus:"), bonus) {
                    let seiten = Lauf::aus_tabelle(e, Bruch::neu(a.level.into(), 1).unwrap_or_default()).map_or(0, Bruch::gerundet);
                    let stelle = format!("wurf:{g}:{}", a.level);
                    match self.l.wurf(a.level, g) {
                        None => self.melde(Gruppe::Offen, stelle, format!("Der Wurf für den Sonderzuwachs auf Level {} fehlt noch (1W{seiten}).", a.level)),
                        Some(n) if !(1..=seiten).contains(&n) => self.melde(Gruppe::Grenze, stelle, format!("Der Wurf für {} auf Level {} ist {n}, mit 1W{seiten} geht das nicht.", self.name(v), a.level)),
                        _ => {}
                    }
                }
            }
            for w in &a.wuerfe {
                // Ein Wurf, den es bei jedem Aufstieg dazugibt (0.6.21).
                let je_level = self.l.levelwuerfe().find(|(x, ..)| x.w.ziel == w.wofuer && x.ab.max(1) <= a.level).map(|(x, vorrat, seiten)| (x.w.wert.gerundet(), vorrat, seiten));
                if let Some((n, vorrat, seiten)) = je_level {
                    if !(n..=n * seiten).contains(&w.ergebnis) {
                        self.melde(Gruppe::Grenze, format!("level:{}", a.level), format!("Der Wurf für {} auf Level {} ist {}, mit {n}W{seiten} geht das nicht.", self.name(vorrat), a.level, w.ergebnis));
                    }
                    continue;
                }
                if let Some(v) = w.wofuer.strip_prefix("zuwachs:") {
                    let soll = self.l.zuwachs(v, a.level).map(Bruch::gerundet);
                    if soll.is_some_and(|s| s != w.ergebnis) {
                        self.melde(Gruppe::Fehler, format!("level:{}", a.level), format!("Auf Level {} stehen {} {} mehr, nach den Regeln wären es {}.", a.level, w.ergebnis, self.name(v), soll.unwrap_or_default()));
                    }
                } else if !w.wofuer.starts_with("start:") && !a.gewaehlt.contains(&w.wofuer) || w.wofuer.starts_with("start:") && a.level > 0 {
                    self.melde(Gruppe::Fehler, format!("level:{}", a.level), format!("Auf Level {} steht ein Wurf, der zu keiner Wahl gehört.", a.level));
                }
            }
        }
    }

    /// Was aus einem alten Bogen nur als Ergebnis bekannt ist, gegen die Rechnung.
    fn uebernommenes(&mut self) {
        if self.b.uebernommen.is_empty() {
            return;
        }
        // Ein eingelesener Stand gilt, wie er ist: Verglichen wird erst wieder, wenn alle Level nachgetragen sind.
        if let Some(s) = self.start {
            let bis = if s == 0 { "auf Level 0".to_string() } else { format!("bis Level {s}") };
            self.melde(Gruppe::Abweichung, "start", format!("Der Stand {bis} ist aus dem alten Bogen übernommen und nicht einzeln geprüft. Geprüft wird, was danach dazukommt."));
            return;
        }
        let ohne = Bogen { uebernommen: Vec::new(), ..crate::altbogen::ohne_obendrauf(self.b) };
        let e = rechne(self.r, &ohne);
        for Uebernommen { ziel, zahl, .. } in &self.b.uebernommen {
            let (Some(steht), Some(w)) = (zahl, wert_von(&e, ziel)) else { continue };
            let (name, soll) = w;
            if steht.gerundet() != soll {
                let unterschied = steht.gerundet() - soll;
                let mehr = if unterschied > 0 { "mehr" } else { "weniger" };
                self.melde(Gruppe::Fehler, format!("wert:{ziel}"), format!("„{name}“ steht mit {} da, gerechnet sind es {soll}, also {} {mehr}.", dezimal(*steht), unterschied.abs()));
            }
        }
    }

    fn uebriges(&mut self) {
        // Was ein Begleiter, eine Form, ein Effekt oder eine Stufe ändert, hat seinen Namen als Grund (0.6.7).
        let b = self.b;
        let stufen = b.seiten.iter().flat_map(|s| &s.stufen).flat_map(|s| s.wirkung.iter().map(|a| (a, s.titel.as_str())));
        let begleiter = b.begleiter.iter().flat_map(|x| x.wirkung.iter().map(|a| (a, x.name.as_str())));
        for (a, woher) in b.abweichungen.iter().map(|a| (a, "")).chain(stufen).chain(begleiter) {
            let gibt_es = self.namen.get(a.ziel.as_str()).is_some_and(|e| matches!(e.liste.as_str(), "grundwert" | "wert" | "vorrat" | "probe"));
            let stelle = format!("wert:{}", a.ziel);
            // Was nur für eine Waffe gilt, gehört zu ihr im Inventar.
            let waffe = a.ziel.strip_prefix("waffe:").and_then(|id| self.b.gegenstaende.iter().find(|g| g.id == id));
            let name = waffe.map_or_else(|| self.name(&a.ziel), |g| format!("Attacke: {}", if g.name.is_empty() { self.name(&g.vorlage) } else { g.name.clone() }));
            if !gibt_es && waffe.is_none() {
                self.melde(Gruppe::Fehler, stelle, format!("Eine Abweichung trifft „{}“. Das gibt es in den Regeln nicht.", a.ziel));
                continue;
            }
            let was = match a.art.as_str() {
                "setzt" => format!("= {}", dezimal(a.wert)),
                "mal" => format!("× {}", dezimal(a.wert)),
                "vorteil" => "mit Vorteil".to_string(),
                "nachteil" => "mit Nachteil".to_string(),
                _ if a.wert < Bruch::NULL => dezimal(a.wert),
                _ => format!("+{}", dezimal(a.wert)),
            };
            let grund = if a.grund.trim().is_empty() { woher } else { &a.grund };
            if grund.trim().is_empty() {
                self.melde(Gruppe::Fehler, stelle, format!("„{name}“ {was} ohne Grund."));
            } else {
                let zusatz = if a.ruht { ", ruht gerade" } else if a.zeitweilig { ", zeitweilig" } else { "" };
                self.melde(Gruppe::Abweichung, stelle, format!("„{name}“ {was}: {}{zusatz}.", grund.trim().trim_end_matches('.')));
            }
        }
        // Eigene Formeln (0.6.11): jede wird genannt, und eine, die nicht rechnet, ist ein Fehler.
        for f in self.b.formeln.iter().filter(|f| !f.glieder.is_empty()) {
            let waffe = f.ziel.strip_prefix("waffe:").and_then(|id| self.b.gegenstaende.iter().find(|g| g.id == id));
            let name = match waffe {
                Some(g) => format!("Attacke: {}", if g.name.is_empty() { self.name(&g.vorlage) } else { g.name.clone() }),
                None if self.namen.contains_key(f.ziel.as_str()) => self.name(&f.ziel),
                None => if f.grund.trim().is_empty() { "ein eigener Wert".to_string() } else { f.grund.trim().to_string() },
            };
            let stelle = format!("wert:{}", f.ziel);
            if f.ruht {
                self.melde(Gruppe::Abweichung, stelle, format!("Eigene Formel für „{name}“, ruht gerade."));
            } else if let Some(warum) = self.l.formelfehler(f) {
                self.melde(Gruppe::Fehler, stelle, format!("Die eigene Formel für „{name}“ rechnet nicht und gilt deshalb nicht. {warum}"));
            } else {
                let grund = if f.grund.trim().is_empty() { String::new() } else { format!(": {}", f.grund.trim().trim_end_matches('.')) };
                self.melde(Gruppe::Abweichung, stelle, format!("„{name}“ rechnet nach einer eigenen Formel{grund}."));
            }
        }
        for g in &self.b.gegenstaende {
            if !g.vorlage.is_empty() && self.namen.get(g.vorlage.as_str()).is_none_or(|e| e.liste != g.art) && matches!(g.art.as_str(), "waffe" | "ruestung" | "schild") {
                let name = if g.name.is_empty() { &g.vorlage } else { &g.name };
                self.melde(Gruppe::Fehler, format!("gegenstand:{}", g.id), format!("„{name}“ gibt es in den Regeln nicht, die Ausrüstung zählt nicht mit."));
            }
        }
        // Was die Regeln seit der Wahl selbst dazurechnen, trug man früher von Hand ein (0.6.19).
        let mut doppelt = Vec::new();
        for a in self.l.wirkungen.iter().filter(|a| a.liste == "skill" && a.w.je == "level_seit" && a.w.art == "plus") {
            for x in self.b.abweichungen.iter().filter(|x| x.ziel == a.w.ziel && x.art == "plus" && x.wert > Bruch::NULL && !x.ruht && !x.zeitweilig) {
                doppelt.push((format!("wert:{}", x.ziel), format!("„{}“ rechnet die App jetzt selbst. Bei {} steht außerdem ein freier Eintrag („{}“). Meint er dasselbe, zählt es doppelt: Nimm ihn dann weg.", a.quelle, self.name(&x.ziel), x.grund)));
            }
        }
        doppelt.into_iter().for_each(|(s, t)| self.melde(Gruppe::Abweichung, s, t));
        for (art, viele) in [("ruestung", "Rüstungen"), ("schild", "Schilde")] {
            let n = self.b.gegenstaende.iter().filter(|g| g.angelegt && g.art == art).count();
            if n > 1 {
                self.melde(Gruppe::Fehler, format!("gegenstand:{art}"), format!("{n} {viele} sind zugleich angelegt."));
            }
        }
        for v in &self.b.vorraete {
            let (Some(da), Some(w)) = (v.aktuell, self.e.wert(&v.id).cloned()) else { continue };
            if da.gerundet() > w.zahl || da < Bruch::NULL {
                self.melde(Gruppe::Grenze, format!("wert:{}", v.id), format!("{} steht gerade auf {}, möglich sind 0 bis {}.", w.name, dezimal(da), w.zahl));
            }
        }
    }

    fn lauf(mut self) -> Vec<Befund> {
        if self.r.eintraege.is_empty() {
            return Vec::new();
        }
        self.budgets();
        self.punkte();
        self.wahl();
        self.wahlen();
        self.bedingungen();
        self.aufstiege();
        self.wuerfe();
        self.uebernommenes();
        self.uebriges();
        self.aus
    }
}

fn wert_von(e: &Rechnung, ziel: &str) -> Option<(String, i64)> {
    e.wert(ziel).map(|w| (w.name.clone(), w.zahl)).or_else(|| e.proben.iter().find(|p| p.id == ziel).map(|p| (p.name.clone(), p.punkte)))
}

// ---------- Vermuten ----------

/// So viele Fehler auf einmal entwirrt die App.
const HOECHSTENS_ZUGLEICH: usize = 5;
/// Wie viele Wege sie dabei nebeneinander verfolgt.
const WEGE: usize = 3;
/// So viele Vermutungen stehen höchstens bei einem Befund.
const HOECHSTENS_VERMUTUNGEN: usize = 3;

type Handgriff = Arc<dyn Fn(&mut Bogen) + Send + Sync>;

/// Eine einzelne Berichtigung zum Ausprobieren.
#[derive(Clone)]
struct Versuch {
    tu: Handgriff,
    stelle: String,
    text: String,
    /// Wann die Stelle zuletzt geändert wurde.
    am: i64,
    /// Je kleiner, desto eher, wenn sonst nichts entscheidet.
    rang: i64,
    /// Wie weit hergeholt sie ist.
    preis: i64,
}

impl Versuch {
    fn auf(&self, b: &Bogen) -> Bogen {
        let mut neu = b.clone();
        (self.tu)(&mut neu);
        neu
    }
}

fn schlimm(b: &Befund) -> bool {
    matches!(b.gruppe, Gruppe::Fehler | Gruppe::Grenze)
}

fn schwere(l: &[Befund]) -> i64 {
    l.iter().map(|x| if schlimm(x) { 10 } else if x.gruppe == Gruppe::Offen { 3 } else { 0 }).sum()
}

/// In dieser Folge baut man einen Bogen, in dieser sucht man auch den Fehler.
fn schritt(stelle: &str) -> u8 {
    match stelle.split(':').next().unwrap_or_default() {
        "wahl" => 0,
        "grundwert" => 1,
        "level" | "wurf" => 2,
        "probe" | "budget" => 3,
        "gegenstand" => 4,
        _ if stelle == "budget:kaufpunkte" => 1,
        _ => 5,
    }
}

fn setze_punkte(b: &mut Bogen, probe: bool, id: &str, punkte: i64) {
    let liste = if probe { &mut b.proben } else { &mut b.grundwerte };
    match liste.iter_mut().find(|z| z.id == id) {
        Some(z) => z.punkte = punkte,
        None => liste.push(crate::bogen::Punkte { id: id.into(), punkte, ..Default::default() }),
    }
}

fn versuche(p: &Pruefer) -> Vec<Versuch> {
    let b = p.b;
    let am = |ort: String| b.buch.get(&ort).map_or(0, |v| v.am);
    let mut aus: Vec<Versuch> = Vec::new();
    let mut dazu = |stelle: String, text: String, am: i64, rang: i64, preis: i64, tu: Handgriff| aus.push(Versuch { tu, stelle, text, am, rang, preis });
    let alt = |id: &str| b.uebernommen.iter().find(|u| u.ziel == id).and_then(|u| u.zahl).map(Bruch::gerundet);
    // Punkte einer Zeile so weit ändern, dass ihr Budget aufgeht.
    for z in &b.proben {
        let Some(e) = p.namen.get(z.id.as_str()).filter(|e| e.liste == "probe") else { continue };
        let Some(budget) = p.e.budgets.iter().find(|x| x.id == e.gruppe) else { continue };
        let hoechstens = p.grenze("probe_hoechstens").unwrap_or(99);
        let zuviel = budget.ausgegeben - budget.hat;
        let andere = budget.ausgegeben - p.l.kosten("kosten_probe", 0, z.punkte);
        let ziel = (0..=hoechstens).rev().find(|n| andere + p.l.kosten("kosten_probe", 0, *n) <= budget.hat).filter(|_| zuviel != 0);
        let steht = p.e.proben.iter().find(|x| x.id == z.id).map_or(0, |x| x.punkte);
        // Der alte Bogen weiß, wie viele es sein sollten.
        let soll = alt(&z.id).map(|n| z.punkte + n - steht).filter(|n| (0..=hoechstens).contains(n));
        let am_ende = Some(hoechstens).filter(|h| z.punkte > *h);
        for n in [ziel, soll, am_ende].into_iter().flatten().filter(|n| *n != z.punkte).collect::<BTreeSet<_>>() {
            let id = z.id.clone();
            // Mehr als erlaubt verrät sich selbst.
            let rang = if am_ende.is_some() { i64::MIN } else { -z.punkte };
            dazu(format!("probe:{}", z.id), format!("Bei „{}“ stehen {}, mit {n} ginge es auf.", e.name, anzahl(z.punkte, "Punkt", "Punkte")), am(format!("proben/={}", z.id)), rang, 1, Arc::new(move |b| setze_punkte(b, true, &id, n)));
        }
    }
    let kauf = p.e.budgets.iter().find(|x| x.id == "kaufpunkte");
    for g in p.r.liste("grundwert") {
        let gekauft: i64 = b.grundwerte.iter().filter(|z| z.id == g.id).map(|z| z.punkte).sum();
        let start = p.l.kaufstart(&g.id);
        let hoechstens = p.grenze("grundwert_kauf_hoechstens").map_or(99, |h| (h - start).max(0));
        let mut ziele = BTreeSet::new();
        if let Some(budget) = kauf.filter(|k| k.ausgegeben != k.hat || gekauft > hoechstens) {
            let andere = budget.ausgegeben - p.l.kosten("kosten_grundwert", start, start + gekauft);
            ziele.extend((0..=hoechstens).filter(|n| (budget.hat - 2..=budget.hat).contains(&(andere + p.l.kosten("kosten_grundwert", start, start + n)))));
        }
        if !b.uebernommen.is_empty() {
            ziele.extend((-3..=3).map(|n| gekauft + n).filter(|n| (0..=hoechstens).contains(n)));
        }
        for n in ziele.into_iter().filter(|n| *n != gekauft) {
            let id = g.id.clone();
            let rang = if gekauft > hoechstens { i64::MIN } else { (n - gekauft).abs() };
            dazu(format!("grundwert:{}", g.id), format!("Bei „{}“ sind {} gekauft, mit {n} ginge es auf.", g.name, anzahl(gekauft, "Punkt", "Punkte")), am(format!("grundwerte/={}", g.id)), rang, 1, Arc::new(move |b| setze_punkte(b, false, &id, n)));
        }
    }
    let level = p.e.level;
    for (i, w) in b.wahl.iter().enumerate() {
        let stelle = format!("wahl:{}:{}", w.art, w.vorlage);
        let wann = am(format!("wahl/={}", w.id));
        let einmalig = matches!(w.art.as_str(), "volk" | "unterklasse" | "herkunft" | "nebenunterklasse");
        // Ein anderes Volk, eine andere Klasse: Das ändert fast jede Zahl.
        if einmalig && (!b.uebernommen.is_empty() || p.aus.iter().filter(|x| schlimm(x)).count() > 1) && (w.art != "nebenunterklasse" || crate::kampf::nebenklasse_ab(p.r).is_some_and(|ab| ab <= level)) {
            for e in p.r.liste(liste_zu(&w.art).unwrap_or_default()).filter(|e| e.id != w.vorlage && !e.nicht_waehlbar) {
                let (id, neu) = (w.id.clone(), e.id.clone());
                let text = format!("Statt „{}“ passt „{}“ besser zu den Zahlen.", p.name(&w.vorlage), e.name);
                dazu(stelle.clone(), text, wann, 0, 2, Arc::new(move |b| b.wahl.iter_mut().filter(|w| w.id == id).for_each(|w| w.vorlage = neu.clone())));
            }
        }
        let doppelt = b.wahl[..i].iter().any(|x| x.art == w.art && x.vorlage == w.vorlage);
        let text = if doppelt { format!("„{}“ steht doppelt da.", p.name(&w.vorlage)) } else { format!("„{}“ gehört vermutlich nicht dazu.", p.name(&w.vorlage)) };
        let ab = w.clone();
        dazu(stelle, text, wann, -(i as i64), 1, Arc::new(move |b| if let Some(i) = b.wahl.iter().rposition(|w| *w == ab) { b.wahl.remove(i); }));
    }
    for g in b.gegenstaende.iter().filter(|g| g.angelegt) {
        let id = g.id.clone();
        let name = if g.name.is_empty() { p.name(&g.vorlage) } else { g.name.clone() };
        dazu(format!("gegenstand:{}", g.id), format!("„{name}“ kann so nicht angelegt sein."), am(format!("gegenstaende/={}", g.id)), 0, 1, Arc::new(move |b| b.gegenstaende.iter_mut().filter(|g| g.id == id).for_each(|g| g.angelegt = false)));
    }
    let gruppen: Vec<&Eintrag> = p.r.liste("probengruppe").collect();
    let vorraete: Vec<&Eintrag> = p.r.liste("vorrat").filter(|v| p.namen.contains_key(format!("{}_je_level", v.id).as_str())).collect();
    for a in &b.aufstiege {
        let wann = am(format!("aufstiege/={}", a.id));
        let (stelle, rang) = (format!("level:{}", a.level), -i64::from(a.level));
        for g in &a.gewaehlt {
            let (was, welches) = g.split_once(':').unwrap_or((g, ""));
            let tausche = |neu: Option<String>| -> Handgriff {
                let (id, alt) = (a.id.clone(), g.clone());
                Arc::new(move |b| {
                    for a in b.aufstiege.iter_mut().filter(|a| a.id == id) {
                        if let Some(i) = a.gewaehlt.iter().rposition(|g| *g == alt) {
                            match &neu {
                                Some(n) => a.gewaehlt[i] = n.clone(),
                                None => drop(a.gewaehlt.remove(i)),
                            }
                        }
                    }
                })
            };
            let wort = match was {
                "punkte" | "wahlpunkte" => "Punkte für",
                "zuwachs" => "Zuwachs für",
                "bonus" => "Sonderzuwachs für",
                "vorteil" | "grundwertvorteil" => "Vorteil auf",
                _ => "Punkt in",
            };
            dazu(stelle.clone(), format!("Auf Level {} ist „{wort} {}“ vermutlich zu viel.", a.level, p.name(welches)), wann, rang, 1, tausche(None));
            let andere = match was {
                "punkte" | "wahlpunkte" => &gruppen,
                // Leben oder Mana verrät nur ein übernommener Wert.
                "zuwachs" | "bonus" if !b.uebernommen.is_empty() => &vorraete,
                _ => continue,
            };
            for x in andere.iter().filter(|x| x.id != welches) {
                let was_denn = if was.contains("punkte") { "waren die Punkte vermutlich für" } else { "war der Zuwachs vermutlich" };
                dazu(stelle.clone(), format!("Auf Level {} {was_denn} „{}“ statt „{}“.", a.level, x.name, p.name(welches)), wann, rang, 1, tausche(Some(format!("{was}:{}", x.id))));
            }
        }
        for (i, w) in a.wuerfe.iter().enumerate() {
            let id = a.id.clone();
            let ort = if a.level == 0 { format!("wurf:{}", w.wofuer) } else { format!("wurf:{}:{}", w.wofuer, a.level) };
            let was = p.name(w.wofuer.rsplit(':').next().unwrap_or_default());
            // Was wäre gewürfelt worden, damit der alte Wert stimmt?
            let soll = w.wofuer.split_once(':').and_then(|(_, v)| Some(w.ergebnis + alt(v)? - p.ohne_altes(v)?));
            let noch = |n: i64| -> Handgriff {
                let id = id.clone();
                Arc::new(move |b| b.aufstiege.iter_mut().filter(|a| a.id == id).filter_map(|a| a.wuerfe.get_mut(i)).for_each(|w| w.ergebnis = n))
            };
            if let Some(n) = soll.filter(|n| *n > 0 && *n != w.ergebnis) {
                dazu(ort.clone(), format!("Der Wurf für {was} ist {}, mit {n} ginge es auf.", w.ergebnis), wann, rang, 1, noch(n));
            }
            dazu(ort, format!("Der Wurf für {was} stimmt vermutlich nicht."), wann, rang, 2, noch(1));
        }
    }
    for u in &b.uebernommen {
        let id = u.id.clone();
        // Nur, wenn nichts anderes mehr erklärt.
        dazu(format!("wert:{}", u.ziel), "Vermutlich ist nur die eingetragene Zahl falsch.".into(), -1, i64::MAX, 4, Arc::new(move |b| b.uebernommen.retain(|u| u.id != id)));
    }
    aus
}

/// Ein Weg aus den Fehlern: Berichtigungen und was danach noch übrig ist.
#[derive(Clone)]
struct Weg {
    bogen: Bogen,
    schritte: Vec<Versuch>,
    danach: Vec<Befund>,
    kosten: i64,
}

fn weiter(r: &Regelwerk, w: &Weg) -> Vec<Weg> {
    let mut p = Pruefer::neu(r, &w.bogen);
    p.aus = w.danach.clone();
    let gehe = |v: &Versuch| {
        let bogen = v.auf(&w.bogen);
        let danach = Pruefer::neu(r, &bogen).lauf();
        let schritte: Vec<Versuch> = w.schritte.iter().chain([v]).cloned().collect();
        Weg { kosten: schwere(&danach) + schritte.iter().map(|s| s.preis).sum::<i64>(), bogen, schritte, danach }
    };
    // Jeder Versuch rechnet den ganzen Bogen neu, deshalb auf mehreren Kernen,
    // aber in fester Folge: Das Ergebnis hängt nicht vom Rechner ab.
    let alle = versuche(&p);
    let kerne = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    let je = alle.len().div_ceil(kerne).max(1);
    std::thread::scope(|s| {
        let laeufe: Vec<_> = alle.chunks(je).map(|teil| s.spawn(|| teil.iter().map(gehe).collect::<Vec<Weg>>())).collect();
        laeufe.into_iter().flat_map(|l| l.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

/// Die wenigsten Berichtigungen, nach denen am wenigsten übrig bleibt.
fn entwirre(r: &Regelwerk, b: &Bogen, befunde: &[Befund]) -> Weg {
    let start = Weg { bogen: b.clone(), schritte: Vec::new(), danach: befunde.to_vec(), kosten: schwere(befunde) };
    let mut bester = start.clone();
    let mut offen = vec![start];
    for _ in 0..HOECHSTENS_ZUGLEICH {
        let mut neu: Vec<Weg> = offen.iter().flat_map(|w| weiter(r, w).into_iter().filter(|n| n.kosten <= w.kosten + 1).collect::<Vec<_>>()).collect();
        neu.sort_by_key(|w| {
            let v = w.schritte.last().expect("eben gegangen");
            (w.kosten, std::cmp::Reverse(v.am), v.rang)
        });
        // Dieselben Stellen in anderer Folge sind derselbe Weg.
        let mut gesehen = BTreeSet::new();
        neu.retain(|w| {
            let mut orte: Vec<&str> = w.schritte.iter().map(|s| s.stelle.as_str()).collect();
            orte.sort_unstable();
            gesehen.insert(orte.join(" "))
        });
        neu.truncate(WEGE);
        let Some(vorn) = neu.first() else { break };
        if vorn.kosten < bester.kosten {
            bester = vorn.clone();
        }
        if !bester.danach.iter().any(schlimm) {
            break;
        }
        offen = neu;
    }
    bester
}

/// Was nicht passt, ohne zu suchen, woran es liegt. Das geht schnell.
pub fn befunde(r: &Regelwerk, b: &Bogen) -> Vec<Befund> {
    let mut aus = Pruefer::neu(r, b).lauf();
    aus.sort_by_key(|x| (x.gruppe, schritt(&x.stelle)));
    aus
}

/// Prüft einen Bogen gegen die Regeln.
pub fn pruefe(r: &Regelwerk, b: &Bogen) -> Bericht {
    let mut befunde = befunde(r, b);
    if befunde.iter().any(schlimm) {
        vermute(r, b, &mut befunde);
    }
    Bericht { ungeprueft: ungeprueft(r, b), befunde }
}

fn vermute(r: &Regelwerk, b: &Bogen, befunde: &mut [Befund]) {
    let weg = entwirre(r, b, befunde);
    let orte = |l: &[Befund]| l.iter().filter(|x| schlimm(x)).map(|x| x.stelle.clone()).collect::<BTreeSet<String>>();
    let am_ende = orte(&weg.danach);
    for i in 0..weg.schritte.len() {
        // Alle anderen Berichtigungen, nur diese nicht: Was ginge hier noch?
        let schritte: Vec<Versuch> = weg.schritte.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, v)| v.clone()).collect();
        let bogen = schritte.iter().fold(b.clone(), |b, v| v.auf(&b));
        let danach = Pruefer::neu(r, &bogen).lauf();
        let loest: BTreeSet<String> = orte(&danach).difference(&am_ende).cloned().collect();
        let ohne = Weg { kosten: 0, bogen, schritte, danach };
        let mut andere: Vec<(Weg, Versuch)> = weiter(r, &ohne).into_iter().filter(|w| loest.is_disjoint(&orte(&w.danach))).filter_map(|w| w.schritte.last().cloned().map(|v| (w, v))).collect();
        andere.sort_by_key(|(w, v)| (w.kosten, std::cmp::Reverse(v.am), v.rang));
        let mut gesehen = BTreeSet::new();
        andere.retain(|(_, v)| gesehen.insert(v.stelle.clone()));
        let Some((erster, v)) = andere.first() else { continue };
        // Was zuletzt geändert wurde, steht vorn, beweist aber nichts.
        let allein = andere.get(1).is_none_or(|(w, x)| w.kosten > erster.kosten || v.rang == i64::MIN && x.rang > v.rang);
        let sicher = allein && v.am >= 0 && !erster.danach.iter().any(schlimm);
        // Viel schlechtere Erklärungen verwirren nur.
        let hoechstens = erster.kosten + 4;
        let zeigen = if sicher { 1 } else { HOECHSTENS_VERMUTUNGEN };
        let vermutungen: Vec<Vermutung> = andere.iter().filter(|(w, _)| w.kosten <= hoechstens).take(zeigen).enumerate().map(|(n, (_, v))| Vermutung { stelle: v.stelle.clone(), text: v.text.clone(), sicher: sicher && n == 0 }).collect();
        // Der Befund an der Stelle selbst führt, sonst der früheste im Aufbau.
        let betroffen: Vec<usize> = (0..befunde.len()).filter(|n| schlimm(&befunde[*n]) && loest.contains(&befunde[*n].stelle) && befunde[*n].vermutungen.is_empty() && befunde[*n].folge_von.is_empty()).collect();
        let Some(kopf) = betroffen.iter().copied().min_by_key(|n| (befunde[*n].stelle != vermutungen[0].stelle, schritt(&befunde[*n].stelle), *n)) else { continue };
        let stelle = befunde[kopf].stelle.clone();
        for n in betroffen {
            if n != kopf && befunde[n].stelle != stelle {
                befunde[n].folge_von.clone_from(&stelle);
            }
            befunde[n].vermutungen.clone_from(&vermutungen);
        }
    }
    let alle = versuche(&Pruefer::neu(r, b));
    for x in befunde.iter_mut().filter(|x| schlimm(x) && !x.vermutungen.iter().any(|v| v.sicher)) {
        nenne_genanntes(r, x, &alle);
    }
    // Hilft nichts, dann wenigstens, was dort zuletzt geändert wurde.
    for x in befunde.iter_mut().filter(|x| schlimm(x) && x.vermutungen.is_empty()) {
        let dort: BTreeMap<&str, i64> = alle.iter().filter(|v| v.am > 0 && v.stelle.starts_with(&format!("{}:", x.stelle))).map(|v| (v.stelle.as_str(), v.am)).collect();
        let Some(am) = dort.values().max().copied() else { continue };
        let neueste: Vec<&str> = dort.iter().filter(|(_, a)| **a == am).map(|(s, _)| *s).collect();
        if let [s] = neueste[..] {
            let name = r.eintrag(s.rsplit(':').next().unwrap_or_default()).map_or_else(String::new, |e| e.name.clone());
            x.vermutungen = vec![Vermutung { stelle: s.into(), text: format!("Dort wurde zuletzt „{name}“ geändert."), sicher: false }];
        }
    }
}

/// Zeigt der Befund selbst schon auf eine Wahl, gehört die zu den Vermutungen,
/// auch wenn eine andere Berichtigung mehr auf einmal erklärt.
fn nenne_genanntes(r: &Regelwerk, x: &mut Befund, alle: &[Versuch]) {
    if !x.stelle.starts_with("wahl:") || x.vermutungen.iter().any(|v| v.stelle == x.stelle) {
        return;
    }
    let name = |stelle: &str| r.eintrag(stelle.rsplit(':').next().unwrap_or_default()).map(|e| format!("„{}“", e.name));
    let gemeint = |stelle: &str| stelle == x.stelle || stelle.starts_with(&format!("{}:", x.stelle)) && name(stelle).is_some_and(|n| x.text.contains(&n));
    if x.vermutungen.iter().any(|v| gemeint(&v.stelle)) {
        return;
    }
    let mut dort: Vec<&Versuch> = alle.iter().filter(|v| v.preis == 1 && gemeint(&v.stelle)).collect();
    dort.sort_by_key(|v| (std::cmp::Reverse(v.am), v.rang));
    // Meint der Befund eine ganze Art, führen die anderen Vermutungen in die Irre.
    if dort.iter().any(|v| v.stelle != x.stelle) {
        x.vermutungen.clear();
    }
    dort.truncate(HOECHSTENS_VERMUTUNGEN.saturating_sub(x.vermutungen.len()).max(1));
    x.vermutungen.extend(dort.into_iter().map(|v| Vermutung { stelle: v.stelle.clone(), text: v.text.clone(), sicher: false }));
}

/// Was in den Regeln nur als Satz steht, kann die App nicht nachrechnen.
fn ungeprueft(r: &Regelwerk, b: &Bogen) -> Vec<String> {
    let mut aus = Vec::new();
    let eigene = b.wahl.iter().filter(|w| w.vorlage.is_empty()).count() + b.gegenstaende.iter().filter(|g| g.vorlage.is_empty()).count() + b.faehigkeiten.iter().filter(|f| f.vorlage.is_empty()).count();
    if eigene > 0 {
        aus.push(format!("{}: Dafür gibt es keine Regel.", anzahl(eigene as i64, "eigener Eintrag", "eigene Einträge")));
    }
    let vorlagen = b.wahl.iter().map(|w| &w.vorlage).chain(b.gegenstaende.iter().map(|g| &g.vorlage)).collect::<BTreeSet<_>>();
    for e in vorlagen.into_iter().filter_map(|v| r.eintrag(v)).filter(|e| !e.offen.is_empty()) {
        aus.push(format!("„{}“: {}", e.name, e.offen.join(" ")));
    }
    aus.push("Bedingungen, die in den Regeln nur als Satz stehen, etwa wer eine schwere Rüstung tragen darf.".into());
    aus
}

#[cfg(test)]
#[path = "bogenpruefung_tests.rs"]
mod tests;
