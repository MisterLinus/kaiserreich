//! Das Tagebuch eines Charakters (0.6.28): ein Werkzeug der Art „Buch“ mit
//! dem Aussehen „tagebuch“. Seine Einträge stehen wie alle Bucheinträge am
//! Bogen des Spielers und reisen nur zwischen ihm und der Spielleitung.
//!
//! Alle Angaben stehen als Felder aus Kennung und Wert da. Eine App vor
//! 0.6.28 kennt das Aussehen nicht, zeigt das Buch schlicht und gibt jede
//! Angabe unverändert weiter.
//!
//! Der Spieler liest und ändert alles. Die Spielleitung liest alles, schreibt
//! Neues dazu und ändert oder löscht nur, was sie selbst geschrieben hat.

use std::collections::BTreeMap;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::bogen::{self, Bogen, Bogenordner, Bucheintrag, Buchfeld, Schreiber as Wer};
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::kalender::Kalender;
use kaiserreich_kern::kampagne::{self, Kampagne, Kampagnenordner, Werkzeug};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::ki::gespraech::Erlebtes;
use kaiserreich_kern::regelwerk::Regelordner;
use serde::Serialize;
use tauri::AppHandle;

use crate::bogenbefehle::betrachter;
use crate::dienstbefehle::als_spielleitung;
use crate::kampagnenbefehle::{aendernd, kaputt, kennung, nebenher};
use crate::regelbefehle::geraetekennung;
use crate::{Zustand, sperre};

const AUSSEHEN: &str = "tagebuch";
/// Die zwei Register. Eigene Namen, damit kein anderes Buch sie zufällig hat.
pub(crate) const EINTRAG: &str = "Tagebuch";
pub(crate) const BAND: &str = "Tagebuchband";
const TEXT: &str = "Text";
const TAG: &str = "Datum";
const BIS: &str = "Bis";
const IM_BAND: &str = "Band";
const SITZUNG: &str = "Sitzung";
const VON: &str = "Von";
const EINBAND: &str = "Einband";
const LEITUNG: &str = "Spielleitung";

/// So viele Zeichen hat ein einzelner Eintrag höchstens.
pub(crate) const ZEICHEN: usize = 200_000;
/// So groß darf ein Bogen werden, damit er sicher noch zum Dienst passt: Der
/// nimmt 6 MB, und verschlossen ist ein Bogen doppelt so groß.
pub(crate) const BOGEN_BYTES: usize = if cfg!(test) { 400_000 } else { 2_600_000 };
const HOECHSTENS: usize = 5000;

#[derive(Debug, Default, Serialize)]
pub(crate) struct Figur {
    bogen: String,
    name: String,
}

/// Eine Sitzung, aus der sich ein Eintrag übernehmen lässt.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Abend {
    id: String,
    nummer: i64,
    titel: String,
    welt_von: String,
    welt_bis: String,
    text: String,
    /// Ob die Spieler die Zusammenfassung schon lesen.
    frei: bool,
}

/// Eine Angabe, die beim Abgleich einer späteren wich.
#[derive(Debug, Serialize)]
pub(crate) struct Andere {
    id: String,
    eintrag: String,
    /// Leer meint die Überschrift.
    feld: String,
    wert: String,
    am: i64,
    leitung: bool,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct Tagebuch {
    /// Ob hier die Spielleitung liest.
    leitung: bool,
    /// Wessen Tagebuch es ist. Leer: Es gibt noch keins.
    bogen: String,
    name: String,
    figuren: Vec<Figur>,
    eintraege: Vec<Bucheintrag>,
    baende: Vec<Bucheintrag>,
    /// Je Eintrag sein erster und letzter Tag im Kalender der Welt.
    tage: BTreeMap<String, (i64, i64)>,
    andere: Vec<Andere>,
    sitzungen: Vec<Abend>,
    /// Wie voll der Bogen ist, in Hundertsteln.
    voll: u8,
    entwurf: Option<String>,
}

fn feld<'a>(e: &'a Bucheintrag, id: &str) -> &'a str {
    e.felder.iter().find(|f| f.id == id).map_or("", |f| f.wert.as_str())
}

