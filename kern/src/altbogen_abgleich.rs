//! Einen Charakter noch einmal aus seiner Excel-Datei auffrischen (0.6.22).
//!
//! Der Bogen in der App gilt. Aus der Tabelle kommt dazu, was ihm fehlt. Wo
//! beide etwas Verschiedenes sagen, steht beides nebeneinander, und es bleibt
//! beim Bisherigen, bis jemand anders entscheidet.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::{Altvorteil, Vorschau, ordne_schild_ein, schlicht, trage_vorteile_nach};
use crate::bogen::{Bogen, Faehigkeit, Gegenstand, Stufe, Wahl};
use crate::rechner::{Rechnung, dezimal, rechne};
use crate::regelwerk::Regelwerk;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Lage {
    /// Fehlt am Bogen.
    Neu,
    /// Steht schon da, aber anders.
    Anders,
    /// Etwas mit ähnlichem Namen steht schon da.
    Aehnlich,
}

/// Eine Zeile zum Ankreuzen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Punkt {
    pub id: String,
    pub name: String,
    pub lage: Lage,
    pub bisher: String,
    pub excel: String,
    /// `bisher`, `excel` oder `beide`: womit das Fenster beginnt.
    pub vorschlag: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bereich {
    pub titel: &'static str,
    pub punkte: Vec<Punkt>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Abgleich {
    pub datei: String,
    pub blatt: String,
    pub bereiche: Vec<Bereich>,
    /// So vieles steht schon genauso am Bogen.
    pub gleich: usize,
    pub hinweise: Vec<String>,
    /// Was die Tabelle ergab. Geht zum Übernehmen wieder an [`uebernimm`].
    pub gelesen: Bogen,
    pub vorteile: Vec<Altvorteil>,
}

pub type Auswahl = BTreeMap<String, String>;

const EINMAL: [&str; 4] = ["volk", "klasse", "unterklasse", "nebenunterklasse"];

/// Nur Buchstaben und Ziffern: „Heil-Trank“ ist „heiltrank“.
fn kern(t: &str) -> String {
    schlicht(t).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Ein oder zwei vertippte Zeichen, oder der eine Name beginnt mit dem anderen.
fn aehnlich(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (kurz, lang) = if a.len() < b.len() { (&a, &b) } else { (&b, &a) };
    if kurz.len() < 5 {
        return false;
    }
    if lang.starts_with(kurz) && lang.len() - kurz.len() <= 3 {
        return true;
    }
    let mut zeile: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut links = i + 1;
        let mut neu = vec![links];
        for (j, y) in b.iter().enumerate() {
            links = (zeile[j] + usize::from(x != y)).min(zeile[j + 1] + 1).min(links + 1);
            neu.push(links);
        }
        zeile = neu;
    }
    zeile[b.len()] <= if kurz.len() < 9 { 1 } else { 2 }
}

/// Zu jedem Namen aus der Tabelle der passende am Bogen: erst genau gleiche,
/// dann ähnliche. Jeder am Bogen passt nur einmal.
fn paare(neu: &[String], alt: &[String]) -> Vec<Option<(usize, bool)>> {
    let mut frei: BTreeSet<usize> = (0..alt.len()).collect();
    let mut aus = vec![None; neu.len()];
    for genau in [true, false] {
        for (i, n) in neu.iter().enumerate() {
            if aus[i].is_some() || n.is_empty() {
                continue;
            }
            if let Some(j) = frei.iter().copied().find(|j| if genau { alt[*j] == *n } else { aehnlich(n, &alt[*j]) }) {
                frei.remove(&j);
                aus[i] = Some((j, genau));
            }
        }
    }
    aus
}

struct Blick<'a> {
    r: &'a Regelwerk,
    alt: &'a Bogen,
    neu: &'a Bogen,
}

impl<'a> Blick<'a> {
    fn name(&self, id: &str) -> String {
        self.r.eintrag(id).map_or_else(|| id.to_string(), |e| e.name.clone())
    }

