//! Was ein Charakter im Kampf tun kann, und was ein Aufstieg bringt (0.6.3).
//!
//! Die App zeigt und lässt abhaken. Runden, Schaden und Wirkung zählt sie
//! nicht: Das bleibt am Tisch. Alles hier kommt aus dem Bogen und den Regeln,
//! gespeichert wird nur, was verbraucht ist (`verbraucht`, `vorraete`).

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::bogen::{Aufstieg, Begrenzung, Bogen, Faehigkeit, Kosten, Wurf};
use crate::bruch::Bruch;
use crate::rechner::{Lauf, OHNE_WAFFE, Levelwurf, Rechnung, rechne};
use crate::regelwerk::{Eintrag, Regelwerk};

/// In dieser Folge stehen die Blöcke.
pub const AKTIONSARTEN: [&str; 4] = ["haupt", "neben", "schnell", "reaktiv"];
/// Die Zeilen in `vorraete`, die nur der Kampf kennt.
pub const SCHILD: &str = "kampf:schild";
pub const ZAEHLER: &str = "kampf:zaehler";
/// Der Vorrat, aus dem Zauber gewöhnlich zahlen.
const MANA: &str = "mana";
/// Eine Begrenzung, die keine ist: „beliebig oft“ ist damit eine Angabe.
pub const BELIEBIG: &str = "beliebig";

/// Eine Begrenzung und wie viel davon weg ist.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Grenze {
    /// Wie im Bogen: `<Aktion>@<je>`.
    pub id: String,
    pub je: String,
    pub anzahl: u32,
    pub benutzt: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Preis {
    pub vorrat: String,
    pub name: String,
    pub menge: i64,
    /// Ohne die Wirkung der Regeln, wenn das etwas anderes ist.
    pub sonst: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Aktion {
    pub id: String,
    /// `kampfkunst`, `waffe`, `technik`, `zauber`, `gegenstand`, `standard`,
    /// `buff`, `eigen` oder `waffenlos` (0.6.22).
    pub art: String,
    pub name: String,
    pub text: String,
    /// Woher sie kommt, etwa die Klasse oder die Waffe.
    pub quelle: String,
    pub aktionsarten: Vec<String>,
    pub grenzen: Vec<Grenze>,
    pub kosten: Vec<Preis>,
    pub element: String,
    /// Das Element wird beim Wirken gewählt (0.6.7). `element` ist dann, was
    /// zuletzt gewählt wurde, oder leer.
    pub element_frei: bool,
    /// Schaden, Reichweite und was sonst dabeisteht.
    pub felder: BTreeMap<String, String>,
    /// Der Kampfwert einer Waffe oder eines waffenlosen Angriffs.
    pub angriff: Option<i64>,
    /// Zu welchem Wert er gehört, `waffe:<Zeile>` oder die Attacke ohne Waffe (0.6.22).
    pub angriff_aus: String,
    /// Der Schaden, wie er eingetragen ist, wenn unter `felder` die fertige Zahl steht (0.6.22).
    pub schadensformel: String,
    /// Der Reiter im Kampf, wenn ihn jemand festgelegt hat (0.6.22).
    pub gruppe: String,
    /// Die Waffe oder der Schild, zu dem es gehört: bei beiden die eigene
    /// Kennung, bei einer Technik die ihres Gegenstands (0.6.6).
    pub zu: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stand {
    pub id: String,
    pub name: String,
    pub hoechstens: i64,
    pub aktuell: i64,
    /// Aus welchem Vorrat er sich füllt, wenn er das nicht von selbst tut (0.6.21).
    pub fuellt_aus: String,
    /// Was Schlaf zurückbringt.
    pub schlaf: i64,
    /// Der Vorrat einer Form: So viel hat er nach dem Schlaf, auch wenn sie
    /// gerade nicht gilt (0.6.22). Sonst 0.
    pub voll: i64,
}

/// Ein Wert, von dem der Zähler abgeht.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Abwehr {
    pub id: String,
    pub name: String,
    pub sonst: i64,
    pub jetzt: i64,
}

/// Was Skills und anderes im Kampf dazugeben (0.6.21).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zugabe {
    /// `schild` oder `bonusschaden`.
    pub was: String,
    pub zahl: i64,
    pub quelle: String,
}