fn setze(e: &mut Bucheintrag, id: &str, wert: &str) {
    match e.felder.iter_mut().find(|f| f.id == id) {
        Some(f) => f.wert = wert.into(),
        None if wert.is_empty() => {}
        None => e.felder.push(Buchfeld { id: id.into(), wert: wert.into(), ..Default::default() }),
    }
}

fn ist_tagebuch(w: &Werkzeug, id: &str) -> bool {
    w.id == id && w.art == "buch" && w.aussehen == AUSSEHEN
}

pub(crate) fn groesse(b: &Bogen) -> usize {
    serde_json::to_vec(b).map_or(0, |v| v.len())
}

/// Wer hier liest, in welchem Buch, und was es dazu gibt.
struct Ort {
    daten: Datenordner,
    /// Das Konto des Spielers, `None` bei der Spielleitung.
    konto: Option<Kennung>,
    buch: String,
    figuren: Vec<String>,
    sitzungen: Vec<Abend>,
}

fn finde(zustand: &Zustand, kampagne: &str, werkzeug: &str) -> Result<Ort, Fehler> {
    let fehlt = || kaputt("Dieses Tagebuch gibt es nicht (mehr).");
    let (daten, konto) = betrachter(zustand)?;
    let (figuren, sitzungen) = if konto.is_some() {
        let sichten = kampagne::beigelegt(&Regelordner::neu(&daten)?.lies()?);
        let k = sichten.iter().find(|k| k.id == kampagne && k.werkzeuge.iter().any(|w| ist_tagebuch(w, werkzeug))).ok_or_else(fehlt)?;
        let figuren = k.plaetze.iter().filter(|p| p.mein).filter_map(|p| p.person.as_ref()).map(|p| p.bogen.clone()).collect();
        let sitzungen = k
            .sitzungen
            .iter()
            .map(|s| Abend { id: s.id.clone(), nummer: s.nummer, titel: s.titel.clone(), welt_von: s.welt_von.clone(), welt_bis: s.welt_bis.clone(), text: s.text.clone(), frei: true })
            .collect();
        (figuren, sitzungen)
    } else {
        let k = Kampagnenordner::neu(&daten)?.lies(&kennung(kampagne)?)?;
        let w = k.werkzeuge.iter().find(|w| ist_tagebuch(w, werkzeug)).ok_or_else(fehlt)?;
        let figuren = k.plaetze.iter().map(|p| p.bogen.clone()).filter(|b| !b.is_empty() && (w.bogen.is_empty() || w.bogen == *b)).collect();
        let sitzungen = k
            .sitzungen
            .iter()
            .filter(|s| s.stand == kampagne::BEENDET && !s.zusammenfassung.trim().is_empty())
            .map(|s| Abend { id: s.id.clone(), nummer: s.nummer, titel: s.titel.clone(), welt_von: s.welt_von.clone(), welt_bis: s.welt_bis.clone(), text: s.zusammenfassung.clone(), frei: s.frei })
            .collect();
        (figuren, sitzungen)
    };
    Ok(Ort { daten, konto, buch: format!("{kampagne}/{werkzeug}"), figuren, sitzungen })
}

