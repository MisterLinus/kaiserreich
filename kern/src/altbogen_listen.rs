//! Was ein alter Bogen außer seinen Zahlen enthält (0.6.6): Zauber, eigene
//! Kampfkünste, Inventar, Geld, Resistenzen und die Seiten daneben.
//!
//! Nichts geht still verloren: Was keinen Platz findet, wird zu einer Notiz
//! „Nicht zugeordnet“, und was nur vermutet ist, steht auf der Prüfliste.

use std::collections::{BTreeMap, BTreeSet};

use super::{Blatt, Leser, Stelle, Zeile, Zelle, feld, heisst, rechts, schlicht, unten, zahl, zeile};
use crate::bogen::{Faehigkeit, Gegenstand, Kosten, Mappe, Pruefpunkt, Schutz, Seite, Vorrat};
use crate::bruch::Bruch;
use crate::regelwerk::{Eintrag, Regelwerk};

/// Unter diesem Feld nennt ein Element die Wörter, an denen man es erkennt.
pub const STICHWORTE: &str = "Stichworte";
/// Der eigene Name eines Elements, das dafür Platz lässt. Kennt auch `faehigkeit.ts`.
/// Wie eine Aktionsart in einem Satz heißt.
fn slotname(id: &str) -> &str {
    match id {
        "haupt" => "Hauptaktion",
        "neben" => "Nebenaktion",
        "schnell" => "Schnelle Aktion",
        "reaktiv" => "Reaktivaktion",
        x => x,
    }
}

const ELEMENTTEXT: &str = "Elementname";
const DURCHGESTRICHEN: &str = "Im alten Bogen durchgestrichen.";
const MAPPE: &str = "alter-bogen";
/// So weit reicht eine Tabelle höchstens nach rechts.
const HOECHSTENS_SPALTEN: u32 = 8;

/// Überschriften, unter denen Gegenstände stehen: Wort, Ordner, Art.
const LAGER: [(&str, &str, &str); 19] = [
    ("inventar", "Inventar", ""),
    ("stuff", "Inventar", ""),
    ("ausrüstung", "Ausrüstung", ""),
    ("besondere gegenstände", "Besondere Gegenstände", ""),
    ("kartentasche", "Karten", ""),
    ("sachen zum verkaufen", "Zum Verkaufen", ""),
    ("edelsteine", "Edelsteine", ""),
    ("nahrung", "Verbrauchsgüter", ""),
    ("consumable", "Verbrauchsgüter", ""),
    ("consumables", "Verbrauchsgüter", ""),
    ("verbrauchsgüter", "Verbrauchsgüter", ""),
    ("tränke", "Verbrauchsgüter", "trank"),
    ("heilitems", "Verbrauchsgüter", ""),
    ("waffen", "Waffen", "waffe"),
    ("rüstungen", "Rüstungen und Artefakte", ""),
    ("artefakte", "Rüstungen und Artefakte", ""),
    ("rüstungen/artefakte", "Rüstungen und Artefakte", ""),
    ("rüstung/kleidung/waffen", super::dazu::KLEIDUNG, ""),
    ("kleidung", super::dazu::KLEIDUNG, ""),
];
/// Beschriftungen einer Spalte, keine eigene Liste.
const SPALTEN: [&str; 20] =
    ["menge", "anzahl", "anzahl / wirkung", "effekt", "effekte", "haupteffekt", "weiteres", "wirkung", "rw", "rüstung", "dmg", "schaden", "reichweite", "tohit", "name", "wert", "typ", "mana", "kosten", "notizen"];
/// Seiten mit abgeschriebenen Regeln. Die stehen längst im Regelwerk.
const REGELSEITEN: [&str; 9] = ["regeln", "klassen", "rassen", "völker", "level", "kampfkünste", "kombination", "waffen", "eigenschaften"];

pub(super) fn ist_regelseite(name: &str) -> bool {
    let n = name.to_lowercase();
    REGELSEITEN.iter().any(|w| n.contains(w))
}

fn lager(text: &str) -> Option<(&'static str, &'static str)> {
    let t = schlicht(text).replace(" / ", "/");
    // „Invenntar“ kommt vor.
    let t = if t.starts_with("inve") && t.ends_with("tar") { "inventar" } else { &t };
    LAGER.iter().find(|(w, ..)| *w == t).map(|(_, ordner, art)| (*ordner, *art))
}

fn ist_spalte(text: &str) -> bool {
    SPALTEN.contains(&schlicht(text).as_str())
}

/// Nur eine Beschriftung, die zeigt, was darunter oder daneben steht.
#[cfg(test)]
pub(super) fn ist_beschriftung(text: &str) -> bool {
    let t = schlicht(text);
    lager(text).is_some() || ist_spalte(text) || ["resistenz", "immunität", "schwäche", "proben", "punkte", "zauber", "geübte", "eigenschaften", "kampfkunst", "klasse", "nebenklasse", "rasse", "max", "aktuelles", "saft bei"].iter().any(|w| t.starts_with(w))
}

/// Alle Zahlen eines Preises, größte zuerst. „200 / 100 / 75“ sind drei.
fn preise(text: &str) -> Vec<i32> {
    let mut aus: Vec<i32> = text.split(|c: char| !c.is_ascii_digit()).filter_map(|t| t.parse().ok()).collect();
    aus.sort_unstable_by(|a, b| b.cmp(a));
    aus.dedup();
    aus
}

