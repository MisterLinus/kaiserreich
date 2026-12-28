//! Auto-Verlinkung und Schlagworte.
//!
//! Die App erkennt Namen von Artikeln im Text und schlägt Verweise vor; von
//! selbst ändert sie keinen Text. Erkannt werden Titel, weitere Namen eines
//! Artikels und die Namen der Umschreibliste, auch in gebeugter Form
//! („des Kaiserreiches“). Namen brauchen mindestens drei Buchstaben; ein
//! einzelner Großbuchstabe als Titel (etwa „X“) gilt nur genau so
//! geschrieben. Je Artikel wird nur die erste Nennung eines Ziels
//! vorgeschlagen, und nur, solange er noch nirgends darauf verweist.
//!
//! Was nie vorgeschlagen werden soll (Ausnahmen) und welche Namen auf einen
//! anderen Artikel zeigen (Umschreibliste), steht in `verlinkung.toml` im
//! Arbeitsbereich. Fehlt die Datei, gilt die Umschreibliste aus der
//! Kanka-Zuordnung, soweit sich ihre Namen Artikeln zuordnen lassen.
//!
//! Schlagworte entstehen ohne KI aus dem Text, den Feldern, der Kategorie und
//! den Artikeln, auf die verwiesen wird.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::darstellung::{Darsteller, esc, klartext, verweisziele};
use super::suche::{grundform, grundzeichen};
use super::verzeichnis::Verzeichnis;
use super::{Kurz, Wiki, wert_texte};
use crate::ablage;
use crate::artikel::{Artikel, Feld};
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::sicht::Sicht;

pub const DATEI: &str = "verlinkung.toml";

/// Ausnahmen und Umschreibliste eines Arbeitsbereichs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Verlinkung {
    /// Namen, die nie als Verweis vorgeschlagen werden.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ausnahmen: Vec<String>,
    /// Namen, die auf einen bestimmten Artikel zeigen, etwa „Leandro di
    /// Lorenzo“ auf „Leandro di Lorenzo-Larag“.
    #[serde(default, rename = "umleitung", skip_serializing_if = "Vec::is_empty")]
    pub umleitungen: Vec<Umleitung>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Umleitung {
    pub name: String,
    /// Kennung des Zielartikels.
    pub ziel: String,
}

impl Arbeitsbereich {
    /// Ausnahmen und Umschreibliste. Ohne eigene Datei die Umschreibliste aus
    /// der Kanka-Zuordnung, soweit ihre Ziele als Artikel da sind.
    pub fn verlinkung(&self, verzeichnis: &Verzeichnis) -> Ergebnis<Verlinkung> {
        let datei = self.ordner.join(DATEI);
        if datei.is_file() {
            return toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| Fehler::AufbauUngueltig(format!("{DATEI}: {e}")));
        }
        let mut v = Verlinkung::default();
        if let Ok(Some(zuordnung)) = self.kanka_zuordnung() {
            for u in &zuordnung.umleitungen {
                let gesucht = grundform(u.nach.trim());
                let ziele: Vec<&Kennung> = verzeichnis.eintraege().filter(|e| grundform(&e.titel) == gesucht).map(|e| &e.kennung).collect();
                if let [ziel] = ziele.as_slice() {
                    v.umleitungen.push(Umleitung { name: u.von.trim().to_string(), ziel: ziel.als_str().to_string() });
                }
            }
        }
        Ok(v)
    }

    pub fn speichere_verlinkung(&self, v: &Verlinkung) -> Ergebnis<()> {
        let mut v = v.clone();
        v.ausnahmen = sauber(&v.ausnahmen);
        v.umleitungen.retain(|u| !u.name.trim().is_empty() && Kennung::parse(&u.ziel).is_ok());
        for u in &mut v.umleitungen {
            u.name = u.name.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        let text = toml::to_string_pretty(&v).map_err(|e| Fehler::AufbauUngueltig(e.to_string()))?;
        crate::platte::create_dir_all(&self.ordner).map_err(Fehler::datei(&self.ordner))?;
        ablage::schreibe_atomar(&self.ordner.join(DATEI), text.as_bytes())
    }
}

/// Getrimmt, ohne Leere und ohne Doppelte (nach Vergleichsform), Reihenfolge bleibt.
pub(crate) fn sauber(liste: &[String]) -> Vec<String> {
    let mut gesehen = HashSet::new();
    liste
        .iter()
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|t| !t.is_empty() && gesehen.insert(grundform(t)))
        .collect()
}

// ---------- Namen erkennen ----------

/// Endungen, mit denen ein Name gebeugt im Text stehen darf.
pub(crate) const ENDUNGEN: &[&str] = &["ens", "ern", "es", "en", "er", "ns", "s", "e", "n", ""];

struct Name {
    /// Der Name in Vergleichsform, Zeichen für Zeichen.
    zeichen: Vec<char>,
    /// Ein einzelner Großbuchstabe: gilt nur genau so geschrieben, ohne Endung.
    genau: bool,
    anzeige: String,
    ziele: Vec<Kennung>,
    /// Heißt so auch ein Monat eines Weltkalenders: Dann gilt der Name
    /// nicht, wo er Teil eines Datums ist (0.6.12).
    monat: bool,
}

/// Alle erkennbaren Namen, nach ihrem ersten Zeichen.
pub struct Namensindex {
    namen: Vec<Name>,
    nach_anfang: HashMap<char, Vec<usize>>,
}

/// Ob ein Name erkannt werden darf: ab drei Buchstaben, oder ein einzelner Großbuchstabe.
fn erkennbar(name: &str) -> Option<bool> {
    let anzahl = name.chars().count();
    if anzahl >= 3 {
        return Some(false);
    }
    let mut z = name.chars();
    match (z.next(), z.next()) {
        (Some(c), None) if c.is_alphabetic() && c.is_uppercase() => Some(true),
        _ => None,
    }
}