/// Was ein Begleiter kann, der gerade dabei ist (0.6.7).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Begleitung {
    pub id: String,
    pub name: String,
    pub aktionen: Vec<Aktion>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Kampf {
    pub aktionen: Vec<Aktion>,
    pub begleitung: Vec<Begleitung>,
    pub staende: Vec<Stand>,
    pub schild: i64,
    pub zaehler: i64,
    /// Wie die Regeln den Zähler nennen. Leer heißt: Es gibt keinen.
    pub zaehlername: String,
    pub abwehr: Vec<Abwehr>,
    /// Attacke je Waffe der Regeln: als Geübter, und so, wie es gerade ist (0.6.4).
    pub angriffe: BTreeMap<String, (i64, i64)>,
    /// Je Schild der Regeln der Wert, den er umstellt; unter "" der ohne Schild.
    pub schilde: BTreeMap<String, crate::rechner::Rechenwert>,
    /// Was zu Beginn eines Kampfes dazukommt, sobald es jemand anklickt (0.6.21).
    pub beginn: Vec<Zugabe>,
    /// Was die App nur nennt und nirgends einrechnet (0.6.21).
    pub hinweise: Vec<Zugabe>,
}

/// Trifft etwas aus den Regeln mit der Attacke ohne Waffe, sagt es ihr Text,
/// auch wenn sie dabei verringert ist (0.6.22).
fn ohne_waffe(text: &str) -> Option<i64> {
    let t = text.to_lowercase();
    let nach = &t[t.find("mit der attacke ohne waffe")?..];
    let satz = nach.split('.').next().unwrap_or(nach);
    let um = |wort: &str| satz.split(" um ").skip(1).find_map(|x| { let (n, rest) = x.split_once(' ')?; rest.starts_with(wort).then(|| n.parse::<i64>().ok())? });
    Some(um("erhöht").unwrap_or(0) - um("verringert").unwrap_or(0))
}

fn felder(regel: &BTreeMap<String, String>, eigene: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut aus = regel.clone();
    aus.extend(eigene.iter().filter(|(_, w)| !w.trim().is_empty()).map(|(k, w)| (k.clone(), w.clone())));
    aus
}

struct Sammler<'a> {
    b: &'a Bogen,
    l: Lauf<'a>,
    e: &'a Rechnung,
    gewaehlt: BTreeSet<&'a str>,
    aus: Vec<Aktion>,
}