fn streue(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Der erste Band. Seine Kennung folgt aus dem Buch, damit zwei PCs denselben
/// anlegen. Solange ihn niemand gestaltet hat, steht er nirgends.
fn erster_band(buch: &str, am: i64) -> Bucheintrag {
    Bucheintrag { id: format!("band{:016x}", streue(buch.bytes())), buch: buch.into(), register: BAND.into(), am, ..Default::default() }
}

impl Ort {
    /// Der Bogen, an dem das Tagebuch hängt. Ein Spieler kommt nur an seinen.
    fn bogen(&self, ordner: &Bogenordner, bogen: &str) -> Result<Bogen, Fehler> {
        let fehlt = || kaputt("Dieser Charakter hat in der Kampagne keinen Platz (mehr).");
        if !self.figuren.iter().any(|f| f == bogen) {
            return Err(fehlt());
        }
        let b = ordner.lies(&Kennung::parse(bogen).map_err(|_| fehlt())?)?;
        if self.konto.as_ref().is_some_and(|k| b.besitzer != k.als_str()) {
            return Err(fehlt());
        }
        Ok(b)
    }

    fn wer(&self) -> &str {
        self.konto.as_ref().map_or("spielleitung", |k| k.als_str())
    }

    /// Ob dieser Leser den Eintrag ändern darf.
    fn darf(&self, e: &Bucheintrag) -> bool {
        self.konto.is_some() || (e.register == EINTRAG && feld(e, VON) == LEITUNG)
    }

    /// Wo der angefangene Text liegt: je Buch und Charakter einer.
    fn entwurfskennung(&self, bogen: &str) -> String {
        format!("tag{:016x}", streue(self.buch.bytes().chain([0]).chain(bogen.bytes())))
    }
}

/// Die Standardkalender aller Wikis, die dieser Leser hat.
fn kalender(zustand: &Zustand, daten: &Datenordner) -> Vec<Kalender> {
    let Ok(alle) = daten.arbeitsbereiche() else { return vec![] };
    alle.into_iter()
        .filter_map(|e| e.ergebnis.ok())
        .filter_map(|b| crate::wikibefehle::mit_bereich(zustand, b.angaben.id.als_str(), |w, einst, _| Ok(w.kalender_von(None, Some(einst)).cloned())).ok().flatten())
        .collect()
}

/// Liest „3. bis 7. Xanuar 1237“, oder Anfang und Ende getrennt. Was dem
/// Anfang fehlt, Monat oder Jahr, kommt vom Ende.
fn lies_tage(k: &Kalender, von: &str, bis: &str) -> Result<(i64, i64), String> {
    let (von, bis) = match von.split_once(" bis ") {
        Some((a, b)) if bis.trim().is_empty() => (a.trim(), b.trim()),
        _ => (von.trim(), bis.trim()),
    };
    let tage = |t: &str| k.lies(t).and_then(|d| k.spanne(&d));
    if bis.is_empty() {
        return tage(von);
    }
    let ende = tage(bis)?;
    let worte: Vec<&str> = bis.split_whitespace().collect();
    let anfang = tage(von).or_else(|f| (1..worte.len()).find_map(|i| tage(&format!("{von} {}", worte[i..].join(" "))).ok()).ok_or(f))?;
    if anfang.0 > ende.1 {
        return Err("Das Ende liegt vor dem Anfang.".into());
    }
    Ok((anfang.0, ende.1))
}

fn lies_in_allen(alle: &[Kalender], von: &str, bis: &str) -> Result<(i64, i64), String> {
    let mut fehler = "Diese Welt hat noch keinen Kalender.".to_string();
    for k in alle {
        match lies_tage(k, von, bis) {
            Ok(t) => return Ok(t),
            Err(f) => fehler = f,
        }
    }
    Err(fehler)
}

fn andere(b: &Bogen, buch: &str) -> Vec<Andere> {
    b.ersetzt
        .iter()
        .filter(|x| x.erledigt == 0)
        .filter_map(|x| {
            let (eintrag, angabe) = bogen::buchstelle(&x.ort)?;
            let e = b.bucheintraege.iter().find(|e| e.id == eintrag && e.buch == buch)?;
            let (wert, heute) = match &angabe {
                Some(f) => (x.wert.get("wert").and_then(|w| w.as_str()).unwrap_or_default(), feld(e, f)),
                None => (x.wert.get("name").and_then(|w| w.as_str()).unwrap_or_default(), e.name.as_str()),
            };
            (wert != heute).then(|| Andere { id: x.id.clone(), eintrag, feld: angabe.unwrap_or_default(), wert: wert.into(), am: x.am, leitung: x.von == "spielleitung" })
        })
        .collect()
}

/// Was in dieser Kampagne gespielt ist, das Älteste zuerst (0.6.28): die
/// beendeten Sitzungen mit Zusammenfassung und Ereignissen und alle
/// Tagebücher. Hat ein Abend einen Eintrag, steht seine Zusammenfassung nicht
/// noch einmal da.
pub(crate) fn erlebtes(zustand: &Zustand, k: &Kampagne) -> Result<Vec<Erlebtes>, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let mut eintraege: Vec<(Bucheintrag, String, Option<i64>)> = vec![];
    for w in k.werkzeuge.iter().filter(|w| ist_tagebuch(w, &w.id)) {
        let figuren = lies(zustand, k.id.als_str(), &w.id, "")?.figuren;
        for f in figuren {
            let t = lies(zustand, k.id.als_str(), &w.id, &f.bogen)?;
            eintraege.extend(t.eintraege.into_iter().map(|e| (t.tage.get(&e.id).map(|t| t.0), e)).map(|(tag, e)| (e, f.name.clone(), tag)));
        }
    }
    let alle = kalender(zustand, &daten);
    let mut sitzungen: Vec<&kampagne::Sitzung> = k.sitzungen.iter().filter(|s| s.stand == kampagne::BEENDET).collect();
    sitzungen.sort_by_key(|s| s.nummer);
    // Ohne lesbaren Tag steht ein Abend gleich hinter dem davor.
    let (mut zuletzt, mut tage, mut aus) = (i64::MIN, BTreeMap::new(), vec![]);
    for s in &sitzungen {
        zuletzt = lies_in_allen(&alle, &s.welt_von, &s.welt_bis).map_or(zuletzt, |t| t.0);
        tage.insert(s.id.as_str(), zuletzt);
        let im_buch = eintraege.iter().any(|(e, ..)| feld(e, SITZUNG) == s.id);
        let mut text = if im_buch { String::new() } else { s.zusammenfassung.trim().to_string() };
        for e in k.ereignisse.iter().filter(|e| e.sitzung == s.id && e.weg == 0 && !e.text.trim().is_empty()) {
            text.push_str(&format!("\n- {}", e.text.trim()));
        }
        if !text.trim().is_empty() {
            let titel = if s.titel.is_empty() { "Ein Abend".into() } else { s.titel.clone() };
            aus.push((zuletzt, Erlebtes { aus: String::new(), tag: spanne(&s.welt_von, &s.welt_bis), titel, text: text.trim().into() }));
        }
    }
    for (e, wer, tag) in eintraege {
        let tag = tag.or_else(|| tage.get(feld(&e, SITZUNG)).copied()).unwrap_or(i64::MAX);
        aus.push((tag, Erlebtes { aus: format!("Tagebuch von {wer}"), tag: spanne(feld(&e, TAG), feld(&e, BIS)), titel: e.name.clone(), text: feld(&e, TEXT).into() }));
    }
    aus.sort_by_key(|(tag, _)| *tag);
    Ok(aus.into_iter().map(|(_, e)| e).collect())
}

