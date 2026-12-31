//! Was seit 0.6.22 aus einem alten Bogen dazukommt: Skills, Vorteile der
//! Proben, Artefakte, Kleidung und eine zweite Form.
//!
//! Wie überall beim Einlesen gilt: Verstanden wird nur, was eindeutig dasteht.
//! Alles andere steht wörtlich in der Beschreibung oder auf der Prüfliste.

use super::{Leser, Stelle, feld, heisst, rechts, schlicht, unten, zahl, zeile};
use crate::bogen::{Abweichung, Begrenzung, Bogen, Faehigkeit, Gegenstand, Kosten, Pruefpunkt, Seite, Stufe};
use crate::bruch::Bruch;
use crate::regelwerk::{Eintrag, Regelwerk};
use serde::{Deserialize, Serialize};

pub(super) const KLEIDUNG: &str = "Kleidung";
const ARTEFAKTE: &str = "Artefakte";
const CRIT: &str = "Kann critten";
const RUESTUNG: &str = "ruestung";
const MAGIERUESTUNG: &str = "magieruestung";
const PARADE: &str = "pa";
/// Zu dieser Besonderheit gehören die Vorteile, die nur im alten Bogen stehen.
pub const VORTEILE: &str = "alt-vorteile";

/// Ein Vorteil, der im alten Bogen neben einer Probe steht. Unter null ein Nachteil.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Altvorteil {
    pub probe: String,
    pub wert: i64,
    pub feld: String,
}

/// „Vorteil“, „Vorteil x2“, „2x Nachteil“.
pub(super) fn vorteilswort(text: &str) -> Option<i64> {
    let t = schlicht(text);
    let mut n = 0;
    let mut mal = 1;
    for w in t.split_whitespace() {
        match w {
            "vorteil" | "vorteile" if n == 0 => n = 1,
            "nachteil" | "nachteile" if n == 0 => n = -1,
            "x2" | "2x" | "doppelter" | "2" | "x" => mal = if w == "x" { mal } else { 2 },
            "x1" | "1x" | "1" => {}
            _ => return None,
        }
    }
    (n != 0).then_some(n * mal)
}

/// Alle Zahlen vor einem Wort, etwa `15` vor `ft`.
fn zahl_vor<'t>(text: &'t str, wort: &str) -> Option<&'t str> {
    let klein = text.to_lowercase();
    // Umlaute ändern beim Kleinschreiben ihre Länge nicht, sonst passt die Stelle nicht mehr.
    if klein.len() != text.len() {
        return None;
    }
    klein.match_indices(wort).find_map(|(i, _)| {
        let vor = text.get(..i)?.trim_end();
        let von = vor.rfind(|c: char| !c.is_ascii_digit()).map_or(0, |p| p + vor[p..].chars().next().map_or(1, char::len_utf8));
        (von < vor.len()).then(|| &vor[von..])
    })
}

/// Der erste Schaden in einem Text: `4W10+22`.
fn schaden_in(text: &str) -> Option<String> {
    text.split(|c: char| c.is_whitespace() || matches!(c, ',' | '(' | ')' | ';')).find_map(|t| {
        let t = t.trim_end_matches(['.', ':', '*']);
        let (a, b) = t.split_once(['W', 'w'])?;
        let n = b.find(|c: char| !c.is_ascii_digit()).unwrap_or(b.len());
        let rest = &b[n..];
        (!a.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && n > 0 && (rest.is_empty() || rest.starts_with(['+', '-']) && rest[1..].chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | ',')))).then(|| t.to_string())
    })
}

/// „12% Rüstung“, „8 % Magierüstung“: Kennung des Werts und die Zahl.
fn ruestung_in(text: &str) -> Option<(&'static str, i32)> {
    let (n, rest) = text.split_once('%')?;
    let n = n.trim().trim_start_matches('+').parse().ok()?;
    match schlicht(rest).as_str() {
        "rüstung" | "rüstungswert" | "rw" => Some((RUESTUNG, n)),
        "magierüstung" | "magische rüstung" | "magischer rüstungswert" | "mrw" => Some((MAGIERUESTUNG, n)),
        _ => None,
    }
}

