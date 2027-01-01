//! Die Geschichte eines Charakters und der Abschluss einer Kampagne (0.6.26).
//!
//! **Weggang.** Verlässt ein Charakter seinen Platz, merkt sich die Kampagne
//! ihn in [`Kampagne::ehemalige`]. Daneben liegt als `sicht-….json`, was sein
//! Spieler an diesem Tag sehen durfte. Von da an bekommt er genau das und
//! nichts, was später dazukam.
//!
//! **Abschluss.** Jeder Charakter mit Platz bekommt eine feste Fassung mit dem
//! Namen der Kampagne. Ihre Kennung ergibt sich aus Kampagne, Charakter und
//! Runde, ein zweiter Lauf oder ein zweiter PC schreibt also dieselbe Datei.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::bogen::{Bogen, Schreiber};
use crate::bogenreise::fuer_spieler;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::kampagne::{self, BEENDET, Ehemalig, Friedhofsicht, Kampagne, Kampagnenordner, Sicht, VORBEREITUNG, Wechselwerte, Zeit, ist_leitung, sicht};
use crate::kennung::Kennung;
use crate::regelwerk::{Regelordner, Regelwerk};
use crate::spielerwelt::{Akte, GEFALLEN, Weltordner};

fn kaputt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

/// Dieselbe Kennung auf jedem Gerät.
fn feste_kennung(teile: &[&str]) -> Kennung {
    Kennung::parse(&crate::schutz::hex(&Sha256::digest(teile.join("/").as_bytes()))[..24]).expect("Ziffern und Kleinbuchstaben")
}

// ---------- Weggang ----------

/// Wer gerade welchen Platz verlassen hat.
#[derive(Debug, Clone, PartialEq)]
pub struct Weggang {
    pub kampagne: Kennung,
    pub wer: Ehemalig,
}

/// Seit wann der Charakter auf diesem Platz sitzt. 0, wenn es niemand weiß.
fn seit(k: &Kampagne, platz: &str) -> i64 {
    k.buch.get(&format!("plaetze/={platz}/bogen")).or_else(|| k.buch.get(&format!("plaetze/={platz}"))).map_or(0, |v| v.am)
}

/// Nimmt einen Charakter von seinem Platz. `gebeten` unterscheidet, wenn er
/// öfter hier war. Bei einem Wechsel erlischt auch die Einladung.
pub(crate) fn geht(k: &mut Kampagne, b: &Bogen, wechsel: bool, gebeten: i64, jetzt: i64) -> Option<Weggang> {
    let id = b.id.als_str();
    let platz = k.platz_von(id)?.id.clone();
    let von = seit(k, &platz);
    k.plaetze.iter_mut().filter(|p| p.bogen == id).for_each(|p| p.bogen.clear());
    if wechsel && !ist_leitung(&b.besitzer) {
        k.eingeladen.retain(|e| e.id != b.besitzer);
    }
    // Bevor es losging, gibt es keine Geschichte.
    if k.stand == VORBEREITUNG {
        return None;
    }
    let kennung = feste_kennung(&["weggang", k.id.als_str(), id, &gebeten.to_string()]).to_string();
    let wer = Ehemalig {
        sicht: if ist_leitung(&b.besitzer) { String::new() } else { format!("sicht-{kennung}.json") },
        id: kennung,
        konto: b.besitzer.clone(),
        bogen: id.into(),
        name: b.name.clone(),
        platz,
        von,
        bis: jetzt,
        ..Default::default()
    };
    k.ehemalige.retain(|e| e.id != wer.id);
    k.ehemalige.push(wer.clone());
    Some(Weggang { kampagne: k.id.clone(), wer })
}