fn spanne(von: &str, bis: &str) -> String {
    if bis.is_empty() || bis == von { von.into() } else { format!("{von} bis {bis}") }
}

pub(crate) fn lies(zustand: &Zustand, kampagne: &str, werkzeug: &str, bogen: &str) -> Result<Tagebuch, Fehler> {
    let ort = finde(zustand, kampagne, werkzeug)?;
    let ordner = Bogenordner::neu(&ort.daten)?;
    let da: Vec<Bogen> = ort.figuren.iter().filter_map(|f| ort.bogen(&ordner, f).ok()).collect();
    let mut aus = Tagebuch { leitung: ort.konto.is_none(), figuren: da.iter().map(|b| Figur { bogen: b.id.to_string(), name: b.name.clone() }).collect(), ..Default::default() };
    let Some(b) = da.iter().find(|b| b.id.als_str() == bogen).or(da.first()) else { return Ok(aus) };
    (aus.bogen, aus.name) = (b.id.to_string(), b.name.clone());
    for e in b.bucheintraege.iter().filter(|e| e.buch == ort.buch) {
        if e.register == BAND { aus.baende.push(e.clone()) } else { aus.eintraege.push(e.clone()) }
    }
    let alle = kalender(zustand, &ort.daten);
    for e in &aus.eintraege {
        if let Ok(t) = lies_in_allen(&alle, feld(e, TAG), feld(e, BIS)) {
            aus.tage.insert(e.id.clone(), t);
        }
    }
    // Ohne lesbares Datum steht ein Eintrag hinten, in der Reihenfolge des Schreibens.
    aus.eintraege.sort_by_key(|e| (aus.tage.get(&e.id).map_or(i64::MAX, |t| t.0), e.am));
    aus.baende.sort_by(|a, b| a.am.cmp(&b.am).then_with(|| a.id.cmp(&b.id)));
    if aus.baende.is_empty() {
        aus.baende.push(erster_band(&ort.buch, 0));
    }
    aus.andere = andere(b, &ort.buch);
    aus.voll = (groesse(b) * 100 / BOGEN_BYTES).min(100) as u8;
    aus.entwurf = ort.daten.entwurf_von(AUSSEHEN, &ort.entwurfskennung(&aus.bogen)).unwrap_or_default();
    aus.sitzungen = ort.sitzungen;
    Ok(aus)
}

