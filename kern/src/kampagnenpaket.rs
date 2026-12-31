//! Eine ganze Kampagne als eine Datei (0.6.14).
//!
//! Damit zieht eine fertig eingerichtete Kampagne in eine andere Welt um,
//! etwa aus der Probewelt in die echte: mit Fraktionen, Blättern, Notizen,
//! Regeln, Werkzeugen, Bildern und Dateien.
//!
//! **Was nicht mitkommt.** Konten, Charaktere und wer wo saß. Die gibt es in
//! der anderen Welt nicht. Was nur für einen bestimmten Charakter freigegeben
//! war, ist nach dem Einlesen für niemanden freigegeben. Was an einem Platz
//! hängt, bleibt daran.
//!
//! **Nie überschrieben.** Eingelesen entsteht immer eine neue Kampagne in
//! Vorbereitung. Eine vorhandene bleibt, wie sie ist.
//!
//! Die Datei ist fremd, auch wenn sie von hier kommt: Jede Beilage muss eine
//! Art haben, die die App sonst auch annimmt, und ihre Namen vergibt die App neu.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::base64;
use crate::bogen::Schreiber;
use crate::fehler::{Ergebnis, Fehler};
use crate::kampagne::{GROESSTES_BILD, GROESSTE_ABLAGE, GROESSTE_SCHRIFT, Kampagne, Kampagnenordner, VORBEREITUNG, inhalt_passt, ist_ablage, kurzname};
use crate::kennung::Kennung;

pub const ART: &str = "kaiserreich-kampagne";
pub const PAKETFORMAT: u32 = 1;
pub const GROESSTES_PAKET: usize = 300 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paket {
    pub art: String,
    pub formatversion: u32,
    /// Mit welcher App es gesichert wurde.
    #[serde(default)]
    pub app: String,
    pub kampagne: Value,
    /// Name und Inhalt, als Base64.
    #[serde(default)]
    pub dateien: BTreeMap<String, String>,
}

/// Was in einem Paket steckt, bevor jemand es einliest.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Paketschau {
    pub name: String,
    /// Bezeichnung und Anzahl, nur was es gibt.
    pub inhalt: Vec<(String, usize)>,
    /// Artikel, auf die sie verweist und die es hier nicht gibt: wie die Stelle heißt, sonst die Kennung.
    pub ohne_artikel: Vec<String>,
    /// So viele Völker und Freigaben nennt sie, die es in den Regeln hier nicht gibt.
    pub ohne_regel: usize,
    /// Beilagen, die sie nennt und die fehlen oder nicht passen.
    pub ohne_datei: usize,
    /// So heißt eine Kampagne hier, die aus derselben Quelle stammt.
    pub schon_da: String,
}

fn kaputt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

/// Nimmt heraus, was nur in dieser Welt einen Sinn hat.
pub fn ohne_menschen(k: &mut Kampagne) {
    k.eingeladen.clear();
    k.absagen.clear();
    k.antworten.clear();
    k.beute.clear();
    k.buch.clear();
    k.ersetzt.clear();
    k.stand = VORBEREITUNG.into();
    let plaetze: BTreeSet<String> = k.plaetze.iter().map(|p| p.id.clone()).collect();
    for p in &mut k.plaetze {
        p.bogen.clear();
        p.konto.clear();
    }
    for f in &mut k.fraktionen {
        f.charaktere.clear();
    }
    for a in &mut k.ablage {
        if a.fuer.is_empty() {
            continue;
        }
        a.fuer.retain(|n| plaetze.contains(&n.id));
        // Eine leere Liste hieße „für alle“.
        if a.fuer.is_empty() {
            a.frei = false;
        }
    }
    for o in k.dateiordner.iter_mut().filter(|o| !o.fuer.is_empty()) {
        o.fuer.retain(|n| plaetze.contains(&n.id));
        if o.fuer.is_empty() {
            o.frei = false;
        }
    }
    for s in &mut k.sitzungen {
        s.charaktere.clear();
    }
    for e in &mut k.ereignisse {
        e.charaktere.clear();
    }
    for q in &mut k.quests {
        q.charaktere.clear();
    }
    for w in &mut k.werkzeuge {
        w.bogen.clear();
    }
    for b in &mut k.blaetter {
        b.antrag.clear();
        for s in &mut b.stimmen {
            s.bogen.clear();
            s.gezaehlt.clear();
        }
    }
}