impl<'a> Sammler<'a> {
    fn eintrag(&self, id: &str) -> Option<&'a Eintrag> {
        self.l.index.get(id).copied()
    }

    /// Nimmt eine Aktion auf, mit Grenzen und Kosten. Dieselbe nur einmal.
    fn nimm(&mut self, mut a: Aktion, begrenzungen: &[Begrenzung], kosten: &[Kosten]) {
        if self.aus.iter().any(|x| x.id == a.id) {
            return;
        }
        a.grenzen = begrenzungen
            .iter()
            .filter(|g| g.je != BELIEBIG && g.anzahl > 0)
            .map(|g| {
                let id = format!("{}@{}", a.id, g.je);
                let benutzt = self.b.verbraucht.iter().find(|v| v.id == id).map_or(0, |v| v.anzahl);
                Grenze { je: g.je.clone(), anzahl: g.anzahl, benutzt, id }
            })
            .collect();
        a.kosten = kosten.iter().map(|k| self.preis(k, &a.element)).collect();
        // Stehen Level oder Grundwerte im Schaden, zeigt er die fertige Zahl (0.6.22).
        if let Some(fertig) = a.felder.get("Schaden").and_then(|t| self.l.schaden(t)) {
            a.schadensformel = a.felder.insert("Schaden".into(), fertig).unwrap_or_default();
        }
        self.aus.push(a);
    }

    fn preis(&self, k: &Kosten, element: &str) -> Preis {
        let ziel = format!("kosten:{}", k.vorrat);
        // Ein Unterelement zählt zu dem Element, unter dem es steht, nicht umgekehrt (0.6.4).
        let oben = self.eintrag(element).filter(|e| e.liste == "element").map(|e| e.bezug.as_slice()).unwrap_or_default();
        let dazu: Vec<&str> = std::iter::once(element).chain(oben.iter().map(String::as_str)).collect();
        let gleich = |w: &crate::bogen::Wahl| {
            let gemeint = |x: &str| !x.is_empty() && dazu.iter().any(|d| d.to_lowercase() == x.to_lowercase());
            gemeint(&w.vorlage) || gemeint(&w.name) || self.eintrag(&w.vorlage).is_some_and(|e| gemeint(&e.name))
        };
        let mut eigene = self.b.wahl.iter().filter(|w| w.art == "element").peekable();
        // Ohne eigenes Element oder ohne Element am Zauber lässt sich nichts sagen.
        let stimmt = |wenn: &str, hat: bool, eigenes: bool| match wenn {
            "" => true,
            "eigenes_element" => hat && eigenes,
            "anderes_element" => hat && !eigenes,
            _ => false,
        };
        let hat = eigene.peek().is_some() && !element.is_empty();
        let eigenes = eigene.any(gleich);
        let menge = self.l.wirkungen.iter().filter(|a| a.ab <= self.l.level && a.w.ziel == ziel && a.w.art == "mal" && stimmt(&a.w.wenn, hat, eigenes)).fold(k.menge, |m, a| m * a.w.wert);
        // In einer Form kann Mana weniger kosten, ihr eigener Vorrat nicht (0.6.22).
        let menge = if k.vorrat == MANA { self.l.formen().filter_map(|f| f.kosten_mal).fold(menge, |m, mal| m * mal) } else { menge };
        let sonst = k.menge.gerundet();
        Preis { vorrat: k.vorrat.clone(), name: self.l.name(&k.vorrat), menge: menge.gerundet(), sonst: Some(sonst).filter(|s| *s != menge.gerundet()) }
    }

    /// Macht aus einer Aktion einen waffenlosen Angriff.
    fn waffenlos(&self, a: &mut Aktion, dazu: i64) {
        a.angriff = self.e.wert(OHNE_WAFFE).map(|w| w.zahl + dazu);
        a.angriff_aus = OHNE_WAFFE.into();
    }

    /// Die Aktionsarten eines Eintrags, nachdem Volk und Klasse mitgeredet haben.
    fn arten(&self, e: &Eintrag) -> Vec<String> {
        let ziel = format!("aktionsart:{}", e.id);
        let mut arten = e.aktionsarten.clone();
        for a in self.l.wirkungen.iter().filter(|a| a.ab <= self.l.level && a.w.ziel == ziel && a.w.art == "statt") {
            arten.iter_mut().filter(|x| **x == a.w.statt).for_each(|x| *x = a.w.je.clone());
        }
        arten
    }

    fn aus_regeln(&mut self, e: &'a Eintrag, art: &str, quelle: String) {
        self.aus_regeln_zu(e, art, quelle, "");
    }

    fn aus_regeln_zu(&mut self, e: &'a Eintrag, art: &str, quelle: String, zu: &str) {
        let mut begrenzungen = e.begrenzungen.clone();
        if begrenzungen.is_empty() && e.liste == "kampfkunst" {
            if let Some(n) = self.l.zahl("kampfkunst_je_kampf") {
                begrenzungen.push(Begrenzung { je: "kampf".into(), anzahl: u32::try_from(n.gerundet()).unwrap_or(0), ..Default::default() });
            }
        }
        // Doppelt gewählt geht es doppelt so oft (0.6.11).
        let mal = self.b.wahl.iter().filter(|w| w.art == art && w.vorlage == e.id && !w.entfallen).count().max(1) as u32;
        begrenzungen.iter_mut().for_each(|g| g.anzahl = g.anzahl.saturating_mul(mal));
        let mut a = Aktion { id: e.id.clone(), art: art.into(), name: e.name.clone(), text: e.text.clone(), quelle, aktionsarten: self.arten(e), element: e.element.clone(), felder: e.felder.clone(), zu: zu.into(), ..Default::default() };
        if let Some(dazu) = ohne_waffe(&e.text) {
            self.waffenlos(&mut a, dazu);
            // Macht er denselben Schaden wie ein Faustschlag, gilt der der Klasse.
            let faust = self.l.faustschlag();
            if !faust.is_empty() && !a.felder.contains_key("Schaden") && e.text.starts_with(&format!("{faust} Schaden")) {
                a.felder.insert("Schaden".into(), self.l.waffenlos());
            }
        }
        self.nimm(a, &begrenzungen, &e.kosten);
    }

    /// Eine Fähigkeit vom Bogen. Mit Vorlage gilt, was in den Regeln steht.
    fn eigene(&mut self, f: &'a Faehigkeit, quelle: &str) {
        let regel = self.eintrag(&f.vorlage);
        let art = match f.art.as_str() {
            a @ ("kampfkunst" | "zauber" | "buff" | "waffenlos") => a,
            _ => "eigen",
        };
        let nimm = |eigen: &str, regel: Option<&String>| if eigen.is_empty() { regel.cloned().unwrap_or_default() } else { eigen.to_string() };
        let leer = BTreeMap::new();
        let element = nimm(&f.element, regel.map(|e| &e.element));
        let ist_frei = |id: &str| self.eintrag(id).is_some_and(|e| e.liste == "element" && e.felder.contains_key(crate::regelwerk::BEIM_WIRKEN));
        let element_frei = ist_frei(&element);
        let gewirkt = Some(&f.gewirkt).filter(|g| self.eintrag(g).is_some_and(|e| e.liste == "element") && !ist_frei(g));
        let mut a = Aktion {
            gruppe: f.gruppe.clone(),
            id: f.id.clone(),
            art: art.into(),
            name: nimm(&f.name, regel.map(|e| &e.name)),
            text: nimm(&f.text, regel.map(|e| &e.text)),
            quelle: quelle.into(),
            aktionsarten: if f.aktionsarten.is_empty() { regel.map(|e| self.arten(e)).unwrap_or_default() } else { f.aktionsarten.clone() },
            element: if element_frei { gewirkt.cloned().unwrap_or_default() } else { element },
            element_frei,
            felder: felder(regel.map_or(&leer, |e| &e.felder), &f.felder),
            ..Default::default()
        };
        if art == "waffenlos" {
            self.waffenlos(&mut a, 0);
            let teile: Vec<String> = f.schadensteile.iter().filter(|s| !s.hoehe.trim().is_empty()).map(|s| format!("{} {}", s.hoehe.trim(), s.art.trim()).trim().to_string()).collect();
            let roh = if teile.is_empty() { vec![self.l.waffenlos()] } else { teile };
            let fertig: Vec<String> = roh.iter().map(|t| self.l.schaden(t).unwrap_or_else(|| t.clone())).collect();
            if fertig != roh {
                a.schadensformel = roh.join(" und ");
            }
            a.felder.insert("Schaden".into(), fertig.join(" und "));
        }
        let begrenzungen = if f.begrenzungen.is_empty() { regel.map(|e| e.begrenzungen.as_slice()).unwrap_or_default() } else { &f.begrenzungen };
        let kosten = if f.kosten.is_empty() { regel.map(|e| e.kosten.as_slice()).unwrap_or_default() } else { &f.kosten };
        self.nimm(a, begrenzungen, kosten);
    }

    fn sammle(&mut self) {
        let b = self.b;
        // Angelegte Waffen, jede für sich, und die Technik dazu.
        let angelegt: Vec<_> = b.gegenstaende.iter().filter(|g| g.angelegt).collect();
        for g in angelegt.iter().filter(|g| g.art == "waffe") {
            let e = self.eintrag(&g.vorlage);
            let arten = [&g.aktionsarten, e.map_or(&g.aktionsarten, |e| &e.aktionsarten)].into_iter().find(|a| !a.is_empty()).cloned().unwrap_or_else(|| vec!["haupt".into()]);
            let leer = BTreeMap::new();
            let a = Aktion {
                id: g.id.clone(),
                art: "waffe".into(),
                name: if g.name.is_empty() { self.l.name(&g.vorlage) } else { g.name.clone() },
                text: if g.text.is_empty() { e.map(|e| e.text.clone()).unwrap_or_default() } else { g.text.clone() },
                quelle: e.filter(|e| !g.name.is_empty() && g.name != e.name).map(|e| e.name.clone()).unwrap_or_default(),
                aktionsarten: arten,
                felder: felder(e.map_or(&leer, |e| &e.felder), &g.felder),
                angriff: self.e.wert(&format!("waffe:{}", g.id)).map(|w| w.zahl),
                angriff_aus: format!("waffe:{}", g.id),
                zu: g.id.clone(),
                ..Default::default()
            };
            self.nimm(a, &[], &[]);
        }
        let erstes = |t: &str| t.split_whitespace().next().unwrap_or_default().to_lowercase();
        let gattungen: Vec<(String, &str)> = angelegt.iter().filter(|g| g.art == "waffe").filter_map(|g| Some((erstes(&self.eintrag(&g.vorlage)?.gruppe), g.id.as_str()))).filter(|(g, _)| !g.is_empty()).collect();
        for t in self.l.r.liste("kampftechnik") {
            if let Some(g) = angelegt.iter().find(|g| t.bezug.iter().any(|x| *x == g.vorlage)) {
                let quelle = if g.name.is_empty() { self.l.name(&g.vorlage) } else { g.name.clone() };
                self.aus_regeln_zu(t, "technik", quelle, &g.id);
            } else if t.bezug.is_empty() {
                let gattung = erstes(&t.gruppe);
                if let Some((_, zu)) = gattungen.iter().find(|(g, _)| *g == gattung) {
                    self.aus_regeln_zu(t, "technik", t.gruppe.clone(), zu);
                }
            }
        }
        // Was Klasse, Unterklasse und Kombination von selbst geben.
        let gegeben: Vec<(&str, String)> = self.l.wirkungen.iter().filter(|a| a.ab <= self.l.level && a.w.art == "hat").filter_map(|a| Some((a.w.ziel.strip_prefix("gibt:")?, a.quelle.clone()))).collect();
        for (id, quelle) in gegeben {
            if let Some(e) = self.eintrag(id) {
                self.aus_regeln(e, if e.liste == "kampfkunst" { "kampfkunst" } else { "eigen" }, quelle);
            }
        }
        for w in b.wahl.iter().filter(|w| w.art == "kampfkunst") {
            if let Some(e) = self.eintrag(&w.vorlage) {
                let quelle = e.bezug.iter().find(|x| self.gewaehlt.contains(x.as_str())).map_or_else(|| e.gruppe.clone(), |x| self.l.name(x));
                self.aus_regeln(e, "kampfkunst", quelle);
            }
        }
        b.faehigkeiten.iter().for_each(|f| self.eigene(f, ""));
        for s in b.seiten.iter().flat_map(|s| &s.stufen).filter(|s| s.geschafft) {
            s.faehigkeiten.iter().for_each(|f| self.eigene(f, &s.titel));
        }
        // Tierformen und was ein Gegenstand sonst kann, solange er angelegt ist (0.6.22).
        for g in &angelegt {
            let quelle = if g.name.is_empty() { self.l.name(&g.vorlage) } else { g.name.clone() };
            g.faehigkeiten.iter().for_each(|f| self.eigene(f, &quelle));
        }
        for g in b.gegenstaende.iter().filter(|g| g.art != "waffe" && !g.aktionsarten.is_empty()) {
            let a = Aktion {
                id: g.id.clone(),
                art: "gegenstand".into(),
                name: if g.name.is_empty() { self.l.name(&g.vorlage) } else { g.name.clone() },
                text: g.text.clone(),
                quelle: "Inventar".into(),
                aktionsarten: g.aktionsarten.clone(),
                felder: g.felder.clone(),
                ..Default::default()
            };
            self.nimm(a, &[], &[]);
        }
        for e in self.l.r.liste("faehigkeit").filter(|e| e.gruppe == "Standardaktion") {
            self.aus_regeln(e, "standard", String::new());
        }
    }
}