/// Hält für jeden fest, was er bis eben sehen durfte. `vorher` und `boegen`
/// sind der Stand vor dem Weggang.
pub(crate) fn halte_sichten_fest(ordner: &Kampagnenordner, vorher: &[Kampagne], boegen: &BTreeMap<String, Bogen>, weg: &[Weggang], sieht: &dyn Fn(&str, &str) -> bool) -> Ergebnis<()> {
    if weg.iter().all(|w| w.wer.sicht.is_empty()) {
        return Ok(());
    }
    let r = Regelordner::neu(ordner.daten())?.lies()?;
    for w in weg.iter().filter(|w| !w.wer.sicht.is_empty()) {
        let Some(k) = vorher.iter().find(|k| k.id == w.kampagne) else { continue };
        if let Some(s) = sicht(k, &w.wer.konto, boegen, &r, &|a| sieht(&w.wer.konto, a)) {
            ordner.lege_sicht(&k.id, &w.wer, &s)?;
        }
    }
    Ok(())
}

/// Wann die Charaktere dieses Kontos hier mitspielten, der früheste zuerst.
pub(crate) fn zeiten(k: &Kampagne, boegen: &BTreeMap<String, Bogen>, konto: &str) -> Vec<Zeit> {
    let mut aus: Vec<Zeit> = k.ehemalige.iter().filter(|e| e.konto == konto).map(|e| Zeit { bogen: e.bogen.clone(), name: e.name.clone(), von: e.von, bis: e.bis }).collect();
    aus.extend(k.plaetze.iter().filter_map(|p| boegen.get(&p.bogen).filter(|b| b.besitzer == konto).map(|b| Zeit { bogen: p.bogen.clone(), name: b.name.clone(), von: seit(k, &p.id), bis: 0 })));
    aus.sort_by_key(|z| (z.bis == 0, z.bis, z.von));
    aus
}

/// Ebenso für einen einzelnen Charakter, gleich wem er damals gehörte.
pub(crate) fn zeiten_von(k: &Kampagne, boegen: &BTreeMap<String, Bogen>, id: &str) -> Vec<Zeit> {
    let mut aus: Vec<Zeit> = k.ehemalige.iter().filter(|e| e.bogen == id).map(|e| Zeit { bogen: e.bogen.clone(), name: e.name.clone(), von: e.von, bis: e.bis }).collect();
    aus.extend(k.plaetze.iter().filter(|p| p.bogen == id).filter_map(|p| boegen.get(id).map(|b| Zeit { bogen: id.into(), name: b.name.clone(), von: seit(k, &p.id), bis: 0 })));
    aus
}

/// Was ein Konto von einer Kampagne sieht: wer mitspielt oder nur eingeladen
/// ist, alles Heutige, ein früherer Mitspieler den Stand seines Weggangs.
pub(crate) fn sicht_mit_geschichte(ordner: &Kampagnenordner, k: &Kampagne, konto: &str, boegen: &BTreeMap<String, Bogen>, r: &Regelwerk, sieht: &dyn Fn(&str) -> bool) -> Option<Sicht> {
    let heute = sicht(k, konto, boegen, r, sieht);
    let sitzt = k.plaetze.iter().any(|p| boegen.get(&p.bogen).is_some_and(|b| b.besitzer == konto));
    let letzter = k.ehemalige.iter().filter(|e| e.konto == konto && !e.sicht.is_empty()).max_by_key(|e| e.bis);
    let Some(e) = letzter.filter(|_| !sitzt) else { return heute };
    if k.stand == VORBEREITUNG {
        return None;
    }
    // Fehlt die Datei noch, weil sie auf einem anderen Gerät liegt, sieht er
    // lieber nichts als zu viel.
    let da = ordner.lies_sicht(&k.id, &e.sicht)?;
    let damals: BTreeMap<String, Option<kampagne::Person>> = da.plaetze.iter().map(|p| (p.id.clone(), p.person.clone())).collect();
    let verdeckt: Vec<String> = boegen.values().flat_map(|b| &b.blog).filter(|x| x.kampagne == k.id.als_str() && x.verdeckt).map(|x| x.id.clone()).collect();
    let mut s = Sicht {
        frueher_seit: e.bis,
        zeiten: zeiten(k, boegen, konto),
        abgeschlossen_am: k.abschluss.am,
        abschlussrahmen: if k.abschluss.am > 0 { k.abschluss.rahmen.clone() } else { String::new() },
        absage: String::new(),
        absage_bogen: String::new(),
        regeln: vec![],
        freigaben: vec![],
        anhaenge: vec![],
        blogtor: None,
        antraege: false,
        antraege_offen: false,
        // Was die Spielleitung später verborgen hat, bleibt auch ihm verborgen.
        blogs: da.blogs.iter().map(|b| kampagne::Blogsicht { beitraege: b.beitraege.iter().filter(|x| !verdeckt.contains(&x.id)).cloned().collect(), ..b.clone() }).collect(),
        ..da
    };
    if k.stand == BEENDET {
        s.stand = k.stand.clone();
    }
    match heute {
        // Wieder eingeladen: Er sieht, welche Plätze frei sind, aber niemanden,
        // der erst nach ihm kam.
        Some(h) if k.stand != BEENDET => {
            s.stand = h.stand;
            (s.absage, s.absage_bogen, s.nur_voelker, s.voelker, s.level_bis) = (h.absage, h.absage_bogen, h.nur_voelker, h.voelker, h.level_bis);
            s.plaetze = h
                .plaetze
                .into_iter()
                .map(|mut p| {
                    let kannte = damals.get(&p.id).cloned().flatten();
                    p.freigehalten |= p.person.is_some();
                    p.person = p.person.filter(|x| kannte.as_ref().is_some_and(|y| y.bogen == x.bogen)).and(kannte);
                    p
                })
                .collect();
        }
        _ => s.plaetze.iter_mut().for_each(|p| (p.mein, p.freigehalten) = (false, true)),
    }
    Some(s)
}

