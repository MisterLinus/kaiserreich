//! Der Lebenslauf eines Charakters und die Kampagnen eines Spielers (0.6.26).
//!
//! Beides wird bei jedem Öffnen neu zusammengesetzt und nirgends gespeichert.
//! Darum verschwindet ein zurückgenommener Aufstieg auch hier, und nichts
//! steht doppelt da. Ein Datum, das niemand kennt, ist 0 und nie geraten.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::bogen::{Aufstieg, Bogen, Bogenordner};
use crate::bogenverlauf::Aenderung;
use crate::datenordner::Datenordner;
use crate::fehler::Ergebnis;
use crate::geschichte;
use crate::kampagne::{self, BEENDET, Kampagne, Kampagnenordner, Sicht, VORBEREITUNG, Zeit};
use crate::regelwerk::Regelordner;
use crate::spielerwelt::{self, Akte, Festzeile, GEFALLEN, Weltordner};

/// Eine Zeile der Zeitleiste.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Lebenszeile {
    /// `aufstieg`, `kampagne`, `sitzung`, `tod`, `fassung` oder `eigen`.
    pub art: &'static str,
    /// Eindeutig innerhalb dieses Lebenslaufs.
    pub id: String,
    /// In Millisekunden. 0, wenn es niemand weiß.
    pub am: i64,
    /// Nur bei einer Kampagne, 0 solange sie läuft.
    pub bis: i64,
    pub laeuft: bool,
    pub level: u32,
    pub titel: String,
    pub text: String,
    /// Frei geschrieben, etwa ein Datum der Spielwelt.
    pub wann: String,
    pub kampagne: String,
    /// Die feste Fassung, die sich von hier öffnen lässt.
    pub fassung: String,
    /// Beim Spieler die Datei, in der sie ankam.
    pub datei: String,
}

/// Eine Kampagne, soweit der Betrachter sie kennt.
#[derive(Debug, Clone, Default)]
struct Stueck {
    id: String,
    name: String,
    beendet: bool,
    zu: i64,
    zeiten: Vec<Zeit>,
    sitzungen: Vec<Lebenszeile>,
}

/// Mittag in der Ortszeit, damit der Tag überall derselbe bleibt.
fn tag(datum: &str) -> i64 {
    datum.parse::<jiff::civil::Date>().ok().and_then(|d| jiff::tz::TimeZone::system().to_timestamp(d.at(12, 0, 0, 0)).ok()).map_or(0, |t| t.as_millisecond())
}

fn sitzung(id: &str, nummer: i64, titel: &str, datum: &str, welt: &str, k: &str) -> Lebenszeile {
    let titel = match (nummer, titel.trim()) {
        (0, "") => "Sitzung".into(),
        (0, t) => t.into(),
        (n, "") => format!("Sitzung {n}"),
        (n, t) => format!("Sitzung {n}: {t}"),
    };
    Lebenszeile { art: "sitzung", id: format!("sitzung:{k}/{id}"), am: tag(datum), titel, wann: welt.into(), kampagne: k.into(), ..Default::default() }
}

/// Wann die Aufstiege ohne Datum geschahen, aus dem Verlauf der Änderungen.
/// Kamen mehrere auf einmal dazu, hat sie jemand eingelesen: Dann weiß es niemand.
pub fn aufstiegstage(aufstiege: &[Aufstieg], verlauf: &[Aenderung]) -> BTreeMap<u32, i64> {
    let dazu: Vec<&Aenderung> = verlauf.iter().filter(|a| a.ort.strip_prefix("aufstiege/=").is_some_and(|r| !r.contains('/')) && a.alt.is_none() && a.neu.is_some()).collect();
    aufstiege
        .iter()
        .filter(|a| a.level > 0 && a.am == 0)
        .filter_map(|a| {
            let ort = format!("aufstiege/={}", a.id);
            let am = dazu.iter().filter(|d| d.ort == ort).map(|d| d.am).max()?;
            (dazu.iter().filter(|d| d.am == am).count() == 1).then_some((a.level, am))
        })
        .collect()
}