/// Alles für die Kampfansicht.
pub fn kampf(r: &Regelwerk, b: &Bogen, e: &Rechnung) -> Kampf {
    let gewaehlt = b.wahl.iter().map(|w| w.vorlage.as_str()).filter(|v| !v.is_empty()).collect();
    let mut s = Sammler { b, l: Lauf::neu(r, b), e, gewaehlt, aus: Vec::new() };
    s.sammle();
    let begleitung = b
        .begleiter
        .iter()
        .filter(|x| !x.ruht)
        .map(|x| {
            let ab = s.aus.len();
            x.faehigkeiten.iter().for_each(|f| s.eigene(f, &x.name));
            Begleitung { id: x.id.clone(), name: x.name.clone(), aktionen: s.aus.split_off(ab) }
        })
        .collect();
    let steht = |id: &str| b.vorraete.iter().find(|v| v.id == id).and_then(|v| v.aktuell).map(Bruch::gerundet);
    let zaehler = steht(ZAEHLER).unwrap_or(0).max(0);
    let regel = r.eintrag("abwehrzaehler");
    // Der Vorrat einer Form ist nach dem Schlaf voll, auch wenn sie gerade nicht gilt (0.6.22).
    let mut voll: BTreeMap<&str, i64> = BTreeMap::new();
    for (seite, form) in b.seiten.iter().filter(|x| x.art == "form").flat_map(|x| x.stufen.iter().filter(|f| !f.nach_schlaf_voll.is_empty()).map(move |f| (&x.id, f))) {
        let mut darin = b.clone();
        darin.seiten.iter_mut().filter(|x| x.id == *seite).flat_map(|x| &mut x.stufen).for_each(|f| f.geschafft = f.id == form.id);
        let e = crate::rechner::rechne(r, &darin);
        for v in &form.nach_schlaf_voll {
            let da = voll.entry(v).or_default();
            *da = e.wert(v).map_or(0, |w| w.zahl).max(*da);
        }
    }
    let staende = r
        .liste("vorrat")
        .filter_map(|v| {
            let voll = voll.get(v.id.as_str()).copied().unwrap_or(0);
            let hoechstens = e.wert(&v.id).map(|w| w.zahl).or((voll > 0).then_some(0))?;
            // Was sich nur aus einem anderen füllt, beginnt leer, der Vorrat einer Form voll.
            let aktuell = steht(&v.id).unwrap_or(if voll > 0 || v.fuellt_aus.is_empty() { hoechstens } else { 0 });
            Some(Stand { id: v.id.clone(), name: v.name.clone(), hoechstens, aktuell, fuellt_aus: v.fuellt_aus.clone(), schlaf: e.wert(&format!("schlaf:{}", v.id)).map_or(0, |w| w.zahl), voll })
        })
        .collect();
    let abwehr = regel.iter().flat_map(|z| &z.bezug).filter_map(|id| e.wert(id)).map(|w| Abwehr { id: w.id.clone(), name: w.name.clone(), sonst: w.zahl, jetzt: w.zahl - zaehler }).collect();
    let zugaben = |bei: &str| -> Vec<Zugabe> {
        let gilt = s.l.im_kampf.iter().filter(|(b, a)| *b == bei && a.ab <= s.l.level && a.w.art == "plus");
        gilt.filter_map(|(_, a)| Some(Zugabe { was: a.w.ziel.strip_prefix("kampf:")?.into(), zahl: s.l.staerke(a, s.l.level).0.gerundet(), quelle: a.quelle.clone() })).filter(|z| z.zahl != 0).collect()
    };
    let (beginn, hinweise) = (zugaben("kampfbeginn"), zugaben("kampf"));
    Kampf { beginn, hinweise, aktionen: s.aus, begleitung, staende, schild: steht(SCHILD).unwrap_or(0).max(0), zaehler, zaehlername: regel.map(|z| z.name.clone()).unwrap_or_default(), abwehr, angriffe: crate::rechner::angriffe(r, b), schilde: crate::rechner::schilde(r, b) }
}

