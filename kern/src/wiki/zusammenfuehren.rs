//! Doppelartikel finden und zusammenführen (0.4.3).
//!
//! Von selbst geschieht nichts: Die App nennt mögliche Paare, die
//! Spielleitung entscheidet, welcher Artikel bleibt und welcher Wert je Feld
//! gilt. Der Text des anderen kommt ans Ende, zuerst nur für die
//! Spielleitung; dort steht auch jeder Wert, der nicht übernommen wurde.
//!
//! Verweise, Beziehungen, Stammbäume und Lese-Ecken zeigen danach auf den
//! bleibenden Artikel. Zusätzlich merkt er sich die alte Kennung
//! ([`Frueher`]), damit auch Stellen ankommen, die sich nicht umschreiben
//! lassen, etwa Verweise in PowerPoint-Dateien.
//!
//! War der andere Artikel geheimer als der, der bleibt, darf das niemand aus
//! dem Ergebnis schließen können. Dann werden Angaben nur mit seiner Sicht
//! übernommen, und Verweise an offeneren Stellen behalten die alte Kennung:
//! Für die Spielleitung führen sie weiter, für alle anderen sind sie wie
//! bisher gewöhnlicher Text.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::suche::grundform;
use super::{Eintrag, Feldanzeige, Verzeichnis, Wiki, darstellung, listen, wert_texte};
use crate::ablage;
use crate::artikel::kopf::{Frueher, jetzt};
use crate::artikel::{Absatz, AbsatzAngaben, Angabe, Artikel, Feld, KARTEN, Wert, entlinke};
use crate::datenordner::{ARBEITSBEREICH_DATEI, Arbeitsbereich};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};
use crate::leseecke::{self, LeseEcke};
use crate::sicht::Sicht;

// ---------- Mögliche Doppel ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Grund {
    GleicherName,
    WeitererName,
    AehnlicherName,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Paarseite {
    pub kennung: String,
    pub titel: String,
    pub kategorie: String,
    pub unter: Option<String>,
    pub woerter: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Paar {
    pub grund: Grund,
    pub a: Paarseite,
    pub b: Paarseite,
}

/// Unter diesem Schlüssel steht ein Paar in „kein Doppel“.
pub fn paarschluessel(a: &str, b: &str) -> String {
    if a <= b { format!("{a}+{b}") } else { format!("{b}+{a}") }
}

fn worte(name: &str) -> Vec<String> {
    grundform(name).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// Zahlen und römische Zahlen: „Otto II“ und „Otto III“ sind zwei Personen.
fn ist_zahl(wort: &str) -> bool {
    wort.chars().all(|c| c.is_ascii_digit()) || wort.chars().all(|c| "ivxlcdm".contains(c))
}

/// Wie viele Zeichen sich unterscheiden; mehr als `hoechstens` ergibt `None`.
fn abstand(a: &[char], b: &[char], hoechstens: usize) -> Option<usize> {
    if a.len().abs_diff(b.len()) > hoechstens {
        return None;
    }
    let mut zeile: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut schraeg = zeile[0];
        zeile[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let neu = (schraeg + usize::from(x != y)).min(zeile[j] + 1).min(zeile[j + 1] + 1);
            schraeg = std::mem::replace(&mut zeile[j + 1], neu);
        }
        if zeile.iter().min().is_some_and(|m| *m > hoechstens) {
            return None;
        }
    }
    Some(zeile[b.len()]).filter(|n| *n <= hoechstens)
}

fn aehnlich(a: &[String], b: &[String]) -> bool {
    // Unterscheiden sich nur Zahlen, sind es verschiedene.
    let zahlen = |w: &[String]| w.iter().filter(|x| ist_zahl(x)).cloned().collect::<Vec<_>>();
    if zahlen(a) != zahlen(b) {
        return false;
    }
    let (x, y): (Vec<char>, Vec<char>) = (a.concat().chars().collect(), b.concat().chars().collect());
    let erlaubt = match x.len().min(y.len()) {
        0..=4 => return x == y,
        5..=9 => 1,
        _ => 2,
    };
    abstand(&x, &y, erlaubt).is_some()
}

impl Wiki<'_> {
    fn paarseite(&self, e: &Eintrag) -> Paarseite {
        Paarseite {
            kennung: e.kennung.to_string(),
            titel: e.titel.clone(),
            kategorie: self.aufbau.kategorie(&e.typ).map_or_else(|| e.typ.clone(), |k| k.name.clone()),
            unter: e.unter.clone(),
            woerter: e.woerter,
        }
    }

    /// Artikel, die doppelt sein könnten, die wahrscheinlichsten zuerst.
    /// `keine` sind Paare, die schon als „kein Doppel“ abgehakt sind.
    pub fn moegliche_doppel(&self, keine: &[String]) -> Vec<Paar> {
        let mut alle: Vec<(&Eintrag, Vec<String>)> = self.verzeichnis.eintraege().map(|e| (e, worte(&e.titel))).filter(|(_, w)| !w.is_empty()).collect();
        alle.sort_by(|a, b| a.0.titel.cmp(&b.0.titel).then_with(|| a.0.kennung.cmp(&b.0.kennung)));
        let mut paare: BTreeMap<(usize, usize), Grund> = BTreeMap::new();
        let mut merke = |i: usize, j: usize, g: Grund| {
            if i != j {
                let alt = paare.entry((i.min(j), i.max(j))).or_insert(g);
                *alt = (*alt).min(g);
            }
        };
        let mut nach_name: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, (_, w)) in alle.iter().enumerate() {
            nach_name.entry(w.join(" ")).or_default().push(i);
        }
        for gleiche in nach_name.values() {
            for (n, i) in gleiche.iter().enumerate() {
                gleiche[n + 1..].iter().for_each(|j| merke(*i, *j, Grund::GleicherName));
            }
        }
        for (i, (e, _)) in alle.iter().enumerate() {
            for name in &e.such.namen {
                nach_name.get(&worte(name).join(" ")).into_iter().flatten().for_each(|j| merke(i, *j, Grund::WeitererName));
            }
        }
        for (i, (a, wa)) in alle.iter().enumerate() {
            for (j, (b, wb)) in alle.iter().enumerate().skip(i + 1) {
                if a.typ == b.typ && aehnlich(wa, wb) {
                    merke(i, j, Grund::AehnlicherName);
                }
            }
        }
        let keine: HashSet<&str> = keine.iter().map(String::as_str).collect();
        let mut aus: Vec<(bool, Paar)> = paare
            .into_iter()
            .map(|((i, j), grund)| (alle[i].0.typ != alle[j].0.typ, Paar { grund, a: self.paarseite(alle[i].0), b: self.paarseite(alle[j].0) }))
            .filter(|(_, p)| !keine.contains(paarschluessel(&p.a.kennung, &p.b.kennung).as_str()))
            .collect();
        aus.sort_by(|(x, p), (y, q)| x.cmp(y).then(p.grund.cmp(&q.grund)));
        aus.into_iter().map(|(_, p)| p).collect()
    }
}