impl Namensindex {
    pub fn neu(verzeichnis: &Verzeichnis, verlinkung: &Verlinkung) -> Self {
        let ausnahmen: HashSet<String> = verlinkung.ausnahmen.iter().map(|a| grundform(a.trim())).collect();
        let mut nach_form: BTreeMap<String, (String, Vec<Kennung>)> = BTreeMap::new();
        for e in verzeichnis.eintraege() {
            for n in std::iter::once(&e.titel).chain(&e.such.namen) {
                let n = n.split_whitespace().collect::<Vec<_>>().join(" ");
                let eintrag = nach_form.entry(grundform(&n)).or_insert_with(|| (n.clone(), Vec::new()));
                if !eintrag.1.contains(&e.kennung) {
                    eintrag.1.push(e.kennung.clone());
                }
            }
        }
        // Die Umschreibliste geht vor: Ihr Name zeigt nur auf ihr Ziel.
        for u in &verlinkung.umleitungen {
            let Ok(ziel) = Kennung::parse(&u.ziel) else { continue };
            if verzeichnis.finde(&ziel).is_none() {
                continue;
            }
            let n = u.name.split_whitespace().collect::<Vec<_>>().join(" ");
            nach_form.insert(grundform(&n), (n, vec![ziel]));
        }
        let mut namen = Vec::new();
        for (form, (anzeige, mut ziele)) in nach_form {
            ziele.sort();
            if ausnahmen.contains(&form) {
                continue;
            }
            let Some(genau) = erkennbar(&anzeige) else { continue };
            namen.push(Name { zeichen: if genau { anzeige.chars().collect() } else { form.chars().collect() }, genau, anzeige, ziele, monat: false });
        }
        let mut nach_anfang: HashMap<char, Vec<usize>> = HashMap::new();
        for (i, n) in namen.iter().enumerate() {
            nach_anfang.entry(grundzeichen(n.zeichen[0])).or_default().push(i);
        }
        for liste in nach_anfang.values_mut() {
            liste.sort_by_key(|&i| std::cmp::Reverse(namen[i].zeichen.len()));
        }
        Self { namen, nach_anfang }
    }

    /// Merkt sich, welche Namen auch Monate sind. „1. Demes“, „3. bis 5. Demes“
    /// und „Demes 788“ sind Daten und kein Anlass für einen Verweis; „im
    /// Demes“ bleibt einer.
    pub fn mit_monaten<'a>(mut self, monate: impl IntoIterator<Item = &'a str>) -> Self {
        let formen: HashSet<Vec<char>> = monate.into_iter().map(|m| grundform(&m.split_whitespace().collect::<Vec<_>>().join(" ")).chars().collect()).collect();
        for n in &mut self.namen {
            n.monat = !n.genau && formen.contains(&n.zeichen);
        }
        self
    }

    /// Die Namen in einem Absatz: Stelle in Bytes (Anfang, Ende) und welcher Name.
    fn in_text(&self, text: &str) -> Vec<(usize, usize, usize)> {
        let t = text.trim_start();
        if t.starts_with('#') || t.starts_with("```") || t.starts_with("<!--") && t.trim_end().ends_with("-->") {
            return Vec::new();
        }
        let z: Vec<char> = text.chars().collect();
        let g: Vec<char> = z.iter().map(|&c| grundzeichen(c)).collect();
        let frei = freie_stellen(&z);
        let bytes: Vec<usize> = text.char_indices().map(|(b, _)| b).chain(std::iter::once(text.len())).collect();
        let wortzeichen = |c: char| c.is_alphanumeric();
        let mut funde = Vec::new();
        let mut i = 0;
        while i < z.len() {
            let anfang = frei[i] && wortzeichen(z[i]) && (i == 0 || !wortzeichen(z[i - 1]));
            let mut treffer = None;
            if anfang && let Some(liste) = self.nach_anfang.get(&g[i]) {
                for &n in liste {
                    let name = &self.namen[n];
                    let ende = i + name.zeichen.len();
                    if ende > z.len() || !frei[i..ende].iter().all(|&f| f) {
                        continue;
                    }
                    let passt = if name.genau { z[i..ende] == name.zeichen[..] } else { g[i..ende] == name.zeichen[..] };
                    if !passt {
                        continue;
                    }
                    let endungen: &[&str] = if name.genau { &[""] } else { ENDUNGEN };
                    let mit_endung = endungen.iter().find_map(|e| {
                        let e: Vec<char> = e.chars().collect();
                        let bis = ende + e.len();
                        (bis <= z.len() && g[ende..bis] == e[..] && z.get(bis).is_none_or(|&c| !wortzeichen(c)) && frei[ende..bis].iter().all(|&f| f)).then_some(bis)
                    });
                    if let Some(bis) = mit_endung {
                        treffer = Some((bis, n));
                        break;
                    }
                }
            }
            match treffer {
                Some((bis, n)) => {
                    if !(self.namen[n].monat && im_datum(&z, i, bis)) {
                        funde.push((bytes[i], bytes[bis], n));
                    }
                    i = bis;
                }
                None => i += 1,
            }
        }
        funde
    }
}

/// Ob ein Monatsname an dieser Stelle zu einem Datum gehört: Davor steht
/// eine Tageszahl mit Punkt, oder dahinter eine Jahreszahl.
fn im_datum(z: &[char], von: usize, bis: usize) -> bool {
    let mut v = von;
    while v > 0 && z[v - 1] == ' ' {
        v -= 1;
    }
    let tag = v >= 2 && z[v - 1] == '.' && z[v - 2].is_ascii_digit();
    let mut n = bis;
    while n < z.len() && z[n] == ' ' {
        n += 1;
    }
    let jahr = n > bis && n < z.len() && z[n].is_ascii_digit();
    tag || jahr
}