// ---------- Aufstieg ----------

/// Etwas, das man sich bei diesem Aufstieg aussucht.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Angebot {
    pub id: String,
    pub anzahl: i64,
    /// Aus welchen Gruppen, wenn nicht aus allen.
    pub nur: Vec<String>,
    /// Bei Kampfkünsten „nur aus …“: welche das sind (0.6.21).
    pub eintraege: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zuwachs {
    pub id: String,
    pub name: String,
    pub zahl: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wechsel {
    pub name: String,
    pub vorher: String,
    pub nachher: String,
}

/// Was ein Level bringt.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Aufstiegsangebot {
    pub level: u32,
    /// Wie das Level in den Regeln beschrieben ist.
    pub text: String,
    /// Eines davon.
    pub zuwachs: Vec<Zuwachs>,
    /// Was jedes Level von selbst gibt, ohne Wahl (0.6.12).
    pub fest: Vec<Zuwachs>,
    /// Eines davon, dazu ein Wurf mit so vielen Seiten.
    pub sonder: Vec<Zuwachs>,
    pub seiten: i64,
    pub wahlen: Vec<Angebot>,
    /// Punkte für Proben einer Gruppe.
    pub punkte: i64,
    /// Jetzt fehlt die Nebenklasse.
    pub nebenklasse: bool,
    /// Was von selbst dazukommt.
    pub neues: Vec<Wechsel>,
    /// Neue Kampfkünste und Fähigkeiten, die niemand wählt: Name und Text.
    pub gibt: Vec<(String, String)>,
    /// Würfe, die es auf diesem Level zu einem Vorrat dazugibt (0.6.21).
    pub wuerfe: Vec<Levelwurf>,
}