/// Schreibt den geänderten Bogen, wenn er noch zum Dienst passt. `da` ist der
/// Stand, von dem die Änderung ausging.
fn sichere(zustand: &Zustand, ort: &Ort, ordner: &Bogenordner, da: &Bogen, neu: &Bogen) -> Result<(), Fehler> {
    let gross = groesse(neu);
    if gross > BOGEN_BYTES && gross > groesse(da) {
        return Err(kaputt("An diesem Charakter ist kein Platz mehr für so viel Text. Dein Text ist nicht verloren: Er bleibt hier als Entwurf stehen."));
    }
    let geraet = geraetekennung(zustand)?;
    ordner.speichere(Some(da), neu, Wer { wer: ort.wer(), geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(())
}

/// Legt einen Eintrag oder Band an oder ändert ihn. `basis` ist der Eintrag,
/// wie er beim Öffnen war: Kam seither eine andere Fassung an, gilt diese
/// spätere, und die andere bleibt daneben lesbar.
pub(crate) fn schreibe(zustand: &Zustand, kampagne: &str, werkzeug: &str, bogen: &str, neu: Bucheintrag, basis: Option<Bucheintrag>) -> Result<String, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let ort = finde(zustand, kampagne, werkzeug)?;
    let ordner = Bogenordner::neu(&ort.daten)?;
    let da = ort.bogen(&ordner, bogen)?;
    let ist_band = neu.register == BAND;
    if !ist_band && neu.register != EINTRAG {
        return Err(kaputt("Das gehört nicht in ein Tagebuch."));
    }
    if ist_band && ort.konto.is_none() {
        return Err(kaputt("Bände legt nur der Spieler an."));
    }
    let hier = da.bucheintraege.iter().find(|x| x.id == neu.id && !neu.id.is_empty());
    if hier.is_some_and(|x| x.buch != ort.buch || (x.register == BAND) != ist_band) {
        return Err(kaputt("Dieser Eintrag gehört in ein anderes Buch."));
    }
    if hier.is_some_and(|x| !ort.darf(x)) {
        return Err(kaputt("Diesen Eintrag hat der Spieler geschrieben. Ändern kann ihn nur er."));
    }
    let name = neu.name.trim();
    if ist_band && name.chars().count() > 80 || name.chars().count() > 400 || feld(&neu, TEXT).chars().count() > ZEICHEN || neu.felder.iter().any(|f| f.id != TEXT && f.wert.chars().count() > 400) {
        return Err(kaputt("Das ist zu lang für einen Eintrag."));
    }
    if !ist_band && (name.is_empty() || feld(&neu, TEXT).trim().is_empty()) {
        return Err(kaputt("Ein Eintrag braucht eine Überschrift und einen Text."));
    }
    let jetzt = crate::geraet::jetzt() as i64 * 1000;
    let mut ganz = da.clone();
    let mut eintrag = hier.cloned().unwrap_or_else(|| {
        let id = if Kennung::parse(&neu.id).is_ok() { neu.id.clone() } else { Kennung::neu().to_string() };
        let mut e = Bucheintrag { id, buch: ort.buch.clone(), register: neu.register.clone(), am: jetzt, ..Default::default() };
        if ort.konto.is_none() {
            setze(&mut e, VON, LEITUNG);
        }
        e
    });
    if hier.is_none() && da.bucheintraege.len() >= HOECHSTENS {
        return Err(kaputt("An diesem Charakter ist kein Platz mehr für weitere Einträge. Dein Text bleibt hier als Entwurf stehen."));
    }
    let basis = basis.filter(|b| hier.is_some_and(|h| h.id == b.id));
    // Angabe für Angabe: Was ich nicht geändert habe, bleibt, wie es inzwischen ist.
    let mut wichen: Vec<Option<&'static str>> = vec![];
    let mut nimm = |angabe: Option<&'static str>, heute: &str, mein: &str, vorher: Option<&str>| -> bool {
        if heute == mein || vorher == Some(mein) {
            return false;
        }
        if vorher.is_some_and(|v| v != heute) {
            wichen.push(angabe);
        }
        true
    };
    if nimm(None, &eintrag.name.clone(), name, basis.as_ref().map(|b| b.name.as_str())) {
        eintrag.name = name.into();
    }
    let angaben: &[&'static str] = if ist_band { &[EINBAND] } else { &[TAG, BIS, IM_BAND, SITZUNG, TEXT] };
    for f in angaben {
        let mein = if *f == TEXT { feld(&neu, f).trim_end() } else { feld(&neu, f).trim() };
        if nimm(Some(f), feld(&eintrag.clone(), f), mein, basis.as_ref().map(|b| feld(b, f))) {
            setze(&mut eintrag, f, mein);
        }
    }
    let id = eintrag.id.clone();
    // Was inzwischen ankam, kannte dieses Fenster nicht. Ohne den Vermerk
    // darüber gilt es wie eine gleichzeitige Änderung, und der Kern hebt die
    // andere Fassung auf.
    let mut gelesen = da.clone();
    for angabe in wichen {
        gelesen.buch.remove(&bogen::als_buchstelle(&id, angabe));
        let Some((x, b)) = gelesen.bucheintraege.iter_mut().find(|x| x.id == id).zip(basis.as_ref()) else { continue };
        match angabe {
            Some(f) => setze(x, f, feld(b, f)),
            None => x.name = b.name.clone(),
        }
    }
    ganz.buch = gelesen.buch.clone();
    match ganz.bucheintraege.iter_mut().find(|x| x.id == id) {
        Some(x) => *x = eintrag,
        None => {
            // Der erste Band steht erst nirgends. Kommt ein zweiter dazu, muss er es.
            let erster = erster_band(&ort.buch, jetzt - 1);
            if ist_band && id != erster.id && !da.bucheintraege.iter().any(|x| x.buch == ort.buch && x.register == BAND) {
                ganz.bucheintraege.push(erster);
            }
            ganz.bucheintraege.push(eintrag);
        }
    }
    sichere(zustand, &ort, &ordner, &gelesen, &ganz)?;
    Ok(id)
}

pub(crate) fn loesche(zustand: &Zustand, kampagne: &str, werkzeug: &str, bogen: &str, id: &str) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let ort = finde(zustand, kampagne, werkzeug)?;
    let ordner = Bogenordner::neu(&ort.daten)?;
    let da = ort.bogen(&ordner, bogen)?;
    let Some(e) = da.bucheintraege.iter().find(|x| x.id == id && x.buch == ort.buch) else { return Ok(()) };
    if !ort.darf(e) {
        return Err(kaputt("Das hat der Spieler geschrieben. Löschen kann es nur er."));
    }
    if e.register == BAND {
        let hier = |x: &&Bucheintrag| x.buch == ort.buch;
        let mut baende: Vec<&Bucheintrag> = da.bucheintraege.iter().filter(hier).filter(|x| x.register == BAND).collect();
        baende.sort_by(|a, b| a.am.cmp(&b.am).then_with(|| a.id.cmp(&b.id)));
        // Was keinen oder einen fehlenden Band nennt, steht im ersten.
        let erster = baende.first().is_some_and(|b| b.id == id);
        let darin = |x: &Bucheintrag| feld(x, IM_BAND) == id || erster && !baende.iter().any(|b| b.id == feld(x, IM_BAND));
        if da.bucheintraege.iter().filter(hier).any(|x| x.register != BAND && darin(x)) {
            return Err(kaputt("In diesem Band stehen noch Einträge. Verschiebe sie zuerst in einen anderen."));
        }
    }
    let mut neu = da.clone();
    neu.bucheintraege.retain(|x| x.id != id);
    sichere(zustand, &ort, &ordner, &da, &neu)
}