/// Ob ein Name dieses Wort enthält, allein und nicht als Teil eines anderen.
fn nennt(name: &str, wort: &str) -> bool {
    !wort.is_empty() && schlicht(name).split(|c: char| !c.is_alphanumeric()).any(|w| w == wort)
}

/// Das eine Ding der Regeln, das im Namen steckt. Passen zwei, ist es keines.
fn vorlage_in<'r>(r: &'r Regelwerk, liste: &'r str, name: &str) -> Option<&'r Eintrag> {
    let mut da = r.liste(liste).filter(|e| heisst(e, &schlicht(name)) || nennt(name, &schlicht(&e.name)));
    da.next().filter(|_| da.next().is_none())
}

fn plus(id: String, ziel: &str, wert: Bruch, grund: &str) -> Abweichung {
    Abweichung { id, ziel: ziel.into(), art: "plus".into(), wert, grund: grund.into(), ..Default::default() }
}

impl Leser<'_> {
    /// Was in einer Spalte der Proben unter „Notizen“ steht. Zurück kommt die Spalte.
    pub(super) fn notizspalte(&self, kopf: u32, ab: u32) -> Option<u32> {
        (ab + 1..=ab + 3).find(|c| schlicht(self.text((kopf, *c))) == "notizen")
    }

    /// „SKILLS“, darunter je Zeile „Name: was er tut“.
    pub(super) fn skills(&mut self) {
        let Some(kopf) = self.unter(&["skills", "skill"]) else { return };
        self.benutzt.insert(kopf);
        let mut o = unten(kopf);
        while !self.text(o).is_empty() {
            let voll = self.text(o);
            let (name, text) = voll.split_once(':').map_or((voll, ""), |(n, t)| (n.trim(), t.trim()));
            self.benutzt.insert(o);
            self.waehle("skill", "skill", "Skills", name, o);
            if let Some(w) = self.bogen.wahl.last_mut().filter(|w| w.art == "skill" && w.vorlage.is_empty() && w.name == name) {
                w.text = text.into();
            } else if let Some(e) = self.erkannt.last_mut().filter(|e| e.gruppe == "Skills" && e.feld == feld(o)) {
                e.wert = text.into();
            }
            o = unten(o);
        }
    }

    /// „1. Artefakt“, rechts daneben der Name und was es kann.
    pub(super) fn artefakte(&mut self) {
        let ist = |t: &str| t.split_once('.').is_some_and(|(n, rest)| !n.is_empty() && n.trim().chars().all(|c| c.is_ascii_digit()) && { let r = schlicht(rest); r.starts_with("art") && r.ends_with("fakt") });
        let orte: Vec<Stelle> = self.z.iter().filter(|(o, z)| !self.benutzt.contains(o) && ist(&z.text)).map(|(o, _)| *o).collect();
        for o in orte {
            let (n, t) = (rechts(o), rechts(rechts(o)));
            self.benutzt.insert(o);
            if self.text(n).is_empty() {
                continue;
            }
            let (name, text) = (self.text(n), self.text(t));
            self.benutzt.extend([n, t]);
            self.erkannt.push(zeile(ARTEFAKTE, name, text, n));
            self.bogen.gegenstaende.push(Gegenstand { id: format!("alt-{}", feld(n)), art: "gegenstand".into(), name: name.into(), text: text.into(), anzahl: Bruch::ganz(1), angelegt: true, ordner: ARTEFAKTE.into(), ..Default::default() });
        }
    }

    /// Eine zweite Form: ihr Name, was sie ändert, und unter „In der Form
    /// verfügbar“ ihre Fähigkeiten.
    pub(super) fn form(&mut self) {
        let Some(liste) = self.unter(&["in der form verfügbar"]) else { return };
        let Some(waehrend) = self.z.iter().find(|(o, z)| o.1 == liste.1 && o.0 < liste.0 && schlicht(&z.text).starts_with("während man in der form")).map(|(o, _)| *o) else { return };
        let Some(kopf) = (waehrend.0.saturating_sub(3)..waehrend.0).rev().map(|r| (r, liste.1)).find(|o| !self.text(*o).is_empty()) else { return };
        let titel = self.text(kopf).trim_end_matches(':').trim().to_string();
        let mut form = Stufe { id: format!("alt-form-{}", feld(kopf)), titel: titel.clone(), ..Default::default() };
        let mut text = Vec::new();
        let mut kopfvorrat: Option<&Eintrag> = None;
        let daneben = |o: &Stelle| (liste.1..liste.1 + 8).contains(&o.1);
        let zellen: Vec<Stelle> = self.z.keys().filter(|o| (kopf.0..liste.0).contains(&o.0) && daneben(o) && !self.benutzt.contains(o)).copied().collect();
        self.benutzt.extend(zellen.iter().copied().chain([liste]));
        let r = self.r;
        for o in zellen.into_iter().filter(|o| *o != kopf && *o != waehrend) {
            let t = self.text(o);
            let klein = schlicht(t);
            let id = format!("alt-{}", feld(o));
            let vorn = klein.strip_prefix('+').and_then(|x| { let n = x.find(|c: char| !c.is_ascii_digit())?; Some((x[..n].parse::<i32>().ok()?, x[n..].trim())) });
            let tagesvorrat = klein.strip_suffix("/ tag").or(klein.strip_suffix("/tag")).or(klein.strip_suffix("pro tag")).and_then(|x| { let (n, name) = x.trim().split_once(' ')?; Some((n.parse::<i32>().ok()?, r.liste("vorrat").find(|v| heisst(v, name.trim()))?)) });
            let dazu = |form: &mut Stufe, ziele: Vec<&str>, n: i32| {
                for z in ziele {
                    form.wirkung.push(Abweichung { zeitweilig: true, obendrauf: true, ..plus(format!("{id}-{z}"), z, Bruch::ganz(n), &titel) });
                }
            };
            match vorn {
                Some((n, "auf kampfwerte" | "auf alle kampfwerte" | "kampfwerte")) => {
                    dazu(&mut form, r.liste("wert").filter(|e| e.gruppe == "kampfwert").map(|e| e.id.as_str()).collect(), n);
                    form.deckel_plus = 1;
                    self.punkt("Formen", &titel, "Ob die Form auch die Obergrenze der Kampfwerte hebt, steht nicht in der Tabelle. Eingetragen ist 1 höher.".into(), t, o, "");
                }
                Some((n, "auf grundwerte" | "auf alle grundwerte" | "grundwerte")) => dazu(&mut form, r.liste("grundwert").map(|e| e.id.as_str()).collect(), n),
                Some((n, "ft movement" | "ft. movement" | "ft bewegung" | "ft. bewegung")) if r.eintrag("bewegung").is_some() => dazu(&mut form, vec!["bewegung"], n),
                _ if matches!(klein.as_str(), "halber manaverbrauch" | "halbe manakosten" | "halber mana verbrauch") => form.kosten_mal = Bruch::neu(1, 2),
                _ => match tagesvorrat {
                    Some((n, v)) => {
                        form.wirkung.push(Abweichung { id: format!("{id}-{}", v.id), ziel: v.id.clone(), art: "setzt".into(), wert: Bruch::ganz(n), grund: titel.clone(), zeitweilig: true, obendrauf: true, ..Default::default() });
                        form.nach_schlaf_voll.push(v.id.clone());
                        kopfvorrat = Some(v);
                    }
                    None => text.push(t.to_string()),
                },
            }
        }
        let mut o = unten(liste);
        while !self.text(o).is_empty() {
            let felder: Vec<Stelle> = self.z.keys().filter(|x| x.0 == o.0 && daneben(x) && !self.benutzt.contains(x)).copied().collect();
            self.benutzt.extend(&felder);
            let f = self.formfaehigkeit(&felder, kopfvorrat);
            self.erkannt.push(zeile("Formen", format!("{titel}: {}", f.name), &f.text, o));
            form.faehigkeiten.push(f);
            o = unten(o);
        }
        form.text = text.join("\n");
        self.erkannt.push(zeile("Formen", &titel, format!("{} Werte, {} Fähigkeiten", form.wirkung.len(), form.faehigkeiten.len()), kopf));
        self.bogen.seiten.push(Seite { id: format!("alt-formen-{}", feld(kopf)), art: "form".into(), titel, stufen: vec![form], ..Default::default() });
    }

    fn formfaehigkeit(&mut self, felder: &[Stelle], vorrat: Option<&Eintrag>) -> Faehigkeit {
        let name = self.text(felder[0]).trim().trim_end_matches(':').trim().to_string();
        let mut f = Faehigkeit { id: format!("alt-{}", feld(felder[0])), art: "eigen".into(), name: name.clone(), ..Default::default() };
        f.aktionsarten = felder.iter().find_map(|o| self.z.get(o)?.slot).map(String::from).into_iter().collect();
        let mut text = Vec::new();
        for (i, o) in felder[1..].iter().enumerate() {
            let t = self.text(*o);
            let (n, wort) = t.split_once(' ').unwrap_or((t, ""));
            // „25 DM“ und „10 DM / R“ sind Kosten, gleich hinter dem Namen.
            let kuerzel = wort.split(|c: char| !c.is_alphabetic()).next().unwrap_or_default().to_lowercase();
            let woraus = self.r.liste("vorrat").find(|v| heisst(v, &kuerzel)).or(vorrat.filter(|v| !kuerzel.is_empty() && kuerzel.chars().count() <= 3 && v.name.to_lowercase().chars().next() == kuerzel.chars().next()));
            if let (0, Ok(n), Some(v)) = (i, n.parse::<i32>(), woraus) {
                f.kosten.push(Kosten { vorrat: v.id.clone(), menge: Bruch::ganz(n), ..Default::default() });
                // Mehr als Zahl und Vorrat, etwa „je Runde“, bleibt lesbar.
                if schlicht(wort) != kuerzel && !heisst(v, &schlicht(wort)) {
                    text.push(format!("Kosten: {t}"));
                }
            } else {
                text.push(t.to_string());
            }
        }
        f.text = text.join("\n");
        if let Some(s) = schaden_in(&f.text) {
            f.felder.insert("Schaden".into(), s);
        }
        if let Some(n) = zahl_vor(&f.text, "ft") {
            f.felder.insert("Reichweite".into(), format!("{n} ft"));
        }
        for (wort, je) in [("x/runde", "runde"), ("x/kampf", "kampf"), ("x/tag", "tag")] {
            if let Some(n) = zahl_vor(&f.text.replace(" / ", "/").replace("/ ", "/"), wort).and_then(|n| n.parse().ok()) {
                f.begrenzungen.push(Begrenzung { je: je.into(), anzahl: n, ..Default::default() });
            }
        }
        if f.aktionsarten.is_empty() {
            self.punkt("Formen", &name, "Sie hat noch keine Aktionsart.".into(), "", felder[0], &f.id);
        }
        f
    }

    /// Zählt der alte Bogen Paraden mit, sind seine Zahlen gerade verringert.
    pub(super) fn abwehrzaehler(&mut self) {
        let Some(o) = self.z.iter().find(|(_, z)| { let t = schlicht(&z.text); t.contains("counter") && (t.contains("parry") || t.contains("dodge") || t.contains("parade")) }).map(|(o, _)| *o) else { return };
        let Some((w, n)) = (o.1 + 1..=o.1 + 4).map(|c| (o.0, c)).find_map(|w| Some((w, zahl(self.z.get(&w)?)?))) else { return };
        self.benutzt.extend([o, w]);
        self.erkannt.push(zeile("Kampfwerte und Übriges", self.text(o).trim_end_matches(':'), self.text(w), w));
        if n != Bruch::NULL {
            let (name, wert) = (self.text(o).trim_end_matches(':').to_string(), self.text(w).to_string());
            self.punkt("Kampfwerte und Übriges", &name, format!("Er steht auf {wert}, nicht auf 0. Parade und Ausweichen sind in der Tabelle deshalb zu niedrig. Stell ihn dort auf 0 und lies neu ein, oder trag beide Werte von Hand ein."), &wert, w, "");
        }
    }

    /// Räumt nach dem Inventar auf: Waffen bekommen ihre Attacke und ihre
    /// Regeln, Kleidung ihre Rüstung, und was zweimal dasteht, kommt einmal.
    pub(super) fn ausruestung(&mut self) {
        let r = self.r;
        let deckel = r.eintrag("waffenangriff").and_then(|e| e.deckel);
        for (id, n, text, ort) in std::mem::take(&mut self.treffer) {
            let Some(g) = self.bogen.gegenstaende.iter_mut().find(|g| g.id == id) else { continue };
            g.angelegt = true;
            // Die Tabelle rechnet über die Obergrenze hinaus, gespielt wird mit ihr.
            let gilt = deckel.filter(|d| n > *d).unwrap_or(n);
            let name = g.name.clone();
            let ziel = format!("waffe:{id}");
            self.uebernimm(&ziel, Some(gilt), &text, ort);
            self.erkannt.push(zeile("Waffen", format!("{name}: Attacke"), if gilt == n { text } else { format!("{text}, wegen der Obergrenze {gilt}") }, ort));
        }
        for g in self.bogen.gegenstaende.iter_mut().filter(|g| g.art == "waffe" && g.vorlage.is_empty() && g.id != "altwaffe") {
            if let Some(e) = vorlage_in(r, "waffe", &g.name) {
                g.vorlage.clone_from(&e.id);
            }
            if let Some(s) = g.felder.get_mut("Schaden").filter(|s| s.contains('*')) {
                *s = s.replace('*', "");
                crit(&mut g.text);
            }
        }
        let (kleidung, mut andere): (Vec<Gegenstand>, Vec<Gegenstand>) = std::mem::take(&mut self.bogen.gegenstaende).into_iter().partition(|g| g.ordner == KLEIDUNG);
        let mut getragen = false;
        for mut g in kleidung {
            if let Some(w) = andere.iter_mut().find(|w| w.art == "waffe" && schlicht(&w.name) == schlicht(&g.name)) {
                if g.text.contains('*') {
                    crit(&mut w.text);
                }
                let ohne = g.text.replace('*', "");
                if !ohne.is_empty() && w.felder.get("Schaden").is_none_or(|s| *s != ohne) && !w.text.contains(&ohne) {
                    w.text = format!("{}\nIn der Kleiderliste steht: {}", w.text, g.text).trim().into();
                }
                continue;
            }
            let werte: Vec<_> = g.text.lines().filter_map(ruestung_in).filter(|(id, _)| r.eintrag(id).is_some()).collect();
            if let Some(e) = vorlage_in(r, "schild", &g.name) {
                g.art = "schild".into();
                g.vorlage.clone_from(&e.id);
                g.angelegt = !andere.iter().any(|x: &Gegenstand| x.art == "schild" && x.angelegt);
            } else if !werte.is_empty() {
                if let Some(e) = vorlage_in(r, "ruestung", &g.name) {
                    g.vorlage.clone_from(&e.id);
                }
                g.art = if getragen { "gegenstand" } else { "ruestung" }.into();
                g.angelegt = true;
                getragen = true;
            }
            for (ziel, n) in werte {
                // Was die Vorlage schon gibt, zählt nur im Unterschied.
                let da = r.eintrag(&g.vorlage).map_or(Bruch::NULL, |e| e.wirkungen.iter().filter(|w| w.ziel == ziel && w.art == "plus").fold(Bruch::NULL, |s, w| s + w.wert));
                let grund = if da == Bruch::NULL { format!("{n} % aus dem alten Bogen") } else { format!("{n} % aus dem alten Bogen, nicht {da} %") };
                if Bruch::ganz(n) != da {
                    g.wirkung.push(plus(format!("{}-{ziel}", g.id), ziel, Bruch::ganz(n) - da, &grund));
                }
            }
            andere.push(g);
        }
        self.bogen.gegenstaende = andere;
    }
}