/// Was das Level `level` diesem Charakter bringt. `mit` ist der Bogen, wie er
/// danach wäre, samt allem, was schon ausgesucht ist.
pub fn angebot(r: &Regelwerk, mit: &Bogen, level: u32) -> Aufstiegsangebot {
    let mut ohne = mit.clone();
    // Was erst dieses Level gebracht hat, gab es vorher nicht.
    let neu: BTreeSet<&str> = mit.aufstiege.iter().filter(|a| a.level >= level).flat_map(|a| &a.dazu).map(String::as_str).collect();
    ohne.wahl.retain(|w| !neu.contains(w.id.as_str()));
    ohne.aufstiege.retain(|a| a.level < level);
    let l = Lauf::neu(r, mit);
    let ganz = |n: u32| Bruch::neu(n.into(), 1).unwrap_or_default();
    // Wer einen Vorrat nie haben kann, bekommt ihn nicht zur Wahl (0.6.19).
    let nie = |v: &&Eintrag| l.wirkungen.iter().any(|a| a.ab <= level && a.w.ziel == v.id && a.w.art == "fest" && a.w.wert <= Bruch::NULL);
    let vorraete: Vec<&Eintrag> = r.liste("vorrat").filter(|v| !nie(v)).collect();
    let alle: Vec<Zuwachs> = vorraete.iter().filter_map(|v| Some(Zuwachs { id: v.id.clone(), name: v.name.clone(), zahl: l.zuwachs(&v.id, level)?.gerundet() })).collect();
    // Gibt jedes Level allen ihren Zuwachs, sucht sich niemand etwas aus (0.6.12).
    let (zuwachs, fest) = if l.zuwachs_fest() { (Vec::new(), alle.into_iter().filter(|z| z.zahl != 0).collect()) } else { (alle, Vec::new()) };
    let sonder: Vec<Zuwachs> = vorraete
        .iter()
        .filter_map(|v| {
            let ziel = format!("bonus:{}", v.id);
            let fest: Vec<_> = l.wirkungen.iter().filter(|a| a.ab == level && a.w.ziel == ziel && a.w.art == "plus").collect();
            (!fest.is_empty()).then(|| Zuwachs { id: v.id.clone(), name: v.name.clone(), zahl: fest.iter().fold(Bruch::NULL, |s, a| s + a.w.wert).gerundet() })
        })
        .collect();
    let seiten = if sonder.is_empty() { 0 } else { r.eintrag("wuerfel_bonus").and_then(|e| Lauf::aus_tabelle(e, ganz(level))).map_or(0, Bruch::gerundet) };
    let mut wahlen: Vec<Angebot> = Vec::new();
    // Was ein eben gewählter Skill aussuchen lässt, gibt es gleich mit (0.6.21).
    let eben: BTreeSet<&str> = mit.wahl.iter().filter(|w| neu.contains(w.id.as_str()) && !ohne.wahl.iter().any(|o| o.vorlage == w.vorlage)).map(|w| w.vorlage.as_str()).collect();
    for a in l.wirkungen.iter().filter(|a| (a.ab == level || a.ab < level && eben.contains(a.von)) && a.w.art == "plus") {
        let Some(id) = a.w.ziel.strip_prefix("wahl:") else { continue };
        let anzahl = if id == "punkte" { 1 } else { a.w.wert.gerundet() };
        match wahlen.iter_mut().find(|w| w.id == id && w.nur == a.w.nur) {
            Some(w) => w.anzahl += anzahl,
            None => {
                let eintraege = if id == "kampfkunst" && !a.w.nur.is_empty() { l.kuenste_aus(&a.w.nur) } else { Vec::new() };
                wahlen.push(Angebot { id: id.into(), anzahl, nur: a.w.nur.clone(), eintraege });
            }
        }
    }
    // Ein Tausch, der noch offen ist, steht bei jedem Aufstieg da, woher er
    // auch kommt (0.6.11). Was gerade gewählt wird, zählt dabei nicht mit.
    let jetzt = |id: &str| mit.aufstiege.iter().filter(|a| a.level == level).flat_map(|a| &a.gewaehlt).filter(|g| g.split_once(':').is_some_and(|(vor, _)| vor == id)).count() as i64;
    wahlen.retain(|w| !w.id.ends_with("tausch"));
    for w in l.wahlen(level).into_iter().filter(|w| w.id.ends_with("tausch")) {
        let offen = w.hat - (w.ausgegeben - jetzt(&w.id));
        if offen > 0 {
            wahlen.push(Angebot { anzahl: offen, id: w.id, nur: Vec::new(), eintraege: Vec::new() });
        }
    }
    let ab_neben = nebenklasse_ab(r);
    let hat_neben = mit.wahl.iter().any(|w| w.art.starts_with("neben"));
    let (vorher, nachher) = (rechne(r, &ohne).uebersicht(), rechne(r, mit).uebersicht());
    let neues = nachher
        .iter()
        .filter(|(id, ..)| !id.starts_with("wahl:") && !id.starts_with("budget:"))
        .filter_map(|(id, name, wert)| {
            let alt = vorher.iter().find(|z| z.0 == *id).map(|z| z.2.clone());
            (alt.as_ref() != Some(wert)).then(|| Wechsel { name: name.clone(), vorher: alt.unwrap_or_default(), nachher: wert.clone() })
        })
        .collect();
    let gibt = l.wirkungen.iter().filter(|a| a.ab == level && a.w.art == "hat").filter_map(|a| r.eintrag(a.w.ziel.strip_prefix("gibt:")?)).map(|e| (e.name.clone(), e.text.clone())).collect();
    let wuerfe = l.levelwuerfe().filter(|(a, ..)| a.ab.max(1) <= level).map(|(a, vorrat, seiten)| Levelwurf { wofuer: a.w.ziel.clone(), name: l.name(vorrat), anzahl: a.w.wert.gerundet(), seiten, quelle: a.quelle.clone() }).collect();
    Aufstiegsangebot {
        level,
        wuerfe,
        text: zeilentext(r, level),
        zuwachs,
        fest,
        sonder,
        seiten,
        wahlen,
        punkte: l.punkte_je(level).gerundet(),
        // Wo die Leveltabelle die weiteren Klassen selbst vergibt, fragt hier niemand danach.
        nebenklasse: !hat_neben && !klassen_nach_tabelle(r) && ab_neben.is_some_and(|ab| ab <= level),
        neues,
        gibt,
    }
}