/// Was sich an den Charakteren dieses Kontos änderte, wenn sie hier anfingen.
/// Nur für Kampagnen, in denen noch ein Platz für ihn frei sein kann, und nur
/// für Charaktere, die wechseln dürfen. Ohne eigene Regeln ändert sich nichts.
pub(crate) fn wechselwerte(k: &Kampagne, s: &Sicht, alle: &[Kampagne], konto: &str, boegen: &BTreeMap<String, Bogen>, r: &Regelwerk, sieht: &dyn Fn(&str) -> bool) -> Vec<Wechselwerte> {
    if k.stand == BEENDET || s.plaetze.iter().any(|p| p.mein) || !s.plaetze.iter().any(|p| p.person.is_none() && !p.freigehalten) {
        return vec![];
    }
    let mut offen: Option<Regelwerk> = None;
    let mut aus = vec![];
    for b in boegen.values().filter(|b| b.besitzer == konto && b.art == "charakter" && b.zustand.is_empty()) {
        let bisher = alle.iter().find(|a| a.platz_von(b.id.als_str()).is_some());
        if bisher.is_some_and(|a| a.stand != BEENDET) || k.regeln.is_empty() && bisher.is_none_or(|a| a.regeln.is_empty()) {
            continue;
        }
        // Gerechnet wird wie bei ihm: ohne alles, was nur die Spielleitung sieht.
        let grund = offen.get_or_insert_with(|| {
            let mut o = r.clone();
            o.eintraege.retain(|e| !e.verdeckt);
            o
        });
        let seiner = fuer_spieler(b, None);
        let mit = |k: &Kampagne| grund.mit_schicht(&kampagne::schicht_fuer(k, r, &[b], sieht));
        let werte = kampagne::unterschiede(&bisher.map_or_else(|| grund.clone(), mit), &mit(k), &seiner);
        if !werte.is_empty() {
            aus.push(Wechselwerte { bogen: b.id.to_string(), werte });
        }
    }
    aus
}

/// Dasselbe für die Spielleitung und einen einzelnen Charakter: aus welcher
/// Kampagne er käme, ob sie noch läuft, und was sich an ihm ändert.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Wechselvorschau {
    pub von: String,
    pub laeuft: bool,
    pub werte: Vec<(String, String, String)>,
}