// ---------- Vorschau ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wahl {
    Bleibt,
    Weg,
    Beide,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Auftrag {
    /// Kennung des Artikels, der bleibt.
    pub bleibt: String,
    /// Kennung des Artikels, der darin aufgeht.
    pub weg: String,
    /// Je Zeile der Vorschau, welcher Wert gilt; ohne Angabe der Vorschlag.
    #[serde(default)]
    pub wahl: BTreeMap<String, Wahl>,
}

/// Eine Stelle, an der sich beide unterscheiden.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zeile {
    pub schluessel: String,
    pub name: String,
    pub bleibt: String,
    pub weg: String,
    /// Beides lässt sich behalten.
    pub beide: bool,
    /// Der Wert des anderen ginge nur offen; er steht deshalb nur im
    /// Abschnitt für die Spielleitung.
    pub fest: bool,
    pub vorschlag: Wahl,
    /// Bei Bildern der volle Pfad.
    pub bild_bleibt: Option<String>,
    pub bild_weg: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Seite {
    #[serde(flatten)]
    pub wer: Paarseite,
    pub bild: Option<String>,
    pub nur_spielleitung: bool,
    /// Der Anfang des Textes.
    pub auszug: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vorschau {
    pub bleibt: Seite,
    pub weg: Seite,
    pub zeilen: Vec<Zeile>,
    /// So viele andere Artikel ändern sich mit.
    pub betroffen: usize,
    /// Warum es nicht geht.
    pub hindernis: Option<String>,
    pub hinweise: Vec<String>,
}

const BILD: &str = "bild";
const KOPFBILD: &str = "kopfbild";
const ZEIT: &str = "zeit";
const OBEN: &str = "oben";

fn feldschluessel(feld: &str) -> String {
    format!("feld:{feld}")
}

/// Ob `a` für niemanden sichtbar ist, der `b` nicht sehen darf.
fn mindestens_so_geheim(a: &Sicht, b: &Sicht) -> bool {
    *b == Sicht::Alle || a == b || *a == Sicht::Spielleiter
}

/// Beide Sichten zugleich. Bei zwei verschiedenen Auswahlen die sichere Seite.
fn enger(a: Option<&Sicht>, b: Option<&Sicht>) -> Option<Sicht> {
    match (a.filter(|s| **s != Sicht::Alle), b.filter(|s| **s != Sicht::Alle)) {
        (None, x) | (x, None) => x.cloned(),
        (Some(x), Some(y)) if x == y => Some(x.clone()),
        _ => Some(Sicht::Spielleiter),
    }
}

fn angaben(feld: &Feld) -> Vec<Angabe> {
    let mut liste = match feld {
        Feld::Angaben(l) => l.clone(),
        Feld::Einfach(w) => vec![Angabe { wert: w.clone(), zeit: None, sicht: None, rolle: None, ehemalig: false }],
    };
    liste.retain(|a| !wert_texte(&a.wert).is_empty());
    liste
}

/// Das Feld, höchstens so offen wie `sicht`.
fn verengt(feld: &Feld, sicht: Option<&Sicht>) -> Feld {
    if sicht.is_none() {
        return feld.clone();
    }
    Feld::Angaben(angaben(feld).into_iter().map(|a| Angabe { sicht: enger(a.sicht.as_ref(), sicht), ..a }).collect())
}

fn feldtexte(f: &Feldanzeige) -> Vec<String> {
    f.werte
        .iter()
        .map(|w| {
            let zusatz: Vec<&str> = [w.rolle.as_deref(), w.ehemalig.then_some("ehemalig"), w.zeit.as_deref()].into_iter().flatten().filter(|t| !t.is_empty()).collect();
            if zusatz.is_empty() { w.text.clone() } else { format!("{} ({})", w.text, zusatz.join(", ")) }
        })
        .collect()
}

/// Ersetzt Verweise `](artikel:alt` durch die neue Kennung.
fn verweise_um(text: &str, alt: &str, neu: &str) -> String {
    let marke = format!("](artikel:{alt}");
    let mut aus = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(p) = rest.find(&marke) {
        let ende = p + marke.len();
        aus.push_str(&rest[..p]);
        // Nur die ganze Kennung, nicht der Anfang einer längeren.
        let ganz = !rest[ende..].starts_with(|c: char| c.is_ascii_alphanumeric());
        aus.push_str("](artikel:");
        aus.push_str(if ganz { neu } else { alt });
        rest = &rest[ende..];
    }
    aus.push_str(rest);
    aus
}

fn wert_um(w: &mut Wert, alt: &str, neu: &str) {
    let um = |t: &mut String| {
        if t.trim() == alt {
            *t = neu.to_string();
        } else {
            *t = verweise_um(t, alt, neu);
        }
    };
    match w {
        Wert::Text(t) => um(t),
        Wert::Liste(l) => {
            l.iter_mut().for_each(um);
            let mut gesehen = HashSet::new();
            l.retain(|t| gesehen.insert(t.clone()));
        }
        _ => {}
    }
}

fn zeigt_auf(w: &Wert, k: &str) -> bool {
    match w {
        Wert::Text(t) => t.trim() == k,
        Wert::Liste(l) => l.iter().any(|t| t.trim() == k),
        _ => false,
    }
}

fn ohne_gleiche<T: PartialEq>(liste: &mut Vec<T>) {
    let mut aus: Vec<T> = Vec::with_capacity(liste.len());
    for x in liste.drain(..) {
        if !aus.contains(&x) {
            aus.push(x);
        }
    }
    *liste = aus;
}

struct Umzug<'a> {
    alt: &'a Kennung,
    neu: &'a Kennung,
    /// Die Sicht des Artikels, der weggeht, wenn er geheimer war.
    enge: Option<&'a Sicht>,
}