/// Wo im Text ein Name stehen darf: nicht in Verweisen, Bildern, Code,
/// HTML und Webadressen.
fn freie_stellen(z: &[char]) -> Vec<bool> {
    let mut frei = vec![true; z.len()];
    let mut sperre = |von: usize, bis: usize| frei[von..bis.min(z.len())].iter_mut().for_each(|f| *f = false);
    let mut i = 0;
    while i < z.len() {
        let c = z[i];
        let bis = match c {
            '`' => z[i + 1..].iter().position(|&x| x == '`').map(|p| i + 1 + p + 1),
            '<' => z[i + 1..].iter().position(|&x| x == '>').map(|p| i + 1 + p + 1),
            '[' => link_ende(z, i),
            '!' if z.get(i + 1) == Some(&'[') => link_ende(z, i + 1),
            'h' if z[i..].starts_with(&['h', 't', 't', 'p']) => Some(z[i..].iter().position(|c| c.is_whitespace()).map_or(z.len(), |p| i + p)),
            _ => None,
        };
        match bis {
            Some(bis) => {
                sperre(i, bis);
                i = bis;
            }
            None => i += 1,
        }
    }
    frei
}

/// Das Ende von `[Text](ziel)` ab der öffnenden eckigen Klammer.
fn link_ende(z: &[char], von: usize) -> Option<usize> {
    let mut tiefe = 0;
    let mut i = von;
    while i < z.len() {
        match z[i] {
            '[' => tiefe += 1,
            ']' => {
                tiefe -= 1;
                if tiefe == 0 {
                    break;
                }
            }
            _ => {}
        }
        i += 1;
    }
    if z.get(i + 1) != Some(&'(') {
        return None;
    }
    z[i + 2..].iter().position(|&c| c == ')').map(|p| i + 2 + p + 1)
}

/// Eine unverlinkte Nennung eines Artikels.
#[derive(Debug, Clone, PartialEq)]
pub struct Fund {
    pub absatz: usize,
    pub start: usize,
    pub ende: usize,
    pub text: String,
    /// Welcher Name (Stelle im Namensindex).
    name: usize,
    pub ziele: Vec<Kennung>,
}

/// Die Nennungen in den Absätzen eines Artikels, die einen Verweis
/// bekommen könnten: je Ziel nur die erste, und nur, solange der Artikel
/// noch nirgends auf das Ziel verweist. Der Artikel selbst zählt nicht.
pub fn nennungen(index: &Namensindex, eigene: Option<&Kennung>, absaetze: &[String]) -> Vec<Fund> {
    let verlinkt: HashSet<String> = absaetze.iter().flat_map(|a| verweisziele(a)).collect();
    let mut gemeldet: HashSet<Kennung> = HashSet::new();
    let mut funde = Vec::new();
    for (nr, text) in absaetze.iter().enumerate() {
        for (start, ende, n) in index.in_text(text) {
            let ziele: Vec<Kennung> = index.namen[n].ziele.iter().filter(|z| Some(*z) != eigene).cloned().collect();
            if ziele.is_empty() || ziele.iter().any(|z| verlinkt.contains(z.als_str()) || gemeldet.contains(z)) {
                continue;
            }
            gemeldet.extend(ziele.iter().cloned());
            funde.push(Fund { absatz: nr, start, ende, text: text[start..ende].to_string(), name: n, ziele });
        }
    }
    funde
}

// ---------- Für den Editor ----------

/// Ein Vorschlag im Editor: diese Stelle könnte auf einen Artikel verweisen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vorschlag {
    pub nr: usize,
    pub absatz: usize,
    /// Stelle im Absatz, in Bytes.
    pub start: usize,
    pub ende: usize,
    pub text: String,
    /// Ein Ziel oder mehrere zur Wahl, wenn Artikel gleich heißen.
    pub ziele: Vec<Kurz>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Vorschlaege {
    pub vorschlaege: Vec<Vorschlag>,
    /// Für jeden Absatz mit Vorschlägen die Darstellung mit markierten Namen.
    pub html: BTreeMap<usize, String>,
}

impl Wiki<'_> {
    /// Verweis-Vorschläge für die Absätze eines Artikels im Editor.
    pub fn vorschlaege(&self, verlinkung: &Verlinkung, kennung: Option<&str>, absaetze: &[String]) -> Vorschlaege {
        let index = Namensindex::neu(self.verzeichnis, verlinkung).mit_monaten(self.kalenderwerk().kalender.iter().flat_map(|k| k.regeln.monate.iter().map(|m| m.name.as_str())));
        let eigene = kennung.and_then(|k| Kennung::parse(k).ok());
        let funde = nennungen(&index, eigene.as_ref(), absaetze);
        let vorschlaege: Vec<Vorschlag> = funde
            .iter()
            .enumerate()
            .map(|(nr, f)| Vorschlag {
                nr,
                absatz: f.absatz,
                start: f.start,
                ende: f.ende,
                text: f.text.clone(),
                ziele: f.ziele.iter().filter_map(|z| self.verzeichnis.finde(z)).map(|e| self.kurz(e)).collect(),
            })
            .collect();
        let ziel = |k: &str| self.ziel(k);
        let mut d = Darsteller::neu(&ziel);
        let mut html = BTreeMap::new();
        for (nr, text) in absaetze.iter().enumerate() {
            let mut markiert = text.clone();
            let hier: Vec<&Vorschlag> = vorschlaege.iter().filter(|v| v.absatz == nr).collect();
            if hier.is_empty() {
                continue;
            }
            for v in hier.iter().rev() {
                markiert.replace_range(v.start..v.ende, &format!("[{}](vorschlag:{})", v.text, v.nr));
            }
            html.insert(nr, self.mit_bildpfaden(d.absatz(&markiert).0));
        }
        Vorschlaege { vorschlaege, html }
    }
}