/// „40“, „8 / 4 / 3“, „20 Mana“, „X Leben“, „2W6+8 Leben“: ein Preis.
fn ist_preis(text: &str) -> bool {
    let mut woerter = 0;
    let ziffern = text.chars().any(|c| c.is_ascii_digit()) || text.trim_start().starts_with(['X', 'x']);
    for w in text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty() && !matches!(*w, "W" | "w" | "X" | "x")) {
        woerter += 1;
        if w.chars().count() > 14 {
            return false;
        }
    }
    ziffern && woerter <= 1 && text.chars().count() <= 24
}

/// „3x Fackel“ sind drei Fackeln.
fn stueck(text: &str) -> Option<(i32, &str)> {
    let ende = text.find(|c: char| !c.is_ascii_digit())?;
    let n = text[..ende].parse().ok()?;
    let rest = text[ende..].trim_start().strip_prefix(['x', 'X'])?;
    let rest = rest.strip_prefix(' ').map(str::trim).filter(|r| !r.is_empty())?;
    Some((n, rest))
}

/// Ein langer Text als Name wird gekürzt, der ganze steht dann im Text.
fn kurz(text: &str) -> Option<String> {
    (text.chars().count() > 80).then(|| {
        let vorn: String = text.chars().take(60).collect();
        format!("{} …", vorn.rsplit_once(' ').map_or(vorn.as_str(), |(v, _)| v))
    })
}

/// Welches Element, das Wort dafür und ob es sicher ist.
struct Vermutung<'a> {
    element: &'a Eintrag,
    wort: String,
    sicher: bool,
    /// Der Text nennt ein anderes Element als der Name (0.6.22).
    text_sagt: Option<&'a str>,
}

fn element<'a>(r: &'a Regelwerk, name: &str, text: &str) -> Option<Vermutung<'a>> {
    let (name, text) = (name.to_lowercase(), text.to_lowercase());
    let beginnt = |t: &str, w: &str| t.match_indices(w).any(|(i, _)| !t[..i].chars().next_back().is_some_and(char::is_alphabetic));
    // Je Element das beste Zeichen: im Namen drei, als Schadensart zwei, sonst eins.
    let mut treffer: Vec<(u8, usize, Vermutung)> = Vec::new();
    let mut im_text: Vec<&Eintrag> = Vec::new();
    for e in r.liste("element") {
        let worte = std::iter::once(e.name.as_str()).chain(e.felder.get(STICHWORTE).into_iter().flat_map(|w| w.split(','))).map(str::trim).filter(|w| !w.is_empty());
        let worte: Vec<&str> = worte.collect();
        if worte.iter().map(|w| w.to_lowercase()).any(|k| k.chars().count() > 3 && beginnt(&text, &k)) {
            im_text.push(e);
        }
        let bestes = worte
            .into_iter()
            .filter_map(|w| {
                let k = w.to_lowercase();
                let punkte = if name.contains(&k) && (beginnt(&name, &k) || k.chars().count() > 4) { 3 } else if text.contains(&format!("{k}schaden")) || text.contains(&format!("{k}er schaden")) { 2 } else { u8::from(beginnt(&text, &k)) };
                (punkte > 0).then_some((punkte, k.chars().count(), w))
            })
            .max_by_key(|(p, l, _)| (*p, *l));
        if let Some((p, l, w)) = bestes {
            treffer.push((p, l, Vermutung { element: e, wort: w.into(), sicher: false, text_sagt: None }));
        }
    }
    treffer.sort_by_key(|(p, l, _)| std::cmp::Reverse((*p, *l)));
    let eindeutig = treffer.first().is_some_and(|a| a.0 >= 2 && treffer.get(1).is_none_or(|b| b.0 < 2));
    treffer.into_iter().next().map(|(p, _, v)| {
        // Verwandte Elemente widersprechen sich nicht.
        let verwandt = |a: &Eintrag, b: &Eintrag| a.bezug.contains(&b.id) || b.bezug.contains(&a.id);
        let anders = if p == 3 && !im_text.iter().any(|e| e.id == v.element.id) { im_text.iter().find(|e| !verwandt(e, v.element)).map(|e| e.name.as_str()) } else { None };
        Vermutung { sicher: eindeutig && anders.is_none(), text_sagt: anders, ..v }
    })
}

impl<'a> Leser<'a> {
    fn frei(&self, o: Stelle) -> bool {
        self.z.contains_key(&o) && !self.benutzt.contains(&o)
    }

    pub(super) fn punkt(&mut self, gruppe: &str, name: &str, frage: String, wert: &str, ort: Stelle, zu: &str) {
        self.bogen.pruefliste.push(Pruefpunkt { id: format!("pruef-{}", self.bogen.pruefliste.len() + 1), gruppe: gruppe.into(), name: name.into(), frage, wert: wert.into(), feld: feld(ort), zu: zu.into(), ..Default::default() });
    }