    fn dinge(&self) -> Vec<Option<(&'a Gegenstand, bool)>> {
        let name = |g: &Gegenstand| kern(&if g.name.is_empty() { self.name(&g.vorlage) } else { g.name.clone() });
        let (n, a): (Vec<_>, Vec<_>) = (self.neu.gegenstaende.iter().map(name).collect(), self.alt.gegenstaende.iter().map(name).collect());
        // Zweimal derselbe Name: Zuerst findet sich, was auch denselben Text hat.
        let voll = |g: &Gegenstand, n: &str| format!("{n}\u{1}{}", kern(&g.text));
        let (nv, av): (Vec<_>, Vec<_>) = (self.neu.gegenstaende.iter().zip(&n).map(|(g, n)| voll(g, n)).collect(), self.alt.gegenstaende.iter().zip(&a).map(|(g, n)| voll(g, n)).collect());
        let mut aus: Vec<Option<(usize, bool)>> = vec![None; n.len()];
        let mut belegt = BTreeSet::new();
        for (i, x) in nv.iter().enumerate() {
            if let Some(j) = (0..av.len()).find(|j| !belegt.contains(j) && av[*j] == *x) {
                belegt.insert(j);
                aus[i] = Some((j, true));
            }
        }
        let offen: Vec<usize> = (0..n.len()).filter(|i| aus[*i].is_none()).collect();
        let frei: Vec<usize> = (0..a.len()).filter(|j| !belegt.contains(j)).collect();
        for (k, p) in paare(&offen.iter().map(|i| n[*i].clone()).collect::<Vec<_>>(), &frei.iter().map(|j| a[*j].clone()).collect::<Vec<_>>()).into_iter().enumerate() {
            aus[offen[k]] = p.map(|(j, g)| (frei[j], g));
        }
        aus.into_iter().map(|p| p.map(|(j, g)| (&self.alt.gegenstaende[j], g))).collect()
    }

    /// Ein Zauber der Sammlung steht am Bogen nur als Verweis.
    fn voll(&self, f: &Faehigkeit) -> Faehigkeit {
        let mut f = f.clone();
        if let Some(e) = self.r.eintrag(&f.vorlage) {
            let nimm = |x: &mut String, y: &str| if x.is_empty() { *x = y.into() };
            nimm(&mut f.name, &e.name);
            nimm(&mut f.text, &e.text);
            if f.kosten.is_empty() {
                f.kosten.clone_from(&e.kosten);
            }
            if f.aktionsarten.is_empty() {
                f.aktionsarten.clone_from(&e.aktionsarten);
            }
            for (k, w) in &e.felder {
                f.felder.entry(k.clone()).or_insert_with(|| w.clone());
            }
        }
        f
    }

    fn faehigkeiten(&self) -> Vec<Option<(Faehigkeit, bool)>> {
        let alle: Vec<Faehigkeit> = self.alt.faehigkeiten.iter().map(|f| self.voll(f)).collect();
        let n: Vec<_> = self.neu.faehigkeiten.iter().map(|f| kern(&f.name)).collect();
        paare(&n, &alle.iter().map(|f| kern(&f.name)).collect::<Vec<_>>()).into_iter().map(|p| p.map(|(j, g)| (alle[j].clone(), g))).collect()
    }

    fn formen(&self) -> Vec<(&'a crate::bogen::Seite, &'a Stufe, Option<&'a Stufe>)> {
        let da: Vec<&Stufe> = self.alt.seiten.iter().filter(|s| s.art == "form").flat_map(|s| &s.stufen).collect();
        let neu = self.neu.seiten.iter().filter(|s| s.art == "form").flat_map(|s| s.stufen.iter().map(move |f| (s, f)));
        neu.map(|(s, f)| (s, f, da.iter().copied().find(|x| kern(&x.titel) == kern(&f.titel)))).collect()
    }

    /// Was am Bogen zu einer Wahl der Tabelle schon steht. `true` heißt: genau das.
    fn wahl(&self, w: &Wahl) -> Option<(String, bool)> {
        let name = |x: &Wahl| if x.vorlage.is_empty() { x.name.clone() } else { self.name(&x.vorlage) };
        let gleich = |x: &&Wahl| x.art == w.art && if w.vorlage.is_empty() { kern(&name(x)) == kern(&w.name) } else { x.vorlage == w.vorlage };
        if let Some(x) = self.alt.wahl.iter().find(gleich) {
            return Some((name(x), true));
        }
        EINMAL.contains(&w.art.as_str()).then(|| self.alt.wahl.iter().find(|x| x.art == w.art).map(|x| (name(x), false))).flatten()
    }
}