fn baue(b: &Bogen, kampagnen: &[Stueck], feste: &[Festzeile], tage: &BTreeMap<u32, i64>, tod: Option<(&str, &str)>) -> Vec<Lebenszeile> {
    let id = b.id.als_str();
    let mut aus: Vec<Lebenszeile> = b
        .aufstiege
        .iter()
        // Unter null: Die Level einer Kopie stammen aus einem anderen Leben.
        .filter(|a| a.level > 0 && a.am >= 0)
        .map(|a| Lebenszeile { art: "aufstieg", id: format!("aufstieg:{}", a.level), am: if a.am > 0 { a.am } else { tage.get(&a.level).copied().unwrap_or(0) }, level: a.level, ..Default::default() })
        .collect();
    for k in kampagnen {
        let seine: Vec<&Zeit> = k.zeiten.iter().filter(|z| z.bogen == id).collect();
        if !seine.is_empty() {
            // Ist ein Anfang unbekannt, kennt niemand den frühesten.
            let von = if seine.iter().any(|z| z.von == 0) { 0 } else { seine.iter().map(|z| z.von).min().unwrap_or(0) };
            let sitzt = seine.iter().any(|z| z.bis == 0);
            aus.push(Lebenszeile {
                art: "kampagne",
                id: format!("kampagne:{}", k.id),
                am: von,
                bis: if sitzt { k.zu } else { seine.iter().map(|z| z.bis).max().unwrap_or(0) },
                laeuft: sitzt && !k.beendet,
                titel: k.name.clone(),
                kampagne: k.id.clone(),
                ..Default::default()
            });
        }
        aus.extend(k.sitzungen.iter().cloned());
    }
    let letzte = tod.map_or("", |t| t.0);
    if let Some((fassung, todestag)) = tod {
        let f = feste.iter().find(|f| f.id == fassung);
        aus.push(Lebenszeile { art: "tod", id: "tod".into(), am: f.map_or(0, |f| f.am), wann: todestag.into(), fassung: f.map_or(String::new(), |f| f.id.clone()), datei: f.map_or(String::new(), |f| f.datei.clone()), ..Default::default() });
    }
    aus.extend(feste.iter().filter(|f| f.bogen == id && (letzte.is_empty() || f.id != letzte)).map(|f| Lebenszeile {
        art: "fassung",
        id: format!("fassung:{}", f.id),
        am: f.am,
        level: f.level,
        titel: f.name.clone(),
        kampagne: f.kampagne.clone(),
        text: f.kampagnenname.clone(),
        fassung: f.id.clone(),
        datei: f.datei.clone(),
        ..Default::default()
    }));
    aus.extend(b.lebenslauf.iter().map(|e| Lebenszeile { art: "eigen", id: format!("eigen:{}", e.id), am: tag(&e.datum), titel: e.titel.clone(), text: e.text.clone(), wann: e.wann.clone(), ..Default::default() }));
    // Das Neueste oben, was kein Datum hat, unten; höhere Level zuerst.
    aus.sort_by(|a, b| b.am.cmp(&a.am).then_with(|| b.level.cmp(&a.level)).then_with(|| a.id.cmp(&b.id)));
    aus
}

/// Der Lebenslauf für die Spielleitung (`konto` leer) oder den Besitzer.
pub fn lebenslauf(daten: &Datenordner, b: &Bogen, spieler: bool) -> Ergebnis<Vec<Lebenszeile>> {
    let id = b.id.als_str();
    let welt = Weltordner::neu(daten)?;
    if spieler {
        let r = Regelordner::neu(daten)?.lies()?;
        let meins = spielerwelt::beigelegt(&r).spieler.into_iter().find(|s| s.mein).unwrap_or_default();
        let stuecke: Vec<Stueck> = kampagne::beigelegt(&r).iter().map(|s| aus_sicht(s, id)).collect();
        let tage = meins.aufstiege.iter().filter(|a| a.bogen == id).map(|a| (a.level, a.am)).collect();
        let grab = meins.graeber.iter().find(|g| g.bogen == id).filter(|_| b.zustand == GEFALLEN);
        return Ok(baue(b, &stuecke, &meins.feste, &tage, grab.map(|g| (g.fassung.as_str(), g.todestag.as_str()))));
    }
    let boegen = Bogenordner::neu(daten)?;
    let dieser = BTreeMap::from([(id.to_string(), b.clone())]);
    let stuecke: Vec<Stueck> = Kampagnenordner::neu(daten)?
        .lesbare()
        .iter()
        .map(|k| Stueck {
            id: k.id.to_string(),
            name: k.name.clone(),
            beendet: k.stand == BEENDET,
            zu: k.abschluss.am,
            zeiten: geschichte::zeiten_von(k, &dieser, id),
            sitzungen: k.sitzungen.iter().filter(|s| s.stand != "geplant" && s.charaktere.iter().any(|c| c.id == id)).map(|s| sitzung(&s.id, s.nummer, &s.titel, &s.datum, &s.welt_von, k.id.als_str())).collect(),
        })
        .collect();
    let feste: Vec<Festzeile> = welt.feste(&b.id).into_iter().map(|f| Festzeile { bogen: id.into(), id: f.id.to_string(), name: f.name, am: f.am, level: f.level, kampagne: f.kampagne, kampagnenname: f.kampagnenname, ..Default::default() }).collect();
    let akten = welt.lies()?.akten;
    let grab = akten.iter().find(|a| a.bogen == id && a.stand == GEFALLEN).filter(|_| b.zustand == GEFALLEN);
    // Ohne Besitzer gibt es kein Grab, gefallen ist er trotzdem.
    let tod = match grab {
        Some(g) => Some((g.fassung.clone(), g.todestag.clone())),
        None if b.zustand == GEFALLEN => Some((feste.iter().find(|f| f.name == "Gefallen").map_or(String::new(), |f| f.id.clone()), String::new())),
        None => None,
    };
    Ok(baue(b, &stuecke, &feste, &aufstiegstage(&b.aufstiege, &boegen.verlauf(&b.id)), tod.as_ref().map(|t| (t.0.as_str(), t.1.as_str()))))
}