// ---------- Prüflauf über das ganze Wiki ----------

/// Eine unverlinkte Nennung im Prüflauf.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stelle {
    pub artikel: Kurz,
    pub absatz: usize,
    pub start: usize,
    pub ende: usize,
    pub text: String,
    /// Die Umgebung als HTML, der Name in `<mark>`.
    pub ausschnitt: String,
    /// Der Absatz ist nur für die Spielleitung.
    pub geheim: bool,
}

/// Alle unverlinkten Nennungen eines Namens.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Erwaehnungen {
    pub name: String,
    pub ziele: Vec<Kurz>,
    pub stellen: Vec<Stelle>,
}

/// Ein Verweis, der gesetzt (oder wieder entfernt) werden soll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Setzung {
    pub artikel: String,
    pub absatz: usize,
    pub start: usize,
    pub ende: usize,
    pub text: String,
    pub ziel: String,
}

/// So viele Zeichen Umgebung zeigt ein Ausschnitt auf jeder Seite.
const UMGEBUNG: usize = 70;

fn ausschnitt(text: &str, start: usize, ende: usize) -> String {
    let davor: Vec<char> = klartext(&text[..start]).chars().collect();
    let danach: Vec<char> = klartext(&text[ende..]).chars().collect();
    let davor: String = if davor.len() > UMGEBUNG { format!("…{}", davor[davor.len() - UMGEBUNG..].iter().collect::<String>()) } else { davor.iter().collect() };
    let danach: String = if danach.len() > UMGEBUNG { format!("{}…", danach[..UMGEBUNG].iter().collect::<String>()) } else { danach.iter().collect() };
    // Klartext lässt am Rand stehende Leerzeichen weg; sie gehören wieder hin.
    let luecke_vorn = if text[..start].ends_with(char::is_whitespace) && !davor.is_empty() { " " } else { "" };
    let luecke_hinten = if text[ende..].starts_with(char::is_whitespace) && !danach.is_empty() { " " } else { "" };
    format!("{}{luecke_vorn}<mark>{}</mark>{luecke_hinten}{}", esc(&davor), esc(&klartext(&text[start..ende])), esc(&danach))
}

impl Wiki<'_> {
    /// Alle unverlinkten Nennungen im ganzen Wiki, nach Namen gruppiert, die
    /// häufigsten zuerst.
    pub fn unverlinkte(&self, verlinkung: &Verlinkung) -> Vec<Erwaehnungen> {
        let index = Namensindex::neu(self.verzeichnis, verlinkung).mit_monaten(self.kalenderwerk().kalender.iter().flat_map(|k| k.regeln.monate.iter().map(|m| m.name.as_str())));
        let mut gruppen: BTreeMap<usize, Erwaehnungen> = BTreeMap::new();
        for e in self.verzeichnis.eintraege() {
            let Ok(artikel) = self.verzeichnis.lies(&e.kennung) else { continue };
            let texte: Vec<String> = artikel.absaetze.iter().map(|a| a.text.clone()).collect();
            for f in nennungen(&index, Some(&e.kennung), &texte) {
                let geheim = artikel.absaetze[f.absatz].id.as_ref().and_then(|id| artikel.kopf.absaetze.get(id)).and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle);
                let gruppe = gruppen.entry(f.name).or_insert_with(|| Erwaehnungen {
                    name: index.namen[f.name].anzeige.clone(),
                    ziele: f.ziele.iter().filter_map(|z| self.verzeichnis.finde(z)).map(|z| self.kurz(z)).collect(),
                    stellen: Vec::new(),
                });
                gruppe.stellen.push(Stelle {
                    artikel: self.kurz(e),
                    absatz: f.absatz,
                    start: f.start,
                    ende: f.ende,
                    ausschnitt: ausschnitt(&texte[f.absatz], f.start, f.ende),
                    text: f.text,
                    geheim,
                });
            }
        }
        let mut liste: Vec<Erwaehnungen> = gruppen.into_values().collect();
        for g in &mut liste {
            g.stellen.sort_by(|a, b| super::vergleich(&a.artikel.titel, &b.artikel.titel));
        }
        liste.sort_by(|a, b| b.stellen.len().cmp(&a.stellen.len()).then_with(|| super::vergleich(&a.name, &b.name)));
        liste
    }
}

/// Setzt Verweise. Eine Stelle, deren Text sich inzwischen geändert hat,
/// bleibt unberührt. Liefert, wie viele gesetzt wurden.
pub fn verlinke(verzeichnis: &Verzeichnis, setzungen: &[Setzung]) -> Ergebnis<usize> {
    verlinke_mit_wechsel(verzeichnis, setzungen).map(|g| g.anzahl)
}

/// Ein Absatz vor und nach dem Setzen von Verweisen (0.6.11). Damit lässt
/// sich das Setzen Zeichen für Zeichen zurücknehmen und wiederholen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Absatzwechsel {
    pub artikel: String,
    pub absatz: usize,
    pub vorher: String,
    pub nachher: String,
    /// Wie viele Verweise dabei gesetzt wurden.
    pub stellen: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gesetzt {
    pub anzahl: usize,
    pub wechsel: Vec<Absatzwechsel>,
}