    /// Resistenzen, Immunitäten und Schwächen: „Resistenz 2“, daneben was.
    fn schutz(&mut self) {
        let orte: Vec<(Stelle, &str)> = self
            .z
            .iter()
            .filter(|(o, _)| !self.benutzt.contains(o))
            .filter_map(|(o, z)| {
                let t = schlicht(&z.text);
                let wort = t.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ');
                let art = match wort {
                    "resistenz" | "resistenzen" => "resistenz",
                    "immunität" | "immunitäten" => "immunitaet",
                    "schwäche" | "schwächen" => "schwaeche",
                    _ => return None,
                };
                Some((*o, art))
            })
            .collect();
        for (o, art) in orte {
            let w = rechts(o);
            // Nur mit Nummer ist die leere Beschriftung eine aus der Vorlage.
            let nummer = self.text(o).chars().any(|c| c.is_ascii_digit());
            if !self.frei(w) {
                if nummer {
                    self.benutzt.insert(o);
                }
                continue;
            }
            if orte_enthaelt_wort(self.text(w)) {
                continue;
            }
            self.benutzt.extend([o, w]);
            let gruppe = match art {
                "resistenz" => "Resistenzen",
                "immunitaet" => "Immunitäten",
                _ => "Schwächen",
            };
            for (n, t) in self.text(w).split(['/', '|', ',', '&']).map(str::trim).filter(|t| !t.is_empty()).enumerate() {
                self.bogen.schutz.push(Schutz { id: format!("alt-{}-{n}", feld(w)), art: art.into(), name: t.into(), ..Default::default() });
                self.erkannt.push(zeile(gruppe, t, "", w));
            }
        }
    }

    /// Die Kombinationsklasse ergibt sich aus Klasse und Nebenklasse.
    fn kombination(&mut self) {
        let Some(o) = self.suche(&["kombinationsklasse".into(), "kombination".into()]) else { return };
        let w = rechts(o);
        self.benutzt.extend([o, w]);
        let name = self.text(w);
        if !name.chars().any(char::is_alphanumeric) {
            return;
        }
        // Der Bezug nennt Klassen, gewählt sind Unterklassen.
        let gewaehlt = |k: &str| self.bogen.wahl.iter().any(|x| x.vorlage == k || self.r.liste("unterklasse").any(|u| u.id == x.vorlage && u.bezug.iter().any(|b| b == k)));
        match self.finde("kombination", name) {
            Some(e) if e.bezug.iter().all(|k| gewaehlt(k)) => self.erkannt.push(zeile("Kopf", "Kombinationsklasse", &e.name, w)),
            e => {
                let grund = if e.is_some() { "Passt nicht zu Klasse und Nebenklasse. Die App leitet sie aus beiden ab." } else { "Steht nicht in den Regeln. Die App leitet sie aus Klasse und Nebenklasse ab." };
                self.unklar.push(zeile("Kombinationsklasse", name, grund, w));
            }
        }
    }

    /// Münzen: der Name, darunter oder davor die Zahl.
    fn geld(&mut self) {
        let mut summe: BTreeMap<String, Bruch> = BTreeMap::new();
        let mut merke = |id: &str, n: Bruch| {
            let s = summe.entry(id.into()).or_insert(Bruch::NULL);
            *s = s.plus(n).unwrap_or(*s);
        };
        let muenze = |t: &str| {
            let t = schlicht(t);
            self.r.liste("muenze").find(|e| heisst(e, &t) || t.strip_suffix("münzen").or(t.strip_suffix("münze")).is_some_and(|v| heisst(e, v.trim())))
        };
        let mut weg = Vec::new();
        let mut da = Vec::new();
        for (o, z) in self.z.iter().filter(|(o, _)| !self.benutzt.contains(o)) {
            let vorn = z.text.find(' ').and_then(|i| Some((z.text[..i].parse::<i32>().ok()?, z.text[i..].trim())));
            if let Some((n, e)) = vorn.and_then(|(n, t)| Some((n, muenze(t)?))) {
                merke(&e.id, Bruch::ganz(n));
                weg.push(*o);
                da.push((e.name.clone(), n.to_string(), *o));
            } else if let Some(e) = muenze(&z.text)
                && let Some(u) = self.z.get(&unten(*o)).filter(|u| u.text.parse::<f64>().is_ok())
                && let Some(n) = zahl(u)
            {
                merke(&e.id, n);
                weg.extend([*o, unten(*o)]);
                da.push((e.name.clone(), u.text.clone(), unten(*o)));
            }
        }
        // Eine einzelne Farbe mit Zahl darunter kann alles Mögliche sein.
        if da.len() < 2 {
            return;
        }
        if let Some(titel) = self.suche(&["geld".into()]) {
            weg.push(titel);
        }
        self.benutzt.extend(weg);
        for (name, wert, o) in da {
            self.erkannt.push(zeile("Geld", name, wert, o));
        }
        self.bogen.vorraete.extend(summe.into_iter().filter(|(_, n)| *n != Bruch::NULL).map(|(id, n)| Vorrat { id: format!("geld:{id}"), aktuell: Some(n), ..Default::default() }));
    }