fn eine_zeile(teile: &[String]) -> String {
    teile.iter().map(|t| t.trim().replace('\n', " | ")).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn ding_text(b: &Blick, g: &Gegenstand) -> String {
    let art = Some(b.name(&g.vorlage)).filter(|_| !g.vorlage.is_empty()).map(|n| format!("nach den Regeln: {n}")).unwrap_or_default();
    let wirkung = g.wirkung.iter().map(|a| format!("{} {}{}", b.name(&a.ziel), if a.art == "plus" && a.wert > crate::bruch::Bruch::NULL { "+" } else { "" }, dezimal(a.wert))).collect::<Vec<_>>().join(", ");
    eine_zeile(&[format!("{}x", dezimal(g.anzahl)), art, wirkung, g.felder.get("Schaden").cloned().unwrap_or_default(), g.felder.get("Reichweite").cloned().unwrap_or_default(), g.text.clone()])
}

fn faehigkeit_text(b: &Blick, f: &Faehigkeit) -> String {
    let kosten = f.kosten.iter().map(|k| format!("{} {}", k.menge, b.name(&k.vorrat))).collect::<Vec<_>>().join(" und ");
    eine_zeile(&[f.aktionsarten.iter().map(|a| match a.as_str() { "haupt" => "Hauptaktion", "neben" => "Nebenaktion", "schnell" => "Schnelle Aktion", "reaktiv" => "Reaktivaktion", x => x }).collect::<Vec<_>>().join(", "), kosten, f.felder.get("Schaden").cloned().unwrap_or_default(), f.text.clone()])
}

fn form_text(f: &Stufe) -> String {
    eine_zeile(&[format!("{} Werte", f.wirkung.len()), format!("{} Fähigkeiten: {}", f.faehigkeiten.len(), f.faehigkeiten.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", ")), f.text.clone()])
}

fn gleiche_form(a: &Stufe, b: &Stufe) -> bool {
    let werte = |f: &Stufe| f.wirkung.iter().map(|w| (w.ziel.clone(), w.art.clone(), dezimal(w.wert))).collect::<BTreeSet<_>>();
    let koennen = |f: &Stufe| f.faehigkeiten.iter().map(|x| (kern(&x.name), kern(&x.text), x.felder.get("Schaden").cloned(), x.kosten.iter().map(|k| dezimal(k.menge)).collect::<Vec<_>>())).collect::<BTreeSet<_>>();
    werte(a) == werte(b) && koennen(a) == koennen(b) && kern(&a.text) == kern(&b.text)
}

/// Ob die Tabelle etwas sagt, das am Bogen fehlt oder anders ist.
fn sagt_mehr(alt: &str, neu: &str) -> bool {
    !neu.trim().is_empty() && !kern(&alt.replace(['(', ')'], " ")).contains(&kern(&neu.replace(['(', ')'], " ")))
}

fn wert_jetzt(e: &Rechnung, ziel: &str) -> Option<i64> {
    e.wert(ziel).map(|w| w.zahl).or_else(|| e.proben.iter().find(|p| p.id == ziel).map(|p| p.punkte))
}

fn vorteilstext(n: i64) -> String {
    match n {
        0 => "kein Vorteil".into(),
        1 => "Vorteil".into(),
        -1 => "Nachteil".into(),
        n if n > 0 => "doppelter Vorteil".into(),
        _ => "doppelter Nachteil".into(),
    }
}