/// Wie [`verlinke`], und dazu jeder geänderte Absatz vorher und nachher.
pub fn verlinke_mit_wechsel(verzeichnis: &Verzeichnis, setzungen: &[Setzung]) -> Ergebnis<Gesetzt> {
    let mut wechsel: Vec<Absatzwechsel> = Vec::new();
    let anzahl = aendere(
        verzeichnis,
        setzungen,
        |text, s| {
            (text.get(s.start..s.ende) == Some(s.text.as_str())).then(|| {
                let mut neu = text.to_string();
                neu.replace_range(s.start..s.ende, &format!("[{}](artikel:{})", s.text, s.ziel));
                neu
            })
        },
        |s, vorher, nachher| match wechsel.iter_mut().find(|w| w.artikel == s.artikel && w.absatz == s.absatz) {
            Some(w) => {
                w.nachher = nachher.to_string();
                w.stellen += 1;
            }
            None => wechsel.push(Absatzwechsel { artikel: s.artikel.clone(), absatz: s.absatz, vorher: vorher.to_string(), nachher: nachher.to_string(), stellen: 1 }),
        },
    )?;
    Ok(Gesetzt { anzahl, wechsel })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Gewechselt {
    /// Verweise, die zurückgenommen oder wieder gesetzt sind.
    pub stellen: usize,
    /// Verweise in Absätzen, die sich inzwischen geändert haben. Die bleiben, wie sie sind.
    pub ausgelassen: usize,
}

/// Nimmt gesetzte Verweise zurück (`zurueck`) oder setzt sie wieder. Ein
/// Absatz wird nur angefasst, wenn er genau so dasteht wie erwartet; hat ihn
/// inzwischen jemand geändert, bleibt er.
pub fn wechsle_absaetze(verzeichnis: &Verzeichnis, wechsel: &[Absatzwechsel], zurueck: bool) -> Ergebnis<Gewechselt> {
    let mut je_artikel: BTreeMap<&str, Vec<&Absatzwechsel>> = BTreeMap::new();
    for w in wechsel {
        je_artikel.entry(w.artikel.as_str()).or_default().push(w);
    }
    let mut aus = Gewechselt::default();
    for (kennung, liste) in je_artikel {
        let datei = Kennung::parse(kennung).ok().and_then(|k| verzeichnis.datei(&k));
        let Some(mut artikel) = datei.as_ref().and_then(|d| Artikel::lies_datei(d).ok()) else {
            aus.ausgelassen += liste.iter().map(|w| w.stellen).sum::<usize>();
            continue;
        };
        let mut geaendert = false;
        for w in liste {
            let (von, nach) = if zurueck { (&w.nachher, &w.vorher) } else { (&w.vorher, &w.nachher) };
            // Am gewohnten Platz, oder dort, wohin der Absatz inzwischen gerückt ist.
            let hier = artikel.absaetze.get(w.absatz).is_some_and(|a| a.text == *von);
            let orte: Vec<usize> = artikel.absaetze.iter().enumerate().filter(|(_, a)| a.text == *von).map(|(i, _)| i).collect();
            let ziel = if hier { Some(w.absatz) } else if orte.len() == 1 { Some(orte[0]) } else { None };
            match ziel {
                Some(i) => {
                    artikel.absaetze[i].text = nach.clone();
                    aus.stellen += w.stellen;
                    geaendert = true;
                }
                // Steht schon da, was dastehen soll, ist nichts zu tun und nichts ausgelassen.
                None if artikel.absaetze.iter().any(|a| a.text == *nach) => {}
                None => aus.ausgelassen += w.stellen,
            }
        }
        if let (true, Some(d)) = (geaendert, &datei) {
            artikel.speichere_datei(d)?;
        }
    }
    Ok(aus)
}

/// Nimmt gesetzte Verweise wieder heraus; der Text bleibt.
pub fn entlinke(verzeichnis: &Verzeichnis, setzungen: &[Setzung]) -> Ergebnis<usize> {
    aendere(
        verzeichnis,
        setzungen,
        |text, s| {
            let verweis = format!("[{}](artikel:{})", s.text, s.ziel);
            // Davor gesetzte Verweise haben den Text verlängert: Die alte Stelle
            // kann mitten in einem Zeichen liegen, etwa in einem Umlaut (0.6.11).
            let ab = (0..=s.start.min(text.len())).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0);
            text[ab..].find(&verweis).map(|p| {
                let mut neu = text.to_string();
                neu.replace_range(ab + p..ab + p + verweis.len(), &s.text);
                neu
            })
        },
        |_, _, _| {},
    )
}

fn aendere(verzeichnis: &Verzeichnis, setzungen: &[Setzung], aendern: impl Fn(&str, &Setzung) -> Option<String>, mut merke: impl FnMut(&Setzung, &str, &str)) -> Ergebnis<usize> {
    let mut je_artikel: BTreeMap<&str, Vec<&Setzung>> = BTreeMap::new();
    for s in setzungen {
        je_artikel.entry(s.artikel.as_str()).or_default().push(s);
    }
    let mut anzahl = 0;
    for (kennung, mut liste) in je_artikel {
        let Some(datei) = verzeichnis.datei(&Kennung::parse(kennung)?) else { continue };
        let mut artikel = Artikel::lies_datei(&datei)?;
        // Von hinten nach vorn, damit die Stellen davor gültig bleiben.
        liste.sort_by_key(|a| std::cmp::Reverse((a.absatz, a.start)));
        let mut geaendert = false;
        for s in liste {
            let Some(absatz) = artikel.absaetze.get_mut(s.absatz) else { continue };
            if let Some(neu) = aendern(&absatz.text, s) {
                merke(s, &absatz.text, &neu);
                absatz.text = neu;
                anzahl += 1;
                geaendert = true;
            }
        }
        if geaendert {
            artikel.speichere_datei(&datei)?;
        }
    }
    Ok(anzahl)
}