    /// Findet Tabellen am Kopf „Mana“ oder „Kosten“. Einzelne Zeilen an Farbe
    /// und Preis kommen erst nach dem Inventar dran: Dort heißt eine Zahl Menge.
    fn zauber(&mut self) {
        let koepfe: Vec<Stelle> = self.z.iter().filter(|(o, z)| o.1 > 1 && !self.benutzt.contains(o) && matches!(schlicht(&z.text).as_str(), "mana" | "kosten")).map(|(o, _)| *o).collect();
        for k in koepfe {
            // Meist Name, Preis, Wirkung. Steht rechts vom Preis nichts, kommt er zuletzt.
            let (name, preis, wirkung) = if self.text(rechts(k)).is_empty() && k.1 > 2 && !self.text((k.0, k.1 - 2)).is_empty() { (k.1 - 2, k.1, k.1 - 1) } else { (k.1 - 1, k.1, k.1 + 1) };
            self.benutzt.extend([(k.0, name), (k.0, preis), (k.0, wirkung)]);
            let mut r = k.0 + 1;
            while self.frei((r, name)) || self.frei((r, wirkung)) {
                if self.frei((r, name)) && (self.frei((r, preis)) || self.frei((r, wirkung))) && lager(self.text((r, name))).is_none() {
                    self.ein_zauber((r, name), (r, preis), (r, wirkung));
                } else if !self.frei((r, name)) && !self.haenge_an((r, wirkung)) {
                    break;
                } else if self.frei((r, name)) {
                    break;
                }
                r += 1;
            }
        }
    }

    fn lose_zauber(&mut self) {
        let lose: Vec<Stelle> = self.z.iter().filter(|(_, z)| z.slot.is_some() && !ist_preis(&z.text)).map(|(o, _)| *o).collect();
        for o in lose {
            let (p, w) = (rechts(o), rechts(rechts(o)));
            if self.frei(o) && self.frei(p) && self.frei(w) && self.z[&p].slot.is_some() && ist_preis(self.text(p)) && self.nennt_vorrat(self.text(p)) && !ist_preis(self.text(w)) {
                self.ein_zauber(o, p, w);
            }
        }
    }