/// Stellt den Bogen und die Tabelle nebeneinander. Geändert wird nichts.
pub fn vergleiche(r: &Regelwerk, alt: &Bogen, v: &Vorschau) -> Abgleich {
    let neu = &v.bogen;
    let b = Blick { r, alt, neu };
    let mut gleich = 0;
    let mut bereiche: Vec<Bereich> = Vec::new();
    let mut lege = |titel: &'static str, punkte: Vec<Punkt>| {
        if !punkte.is_empty() {
            bereiche.push(Bereich { titel, punkte });
        }
    };
    let fehlt = |id: String, name: &str, excel: String| Punkt { id, name: name.into(), lage: Lage::Neu, bisher: String::new(), excel, vorschlag: "excel" };
    let anders = |id: String, name: &str, bisher: String, excel: String| Punkt { id, name: name.into(), lage: Lage::Anders, bisher, excel, vorschlag: "bisher" };
    // Verglichen wird ohne Formen und Besonderheiten: Die Tabelle kennt nur die Grundzahl.
    let mut grund = super::ohne_obendrauf(alt);
    grund.gegenstaende.iter_mut().filter(|g| g.art != "waffe" && !g.regeln_obendrauf.is_empty()).for_each(|g| {
        g.vorlage.clear();
        g.art.clear();
    });
    let jetzt = rechne(r, &grund);
    let dinge = b.dinge();
    let ding_von = |id: &str| neu.gegenstaende.iter().position(|g| g.id == id);

    let (mut werte, mut proben) = (Vec::new(), Vec::new());
    for u in &neu.uebernommen {
        let Some(n) = u.zahl else { continue };
        let (ziel, name) = match u.ziel.strip_prefix("waffe:") {
            // Die Attacke einer Waffe, die erst dazukommt, kommt mit ihr.
            Some(w) => match ding_von(w).and_then(|i| dinge[i]) {
                Some((g, _)) => (format!("waffe:{}", g.id), format!("Attacke: {}", g.name)),
                None => continue,
            },
            None => (u.ziel.clone(), jetzt.wert(&u.ziel).map_or_else(|| b.name(&u.ziel), |w| w.name.clone())),
        };
        let probe = r.eintrag(&ziel).is_some_and(|e| e.liste == "probe");
        let genau = alt.uebernommen.iter().find(|a| a.ziel == ziel).and_then(|a| a.zahl);
        let da = wert_jetzt(&jetzt, &ziel);
        if genau == Some(n) || da == Some(n.gerundet()) {
            gleich += 1;
            continue;
        }
        let p = match genau.map(dezimal).or(da.map(|d| d.to_string())) {
            Some(d) => anders(format!("wert:{}", u.id), &name, d, dezimal(n)),
            None => fehlt(format!("wert:{}", u.id), &name, dezimal(n)),
        };
        if probe { proben.push(p) } else { werte.push(p) }
    }
    lege("Werte", werte);
    lege("Punkte auf Proben", proben);

    let mut wahlen = Vec::new();
    for w in &neu.wahl {
        let name = if w.vorlage.is_empty() { w.name.clone() } else { b.name(&w.vorlage) };
        let art = match w.art.as_str() {
            "volk" => "Volk",
            "unterklasse" => "Klasse",
            "nebenunterklasse" => "Nebenklasse",
            "herkunft" => "Herkunft",
            "eigenschaft" => "Eigenschaft",
            "skill" => "Skill",
            "kampfkunst" => "Kampfkunst",
            "geuebt" => "Geübte Waffe",
            _ => "Wahl",
        };
        let id = format!("wahl:{}", w.id);
        match b.wahl(w) {
            Some((_, true)) => gleich += 1,
            Some((da, false)) => wahlen.push(anders(id, art, da, name)),
            None => wahlen.push(fehlt(id, &format!("{art}: {name}"), w.text.clone())),
        }
    }
    lege("Skills, Kampfkünste und Eigenschaften", wahlen);

    let mut punkte = Vec::new();
    for (f, da) in neu.faehigkeiten.iter().zip(b.faehigkeiten()) {
        let id = format!("faehigkeit:{}", f.id);
        match da {
            None => punkte.push(fehlt(id, &f.name, faehigkeit_text(&b, f))),
            Some((a, genau)) => {
                let kosten = !f.kosten.is_empty() && f.kosten.iter().map(|k| (&k.vorrat, k.menge)).ne(a.kosten.iter().map(|k| (&k.vorrat, k.menge)));
                let schaden = f.felder.get("Schaden").is_some_and(|s| sagt_mehr(&format!("{} {}", a.felder.get("Schaden").cloned().unwrap_or_default(), a.text), s));
                if genau && !kosten && !schaden && !sagt_mehr(&a.text, &f.text) {
                    gleich += 1;
                } else {
                    punkte.push(Punkt { lage: if genau { Lage::Anders } else { Lage::Aehnlich }, ..anders(id, &f.name, eine_zeile(&[if genau { String::new() } else { a.name.clone() }, faehigkeit_text(&b, &a)]), faehigkeit_text(&b, f)) });
                }
            }
        }
    }
    lege("Zauber und Fähigkeiten", punkte);

    let mut punkte = Vec::new();
    for (g, da) in neu.gegenstaende.iter().zip(&dinge) {
        let id = format!("ding:{}", g.id);
        match da {
            None => punkte.push(fehlt(id, &g.name, ding_text(&b, g))),
            Some((a, genau)) => {
                let schaden = g.felder.get("Schaden").is_some_and(|s| sagt_mehr(&format!("{} {}", a.felder.get("Schaden").cloned().unwrap_or_default(), a.text), s));
                let wirkt = g.wirkung.is_empty() || !a.wirkung.is_empty();
                if *genau && a.anzahl == g.anzahl && !schaden && !sagt_mehr(&a.text, &g.text) && wirkt {
                    gleich += 1;
                } else {
                    punkte.push(Punkt { lage: if *genau { Lage::Anders } else { Lage::Aehnlich }, ..anders(id, &g.name, eine_zeile(&[if *genau { String::new() } else { a.name.clone() }, ding_text(&b, a)]), ding_text(&b, g)) });
                }
            }
        }
    }
    lege("Inventar, Artefakte und Kleidung", punkte);

    let mut punkte = Vec::new();
    for (_, f, da) in b.formen() {
        let id = format!("form:{}", f.id);
        match da {
            None => punkte.push(fehlt(id, &f.titel, form_text(f))),
            Some(a) if gleiche_form(a, f) => gleich += 1,
            Some(a) => punkte.push(anders(id, &f.titel, form_text(a), form_text(f))),
        }
    }
    lege("Formen", punkte);

    let mut punkte = Vec::new();
    for s in &neu.schutz {
        let von_selbst = jetzt.schutz.iter().any(|x| x.art == s.art && kern(&x.name) == kern(&s.name));
        if von_selbst || alt.schutz.iter().any(|x| x.art == s.art && kern(&x.name) == kern(&s.name)) {
            gleich += 1;
        } else {
            punkte.push(fehlt(format!("schutz:{}", s.id), &s.name, match s.art.as_str() { "resistenz" => "Resistenz", "immunitaet" => "Immunität", _ => "Schwäche" }.into()));
        }
    }
    for g in neu.vorraete.iter().filter(|x| x.id.starts_with("geld:")) {
        let zeige = |a: Option<crate::bruch::Bruch>| a.map(dezimal).unwrap_or_default();
        let name = b.name(&g.id["geld:".len()..]);
        let hat = alt.muenzen(&g.id["geld:".len()..]);
        match alt.vorraete.iter().any(|x| x.id == g.id) || hat != crate::bruch::Bruch::NULL {
            true if Some(hat) == g.aktuell => gleich += 1,
            true => punkte.push(anders(format!("geld:{}", g.id), &name, zeige(Some(hat)), zeige(g.aktuell))),
            false => punkte.push(fehlt(format!("geld:{}", g.id), &name, zeige(g.aktuell))),
        }
    }
    lege("Schutz und Geld", punkte);

    let mut punkte = Vec::new();
    for s in neu.seiten.iter().filter(|s| s.art != "form") {
        if alt.seiten.iter().any(|x| x.text.trim() == s.text.trim()) {
            gleich += 1;
        } else {
            punkte.push(fehlt(format!("seite:{}", s.id), &s.titel, s.text.clone()));
        }
    }
    lege("Notizen", punkte);

    // Was von den Vorteilen noch fehlt, wenn alles Vorgeschlagene dazukommt.
    let vorschlag: Auswahl = bereiche.iter().flat_map(|x| &x.punkte).map(|p| (p.id.clone(), p.vorschlag.to_string())).collect();
    let probe = rechne(r, &uebernimm(r, alt, neu, &[], &vorschlag));
    let mut punkte = Vec::new();
    for s in &v.vorteile {
        let Some(p) = probe.proben.iter().find(|p| p.id == s.probe) else { continue };
        let da = p.vorteil;
        if (s.wert - da).signum() == s.wert.signum() {
            punkte.push(Punkt { bisher: vorteilstext(da), ..fehlt(format!("vorteil:{}", s.probe), &p.name, vorteilstext(s.wert)) });
        } else {
            gleich += 1;
        }
    }
    if !punkte.is_empty() {
        bereiche.push(Bereich { titel: "Vorteile auf Proben", punkte });
    }

    // Was unklar blieb und nicht schon einmal gefragt wurde.
    let offen: Vec<Punkt> = neu.pruefliste.iter().filter(|p| !alt.pruefliste.iter().any(|a| a.name == p.name && a.frage == p.frage)).filter(|p| !schon_da(&b, &dinge, p)).map(|p| fehlt(format!("pruef:{}", p.id), &format!("{}: {}", p.gruppe, p.name), eine_zeile(&[p.frage.clone(), p.feld.clone()]))).collect();
    if !offen.is_empty() {
        bereiche.push(Bereich { titel: "Kommt auf die Abarbeitungsliste", punkte: offen });
    }

    let mut hinweise = Vec::new();
    let level = |b: &Bogen| b.aufstiege.iter().map(|a| a.level).max();
    if let (Some(a), Some(n)) = (level(alt), level(neu))
        && a != n
    {
        hinweise.push(format!("In der Tabelle steht Level {n}, am Bogen Level {a}. Das Level ändert sich hier nicht."));
    }
    if !neu.name.is_empty() && kern(&neu.name) != kern(&alt.name) {
        hinweise.push(format!("Die Tabelle gehört zu „{}“, dieser Bogen heißt „{}“. Ist es die richtige Datei?", neu.name, alt.name));
    }
    Abgleich { datei: v.datei.clone(), blatt: v.blatt.clone(), bereiche, gleich, hinweise, gelesen: neu.clone(), vorteile: v.vorteile.clone() }
}