pub fn wechselvorschau(daten: &Datenordner, kampagne: &Kennung, bogen: &Kennung) -> Ergebnis<Wechselvorschau> {
    let ordner = Kampagnenordner::neu(daten)?;
    let (r, neu) = (Regelordner::neu(daten)?.lies()?, ordner.lies(kampagne)?);
    let b = crate::bogen::Bogenordner::neu(daten)?.lies(bogen)?;
    let da = ordner.lesbare().into_iter().find(|k| k.id != *kampagne && k.platz_von(bogen.als_str()).is_some());
    let alt = r.mit_schicht(da.as_ref().map_or(&[][..], |k| &k.regeln));
    Ok(Wechselvorschau { von: da.as_ref().map(|k| k.name.clone()).unwrap_or_default(), laeuft: da.as_ref().is_some_and(|k| k.stand != BEENDET), werte: kampagne::unterschiede(&alt, &r.mit_schicht(&neu.regeln), &b) })
}

// ---------- Friedhof ----------

/// Ob dieser Charakter fiel, während er in dieser Kampagne spielte. Spielte er
/// laut Akte in mehreren, zählt die letzte.
fn fiel_hier(a: &Akte, kampagne: &str) -> bool {
    a.stand == GEFALLEN && a.kampagnen.last().is_some_and(|k| k.id == kampagne)
}

/// Der Friedhof der Kampagne. Ohne Abschluss und ohne Ja gibt es keinen.
pub fn friedhof(k: &Kampagne, akten: &[Akte]) -> Option<Friedhofsicht> {
    if k.abschluss.am == 0 || !k.abschluss.friedhof {
        return None;
    }
    let mut gesehen = BTreeSet::new();
    let graeber = akten.iter().filter(|a| fiel_hier(a, k.id.als_str()) && (a.bogen.is_empty() || gesehen.insert(a.bogen.as_str()))).map(|a| a.id.clone()).collect();
    Some(Friedhofsicht { graeber, bild: k.abschluss.friedhofsbild.clone() })
}

// ---------- Abschluss ----------

/// Ein Charakter mit Platz, wie ihn der Abschluss zeigt.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Abschlussbogen {
    pub bogen: String,
    pub name: String,
    pub konto: String,
    pub gefallen: bool,
    /// Die letzte Änderung seines Spielers, die hier ankam. 0 ohne eine.
    pub zuletzt: i64,
    /// Der Bogen lässt sich gerade nicht lesen.
    pub unlesbar: bool,
}

/// Was vor dem Abschluss zu sehen ist.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Abschlussvorschau {
    /// Kennungen der offenen Quests und der Ereignisse ohne Artikel.
    pub quests: Vec<String>,
    pub ereignisse: Vec<String>,
    pub boegen: Vec<Abschlussbogen>,
    /// So viele Gräber stünden auf dem Friedhof.
    pub graeber: usize,
}

pub fn abschlussvorschau(daten: &Datenordner, kampagne: &Kennung) -> Ergebnis<Abschlussvorschau> {
    let k = Kampagnenordner::neu(daten)?.lies(kampagne)?;
    let ordner = crate::bogen::Bogenordner::neu(daten)?;
    let zeile = |id: &Kennung| match ordner.lies(id) {
        Ok(b) => Abschlussbogen {
            bogen: id.to_string(),
            name: b.name.clone(),
            gefallen: b.zustand == GEFALLEN,
            zuletzt: if ist_leitung(&b.besitzer) { 0 } else { b.buch.values().filter(|v| v.von == b.besitzer).map(|v| v.am).max().unwrap_or(0) },
            konto: b.besitzer,
            unlesbar: false,
        },
        Err(_) => Abschlussbogen { bogen: id.to_string(), unlesbar: true, ..Default::default() },
    };
    let akten = Weltordner::neu(daten)?.lies()?.akten;
    Ok(Abschlussvorschau {
        quests: k.quests.iter().filter(|q| !matches!(q.stand.as_str(), "erledigt" | "gescheitert")).map(|q| q.id.clone()).collect(),
        ereignisse: k.ereignisse.iter().filter(|e| e.weg == 0 && e.wohin.is_empty()).map(|e| e.id.clone()).collect(),
        boegen: k.plaetze.iter().filter_map(|p| Kennung::parse(&p.bogen).ok()).filter(|id| ordner.pfad(id).is_file()).map(|id| zeile(&id)).collect(),
        graeber: akten.iter().filter(|a| fiel_hier(a, k.id.als_str())).count(),
    })
}