    /// „1 Rüstung“ ist kein Preis, „20 Mana“ und „20“ sind einer.
    fn nennt_vorrat(&self, text: &str) -> bool {
        let t = text.to_lowercase();
        let wort = t.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 1 && w != "lvl");
        !wort || self.r.liste("vorrat").any(|v| t.contains(&v.name.to_lowercase()))
    }

    /// Eine Zeile nur mit Wirkung gehört zum Zauber darüber.
    fn haenge_an(&mut self, o: Stelle) -> bool {
        let Some(f) = self.bogen.faehigkeiten.last_mut().filter(|f| f.art == "zauber") else { return false };
        f.text = format!("{}\n{}", f.text, self.z[&o].text);
        self.benutzt.insert(o);
        true
    }

    fn ein_zauber(&mut self, n: Stelle, p: Stelle, w: Stelle) {
        self.benutzt.extend([n, p, w]);
        let (name, preis, wirkung) = (self.text(n).trim_end_matches(':').trim(), self.text(p), self.text(w));
        let zelle = |o: Stelle| self.z.get(&o);
        let id = format!("alt-{}", feld(n));
        let slot = [n, p, w].iter().find_map(|o| zelle(*o)?.slot);
        let klein = preis.to_lowercase();
        let vorraete: Vec<&Eintrag> = self.r.liste("vorrat").collect();
        let genannt = vorraete.iter().filter(|v| klein.contains(&v.name.to_lowercase())).max_by_key(|v| v.name.len());
        let wuerfel = preis.split(|c: char| !c.is_ascii_alphanumeric()).any(|t| t.to_lowercase().split_once('w').is_some_and(|(a, b)| a.parse::<u32>().is_ok() && b.parse::<u32>().is_ok()));
        if wuerfel && genannt.is_none() {
            // „3W10+4“ kostet nichts, sondern ist der Schaden.
            self.erkannt.push(zeile("Eigene Fähigkeiten", name, preis, n));
            self.bogen.faehigkeiten.push(Faehigkeit { id: id.clone(), art: "eigen".into(), name: name.into(), text: wirkung.into(), aktionsarten: slot.map(String::from).into_iter().collect(), felder: [("Schaden".to_string(), preis.to_string())].into(), ..Default::default() });
            if slot.is_none() {
                self.punkt("Eigene Fähigkeiten", name, "Sie hat noch keine Aktionsart.".into(), preis, n, &id);
            }
            return;
        }
        let mut fragen: Vec<String> = Vec::new();
        let mut text = wirkung.to_string();
        let mut felder = BTreeMap::new();

        let bekannt = self.finde("zauber", name);
        // Was im Bogen steht, gilt. Weicht die Sammlung ab, fragt die Liste nach.
        let aktionsarten = match (slot, bekannt.map(|e| &e.aktionsarten).filter(|a| !a.is_empty())) {
            (Some(s), Some(a)) if !a.iter().any(|x| x == s) => {
                fragen.push(format!("In den Regeln steht {}.", a.iter().map(|x| slotname(x)).collect::<Vec<_>>().join(" und ")));
                vec![s.to_string()]
            }
            (_, Some(a)) => a.clone(),
            (Some(s), None) => vec![s.to_string()],
            (None, None) => {
                fragen.push("Die Zeile hat keine Farbe. Hauptaktion ist nur geraten.".into());
                vec!["haupt".into()]
            }
        };

        let vermutet = element(self.r, name, wirkung);
        let mut kennung = String::new();
        if let Some(e) = bekannt.filter(|e| !e.element.is_empty()) {
            kennung.clone_from(&e.element);
            felder.extend(e.felder.get(ELEMENTTEXT).map(|t| (ELEMENTTEXT.to_string(), t.clone())));
        } else if let Some(v) = &vermutet {
            kennung.clone_from(&v.element.id);
            if v.element.felder.contains_key("Freitext") && schlicht(&v.wort) != schlicht(&v.element.name) {
                felder.insert(ELEMENTTEXT.to_string(), v.wort.clone());
            }
            if !v.sicher {
                fragen.push(match v.text_sagt {
                    Some(t) => format!("Der Name spricht für das Element „{}“, der Text für „{t}“. Eingetragen ist „{}“.", v.element.name, v.element.name),
                    None => format!("Element nur vermutet, wegen „{}“.", v.wort),
                });
            }
        } else if self.r.liste("element").next().is_some() {
            fragen.push("Kein Element erkannt.".into());
        }

        // Der erste Vorrat, dessen Name dabeisteht, sonst Mana.
        let datum = zelle(p).is_some_and(|z| z.datum);
        let vorrat = genannt.or(vorraete.iter().find(|v| v.id == "mana"));
        let zahlen = preise(preis);
        let fremd = klein.split(|c: char| !c.is_alphabetic()).any(|x| x.len() > 1 && !vorraete.iter().any(|v| v.name.to_lowercase() == x));
        let mut kosten = Vec::new();
        let sonst = bekannt.and_then(|e| e.kosten.first());
        if let (true, Some(k)) = (preis.is_empty() || datum, sonst) {
            kosten.push(k.clone());
            fragen.push(format!("{} Eingetragen ist der Preis aus den Regeln.", if datum { format!("„{preis}“ hat Excel als Datum gelesen.") } else { "Es steht kein Preis dabei.".into() }));
        } else if preis.is_empty() {
            fragen.push("Es steht kein Preis dabei.".into());
        } else if datum || wuerfel || fremd || klein.contains('x') || zahlen.is_empty() {
            fragen.push(if datum { format!("„{preis}“ hat Excel als Datum gelesen.") } else { format!("Der Preis „{preis}“ lässt sich nicht als eine Zahl eintragen.") });
            text = format!("{text}\nKosten im alten Bogen: {preis}").trim().into();
        } else if let Some(v) = vorrat {
            kosten.push(Kosten { vorrat: v.id.clone(), menge: Bruch::ganz(zahlen[0]), ..Default::default() });
            let gleich = sonst.is_some_and(|k| k.vorrat == v.id && k.menge == Bruch::ganz(zahlen[0]));
            if let Some(k) = sonst.filter(|_| !gleich) {
                fragen.push(format!("In den Regeln kostet er {}.", k.menge));
            }
            if zahlen.len() > 1 {
                if !gleich {
                    fragen.push(format!("Mehrere Preise: {preis}. Eingetragen ist der höchste."));
                }
                text = format!("{text}\nKosten im alten Bogen: {preis}").trim().into();
            }
        }
        if [n, p, w].iter().any(|o| zelle(*o).is_some_and(|z| z.durch)) {
            fragen.push("Durchgestrichen. Gilt er noch?".into());
            text = format!("{DURCHGESTRICHEN}\n{text}").trim().into();
        }
        self.erkannt.push(zeile("Zauber", name, preis, n));
        self.bogen.faehigkeiten.push(Faehigkeit { id: id.clone(), art: "zauber".into(), name: name.into(), text, aktionsarten, kosten, element: kennung, felder, begrenzungen: bekannt.map(|e| e.begrenzungen.clone()).unwrap_or_default(), ..Default::default() });
        if !fragen.is_empty() {
            self.punkt("Zauber", name, fragen.join(" "), preis, n, &id);
        }
    }

    /// Farbige Zeilen ohne Überschrift, deren Namen die Regeln kennen.
    fn lose_kampfkuenste(&mut self) {
        let lose: Vec<Stelle> = self.z.iter().filter(|(o, z)| z.slot.is_some() && !self.benutzt.contains(o)).map(|(o, _)| *o).collect();
        for o in lose {
            if self.frei(o) && self.frei(rechts(o)) && self.finde("kampfkunst", self.text(o)).is_some() {
                self.benutzt.extend([o, rechts(o), rechts(rechts(o))]);
                self.waehle("kampfkunst", "kampfkunst", "Kampfkünste", self.text(o), o);
            }
        }
    }

    /// Bis wohin eine Liste nach rechts reicht: bis zur nächsten Überschrift.
    fn breite(&self, k: Stelle) -> u32 {
        // Manche Überschrift daneben steht ein, zwei Zeilen tiefer (0.6.22).
        let andere = |c: u32| (1..=3).any(|n| lager(self.text((k.0 + n, c))).is_some_and(|(ordner, _)| !ordner.is_empty()));
        (k.1 + 1..k.1 + HOECHSTENS_SPALTEN).find(|c| !self.text((k.0, *c)).is_empty() && !ist_spalte(self.text((k.0, *c))) || andere(*c)).unwrap_or(k.1 + HOECHSTENS_SPALTEN)
    }

    fn inventar(&mut self) {
        let koepfe: Vec<(Stelle, (&str, &str))> = self.z.iter().filter(|(o, _)| !self.benutzt.contains(o)).filter_map(|(o, z)| Some((*o, lager(&z.text)?))).collect();
        self.benutzt.extend(koepfe.iter().map(|(o, _)| *o));
        for (k, (ordner, art)) in koepfe {
            let bis = self.breite(k);
            let mut spalten: BTreeMap<u32, String> = BTreeMap::new();
            let beschrifte = |s: &mut Self, spalten: &mut BTreeMap<u32, String>, r: u32| {
                for c in (k.1..bis).filter(|c| ist_spalte(s.text((r, *c)))).collect::<Vec<_>>() {
                    s.benutzt.insert((r, c));
                    spalten.insert(c, s.text((r, c)).trim_end_matches(':').to_string());
                }
            };
            beschrifte(self, &mut spalten, k.0);
            let (mut r, mut leer) = (k.0 + 1, 0);
            if schlicht(self.text((r, k.1))) == "name" {
                beschrifte(self, &mut spalten, r);
                r += 1;
            }
            let mut letzter: Option<usize> = None;
            // Unter der Kleidung stehen oft lose Notizen.
            let luecke = if ordner == super::dazu::KLEIDUNG { 1 } else { 3 };
            while leer < luecke {
                // Eine andere Liste beginnt.
                if (k.1..bis).any(|c| self.benutzt.contains(&(r, c)) && self.z.contains_key(&(r, c))) {
                    break;
                }
                let da: Vec<u32> = (k.1..bis).filter(|c| self.frei((r, *c))).collect();
                if da.is_empty() {
                    leer += 1;
                } else {
                    leer = 0;
                    self.ein_gegenstand(r, &da, k.1, &spalten, (ordner, art), &mut letzter);
                }
                r += 1;
            }
        }
    }

    fn ein_gegenstand(&mut self, r: u32, da: &[u32], erste: u32, spalten: &BTreeMap<u32, String>, (ordner, art): (&str, &str), letzter: &mut Option<usize>) {
        self.benutzt.extend(da.iter().map(|c| (r, *c)));
        let durch = da.iter().any(|c| self.z[&(r, *c)].durch);
        let (mut name, mut teile, mut felder, mut anzahl) = (String::new(), Vec::new(), BTreeMap::new(), Bruch::ganz(1));
        let mut eigene = Vec::new();
        let mut treffer = None;
        for c in da {
            let z = &self.z[&(r, *c)];
            let spalte = spalten.get(c).map(String::as_str).unwrap_or_default();
            let klein = schlicht(spalte);
            if *c == erste {
                name.clone_from(&z.text);
            } else if klein == "menge" || klein.starts_with("anzahl") {
                match zahl(z).filter(|_| z.text.parse::<f64>().is_ok()) {
                    Some(n) => {
                        anzahl = n;
                        // Eine Null fiele sonst nicht auf.
                        if n == Bruch::NULL {
                            teile.push("Menge: 0".to_string());
                        }
                    }
                    None => teile.push(format!("{spalte}: {}", z.text)),
                }
            } else if art == "waffe" && matches!(klein.as_str(), "dmg" | "schaden") {
                felder.insert("Schaden".to_string(), z.text.clone());
            } else if art == "waffe" && klein == "reichweite" {
                felder.insert("Reichweite".to_string(), z.text.clone());
            } else if let (true, "tohit", Some(n)) = (art == "waffe" && !name.is_empty(), klein.as_str(), zahl(z)) {
                treffer = Some((format!("alt-{}", feld((r, erste))), n, z.text.clone(), (r, *c)));
            } else if spalte.is_empty() && stueck(&z.text).is_some() {
                eigene.push((*c, z.text.clone()));
            } else if matches!(klein.as_str(), "" | "effekt" | "effekte" | "haupteffekt" | "weiteres" | "wirkung") {
                teile.push(z.text.clone());
            } else {
                teile.push(format!("{spalte}: {}", z.text));
            }
        }
        self.treffer.extend(treffer);
        if durch {
            teile.insert(0, DURCHGESTRICHEN.into());
        }
        // Ohne Namen gehört die Zeile zu der darüber.
        if name.is_empty() && eigene.is_empty() {
            if let Some(g) = letzter.and_then(|i| self.bogen.gegenstaende.get_mut(i)) {
                g.text = format!("{}\n{}", g.text, teile.join("\n")).trim().into();
                return;
            }
            name = if teile.is_empty() { "Ohne Namen".into() } else { teile.remove(0) };
        }
        let stelle = |c: u32| (r, c);
        if !name.is_empty() {
            eigene.insert(0, (erste, name));
        }
        for (i, (c, voll)) in eigene.into_iter().enumerate() {
            let (n, rest) = stueck(&voll).map_or((None, voll.as_str()), |(n, t)| (Some(n), t));
            let mut text = if i == 0 { std::mem::take(&mut teile) } else { Vec::new() };
            let name = kurz(rest).map_or_else(|| rest.to_string(), |k| {
                text.insert(0, rest.into());
                k
            });
            self.erkannt.push(zeile(ordner, &name, text.join(" | "), stelle(c)));
            *letzter = Some(self.bogen.gegenstaende.len());
            self.bogen.gegenstaende.push(Gegenstand {
                id: format!("alt-{}", feld(stelle(c))),
                art: if art.is_empty() { "gegenstand".into() } else { art.into() },
                name,
                text: text.join("\n"),
                anzahl: n.map_or(if i == 0 { anzahl } else { Bruch::ganz(1) }, Bruch::ganz),
                felder: if i == 0 { std::mem::take(&mut felder) } else { BTreeMap::new() },
                ordner: ordner.into(),
                ..Default::default()
            });
        }
    }

    pub(super) fn listen_dazu(&mut self) {
        self.schutz();
        self.kombination();
        self.geld();
        self.zauber();
        self.lose_kampfkuenste();
        self.inventar();
        self.lose_zauber();
    }

    /// Alles Übrige als Notizen, dazu jede eigene Seite. Gibt die Namen der
    /// Seiten zurück, die nur Regeln enthalten.
    pub(super) fn notizen(&mut self, blatt: &Blatt, alle: &[Blatt]) -> Vec<String> {
        let mut seiten = Vec::new();
        let uebrig = als_text(self.z, |o| !self.benutzt.contains(o));
        if !uebrig.is_empty() {
            seiten.push(("Nicht zugeordnet".to_string(), uebrig));
        }
        let mut regeln = Vec::new();
        for b in alle.iter().filter(|b| !std::ptr::eq(*b, blatt)) {
            let text = als_text(&b.zellen, |_| true);
            if ist_regelseite(&b.name) {
                regeln.push(b.name.trim().to_string());
            } else if !text.is_empty() {
                seiten.push((b.name.trim().to_string(), text));
            }
        }
        if !seiten.is_empty() {
            self.bogen.mappen.push(Mappe { id: MAPPE.into(), titel: "Aus dem alten Bogen".into(), ..Default::default() });
        }
        for (n, (titel, text)) in seiten.into_iter().enumerate() {
            self.erkannt.push(Zeile { gruppe: "Notizen".into(), name: titel.clone(), wert: format!("{} Zeilen", text.lines().filter(|l| !l.is_empty()).count()), feld: String::new() });
            self.bogen.seiten.push(Seite { id: format!("alt-seite-{n}"), art: "notiz".into(), titel, text, mappe: MAPPE.into(), ..Default::default() });
        }
        regeln
    }
}

