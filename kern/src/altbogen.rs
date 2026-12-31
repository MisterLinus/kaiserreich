//! Liest einen alten Charakterbogen aus einer Excel-Datei (0.6.4).
//!
//! Gesucht wird nach der Beschriftung, nicht nach der Zelle: Was in den
//! Regeln einen Namen hat, findet sich unter diesem Namen oder einem der
//! `andere_namen`. Zahlen kommen als übernommene Werte in den Bogen und
//! gelten statt der Rechnung. Was die Regeln nicht kennen, bleibt als eigener
//! Eintrag stehen. Zauber, Inventar und Notizen liest `listen` (0.6.6).
//!
//! Die Datei wird nur gelesen.

#[path = "altbogen_listen.rs"]
mod listen;
#[path = "altbogen_dazu.rs"]
mod dazu;
#[path = "altbogen_abgleich.rs"]
pub mod abgleich;

pub use dazu::{Altvorteil, VORTEILE, ordne_schild_ein, trage_vorteile_nach};

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};

use quick_xml::events::{BytesStart, Event};
use serde::Serialize;
use zip::ZipArchive;

use crate::bogen::{Aufstieg, Bogen, Faehigkeit, Gegenstand, Pruefpunkt, Uebernommen, Vorrat, Wahl};
use crate::bruch::Bruch;
use crate::fehler::{Ergebnis, Fehler};
use crate::regelwerk::{Eintrag, Regelwerk};

/// Größer ist kein Bogen, auch nicht mit Bildern.
pub const GROESSTE_DATEI: u64 = 60 * 1024 * 1024;
/// So groß darf ein Teil der Datei ausgepackt werden.
const GROESSTER_TEIL: u64 = 64 * 1024 * 1024;

fn unlesbar(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: format!("Diese Datei lässt sich nicht einlesen: {grund}") }
}

// ---------- Die Datei ----------

#[derive(Debug, Clone, PartialEq)]
struct Zelle {
    text: String,
    /// Statt eines Werts steht dort ein Fehler der Tabelle.
    fehler: bool,
    /// Die Aktionsart, für die ihre Farbe steht (0.6.6).
    slot: Option<&'static str>,
    durch: bool,
    /// Excel hat daraus ein Datum gemacht. `text` ist wieder „5/5“.
    datum: bool,
    /// Bis wohin die Zelle reicht, wenn sie mit anderen verbunden ist.
    bis: Stelle,
}

type Stelle = (u32, u32);

struct Blatt {
    name: String,
    zellen: BTreeMap<Stelle, Zelle>,
}