/// Entscheidet zwischen zwei Fassungen einer Angabe: die andere nehmen oder
/// die heutige behalten.
pub(crate) fn entscheide(zustand: &Zustand, kampagne: &str, werkzeug: &str, bogen: &str, id: &str, nehmen: bool) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let ort = finde(zustand, kampagne, werkzeug)?;
    let ordner = Bogenordner::neu(&ort.daten)?;
    let da = ort.bogen(&ordner, bogen)?;
    let Some(a) = andere(&da, &ort.buch).into_iter().find(|a| a.id == id) else { return Ok(()) };
    let mut neu = da.clone();
    let e = neu.bucheintraege.iter_mut().find(|e| e.id == a.eintrag).ok_or_else(|| kaputt("Diesen Eintrag gibt es nicht mehr."))?;
    if !ort.darf(e) {
        return Err(kaputt("Diesen Eintrag hat der Spieler geschrieben. Entscheiden kann nur er."));
    }
    if nehmen {
        if a.feld.is_empty() { e.name = a.wert } else { setze(e, &a.feld, &a.wert) }
    }
    let jetzt = crate::geraet::jetzt() as i64 * 1000;
    for x in neu.ersetzt.iter_mut().filter(|x| x.id == id) {
        (x.erledigt, x.wert) = (jetzt, serde_json::Value::Null);
    }
    sichere(zustand, &ort, &ordner, &da, &neu)
}

