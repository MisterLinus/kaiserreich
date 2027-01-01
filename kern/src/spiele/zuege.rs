//! Züge und Ansichten der Tagesspiele von 0.6.25 ([`super::tages`]).
//!
//! Wie in [`super::stand`]: Was noch zu raten ist, verlässt den Kern nicht,
//! auch nicht, wie lang der kürzeste Weg ist.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::Spielefassung;
use super::stand::{Antwort, Bereichsstand, Lage, Nachschlag, Spielart, Tagesspiel, nein};
use super::tages::{JAHRKARTEN, Jahrkarte, Mehrtag, Netz, Strecke, Viererraetsel};
use crate::fehler::Ergebnis;

/// Nach so vielen Stufen ist der Wettlauf zu Ende.
pub const STUFEN_HOECHSTENS: usize = 100;
/// So viele Punkte bringt der kürzeste Weg.
const WEGPUNKTE: u32 = 10;
/// Beim vierten Fehler ist bei den Vierergruppen Schluss.
pub const FEHLER_HOECHSTENS: usize = 4;
/// Punkte nach Fehlern, wenn alle Gruppen gefunden sind.
const VIERERPUNKTE: [u32; FEHLER_HOECHSTENS] = [10, 8, 6, 4];

const ZURUECK: &str = "<";
const AUFGABE: &str = "!";

impl Bereichsstand {
    /// Das Spiel von heute. Kam inzwischen ein anderes Rätsel, beginnt ein
    /// angefangenes von vorn.
    fn heutiges(&mut self, datum: &str, art: Spielart, raetsel: &str) -> Ergebnis<&mut Tagesspiel> {
        let e = self.eigenes(datum, art);
        if e.spiel.fertig {
            return nein("Das hast du heute schon beendet.");
        }
        if e.spiel.raetsel != raetsel {
            e.spiel = Tagesspiel { raetsel: raetsel.into(), ..Default::default() };
        }
        e.gesendet = false;
        Ok(&mut e.spiel)
    }
}

fn beende(s: &mut Tagesspiel, punkte: u32, geloest: bool) {
    (s.punkte, s.geloest, s.fertig, s.ganz) = (punkte, geloest, true, true);
}

fn antwort(k: &str, n: &Nachschlag) -> Antwort {
    Antwort { kennung: k.into(), titel: n.name(k) }
}

fn lage(s: Option<&Tagesspiel>) -> Lage {
    match s {
        Some(s) if s.fertig => Lage::Fertig,
        Some(s) if !s.zuege.is_empty() => Lage::Angefangen,
        _ => Lage::Offen,
    }
}

// ---------- Wiki-Wettlauf ----------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Schritt {
    /// Ein Verweis im Text.
    Zu(String),
    Zurueck,
    Aufgeben,
}

fn stufen(s: &Tagesspiel) -> usize {
    s.zuege.iter().filter(|z| *z != AUFGABE).count()
}

/// Wo man steht, und was davor liegt.
fn stapel(strecke: &Strecke, s: &Tagesspiel, netz: &Netz) -> Vec<String> {
    let mut aus = vec![strecke.start.clone()];
    for z in &s.zuege {
        match z.as_str() {
            ZURUECK if aus.len() > 1 => drop(aus.pop()),
            ZURUECK | AUFGABE => {}
            k => aus.push(k.into()),
        }
    }
    // Was inzwischen nicht mehr alle sehen, zeigt das Spiel nicht.
    let mut erster = true;
    aus.retain(|k| std::mem::take(&mut erster) || netz.kennt(k));
    aus
}