/// Der Bogen, wie er auf Level `level` wäre, ohne dass jemand etwas aussucht
/// (0.6.4). Jeder Zuwachs, über den noch nicht entschieden ist, geht in
/// `vorrat`, jeder fehlende Wurf zählt mit seinem Durchschnitt. Dazu, wie viele
/// Würfe geschätzt sind. Nur zum Ansehen.
pub fn bei_level(r: &Regelwerk, b: &Bogen, level: u32, vorrat: &str) -> (Bogen, usize) {
    let mut aus = b.clone();
    let heute = b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0);
    aus.aufstiege.retain(|a| a.level <= level);
    for l in 1..=level {
        if !aus.aufstiege.iter().any(|a| a.level == l) {
            aus.aufstiege.push(Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() });
        }
    }
    let ziel = format!("bonus:{vorrat}");
    let sonder: BTreeSet<u32> = Lauf::neu(r, &aus).wirkungen.iter().filter(|a| a.w.ziel == ziel && a.w.art == "plus").map(|a| a.ab).collect();
    let je_level: Vec<(u32, String, i64)> = Lauf::neu(r, &aus).levelwuerfe().map(|(a, _, seiten)| (a.ab, a.w.ziel.clone(), a.w.wert.gerundet() * (seiten + 1))).collect();
    let (mut geschaetzt, mut halbe, mut vergeben) = (0, 0, 0);
    aus.aufstiege.sort_by_key(|a| a.level);
    for a in aus.aufstiege.iter_mut().filter(|a| a.level > 0) {
        // Nur künftige Level: Fehlt ein Wurf von früher, fehlt er auch hier.
        for (_, wofuer, doppelt) in je_level.iter().filter(|(ab, ..)| *ab <= a.level && a.level > heute) {
            if !a.wuerfe.iter().any(|w| w.wofuer == *wofuer) {
                a.wuerfe.push(Wurf { wofuer: wofuer.clone(), ergebnis: doppelt / 2, ..Default::default() });
                geschaetzt += 1;
            }
        }
        if !a.gewaehlt.iter().any(|g| g.starts_with("zuwachs:")) {
            a.gewaehlt.push(format!("zuwachs:{vorrat}"));
        }
        if sonder.contains(&a.level) && !a.gewaehlt.iter().any(|g| g.starts_with("bonus:")) {
            a.gewaehlt.push(ziel.clone());
            let seiten = r.eintrag("wuerfel_bonus").and_then(|e| Lauf::aus_tabelle(e, Bruch::neu(a.level.into(), 1)?)).map_or(0, Bruch::gerundet);
            if seiten > 0 {
                // Im Schnitt fällt eine halbe Zahl. Über alle Würfe geht es auf.
                halbe += seiten + 1;
                let ergebnis = halbe / 2 - vergeben;
                vergeben += ergebnis;
                geschaetzt += 1;
                a.wuerfe.push(Wurf { wofuer: ziel.clone(), ergebnis, ..Default::default() });
            }
        }
    }
    (crate::altbogen::fuehre_mit(r, b, &aus), geschaetzt)
}