impl Umzug<'_> {
    /// Lässt alles in `a`, was auf den alten Artikel zeigt, auf den neuen zeigen.
    fn richte_um(&self, a: &mut Artikel) {
        let (alt, neu) = (self.alt.als_str(), self.neu.als_str());
        // Ist der Artikel selbst so geheim wie der alte, verrät er nichts.
        let enge = self.enge.filter(|s| !mindestens_so_geheim(&a.kopf.sicht, s));
        let k = &mut a.kopf;
        for x in &mut a.absaetze {
            let sicht = x.id.as_ref().and_then(|id| k.absaetze.get(id)).and_then(|x| x.sicht.as_ref());
            if enge.is_some_and(|e| !sicht.is_some_and(|s| mindestens_so_geheim(s, e))) {
                continue;
            }
            x.text = if listen::ist_liste(&x.text) { x.text.replace(alt, neu) } else { verweise_um(&x.text, alt, neu) };
        }
        for feld in k.felder.values_mut() {
            match (enge, &mut *feld) {
                (None, Feld::Einfach(w)) => wert_um(w, alt, neu),
                (None, Feld::Angaben(l)) => {
                    l.iter_mut().for_each(|x| wert_um(&mut x.wert, alt, neu));
                    ohne_gleiche(l);
                }
                (Some(e), f) => {
                    let mut l = angaben(f);
                    if !l.iter().any(|x| zeigt_auf(&x.wert, alt)) {
                        continue;
                    }
                    let mut aus: Vec<Angabe> = Vec::new();
                    for x in l.drain(..) {
                        if !zeigt_auf(&x.wert, alt) {
                            aus.push(x);
                            continue;
                        }
                        // Nur der eine Wert wird geheim, die übrigen bleiben.
                        if let Wert::Liste(werte) = &x.wert {
                            let uebrig: Vec<String> = werte.iter().filter(|t| t.trim() != alt).cloned().collect();
                            if !uebrig.is_empty() {
                                aus.push(Angabe { wert: Wert::Liste(uebrig), ..x.clone() });
                            }
                        }
                        aus.push(Angabe { wert: Wert::Text(neu.to_string()), sicht: enger(x.sicht.as_ref(), Some(e)), ..x });
                    }
                    ohne_gleiche(&mut aus);
                    *f = Feld::Angaben(aus);
                }
            }
        }
        let gab_es: Vec<_> = k.beziehungen.iter().filter(|b| b.ziel == *self.neu).map(|b| (b.art.clone(), b.name.clone())).collect();
        k.beziehungen.retain_mut(|b| {
            if b.ziel != *self.alt {
                return true;
            }
            b.ziel = self.neu.clone();
            b.sicht = enger(b.sicht.as_ref(), enge).or_else(|| b.sicht.clone());
            !gab_es.contains(&(b.art.clone(), b.name.clone()))
        });
        if enge.is_none() {
            if k.uebergeordnet.as_ref() == Some(self.alt) {
                k.uebergeordnet = Some(self.neu.clone());
            }
            if let Some(serde_json::Value::Array(l)) = k.weitere.get_mut(KARTEN) {
                for x in l.iter_mut().filter(|x| x.as_str() == Some(alt)) {
                    *x = neu.into();
                }
                ohne_gleiche(l);
            }
            if let Some(h) = &mut k.historik {
                for z in &mut h.zeilen {
                    if z.artikel.as_ref() == Some(self.alt) {
                        z.artikel = Some(self.neu.clone());
                    }
                    for x in z.eintraege.iter_mut().filter(|x| *x == self.alt) {
                        *x = self.neu.clone();
                    }
                    ohne_gleiche(&mut z.eintraege);
                }
            }
        }
        if let Some(b) = &mut k.stammbaum {
            // Den Baum zur Familie und Pfeile zu ihm kennt nur, wer sie sehen darf.
            if enge.is_none() {
                if b.familie.as_ref() == Some(self.alt) {
                    b.familie = Some(self.neu.clone());
                }
                b.weiter.iter_mut().filter(|w| w.baum == *self.alt).for_each(|w| w.baum = self.neu.clone());
            }
            let war_da = b.personen.iter().any(|p| p.id == neu);
            if b.personen.iter().any(|p| p.id == alt) {
                if war_da {
                    b.personen.retain(|p| p.id != alt);
                }
                for p in b.personen.iter_mut().filter(|p| p.id == alt) {
                    p.id = neu.to_string();
                    p.sicht = enger(p.sicht.as_ref(), enge);
                }
                for l in &mut b.linien {
                    if l.von == alt || l.nach == alt {
                        l.sicht = enger(l.sicht.as_ref(), enge).or_else(|| l.sicht.clone());
                    }
                    for x in [&mut l.von, &mut l.nach] {
                        if x == alt {
                            *x = neu.to_string();
                        }
                    }
                }
                b.linien.retain(|l| l.von != l.nach);
                ohne_gleiche(&mut b.linien);
                for w in &mut b.weiter {
                    w.personen.iter_mut().filter(|p| *p == alt).for_each(|p| *p = neu.to_string());
                    ohne_gleiche(&mut w.personen);
                }
                ohne_gleiche(&mut b.weiter);
                if b.oberhaupt.as_deref() == Some(alt) {
                    b.oberhaupt = Some(neu.to_string());
                }
            }
        }
    }
}