/// Schließt eine Kampagne ab. Erst sind alle Bögen eingefroren, dann ändert
/// sich ihr Stand; scheitert einer, ist nichts geschehen. Ist sie schon
/// abgeschlossen, bleibt alles, wie es ist.
pub fn schliesse_ab(daten: &Datenordner, kampagne: &Kennung, mit_friedhof: bool, sieht: &dyn Fn(&str, &str) -> bool, s: Schreiber) -> Ergebnis<Kampagne> {
    let ordner = Kampagnenordner::neu(daten)?;
    let da = ordner.lies(kampagne)?;
    if da.abschluss.am > 0 {
        return Ok(da);
    }
    if da.stand == VORBEREITUNG {
        return Err(kaputt("Eine Kampagne in Vorbereitung lässt sich noch nicht abschließen."));
    }
    let (r, welt, boegen) = (Regelordner::neu(daten)?.lies()?, Weltordner::neu(daten)?, crate::bogen::Bogenordner::neu(daten)?);
    let jetzt = Timestamp::now().as_millisecond();
    let mut fest = vec![];
    for p in &da.plaetze {
        let Ok(id) = Kennung::parse(&p.bogen) else { continue };
        if !boegen.pfad(&id).is_file() {
            continue;
        }
        let platz = if p.name.is_empty() { String::new() } else { format!(" auf dem Platz „{}“", p.name) };
        let b = boegen.lies(&id).map_err(|f| kaputt(&format!("Der Charakter{platz} lässt sich gerade nicht lesen. Die Kampagne bleibt offen. ({f})")))?;
        let name = if b.name.trim().is_empty() { "Ohne Namen" } else { b.name.trim() };
        let mut f = welt.friere(&r, &b, &da.name, &|a| sieht(&b.besitzer, a), jetzt).map_err(|f| kaputt(&format!("„{name}“ ließ sich nicht einfrieren. Die Kampagne bleibt offen. ({f})")))?;
        f.id = feste_kennung(&["abschluss", da.id.als_str(), id.als_str(), &da.abschluss.runde.to_string()]);
        fest.push((name.to_string(), f));
    }
    for (i, (name, f)) in fest.iter().enumerate() {
        if let Err(grund) = welt.lege_fest_ab(f) {
            // Was schon liegt, gehört zu keinem Abschluss und geht wieder.
            fest[..i].iter().for_each(|(_, f)| welt.nimm_fest_zurueck(f));
            return Err(kaputt(&format!("„{name}“ ließ sich nicht einfrieren. Die Kampagne bleibt offen. ({grund})")));
        }
    }
    let mut neu = da.clone();
    // War sie nur auf „Beendet“ gestellt, läuft sie nach dem Öffnen wieder.
    neu.abschluss.vorher = if da.stand == BEENDET { "laeuft".into() } else { da.stand.clone() };
    (neu.abschluss.am, neu.abschluss.friedhof) = (jetzt, mit_friedhof);
    neu.stand = BEENDET.into();
    ordner.speichere(Some(&da), &neu, s)
}

/// Macht den Abschluss rückgängig. Die festen Fassungen bleiben.
pub fn oeffne_wieder(daten: &Datenordner, kampagne: &Kennung, s: Schreiber) -> Ergebnis<Kampagne> {
    let ordner = Kampagnenordner::neu(daten)?;
    let da = ordner.lies(kampagne)?;
    if da.stand != BEENDET {
        return Ok(da);
    }
    let mut neu = da.clone();
    neu.stand = if da.abschluss.vorher.is_empty() { "laeuft".into() } else { da.abschluss.vorher.clone() };
    if da.abschluss.am > 0 {
        neu.abschluss.runde += 1;
    }
    neu.abschluss.am = 0;
    ordner.speichere(Some(&da), &neu, s)
}

#[cfg(test)]
#[path = "geschichte_tests.rs"]
mod tests;