impl Leser<'_> {
    /// Ganz zuletzt, wenn alles andere am Bogen steht: Schild und Vorteile.
    pub(super) fn schliesse_vorteile_ab(&mut self) {
        let schilde: Vec<String> = self.bogen.gegenstaende.iter().filter(|g| g.art == "schild" && g.angelegt && !g.vorlage.is_empty()).map(|g| g.id.clone()).collect();
        for id in schilde {
            ordne_schild_ein(self.r, &mut self.bogen, &id);
        }
        trage_vorteile_nach(self.r, &mut self.bogen, &self.vorteile);
        let da = crate::rechner::rechne(self.r, &self.bogen);
        for v in &self.vorteile {
            if let Some(p) = da.proben.iter().find(|p| p.id == v.probe && p.vorteil != v.wert) {
                let wort = |n: i64| match n { 0 => "nichts", 1 => "Vorteil", -1 => "Nachteil", n if n > 0 => "doppelter Vorteil", _ => "doppelter Nachteil" };
                let frage = format!("Im alten Bogen steht: {}. Nach den Regeln ist es: {}. Es gelten die Regeln.", wort(v.wert), wort(p.vorteil));
                let id = format!("pruef-{}", self.bogen.pruefliste.len() + 1);
                self.bogen.pruefliste.push(Pruefpunkt { id, gruppe: "Proben".into(), name: p.name.clone(), frage, feld: v.feld.clone(), ..Default::default() });
            }
        }
    }
}