/// Nimmt aus einem der beiden Artikel, was auf ihn selbst zeigen würde.
/// Liefert, was dabei an Beziehungen und Feldwerten wegfiel.
fn ohne_verweis_auf(w: &Wiki, a: &mut Artikel, selbst: &[&Kennung]) -> Vec<String> {
    let trifft = |k: &str| selbst.iter().any(|s| s.als_str() == k.trim());
    let vorher: Vec<(String, Vec<String>)> = w.felder(a).iter().map(|f| (f.kennung.clone(), feldtexte(f))).collect();
    let mut weg = Vec::new();
    for x in &mut a.absaetze {
        x.text = entlinke(&x.text, &|k| Some(!trifft(k)));
    }
    let mut betroffen = Vec::new();
    a.kopf.felder.retain(|name, feld| {
        let hatte = angaben(feld).iter().any(|x| selbst.iter().any(|s| zeigt_auf(&x.wert, s.als_str())));
        if !hatte {
            return true;
        }
        betroffen.push(name.clone());
        let raus = |w: &mut Wert| match w {
            Wert::Text(t) => !trifft(t),
            Wert::Liste(l) => {
                l.retain(|t| !trifft(t));
                !l.is_empty()
            }
            _ => true,
        };
        match feld {
            Feld::Einfach(w) => raus(w),
            Feld::Angaben(l) => {
                l.retain_mut(|x| raus(&mut x.wert));
                !l.is_empty()
            }
        }
    });
    let nachher = w.felder(a);
    for (kennung, texte) in vorher.into_iter().filter(|(k, _)| betroffen.contains(k)) {
        let jetzt: Vec<String> = nachher.iter().filter(|f| f.kennung == kennung).flat_map(feldtexte).collect();
        let name = w.felddef(&a.kopf.typ, &kennung).map_or(kennung.clone(), |d| d.name.clone());
        weg.extend(texte.into_iter().filter(|t| !jetzt.contains(t)).map(|t| format!("{name}: {t}")));
    }
    a.kopf.beziehungen.retain(|b| {
        let raus = trifft(b.ziel.als_str());
        if raus {
            let art = w.aufbau.beziehungsarten.iter().find(|x| x.kennung == b.art).map_or(b.art.as_str(), |x| x.name.as_str());
            weg.push(format!("Beziehung untereinander: {}", b.name.as_deref().unwrap_or(art)));
        }
        !raus
    });
    if a.kopf.uebergeordnet.as_ref().is_some_and(|u| trifft(u.als_str())) {
        a.kopf.uebergeordnet = None;
    }
    if let Some(serde_json::Value::Array(l)) = a.kopf.weitere.get_mut(KARTEN) {
        l.retain(|x| !x.as_str().is_some_and(trifft));
    }
    weg
}

struct Beide {
    bleibt: Artikel,
    weg: Artikel,
    enge: Option<Sicht>,
    /// Was wegfällt, weil es von einem auf den anderen zeigte.
    untereinander: Vec<String>,
    /// Die Karten des anderen, auch die aus Kanka.
    karten: Vec<String>,
}

fn lies_beide(w: &Wiki, auftrag: &Auftrag) -> Ergebnis<Beide> {
    let lies = |k: &str| {
        let k = Kennung::parse(k)?;
        let a = w.verzeichnis.lies(&k)?;
        if a.kopf.id == k { Ok(a) } else { Err(Fehler::ArtikelFehlt(k.to_string())) }
    };
    let (mut bleibt, mut weg) = (lies(&auftrag.bleibt)?, lies(&auftrag.weg)?);
    if bleibt.kopf.id == weg.kopf.id {
        return Err(Fehler::Zusammenfuehren("Bitte wähle zwei verschiedene Artikel.".into()));
    }
    let karten = w.karten(&weg).into_iter().map(|k| k.kennung).filter(|k| *k != auftrag.bleibt && *k != auftrag.weg).collect();
    let enge = (!mindestens_so_geheim(&bleibt.kopf.sicht, &weg.kopf.sicht)).then(|| weg.kopf.sicht.clone());
    let (b, g) = (bleibt.kopf.id.clone(), weg.kopf.id.clone());
    // Der Oberartikel des anderen rückt nach, wenn der bleibende unter ihm hing.
    let hing_darunter = bleibt.kopf.uebergeordnet.as_ref() == Some(&g);
    let mut untereinander = ohne_verweis_auf(w, &mut bleibt, &[&g]);
    untereinander.extend(ohne_verweis_auf(w, &mut weg, &[&b, &g]));
    ohne_gleiche(&mut untereinander);
    if hing_darunter && enge.is_none() {
        bleibt.kopf.uebergeordnet = weg.kopf.uebergeordnet.clone();
    }
    // Ein Ring von Oberartikeln, der über den anderen lief, geht hier auf.
    if ring(w.verzeichnis, bleibt.kopf.uebergeordnet.as_ref(), &b, &g) {
        bleibt.kopf.uebergeordnet = None;
    }
    if ring(w.verzeichnis, weg.kopf.uebergeordnet.as_ref(), &b, &g) {
        weg.kopf.uebergeordnet = None;
    }
    Ok(Beide { bleibt, weg, enge, untereinander, karten })
}

/// Führt der Weg nach oben wieder zu einem der beiden?
fn ring(v: &Verzeichnis, start: Option<&Kennung>, a: &Kennung, b: &Kennung) -> bool {
    let mut gesehen = HashSet::new();
    let mut hier = start.map(|k| v.echt(k).clone());
    while let Some(k) = hier {
        if k == *a || k == *b {
            return true;
        }
        if !gesehen.insert(k.clone()) {
            return false;
        }
        hier = v.finde(&k).and_then(|e| e.uebergeordnet.as_ref()).map(|k| v.echt(k).clone());
    }
    false
}

fn hindernis(w: &Wiki, b: &Beide) -> Option<String> {
    let ist_kalender = |a: &Artikel| w.verzeichnis.finde(&a.kopf.id).is_some_and(|e| e.ist_kalender);
    if ist_kalender(&b.bleibt) || ist_kalender(&b.weg) {
        return Some("Kalender lassen sich nicht zusammenführen, an ihnen hängen Daten in vielen Artikeln.".into());
    }
    let (x, y) = (&b.bleibt.kopf, &b.weg.kopf);
    for (name, bei_x, bei_y) in [("Stammbaum", x.stammbaum.is_some(), y.stammbaum.is_some()), ("Historikbaum", x.historik.is_some(), y.historik.is_some())] {
        if bei_x && bei_y {
            return Some(format!("Beide sind ein {name}. Zwei Bäume lassen sich nicht zusammenführen."));
        }
        if bei_y && b.enge.is_some() {
            return Some(format!("„{}“ ist ein geheimer {name} und würde offen sichtbar. Lass ihn stehen, oder tausche die beiden.", y.titel));
        }
    }
    None
}