/// Schreibt eine Kampagne samt ihren Dateien in ein Paket.
pub fn packe(ordner: &Kampagnenordner, id: &Kennung, app: &str) -> Ergebnis<Vec<u8>> {
    let mut k = ordner.lies(id)?;
    let mut dateien = BTreeMap::new();
    for name in k.dateien() {
        if let Some(pfad) = ordner.dateipfad(id, name) {
            dateien.insert(name.to_string(), base64::kodiere(&crate::ablage::lies_bytes(&pfad)?));
        }
    }
    ohne_menschen(&mut k);
    // Base64 macht aus drei Bytes vier. Was hier nicht mehr hineinpasst, ließe sich nie einlesen.
    if dateien.values().map(String::len).sum::<usize>() > GROESSTES_PAKET - 20 * 1024 * 1024 {
        return Err(kaputt("Die Dateien dieser Kampagne sind zusammen zu groß für ein Paket. Nimm große Dateien aus dem Kampagnenordner und versuch es noch einmal."));
    }
    let paket = Paket { art: ART.into(), formatversion: PAKETFORMAT, app: app.into(), kampagne: serde_json::to_value(&k).expect("immer schreibbar"), dateien };
    Ok(serde_json::to_vec(&paket).expect("immer schreibbar"))
}

/// Liest ein Paket. Gespeichert wird dabei nichts.
pub fn lies(bytes: &[u8]) -> Ergebnis<(Kampagne, BTreeMap<String, Vec<u8>>)> {
    if bytes.len() > GROESSTES_PAKET {
        return Err(kaputt("Dieses Paket ist zu groß."));
    }
    let fremd = || kaputt("Das ist kein Kampagnenpaket.");
    let paket: Paket = serde_json::from_slice(bytes).map_err(|_| fremd())?;
    if paket.art != ART {
        return Err(fremd());
    }
    if paket.formatversion > PAKETFORMAT || paket.kampagne["formatversion"].as_u64().unwrap_or(1) > u64::from(crate::kampagne::FORMAT) {
        return Err(kaputt("Dieses Paket stammt aus einer neueren App. Bitte erst die App erneuern."));
    }
    let mut k: Kampagne = serde_json::from_value(paket.kampagne).map_err(|_| fremd())?;
    ohne_menschen(&mut k);
    let genannt: BTreeSet<String> = k.dateien().into_iter().map(String::from).collect();
    let mut dateien = BTreeMap::new();
    for (name, inhalt) in paket.dateien.into_iter().filter(|(n, _)| genannt.contains(n)) {
        let Some(b) = base64::dekodiere(&inhalt) else { continue };
        if passt(&name, &b) {
            dateien.insert(name, b);
        }
    }
    Ok((k, dateien))
}

fn passt(name: &str, b: &[u8]) -> bool {
    if !inhalt_passt(name, b) {
        return false;
    }
    if ist_ablage(name) {
        return b.len() <= GROESSTE_ABLAGE;
    }
    kurzname(name).is_some() && b.len() <= if name.starts_with("schrift-") { GROESSTE_SCHRIFT } else { GROESSTES_BILD }
}

/// Alle Stellen, die auf einen Artikel verweisen, als `Arbeitsbereich/Kennung`,
/// davor, wie die Stelle heißt.
fn artikelstellen(k: &mut Kampagne) -> Vec<(&str, &mut String)> {
    let mut aus: Vec<(&str, &mut String)> = k.bloecke.iter_mut().filter(|b| b.art == "artikel").map(|b| (b.titel.as_str(), &mut b.ziel)).collect();
    aus.extend(k.seiten.iter_mut().filter(|s| s.art == "artikel").map(|s| (s.titel.as_str(), &mut s.ziel)));
    for f in &mut k.fraktionen {
        aus.push((f.name.as_str(), &mut f.artikel));
        aus.extend(f.vertretung.iter_mut().map(|v| (v.name.as_str(), &mut v.artikel)));
    }
    aus.extend(k.figuren.iter_mut().map(|v| (v.name.as_str(), &mut v.artikel)));
    aus.extend(k.karten.iter_mut().flat_map(|x| &mut x.orte).map(|o| (o.name.as_str(), &mut o.artikel)));
    aus.extend(k.quests.iter_mut().map(|q| (q.titel.as_str(), &mut q.artikel)));
    aus.extend(k.regeln.iter_mut().map(|e| (e.name.as_str(), &mut e.artikel)));
    for e in &mut k.ereignisse {
        aus.extend(e.artikel.iter_mut().map(|a| ("Ereignis", &mut a.id)));
        aus.push(("Ereignis", &mut e.wohin));
    }
    aus.retain(|(_, a)| !a.is_empty());
    aus
}

/// Völker und Freigaben, die sie nennt und die nicht in ihren eigenen Regeln stehen.
fn regelstellen(k: &Kampagne) -> BTreeSet<&str> {
    let eigene: BTreeSet<&str> = k.regeln.iter().map(|e| e.id.as_str()).collect();
    k.voelker.iter().chain(&k.freigaben).chain(k.plaetze.iter().flat_map(|p| &p.voelker)).map(|n| n.id.as_str()).filter(|id| !id.is_empty() && !eigene.contains(id)).collect()
}

/// Aus welcher Kampagne sie stammt, auch über mehrere Pakete hinweg.
fn herkunft(k: &Kampagne) -> &str {
    if k.herkunft.is_empty() { k.id.als_str() } else { &k.herkunft }
}