fn orte_enthaelt_wort(text: &str) -> bool {
    let t = schlicht(text);
    ["resistenz", "immunität", "schwäche", "res"].contains(&t.as_str())
}

/// Was auf dem Blatt aneinanderstößt, ist ein Absatz, darin Zeile für Zeile.
fn als_text(z: &BTreeMap<Stelle, Zelle>, nimm: impl Fn(&Stelle) -> bool) -> String {
    let mut offen: BTreeMap<Stelle, &Zelle> = z.iter().filter(|(o, _)| nimm(o)).map(|(o, x)| (*o, x)).collect();
    let beruehrt = |(a, x): (&Stelle, &Zelle), (b, y): (&Stelle, &Zelle)| {
        let nah = |von: u32, bis: u32, v: u32, b: u32| von <= b + 1 && v <= bis + 1;
        let auf = |von: u32, bis: u32, v: u32, b: u32| von <= b && v <= bis;
        let (z, s) = ((a.0, x.bis.0, b.0, y.bis.0), (a.1, x.bis.1, b.1, y.bis.1));
        nah(z.0, z.1, z.2, z.3) && auf(s.0, s.1, s.2, s.3) || auf(z.0, z.1, z.2, z.3) && nah(s.0, s.1, s.2, s.3)
    };
    let mut absaetze = Vec::new();
    while let Some((o, x)) = offen.pop_first() {
        let mut teil = BTreeMap::from([(o, x)]);
        let mut neu = vec![(o, x)];
        while let Some((o, x)) = neu.pop() {
            let dazu: Vec<Stelle> = offen.iter().filter(|(p, y)| beruehrt((&o, x), (p, y))).map(|(p, _)| *p).collect();
            for p in dazu {
                if let Some(y) = offen.remove(&p) {
                    teil.insert(p, y);
                    neu.push((p, y));
                }
            }
        }
        let mut zeilen: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        for (o, x) in teil {
            zeilen.entry(o.0).or_default().push(if x.durch { format!("{} (durchgestrichen)", x.text) } else { x.text.clone() });
        }
        absaetze.push(zeilen.into_values().map(|t| t.join(" | ")).collect::<Vec<_>>().join("\n"));
    }
    absaetze.join("\n\n")
}