fn schon_da(b: &Blick, dinge: &[Option<(&Gegenstand, bool)>], p: &crate::bogen::Pruefpunkt) -> bool {
    let id = p.zu.as_str();
    let formen = b.formen();
    if id.is_empty() {
        // Wozu es am Bogen schon etwas gibt, das ist entschieden.
        return b.alt.wahl.iter().any(|w| kern(&w.name) == kern(&p.name)) || formen.iter().any(|(_, f, da)| da.is_some() && f.titel == p.name);
    }
    if formen.iter().any(|(_, f, da)| da.is_some() && f.faehigkeiten.iter().any(|x| x.id == id)) {
        return true;
    }
    b.neu.gegenstaende.iter().zip(dinge).any(|(g, d)| g.id == id && d.is_some()) || b.neu.faehigkeiten.iter().zip(b.faehigkeiten()).any(|(f, d)| f.id == id && d.is_some())
}

/// Alle Kennungen, die am Bogen schon vergeben sind.
fn vergeben(b: &Bogen) -> BTreeSet<String> {
    let f = b.faehigkeiten.iter().chain(b.gegenstaende.iter().flat_map(|g| &g.faehigkeiten)).chain(b.seiten.iter().flat_map(|s| &s.stufen).flat_map(|s| &s.faehigkeiten)).map(|x| x.id.clone());
    f.chain(b.gegenstaende.iter().map(|x| x.id.clone())).chain(b.seiten.iter().flat_map(|s| std::iter::once(s.id.clone()).chain(s.stufen.iter().map(|x| x.id.clone())))).chain(b.pruefliste.iter().map(|x| x.id.clone())).chain(b.schutz.iter().map(|x| x.id.clone())).chain(b.wahl.iter().map(|x| x.id.clone())).chain(b.uebernommen.iter().map(|x| x.id.clone())).collect()
}