pub fn schau(k: &Kampagne, dateien: &BTreeMap<String, Vec<u8>>, gibt: &dyn Fn(&str) -> bool, regel: &dyn Fn(&str) -> bool, da: &[Kampagne]) -> Paketschau {
    let zahl = |name: &str, n: usize| (n > 0).then(|| (name.to_string(), n));
    let nachtraege = k.blaetter.iter().filter(|b| !b.zu.is_empty()).count();
    let genannt = k.dateien();
    Paketschau {
        name: k.name.clone(),
        inhalt: [
            zahl("Plätze", k.plaetze.len()),
            zahl("Aufträge an Plätzen", k.plaetze.iter().filter(|p| !p.auftrag.trim().is_empty()).count()),
            zahl("Fraktionen", k.fraktionen.len()),
            zahl("Vertreter", k.fraktionen.iter().map(|f| f.vertreter_alle().len()).sum()),
            zahl("Porträts", k.fraktionen.iter().flat_map(|f| f.vertreter_alle()).chain(k.figuren.iter().cloned()).filter(|v| !v.bild.is_empty()).count()),
            zahl("Figuren ohne Fraktion", k.figuren.len()),
            zahl("Pläne im Machtapparat", k.fraktionen.iter().map(|f| f.plaene.len()).sum()),
            zahl("Feste Termine", k.termine.len()),
            zahl("Gegner", k.gegner.len()),
            zahl("Provinzen auf der Karte", k.karten.iter().map(|x| x.provinzen.len()).sum()),
            zahl("Orte auf der Karte", k.karten.iter().map(|x| x.orte.len()).sum()),
            zahl("Blätter zum Unterschreiben", k.blaetter.len() - nachtraege),
            zahl("Nachträge", nachtraege),
            zahl("Tage auf der Startseite", k.start.tage.len()),
            zahl("Teile der Kampagnenseite", k.bloecke.len()),
            zahl("Geheime Notizen", k.seiten.len()),
            zahl("Quests", k.quests.len()),
            zahl("Sitzungen", k.sitzungen.len()),
            zahl("Ereignisse", k.ereignisse.len()),
            zahl("Werkzeuge", k.werkzeuge.len()),
            zahl("Eigene Regeln", k.regeln.len()),
            zahl("Dateien im Kampagnenordner", k.ablage.len()),
            zahl("Bilder, Schriften und Dateien", dateien.len()),
        ]
        .into_iter()
        .flatten()
        .collect(),
        ohne_artikel: artikelstellen(&mut k.clone()).into_iter().filter(|(_, a)| !gibt(a)).map(|(wo, a)| (a.clone(), if wo.is_empty() { a.clone() } else { wo.to_string() })).collect::<BTreeMap<_, _>>().into_values().collect(),
        ohne_regel: regelstellen(k).into_iter().filter(|id| !regel(id)).count(),
        ohne_datei: genannt.iter().filter(|n| !dateien.contains_key(**n)).count(),
        schon_da: da.iter().find(|x| herkunft(x) == herkunft(k) || !k.kennung.is_empty() && x.kennung == k.kennung).map(|x| if x.name.trim().is_empty() { "Ohne Namen".into() } else { x.name.clone() }).unwrap_or_default(),
    }
}

/// Biegt jeden Verweis auf den Artikel dieser Welt um. Was es hier nicht gibt,
/// bleibt stehen: Kommt der Artikel später, stimmt der Verweis wieder.
pub fn richte_artikel(k: &mut Kampagne, finde: &dyn Fn(&str) -> Option<String>) {
    for (_, a) in artikelstellen(k) {
        if let Some(neu) = finde(a) {
            *a = neu;
        }
    }
}

/// Legt die Kampagne an. Erst liegen alle Dateien da, dann sie selbst: Bricht
/// es ab, gibt es keine halbe Kampagne.
pub fn lege_an(ordner: &Kampagnenordner, mut k: Kampagne, dateien: BTreeMap<String, Vec<u8>>, s: Schreiber) -> Ergebnis<Kampagne> {
    k.herkunft = herkunft(&k).to_string();
    k.id = Kennung::neu();
    let mut neu = BTreeMap::new();
    for name in k.dateien().into_iter().map(String::from).collect::<Vec<_>>() {
        // Was fehlt, soll auch nicht genannt sein.
        let ersatz = dateien.contains_key(&name).then(|| name.split_once('-').zip(name.rsplit_once('.'))).flatten().map(|((art, _), (_, ende))| format!("{art}-{}.{ende}", Kennung::neu().als_str()));
        neu.insert(name, ersatz.unwrap_or_default());
    }
    for (alt, name) in neu.iter().filter(|(_, n)| !n.is_empty()) {
        ordner.schreibe_datei(&k.id, name, &dateien[alt])?;
    }
    for name in k.dateien_mut() {
        *name = neu.get(name.as_str()).cloned().unwrap_or_default();
    }
    k.ablage.retain(|a| !a.datei.is_empty());
    ordner.speichere(None, &k, s)
}

#[cfg(test)]
#[path = "kampagnenpaket_tests.rs"]
mod tests;