fn teil(zip: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Ergebnis<Option<String>> {
    let f = match zip.by_name(name) {
        Ok(f) => f,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(_) => return Err(unlesbar("Sie ist beschädigt.")),
    };
    let mut aus = Vec::new();
    f.take(GROESSTER_TEIL + 1).read_to_end(&mut aus).map_err(|_| unlesbar("Sie ist beschädigt."))?;
    if aus.len() as u64 > GROESSTER_TEIL {
        return Err(unlesbar("Sie ist zu groß."));
    }
    String::from_utf8(aus).map(Some).map_err(|_| unlesbar("Ihre Schrift ist unbekannt."))
}

fn angabe(e: &BytesStart, name: &str) -> Option<String> {
    e.attributes().flatten().find(|a| a.key.local_name().as_ref() == name).and_then(|a| a.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok()).map(|v| v.into_owned())
}

/// Geht durch ein XML. `tu` bekommt jeden Anfang, jedes Ende und jeden Text.
enum Schritt<'a> {
    Auf(&'a BytesStart<'a>),
    Zu(&'a str),
    Text(&'a str),
}

fn gehe_durch(xml: &str, mut tu: impl FnMut(Schritt)) -> Ergebnis<()> {
    let mut leser = quick_xml::Reader::from_str(xml);
    loop {
        match leser.read_event().map_err(|_| unlesbar("Sie ist beschädigt."))? {
            Event::Start(e) => tu(Schritt::Auf(&e)),
            Event::Empty(e) => {
                tu(Schritt::Auf(&e));
                tu(Schritt::Zu(e.local_name().as_ref()));
            }
            Event::End(e) => tu(Schritt::Zu(e.local_name().as_ref())),
            Event::Text(t) => tu(Schritt::Text(&t)),
            Event::CData(t) => tu(Schritt::Text(&t)),
            Event::GeneralRef(r) => {
                let zeichen = r.resolve_char_ref().ok().flatten().or(match &*r {
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "amp" => Some('&'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => None,
                });
                if let Some(z) = zeichen {
                    tu(Schritt::Text(z.encode_utf8(&mut [0; 4])));
                }
            }
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

/// Die gemeinsamen Texte. Ein Text kann aus mehreren Stücken bestehen.
fn texte(xml: &str) -> Ergebnis<Vec<String>> {
    let mut aus = Vec::new();
    let (mut drin, mut laut) = (false, false);
    gehe_durch(xml, |s| match s {
        Schritt::Auf(e) => match e.local_name().as_ref() {
            "si" => aus.push(String::new()),
            "t" => drin = true,
            // Aussprachehilfen gehören nicht zum Text.
            "rPh" => laut = true,
            _ => {}
        },
        Schritt::Zu("t") => drin = false,
        Schritt::Zu("rPh") => laut = false,
        Schritt::Text(t) if drin && !laut => {
            if let Some(x) = aus.last_mut() {
                x.push_str(t);
            }
        }
        _ => {}
    })?;
    Ok(aus)
}

/// „C12“ ist Zeile 12, Spalte 3.
fn stelle(r: &str) -> Option<Stelle> {
    let n = r.find(|c: char| c.is_ascii_digit())?;
    let spalte = r[..n].bytes().try_fold(0u32, |s, b| b.is_ascii_uppercase().then(|| s.checked_mul(26)?.checked_add(u32::from(b - b'A') + 1)).flatten())?;
    Some((r[n..].parse().ok()?, spalte))
}

fn feld((zeile, mut spalte): Stelle) -> String {
    let mut s = String::new();
    while spalte > 0 {
        s.insert(0, char::from(b'A' + ((spalte - 1) % 26) as u8));
        spalte = (spalte - 1) / 26;
    }
    format!("{s}{zeile}")
}

fn zellen(xml: &str, texte: &[String], formate: &[listen::Format]) -> Ergebnis<BTreeMap<Stelle, Zelle>> {
    let mut aus: BTreeMap<Stelle, Zelle> = BTreeMap::new();
    let mut ort: Option<Stelle> = None;
    let (mut art, mut roh, mut drin) = (String::new(), String::new(), false);
    let mut format = listen::Format::default();
    gehe_durch(xml, |s| match s {
        Schritt::Auf(e) => match e.local_name().as_ref() {
            "c" => {
                ort = angabe(e, "r").and_then(|r| stelle(&r));
                art = angabe(e, "t").unwrap_or_default();
                format = angabe(e, "s").and_then(|s| formate.get(s.parse::<usize>().ok()?).copied()).unwrap_or_default();
                roh.clear();
            }
            "v" | "t" => drin = true,
            // Steht hinter allen Zellen.
            "mergeCell" => {
                if let Some((von, bis)) = angabe(e, "ref").as_deref().and_then(|r| r.split_once(':')).and_then(|(a, b)| stelle(a).zip(stelle(b)))
                    && let Some(z) = aus.get_mut(&von)
                {
                    z.bis = bis;
                }
            }
            _ => {}
        },
        Schritt::Text(t) if drin => roh.push_str(t),
        Schritt::Zu("v" | "t") => drin = false,
        Schritt::Zu("c") => {
            let Some(o) = ort.take() else { return };
            let tag = Some(&roh).filter(|_| format.datum && matches!(art.as_str(), "" | "n")).and_then(|r| listen::datum(r.trim().parse().ok()?));
            let text = match art.as_str() {
                _ if let Some((t, m, _)) = tag => format!("{t}/{m}"),
                "s" => roh.trim().parse::<usize>().ok().and_then(|n| texte.get(n)).cloned().unwrap_or_default(),
                "" | "n" => roh.trim().parse::<f64>().map_or_else(|_| roh.clone(), |z| ((z * 100.0).round() / 100.0).to_string()),
                _ => roh.clone(),
            };
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if !text.is_empty() {
                aus.insert(o, Zelle { text, fehler: art == "e", slot: format.slot, durch: format.durch, datum: tag.is_some(), bis: o });
            }
        }
        _ => {}
    })?;
    Ok(aus)
}

fn blaetter(bytes: &[u8]) -> Ergebnis<Vec<Blatt>> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(|_| unlesbar("Es ist keine Excel-Datei (.xlsx)."))?;
    let mappe = teil(&mut zip, "xl/workbook.xml")?.ok_or_else(|| unlesbar("Es ist keine Excel-Datei (.xlsx)."))?;
    let wege = teil(&mut zip, "xl/_rels/workbook.xml.rels")?.unwrap_or_default();
    let mut ziele = BTreeMap::new();
    gehe_durch(&wege, |s| {
        if let Schritt::Auf(e) = s
            && let (Some(id), Some(ziel)) = (angabe(e, "Id"), angabe(e, "Target"))
        {
            let ziel = ziel.strip_prefix('/').map_or_else(|| format!("xl/{ziel}"), String::from);
            ziele.insert(id, ziel);
        }
    })?;
    let mut namen = Vec::new();
    gehe_durch(&mappe, |s| {
        if let Schritt::Auf(e) = s
            && e.local_name().as_ref() == "sheet"
            && let (Some(name), Some(id)) = (angabe(e, "name"), angabe(e, "id"))
        {
            namen.push((name, id));
        }
    })?;
    let texte = teil(&mut zip, "xl/sharedStrings.xml")?.map_or_else(|| Ok(Vec::new()), |x| texte(&x))?;
    let formate = teil(&mut zip, "xl/styles.xml")?.map_or_else(|| Ok(Vec::new()), |x| {
        let farben = teil(&mut zip, "xl/theme/theme1.xml")?.map_or_else(|| Ok(Vec::new()), |t| listen::themenfarben(&t))?;
        listen::formate(&x, &farben)
    })?;
    let mut aus = Vec::new();
    for (name, id) in namen {
        let Some(xml) = ziele.get(&id).map(|z| teil(&mut zip, z)).transpose()?.flatten() else { continue };
        aus.push(Blatt { name, zellen: zellen(&xml, &texte, &formate)? });
    }
    Ok(aus)
}

// ---------- Der Bogen ----------

/// Eine Zeile der Vorschau.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zeile {
    pub gruppe: String,
    pub name: String,
    pub wert: String,
    /// Wo es in der Datei steht, etwa `C12`.
    pub feld: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vorschau {
    pub datei: String,
    /// Das Blatt, von dem alles stammt.
    pub blatt: String,
    pub bogen: Bogen,
    pub erkannt: Vec<Zeile>,
    /// Gefunden, aber nicht in den Regeln oder ohne lesbare Zahl.
    pub unklar: Vec<Zeile>,
    /// Blätter mit abgeschriebenen Regeln. Nur sie kommen nicht mit.
    pub andere_blaetter: Vec<String>,
    /// Was neben den Proben an Vorteilen steht (0.6.22).
    pub vorteile: Vec<Altvorteil>,
}

/// Ohne Doppelpunkt, Klammern und Groß- und Kleinschreibung.
fn schlicht(s: &str) -> String {
    let mut tief = 0;
    let ohne: String = s
        .chars()
        .filter(|c| {
            match c {
                '(' => tief += 1,
                ')' => {
                    tief = (tief - 1).max(0);
                    return false;
                }
                _ => {}
            }
            tief == 0
        })
        .collect();
    ohne.trim().trim_end_matches(':').split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Die Zahl am Anfang: „30ft.“ ist 30, „40(45)ft.“ ist 40.
fn zahl(z: &Zelle) -> Option<Bruch> {
    if z.fehler {
        return None;
    }
    let t = z.text.trim();
    let (minus, t) = t.strip_prefix(['-', '−']).map_or((1, t), |r| (-1, r));
    let ende = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
    let ganz: i64 = t[..ende].parse().ok()?;
    let nach = t[ende..].strip_prefix(['.', ',']).unwrap_or_default();
    let nach = &nach[..nach.find(|c: char| !c.is_ascii_digit()).unwrap_or(nach.len()).min(2)];
    let teiler = 10i64.pow(nach.len() as u32);
    Bruch::neu(minus * (ganz.checked_mul(teiler)? + nach.parse::<i64>().unwrap_or(0)), teiler)
}

const LEER: &str = "ist leer";

struct Leser<'a> {
    r: &'a Regelwerk,
    z: &'a BTreeMap<Stelle, Zelle>,
    datei: &'a str,
    benutzt: BTreeSet<Stelle>,
    bogen: Bogen,
    erkannt: Vec<Zeile>,
    unklar: Vec<Zeile>,
    vorteile: Vec<Altvorteil>,
    /// Die Attacke je Waffe, bis die Waffen feststehen.
    treffer: Vec<dazu::Treffer>,
}

fn zeile(gruppe: &str, name: impl Into<String>, wert: impl Into<String>, ort: Stelle) -> Zeile {
    Zeile { gruppe: gruppe.into(), name: name.into(), wert: wert.into(), feld: feld(ort) }
}

fn heisst(e: &Eintrag, name: &str) -> bool {
    !name.is_empty() && (schlicht(&e.name) == name || e.andere_namen.iter().any(|n| schlicht(n) == name))
}

/// „Axt, Beil“ sind zwei. Ein Komma in Klammern oder in „0,5“ trennt nicht,
/// und ein ganzer Satz bleibt einer.
fn getrennt(t: &str) -> Vec<&str> {
    if t.split_whitespace().count() > 6 {
        return vec![t.trim()];
    }
    let mut tief = 0;
    let mut von = 0;
    let mut aus = Vec::new();
    for (i, c) in t.char_indices() {
        tief += i32::from(c == '(') - i32::from(c == ')');
        let zahl = t[..i].ends_with(|c: char| c.is_ascii_digit()) && t[i + c.len_utf8()..].starts_with(|c: char| c.is_ascii_digit());
        if c == ',' && tief == 0 && !zahl {
            aus.push(&t[von..i]);
            von = i + 1;
        }
    }
    aus.push(&t[von..]);
    aus.into_iter().map(str::trim).filter(|t| !t.is_empty()).collect()
}

fn rechts((r, c): Stelle) -> Stelle {
    (r, c + 1)
}

fn unten((r, c): Stelle) -> Stelle {
    (r + 1, c)
}

impl<'a> Leser<'a> {
    fn text(&self, o: Stelle) -> &'a str {
        self.z.get(&o).map_or("", |z| &z.text)
    }

    /// Eine Beschriftung mit etwas rechts daneben, sonst die erste ohne.
    fn suche(&self, namen: &[String]) -> Option<Stelle> {
        let mut da = self.z.iter().filter(|(o, z)| !self.benutzt.contains(o) && namen.contains(&schlicht(&z.text))).map(|(o, _)| *o);
        let erste = da.next()?;
        Some(std::iter::once(erste).chain(da).find(|o| !self.text(rechts(*o)).is_empty()).unwrap_or(erste))
    }

    fn finde(&self, liste: &'a str, name: &str) -> Option<&'a Eintrag> {
        let name = schlicht(name);
        self.r.liste(liste).find(|e| heisst(e, &name))
    }

    fn uebernimm(&mut self, ziel: &str, zahl: Option<Bruch>, text: &str, ort: Stelle) {
        self.bogen.uebernommen.push(Uebernommen { id: format!("alt-{ziel}"), ziel: ziel.into(), zahl, text: text.into(), quelle: format!("{}, Feld {}", self.datei, feld(ort)), ..Default::default() });
    }

    /// Liest die Zahl neben einer Beschriftung als übernommenen Wert.
    fn wert(&mut self, gruppe: &str, namen: &[String], anzeige: &str, ziel: &str, prozent: bool) {
        let Some(o) = self.suche(namen) else {
            self.unklar.push(Zeile { gruppe: gruppe.into(), name: anzeige.into(), wert: "steht nicht auf dem Blatt".into(), feld: String::new() });
            return;
        };
        let w = rechts(o);
        self.benutzt.extend([o, w]);
        let Some(z) = self.z.get(&w) else {
            self.unklar.push(zeile(gruppe, anzeige, LEER, w));
            return;
        };
        let Some(mut n) = zahl(z) else {
            self.unklar.push(zeile(gruppe, anzeige, format!("„{}“ ist keine Zahl", z.text), w));
            return;
        };
        if prozent && n > Bruch::NULL && n < Bruch::ganz(1) {
            n = n * Bruch::ganz(100);
        }
        self.uebernimm(ziel, Some(n), &z.text, w);
        self.erkannt.push(zeile(gruppe, anzeige, if prozent { format!("{} %", crate::rechner::dezimal(n)) } else { z.text.clone() }, w));
    }

    fn werte(&mut self) {
        let namen = |e: &Eintrag| std::iter::once(&e.name).chain(&e.andere_namen).map(|n| schlicht(n)).collect::<Vec<_>>();
        let r = self.r;
        for e in r.liste("grundwert") {
            self.wert("Grundwerte", &namen(e), &e.name, &e.id, false);
        }
        for v in r.liste("vorrat") {
            let mit = |vor: &str, nach: &str| namen(v).iter().map(|n| format!("{vor}{n}{nach}")).collect::<Vec<_>>();
            // Nicht jeder hat jeden Vorrat.
            if self.suche(&mit("max ", "")).is_none() {
                continue;
            }
            self.wert("Leben und Mana", &mit("max ", ""), &format!("{}, höchstens", v.name), &v.id, false);
            if self.suche(&mit("", " bei schlaf")).is_some() {
                self.wert("Leben und Mana", &mit("", " bei schlaf"), &format!("{} bei Schlaf", v.name), &format!("schlaf:{}", v.id), false);
            }
            if let Some(o) = self.suche(&mit("aktuelles ", ""))
                && let Some(n) = self.z.get(&rechts(o)).and_then(zahl)
            {
                self.benutzt.extend([o, rechts(o)]);
                self.erkannt.push(zeile("Leben und Mana", format!("{}, gerade", v.name), self.text(rechts(o)), rechts(o)));
                self.bogen.vorraete.push(Vorrat { id: v.id.clone(), aktuell: Some(n), ..Default::default() });
            }
        }
        for e in r.liste("wert").filter(|e| !e.id.starts_with("regeneration_")) {
            let ziel = if e.id == "waffenangriff" { "waffe:altwaffe" } else { &e.id };
            let vorher = self.bogen.uebernommen.len();
            self.wert("Kampfwerte und Übriges", &namen(e), &e.name, ziel, e.felder.get("Einheit").is_some_and(|x| x == "%"));
            if e.id == "waffenangriff" && self.bogen.uebernommen.len() > vorher {
                // Welche Waffe es war, steht im alten Bogen nur als Text.
                self.bogen.gegenstaende.push(Gegenstand { id: "altwaffe".into(), art: "waffe".into(), name: "Waffe aus dem alten Bogen".into(), angelegt: true, ..Default::default() });
            }
        }
    }

    /// Drei Spalten: Name, was gewürfelt wird, Punkte. Leer heißt null.
    fn proben(&mut self) {
        let koepfe: Vec<Stelle> = self.z.iter().filter(|(o, z)| o.1 > 1 && schlicht(&z.text) == "proben" && !self.text((o.0, o.1 - 1)).is_empty()).map(|(o, _)| *o).collect();
        let mut gefunden = BTreeSet::new();
        for kopf in koepfe {
            let Some(spalte) = (kopf.1 + 1..=kopf.1 + 3).find(|c| schlicht(self.text((kopf.0, *c))) == "punkte") else { continue };
            self.benutzt.extend((kopf.1 - 1..=spalte + 1).map(|c| (kopf.0, c)));
            let notiz = self.notizspalte(kopf.0, spalte);
            self.benutzt.extend(notiz.map(|c| (kopf.0, c)));
            let mut o = (kopf.0 + 1, kopf.1 - 1);
            while !self.text(o).is_empty() && !self.text(rechts(o)).is_empty() {
                let name = self.text(o);
                let p = (o.0, spalte);
                self.benutzt.extend([o, rechts(o), p]);
                let punkte = self.z.get(&p).map_or(Some(Bruch::NULL), zahl);
                match (self.finde("probe", name), punkte) {
                    (Some(e), Some(n)) if gefunden.insert(e.id.clone()) => {
                        self.uebernimm(&e.id, Some(n), self.text(p), p);
                        self.erkannt.push(zeile("Proben", &e.name, crate::rechner::dezimal(n), p));
                        let v = notiz.map(|c| (o.0, c));
                        if let Some((v, wert)) = v.and_then(|v| Some((v, dazu::vorteilswort(self.text(v))?))) {
                            self.benutzt.insert(v);
                            self.erkannt.push(zeile("Vorteile auf Proben", &e.name, self.text(v), v));
                            self.vorteile.push(Altvorteil { probe: e.id.clone(), wert, feld: feld(v) });
                        }
                    }
                    (e, _) => {
                        let steht = Some(self.text(p)).filter(|t| !t.is_empty()).unwrap_or("0");
                        self.unklar.push(zeile("Proben", name, format!("{}, dort steht {steht}", if e.is_some() { "nicht lesbar oder doppelt" } else { "nicht in den Regeln" }), p));
                    }
                }
                o = unten(o);
            }
        }
        for e in self.r.liste("probe").filter(|e| !gefunden.contains(&e.id)) {
            self.unklar.push(Zeile { gruppe: "Proben".into(), name: e.name.clone(), wert: "steht nicht auf dem Blatt".into(), feld: String::new() });
        }
    }

    fn waehle(&mut self, art: &str, liste: &'a str, titel: &str, name: &str, ort: Stelle) {
        let e = self.finde(liste, name);
        let vorlage = e.map(|e| e.id.clone()).unwrap_or_default();
        if e.is_some() && self.bogen.wahl.iter().any(|w| w.art == art && w.vorlage == vorlage) {
            return;
        }
        let id = if vorlage.is_empty() { format!("{art}-{}-{}", feld(ort), self.bogen.wahl.len()) } else { format!("{art}-{vorlage}") };
        self.bogen.wahl.push(Wahl { id, art: art.into(), vorlage, name: if e.is_some() { String::new() } else { name.into() }, ..Default::default() });
        match e {
            Some(e) => self.erkannt.push(zeile(titel, &e.name, "", ort)),
            None => self.unklar.push(zeile(titel, name, "nicht in den Regeln, steht als eigener Eintrag im Bogen", ort)),
        }
    }

    fn kopf(&mut self) {
        let neben = |s: &mut Self, namen: &[&str]| -> Option<(String, Stelle)> {
            let o = s.suche(&namen.iter().map(|n| (*n).to_string()).collect::<Vec<_>>())?;
            let w = rechts(o);
            s.benutzt.extend([o, w]);
            Some((s.text(w).to_string(), w)).filter(|(t, _)| t.chars().any(char::is_alphanumeric))
        };
        if let Some((t, o)) = neben(self, &["name"]) {
            self.erkannt.push(zeile("Kopf", "Name", &t, o));
            self.bogen.name = t;
        }
        match neben(self, &["level", "stufe"]) {
            Some((t, o)) if t.parse::<u32>().is_ok_and(|n| n <= 1000) => {
                let level = t.parse().unwrap_or(0);
                self.erkannt.push(zeile("Kopf", "Level", &t, o));
                self.bogen.aufstiege.push(Aufstieg { id: format!("stufe-{level}"), level, notiz: format!("Aus {}", self.datei), ..Default::default() });
            }
            Some((t, o)) => self.unklar.push(zeile("Kopf", "Level", format!("„{t}“ ist keine Zahl"), o)),
            None => self.unklar.push(Zeile { gruppe: "Kopf".into(), name: "Level".into(), wert: "steht nicht auf dem Blatt".into(), feld: String::new() }),
        }
        if let Some((t, o)) = neben(self, &["rasse", "volk"]) {
            self.waehle("volk", "volk", "Volk", &t, o);
        }
        for (art, titel, namen) in [("unterklasse", "Klasse", ["klasse"]), ("nebenunterklasse", "Nebenklasse", ["nebenklasse"])] {
            if let Some((t, o)) = neben(self, &namen) {
                // „Klasse – Unterklasse“, auch mit kurzem Strich: Gewählt wird die Unterklasse.
                let name = t.replace(" - ", "–").rsplit(['–', '—']).next().unwrap_or(&t).trim().to_string();
                self.waehle(art, "unterklasse", titel, &name, o);
            }
        }
    }

    /// Eine Überschrift, unter der Namen stehen.
    fn unter(&self, namen: &[&str]) -> Option<Stelle> {
        self.z.iter().find(|(_, z)| namen.contains(&schlicht(&z.text).replace(" / ", "/").as_str())).map(|(o, _)| *o)
    }

    fn listen(&mut self) {
        if let Some(kopf) = self.unter(&["geübte waffen"]) {
            self.benutzt.insert(kopf);
            let mut o = rechts(kopf);
            while !self.text(o).is_empty() {
                self.benutzt.insert(o);
                for t in getrennt(self.text(o)) {
                    self.waehle("geuebt", "waffe", "Geübte Waffen", t, o);
                }
                o = rechts(o);
            }
        }
        if let Some(kopf) = self.unter(&["eigenschaften/origin", "eigenschaften/origins", "eigenschaften", "eigenschaften/herkunft"]) {
            self.benutzt.insert(kopf);
            let mut o = unten(kopf);
            while !self.text(o).is_empty() || !self.text(rechts(o)).is_empty() {
                for x in [o, rechts(o)] {
                    let t = self.text(x);
                    if t.is_empty() {
                        continue;
                    }
                    self.benutzt.insert(x);
                    for t in getrennt(t) {
                        let name = t.rsplit(':').next().unwrap_or(t).trim();
                        let art = if self.finde("herkunft", name).is_some() || name != t { "herkunft" } else { "eigenschaft" };
                        self.waehle(art, art, "Eigenschaften und Herkunft", name, x);
                    }
                }
                o = unten(o);
            }
        }
        if let Some(kopf) = self.unter(&["kampfkunst", "kampfkünste"]) {
            self.benutzt.extend((0..3).map(|n| (kopf.0, kopf.1 + n)));
            let mut o = unten(kopf);
            let mut gesehen = BTreeSet::new();
            // Manche Zeile hat keinen Typ, dann ist sie wenigstens farbig.
            while !self.text(o).is_empty() && (!self.text(rechts(o)).is_empty() || self.z[&o].slot.is_some()) {
                let name = self.text(o);
                let felder: Vec<Stelle> = (0..3).map(|n| (o.0, o.1 + n)).collect();
                self.benutzt.extend(&felder);
                if gesehen.insert(schlicht(name)) {
                    if self.finde("kampfkunst", name).is_some() {
                        self.waehle("kampfkunst", "kampfkunst", "Kampfkünste", name, o);
                    } else {
                        let mut text = felder[1..].iter().map(|f| self.text(*f)).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(": ");
                        let slot = felder.iter().find_map(|f| self.z.get(f)?.slot);
                        let mut frage = String::from("Steht nicht in den Regeln, im Bogen ist sie eine eigene.");
                        if slot.is_none() {
                            frage += " Sie hat noch keine Aktionsart.";
                        }
                        if felder.iter().any(|f| self.z.get(f).is_some_and(|z| z.durch)) {
                            frage += " Im alten Bogen ist sie durchgestrichen.";
                            text = format!("Im alten Bogen durchgestrichen.\n{text}");
                        }
                        let id = format!("alt-{}", feld(o));
                        self.punkt("Kampfkünste", name, frage, "", o, &id);
                        self.bogen.faehigkeiten.push(Faehigkeit { id, art: "kampfkunst".into(), name: name.into(), text, aktionsarten: slot.map(String::from).into_iter().collect(), ..Default::default() });
                    }
                }
                o = unten(o);
            }
        }
    }
}

/// Liest eine Excel-Datei. Geschrieben wird nichts.
pub fn lies(r: &Regelwerk, bytes: &[u8], datei: &str) -> Ergebnis<Vorschau> {
    let alle = blaetter(bytes)?;
    let treffer = |b: &Blatt| r.liste("grundwert").filter(|e| b.zellen.values().any(|z| heisst(e, &schlicht(&z.text)))).count();
    let blatt = alle.iter().rev().max_by_key(|b| treffer(b)).filter(|b| treffer(b) >= 3).ok_or_else(|| unlesbar("Auf keinem Blatt stehen Grundwerte, wie sie in den Regeln heißen."))?;
    let mut l = Leser { r, z: &blatt.zellen, datei, benutzt: BTreeSet::new(), bogen: Bogen::neu(""), erkannt: Vec::new(), unklar: Vec::new(), vorteile: Vec::new(), treffer: Vec::new() };
    l.kopf();
    // Erst die Proben: Eine heißt vielleicht wie ein Wert.
    l.proben();
    l.werte();
    l.listen();
    l.skills();
    l.form();
    l.artefakte();
    l.abwehrzaehler();
    l.listen_dazu();
    l.ausruestung();
    l.bogen.regeln.satz = crate::regelwerk::GRUNDSATZ.into();
    let andere_blaetter = l.notizen(blatt, &alle);
    // Was gar nicht dastand, muss auch niemand klären.
    for x in l.unklar.clone().into_iter().filter(|x| !x.feld.is_empty() && x.wert != LEER) {
        l.bogen.pruefliste.push(Pruefpunkt { id: format!("pruef-{}", l.bogen.pruefliste.len() + 1), gruppe: x.gruppe, name: x.name, frage: x.wert, feld: x.feld, ..Default::default() });
    }
    l.schliesse_vorteile_ab();
    Ok(Vorschau { datei: datei.into(), blatt: blatt.name.clone(), bogen: l.bogen, erkannt: l.erkannt, unklar: l.unklar, andere_blaetter, vorteile: l.vorteile })
}

/// Zieht übernommene Werte bei einem Aufstieg oder dessen Rücknahme mit, ebenso
/// wenn Ausrüstung an- oder abgelegt wird, die schon da war, um
/// genau das, was die Rechnung davor und danach unterscheidet. Geänderte Regeln
/// zählen so nicht mit: Gerechnet wird beides mit denselben.
pub fn fuehre_mit(r: &Regelwerk, alt: &Bogen, neu: &Bogen) -> Bogen {
    let level = |b: &Bogen| b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0);
    let mut neu = neu.clone();
    let umgelegt = neu.gegenstaende.iter().any(|g| !g.vorlage.is_empty() && alt.gegenstaende.iter().any(|a| a.id == g.id && a.vorlage == g.vorlage && a.angelegt != g.angelegt));
    // Punkte in Proben und Skills aus Besonderheiten wirken auch dazwischen (0.6.21).
    let besondere = |b: &Bogen| b.wahl.iter().filter(|w| !w.besonderheit.is_empty()).map(|w| w.vorlage.clone()).collect::<std::collections::BTreeSet<_>>();
    let nur_dazwischen = level(alt) == level(&neu) && !umgelegt;
    if neu.uebernommen.is_empty() || (nur_dazwischen && alt.proben == neu.proben && besondere(alt) == besondere(&neu)) {
        return neu;
    }
    // Alles andere an diesem Schritt zählt wie bisher nicht mit.
    let danach = if nur_dazwischen {
        let wahl = alt.wahl.iter().filter(|w| w.besonderheit.is_empty()).chain(neu.wahl.iter().filter(|w| !w.besonderheit.is_empty())).cloned().collect();
        Bogen { proben: neu.proben.clone(), wahl, ..alt.clone() }
    } else {
        neu.clone()
    };
    let nur_punkte = nur_dazwischen && besondere(alt) == besondere(&neu);
    let rang = |ziel: &str| match r.eintraege.iter().find(|e| e.id == ziel).map(|e| e.liste.as_str()) {
        Some("grundwert") => 0,
        Some("probe") => 1,
        _ if ziel.starts_with("schlaf:") => 3,
        _ => 2,
    };
    for stufe in 0..4 {
        // Was darauf aufbaut, rechnet schon mit dem Mitgezogenen.
        // Besonderheiten und Formen kommen erst auf die fertige Zahl und bleiben hier draußen.
        let ohne = |b: &Bogen| {
            let mut b = ohne_obendrauf(b);
            b.uebernommen.retain(|u| rang(&u.ziel) < stufe);
            b
        };
        let beide = |ziel: Option<&str>| {
            // Kommt Ausrüstung bei diesem Wert ohnehin obendrauf, zieht sie ihn nicht noch einmal mit (0.6.22).
            let ohne = |b: &Bogen| {
                let mut b = ohne(b);
                let gilt = |id: &str, z: &str| neu.gegenstaende.iter().chain(&alt.gegenstaende).any(|g| g.id == id && g.regeln_obendrauf.iter().any(|x| schlafziel(x) == z));
                b.gegenstaende.retain(|g| ziel.is_none_or(|z| !gilt(&g.id, z)));
                b
            };
            (crate::rechner::rechne(r, &ohne(alt)), crate::rechner::rechne(r, &ohne(&Bogen { uebernommen: neu.uebernommen.clone(), ..danach.clone() })))
        };
        let gewoehnlich = beide(None);
        let eigene: BTreeMap<String, _> = neu.gegenstaende.iter().chain(&alt.gegenstaende).flat_map(|g| &g.regeln_obendrauf).map(|z| schlafziel(z)).filter(|z| rang(z) == stufe).map(|z| { let b = beide(Some(&z)); (z, b) }).collect();
        for u in neu.uebernommen.iter_mut().filter(|u| rang(&u.ziel) == stufe) {
            // Von Hand geändert ist geändert.
            if alt.uebernommen.iter().find(|a| a.ziel == u.ziel).is_none_or(|a| a.zahl != u.zahl) {
                continue;
            }
            let wert = |e: &crate::rechner::Rechnung| e.wert(&u.ziel).map(|w| w.zahl).or_else(|| e.proben.iter().find(|p| p.id == u.ziel).map(|p| p.punkte));
            let (vorher, nachher) = eigene.get(&u.ziel).unwrap_or(&gewoehnlich);
            if let (Some(z), Some(a), Some(n)) = (u.zahl, wert(vorher), wert(nachher)) {
                let mut zahl = Bruch::neu(n - a, 1).and_then(|d| z.plus(d)).unwrap_or(z);
                // Punkte aus der Zeit vor 0.6.21 hoben die alte Zahl nie. Wer sie
                // zurücknimmt, landet deshalb nicht unter ihr (0.6.22).
                if stufe == 1 && nur_punkte && zahl < z {
                    if let Ok(alte) = u.text.trim().replace(',', ".").parse::<Bruch>() {
                        zahl = zahl.max(alte.min(z));
                    }
                }
                u.zahl = Some(zahl);
            }
        }
    }
    neu
}

/// Prozente beim Schlaf ändern an einem alten Bogen die Zahl beim Schlaf.
fn schlafziel(ziel: &str) -> String {
    ziel.strip_prefix("regeneration_").map_or_else(|| ziel.to_string(), |v| format!("schlaf:{v}"))
}

/// Der Bogen ohne das, was auf eine alte Zahl beim Schlaf obendrauf kommt
/// (0.6.22). Besonderheiten von früher bleiben: Sie zählten dort nie, und die
/// Zahl soll sich durch ein Update nicht ändern.
pub(crate) fn ohne_schlafboni(b: &Bogen, ziel: &str) -> Bogen {
    let mut o = ohne_obendrauf(b);
    o.abweichungen = b.abweichungen.iter().filter(|a| !a.obendrauf).cloned().collect();
    for g in o.gegenstaende.iter_mut().filter(|g| g.regeln_obendrauf.iter().any(|z| z == ziel)) {
        g.vorlage.clear();
        g.art.clear();
    }
    o
}

/// Das Level, auf dem ein Bogen aus einer alten Datei eingelesen wurde
/// (0.6.12). Bis dorthin gilt sein Stand als gegeben: Die Level davor hat
/// niemand einzeln eingetragen. Sind sie alle nachgetragen, gilt das nicht mehr.
pub fn startstand(b: &Bogen) -> Option<u32> {
    if b.uebernommen.is_empty() {
        return None;
    }
    let start = b.aufstiege.iter().filter(|a| a.notiz.starts_with("Aus ")).map(|a| a.level).max()?;
    let fehlt = (1..start).any(|l| !b.aufstiege.iter().any(|a| a.level == l));
    let leer = b.aufstiege.iter().any(|a| a.level == start && a.gewaehlt.is_empty());
    (fehlt || leer || start == 0).then_some(start)
}

/// Der Bogen ohne das, was erst auf eine übernommene Zahl daraufkommt: ohne
/// seine Besonderheiten (0.6.6), die Werte seiner Formen und alles, was
/// `obendrauf` gilt (0.6.22).
pub(crate) fn ohne_obendrauf(b: &Bogen) -> Bogen {
    let mut b = b.clone();
    b.abweichungen.retain(|a| a.besonderheit.is_empty() && !a.obendrauf);
    for s in &mut b.seiten {
        let form = s.art == "form";
        for x in &mut s.stufen {
            x.wirkung.retain(|a| !form && !a.obendrauf);
            x.deckel_plus = 0;
        }
    }
    b.gegenstaende.iter_mut().map(|g| &mut g.wirkung).chain(b.begleiter.iter_mut().map(|x| &mut x.wirkung)).for_each(|w| w.retain(|a| !a.obendrauf));
    b
}

#[cfg(test)]
#[path = "altbogen_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "altbogen_dazu_tests.rs"]
mod dazu_tests;