/// Übernimmt das Gewählte. Was nicht gewählt ist, bleibt, wie es am Bogen steht.
pub fn uebernimm(r: &Regelwerk, alt: &Bogen, neu: &Bogen, vorteile: &[Altvorteil], wahl: &Auswahl) -> Bogen {
    let b = Blick { r, alt, neu };
    let mut aus = alt.clone();
    let mut da = vergeben(alt);
    let mut frisch = |id: &str| -> String {
        let mut neu = id.to_string();
        let mut n = 2;
        while !da.insert(neu.clone()) {
            neu = format!("{id}-{n}");
            n += 1;
        }
        neu
    };
    let will = |art: &str, id: &str| wahl.get(&format!("{art}:{id}")).map_or("bisher", String::as_str);
    // Wie die Kennungen der Tabelle am Bogen heißen.
    let mut heisst: BTreeMap<String, String> = BTreeMap::new();
    let mut schilde = Vec::new();

    for (g, da) in neu.gegenstaende.iter().zip(b.dinge()) {
        let was = will("ding", &g.id);
        let id = match da {
            Some((a, _)) if was == "excel" => {
                if let Some(x) = aus.gegenstaende.iter_mut().find(|x| x.id == a.id) {
                    *x = Gegenstand { id: a.id.clone(), bild: a.bild.clone(), platz: a.platz.clone(), ordner: if a.ordner.is_empty() { g.ordner.clone() } else { a.ordner.clone() }, angelegt: a.angelegt, faehigkeiten: a.faehigkeiten.clone(), aktionsarten: a.aktionsarten.clone(), vorlage: if g.vorlage.is_empty() { a.vorlage.clone() } else { g.vorlage.clone() }, wirkung: a.wirkung.iter().filter(|w| !g.wirkung.iter().any(|n| n.ziel == w.ziel)).chain(&g.wirkung).cloned().collect(), felder: a.felder.iter().chain(&g.felder).map(|(k, w)| (k.clone(), w.clone())).collect(), regeln_obendrauf: a.regeln_obendrauf.clone(), ..g.clone() };
                }
                a.id.clone()
            }
            Some((a, _)) if was != "beide" => {
                heisst.insert(g.id.clone(), a.id.clone());
                continue;
            }
            None if was == "bisher" => continue,
            _ => {
                let id = frisch(&g.id);
                // Von Schild und Rüstung trägt man nur eines, und das Bisherige bleibt an.
                let voll = matches!(g.art.as_str(), "schild" | "ruestung") && aus.gegenstaende.iter().any(|x| x.art == g.art && x.angelegt);
                aus.gegenstaende.push(Gegenstand { id: id.clone(), angelegt: g.angelegt && !voll, ..g.clone() });
                if let Some(u) = neu.uebernommen.iter().find(|u| u.ziel == format!("waffe:{}", g.id)) {
                    let ziel = format!("waffe:{id}");
                    aus.uebernommen.push(crate::bogen::Uebernommen { id: frisch(&format!("alt-{ziel}")), ziel, ..u.clone() });
                }
                id
            }
        };
        if g.art == "schild" && !g.vorlage.is_empty() {
            schilde.push(id.clone());
        }
        heisst.insert(g.id.clone(), id);
    }
    for u in &neu.uebernommen {
        if will("wert", &u.id) != "excel" {
            continue;
        }
        let ziel = u.ziel.strip_prefix("waffe:").map_or_else(|| u.ziel.clone(), |w| format!("waffe:{}", heisst.get(w).map_or(w, String::as_str)));
        match aus.uebernommen.iter_mut().find(|x| x.ziel == ziel) {
            Some(x) => (x.zahl, x.text, x.quelle) = (u.zahl, u.text.clone(), u.quelle.clone()),
            None => aus.uebernommen.push(crate::bogen::Uebernommen { id: frisch(&u.id), ziel, ..u.clone() }),
        }
    }
    for w in &neu.wahl {
        if will("wahl", &w.id) != "excel" {
            continue;
        }
        if EINMAL.contains(&w.art.as_str()) {
            aus.wahl.retain(|x| x.art != w.art);
        }
        aus.wahl.push(Wahl { id: frisch(&w.id), ..w.clone() });
    }
    for (f, da) in neu.faehigkeiten.iter().zip(b.faehigkeiten()) {
        match (will("faehigkeit", &f.id), da) {
            ("excel", Some((a, _))) => {
                if let Some(x) = aus.faehigkeiten.iter_mut().find(|x| x.id == a.id) {
                    *x = Faehigkeit { id: a.id.clone(), gruppe: a.gruppe.clone(), gewirkt: a.gewirkt.clone(), begrenzungen: if f.begrenzungen.is_empty() { a.begrenzungen.clone() } else { f.begrenzungen.clone() }, felder: a.felder.iter().chain(&f.felder).map(|(k, w)| (k.clone(), w.clone())).collect(), ..f.clone() };
                }
                heisst.insert(f.id.clone(), a.id);
            }
            ("excel" | "beide", _) => {
                let id = frisch(&f.id);
                aus.faehigkeiten.push(Faehigkeit { id: id.clone(), ..f.clone() });
                heisst.insert(f.id.clone(), id);
            }
            _ => {}
        }
    }
    for (s, f, da) in b.formen() {
        let mut eigene = |f: &Stufe, id: String| {
            let mut f = Stufe { id, ..f.clone() };
            for x in &mut f.faehigkeiten {
                let id = frisch(&x.id);
                heisst.insert(std::mem::replace(&mut x.id, id.clone()), id);
            }
            f
        };
        match (will("form", &f.id), da) {
            ("excel", Some(a)) => {
                let neu = Stufe { geschafft: a.geschafft, vorlage: a.vorlage.clone(), ..eigene(f, a.id.clone()) };
                if let Some(x) = aus.seiten.iter_mut().flat_map(|s| &mut s.stufen).find(|x| x.id == a.id) {
                    *x = neu;
                }
            }
            ("excel" | "beide", _) => {
                let form = eigene(f, String::new());
                let (seite, stufe) = (frisch(&s.id), frisch(&f.id));
                aus.seiten.push(crate::bogen::Seite { id: seite, stufen: vec![Stufe { id: stufe, ..form }], ..s.clone() });
            }
            _ => {}
        }
    }
    for s in neu.schutz.iter().filter(|s| will("schutz", &s.id) == "excel") {
        aus.schutz.push(crate::bogen::Schutz { id: frisch(&s.id), ..s.clone() });
    }
    for g in neu.vorraete.iter().filter(|g| will("geld", &g.id) == "excel") {
        aus.setze_muenzen(&g.id["geld:".len()..], g.aktuell.unwrap_or_default());
    }
    for s in neu.seiten.iter().filter(|s| s.art != "form" && will("seite", &s.id) == "excel") {
        if let Some(m) = neu.mappen.iter().find(|m| m.id == s.mappe).filter(|m| !aus.mappen.iter().any(|x| x.id == m.id)) {
            aus.mappen.push(m.clone());
        }
        let titel = if aus.seiten.iter().any(|x| x.titel == s.titel) { format!("{} (neu gelesen)", s.titel) } else { s.titel.clone() };
        aus.seiten.push(crate::bogen::Seite { id: frisch(&s.id), titel, ..s.clone() });
    }
    for p in neu.pruefliste.iter().filter(|p| will("pruef", &p.id) == "excel") {
        let zu = if p.zu.is_empty() { String::new() } else if let Some(z) = heisst.get(&p.zu) { z.clone() } else { continue };
        aus.pruefliste.push(crate::bogen::Pruefpunkt { id: frisch(&p.id), zu, ..p.clone() });
    }
    // Erst jetzt, denn beides hängt davon ab, was sonst noch dazukam.
    for id in schilde {
        ordne_schild_ein(r, &mut aus, &id);
    }
    let gewollt: Vec<Altvorteil> = vorteile.iter().filter(|v| will("vorteil", &v.probe) == "excel").cloned().collect();
    trage_vorteile_nach(r, &mut aus, &gewollt);
    aus
}