// ---------- Befehle ----------

#[tauri::command]
pub(crate) async fn tagebuch_stand(app: AppHandle, kampagne: String, werkzeug: String, bogen: String) -> Result<Tagebuch, Fehler> {
    nebenher(app, move |_, z| lies(z, &kampagne, &werkzeug, &bogen)).await
}

/// Erster und letzter Tag eines Datums der Spielwelt, oder warum es keines ist.
#[tauri::command]
pub(crate) async fn tagebuch_datum(app: AppHandle, von: String, bis: String) -> Result<(i64, i64), Fehler> {
    nebenher(app, move |_, z| {
        let (daten, _) = betrachter(z)?;
        lies_in_allen(&kalender(z, &daten), &von, &bis).map_err(|f| kaputt(&f))
    })
    .await
}

#[tauri::command]
pub(crate) async fn tagebuch_speichern(app: AppHandle, kampagne: String, werkzeug: String, bogen: String, eintrag: Bucheintrag, basis: Option<Bucheintrag>) -> Result<String, Fehler> {
    aendernd(app, move |app, z| {
        let id = schreibe(z, &kampagne, &werkzeug, &bogen, eintrag, basis)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn tagebuch_loeschen(app: AppHandle, kampagne: String, werkzeug: String, bogen: String, id: String) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        loesche(z, &kampagne, &werkzeug, &bogen, &id)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

#[tauri::command]
pub(crate) async fn tagebuch_entscheiden(app: AppHandle, kampagne: String, werkzeug: String, bogen: String, id: String, nehmen: bool) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        entscheide(z, &kampagne, &werkzeug, &bogen, &id, nehmen)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

/// Hält angefangenen Text auf diesem PC fest, oder vergisst ihn.
#[tauri::command]
pub(crate) async fn tagebuch_entwurf(app: AppHandle, kampagne: String, werkzeug: String, bogen: String, inhalt: Option<String>) -> Result<(), Fehler> {
    nebenher(app, move |_, z| merke(z, &kampagne, &werkzeug, &bogen, inhalt.as_deref())).await
}

pub(crate) fn merke(zustand: &Zustand, kampagne: &str, werkzeug: &str, bogen: &str, inhalt: Option<&str>) -> Result<(), Fehler> {
    let ort = finde(zustand, kampagne, werkzeug)?;
    ort.bogen(&Bogenordner::neu(&ort.daten)?, bogen)?;
    let id = ort.entwurfskennung(bogen);
    match inhalt {
        Some(t) => ort.daten.merke_entwurf(AUSSEHEN, &id, t),
        None => ort.daten.vergiss_entwurf(AUSSEHEN, &id),
    }
}

#[cfg(test)]
#[path = "tagebuch_tests.rs"]
mod tests;