impl Bereichsstand {
    /// Eine Stufe im Wettlauf. `stufe` ist die Zahl, die die Seite zeigt: Ein
    /// doppelter Klick zählt nur einmal.
    pub fn laufe(&mut self, f: &Spielefassung, datum: &str, stufe: usize, schritt: &Schritt) -> Ergebnis<()> {
        let Some(strecke) = f.mehr(datum).and_then(|t| t.wettlauf.as_ref()) else { return nein("Dieses Spiel gibt es heute nicht.") };
        let netz = &f.mehr.netz;
        let s = self.heutiges(datum, Spielart::Wettlauf, &strecke.kennung())?;
        if stufen(s) != stufe {
            return Ok(());
        }
        let hier = stapel(strecke, s, netz);
        match schritt {
            Schritt::Zu(k) => {
                if !hier.last().is_some_and(|h| netz.fuehrt(h, k)) {
                    return nein("Dorthin führt hier kein Verweis.");
                }
                s.zuege.push(k.clone());
                if *k == strecke.ziel {
                    let gelaufen = stufen(s);
                    let kurz = netz.kuerzester(&strecke.start, &strecke.ziel).map_or(gelaufen, |w| w.len() - 1).min(gelaufen);
                    beende(s, WEGPUNKTE.saturating_sub((gelaufen - kurz) as u32).max(1), true);
                    return Ok(());
                }
            }
            Schritt::Zurueck if hier.len() > 1 => s.zuege.push(ZURUECK.into()),
            Schritt::Zurueck => return nein("Du stehst am Start."),
            Schritt::Aufgeben => {
                s.zuege.push(AUFGABE.into());
                beende(s, 0, false);
            }
        }
        if !s.fertig && stufen(s) >= STUFEN_HOECHSTENS {
            beende(s, 0, false);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wegstueck {
    /// Fehlt bei „Zurück“.
    pub artikel: Option<Antwort>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Laufansicht {
    pub lage: Lage,
    pub stufen: usize,
    pub hoechstens: usize,
    pub start: Option<Antwort>,
    pub ziel: Option<Antwort>,
    /// Wo man gerade steht.
    pub hier: Option<Antwort>,
    pub zurueck: bool,
    pub weg: Vec<Wegstueck>,
    pub punkte: u32,
    pub geloest: bool,
    pub aufgegeben: bool,
    /// Erst am Ende.
    pub kuerzester: Vec<Antwort>,
}

pub fn wettlauf(f: &Spielefassung, s: &Bereichsstand, datum: &str, n: &Nachschlag) -> Laufansicht {
    let mut a = Laufansicht {
        lage: Lage::Fehlt,
        stufen: 0,
        hoechstens: STUFEN_HOECHSTENS,
        start: None,
        ziel: None,
        hier: None,
        zurueck: false,
        weg: vec![],
        punkte: 0,
        geloest: false,
        aufgegeben: false,
        kuerzester: vec![],
    };
    let Some(strecke) = f.mehr(datum).and_then(|t| t.wettlauf.as_ref()) else { return a };
    let leer = Tagesspiel::default();
    let gespielt = s.spiel(datum, Spielart::Wettlauf).filter(|x| x.fertig || x.raetsel == strecke.kennung());
    let x = gespielt.unwrap_or(&leer);
    a.lage = lage(gespielt);
    (a.stufen, a.punkte, a.geloest) = (stufen(x), x.punkte, x.geloest);
    if x.fertig && x.raetsel != strecke.kennung() {
        // Beendet, bevor ein anderer Weg kam: Der alte ist nicht mehr für alle da.
        return a;
    }
    (a.start, a.ziel) = (Some(antwort(&strecke.start, n)), Some(antwort(&strecke.ziel, n)));
    a.aufgegeben = x.zuege.last().is_some_and(|z| z == AUFGABE);
    let netz = &f.mehr.netz;
    a.weg = x.zuege.iter().filter(|z| *z != AUFGABE).map(|z| Wegstueck { artikel: (z != ZURUECK).then(|| if netz.kennt(z) { antwort(z, n) } else { Antwort { kennung: String::new(), titel: "Nicht mehr da".into() } }) }).collect();
    if x.fertig {
        a.kuerzester = netz.kuerzester(&strecke.start, &strecke.ziel).unwrap_or_default().iter().map(|k| antwort(k, n)).collect();
    } else {
        let hier = stapel(strecke, x, netz);
        a.zurueck = hier.len() > 1;
        a.hier = hier.last().map(|k| antwort(k, n));
    }
    a
}

// ---------- Jahr schätzen ----------

/// Jahre zwischen zweien. Auf -1 folgt 1.
fn jahre_daneben(a: i32, b: i32) -> u32 {
    let stelle = |j: i32| if j < 0 { j + 1 } else { j };
    stelle(a).abs_diff(stelle(b))
}

/// 100 für das genaue Jahr. Je älter das Ereignis, desto weniger kostet ein
/// Jahr daneben; halbe Punkte werden zuungunsten gerundet, damit 100 nur
/// bekommt, wer es genau trifft.
pub fn schaetzpunkte(richtig: i32, geschaetzt: i32) -> u32 {
    let d = jahre_daneben(richtig, geschaetzt);
    let abzug = match richtig {
        1100.. => d.saturating_mul(4),
        1.. => d,
        _ => d.div_ceil(2),
    };
    100u32.saturating_sub(abzug)
}

fn heutige_karten<'a>(f: &'a Spielefassung, datum: &str) -> &'a [Jahrkarte] {
    f.mehr(datum).map_or(&[], |t| t.jahr.as_slice())
}

/// Ein Zug: Karte, Schätzung, Punkte.
fn lies_schaetzung(z: &str) -> Option<(&str, i32, u32)> {
    let mut t = z.split(':');
    Some((t.next()?, t.next()?.parse().ok()?, t.next()?.parse().ok()?))
}

impl Bereichsstand {
    /// Schätzt das Jahr der Karte `karte` (von 0 an). `davor`: vor der Gründung.
    pub fn schaetze(&mut self, f: &Spielefassung, datum: &str, karte: usize, jahr: Option<u32>, davor: Option<bool>) -> Ergebnis<()> {
        let karten = heutige_karten(f, datum);
        if karten.is_empty() {
            return nein("Dieses Spiel gibt es heute nicht.");
        }
        let Some(jahr) = jahr.filter(|j| (1..=99_999).contains(j)) else { return nein("Gib zuerst ein Jahr ein. Ein Jahr 0 gibt es nicht.") };
        let Some(davor) = davor else { return nein("Wähle noch, ob das Jahr vor oder nach der Gründung liegt.") };
        let s = self.heutiges(datum, Spielart::Jahr, "")?;
        if s.zuege.len() != karte {
            return Ok(());
        }
        let Some(k) = karten.get(karte) else { return nein("Diese Karte gibt es nicht.") };
        let jahr = if davor { -(jahr as i32) } else { jahr as i32 };
        let punkte = schaetzpunkte(k.jahr, jahr);
        s.zuege.push(format!("{}:{jahr}:{punkte}", k.id));
        s.punkte += punkte;
        if s.zuege.len() == karten.len() {
            beende(s, s.punkte, s.punkte == 100 * karten.len() as u32);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Schaetzung {
    /// Fehlt, wenn die Karte seitdem ersetzt wurde.
    pub text: Option<String>,
    pub geschaetzt: String,
    pub jahr: Option<String>,
    pub punkte: u32,
    pub artikel: Option<Antwort>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Jahransicht {
    pub lage: Lage,
    pub punkte: u32,
    pub von: usize,
    pub beantwortet: Vec<Schaetzung>,
    /// Das offene Ereignis, ohne Jahr und ohne Artikel.
    pub frage: Option<String>,
}

pub fn jahr(f: &Spielefassung, s: &Bereichsstand, datum: &str, n: &Nachschlag) -> Jahransicht {
    let karten = heutige_karten(f, datum);
    let gespielt = s.spiel(datum, Spielart::Jahr);
    let mut a = Jahransicht { lage: Lage::Fehlt, punkte: 0, von: JAHRKARTEN, beantwortet: vec![], frage: None };
    if karten.is_empty() {
        return a;
    }
    let leer = Tagesspiel::default();
    let x = gespielt.unwrap_or(&leer);
    (a.lage, a.punkte, a.von) = (lage(gespielt), x.punkte, karten.len());
    a.beantwortet = x
        .zuege
        .iter()
        .filter_map(|z| lies_schaetzung(z))
        .map(|(id, j, punkte)| {
            let k = karten.iter().find(|k| k.id == id);
            Schaetzung { text: k.map(|k| k.text.clone()), geschaetzt: (n.jahr)(j), jahr: k.map(|k| (n.jahr)(k.jahr)), punkte, artikel: k.map(|k| antwort(&k.artikel, n)) }
        })
        .collect();
    if !x.fertig {
        a.frage = karten.get(x.zuege.len()).map(|k| k.text.clone());
    }
    a
}

// ---------- Vierergruppen ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Pruefung {
    Richtig,
    /// Drei der vier gehören zusammen.
    Fast,
    Falsch,
    /// Genau diese vier waren schon dran.
    Schon,
}

fn zug(felder: &BTreeSet<u8>) -> String {
    felder.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
}

/// Die Felder je Gruppe.
fn felder_der_gruppe(r: &Viererraetsel, g: usize) -> BTreeSet<u8> {
    (0..16u8).filter(|f| r.mitglied((*f).into()).is_some_and(|(x, _)| x == g)).collect()
}

/// Welche Gruppen gefunden sind, in der Reihenfolge, und wie viele Fehler.
fn auswertung(r: &Viererraetsel, s: &Tagesspiel) -> (Vec<usize>, usize) {
    let gruppen: Vec<String> = (0..4).map(|g| zug(&felder_der_gruppe(r, g))).collect();
    let gefunden: Vec<usize> = s.zuege.iter().filter_map(|z| gruppen.iter().position(|g| g == z)).collect();
    let fehler = s.zuege.len() - gefunden.len();
    (gefunden, fehler)
}

impl Bereichsstand {
    pub fn pruefe_vier(&mut self, f: &Spielefassung, datum: &str, felder: &[u8]) -> Ergebnis<Pruefung> {
        let Some(r) = f.mehr(datum).and_then(|t| t.vierer.as_ref()) else { return nein("Dieses Spiel gibt es heute nicht.") };
        let wahl: BTreeSet<u8> = felder.iter().copied().filter(|x| *x < 16).collect();
        if wahl.len() != 4 || felder.len() != 4 {
            return nein("Markiere genau vier Namen.");
        }
        let s = self.heutiges(datum, Spielart::Vierer, &r.id)?;
        let neu = zug(&wahl);
        if s.zuege.contains(&neu) {
            return Ok(Pruefung::Schon);
        }
        let (gefunden, _) = auswertung(r, s);
        if gefunden.iter().any(|g| !felder_der_gruppe(r, *g).is_disjoint(&wahl)) {
            return nein("Einer dieser Namen gehört schon zu einer gefundenen Gruppe.");
        }
        let meiste = (0..4).map(|g| felder_der_gruppe(r, g).intersection(&wahl).count()).max().unwrap_or(0);
        s.zuege.push(neu);
        let (gefunden, fehler) = auswertung(r, s);
        if gefunden.len() == 4 {
            beende(s, VIERERPUNKTE[fehler.min(FEHLER_HOECHSTENS - 1)], true);
        } else if fehler >= FEHLER_HOECHSTENS {
            beende(s, gefunden.len() as u32, false);
        }
        Ok(match meiste {
            4 => Pruefung::Richtig,
            3 => Pruefung::Fast,
            _ => Pruefung::Falsch,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Feld {
    pub nr: u8,
    pub titel: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gruppenansicht {
    pub stufe: u8,
    pub name: String,
    pub mitglieder: Vec<Antwort>,
    /// Selbst gefunden, nicht erst am Ende aufgedeckt.
    pub gefunden: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Viereransicht {
    pub lage: Lage,
    pub punkte: u32,
    pub geloest: bool,
    pub fehler: usize,
    pub hoechstens: usize,
    /// Was noch offen ist, gemischt.
    pub felder: Vec<Feld>,
    pub gruppen: Vec<Gruppenansicht>,
}

pub fn vierer(f: &Spielefassung, s: &Bereichsstand, datum: &str) -> Viereransicht {
    let mut a = Viereransicht { lage: Lage::Fehlt, punkte: 0, geloest: false, fehler: 0, hoechstens: FEHLER_HOECHSTENS, felder: vec![], gruppen: vec![] };
    let Some(r) = f.mehr(datum).and_then(|t| t.vierer.as_ref()) else { return a };
    let leer = Tagesspiel::default();
    let gespielt = s.spiel(datum, Spielart::Vierer).filter(|x| x.fertig || x.raetsel == r.id);
    let x = gespielt.unwrap_or(&leer);
    (a.lage, a.punkte, a.geloest) = (lage(gespielt), x.punkte, x.geloest);
    if x.fertig && x.raetsel != r.id {
        return a;
    }
    let (gefunden, fehler) = auswertung(r, x);
    a.fehler = fehler;
    let zeige = |g: usize, selbst: bool| {
        r.gruppen.get(g).map(|x| Gruppenansicht {
            stufe: x.stufe,
            name: x.name.clone(),
            mitglieder: x.mitglieder.iter().map(|m| Antwort { kennung: m.artikel.clone(), titel: m.titel.clone() }).collect(),
            gefunden: selbst,
        })
    };
    a.gruppen = gefunden.iter().filter_map(|g| zeige(*g, true)).collect();
    if x.fertig {
        a.gruppen.extend((0..4).filter(|g| !gefunden.contains(g)).filter_map(|g| zeige(g, false)));
    } else {
        a.felder = (0..16u8).filter_map(|nr| r.mitglied(nr.into()).filter(|(g, _)| !gefunden.contains(g)).map(|(_, m)| Feld { nr, titel: m.titel.clone() })).collect();
    }
    a
}

impl Spielefassung {
    pub fn mehr(&self, datum: &str) -> Option<&Mehrtag> {
        self.mehr.tage.get(datum)
    }
}