fn zeilen(w: &Wiki, b: &Beide) -> Vec<Zeile> {
    let mut aus = Vec::new();
    let (hier, dort) = (w.felder(&b.bleibt), w.felder(&b.weg));
    for f in &dort {
        let neu = feldtexte(f);
        let alt: Vec<String> = hier.iter().filter(|x| x.kennung == f.kennung).flat_map(feldtexte).collect();
        if neu.iter().all(|t| alt.contains(t)) {
            continue;
        }
        let def = w.felddef(&b.bleibt.kopf.typ, &f.kennung);
        let mehrere = def.map_or(alt.len() > 1 || neu.len() > 1, |d| d.mehrfach);
        aus.push(Zeile {
            schluessel: feldschluessel(&f.kennung),
            name: f.name.clone(),
            beide: mehrere && !alt.is_empty(),
            fest: false,
            vorschlag: if alt.is_empty() { Wahl::Weg } else if mehrere { Wahl::Beide } else { Wahl::Bleibt },
            bleibt: alt.join(", "),
            weg: neu.join(", "),
            bild_bleibt: None,
            bild_weg: None,
        });
    }
    let fest = b.enge.is_some();
    let mut schlicht = |schluessel: &str, name: &str, alt: Option<String>, neu: Option<String>, bilder: [Option<String>; 2]| {
        let Some(neu) = neu.filter(|n| alt.as_ref() != Some(n)) else { return };
        let [bild_bleibt, bild_weg] = bilder;
        aus.push(Zeile {
            schluessel: schluessel.into(),
            name: name.into(),
            beide: false,
            fest,
            vorschlag: if alt.is_none() && !fest { Wahl::Weg } else { Wahl::Bleibt },
            bleibt: alt.unwrap_or_default(),
            weg: neu,
            bild_bleibt,
            bild_weg,
        });
    };
    let (x, y) = (&b.bleibt.kopf, &b.weg.kopf);
    let voll = |p: &Option<String>| p.clone().filter(|p| !p.trim().is_empty());
    schlicht(BILD, "Bild", voll(&x.bild), voll(&y.bild), [w.bildpfad(&x.bild), w.bildpfad(&y.bild)]);
    schlicht(KOPFBILD, "Kopfbild", voll(&x.kopfbild), voll(&y.kopfbild), [w.bildpfad(&x.kopfbild), w.bildpfad(&y.kopfbild)]);
    let zeit = |z: &Option<crate::zeit::Zeitraum>| z.as_ref().map(|z| w.zeitraum_im_kalender(z)).filter(|t| !t.is_empty());
    schlicht(ZEIT, "Zeit", zeit(&x.zeit), zeit(&y.zeit), [None, None]);
    let oben = |k: &Option<Kennung>| k.as_ref().and_then(|k| w.verzeichnis.finde(k)).map(|e| e.titel.clone());
    schlicht(OBEN, "Oberartikel", oben(&x.uebergeordnet), oben(&y.uebergeordnet), [None, None]);
    aus
}

fn gewaehlt(auftrag: &Auftrag, z: &Zeile) -> Wahl {
    match auftrag.wahl.get(&z.schluessel).copied().unwrap_or(z.vorschlag) {
        _ if z.fest => Wahl::Bleibt,
        Wahl::Beide if !z.beide => z.vorschlag,
        wahl => wahl,
    }
}

// ---------- Zusammenführen ----------

/// Eine Datei, die sich ändert, mit ihrem Text davor und danach.
#[derive(Debug, Clone)]
struct Aenderung {
    pfad: PathBuf,
    vorher: String,
    nachher: String,
    /// Bei Artikeln Kennung und Titel.
    artikel: Option<(String, String)>,
}

/// Was Strg+Z braucht. Er bleibt im Kern, die Oberfläche kennt nur eine Nummer.
#[derive(Debug, Clone)]
pub struct Rueckweg {
    aenderungen: Vec<Aenderung>,
    papierkorb: String,
    pub weg: String,
    bleibt: String,
    /// Zog der Haken „Nicht als Rätsel verwenden“ um? Wahr, wenn der
    /// bleibende Artikel ihn dabei neu bekam.
    raetselhaken: Option<bool>,
}

impl Rueckweg {
    /// Die geänderten Artikel, ohne den, der wegging.
    pub fn artikel(&self) -> impl Iterator<Item = &str> {
        self.aenderungen.iter().filter_map(|a| a.artikel.as_ref()).map(|(k, _)| k.as_str())
    }
}