// ---------- Schlagworte ----------

/// So viele Schlagworte schlägt das Skript höchstens vor.
pub const SCHLAGWORTE: usize = 5;

/// Wörter, die nie Schlagworte werden: Füllwörter und Wörter, die oft groß
/// am Satzanfang stehen.
pub(crate) const FUELLWOERTER: &[&str] = &[
    "aber", "alle", "allem", "allen", "aller", "alles", "also", "andere", "anderen", "anderem", "anderer", "anderes", "auch", "auf", "aus", "bei", "beim", "bereits",
    "bis", "bisher", "damit", "dann", "darauf", "daraus", "darin", "darum", "dass", "dabei", "dadurch", "dafur", "dagegen", "daher", "danach", "davon", "dazu", "dein",
    "deine", "dem", "den", "denen", "denn", "der", "deren", "des", "dessen", "dich", "die", "dies", "diese", "diesem", "diesen", "dieser", "dieses", "doch", "dort",
    "durch", "eben", "ein", "eine", "einem", "einen", "einer", "eines", "einige", "einigen", "einmal", "etwa", "etwas", "euch", "fast", "fur", "ganz", "gar", "gegen",
    "genau", "gerade", "gibt", "haben", "hatte", "hatten", "hier", "hinter", "ihm", "ihn", "ihnen", "ihr", "ihre", "ihrem", "ihren", "ihrer", "ihres", "immer",
    "indem", "jedoch", "jede", "jedem", "jeden", "jeder", "jedes", "jene", "jenem", "jenen", "jener", "jenes", "jetzt", "kann", "kein", "keine", "keinem", "keinen",
    "keiner", "konnen", "konnte", "konnten", "lange", "mehr", "mein", "meine", "mich", "mit", "muss", "musste", "nach", "nachdem", "neben", "nicht", "nichts", "noch",
    "nun", "nur", "oder", "ohne", "schon", "sehr", "sein", "seine", "seinem", "seinen", "seiner", "seines", "seit", "selbst", "sich", "sie", "sind", "so", "sodass",
    "solche", "soll", "sollte", "sondern", "sowie", "spater", "uber", "um", "und", "uns", "unter", "viele", "vielen", "vom", "von", "vor", "wahrend", "war", "waren",
    "warum", "was", "weil", "weiter", "welche", "welchem", "welchen", "welcher", "welches", "wenn", "wer", "werden", "wie", "wieder", "will", "wird", "wurde",
    "wurden", "zum", "zur", "zwar", "zwischen", "heute", "damals", "spaeter", "zudem", "jahr", "jahre", "jahren", "zeit", "teil", "seite", "weise", "art", "ende",
    "anfang", "beginn", "laufe", "grund", "falle", "fall",
];

/// Die gemeinsame Form gebeugter Wörter: „Kaiserreiches“ und „Kaiserreich“ gehören zusammen.
pub(super) fn stamm(form: &str) -> String {
    for endung in ["es", "en", "er", "s", "n", "e"] {
        if let Some(rest) = form.strip_suffix(endung)
            && rest.chars().count() >= 4
        {
            return rest.to_string();
        }
    }
    form.to_string()
}

#[derive(Default)]
struct Kandidat {
    punkte: f32,
    /// Schreibweisen mit ihrer Häufigkeit.
    formen: BTreeMap<String, u32>,
}

impl Kandidat {
    fn anzeige(&self) -> String {
        // Die häufigste Schreibweise, bei Gleichstand die kürzeste.
        self.formen.iter().max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.chars().count().cmp(&a.0.chars().count()))).map(|(f, _)| f.clone()).unwrap_or_default()
    }
}