fn crit(text: &mut String) {
    if !text.to_lowercase().contains("crit") {
        *text = format!("{text}\n{CRIT}").trim().into();
    }
}

/// Trägt nach, was an Vorteilen im alten Bogen steht und weder Klasse, Volk,
/// Skill noch Eigenschaft schon geben. Doppelt wird nichts.
pub fn trage_vorteile_nach(r: &Regelwerk, b: &mut Bogen, soll: &[Altvorteil]) {
    let da = crate::rechner::rechne(r, b);
    for s in soll {
        let Some(p) = da.proben.iter().find(|p| p.id == s.probe) else { continue };
        let fehlt = s.wert - p.vorteil;
        if fehlt == 0 || fehlt.signum() != s.wert.signum() {
            continue;
        }
        let id = format!("alt-vorteil-{}", s.probe);
        b.abweichungen.retain(|a| a.id != id);
        b.abweichungen.push(Abweichung { id, ziel: s.probe.clone(), art: if fehlt > 0 { "vorteil" } else { "nachteil" }.into(), wert: Bruch::ganz(fehlt.unsigned_abs() as i32), grund: "Vorteile aus dem alten Bogen".into(), besonderheit: VORTEILE.into(), ..Default::default() });
    }
}

/// Ob ein Schild schon in der Parade aus dem alten Bogen steckt, verrät die
/// Rechnung: Passt sie nur ohne den Schild, kommt er obendrauf.
pub fn ordne_schild_ein(r: &Regelwerk, b: &mut Bogen, id: &str) {
    let Some(alt) = b.uebernommen.iter().find(|u| u.ziel == PARADE).and_then(|u| u.zahl) else { return };
    let mut ohne = super::ohne_obendrauf(b);
    ohne.uebernommen.retain(|u| u.ziel != PARADE);
    let rechne = |b: &Bogen| crate::rechner::rechne(r, b).wert(PARADE).map(|w| w.zahl);
    for g in &mut ohne.gegenstaende {
        g.angelegt = g.id == id || g.angelegt && g.art != "schild";
        g.regeln_obendrauf.clear();
    }
    let mit = rechne(&ohne);
    ohne.gegenstaende.retain(|g| g.id != id);
    let ohne = rechne(&ohne);
    let Some(g) = b.gegenstaende.iter_mut().find(|g| g.id == id) else { return };
    g.regeln_obendrauf.retain(|z| z != PARADE);
    let alt = alt.gerundet();
    if mit == ohne || mit == Some(alt) {
        return;
    }
    if ohne == Some(alt) {
        g.regeln_obendrauf.push(PARADE.into());
        return;
    }
    let name = g.name.clone();
    let frage = format!("Ob die alte Parade {alt} den Schild schon enthält, lässt sich nicht nachrechnen. Eingetragen ist: ja. Stimmt das nicht, nimm am Schild das Häkchen „steckt schon in der alten Zahl“ weg.");
    b.pruefliste.push(Pruefpunkt { id: format!("pruef-schild-{id}"), gruppe: KLEIDUNG.into(), name, frage, zu: id.into(), ..Default::default() });
}

// Für die Nachbarn, die dieselben Zeilen bauen.
pub(super) type Treffer = (String, Bruch, String, Stelle);