/// Der bleibende Artikel, fertig zusammengeführt.
fn vereine(w: &Wiki, auftrag: &Auftrag, b: Beide) -> Artikel {
    let wahl = zeilen(w, &b);
    let Beide { mut bleibt, weg, enge, untereinander, karten } = b;
    let enge = enge.as_ref();
    let mut offen: Vec<String> = Vec::new();
    let mut bilder: Vec<String> = Vec::new();
    for z in &wahl {
        let g = gewaehlt(auftrag, z);
        // Der Wert, der nicht gilt, geht nicht verloren.
        match g {
            Wahl::Bleibt if z.bild_weg.is_some() => bilder.push(format!("![{} von {}]({})", z.name, weg.kopf.titel, z.weg)),
            Wahl::Weg if z.bild_bleibt.is_some() => bilder.push(format!("![Bisheriges {}]({})", z.name, z.bleibt)),
            Wahl::Bleibt => offen.push(format!("{}: {}", z.name, z.weg)),
            Wahl::Weg if !z.bleibt.is_empty() => offen.push(format!("{}, bisher hier: {}", z.name, z.bleibt)),
            _ => {}
        }
        if g == Wahl::Bleibt {
            continue;
        }
        let (x, y) = (&mut bleibt.kopf, &weg.kopf);
        match z.schluessel.as_str() {
            BILD => {
                x.bild = y.bild.clone();
                match y.weitere.get("bildmitte") {
                    Some(m) => x.weitere.insert("bildmitte".into(), m.clone()),
                    None => x.weitere.remove("bildmitte"),
                };
            }
            KOPFBILD => x.kopfbild = y.kopfbild.clone(),
            ZEIT => x.zeit = y.zeit.clone(),
            OBEN => x.uebergeordnet = y.uebergeordnet.clone(),
            s => {
                let feld = s.strip_prefix("feld:").unwrap_or(s);
                let Some(neu) = y.felder.get(feld).map(|f| verengt(f, enge)) else { continue };
                let wert = match x.felder.get(feld).filter(|_| g == Wahl::Beide) {
                    // Zwei schlichte Listen bleiben eine schlichte Liste.
                    Some(Feld::Einfach(a)) if matches!(neu, Feld::Einfach(_)) => {
                        let mut l = wert_texte(a);
                        l.extend(angaben(&neu).iter().flat_map(|x| wert_texte(&x.wert)));
                        ohne_gleiche(&mut l);
                        Feld::Einfach(Wert::Liste(l))
                    }
                    Some(alt) => {
                        let mut l = angaben(alt);
                        let da: Vec<_> = l.iter().map(|x| (wert_texte(&x.wert), x.rolle.clone(), x.zeit.clone(), x.ehemalig)).collect();
                        l.extend(angaben(&neu).into_iter().filter(|x| !da.contains(&(wert_texte(&x.wert), x.rolle.clone(), x.zeit.clone(), x.ehemalig))));
                        Feld::Angaben(l)
                    }
                    None => neu,
                };
                x.felder.insert(feld.to_string(), wert);
            }
        }
    }
    offen.extend(untereinander);

    let x = &mut bleibt.kopf;
    let y = &weg.kopf;
    let mut namen: Vec<String> = std::iter::once(&y.titel).chain(&y.namen).cloned().collect();
    let gleich = |liste: &[String], t: &str| liste.iter().any(|n| grundform(n.trim()) == grundform(t.trim()));
    namen.retain(|n| !n.trim().is_empty() && grundform(n.trim()) != grundform(x.titel.trim()) && !gleich(&x.namen, n));
    let tags: Vec<String> = y.tags.iter().filter(|t| !gleich(&x.tags, t)).cloned().collect();
    if enge.is_none() {
        x.namen.extend(namen);
        x.tags.extend(tags);
        x.schlagworte.extend(y.schlagworte.iter().filter(|t| !gleich(&x.schlagworte, t)).cloned().collect::<Vec<_>>());
        x.schlagworte.truncate(5);
        if x.rahmen.is_none() {
            x.rahmen = y.rahmen.clone();
        }
        if !karten.is_empty() {
            let mut alle: Vec<String> = w.karten(&bleibt).into_iter().map(|k| k.kennung).collect();
            alle.extend(karten);
            ohne_gleiche(&mut alle);
            bleibt.kopf.weitere.insert(KARTEN.into(), serde_json::json!(alle));
        }
    } else {
        for (was, liste) in [("Weitere Namen", namen), ("Tags", tags)] {
            if !liste.is_empty() {
                offen.push(format!("{was}: {}", liste.join(", ")));
            }
        }
        let titel: Vec<String> = karten.iter().filter_map(|k| w.verzeichnis.finde_str(k)).map(|e| e.titel.clone()).collect();
        if !titel.is_empty() {
            offen.push(format!("Karten: {}", titel.join(", ")));
        }
    }
    let x = &mut bleibt.kopf;
    for z in &y.beziehungen {
        if !x.beziehungen.iter().any(|b| b.art == z.art && b.ziel == z.ziel && b.name == z.name && b.zeit == z.zeit) {
            x.beziehungen.push(crate::artikel::Beziehung { sicht: enger(z.sicht.as_ref(), enge).or_else(|| z.sicht.clone()), ..z.clone() });
        }
    }
    x.stammbaum = x.stammbaum.take().or_else(|| y.stammbaum.clone());
    x.historik = x.historik.take().or_else(|| y.historik.clone());
    x.frueher.push(Frueher { kennung: y.id.clone(), titel: y.titel.clone(), sicht: enge.cloned() });
    x.frueher.extend(y.frueher.iter().map(|f| Frueher { sicht: enger(f.sicht.as_ref(), enge), ..f.clone() }));

    // Der Text des anderen, zuerst nur für die Spielleitung.
    let mut dazu: Vec<(Absatz, AbsatzAngaben)> = Vec::new();
    if !offen.is_empty() {
        let liste = offen.iter().map(|t| format!("- {}", t.replace('\n', " "))).collect::<Vec<_>>().join("\n");
        dazu.push((Absatz::neu(liste), AbsatzAngaben::default()));
    }
    dazu.extend(bilder.into_iter().map(|t| (Absatz::neu(t), AbsatzAngaben::default())));
    let mut vergeben: BTreeSet<AbsatzId> = bleibt.absaetze.iter().filter_map(|a| a.id.clone()).collect();
    for a in weg.absaetze.iter().filter(|a| !a.text.trim().is_empty()) {
        let angaben = a.id.as_ref().and_then(|id| y.absaetze.get(id)).cloned().unwrap_or_default();
        dazu.push((a.clone(), angaben));
    }
    if !dazu.is_empty() {
        dazu.insert(0, (Absatz::neu(format!("## Aus dem Artikel „{}“", y.titel)), AbsatzAngaben { beitrag: true, ..Default::default() }));
    }
    for (mut absatz, mut angaben) in dazu {
        let id = absatz.id.take().filter(|id| !vergeben.contains(id)).unwrap_or_else(|| {
            loop {
                let id = AbsatzId::neu();
                if !vergeben.contains(&id) {
                    break id;
                }
            }
        });
        vergeben.insert(id.clone());
        angaben.sicht = Some(Sicht::Spielleiter);
        absatz.id = Some(id.clone());
        bleibt.kopf.absaetze.insert(id, angaben);
        bleibt.absaetze.push(absatz);
    }
    bleibt
}