// ---------- Farben und Zahlenformate ----------

/// Was die Vorlage einer Zelle über sie sagt.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Format {
    pub slot: Option<&'static str>,
    pub durch: bool,
    pub datum: bool,
}

/// Die Farben des Themas in der Reihenfolge, in der Excel sie zählt: erst die
/// beiden hellen und dunklen, dann die sechs Akzente.
pub(super) fn themenfarben(xml: &str) -> crate::fehler::Ergebnis<Vec<String>> {
    use super::{Schritt, angabe, gehe_durch};
    const REIHE: [&str; 10] = ["lt1", "dk1", "lt2", "dk2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6"];
    let mut aus = vec![String::new(); REIHE.len()];
    let mut platz = None;
    gehe_durch(xml, |s| {
        if let Schritt::Auf(e) = s {
            let name = e.local_name();
            if let Some(n) = REIHE.iter().position(|r| *r == name.as_ref()) {
                platz = Some(n);
            } else if let Some(c) = angabe(e, if name.as_ref() == "sysClr" { "lastClr" } else { "val" }).filter(|_| matches!(name.as_ref(), "srgbClr" | "sysClr"))
                && let Some(n) = platz.take()
            {
                aus[n] = c;
            }
        }
    })?;
    Ok(aus)
}

/// Eine Farbe aus dem Thema, heller oder dunkler gemacht.
fn getoent(rgb: &str, tint: f64) -> Option<String> {
    let n = u32::from_str_radix(rgb, 16).ok()?;
    let ton = |x: u32| {
        let x = f64::from(x & 255);
        (if tint < 0.0 { x * (1.0 + tint) } else { x + (255.0 - x) * tint }).round().clamp(0.0, 255.0) as u32
    };
    Some(format!("{:02X}{:02X}{:02X}", ton(n >> 16), ton(n >> 8), ton(n)))
}