impl Wiki<'_> {
    /// Bis zu fünf Schlagworte für einen Artikel, ohne KI: bedeutungstragende
    /// Wörter des Textes, Feldwerte, die (Unter-)Kategorie und die Artikel,
    /// auf die er verweist. Es zählt nur, was alle sehen dürfen.
    pub fn schlagworte(&self, artikel: &Artikel) -> Vec<String> {
        let k = &artikel.kopf;
        let mut kandidaten: HashMap<String, Kandidat> = HashMap::new();
        // Ein Verweis über eine frühere Kennung zählt nicht: Er blieb beim
        // Zusammenführen nur stehen, wenn die Verbindung nicht offen ist.
        let direkt = |e: &super::verzeichnis::Eintrag, ziel: &str| !e.nur_spielleitung && e.kennung.als_str() == ziel.trim();
        let mut nimm = |wort: &str, punkte: f32| {
            let wort = wort.split_whitespace().collect::<Vec<_>>().join(" ");
            if wort.is_empty() {
                return;
            }
            let k = kandidaten.entry(stamm(&grundform(&wort))).or_default();
            k.punkte += punkte;
            *k.formen.entry(wort).or_default() += 1;
        };

        let offen: Vec<&str> = artikel
            .absaetze
            .iter()
            .filter(|a| !a.id.as_ref().and_then(|id| k.absaetze.get(id)).and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle))
            .filter(|a| !super::listen::ist_liste(&a.text))
            .map(|a| a.text.as_str())
            .collect();

        // Wörter des Textes: großgeschriebene, also meist Hauptwörter und Namen.
        for text in &offen {
            let ueberschrift = text.trim_start().starts_with('#');
            let mut satzanfang = true;
            for teil in klartext(text.trim_start_matches('#')).split_inclusive(|c: char| !c.is_alphanumeric()) {
                let wort: String = teil.chars().take_while(|c| c.is_alphanumeric()).collect();
                let rest = &teil[wort.len()..];
                if wort.chars().count() >= 4
                    && wort.chars().next().is_some_and(char::is_uppercase)
                    && !wort.chars().all(|c| c.is_numeric())
                    && !FUELLWOERTER.contains(&grundform(&wort).as_str())
                {
                    nimm(&wort, if ueberschrift { 2.0 } else if satzanfang { 0.4 } else { 1.0 });
                }
                if !wort.is_empty() {
                    satzanfang = false;
                }
                if rest.contains(['.', '!', '?', ':']) {
                    satzanfang = true;
                }
            }
        }

        // Feldwerte; Verweise zählen mit dem Titel ihres Ziels.
        for (name, feld) in &k.felder {
            let verweisfeld = self.aufbau.kategorie(&k.typ).is_some_and(|c| c.felder.iter().any(|f| f.kennung == *name && f.art == crate::aufbau::Feldart::Verweis));
            let werte = match feld {
                Feld::Einfach(w) => wert_texte(w),
                Feld::Angaben(liste) => liste.iter().filter(|a| a.sicht.as_ref().is_none_or(|s| *s == Sicht::Alle)).flat_map(|a| wert_texte(&a.wert)).collect(),
            };
            for w in werte {
                let w = match self.verzeichnis.finde_str(&w) {
                    Some(e) if !direkt(e, &w) => continue,
                    Some(e) => e.titel.clone(),
                    // Die Kennung eines Artikels, den es nicht (mehr) gibt.
                    None if self.im_papierkorb(&w).is_some() || verweisfeld && crate::kennung::Kennung::parse(&w).is_ok() => continue,
                    None => w,
                };
                if w.split_whitespace().count() <= 3 && w.chars().any(char::is_alphabetic) {
                    nimm(&w, 3.0);
                }
            }
        }

        // Die Unter-Kategorie, sonst die Kategorie.
        match &k.unter {
            Some(u) => nimm(u, 1.5),
            None => {
                if let Some(c) = self.aufbau.kategorie(&k.typ) {
                    nimm(&c.name, 1.0);
                }
            }
        }

        // Artikel, auf die verwiesen wird, und ihre Unter-Kategorien.
        let mut ziele: Vec<String> = offen.iter().flat_map(|t| verweisziele(t)).collect();
        ziele.dedup();
        for z in ziele.iter().filter_map(|z| self.verzeichnis.finde_str(z).filter(|e| direkt(e, z))).filter(|e| e.kennung != k.id) {
            nimm(&z.titel, 2.0);
            if let Some(u) = &z.unter {
                nimm(u, 0.5);
            }
        }

        // Was ohnehin gefunden wird, braucht kein Schlagwort.
        let mut schon: HashSet<String> = HashSet::new();
        for n in std::iter::once(&k.titel).chain(&k.namen).chain(&k.tags) {
            schon.insert(stamm(&grundform(n)));
            for w in n.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 4) {
                schon.insert(stamm(&grundform(w)));
            }
        }
        let mut liste: Vec<(f32, String)> =
            kandidaten.into_iter().filter(|(s, k)| !schon.contains(s) && k.punkte >= 1.0).map(|(_, k)| (k.punkte, k.anzeige())).collect();
        liste.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| super::vergleich(&a.1, &b.1)));
        liste.into_iter().take(SCHLAGWORTE).map(|(_, w)| w).collect()
    }

    /// Beim endgültigen Löschen eines Artikels: Danach kennt niemand mehr
    /// seinen Namen. Darum verlieren die Schlagworte der übrigen Artikel seine
    /// Kennung und, wo sie nicht selbst festgelegt sind, seine Namen, außer
    /// sie stehen dort offen im Artikel. Liefert die Zahl der geänderten.
    pub fn vergiss_schlagworte_von(&self, geloescht: &Artikel) -> Ergebnis<usize> {
        use super::verzeichnis::{offene_worte, selbst_gewaehlt, steht_da, wortform};
        let g = &geloescht.kopf;
        let namen: HashSet<String> = std::iter::once(&g.titel).chain(&g.namen).map(|n| wortform(n)).collect();
        // Ein anderer Artikel mit demselben Titel, den alle sehen, darf bleiben.
        let vergeben: HashSet<String> = self.verzeichnis.eintraege().filter(|e| !e.nur_spielleitung).map(|e| wortform(&e.titel)).collect();
        let ziel = |k: &str| self.verzeichnis.finde_str(k).filter(|e| !e.nur_spielleitung).map(|e| (e.titel.clone(), e.unter.clone()));
        let mut anzahl = 0;
        for e in self.verzeichnis.eintraege() {
            let betroffen = |w: &String| w.trim() == g.id.als_str() || namen.contains(&wortform(w)) && !vergeben.contains(&wortform(w));
            if e.kennung == g.id || !e.such.schlagworte.iter().any(betroffen) {
                continue;
            }
            let Some(datei) = self.verzeichnis.datei(&e.kennung) else { continue };
            let Ok(mut artikel) = Artikel::lies_datei(&datei) else { continue };
            let offen = offene_worte(&artikel, self.aufbau, &ziel);
            let selbst = selbst_gewaehlt(&artikel.kopf);
            let vorher = artikel.kopf.schlagworte.len();
            artikel.kopf.schlagworte.retain(|w| !betroffen(w) || w.trim() != g.id.als_str() && (selbst || steht_da(&offen, &wortform(w))));
            if artikel.kopf.schlagworte.len() != vorher {
                ablage::schreibe_atomar(&datei, artikel.schreibe()?.as_bytes())?;
                anzahl += 1;
            }
        }
        Ok(anzahl)
    }

    /// Erzeugt die Schlagworte aller Artikel neu, deren Schlagworte nicht
    /// festgeschrieben sind. Liefert, wie viele Artikel sich geändert haben.
    /// Der Änderungszeitpunkt der Artikel bleibt dabei, wie er war.
    pub fn erzeuge_schlagworte(&self) -> Ergebnis<usize> {
        let mut anzahl = 0;
        for e in self.verzeichnis.eintraege() {
            let Some(datei) = self.verzeichnis.datei(&e.kennung) else { continue };
            let Ok(mut artikel) = Artikel::lies_datei(&datei) else { continue };
            if artikel.kopf.schlagworte_fest {
                continue;
            }
            let neu = self.schlagworte(&artikel);
            if neu != artikel.kopf.schlagworte {
                artikel.kopf.schlagworte = neu;
                artikel.raeume_auf();
                ablage::schreibe_atomar(&datei, artikel.schreibe()?.as_bytes())?;
                anzahl += 1;
            }
        }
        Ok(anzahl)
    }
}