/// Der neue Inhalt einer Artikeldatei, ohne sie als inhaltlich neu zu zählen.
fn als_text(a: &mut Artikel) -> Ergebnis<String> {
    a.raeume_auf();
    if a.kopf.inhalt_geaendert.is_none() {
        a.kopf.inhalt_geaendert = Some(a.kopf.geaendert);
    }
    a.kopf.geaendert = jetzt();
    a.schreibe()
}

fn toml_text<T: Serialize>(wert: &T, pfad: &Path) -> Ergebnis<String> {
    toml::to_string(wert).map_err(|e| Fehler::EinstellungUnlesbar { pfad: pfad.to_path_buf(), grund: e.to_string() })
}

fn leseecke_um(e: &mut LeseEcke, alt: &str, neu: &str) {
    for liste in std::iter::once(&mut e.favoriten).chain(e.ordner.iter_mut().map(|o| &mut o.artikel)) {
        liste.iter_mut().filter(|k| *k == alt).for_each(|k| *k = neu.to_string());
        ohne_gleiche(liste);
    }
    e.ordner.iter_mut().filter(|o| o.titelbild == alt).for_each(|o| o.titelbild = neu.to_string());
    if let Some(namen) = e.spitznamen.remove(alt) {
        let hier = e.spitznamen.entry(neu.to_string()).or_default();
        hier.extend(namen);
        ohne_gleiche(hier);
    }
    e.notizen.iter_mut().filter(|n| n.artikel == alt).for_each(|n| n.artikel = neu.to_string());
}

/// Alles, was sich außer dem Papierkorb ändert. Geschrieben wird hier nichts.
fn plane(w: &Wiki, bereich: &Arbeitsbereich, auftrag: &Auftrag) -> Ergebnis<Vec<Aenderung>> {
    let b = lies_beide(w, auftrag)?;
    if let Some(grund) = hindernis(w, &b) {
        return Err(Fehler::Zusammenfuehren(grund));
    }
    let (neu, alt) = (b.bleibt.kopf.id.clone(), b.weg.kopf.id.clone());
    let enge = b.enge.clone();
    let umzug = Umzug { alt: &alt, neu: &neu, enge: enge.as_ref() };
    let mut aus = Vec::new();
    let mut merke = |pfad: PathBuf, vorher: String, nachher: String, artikel| {
        if vorher != nachher {
            aus.push(Aenderung { pfad, vorher, nachher, artikel });
        }
    };

    let mut ganz = Some(vereine(w, auftrag, b));
    for e in w.verzeichnis.eintraege().filter(|e| e.kennung != alt) {
        let pfad = w.verzeichnis.ordner().join(&e.datei);
        let ist_ziel = e.kennung == neu;
        let vorher = ablage::lies_text(&pfad)?;
        if !ist_ziel && !vorher.contains(alt.als_str()) {
            continue;
        }
        let mut a = match ganz.take_if(|_| ist_ziel) {
            Some(mut a) => {
                // Im eigenen Baum und in eigenen Listen steht der andere noch.
                umzug.richte_um(&mut a);
                a
            }
            None => {
                let vor = Artikel::lies(&vorher)?;
                let mut a = vor.clone();
                umzug.richte_um(&mut a);
                if a == vor {
                    continue;
                }
                a
            }
        };
        let nachher = als_text(&mut a)?;
        merke(pfad, vorher, nachher, Some((e.kennung.to_string(), e.titel.clone())));
    }

    // Lese-Ecken der Spieler behalten die alte Kennung, wenn sie geheimer war.
    let ordner = bereich.ordner.join(leseecke::ORDNER);
    for datei in fs::read_dir(&ordner).into_iter().flatten().flatten().map(|d| d.path()) {
        let nutzer = datei.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if datei.extension().is_none_or(|x| x != "toml") || (enge.is_some() && nutzer != leseecke::ADMIN) {
            continue;
        }
        // Eine unlesbare Lese-Ecke bleibt, wie sie ist; die alte Kennung führt weiter.
        let (Ok(vorher), Ok(alte)) = (ablage::lies_text(&datei), bereich.lese_ecke(&nutzer)) else { continue };
        let mut ecke = alte.clone();
        leseecke_um(&mut ecke, alt.als_str(), neu.als_str());
        if ecke != alte {
            let nachher = toml_text(&ecke, &datei)?;
            merke(datei, vorher, nachher, None);
        }
    }

    for p in fs::read_dir(bereich.praesentationen_ordner()).into_iter().flatten().flatten() {
        let id = p.file_name().to_string_lossy().into_owned();
        let Ok(alte) = bereich.lies_angaben(&id) else { continue };
        if enge.as_ref().is_some_and(|e| !mindestens_so_geheim(&alte.sicht, e)) {
            continue;
        }
        let mut angaben = alte.clone();
        angaben.verweise.iter_mut().filter(|v| v.artikel == alt.als_str()).for_each(|v| v.artikel = neu.to_string());
        if angaben.beigelegt.iter().any(|a| a == alt.als_str()) {
            angaben.beigelegt.retain(|a| a != alt.als_str() && *a != neu.to_string());
            angaben.beigelegt.push(neu.to_string());
        }
        if angaben != alte {
            let datei = p.path().join(crate::praesentationen::ANGABEN);
            let (vorher, nachher) = (ablage::lies_text(&datei)?, toml_text(&angaben, &datei)?);
            merke(datei, vorher, nachher, None);
        }
    }

    // Umschreibliste, gespeicherte Listen und gemerkte Suchen. Die beiden
    // letzten kommen auch zu den Spielern.
    for (name, auch_geheim) in [(super::verlinkung::DATEI, true), (listen::DATEI, false), (ARBEITSBEREICH_DATEI, false)] {
        let datei = bereich.ordner.join(name);
        if !datei.is_file() || (enge.is_some() && !auch_geheim) {
            continue;
        }
        let vorher = ablage::lies_text(&datei)?;
        let nachher = vorher.replace(&format!("\"{alt}\""), &format!("\"{neu}\""));
        merke(datei, vorher, nachher, None);
    }
    Ok(aus)
}