/// Wie das Level in den Regeln beschrieben ist: die Zeile `stufe-<level>`,
/// sonst alle Zeilen der Leveltabelle, die zu diesem Level gehören.
pub fn zeilentext(r: &Regelwerk, level: u32) -> String {
    if let Some(e) = r.eintrag(&format!("stufe-{level}")) {
        return e.text.clone();
    }
    r.liste("stufe").filter(|e| crate::kampagne::level_der_zeile(e) == Some(level)).map(|e| e.text.as_str()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Ob die Leveltabelle weitere Klassen als Wahl vergibt (0.6.12).
pub(crate) fn klassen_nach_tabelle(r: &Regelwerk) -> bool {
    r.liste("stufe").flat_map(|e| &e.wirkungen).any(|w| w.ziel.starts_with("wahl:nebenunterklasse"))
}

/// Ab welchem Level es eine Nebenklasse gibt.
pub(crate) fn nebenklasse_ab(r: &Regelwerk) -> Option<u32> {
    if klassen_nach_tabelle(r) {
        return r.liste("stufe").flat_map(|e| &e.wirkungen).filter(|w| w.ziel == "wahl:nebenunterklasse").map(|w| w.ab_level).min();
    }
    r.eintraege.iter().filter(|e| matches!(e.liste.as_str(), "klasse" | "unterklasse")).flat_map(|e| &e.wirkungen).filter_map(|w| w.ab_level_neben).min()
}

#[cfg(test)]
#[path = "kampf_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "sonderregeln_tests.rs"]
mod sonderregeln;