// ---------- Schlagworte aus Dateien (etwa von einer KI) ----------

/// Eine Zeile einer Schlagwort-Datei (JSON Lines).
#[derive(Debug, Clone, Deserialize)]
struct Schlagwortzeile {
    entity_id: u64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    schlagworte: Vec<String>,
}

/// Was beim Einlesen mit einem Artikel geschieht, samt dem bisherigen Stand
/// für das Zurücknehmen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Uebernahme {
    pub kennung: String,
    pub titel: String,
    /// Der Name, wie er in der Datei steht.
    pub name: String,
    /// Name in der Datei und Titel stimmen überein.
    pub name_passt: bool,
    pub schlagworte: Vec<String>,
    pub alt: Vec<String>,
    pub alt_fest: bool,
}

/// Die Vorschau vor dem Einlesen.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Schlagwortplan {
    pub uebernahmen: Vec<Uebernahme>,
    /// Kanka-Nummern ohne passenden Artikel, mit dem Namen aus der Datei.
    pub ohne_artikel: Vec<(u64, String)>,
    /// Zeilen, die sich nicht lesen ließen: „Datei, Zeile: Grund“.
    pub fehlerhaft: Vec<String>,
    /// Nummern, die mehrfach vorkommen; es gilt die letzte Zeile.
    pub doppelt: Vec<u64>,
}

/// Name und Titel gelten als gleich, wenn sie sich nur in Groß- und
/// Kleinschreibung, Umlauten oder Leerzeichen unterscheiden.
pub(crate) fn gleicher_name(a: &str, b: &str) -> bool {
    let f = |t: &str| grundform(&t.split_whitespace().collect::<Vec<_>>().join(" "));
    f(a) == f(b)
}

impl Wiki<'_> {
    /// Liest Schlagwort-Dateien (Name und Inhalt) und zeigt, was sie ändern würden.
    pub fn pruefe_schlagworte(&self, dateien: &[(String, String)]) -> Schlagwortplan {
        let mut plan = Schlagwortplan::default();
        let mut je_nummer: BTreeMap<u64, Schlagwortzeile> = BTreeMap::new();
        for (datei, inhalt) in dateien {
            for (nr, zeile) in inhalt.lines().enumerate() {
                let zeile = zeile.trim().trim_end_matches(',');
                if zeile.is_empty() || zeile == "[" || zeile == "]" {
                    continue;
                }
                match serde_json::from_str::<Schlagwortzeile>(zeile) {
                    Ok(z) => {
                        let nummer = z.entity_id;
                        if je_nummer.insert(nummer, z).is_some() {
                            plan.doppelt.push(nummer);
                        }
                    }
                    Err(e) => plan.fehlerhaft.push(format!("{datei}, Zeile {}: {e}", nr + 1)),
                }
            }
        }
        for (nummer, z) in je_nummer {
            let kennung = crate::kanka::import::kennung_fuer(nummer);
            let Some(e) = self.verzeichnis.finde(&kennung) else {
                plan.ohne_artikel.push((nummer, z.name));
                continue;
            };
            let Ok(artikel) = self.verzeichnis.lies(&kennung) else { continue };
            let mut worte = sauber(&z.schlagworte);
            worte.truncate(SCHLAGWORTE);
            plan.uebernahmen.push(Uebernahme {
                kennung: kennung.als_str().to_string(),
                titel: e.titel.clone(),
                name_passt: gleicher_name(&z.name, &e.titel),
                name: z.name,
                schlagworte: worte,
                alt: artikel.kopf.schlagworte.clone(),
                alt_fest: artikel.kopf.schlagworte_fest,
            });
        }
        plan.doppelt.sort_unstable();
        plan.doppelt.dedup();
        plan
    }
}

/// Schreibt die Schlagworte fest in die Artikel, oder mit `zurueck` den
/// bisherigen Stand wieder hinein. Der Änderungszeitpunkt bleibt.
pub fn uebernimm_schlagworte(verzeichnis: &Verzeichnis, liste: &[Uebernahme], zurueck: bool) -> Ergebnis<usize> {
    let mut anzahl = 0;
    for u in liste {
        let kennung = Kennung::parse(&u.kennung)?;
        let Some(datei) = verzeichnis.datei(&kennung) else { continue };
        let mut artikel = Artikel::lies_datei(&datei)?;
        let (worte, fest) = if zurueck { (u.alt.clone(), u.alt_fest) } else { (u.schlagworte.clone(), true) };
        if artikel.kopf.schlagworte == worte && artikel.kopf.schlagworte_fest == fest {
            continue;
        }
        artikel.kopf.schlagworte = worte;
        artikel.kopf.schlagworte_fest = fest;
        artikel.raeume_auf();
        ablage::schreibe_atomar(&datei, artikel.schreibe()?.as_bytes())?;
        anzahl += 1;
    }
    Ok(anzahl)
}