/// In den alten Bögen ist Rot die Hauptaktion, Grün die Nebenaktion, Violett
/// die Schnellaktion und Blau die Reaktion. Blasse Töne sind nur Schmuck.
fn slot(rgb: &str) -> Option<&'static str> {
    let n = u32::from_str_radix(rgb.get(rgb.len().checked_sub(6)?..)?, 16).ok()?;
    let [r, g, b] = [n >> 16, (n >> 8) & 255, n & 255].map(|x| f64::from(x) / 255.0);
    let (oben, tief) = (r.max(g).max(b), r.min(g).min(b));
    let (hell, bunt) = (f64::midpoint(oben, tief), oben - tief);
    if !(0.15..=0.72).contains(&hell) || bunt < 0.18 {
        return None;
    }
    let ton = 60.0
        * if (oben - r).abs() < 1e-9 {
            ((g - b) / bunt).rem_euclid(6.0)
        } else if (oben - g).abs() < 1e-9 {
            (b - r) / bunt + 2.0
        } else {
            (r - g) / bunt + 4.0
        };
    match ton {
        t if !(7.0..352.0).contains(&t) => Some("haupt"),
        t if (80.0..165.0).contains(&t) => Some("neben"),
        t if (200.0..235.0).contains(&t) => Some("reaktiv"),
        t if (243.0..290.0).contains(&t) => Some("schnell"),
        _ => None,
    }
}

/// Liest `styles.xml`: je Zellvorlage Farbe, Durchstreichung und ob ein Datum.
pub(super) fn formate(xml: &str, thema: &[String]) -> crate::fehler::Ergebnis<Vec<Format>> {
    use super::{Schritt, angabe, gehe_durch};
    let (mut schriften, mut fuellungen, mut aus) = (Vec::<bool>::new(), Vec::<Option<&'static str>>::new(), Vec::new());
    let mut daten: BTreeSet<u32> = (14..=17).chain([22]).collect();
    let (mut bereich, mut voll) = (String::new(), false);
    let nummer = |e: &quick_xml::events::BytesStart, n: &str| angabe(e, n).and_then(|x| x.parse::<usize>().ok()).unwrap_or(0);
    gehe_durch(xml, |s| match s {
        Schritt::Auf(e) => match (bereich.as_str(), e.local_name().as_ref()) {
            ("", b @ ("fonts" | "fills" | "cellXfs" | "numFmts")) => bereich = b.into(),
            ("numFmts", "numFmt") => {
                let mut tief = false;
                let mut anfuehrung = false;
                let code: String = angabe(e, "formatCode")
                    .unwrap_or_default()
                    .to_lowercase()
                    .chars()
                    .filter(|c| {
                        match c {
                            '[' => tief = true,
                            ']' => tief = false,
                            '"' => anfuehrung = !anfuehrung,
                            _ => {}
                        }
                        !tief && !anfuehrung
                    })
                    .collect();
                if code.contains('d') && code.contains('m') || code.contains('m') && code.contains('y') {
                    daten.insert(nummer(e, "numFmtId") as u32);
                }
            }
            ("fonts", "font") => schriften.push(false),
            ("fonts", "strike") => {
                if let Some(x) = schriften.last_mut() {
                    *x = !matches!(angabe(e, "val").as_deref(), Some("0" | "false"));
                }
            }
            ("fills", "fill") => fuellungen.push(None),
            ("fills", "patternFill") => voll = angabe(e, "patternType").as_deref() == Some("solid"),
            ("fills", "fgColor") if voll => {
                if let Some(x) = fuellungen.last_mut() {
                    let aus_thema = || getoent(thema.get(angabe(e, "theme")?.parse::<usize>().ok()?)?, angabe(e, "tint").and_then(|t| t.parse().ok()).unwrap_or(0.0));
                    *x = angabe(e, "rgb").or_else(aus_thema).and_then(|c| slot(&c));
                }
            }
            ("cellXfs", "xf") => aus.push(Format {
                slot: fuellungen.get(nummer(e, "fillId")).copied().flatten(),
                durch: schriften.get(nummer(e, "fontId")).copied().unwrap_or(false),
                datum: daten.contains(&(nummer(e, "numFmtId") as u32)),
            }),
            _ => {}
        },
        Schritt::Zu(n) if n == bereich => bereich.clear(),
        _ => {}
    })?;
    Ok(aus)
}

/// Excel zählt Tage seit Ende 1899. Aus „5/5“ macht es den fünften Mai.
pub(super) fn datum(tage: f64) -> Option<(i64, i64, i64)> {
    if !(61.0..2_958_466.0).contains(&tage) {
        return None;
    }
    let z = tage.floor() as i64 - 25_569 + 719_468;
    let aera = z.div_euclid(146_097);
    let tag = z.rem_euclid(146_097);
    let jahr = (tag - tag / 1460 + tag / 36_524 - tag / 146_096) / 365;
    let im_jahr = tag - (365 * jahr + jahr / 4 - jahr / 100);
    let m = (5 * im_jahr + 2) / 153;
    let monat = if m < 10 { m + 3 } else { m - 9 };
    Some((im_jahr - (153 * m + 2) / 5 + 1, monat, jahr + aera * 400 + i64::from(monat <= 2)))
}