/// Ein Spieler kennt nur freigegebene Sitzungen, andere stehen in keiner Sicht.
fn aus_sicht(s: &Sicht, id: &str) -> Stueck {
    Stueck {
        id: s.id.clone(),
        name: s.name.clone(),
        beendet: s.stand == BEENDET || s.abgeschlossen_am > 0,
        zu: s.abgeschlossen_am,
        zeiten: s.zeiten.clone(),
        sitzungen: s.sitzungen.iter().filter(|x| x.meine.iter().any(|m| m == id)).map(|x| sitzung(&x.id, x.nummer, &x.titel, &x.datum, &x.welt_von, &s.id)).collect(),
    }
}

// ---------- Kampagnen im Profil ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profilkampagne {
    /// Leer bei einer aus der Zeit vor der App.
    pub id: String,
    pub name: String,
    pub laeuft: bool,
    /// In Millisekunden, 0 wenn es niemand weiß.
    pub von: i64,
    pub bis: i64,
    pub charaktere: Vec<String>,
}

/// Alle Kampagnen eines Spielers, jede einmal. Von einer in Vorbereitung
/// erfährt niemand, von einer laufenden nur, wer selbst darin sitzt.
/// `blick` ist das Konto des Betrachters, leer bei der Spielleitung.
pub(crate) fn profilkampagnen(kampagnen: &[Kampagne], boegen: &BTreeMap<String, Bogen>, akten: &[Akte], konto: &str, blick: &str) -> Vec<Profilkampagne> {
    let klein = |t: &str| t.trim().to_lowercase();
    let sitzt = |k: &Kampagne, wer: &str| k.plaetze.iter().any(|p| boegen.get(&p.bogen).is_some_and(|b| b.besitzer == wer));
    let seine: Vec<&Akte> = akten.iter().filter(|a| a.spieler == konto).collect();
    let name_von = |a: &Akte| boegen.get(&a.bogen).map_or(a.name.clone(), |b| b.name.clone());
    let nennt = |a: &Akte, k: &Kampagne| a.kampagnen.iter().any(|v| if v.id.is_empty() || kampagnen.iter().all(|x| x.id.als_str() != v.id) { klein(&v.name) == klein(&k.name) } else { v.id == k.id.als_str() });
    let mut aus: Vec<Profilkampagne> = vec![];
    for k in kampagnen {
        let zeiten = geschichte::zeiten(k, boegen, konto);
        let aus_akten: Vec<String> = seine.iter().filter(|a| nennt(a, k)).map(|a| name_von(a)).collect();
        if (zeiten.is_empty() && aus_akten.is_empty()) || k.stand == VORBEREITUNG {
            continue;
        }
        let beendet = k.stand == BEENDET;
        if !(blick.is_empty() || blick == konto || beendet || sitzt(k, blick)) {
            continue;
        }
        let jetzt = zeiten.iter().any(|z| z.bis == 0);
        let unbekannt = zeiten.is_empty() || zeiten.iter().any(|z| z.von == 0);
        aus.push(Profilkampagne {
            id: k.id.to_string(),
            name: k.name.clone(),
            laeuft: !beendet && jetzt,
            von: if unbekannt { 0 } else { zeiten.iter().map(|z| z.von).min().unwrap_or(0) },
            bis: if jetzt { if beendet { k.abschluss.am } else { 0 } } else { zeiten.iter().map(|z| z.bis).max().unwrap_or(0) },
            charaktere: einmal(zeiten.into_iter().map(|z| boegen.get(&z.bogen).map_or(z.name, |b| b.name.clone())).chain(aus_akten)),
        });
    }
    // Namen aus der Zeit vor der App, die zu keiner Kampagne hier gehören.
    for a in &seine {
        for v in a.kampagnen.iter().filter(|v| !v.name.trim().is_empty() && kampagnen.iter().all(|k| k.id.als_str() != v.id && klein(&k.name) != klein(&v.name))) {
            match aus.iter_mut().find(|p| p.id.is_empty() && klein(&p.name) == klein(&v.name)) {
                Some(p) => p.charaktere = einmal(std::mem::take(&mut p.charaktere).into_iter().chain([name_von(a)])),
                None => aus.push(Profilkampagne { name: v.name.trim().into(), charaktere: einmal([name_von(a)]), ..Default::default() }),
            }
        }
    }
    aus.sort_by_key(|p| (!p.laeuft, std::cmp::Reverse(if p.bis > 0 { p.bis } else { p.von }), p.name.to_lowercase()));
    aus
}

fn einmal(namen: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut aus: Vec<String> = vec![];
    for n in namen {
        if !n.trim().is_empty() && !aus.contains(&n) {
            aus.push(n);
        }
    }
    aus
}

#[cfg(test)]
#[path = "lebenslauf_tests.rs"]
mod tests;