fn schreibe_alle(aenderungen: &[Aenderung], text: impl Fn(&Aenderung) -> &str, sonst: impl Fn(&Aenderung) -> &str) -> Ergebnis<()> {
    for (i, a) in aenderungen.iter().enumerate() {
        if let Err(f) = ablage::schreibe_atomar(&a.pfad, text(a).as_bytes()) {
            // Halbes gibt es nicht: Was schon geschrieben ist, geht zurück.
            for b in &aenderungen[..i] {
                let _ = ablage::schreibe_atomar(&b.pfad, sonst(b).as_bytes());
            }
            return Err(f);
        }
    }
    Ok(())
}

impl Wiki<'_> {
    fn seite(&self, a: &Artikel) -> Ergebnis<Seite> {
        let e = self.verzeichnis.finde(&a.kopf.id).ok_or_else(|| Fehler::ArtikelFehlt(a.kopf.id.to_string()))?;
        let mut auszug = String::new();
        for x in a.absaetze.iter().filter(|x| !listen::ist_liste(&x.text)) {
            if auszug.chars().count() > 600 {
                break;
            }
            auszug.push_str(darstellung::klartext(&x.text).trim());
            auszug.push('\n');
        }
        let kurz: String = auszug.trim().chars().take(600).collect();
        let auszug = if kurz.len() < auszug.trim().len() { format!("{kurz} …") } else { kurz };
        Ok(Seite { wer: self.paarseite(e), bild: self.bildpfad(&a.kopf.bild), nur_spielleitung: e.nur_spielleitung, auszug })
    }

    /// Beide Artikel nebeneinander, mit allem, was zu entscheiden ist.
    pub fn zusammenfuehren_vorschau(&self, bereich: &Arbeitsbereich, auftrag: &Auftrag) -> Ergebnis<Vorschau> {
        let b = lies_beide(self, auftrag)?;
        let (bleibt, weg) = (self.seite(&b.bleibt)?, self.seite(&b.weg)?);
        let hindernis = hindernis(self, &b);
        let mut hinweise = Vec::new();
        if b.enge.is_some() {
            hinweise.push(format!("„{}“ ist geheimer. Seine Angaben bleiben so geheim wie bisher, und Spieler erfahren nichts vom Zusammenführen.", weg.wer.titel));
        } else if bleibt.nur_spielleitung && !mindestens_so_geheim(&b.weg.kopf.sicht, &b.bleibt.kopf.sicht) {
            hinweise.push(format!("„{}“ ist geheimer. Wer „{}“ bisher sah, sieht danach keinen der beiden mehr.", bleibt.wer.titel, weg.wer.titel));
        }
        if b.bleibt.kopf.typ != b.weg.kopf.typ {
            hinweise.push(format!("Die beiden stehen in verschiedenen Kategorien. Der Artikel bleibt in „{}“.", bleibt.wer.kategorie));
        }
        if !b.untereinander.is_empty() {
            hinweise.push(format!("Das zeigt vom einen auf den anderen und fällt weg: {}.", b.untereinander.join("; ")));
        }
        let betroffen = if hindernis.is_some() {
            0
        } else {
            plane(self, bereich, auftrag)?.iter().filter(|a| a.artikel.as_ref().is_some_and(|(k, _)| *k != auftrag.bleibt)).count()
        };
        Ok(Vorschau { bleibt, weg, zeilen: zeilen(self, &b), betroffen, hindernis, hinweise })
    }

    /// Führt zwei Artikel zusammen. Der eine bleibt, der andere geht in den
    /// Papierkorb. Entweder geschieht alles oder nichts.
    pub fn fuehre_zusammen(&self, bereich: &Arbeitsbereich, auftrag: &Auftrag) -> Ergebnis<Rueckweg> {
        let aenderungen = plane(self, bereich, auftrag)?;
        schreibe_alle(&aenderungen, |a| &a.nachher, |a| &a.vorher)?;
        match self.wirf_artikel_weg(&auftrag.weg) {
            Ok(papierkorb) => {
                // Ein unlesbarer Rätselplan hält das Zusammenführen nicht auf.
                let raetselhaken = bereich.ziehe_raetselhaken_um(&auftrag.weg, &auftrag.bleibt).unwrap_or(None);
                Ok(Rueckweg { aenderungen, papierkorb, weg: auftrag.weg.clone(), bleibt: auftrag.bleibt.clone(), raetselhaken })
            }
            Err(f) => {
                schreibe_alle(&aenderungen, |a| &a.vorher, |a| &a.nachher)?;
                Err(f)
            }
        }
    }
}

/// Nimmt ein Zusammenführen ganz zurück. Wurde einer der Artikel seither
/// geändert, geschieht nichts, damit diese Arbeit nicht verloren geht.
/// Einstellungen und Lese-Ecken, die sich seither änderten, bleiben.
pub fn nimm_zurueck(bereich: &Arbeitsbereich, r: &Rueckweg) -> Ergebnis<()> {
    let korb = bereich.papierkorb();
    if !korb.enthaelt(&r.papierkorb) {
        return Err(Fehler::PapierkorbFehlt);
    }
    let (gleich, anders): (Vec<Aenderung>, Vec<Aenderung>) = r.aenderungen.iter().cloned().partition(|a| ablage::lies_text(&a.pfad).is_ok_and(|t| t == a.nachher));
    let titel: Vec<&str> = anders.iter().filter_map(|a| a.artikel.as_ref()).map(|(_, t)| t.as_str()).collect();
    if !titel.is_empty() {
        return Err(Fehler::Zusammenfuehren(format!(
            "Das geht nicht mehr zurück, weil sich seither etwas geändert hat: {}. Der andere Artikel liegt noch im Papierkorb.",
            titel.join(", ")
        )));
    }
    schreibe_alle(&gleich, |a| &a.vorher, |a| &a.nachher)?;
    if let Err(f) = korb.stelle_wieder_her(&r.papierkorb) {
        schreibe_alle(&gleich, |a| &a.nachher, |a| &a.vorher)?;
        return Err(f);
    }
    if let Some(war_neu) = r.raetselhaken {
        let _ = bereich.nimm_raetselhaken_zurueck(&r.weg, &r.bleibt, war_neu);
    }
    Ok(())
}
