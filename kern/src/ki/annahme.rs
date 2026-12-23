//! Annehmen und Zurücknehmen (0.5.0, ab Schritt 4): die einzige Stelle, an der
//! aus einem Vorschlag eine Änderung am Artikel wird.
//!
//! Jede Annahme steht im Protokoll, und zwar bevor der Artikel geschrieben
//! wird. Stürzt die App dazwischen ab, entscheidet der Absatz selbst, ob sie
//! geschehen ist ([`lage`]).

use std::collections::HashSet;
use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::abgewiesen;
use super::akte::{Akte, Art, Blick, FORMAT, Fundstelle, Ort, Verdacht, Verdachtsgrund, Vorschlag, Weitere};
use super::auswertung::{abdruck_angaben, abdruck_entscheidung};
use super::entscheidungen::{self, Entscheidung, Status};
use super::material;
use super::ordner::{Alle, Kiordner, lies, lies_alle};
use super::plan::{Ungesehen, Welt, wissen_im_umkreis, worte_der_welt};
use super::schutz::{Geheimwissen, ist_offen, nennt};
use crate::ablage;
use crate::artikel::Artikel;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};
use crate::sicht::Sicht;
use crate::wiki::absatz::{Ersetzung, Stelle, ersetze_absatz, neue_ziele, pruefe_neuen_text};
use crate::wiki::{Verzeichnis, absatz};

/// Eine Annahme im Protokoll.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Eintrag {
    pub format: u32,
    pub id: Kennung,
    pub wann: Timestamp,
    pub artikel: Kennung,
    pub titel: String,
    pub absatz: AbsatzId,
    /// Beides der ganze Absatz.
    pub alt: String,
    pub neu: String,
    /// Des Absatzes gleich nach dem Schreiben.
    pub abdruck_neu: String,
    /// Des Artikels vor und nach dem Schreiben.
    pub fassung_vor: String,
    pub fassung_nach: String,
    pub akte: Kennung,
    pub vorschlag: u32,
    pub profil_name: String,
    pub modell: String,
    /// Die Spielleitung hat den Text vorher geändert.
    pub bearbeitet: bool,
    /// Die Spieler bekommen einen Hinweis.
    pub neuigkeit: bool,
    /// Erst wahr, wenn auch der Artikel geschrieben ist.
    pub vollzogen: bool,
    pub zurueckgenommen: Option<Timestamp>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Was die Spielleitung erst bestätigen muss.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nachfrage {
    /// Die Stelle ist offen, aber der Auftrag kannte Geheimes, oder was er
    /// kannte, ist es inzwischen.
    Geheimes,
    /// Der Artikel hat sich an anderer Stelle geändert.
    ArtikelGeaendert,
    /// Eine andere genannte Fundstelle hat sich geändert.
    FundstelleGeaendert,
}

/// Was sich nicht bestätigen lässt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Abweisung {
    /// Der Text könnte an einer offenen Stelle Geheimes verraten.
    Verdacht,
    /// Ein eigener Auftrag, der Geheimes sehen durfte, ändert nichts Offenes.
    NurNeuSchreiben,
    /// Etwas Geheimes, das mitging, ist gelöscht, geändert oder unlesbar. Ein selbst
    /// bearbeiteter Text lässt sich damit nicht mehr vergleichen.
    GeheimesFehlt,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "art", rename_all = "snake_case")]
pub enum Annahme {
    Angenommen { eintrag: Kennung },
    Nachfragen { gruende: Vec<Nachfrage>, alt: String, neu: String },
    Abgewiesen { grund: Abweisung, verdacht: Vec<Verdacht> },
    /// Die Stelle ist nicht mehr die geprüfte. `jetzt` fehlt, wenn es sie nicht mehr gibt.
    Geaendert { jetzt: Option<String>, alt: String, neu: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "art", rename_all = "snake_case")]
pub enum Ruecknahme {
    Zurueckgenommen,
    /// Die alte Fassung nennt an einer offenen Stelle, was inzwischen geheim ist,
    /// oder das lässt sich nicht sicher sagen (`unvollstaendig`): Eine Datei der
    /// Welt, ein Eintrag im Archiv oder der Bericht ist beschädigt, oder eine
    /// Kennung kommt doppelt vor.
    Nachfragen { verdacht: Vec<Verdacht>, unvollstaendig: bool, alt: String, neu: String },
    /// Die Stelle wurde von Hand geändert. Es wurde nichts geschrieben.
    Geaendert { jetzt: Option<String>, alt: String, neu: String },
}

/// Die Zusage der Spielleitung zu einem Vorschlag.
#[derive(Debug, Clone, Copy)]
pub struct Ja<'a> {
    /// Der bearbeitete Text. Fehlt er, gilt der Vorschlag.
    pub text: Option<&'a str>,
    pub bestaetigt: &'a [Nachfrage],
    pub neuigkeit: bool,
}

/// Wie es heute um eine Annahme steht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Eintragslage {
    Angenommen,
    Geaendert,
    /// Die App endete, bevor der Artikel geschrieben war.
    NichtGeschehen,
}

/// Ist der Eintrag zurückgenommen, sagt das `zurueckgenommen` und nicht die Lage.
pub fn lage(verzeichnis: &Verzeichnis, eintrag: &Eintrag) -> Eintragslage {
    let Ok(artikel) = verzeichnis.lies(&eintrag.artikel) else { return Eintragslage::Geaendert };
    match artikel.absaetze.iter().find(|a| a.id.as_ref() == Some(&eintrag.absatz)) {
        Some(a) if absatz::abdruck(&artikel, a) == eintrag.abdruck_neu => Eintragslage::Angenommen,
        Some(a) if !eintrag.vollzogen && a.text == eintrag.alt => Eintragslage::NichtGeschehen,
        _ => Eintragslage::Geaendert,
    }
}

// ---------- Annehmen ----------

/// Schreibt einen Vorschlag in den Artikel, wenn nichts dagegen spricht.
pub fn nimm_an(welt: &Welt, ordner: &Kiordner, akte: &Akte, vorschlag: u32, ja: &Ja) -> Ergebnis<Annahme> {
    if akte.wunsch.bereich != welt.bereich {
        return Err(abgewiesen("Der Bericht gehört zu einem anderen Arbeitsbereich."));
    }
    let bericht = akte.bericht.as_ref();
    let Some((bericht, v)) = bericht.and_then(|b| Some((b, b.vorschlaege.iter().find(|v| v.nr == vorschlag)?))) else {
        return Err(abgewiesen("Diesen Vorschlag gibt es in dem Bericht nicht."));
    };
    let Some(stelle) = &v.absatz else {
        return Err(abgewiesen("Der Absatz hat noch keine feste Kennung. Speichere den Artikel einmal im Editor."));
    };
    let roh = ja.text.unwrap_or(&v.neu);
    let geaendert = |jetzt: Option<String>, neu: &str| Ok(Annahme::Geaendert { jetzt, alt: v.alt.clone(), neu: neu.to_string() });

    // 1. Es muss noch genau die geprüfte Stelle sein. Das bestätigt niemand weg.
    let Some((artikel, alt)) = finde(welt, &v.artikel, stelle)? else { return geaendert(None, roh) };
    if alt.abdruck != v.abdruck {
        return geaendert(Some(alt.text), roh);
    }
    let alt = alt.text;

    // 2. Nur ein Prüfauftrag darf mit Geheimem im Blick eine offene Stelle
    // ändern. Alle anderen müssen sie aus Offenem neu schreiben lassen.
    let offen = v.offene_stelle || ist_offen(&artikel, stelle);
    if offen && akte.blick == Blick::Alles && akte.wunsch.art != Art::Widerspruch {
        return Ok(Annahme::Abgewiesen { grund: Abweisung::NurNeuSchreiben, verdacht: Vec::new() });
    }
    let neu = pruefe_neuen_text(&alt, roh)?;
    if neu == alt {
        return Err(abgewiesen("Der neue Text ist derselbe wie der alte."));
    }

    // Ältere Berichte können Zeichen enthalten, die `pruefe_neuen_text` heute
    // entfernt. Das macht aus dem Vorschlag keinen eigenen Text.
    let bearbeitet = neu != v.neu && pruefe_neuen_text(&alt, &v.neu).ok().as_ref() != Some(&neu);

    // 3. Nichts Geheimes an eine offene Stelle.
    let archiv = entscheidungen::alle(ordner, &welt.bereich)?;
    // Was in einem unlesbaren Eintrag steht, lässt sich mit eigenem Text nicht vergleichen.
    let ungeprueft = bearbeitet && !archiv.unlesbar.is_empty();
    let archiv = archiv.werte;
    let protokoll = eintraege(ordner, &welt.bereich)?.werte;
    if offen {
        let verdacht = verdaechtiges(welt, akte, v, &archiv, &alt, &neu)?;
        if !verdacht.is_empty() {
            return Ok(Annahme::Abgewiesen { grund: Abweisung::Verdacht, verdacht });
        }
        // Den unveränderten Vorschlag hat schon das Auswerten geprüft.
        if bearbeitet && geheimes_fehlt(welt, akte, &archiv)? {
            return Ok(Annahme::Abgewiesen { grund: Abweisung::GeheimesFehlt, verdacht: Vec::new() });
        }
    }

    // 4. Was die Spielleitung wissen und bestätigen muss.
    let geprueft = absatz::fassung(&artikel)?;
    let mut gruende = Vec::new();
    if offen && (v.sah_geheimes || ungeprueft || inzwischen_geheim(welt, akte, &archiv)? || nur_noch_geheim(welt, akte, v, &archiv, &protokoll, &alt, &neu)?) {
        gruende.push(Nachfrage::Geheimes);
    }
    if geprueft != v.fassung && !nur_eigene_annahmen(&protokoll, akte, &artikel.kopf.id, &v.fassung, &geprueft) {
        gruende.push(Nachfrage::ArtikelGeaendert);
    }
    let andere = bericht.funde.iter().filter(|f| Some(f.nr) == v.fund).flat_map(|f| &f.stellen).filter(|s| !(s.ort == Ort::Absatz && s.kennung == v.artikel && s.absatz == v.absatz));
    for s in andere {
        if !steht_noch(welt, akte.blick, s, &archiv)? {
            gruende.push(Nachfrage::FundstelleGeaendert);
            break;
        }
    }
    gruende.retain(|g| !ja.bestaetigt.contains(g));
    if !gruende.is_empty() {
        return Ok(Annahme::Nachfragen { gruende, alt, neu });
    }

    // 5. Endete die App bei einer früheren Annahme zu früh, gälte deren Eintrag
    // gleich auch als geschehen, wenn dasselbe noch einmal hineinkommt.
    for e in protokoll.iter().filter(|e| e.zurueckgenommen.is_none() && !e.vollzogen && e.artikel == artikel.kopf.id && e.absatz == *stelle) {
        if lage(welt.voll.verzeichnis, e) == Eintragslage::NichtGeschehen {
            let datei = protokolldatei(ordner, welt, &e.id);
            ablage::entferne(&datei).map_err(Fehler::datei(&datei))?;
        }
    }

    // 6. Erst das Protokoll, dann der Artikel.
    let id = Kennung::neu();
    let datei = protokolldatei(ordner, welt, &id);
    let mut eintrag = None;
    let ergebnis = ersetze_absatz(welt.voll.verzeichnis, &Stelle { artikel: &v.artikel, absatz: stelle, abdruck: &v.abdruck }, &neu, &mut |artikel, g| {
        if g.fassung_vor != geprueft {
            return Err(abgewiesen("Der Artikel hat sich gerade geändert. Versuche es noch einmal."));
        }
        let e = Eintrag {
            format: FORMAT,
            id: id.clone(),
            wann: Timestamp::now(),
            artikel: artikel.kopf.id.clone(),
            titel: artikel.kopf.titel.clone(),
            absatz: stelle.clone(),
            alt: alt.clone(),
            neu: neu.clone(),
            abdruck_neu: g.abdruck.clone(),
            fassung_vor: g.fassung_vor.clone(),
            fassung_nach: g.fassung_nach.clone(),
            akte: akte.id.clone(),
            vorschlag,
            profil_name: akte.profil_name.clone(),
            modell: bericht.modell.clone(),
            bearbeitet,
            neuigkeit: ja.neuigkeit,
            vollzogen: false,
            zurueckgenommen: None,
            weitere: Default::default(),
        };
        ordner.schreibe(&datei, &e)?;
        eintrag = Some(e);
        Ok(())
    });
    match (ergebnis, eintrag) {
        (Ok(Ersetzung::Erledigt(_)), Some(e)) => {
            // Klemmt es hier, sagt der Absatz selbst, dass es geschehen ist.
            let _ = ordner.schreibe(&datei, &Eintrag { vollzogen: true, ..e });
            Ok(Annahme::Angenommen { eintrag: id })
        }
        (ergebnis, eintrag) => {
            if eintrag.is_some() {
                // Bleibt er liegen, gilt er als nicht geschehen.
                let _ = ablage::entferne(&datei);
            }
            match ergebnis? {
                Ersetzung::Geaendert { jetzt } => geaendert(jetzt, &neu),
                Ersetzung::Erledigt(_) => unreachable!("geschrieben wird nur nach dem Protokoll"),
            }
        }
    }
}

fn protokolldatei(ordner: &Kiordner, welt: &Welt, id: &Kennung) -> PathBuf {
    ordner.protokoll(&welt.bereich).join(format!("{id}.json"))
}

/// Eine Stelle, wie sie jetzt in der Datei steht.
struct Jetzt {
    text: String,
    abdruck: String,
}

/// `None`, wenn es den Artikel oder den Absatz nicht mehr gibt.
fn finde(welt: &Welt, artikel: &Kennung, stelle: &AbsatzId) -> Ergebnis<Option<(Artikel, Jetzt)>> {
    let artikel = match material::lies(welt.voll, artikel) {
        Ok(Some(a)) => a,
        Ok(None) => return Ok(None),
        Err(Fehler::Datei { quelle, .. }) if quelle.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(f) => return Err(f),
    };
    let jetzt = artikel.absaetze.iter().find(|a| a.id.as_ref() == Some(stelle)).map(|a| Jetzt { text: a.text.clone(), abdruck: absatz::abdruck(&artikel, a) });
    Ok(jetzt.map(|j| (artikel, j)))
}

/// Ob alles, was sich am Artikel seit dem Auftrag geändert hat, aus Annahmen
/// desselben Berichts stammt: Von `von` führt dann eine lückenlose Kette nach `bis`.
fn nur_eigene_annahmen(protokoll: &[Eintrag], akte: &Akte, artikel: &Kennung, von: &str, bis: &str) -> bool {
    let eigene: Vec<&Eintrag> = protokoll.iter().filter(|e| e.akte == akte.id && e.artikel == *artikel).collect();
    let mut erreicht = HashSet::from([von]);
    while !erreicht.contains(bis) {
        let vorher = erreicht.len();
        for e in &eigene {
            if erreicht.contains(e.fassung_vor.as_str()) {
                erreicht.insert(&e.fassung_nach);
            }
        }
        if erreicht.len() == vorher {
            return false;
        }
    }
    true
}

/// Ob eine Fundstelle noch so dasteht, wie der Auftrag sie sah. Was sich
/// nicht lesen lässt, gilt als geändert.
fn steht_noch(welt: &Welt, blick: Blick, s: &Fundstelle, archiv: &[Entscheidung]) -> Ergebnis<bool> {
    let gleich = match s.ort {
        Ort::Entscheidung => return Ok(archiv.iter().any(|e| e.id == s.kennung && e.status == Status::Gilt && abdruck_entscheidung(e) == s.abdruck)),
        Ort::Angaben => {
            let wiki = if blick == Blick::Alles { welt.voll } else { welt.offen };
            wiki.ki_angaben(s.kennung.als_str(), welt.einst).map(|a| abdruck_angaben(&a) == s.abdruck)
        }
        // Ein Absatz ohne Kennung kann inzwischen eine haben.
        Ort::Absatz => welt.voll.verzeichnis.lies(&s.kennung).map(|a| a.absaetze.iter().any(|x| (s.absatz.is_none() || x.id == s.absatz) && absatz::abdruck(&a, x) == s.abdruck)),
    };
    match gleich {
        Err(Fehler::Gesperrt) => Err(Fehler::Gesperrt),
        gleich => Ok(gleich.unwrap_or(false)),
    }
}

// ---------- Geheimes ----------

/// Eine Entscheidung, die mitging und sich nicht mehr lesen lässt. Gelöscht
/// wird nie eine. Ob sie geheim ist, weiß dann niemand, also gilt sie als geheim.
fn entscheidung_fehlt(akte: &Akte, archiv: &[Entscheidung]) -> bool {
    akte.entscheidungen.iter().any(|k| !archiv.iter().any(|e| e.id == *k))
}

/// Ob eine Entscheidung, die mitging, heute etwas anderes sagt. Den früheren
/// Wortlaut kennt dann niemand mehr. Ohne Abdruck zählt der Zeitpunkt.
fn entscheidung_umgeschrieben(akte: &Akte, archiv: &[Entscheidung]) -> bool {
    let anders = |e: &Entscheidung| akte.entscheidungsabdruecke.get(&e.id).map_or(e.geaendert > akte.begonnen, |a| *a != abdruck_entscheidung(e));
    // Für eine offene Stelle ging nur Öffentliches mit.
    akte.blick == Blick::Alles && archiv.iter().any(|e| akte.entscheidungen.contains(&e.id) && anders(e))
}

/// Ob etwas Geheimes, womit sich eigener Text vergleichen ließe, heute fehlt.
/// Bekam der Auftrag nur Offenes, sagt die Akte nicht, ob ein Artikel auch
/// Geheimes hatte. Dann zählt jeder.
fn geheimes_fehlt(welt: &Welt, akte: &Akte, archiv: &[Entscheidung]) -> Ergebnis<bool> {
    if entscheidung_fehlt(akte, archiv) || entscheidung_umgeschrieben(akte, archiv) {
        return Ok(true);
    }
    for a in akte.artikel.iter().filter(|a| a.geheim || akte.blick == Blick::NurOffenes) {
        if material::lies(welt.voll, &a.kennung)?.is_none() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Ob etwas, das der Auftrag kannte, seitdem geheim geworden ist.
fn inzwischen_geheim(welt: &Welt, akte: &Akte, archiv: &[Entscheidung]) -> Ergebnis<bool> {
    if entscheidung_fehlt(akte, archiv) || archiv.iter().any(|e| e.sicht != Sicht::Alle && akte.entscheidungen.contains(&e.id)) {
        return Ok(true);
    }
    for a in &akte.artikel {
        // Bekam der Auftrag nur Offenes, war Geheimes im unveränderten Artikel
        // schon damals geheim, und er kannte es nicht.
        if material::sammle(welt, &a.kennung, Blick::Alles, None)?.is_some_and(|g| g.geheim && (akte.blick == Blick::Alles || g.fassung != a.fassung)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Ob ein Wort aus dem neuen Text heute in der ganzen Welt nur noch in
/// Geheimem steht: Ein offener Satz kann seit dem Auftrag in einen geheimen
/// Artikel oder eine geheime Entscheidung gewandert sein, die nicht mitgingen. Nachgesehen wird nur, wenn sich
/// ein mitgeschickter Artikel anders als durch eigene Annahmen geändert hat
/// oder fehlt, denn dafür liest die App alle Artikel. Gibt es in der Welt eine
/// beschädigte oder doppelte Datei, fragt die App immer: Was darin geheim ist,
/// kommt in keinem Vergleich vor.
fn nur_noch_geheim(welt: &Welt, akte: &Akte, v: &Vorschlag, archiv: &[Entscheidung], protokoll: &[Eintrag], alt: &str, neu: &str) -> Ergebnis<bool> {
    if Ungesehen::in_der(welt).gibt_es() {
        return Ok(true);
    }
    let mut geaendert = false;
    for a in &akte.artikel {
        let jetzt = material::lies(welt.voll, &a.kennung)?.map(|x| absatz::fassung(&x)).transpose()?;
        geaendert |= jetzt.is_none_or(|jetzt| jetzt != a.fassung && !nur_eigene_annahmen(protokoll, akte, &a.kennung, &a.fassung, &jetzt));
    }
    if !geaendert {
        return Ok(false);
    }
    let (wissen, vollstaendig) = worte_der_welt(welt, archiv)?;
    if !vollstaendig {
        // Lässt sich etwas nicht lesen, fragt die App lieber nach.
        return Ok(true);
    }
    Ok(wissen.pruefe(alt, neu, true).iter().any(|x| x.grund == Verdachtsgrund::NurImGeheimen && !v.zufall.iter().any(|z| nennt(z, &x.wort))))
}

/// Was im endgültigen Text Geheimes verraten könnte. Geprüft wird an der Welt
/// von jetzt, auch Wort für Wort, wenn der Auftrag nichts Geheimes sah: Es kann
/// inzwischen geheim sein. Nur worauf Claude nachweislich von selbst kam, zählt
/// nicht. Dazu zählt, was schon beim Auftrag verdächtig war: Der geheime Absatz
/// kann seitdem geändert, sein Artikel gelöscht sein. Eigener Text wird auch mit
/// demselben Umkreis verglichen wie ein Wunschtext, also mit geheimen Verwandten
/// und Entscheidungen, die nicht mitgingen.
fn verdaechtiges(welt: &Welt, akte: &Akte, v: &Vorschlag, archiv: &[Entscheidung], alt: &str, neu: &str) -> Ergebnis<Vec<Verdacht>> {
    let artikel: Vec<Kennung> = akte.artikel.iter().map(|a| a.kennung.clone()).collect();
    let dabei: Vec<Entscheidung> = archiv.iter().filter(|e| akte.entscheidungen.contains(&e.id)).cloned().collect();
    let mut wissen = Geheimwissen::von(welt, &artikel, &dabei)?;
    v.verdacht.iter().filter(|x| x.grund == Verdachtsgrund::NurImGeheimen).for_each(|x| wissen.merke_geheimes(&x.wort));
    let mut aus = wissen.pruefe(alt, neu, true);
    aus.retain(|x| x.grund != Verdachtsgrund::NurImGeheimen || !v.zufall.iter().any(|z| nennt(z, &x.wort)));
    if neu != v.neu {
        let ziele: Vec<&Kennung> = std::iter::once(&v.artikel).chain(akte.wunsch.artikel.as_ref().filter(|k| **k != v.artikel)).collect();
        let umkreis = wissen_im_umkreis(welt, &ziele, akte.wunsch.dazu.iter().chain(&artikel).cloned(), archiv)?;
        // Was schon im Vorschlag stand, schrieb Claude, ohne sie zu kennen.
        let bekannt = format!("{alt}\n\n{}", v.neu);
        aus.extend(umkreis.pruefe(&bekannt, neu, true).into_iter().filter(|x| x.grund == Verdachtsgrund::NurImGeheimen));
    }

    let namen: Vec<&Verdacht> = v.verdacht.iter().filter(|x| x.grund == Verdachtsgrund::GeheimerArtikel && nennt(neu, &x.wort) && !nennt(alt, &x.wort)).collect();
    if !namen.is_empty() {
        let mut offene = Vec::new();
        for k in &artikel {
            if let Some(g) = material::sammle(welt, k, Blick::NurOffenes, None)? {
                offene.push(g.titel);
                offene.extend(g.angaben);
                offene.extend(g.absaetze.into_iter().map(|a| a.text));
            }
        }
        aus.extend(namen.into_iter().filter(|x| !offene.iter().any(|t| nennt(t, &x.wort))).cloned());
    }
    // Der Verdacht nennt den Titel und nicht das Ziel. Es genügt, dass eines
    // der Ziele von damals noch dasteht und kein offener Artikel ist.
    let damalige = neue_ziele(alt, &v.neu);
    if neue_ziele(alt, neu).iter().any(|z| damalige.contains(z) && z.strip_prefix("artikel:").is_some_and(|k| welt.offen.verzeichnis.finde_str(k).is_none())) {
        aus.extend(v.verdacht.iter().filter(|x| x.grund == Verdachtsgrund::Verweis).cloned());
    }
    let mut gesehen = HashSet::new();
    aus.retain(|x| gesehen.insert(x.wort.clone()));
    Ok(aus)
}

// ---------- Zurücknehmen ----------

/// Was die alte Fassung heute Geheimes nennt. Verglichen wird mit den Artikeln
/// und Entscheidungen des Berichts und mit demselben Umkreis wie bei eigenem
/// Text ([`verdaechtiges`]), dazu Wort für Wort mit der ganzen Welt: Seit der
/// Annahme kann ein Wort in einen geheimen Artikel gewandert sein, der mit dem
/// Bericht nichts zu tun hat. Lässt sich der Bericht nicht mehr lesen, zählt nur
/// der Umkreis des geänderten Artikels. Dazu, ob sich etwas nicht vergleichen ließ.
fn heute_geheimes(welt: &Welt, ordner: &Kiordner, e: &Eintrag) -> Ergebnis<(Vec<Verdacht>, bool)> {
    let datei = ordner.auftraege(&welt.bereich).join(format!("{}.json", e.akte));
    let akte = match lies::<Akte>(&datei) {
        Ok(a) => Some(a),
        Err(Fehler::Gesperrt) => return Err(Fehler::Gesperrt),
        Err(_) => None,
    };
    let mut artikel = vec![e.artikel.clone()];
    artikel.extend(akte.iter().flat_map(|a| &a.artikel).map(|a| a.kennung.clone()).filter(|k| *k != e.artikel));
    let archiv = entscheidungen::alle(ordner, &welt.bereich)?;
    let unvollstaendig = !archiv.unlesbar.is_empty() || akte.is_none() && datei.exists();
    let archiv = archiv.werte;
    let dabei: Vec<Entscheidung> = archiv.iter().filter(|x| akte.as_ref().is_some_and(|a| a.entscheidungen.contains(&x.id))).cloned().collect();
    let mut aus = Geheimwissen::von(welt, &artikel, &dabei)?.pruefe(&e.neu, &e.alt, true);
    let wunsch = akte.as_ref().map(|a| &a.wunsch);
    let ziele: Vec<&Kennung> = std::iter::once(&e.artikel).chain(wunsch.and_then(|w| w.artikel.as_ref()).filter(|k| **k != e.artikel)).collect();
    let umkreis = wissen_im_umkreis(welt, &ziele, wunsch.into_iter().flat_map(|w| &w.dazu).chain(&artikel).cloned(), &archiv)?;
    let (ueberall, vollstaendig) = worte_der_welt(welt, &archiv)?;
    for x in umkreis.pruefe(&e.neu, &e.alt, true).into_iter().chain(ueberall.pruefe(&e.neu, &e.alt, true)) {
        if !aus.iter().any(|a| a.wort == x.wort) {
            aus.push(x);
        }
    }
    Ok((aus, unvollstaendig || !vollstaendig))
}

/// Liest schon einmal, was [`nimm_zurueck`] zum Vergleichen braucht
/// ([`Weltworte`]). Ändert nichts und braucht keine Sperre: Hat sich danach
/// etwas geändert, liest `nimm_zurueck` selbst noch einmal.
///
/// [`Weltworte`]: super::plan::Weltworte
pub fn bereite_zuruecknehmen_vor(welt: &Welt, eintrag: &Eintrag) -> Ergebnis<()> {
    if finde(welt, &eintrag.artikel, &eintrag.absatz)?.is_some_and(|(artikel, jetzt)| jetzt.abdruck == eintrag.abdruck_neu && ist_offen(&artikel, &eintrag.absatz)) {
        worte_der_welt(welt, &[])?;
    }
    Ok(())
}

/// Stellt die alte Fassung wieder her, wenn die Stelle seitdem unverändert ist.
pub fn nimm_zurueck(welt: &Welt, ordner: &Kiordner, eintrag: &Kennung, bestaetigt: bool) -> Ergebnis<Ruecknahme> {
    let datei = protokolldatei(ordner, welt, eintrag);
    if !datei.is_file() {
        return Err(abgewiesen("Diese Änderung steht nicht mehr im Verlauf."));
    }
    let e: Eintrag = lies(&datei)?;
    // Sonst nähme ein alter Eintrag eine spätere, gleiche Annahme mit zurück.
    if e.zurueckgenommen.is_some() {
        return Err(abgewiesen("Diese Änderung ist schon zurückgenommen."));
    }
    let vermerkt = || Eintrag { zurueckgenommen: Some(Timestamp::now()), ..e.clone() };
    let geaendert = |jetzt| Ok(Ruecknahme::Geaendert { jetzt, alt: e.alt.clone(), neu: e.neu.clone() });
    let Some((artikel, jetzt)) = finde(welt, &e.artikel, &e.absatz)? else { return geaendert(None) };
    if jetzt.abdruck != e.abdruck_neu {
        if jetzt.text != e.alt {
            return geaendert(Some(jetzt.text));
        }
        ordner.schreibe(&datei, &vermerkt())?;
        return Ok(Ruecknahme::Zurueckgenommen);
    }
    if !bestaetigt && ist_offen(&artikel, &e.absatz) {
        let (verdacht, unvollstaendig) = heute_geheimes(welt, ordner, &e)?;
        if !verdacht.is_empty() || unvollstaendig {
            return Ok(Ruecknahme::Nachfragen { verdacht, unvollstaendig, alt: e.alt.clone(), neu: e.neu.clone() });
        }
    }
    match ersetze_absatz(welt.voll.verzeichnis, &Stelle { artikel: &e.artikel, absatz: &e.absatz, abdruck: &e.abdruck_neu }, &e.alt, &mut |_, _| Ok(()))? {
        Ersetzung::Geaendert { jetzt } => geaendert(jetzt),
        Ersetzung::Erledigt(_) => {
            // Der Artikel ist schon wieder der alte. Fehlt nur der Vermerk,
            // holt ihn ein zweites „Zurücknehmen“ nach.
            let _ = ordner.schreibe(&datei, &vermerkt());
            Ok(Ruecknahme::Zurueckgenommen)
        }
    }
}

/// Das ganze Protokoll eines Arbeitsbereichs, ohne feste Reihenfolge.
pub fn eintraege(ordner: &Kiordner, bereich: &Kennung) -> Ergebnis<Alle<Eintrag>> {
    lies_alle(&ordner.protokoll(bereich))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artikel::{Absatz, Artikel};
    use crate::datenordner::Datenordner;
    use serde_json::json;

    fn eintrag(artikel: &Artikel, abdruck_neu: &str) -> Eintrag {
        serde_json::from_value(json!({
            "format": 1, "id": "eintrag000001", "wann": "2026-12-23T12:00:00Z", "artikel": artikel.kopf.id, "titel": "Ebrunn", "absatz": artikel.absaetze[0].id,
            "alt": "Drei Tore.", "neu": "Vier Tore.", "abdruck_neu": abdruck_neu, "fassung_vor": "a", "fassung_nach": "b", "akte": "aktea00000001", "vorschlag": 1,
            "profil_name": "Wiki-Lektor", "modell": "claude-sonnet-5-6", "bearbeitet": false, "neuigkeit": false, "vollzogen": false, "zurueckgenommen": null, "von_morgen": 7
        }))
        .unwrap()
    }

    #[test]
    fn die_stelle_entscheidet_ueber_die_lage() {
        let tmp = tempfile::tempdir().unwrap();
        let mut a = Artikel::neu("Ebrunn", "welt");
        a.absaetze = vec![Absatz::neu("Vier Tore.")];
        let mut e = eintrag(&a, &absatz::abdruck(&a, &a.absaetze[0]));
        let datei = tmp.path().join("ebrunn.md");
        let mut jetzt = |text: &str, e: &Eintrag| {
            a.absaetze[0].text = text.into();
            a.speichere_datei(&datei).unwrap();
            let mut v = Verzeichnis::neu(tmp.path());
            v.aktualisiere().unwrap();
            lage(&v, e)
        };
        assert_eq!(jetzt("Vier Tore.", &e), Eintragslage::Angenommen);
        assert_eq!(jetzt("Drei Tore.", &e), Eintragslage::NichtGeschehen);
        assert_eq!(jetzt("Fünf Tore.", &e), Eintragslage::Geaendert);
        // Wer nach der Annahme selbst zurückschreibt, hat sie nicht ungeschehen gemacht.
        e.vollzogen = true;
        assert_eq!(jetzt("Drei Tore.", &e), Eintragslage::Geaendert);
        e.artikel = Kennung::parse("verschwunden1").unwrap();
        assert_eq!(jetzt("Vier Tore.", &e), Eintragslage::Geaendert);
    }

    #[test]
    fn protokoll_hebt_unbekanntes_auf() {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&Datenordner::neu(tmp.path())).unwrap();
        let bereich = Kennung::parse("bereich000001").unwrap();
        assert!(eintraege(&ordner, &bereich).unwrap().werte.is_empty());
        let mut a = Artikel::neu("Ebrunn", "welt");
        a.absaetze = vec![Absatz::neu("Drei Tore.")];
        let e = eintrag(&a, "x");
        ordner.schreibe(&ordner.protokoll(&bereich).join("eintrag000001.json"), &e).unwrap();
        let alle = eintraege(&ordner, &bereich).unwrap();
        assert_eq!((&alle.werte[..], alle.werte[0].weitere["von_morgen"].as_u64()), (&[e][..], Some(7)));
    }

    /// Diese Namen stehen auch in `kern.ts`.
    #[test]
    fn antworten_heissen_wie_in_der_oberflaeche() {
        assert_eq!(json!(Annahme::Angenommen { eintrag: Kennung::parse("eintrag000001").unwrap() }), json!({ "art": "angenommen", "eintrag": "eintrag000001" }));
        assert_eq!(
            json!(Annahme::Nachfragen { gruende: vec![Nachfrage::Geheimes, Nachfrage::ArtikelGeaendert, Nachfrage::FundstelleGeaendert], alt: "a".into(), neu: "n".into() }),
            json!({ "art": "nachfragen", "gruende": ["geheimes", "artikel_geaendert", "fundstelle_geaendert"], "alt": "a", "neu": "n" })
        );
        assert_eq!(json!(Annahme::Abgewiesen { grund: Abweisung::NurNeuSchreiben, verdacht: vec![] }), json!({ "art": "abgewiesen", "grund": "nur_neu_schreiben", "verdacht": [] }));
        assert_eq!(json!(Abweisung::GeheimesFehlt), "geheimes_fehlt");
        assert_eq!(json!(Ruecknahme::Zurueckgenommen), json!({ "art": "zurueckgenommen" }));
        assert_eq!(json!(Ruecknahme::Nachfragen { verdacht: vec![], unvollstaendig: true, alt: "a".into(), neu: "n".into() }), json!({ "art": "nachfragen", "verdacht": [], "unvollstaendig": true, "alt": "a", "neu": "n" }));
        assert_eq!(json!(Ruecknahme::Geaendert { jetzt: None, alt: "a".into(), neu: "n".into() }), json!({ "art": "geaendert", "jetzt": null, "alt": "a", "neu": "n" }));
        assert_eq!(json!(Eintragslage::NichtGeschehen), "nicht_geschehen");
    }

    // ---------- Annehmen und Zurücknehmen in einer erfundenen Welt ----------

    use std::collections::BTreeMap;
    use std::path::Path;
    use std::sync::atomic::AtomicBool;
    use std::time::Duration;

    use super::super::akte::{Aktenstand, Bescheid, Punkt, Punktart, Wunsch};
    use super::super::auswertung::tests::{antwort, befund, befunde};
    use super::super::kosten::Kostenbuch;
    use super::super::plan::tests::{entscheidung, id, k, wunsch};
    use super::super::plan::{Grenzen, Plan, stelle_zusammen};
    use super::super::preise::DOLLAR;
    use super::super::probe::Nachgestellt;
    use super::super::{Anbieter, Antwort, Auftrag, Kifehler, lauf, profile};
    use crate::aufbau::Aufbau;
    use crate::krypto;
    use crate::sicht::Betrachter;
    use crate::wiki::tests::{artikel, welt};
    use crate::wiki::verlinkung::Verlinkung;
    use crate::wiki::{Wiki, Wikieinstellungen};

    const JA: Ja = Ja { text: None, bestaetigt: &[], neuigkeit: false };
    const ALLES: Ja = Ja { bestaetigt: &[Nachfrage::Geheimes, Nachfrage::ArtikelGeaendert, Nachfrage::FundstelleGeaendert], ..JA };
    const KOPF: &str = "absaetze:\n  st0003:\n    sicht: spielleiter\n  st0004:\n    sicht:\n      spieler: [konto0001]\n";
    const STADT: &str = "<!--^st0001-->\nDie Stadtmauer hat drei Tore.\n\n<!--^st0002-->\nIm Hafen liegen Schiffe.\n\n<!--^st0003-->\nIm Jahr 1251 grub man einen Tunnel zum Kelchhaus.\n\n<!--^st0004-->\nNur Anna kennt den Keller.\n\n<!--^st0005-->\nHier trifft man [Leute](artikel:bund00001).";
    const MARKT: &str = "<!--^ma0001-->\nDer Markt öffnet um sechs.\n\n<!--^ma0002-->\nEr hat vierzig Stände.\n\n<!--^ma0003-->\nAm Abend wird gefegt.";

    /// Artikel und KI-Verwaltung auf der Platte. Jeder Aufruf von [`Probeort::mit`]
    /// liest beides neu, wie nach einem Neustart.
    struct Probeort {
        artikel: tempfile::TempDir,
        aufbau: Aufbau,
        ordner: Kiordner,
        _daten: tempfile::TempDir,
    }

    impl Probeort {
        fn neu() -> Self {
            let (ort, _, aufbau) = welt();
            let geheim = |a: String| a.replace("sicht: alle", "sicht: spielleiter");
            for (name, inhalt) in [
                ("Stadt.md", artikel("stadt0001", "Ebrunn", "welt", "Orte", KOPF, STADT)),
                ("Markt.md", artikel("markt0001", "Markt", "welt", "Orte", "herkunft:\n  notiz: intern\n", MARKT)),
                ("Fest.md", artikel("fest00001", "Lichterfest", "welt", "Orte", "", "<!--^fe0001-->\nAm Festtag öffnet der Markt um neun.")),
                ("Bund.md", geheim(artikel("bund00001", "Stiller Bund", "welt", "Orte", "", "<!--^bu0001-->\nSein Zeichen ist der Silberkelch."))),
            ] {
                std::fs::write(ort.path().join(name), inhalt).unwrap();
            }
            let daten = tempfile::tempdir().unwrap();
            let ordner = Kiordner::neu(&Datenordner::neu(daten.path())).unwrap();
            Self { artikel: ort, aufbau, ordner, _daten: daten }
        }

        fn mit<T>(&self, tu: impl FnOnce(&Welt) -> T) -> T {
            let mut v = Verzeichnis::neu(self.artikel.path());
            v.aktualisiere().unwrap();
            let sicht = v.fuer(&Betrachter::Zuschauer);
            let (einst, verlinkung) = (Wikieinstellungen::default(), Verlinkung::default());
            let (voll, offen) = (Wiki::neu(&v, &self.aufbau, self.artikel.path()), Wiki::neu(&sicht, &self.aufbau, self.artikel.path()));
            tu(&Welt { bereich: k("bereich000001"), voll: &voll, offen: &offen, einst: &einst, verlinkung: &verlinkung, gemerkt: None })
        }

        fn plane(&self, wunsch: &Wunsch, archiv: &[Entscheidung]) -> Plan {
            let profil = profile::finde(None, "wiki-lektor").unwrap();
            self.mit(|w| stelle_zusammen(w, wunsch, &profil, archiv, Vec::new(), &Grenzen { auftrag: DOLLAR, frei: 10 * DOLLAR }).unwrap())
        }

        fn frage(&self, plan: Plan, anbieter: &dyn Anbieter) -> Akte {
            let (tmp, nein) = (tempfile::tempdir().unwrap(), AtomicBool::new(false));
            lauf::frage(anbieter, &Kostenbuch::neu(tmp.path()), plan, &super::super::ablauf::Rahmen { zweck: "x", zugesagt: None, deckel: None, geduldig: true, abbruch: &nein, warte: &|_: Duration| {} })
        }

        fn akte(&self, wunsch: &Wunsch, archiv: &[Entscheidung], antwort: Antwort) -> Akte {
            let akte = self.frage(self.plane(wunsch, archiv), &Nachgestellt::mit_antworten(vec![antwort]));
            assert_eq!(akte.stand, Aktenstand::Fertig, "{:?}", akte.meldung);
            self.ordner.schreibe(&self.ordner.auftraege(&k("bereich000001")).join(format!("{}.json", akte.id)), &akte).unwrap();
            akte
        }

        /// Ein Bericht über den Markt, der nichts Geheimes sah: Vorschlag 1 mit
        /// einem Fund, 2 und 3 ohne.
        fn marktakte(&self) -> Akte {
            let akte = self.akte(&nur("markt0001", &["fest00001"]), &[], marktantwort());
            assert_eq!(akte.bericht.as_ref().unwrap().vorschlaege.iter().map(|v| (v.fund, v.sah_geheimes, v.offene_stelle)).collect::<Vec<_>>(), [(Some(1), false, true), (None, false, true), (None, false, true)]);
            akte
        }

        /// Ein Bericht über die Stadt, der ihre Geheimnisse kannte.
        fn stadtakte(&self, vorschlaege: &[(i64, &str, &str)]) -> Akte {
            self.stadtakte_mit(&nur("stadt0001", &["bund00001"]), &[], vorschlaege)
        }

        fn stadtakte_mit(&self, wunsch: &Wunsch, archiv: &[Entscheidung], vorschlaege: &[(i64, &str, &str)]) -> Akte {
            let roh: Vec<_> = vorschlaege.iter().map(|(nr, alt, neu)| ersetze("stadt0001", *nr, alt, neu, 0)).collect();
            let akte = self.akte(wunsch, archiv, antwort(&befunde(&[], &roh)));
            let b = akte.bericht.as_ref().unwrap();
            assert_eq!((b.vorschlaege.len(), b.vorschlaege.iter().all(|v| v.sah_geheimes)), (vorschlaege.len(), true));
            akte
        }

        fn nimm_an(&self, akte: &Akte, nr: u32, ja: &Ja) -> Annahme {
            self.mit(|w| nimm_an(w, &self.ordner, akte, nr, ja)).unwrap()
        }

        /// Nimmt an und liefert den Eintrag.
        fn angenommen(&self, akte: &Akte, nr: u32, ja: &Ja) -> Eintrag {
            let Annahme::Angenommen { eintrag } = self.nimm_an(akte, nr, ja) else { panic!("{:?}", self.nimm_an(akte, nr, ja)) };
            self.eintrag(&eintrag)
        }

        fn nimm_zurueck(&self, e: &Eintrag, bestaetigt: bool) -> Ruecknahme {
            self.mit(|w| nimm_zurueck(w, &self.ordner, &e.id, bestaetigt)).unwrap()
        }

        fn protokoll(&self) -> Vec<Eintrag> {
            eintraege(&self.ordner, &k("bereich000001")).unwrap().werte
        }

        fn eintrag(&self, id: &Kennung) -> Eintrag {
            self.protokoll().into_iter().find(|e| e.id == *id).unwrap()
        }

        fn archiviere(&self, e: &Entscheidung) {
            self.ordner.schreibe(&self.ordner.entscheidungen(&k("bereich000001")).join(format!("{}.json", e.id)), e).unwrap();
        }

        fn lege_eintrag(&self, e: &Eintrag) {
            self.ordner.schreibe(&self.ordner.protokoll(&k("bereich000001")).join(format!("{}.json", e.id)), e).unwrap();
        }

        fn lage(&self, e: &Eintrag) -> Eintragslage {
            self.mit(|w| lage(w.voll.verzeichnis, e))
        }

        fn datei(&self, name: &str) -> PathBuf {
            self.artikel.path().join(name)
        }

        /// Ändert den Text einer Datei wie von Hand.
        fn aendere(&self, name: &str, von: &str, nach: &str) {
            let text = std::fs::read_to_string(self.datei(name)).unwrap();
            assert!(text.contains(von), "{von}");
            std::fs::write(self.datei(name), text.replace(von, nach)).unwrap();
        }

        fn absatz(&self, name: &str, nr: usize) -> String {
            Artikel::lies_datei(&self.datei(name)).unwrap().absaetze[nr - 1].text.clone()
        }

        /// Jede Datei des Artikelordners, Byte für Byte.
        fn alles(&self) -> BTreeMap<PathBuf, Vec<u8>> {
            fn sammle(ordner: &Path, aus: &mut BTreeMap<PathBuf, Vec<u8>>) {
                for e in std::fs::read_dir(ordner).unwrap().flatten() {
                    if e.path().is_dir() { sammle(&e.path(), aus) } else { drop(aus.insert(e.path(), std::fs::read(e.path()).unwrap())) }
                }
            }
            let mut aus = BTreeMap::new();
            sammle(self.artikel.path(), &mut aus);
            aus
        }
    }

    /// Ein Prüfauftrag mit genau diesen Artikeln.
    fn nur(artikel: &str, dazu: &[&str]) -> Wunsch {
        Wunsch { dazu: dazu.iter().map(|a| k(a)).collect(), verwandte: Some(0), ..wunsch(Art::Widerspruch, Some(artikel)) }
    }

    fn ersetze(artikel: &str, absatz: i64, ersetze: &str, durch: &str, befund: i64) -> serde_json::Value {
        json!({ "grund": "Weil.", "ersetze": ersetze, "durch": durch, "artikel": artikel, "absatz": absatz, "befund": befund })
    }

    fn marktantwort() -> Antwort {
        let fund = befund("widerspruch", &[("markt0001", 1, "Der Markt öffnet um sechs."), ("fest00001", 1, "Am Festtag öffnet der Markt um neun.")]);
        antwort(&befunde(&[fund], &[ersetze("markt0001", 1, "sechs", "neun", 1), ersetze("markt0001", 2, "vierzig", "fünfzig", 0), ersetze("markt0001", 3, "gefegt", "gekehrt", 0)]))
    }

    fn worte(a: &Annahme) -> Vec<&str> {
        match a {
            Annahme::Abgewiesen { grund: Abweisung::Verdacht, verdacht } => verdacht.iter().map(|v| v.wort.as_str()).collect(),
            andere => panic!("{andere:?}"),
        }
    }

    fn gruende(a: Annahme) -> Vec<Nachfrage> {
        if let Annahme::Nachfragen { gruende, .. } = a { gruende } else { panic!("{a:?}") }
    }

    /// Stürzt ab, während die Antwort unterwegs ist.
    struct Absturz;

    impl Anbieter for Absturz {
        fn modelle(&self) -> Result<Vec<String>, Kifehler> {
            Ok(Vec::new())
        }
        fn zaehle(&self, _: &Auftrag) -> Result<u64, Kifehler> {
            Ok(100)
        }
        fn sende(&self, _: &Auftrag, _: &AtomicBool) -> Result<Antwort, Kifehler> {
            panic!("Probe")
        }
    }

    // K5

    #[test]
    fn artikel_bleiben_gleich_bei_erfolg_abbruch_absturz_und_ohne_internet() {
        let ort = Probeort::neu();
        let vorher = ort.alles();
        let wunsch = nur("markt0001", &["fest00001"]);
        for (anbieter, stand) in [
            (Nachgestellt::mit_antworten(vec![marktantwort()]), Aktenstand::Fertig),
            (Nachgestellt::mit_fehlern(vec![Kifehler::Abgebrochen { unterwegs: true }]), Aktenstand::Abgebrochen),
            (Nachgestellt::mit_fehlern(vec![Kifehler::KeinInternet]), Aktenstand::Gescheitert),
            (Nachgestellt::mit_fehlern(vec![Kifehler::Abgerissen]), Aktenstand::Gescheitert),
        ] {
            assert_eq!(ort.frage(ort.plane(&wunsch, &[]), &anbieter).stand, stand);
            assert_eq!(ort.alles(), vorher, "{stand:?}");
        }
        let plan = ort.plane(&wunsch, &[]);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ort.frage(plan, &Absturz))).is_err());
        assert_eq!(ort.alles(), vorher);

        // Auch eine Nachfrage, eine Abweisung und ein Fehler schreiben nichts.
        let akte = ort.stadtakte(&[(1, "drei", "fünf"), (2, "Schiffe", "Schiffe vom Stillen Bund")]);
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)), [Nachfrage::Geheimes]);
        assert_eq!(worte(&ort.nimm_an(&akte, 2, &ALLES)), ["Stillen Bund"]);
        for (nr, text) in [(1, "Eins.\n\nZwei."), (1, " "), (1, "Die Stadtmauer hat drei Tore."), (9, "x")] {
            assert!(ort.mit(|w| nimm_an(w, &ort.ordner, &akte, nr, &Ja { text: Some(text), ..ALLES })).is_err(), "{text:?}");
        }
        assert!(ort.mit(|w| nimm_an(&Welt { bereich: k("fremd00001"), ..*w }, &ort.ordner, &akte, 1, &ALLES)).is_err());
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
    }

    #[test]
    fn ablehnen_aendert_keinen_artikel() {
        let ort = Probeort::neu();
        let (akte, vorher) = (ort.marktakte(), ort.alles());
        for (was, bescheid) in [(Punktart::Fund, Bescheid::FalschVerstanden), (Punktart::Vorschlag, Bescheid::AendereSelbst), (Punktart::Vorschlag, Bescheid::NichtWichtig), (Punktart::Fund, Bescheid::Zurueckgestellt)] {
            let punkt = Punkt { akte: akte.id.clone(), was, nr: 1, weitere: Default::default() };
            entscheidungen::setze_bescheid(&ort.ordner, &k("bereich000001"), &punkt, bescheid, None).unwrap();
        }
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
    }

    // K6

    #[test]
    fn zuruecknehmen_nach_neustart() {
        let ort = Probeort::neu();
        let akte = ort.marktakte();
        let vorher = Artikel::lies_datei(&ort.datei("Markt.md")).unwrap();
        let e = ort.angenommen(&akte, 1, &Ja { neuigkeit: true, ..JA });
        assert_eq!((e.alt.as_str(), e.neu.as_str()), ("Der Markt öffnet um sechs.", "Der Markt öffnet um neun."));
        assert_eq!((e.titel.as_str(), &e.akte, e.vorschlag, e.modell.as_str(), e.profil_name.as_str()), ("Markt", &akte.id, 1, "claude-sonnet-5-6", akte.profil_name.as_str()));
        assert_eq!((e.vollzogen, e.neuigkeit, e.bearbeitet, e.zurueckgenommen), (true, true, false, None));
        assert_eq!((ort.absatz("Markt.md", 1), ort.lage(&e)), (e.neu.clone(), Eintragslage::Angenommen));

        assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen);
        let nachher = Artikel::lies_datei(&ort.datei("Markt.md")).unwrap();
        assert_eq!(nachher.absaetze, vorher.absaetze);
        assert_eq!(absatz::fassung(&nachher).unwrap(), absatz::fassung(&vorher).unwrap(), "auch sonst ist alles wie zuvor");
        assert!(ort.eintrag(&e.id).zurueckgenommen.is_some());

        // Dieselbe Annahme noch einmal: Der alte Eintrag fasst sie nicht mehr an.
        let zweiter = ort.angenommen(&akte, 1, &JA);
        assert!(ort.mit(|w| nimm_zurueck(w, &ort.ordner, &e.id, true)).is_err());
        assert_eq!((ort.absatz("Markt.md", 1), ort.lage(&zweiter)), (e.neu, Eintragslage::Angenommen));
        assert!(ort.mit(|w| nimm_zurueck(w, &ort.ordner, &k("gibtsnicht01"), true)).is_err());
    }

    #[test]
    fn von_hand_geaendert_zeigt_beide_und_schreibt_nichts() {
        let ort = Probeort::neu();
        let akte = ort.marktakte();
        let e = ort.angenommen(&akte, 1, &JA);
        ort.aendere("Markt.md", "um neun", "um zehn");
        let vorher = ort.alles();
        for bestaetigt in [false, true] {
            assert_eq!(ort.nimm_zurueck(&e, bestaetigt), Ruecknahme::Geaendert { jetzt: Some("Der Markt öffnet um zehn.".into()), alt: e.alt.clone(), neu: e.neu.clone() });
        }
        std::fs::remove_file(ort.datei("Markt.md")).unwrap();
        assert_eq!(ort.nimm_zurueck(&e, true), Ruecknahme::Geaendert { jetzt: None, alt: e.alt.clone(), neu: e.neu.clone() });
        std::fs::write(ort.datei("Markt.md"), &vorher[&ort.datei("Markt.md")]).unwrap();
        assert_eq!((ort.alles(), ort.eintrag(&e.id)), (vorher, e.clone()));

        // Steht der alte Text schon wieder da, fehlt nur der Vermerk.
        ort.aendere("Markt.md", "um zehn", "um sechs");
        let vorher = ort.alles();
        assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen);
        assert!(ort.alles() == vorher && ort.eintrag(&e.id).zurueckgenommen.is_some());
    }

    #[test]
    fn absturz_zwischen_protokoll_und_artikel() {
        let ort = Probeort::neu();
        let (akte, vorher) = (ort.marktakte(), ort.alles());
        let mut e = ort.angenommen(&akte, 1, &JA);
        // Die App endete, bevor der Artikel geschrieben war.
        e.vollzogen = false;
        ort.lege_eintrag(&e);
        std::fs::write(ort.datei("Markt.md"), &vorher[&ort.datei("Markt.md")]).unwrap();
        assert_eq!(ort.lage(&e), Eintragslage::NichtGeschehen);
        assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen);
        assert_eq!(ort.alles(), vorher);
        ort.lege_eintrag(&e);

        // Danach geht es noch einmal. Jetzt endet sie, bevor der Haken dran ist.
        ablage::scheitere_nach(Some(2));
        let ergebnis = ort.mit(|w| nimm_an(w, &ort.ordner, &akte, 1, &JA));
        ablage::scheitere_nach(None);
        let Annahme::Angenommen { eintrag } = ergebnis.unwrap() else { panic!() };
        let zweiter = ort.eintrag(&eintrag);
        assert_eq!((zweiter.vollzogen, ort.lage(&zweiter)), (false, Eintragslage::Angenommen));
        // Der erste Eintrag gälte sonst jetzt auch als angenommen.
        assert_eq!(ort.protokoll().iter().map(|e| &e.id).collect::<Vec<_>>(), [&eintrag]);
        assert_eq!(ort.nimm_zurueck(&zweiter, false), Ruecknahme::Zurueckgenommen);
        assert_eq!(ort.absatz("Markt.md", 1), zweiter.alt);
    }

    #[test]
    fn ohne_protokoll_keine_aenderung_und_ohne_aenderung_kein_protokoll() {
        let ort = Probeort::neu();
        let (akte, vorher) = (ort.marktakte(), ort.alles());
        for klappt in [0, 1] {
            ablage::scheitere_nach(Some(klappt));
            let ergebnis = ort.mit(|w| nimm_an(w, &ort.ordner, &akte, 1, &JA));
            ablage::scheitere_nach(None);
            assert!(ergebnis.is_err());
            assert_eq!((ort.alles(), ort.protokoll()), (vorher.clone(), vec![]), "{klappt}");
        }
        // Klemmt nur der Vermerk, ist trotzdem zurückgenommen, und er lässt sich nachholen.
        let e = ort.angenommen(&akte, 1, &JA);
        ablage::scheitere_nach(Some(1));
        let ergebnis = ort.mit(|w| nimm_zurueck(w, &ort.ordner, &e.id, false));
        ablage::scheitere_nach(None);
        assert_eq!((ergebnis.unwrap(), ort.absatz("Markt.md", 1), ort.eintrag(&e.id).zurueckgenommen), (Ruecknahme::Zurueckgenommen, e.alt.clone(), None));
        assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen);
        assert!(ort.eintrag(&e.id).zurueckgenommen.is_some());
    }

    #[test]
    fn protokoll_ist_verschluesselt() {
        let geschuetzt = crate::spielerpaket::tests::welt();
        let ort = Probeort { ordner: Kiordner::neu(&geschuetzt.daten).unwrap(), ..Probeort::neu() };
        let akte = ort.marktakte();
        let e = ort.angenommen(&akte, 1, &JA);
        let ordner = ort.ordner.protokoll(&k("bereich000001"));
        let pruefe = || {
            let roh = std::fs::read(ordner.join(format!("{}.json", e.id))).unwrap();
            assert!(krypto::ist_verschluesselt(&roh) && !String::from_utf8_lossy(&roh).contains("Markt"));
            assert_eq!(std::fs::read_dir(&ordner).unwrap().count(), 1, "auch keine Hilfsdatei");
        };
        pruefe();
        assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen);
        pruefe();
    }

    #[test]
    fn zuruecknehmen_fragt_bei_inzwischen_geheimem_namen() {
        for (alt, neu, wort) in [("Schiffe", "Boote", None), ("Schiffe vom Lichterfest", "Boote", Some("Lichterfest")), ("[Schiffe](artikel:fest00001)", "Boote", Some("Lichterfest")), ("Schiffe vom Lichterfest", "Boote vom Lichterfest", None)] {
            let ort = Probeort::neu();
            ort.aendere("Stadt.md", "Schiffe", alt);
            let akte = ort.stadtakte(&[(2, alt, neu)]);
            let e = ort.angenommen(&akte, 1, &ALLES);
            ort.aendere("Fest.md", "sicht: alle", "sicht: spielleiter");
            let vorher = ort.alles();
            if let Some(wort) = wort {
                let Ruecknahme::Nachfragen { verdacht, .. } = ort.nimm_zurueck(&e, false) else { panic!("{alt}") };
                assert_eq!(verdacht.iter().map(|v| v.wort.as_str()).collect::<Vec<_>>(), [wort]);
                assert_eq!((ort.alles(), ort.eintrag(&e.id)), (vorher, e.clone()));
            }
            assert_eq!(ort.nimm_zurueck(&e, wort.is_some()), Ruecknahme::Zurueckgenommen, "{alt}");
            assert_eq!(ort.absatz("Stadt.md", 2), e.alt);
        }
    }

    /// Macht im Lichterfest den einzigen Absatz geheim.
    const JETZT_GEHEIM: (&str, &str) = ("stand: Altstand\n", "stand: Altstand\nabsaetze:\n  fe0001:\n    sicht: spielleiter\n");

    #[test]
    fn zuruecknehmen_fragt_bei_inzwischen_geheimen_woertern() {
        let ort = Probeort::neu();
        ort.aendere("Fest.md", "Am Festtag öffnet der Markt um neun.", "Der Giftmischer brach 1177 ein.");
        ort.aendere("Markt.md", "wird gefegt", "wird gefegt, seit der Giftmischer 1177 einbrach");
        let akte = ort.akte(&nur("markt0001", &["fest00001"]), &[], antwort(&befunde(&[], &[ersetze("markt0001", 3, ", seit der Giftmischer 1177 einbrach", "", 0)])));
        let e = ort.angenommen(&akte, 1, &JA);
        // Solange es offen dasteht, fragt niemand.
        assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen);
        let e = ort.angenommen(&akte, 1, &JA);
        ort.aendere("Fest.md", JETZT_GEHEIM.0, JETZT_GEHEIM.1);
        let vorher = ort.alles();
        let Ruecknahme::Nachfragen { verdacht, .. } = ort.nimm_zurueck(&e, false) else { panic!() };
        assert_eq!(verdacht.iter().map(|v| v.wort.as_str()).collect::<Vec<_>>(), ["Giftmischer", "1177"]);
        assert_eq!((ort.alles(), ort.eintrag(&e.id)), (vorher, e.clone()));
        assert_eq!(ort.nimm_zurueck(&e, true), Ruecknahme::Zurueckgenommen);
        assert_eq!(ort.absatz("Markt.md", 3), e.alt);
    }

    /// Der Bund ging nicht mit, er ist nur mit der Stadt verwandt.
    #[test]
    fn zuruecknehmen_fragt_auch_nach_dem_weiteren_umkreis() {
        let ort = Probeort::neu();
        ort.aendere("Stadt.md", "liegen Schiffe", "liegen Schiffe unter dem Silberkelch");
        ort.aendere("Fest.md", "um neun.", "um neun, der Silberkelch steht bereit.");
        let akte = ort.akte(&nur("stadt0001", &[]), &[], antwort(&befunde(&[], &[ersetze("stadt0001", 2, " unter dem Silberkelch", "", 0)])));
        assert!(akte.artikel.iter().all(|a| a.kennung != k("bund00001")), "{:?}", akte.artikel);
        let e = ort.angenommen(&akte, 1, &ALLES);
        // Jetzt nennt ihn außer dem geheimen Bund niemand mehr.
        ort.aendere("Fest.md", ", der Silberkelch steht bereit.", ".");
        let vorher = ort.alles();
        let Ruecknahme::Nachfragen { verdacht, .. } = ort.nimm_zurueck(&e, false) else { panic!() };
        assert_eq!(verdacht.iter().map(|v| v.wort.as_str()).collect::<Vec<_>>(), ["Silberkelch"]);
        assert_eq!((ort.alles(), ort.eintrag(&e.id)), (vorher, e.clone()));
        assert_eq!(ort.nimm_zurueck(&e, true), Ruecknahme::Zurueckgenommen);
        assert_eq!(ort.absatz("Stadt.md", 2), e.alt);
    }

    /// Der geheime Artikel entstand erst danach und hat mit dem Bericht nichts zu tun.
    #[test]
    fn zuruecknehmen_fragt_nach_der_ganzen_welt() {
        let ort = Probeort::neu();
        ort.aendere("Markt.md", "Am Abend wird gefegt.", "Am Abend wird im Drachenkeller gefegt.");
        let akte = ort.akte(&nur("markt0001", &["fest00001"]), &[], antwort(&befunde(&[], &[ersetze("markt0001", 3, " im Drachenkeller", "", 0)])));
        let e = ort.angenommen(&akte, 1, &JA);
        let fernes = artikel("fernes001", "Fernes", "welt", "Orte", "", "<!--^fr0001-->\nWeit weg liegt ein Drachenkeller.");
        std::fs::write(ort.datei("Fernes.md"), &fernes).unwrap();
        // Offen stört es niemanden.
        assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen);
        let e = ort.angenommen(&akte, 1, &JA);
        std::fs::write(ort.datei("Fernes.md"), fernes.replace("sicht: alle", "sicht: spielleiter")).unwrap();
        let vorher = ort.alles();
        let Ruecknahme::Nachfragen { verdacht, unvollstaendig: false, .. } = ort.nimm_zurueck(&e, false) else { panic!() };
        assert_eq!(verdacht.iter().map(|v| v.wort.as_str()).collect::<Vec<_>>(), ["Drachenkeller"]);
        assert_eq!((ort.alles(), ort.eintrag(&e.id)), (vorher, e.clone()));
        assert_eq!(ort.nimm_zurueck(&e, true), Ruecknahme::Zurueckgenommen);
        assert_eq!(ort.absatz("Markt.md", 3), e.alt);
    }

    // K7

    /// Eine beschädigte Datei steht nicht im Verzeichnis. Was darin geheim war,
    /// kann die App dann nicht vergleichen, auch wenn sich sonst nichts änderte.
    #[test]
    fn beschaedigte_datei_irgendwo_fragt_nach() {
        let ort = Probeort::neu();
        let akte = ort.marktakte();
        std::fs::write(ort.datei("Turm.md"), "---\nid: [\n---\nDort liegt ein Mondstein.").unwrap();
        assert!(ort.mit(|w| w.voll.verzeichnis.unlesbar().len() == 1 && !worte_der_welt(w, &[]).unwrap().1));
        let vorher = ort.alles();
        for ja in [JA, Ja { text: Some("Der Markt öffnet am Mondstein."), ..JA }] {
            assert_eq!(gruende(ort.nimm_an(&akte, 1, &ja)), [Nachfrage::Geheimes]);
        }
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        ort.angenommen(&akte, 1, &Ja { bestaetigt: &[Nachfrage::Geheimes], ..JA });
        // Ist sie wieder heil, fragt niemand mehr.
        std::fs::remove_file(ort.datei("Turm.md")).unwrap();
        ort.angenommen(&akte, 2, &JA);
    }

    /// Von zwei Dateien mit derselben Kennung zeigt die App nur eine. Was nur in
    /// der anderen geheim ist, sieht sonst kein Vergleich, gleich welche es trifft.
    #[test]
    fn doppelte_kennung_irgendwo_fragt_nach() {
        let ort = Probeort::neu();
        let akte = ort.marktakte();
        let turm = crate::wiki::tests::artikel("turm00001", "Turm", "welt", "Orte", "absaetze:\n  tu0001:\n    sicht: spielleiter\n", "<!--^tu0001-->\nDort liegt ein Mondstein.");
        std::fs::write(ort.datei("Turm.md"), &turm).unwrap();
        std::fs::write(ort.datei("Turm (Kopie).md"), turm.replace("ein Mondstein", "nichts")).unwrap();
        assert!(ort.mit(|w| w.voll.verzeichnis.unlesbar().is_empty() && !worte_der_welt(w, &[]).unwrap().1));
        for ja in [JA, Ja { text: Some("Der Markt öffnet am Mondstein."), ..JA }] {
            assert_eq!(gruende(ort.nimm_an(&akte, 1, &ja)), [Nachfrage::Geheimes]);
        }
        std::fs::remove_file(ort.datei("Turm (Kopie).md")).unwrap();
        ort.angenommen(&akte, 1, &JA);
    }

    /// Wie beim Annehmen: Was die App nicht lesen kann, kann sie nicht vergleichen.
    #[test]
    fn zuruecknehmen_fragt_bei_beschaedigtem_und_doppeltem() {
        let turm = crate::wiki::tests::artikel("turm00001", "Turm", "welt", "Orte", "absaetze:\n  tu0001:\n    sicht: spielleiter\n", "<!--^tu0001-->\nDort liegt ein Mondstein.");
        let bereich = k("bereich000001");
        type Legen<'a> = &'a dyn Fn(&Probeort, &Akte) -> PathBuf;
        let faelle: [(&str, Legen); 4] = [
            ("beschädigter Artikel", &|ort, _| {
                std::fs::write(ort.datei("Turm.md"), "---\nid: [\n---\nDort liegt ein Mondstein.").unwrap();
                ort.datei("Turm.md")
            }),
            ("doppelte Kennung", &|ort, _| {
                std::fs::write(ort.datei("Turm.md"), &turm).unwrap();
                std::fs::write(ort.datei("Turm (Kopie).md"), turm.replace("ein Mondstein", "nichts")).unwrap();
                ort.datei("Turm (Kopie).md")
            }),
            ("Eintrag im Archiv", &|ort, _| {
                let datei = ort.ordner.entscheidungen(&bereich).join("kaputt.json");
                std::fs::create_dir_all(datei.parent().unwrap()).unwrap();
                std::fs::write(&datei, "{").unwrap();
                datei
            }),
            ("Bericht", &|ort, akte| {
                let datei = ort.ordner.auftraege(&bereich).join(format!("{}.json", akte.id));
                std::fs::create_dir_all(datei.parent().unwrap()).unwrap();
                std::fs::write(&datei, "{").unwrap();
                datei
            }),
        ];
        for (was, lege) in faelle {
            let ort = Probeort::neu();
            let akte = ort.marktakte();
            let e = ort.angenommen(&akte, 1, &JA);
            let kaputt = lege(&ort, &akte);
            let vorher = ort.alles();
            assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Nachfragen { verdacht: vec![], unvollstaendig: true, alt: e.alt.clone(), neu: e.neu.clone() }, "{was}");
            assert_eq!((ort.alles(), ort.eintrag(&e.id)), (vorher, e.clone()), "{was}");
            assert_eq!(ort.nimm_zurueck(&e, true), Ruecknahme::Zurueckgenommen, "{was}");
            // Ist alles wieder heil, fragt niemand mehr.
            std::fs::remove_file(kaputt).unwrap();
            let e = ort.angenommen(&akte, 2, &JA);
            assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen, "{was}");
        }
    }

    /// Beim Auftrag war noch alles offen, danach wird ein Absatz geheim.
    #[test]
    fn erst_nach_dem_auftrag_geheim_geworden() {
        let satz = "Am Abend wird gefegt, seit der Giftmischer Runolf 1177 einbrach.";
        for pruefauftrag in [true, false] {
            let ort = Probeort::neu();
            ort.aendere("Fest.md", "Am Festtag öffnet der Markt um neun.", "Der Giftmischer Runolf brach 1177 ein.");
            let akte = if pruefauftrag {
                ort.akte(&nur("markt0001", &["fest00001"]), &[], antwort(&befunde(&[], &[ersetze("markt0001", 3, "Am Abend wird gefegt.", satz, 0)])))
            } else {
                let wunsch = Wunsch { absatz: Some(id("ma0003")), text: "Bitte lebendiger.".into(), dazu: vec![k("fest00001")], ..wunsch(Art::Korrektur, Some("markt0001")) };
                ort.akte(&wunsch, &[], antwort(&json!({ "zusammenfassung": "", "texte": [{ "text": satz, "grund": "Weil.", "nr": 1 }] })))
            };
            assert!(!akte.bericht.as_ref().unwrap().vorschlaege[0].sah_geheimes);
            ort.aendere("Fest.md", JETZT_GEHEIM.0, JETZT_GEHEIM.1);
            let vorher = ort.alles();
            assert_eq!(worte(&ort.nimm_an(&akte, 1, &ALLES)), ["Giftmischer", "Runolf", "1177"], "{pruefauftrag}");
            // Auch eine Umschreibung ist jetzt eine Frage wert.
            let harmlos = Ja { text: Some("Am Abend wird gründlich gefegt."), ..JA };
            assert_eq!(gruende(ort.nimm_an(&akte, 1, &harmlos)), [Nachfrage::Geheimes], "{pruefauftrag}");
            assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
            ort.angenommen(&akte, 1, &Ja { bestaetigt: &[Nachfrage::Geheimes], ..harmlos });
        }
    }

    /// Ein Auftrag für eine offene Stelle der Stadt, der nur Offenes kannte.
    fn neu_geschrieben(ort: &Probeort, stelle: &str, text: &str) -> Akte {
        let wunsch = Wunsch { absatz: Some(id(stelle)), text: "Bitte lebendiger.".into(), dazu: vec![k("fest00001")], ..wunsch(Art::Korrektur, Some("stadt0001")) };
        let akte = ort.akte(&wunsch, &[], antwort(&json!({ "zusammenfassung": "", "texte": [{ "text": text, "grund": "Weil.", "nr": 1 }] })));
        let v = &akte.bericht.as_ref().unwrap().vorschlaege[0];
        assert_eq!((akte.blick, v.sah_geheimes, v.verdacht.len()), (Blick::NurOffenes, false, 0));
        akte
    }

    const WACHEN: (&str, &str) = ("Im Jahr 1251 grub man einen Tunnel zum Kelchhaus.", "Im Jahr 1251 bestachen Händler die alten Wachen am Wasser.");

    /// Was der Auftrag nicht kannte, kann der Vorschlag nicht verraten, auch
    /// wenn Alltagswörter daraus in einem geheimen Absatz stehen.
    #[test]
    fn alltagswort_aus_geheimem_absatz_stoert_nur_offenes_nicht() {
        for text in ["Drei Tore hat die alte Stadtmauer.", "An den drei Toren stehen Wachen.", "Durch drei Tore ziehen Händler.", "Drei Tore, eines davon am Wasser.", "Seit 1251 hat die Stadtmauer drei Tore."] {
            let ort = Probeort::neu();
            ort.aendere("Stadt.md", WACHEN.0, WACHEN.1);
            let (akte, zweite) = (neu_geschrieben(&ort, "st0001", text), neu_geschrieben(&ort, "st0002", "Im Hafen liegen die Schiffe der Händler."));
            assert_eq!(akte.bericht.as_ref().unwrap().vorschlaege[0].zufall.len(), 1, "{text}");
            ort.angenommen(&akte, 1, &JA);
            // Auch wenn sich der Artikel seitdem geändert hat, offen wie geheim.
            ort.angenommen(&zweite, 1, &ALLES);
            let dritte = neu_geschrieben(&ort, "st0005", "Leute und Wachen trifft man hier.");
            ort.aendere("Stadt.md", "bestachen Händler", "bezahlten Händler");
            ort.angenommen(&dritte, 1, &ALLES);
        }
    }

    #[test]
    fn eigener_text_nennt_auch_nach_offenem_auftrag_nichts_geheimes() {
        let ort = Probeort::neu();
        ort.aendere("Stadt.md", WACHEN.0, WACHEN.1);
        let akte = neu_geschrieben(&ort, "st0001", "An den drei Toren stehen Wachen.");
        let vorher = ort.alles();
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &Ja { text: Some("An drei Toren stehen Wachen, seit 1251 bestochen von Händlern."), ..ALLES })), ["Händlern", "1251"]);
        assert_eq!(ort.alles(), vorher);
        ort.angenommen(&akte, 1, &Ja { text: Some("An jedem der drei Tore steht eine Wache."), ..ALLES });
    }

    /// Der Auftrag las das Wort in einem offenen Absatz. Fällt es dort weg,
    /// steht es nur noch in dem Absatz, der schon immer geheim war.
    #[test]
    fn gelesenes_wort_bleibt_gesperrt_wenn_es_nur_noch_geheim_dasteht() {
        let ort = Probeort::neu();
        ort.aendere("Stadt.md", WACHEN.0, WACHEN.1);
        ort.aendere("Stadt.md", "Im Hafen liegen Schiffe.", "Im Hafen lagern Händler.");
        let akte = neu_geschrieben(&ort, "st0001", "Durch drei Tore ziehen Händler und Wachen.");
        assert_eq!(akte.bericht.as_ref().unwrap().vorschlaege[0].zufall, ["Wachen"]);
        ort.aendere("Stadt.md", "Im Hafen lagern Händler.", "Im Hafen liegen Schiffe.");
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &ALLES)), ["Händler"]);
    }

    #[test]
    fn geheimer_name_wird_abgewiesen() {
        let ort = Probeort::neu();
        let vorher = ort.alles();
        let akte = ort.stadtakte(&[(1, "drei Tore", "drei Tore des Stillen Bundes"), (1, "drei Tore", "[drei Tore](artikel:bund00001)"), (4, "Anna", "Anna vom Stillen Bund"), (3, "man", "der Stille Bund")]);
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &ALLES)), ["Stillen Bundes"]);
        assert_eq!(worte(&ort.nimm_an(&akte, 2, &ALLES)), ["Stiller Bund"]);
        assert_eq!(worte(&ort.nimm_an(&akte, 3, &ALLES)), ["Stillen Bund"], "für einzelne Spieler offen ist auch offen");
        // Auch was Linus selbst hineinschreibt, und auch ohne Geheimes im Auftrag.
        assert_eq!(worte(&ort.nimm_an(&ort.marktakte(), 1, &Ja { text: Some("Der Stille Bund öffnet."), ..ALLES })), ["Stille Bund"]);
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        // An einer geheimen Stelle darf er stehen, ohne Nachfrage.
        ort.angenommen(&akte, 4, &JA);
        // Und ohne das verräterische Wort geht es auch an der offenen.
        let e = ort.angenommen(&akte, 1, &Ja { text: Some("Die Stadtmauer hat fünf Tore.\r\n"), ..ALLES });
        assert!(e.bearbeitet);
        assert_eq!((e.neu.as_str(), ort.absatz("Stadt.md", 1)), ("Die Stadtmauer hat fünf Tore.", e.neu.clone()));
    }

    #[test]
    fn geheime_zahl_wird_abgewiesen() {
        let ort = Probeort::neu();
        let vorher = ort.alles();
        let akte = ort.stadtakte(&[(1, "Tore", "Tore seit 1251"), (2, "Schiffe", "Schiffe mit einem Silberkelch")]);
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &ALLES)), ["1251"]);
        assert_eq!(worte(&ort.nimm_an(&akte, 2, &ALLES)), ["Silberkelch"]);
        assert_eq!(worte(&ort.nimm_an(&akte, 2, &Ja { text: Some("Im Hafen liegen seit 1.251 Schiffe."), ..ALLES })), ["1251"]);
        assert_eq!(ort.alles(), vorher);
    }

    /// In einem Bericht von früher können noch Zeichen stehen, die niemand
    /// sieht. Sie verstecken nichts und machen keinen eigenen Text daraus.
    #[test]
    fn unsichtbares_in_alten_berichten_versteckt_nichts() {
        let ort = Probeort::neu();
        let vorher = ort.alles();
        let mut akte = ort.stadtakte(&[(2, "Schiffe", "Schiffe und mehr"), (1, "drei Tore", "fünf Tore")]);
        let vorschlaege = &mut akte.bericht.as_mut().unwrap().vorschlaege;
        vorschlaege[0].neu = "Im Hafen liegt ein Silber\u{1}kelch.".into();
        vorschlaege[1].neu = "Die Stadt\u{200b}mauer hat\u{202e} fünf Tore.".into();
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &ALLES)), ["Silberkelch"]);
        assert_eq!(ort.alles(), vorher);
        let e = ort.angenommen(&akte, 2, &ALLES);
        assert_eq!((e.neu.as_str(), e.bearbeitet), ("Die Stadtmauer hat fünf Tore.", false));
    }

    #[test]
    fn wort_aus_geheimer_entscheidung_wird_abgewiesen() {
        let ort = Probeort::neu();
        let e = entscheidung("Zwillinge", "Die Fürstin heißt Runhild.", &["markt0001"]);
        let datei = ort.ordner.entscheidungen(&k("bereich000001")).join(format!("{}.json", e.id));
        ort.ordner.schreibe(&datei, &e).unwrap();
        let akte = ort.akte(&nur("markt0001", &[]), std::slice::from_ref(&e), antwort(&befunde(&[], &[ersetze("markt0001", 1, "sechs", "sieben", 0), ersetze("markt0001", 2, "Stände", "Stände der Runhild", 0)])));
        assert_eq!((akte.entscheidungen.len(), akte.bericht.as_ref().unwrap().vorschlaege[0].sah_geheimes), (1, true));
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &Ja { text: Some("Runhilds Markt öffnet."), ..ALLES })), ["Runhilds"]);
        assert_eq!(worte(&ort.nimm_an(&akte, 2, &ALLES)), ["Runhild"]);
        // Ist der Eintrag fort, bleibt, was schon beim Auftrag verdächtig war.
        std::fs::remove_file(&datei).unwrap();
        assert_eq!(worte(&ort.nimm_an(&akte, 2, &ALLES)), ["Runhild"]);
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)), [Nachfrage::Geheimes]);
    }

    /// Ohne den Eintrag weiß die App nicht mehr, was ein eigener Text verrät.
    #[test]
    fn unlesbare_entscheidung_sperrt_eigenen_text() {
        for sicht in [Sicht::Spielleiter, Sicht::Alle] {
            let ort = Probeort::neu();
            let mut e = entscheidung("Zwillinge", "Die Fürstin heißt Runhild.", &["markt0001"]);
            e.sicht = sicht.clone();
            let datei = ort.ordner.entscheidungen(&k("bereich000001")).join(format!("{}.json", e.id));
            ort.ordner.schreibe(&datei, &e).unwrap();
            let akte = ort.akte(&nur("markt0001", &[]), std::slice::from_ref(&e), antwort(&befunde(&[], &[ersetze("markt0001", 1, "sechs", "sieben", 0)])));
            let vorher = ort.alles();
            let eigener = Ja { text: Some("Runhilds Markt öffnet."), ..ALLES };
            std::fs::write(&datei, "{").unwrap();
            for ja in [eigener, Ja { text: Some("Der Markt öffnet früh."), ..ALLES }] {
                assert_eq!(ort.nimm_an(&akte, 1, &ja), Annahme::Abgewiesen { grund: Abweisung::GeheimesFehlt, verdacht: vec![] });
            }
            // Den Vorschlag selbst hat schon das Auswerten geprüft. Gefragt wird trotzdem.
            assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)), [Nachfrage::Geheimes], "{sicht:?}");
            assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
            ort.angenommen(&akte, 1, &Ja { bestaetigt: &[Nachfrage::Geheimes], ..JA });
        }
    }

    /// Ein geheimer Artikel ging mit und ist seitdem gelöscht.
    #[test]
    fn geloeschter_geheimer_artikel_sperrt_eigenen_text() {
        let ort = Probeort::neu();
        let akte = ort.stadtakte(&[(1, "drei", "fünf"), (3, "Tunnel", "Gang")]);
        std::fs::remove_file(ort.datei("Bund.md")).unwrap();
        let vorher = ort.alles();
        let eigener = |text| Ja { text: Some(text), ..ALLES };
        assert_eq!(ort.nimm_an(&akte, 1, &eigener("Die Stadtmauer zeigt einen Silberkelch.")), Annahme::Abgewiesen { grund: Abweisung::GeheimesFehlt, verdacht: vec![] });
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)), [Nachfrage::Geheimes]);
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        ort.angenommen(&akte, 1, &ALLES);
        // An einer geheimen Stelle verrät auch ein eigener Text nichts.
        ort.angenommen(&akte, 2, &eigener("Im Jahr 1251 grub der Silberkelch."));

        // Nach „nur mit Offenem“ weiß die Akte nicht, dass der Artikel auch Geheimes hatte.
        let ort = Probeort::neu();
        ort.aendere("Fest.md", "stand: Altstand\n", "stand: Altstand\nabsaetze:\n  fe0002:\n    sicht: spielleiter\n");
        ort.aendere("Fest.md", "um neun.", "um neun.\n\n<!--^fe0002-->\nDer Giftmischer Runolf wartet dort.");
        let akte = neu_geschrieben(&ort, "st0001", "Drei Tore hat die Stadtmauer.");
        assert!(akte.artikel.iter().all(|a| !a.geheim));
        let text = eigener("Drei Tore, dort wartet der Giftmischer Runolf.");
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &text)), ["wartet", "Giftmischer", "Runolf"]);
        std::fs::remove_file(ort.datei("Fest.md")).unwrap();
        let vorher = ort.alles();
        assert_eq!(ort.nimm_an(&akte, 1, &text), Annahme::Abgewiesen { grund: Abweisung::GeheimesFehlt, verdacht: vec![] });
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        ort.angenommen(&akte, 1, &ALLES);
    }

    /// Sie ging nicht mit, weil der Auftrag nur Offenes bekam oder weil es sie
    /// noch nicht gab. Der Wunsch zur selben Stelle dürfte sie auch nicht nennen.
    #[test]
    fn eigener_text_nennt_keine_fremde_geheime_entscheidung() {
        let ort = Probeort::neu();
        ort.archiviere(&entscheidung("Zwillinge", "Die Zwillingsschwester Runhild bewacht die Wachen.", &["stadt0001"]));
        let akte = neu_geschrieben(&ort, "st0001", "An den drei Toren stehen Wachen.");
        let vorher = ort.alles();
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &Ja { text: Some("An drei Toren wacht Runhild."), ..ALLES })), ["Runhild"]);
        // Was Claude ohne sie schrieb, darf bleiben, auch im bearbeiteten Text.
        let e = ort.angenommen(&akte, 1, &Ja { text: Some("An allen drei Toren stehen Wachen."), ..JA });
        ort.nimm_zurueck(&e, true);
        ort.angenommen(&akte, 1, &JA);

        let akte = ort.marktakte();
        ort.archiviere(&entscheidung("Markt", "Runhild leitet ihn.", &["markt0001"]));
        ort.archiviere(&entscheidung("Fremd", "Der Drache schläft.", &["wald00001"]));
        assert_eq!(worte(&ort.nimm_an(&akte, 1, &Ja { text: Some("Der Markt öffnet um neun, sagt Runhild."), ..ALLES })), ["Runhild"]);
        assert_eq!(ort.absatz("Markt.md", 1), "Der Markt öffnet um sechs.");
        assert!(ort.alles() != vorher, "nur die Stadt ist geändert");
        ort.angenommen(&akte, 1, &Ja { text: Some("Der Markt öffnet um neun, sagt der Drache."), ..JA });
    }

    /// Nach „nur mit Offenem“ stehen geheime Verwandte nicht in der Akte.
    #[test]
    fn eigener_text_nennt_nichts_aus_geheimen_verwandten() {
        let ort = Probeort::neu();
        ort.archiviere(&entscheidung("Führung", "Runhild führt ihn.", &["bund00001"]));
        // Verwandt mit der Stadt ist der Bund, von Hand gewählt der Turm.
        std::fs::write(ort.datei("Turm.md"), artikel("turm00001", "Wachturm", "welt", "Orte", "", "Dort liegt ein Mondstein.").replace("sicht: alle", "sicht: spielleiter")).unwrap();
        let wunsch = Wunsch { absatz: Some(id("st0001")), text: "Bitte lebendiger.".into(), ..Wunsch { art: Art::Korrektur, ..nur("stadt0001", &["turm00001"]) } };
        let akte = ort.akte(&wunsch, &[], antwort(&json!({ "zusammenfassung": "", "texte": [{ "text": "Drei Tore hat die Stadtmauer.", "grund": "Weil.", "nr": 1 }] })));
        assert_eq!((akte.blick, akte.artikel.len()), (Blick::NurOffenes, 1));
        let vorher = ort.alles();
        for (text, wort) in [("Drei Tore hat die Stadtmauer, darauf ein Silberkelch.", "Silberkelch"), ("Drei Tore hat Runhilds Stadtmauer.", "Runhilds"), ("Drei Tore hat die Stadtmauer, darin ein Mondstein.", "Mondstein")] {
            for ja in [JA, ALLES] {
                assert_eq!(worte(&ort.nimm_an(&akte, 1, &Ja { text: Some(text), ..ja })), [wort]);
            }
            let p = ort.plane(&Wunsch { text: text.into(), ..wunsch.clone() }, &entscheidungen::alle(&ort.ordner, &k("bereich000001")).unwrap().werte);
            assert!(p.vorschau.hindernis.is_some_and(|h| h.contains(wort)), "derselbe Vergleich wie beim Wunschtext");
        }
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        ort.angenommen(&akte, 1, &Ja { text: Some("Gleich drei Tore hat die Stadtmauer."), ..JA });
    }

    /// Den früheren Wortlaut kennt die App nicht mehr.
    #[test]
    fn umgeschriebene_entscheidung_sperrt_eigenen_text() {
        for (ohne_abdruck, status) in [(false, Status::Gilt), (false, Status::Aufgehoben), (true, Status::Aufgehoben)] {
            let ort = Probeort::neu();
            let e = entscheidung("Zwillinge", "Die Fürstin heißt Runhild.", &["markt0001"]);
            ort.archiviere(&e);
            let mut akte = ort.akte(&nur("markt0001", &[]), std::slice::from_ref(&e), antwort(&befunde(&[], &[ersetze("markt0001", 1, "sechs", "sieben", 0)])));
            if ohne_abdruck {
                akte.entscheidungsabdruecke.clear();
            }
            let eigener = |text| Ja { text: Some(text), ..ALLES };
            let speichere = |text: &str, status| {
                let entwurf = json!({ "id": e.id, "thema": "Zwillinge", "entscheidung": text, "artikel": ["markt0001"], "status": status });
                entscheidungen::speichere(&ort.ordner, &k("bereich000001"), serde_json::from_value(entwurf).unwrap()).unwrap();
            };
            // Nur aufgehoben: Der Wortlaut steht noch da.
            if !ohne_abdruck {
                speichere("Die Fürstin heißt Runhild.", Status::Aufgehoben);
                assert_eq!(worte(&ort.nimm_an(&akte, 1, &eigener("Runhilds Markt öffnet."))), ["Runhilds"]);
                let e = ort.angenommen(&akte, 1, &eigener("Der Markt öffnet früh."));
                ort.nimm_zurueck(&e, true);
            }
            speichere("Die Fürstin hat keinen Namen.", status);
            let vorher = ort.alles();
            assert_eq!(ort.nimm_an(&akte, 1, &eigener("Runhilds Markt öffnet.")), Annahme::Abgewiesen { grund: Abweisung::GeheimesFehlt, verdacht: vec![] });
            assert_eq!(ort.alles(), vorher);
            // Den Vorschlag selbst hat schon das Auswerten geprüft.
            ort.angenommen(&akte, 1, &ALLES);
        }
    }

    #[test]
    fn eigener_text_fragt_nach_wenn_das_archiv_unlesbares_hat() {
        let ort = Probeort::neu();
        let akte = ort.marktakte();
        let ordner = ort.ordner.entscheidungen(&k("bereich000001"));
        std::fs::create_dir_all(&ordner).unwrap();
        std::fs::write(ordner.join("kaputt.json"), "{").unwrap();
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &Ja { text: Some("Runhilds Markt öffnet."), ..JA })), [Nachfrage::Geheimes]);
        ort.angenommen(&akte, 1, &JA);
    }

    #[test]
    fn in_eine_geheime_entscheidung_verschobener_satz_fragt_nach() {
        let ort = Probeort::neu();
        ort.aendere("Fest.md", "Am Festtag öffnet der Markt um neun.", "Der Giftmischer kam im Morgengrauen.");
        let akte = ort.akte(&nur("markt0001", &["fest00001"]), &[], antwort(&befunde(&[], &[ersetze("markt0001", 3, "gefegt", "der Giftmischer gejagt", 0), ersetze("markt0001", 2, "vierzig", "fünfzig", 0)])));
        ort.aendere("Fest.md", "Der Giftmischer kam im Morgengrauen.", "Am Festtag wird getanzt.");
        ort.archiviere(&entscheidung("Nacht", "Der Giftmischer kam im Morgengrauen.", &["fest00001", "markt0001"]));
        let vorher = ort.alles();
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)), [Nachfrage::Geheimes]);
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        ort.angenommen(&akte, 2, &JA);
        ort.angenommen(&akte, 1, &Ja { bestaetigt: &[Nachfrage::Geheimes], ..JA });
    }

    /// Der geheime Artikel ging nicht mit, deshalb kennt ihn die Akte nicht.
    #[test]
    fn in_einen_fremden_geheimen_artikel_verschobener_satz_fragt_nach() {
        let ort = Probeort::neu();
        ort.aendere("Fest.md", "Am Festtag öffnet der Markt um neun.", "Der Giftmischer kam im Morgengrauen.");
        let akte = ort.akte(&nur("markt0001", &["fest00001"]), &[], antwort(&befunde(&[], &[ersetze("markt0001", 3, "gefegt", "der Giftmischer gejagt", 0), ersetze("markt0001", 2, "vierzig", "fünfzig", 0)])));
        ort.aendere("Fest.md", "Der Giftmischer kam im Morgengrauen.", "Am Festtag wird getanzt.");
        // Geändert, aber nirgends geheim: keine Frage.
        assert!(ort.mit(|w| !nur_noch_geheim(w, &akte, &akte.bericht.as_ref().unwrap().vorschlaege[0], &[], &[], "", "der Giftmischer").unwrap()));
        ort.aendere("Bund.md", "Sein Zeichen ist der Silberkelch.", "Der Giftmischer kam im Morgengrauen.");
        let vorher = ort.alles();
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)), [Nachfrage::Geheimes]);
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        // Ein anderer Vorschlag desselben Berichts nennt nichts davon.
        ort.angenommen(&akte, 2, &JA);
        ort.angenommen(&akte, 1, &Ja { bestaetigt: &[Nachfrage::Geheimes], ..JA });
    }

    #[test]
    fn verdacht_bleibt_wenn_der_geheime_artikel_geaendert_oder_geloescht_ist() {
        let vorschlaege = [(1, "Tore", "Tore mit dem Silberkelch"), (1, "Tore", "Tore vom Stillen Bund"), (1, "drei Tore", "[drei Tore](artikel:bund00001)"), (1, "Tore", "Tore seit 1251")];
        let soll = ["Silberkelch", "Stillen Bund", "Stiller Bund", "1251"];
        for geloescht in [false, true] {
            let ort = Probeort::neu();
            let akte = ort.stadtakte(&vorschlaege);
            ort.aendere("Stadt.md", "Im Jahr 1251 grub", "Einst grub");
            if geloescht {
                std::fs::remove_file(ort.datei("Bund.md")).unwrap();
            } else {
                ort.aendere("Bund.md", "Silberkelch", "Dolch");
                ort.aendere("Bund.md", "titel: Stiller Bund", "titel: Dolchleute");
            }
            for (nr, wort) in (1..).zip(soll) {
                let a = ort.nimm_an(&akte, nr, &ALLES);
                assert!(worte(&a).contains(&wort), "{geloescht} {wort}: {a:?}");
            }
            // Gebeugt hilft auch nichts.
            for text in ["Tore des Silberkelches.", "Tore des stillen Bundes."] {
                let nr = if text.contains("kelch") { 1 } else { 2 };
                assert!(!worte(&ort.nimm_an(&akte, nr, &Ja { text: Some(text), ..ALLES })).is_empty(), "{text}");
            }
            // Wer es streicht, darf annehmen, solange die App noch vergleichen kann.
            let ohne = ort.nimm_an(&akte, 3, &Ja { text: Some("Die Stadtmauer hat fünf Tore."), ..ALLES });
            if geloescht {
                assert_eq!(ohne, Annahme::Abgewiesen { grund: Abweisung::GeheimesFehlt, verdacht: vec![] });
            } else {
                assert!(matches!(ohne, Annahme::Angenommen { .. }));
            }
        }
        // Steht es inzwischen offen in einem der Artikel, ist es kein Geheimnis mehr.
        let ort = Probeort::neu();
        let akte = ort.stadtakte(&vorschlaege[..2]);
        ort.aendere("Stadt.md", "Im Hafen liegen Schiffe.", "Im Hafen liegt der Silberkelch vom Stillen Bund.");
        for nr in [1, 2] {
            let e = ort.angenommen(&akte, nr, &ALLES);
            ort.nimm_zurueck(&e, true);
        }
    }

    #[test]
    fn eigener_auftrag_mit_geheimem_schreibt_nichts_offenes() {
        let ort = Probeort::neu();
        let vorher = ort.alles();
        let eigener = Wunsch { art: Art::Eigener, text: "Prüfe die Zahlen.".into(), ..nur("stadt0001", &["bund00001"]) };
        let akte = ort.stadtakte_mit(&eigener, &[], &[(1, "drei", "fünf"), (4, "Keller", "Speicher"), (3, "Tunnel", "Gang")]);
        assert_eq!(akte.blick, Blick::Alles);
        for ja in [JA, Ja { bestaetigt: &[Nachfrage::Geheimes], ..JA }, ALLES, Ja { text: Some("Ganz harmlos."), ..ALLES }] {
            for nr in [1, 2] {
                assert_eq!(ort.nimm_an(&akte, nr, &ja), Annahme::Abgewiesen { grund: Abweisung::NurNeuSchreiben, verdacht: vec![] });
            }
        }
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        ort.angenommen(&akte, 3, &JA);
    }

    #[test]
    fn keine_annahme_aendert_eine_sicht() {
        let ort = Probeort::neu();
        let sichten = || ort.mit(|w| w.voll.verzeichnis.eintraege().map(|e| w.voll.verzeichnis.lies(&e.kennung).unwrap()).map(|a| (a.kopf.id.clone(), a.kopf.sicht, a.kopf.absaetze, a.absaetze.iter().map(|x| x.id.clone()).collect::<Vec<_>>())).collect::<Vec<_>>());
        let sortiert = || {
            let mut s = sichten();
            s.sort_by(|a, b| a.0.cmp(&b.0));
            s
        };
        let gesehen = || ort.mit(|w| w.offen.verzeichnis.lies(&k("stadt0001")).unwrap().absaetze.iter().map(|a| a.id.clone().unwrap()).collect::<Vec<_>>());
        let akte = ort.stadtakte(&[(1, "drei", "fünf"), (2, "Schiffe", "Boote"), (3, "Tunnel", "Gang"), (4, "Keller", "Speicher"), (5, "trifft", "sieht")]);
        let (vorher, offen) = (sortiert(), gesehen());
        assert_eq!(offen, ["st0001", "st0002", "st0005"].map(id));
        let eintraege: Vec<Eintrag> = (1..=5).map(|nr| ort.angenommen(&akte, nr, &ALLES)).collect();
        assert_eq!((sortiert(), gesehen()), (vorher.clone(), offen.clone()));
        for e in &eintraege {
            assert_eq!(ort.nimm_zurueck(e, false), Ruecknahme::Zurueckgenommen);
        }
        assert_eq!((sortiert(), gesehen()), (vorher, offen));
    }

    #[test]
    fn nach_geheimem_nur_mit_bestaetigung() {
        let ort = Probeort::neu();
        let akte = ort.stadtakte(&[(1, "drei", "fünf"), (3, "Tunnel", "Gang")]);
        let vorher = ort.alles();
        for bestaetigt in [&[][..], &[Nachfrage::ArtikelGeaendert, Nachfrage::FundstelleGeaendert]] {
            let a = ort.nimm_an(&akte, 1, &Ja { bestaetigt, ..JA });
            assert_eq!(a, Annahme::Nachfragen { gruende: vec![Nachfrage::Geheimes], alt: "Die Stadtmauer hat drei Tore.".into(), neu: "Die Stadtmauer hat fünf Tore.".into() });
        }
        assert_eq!(ort.alles(), vorher);
        ort.angenommen(&akte, 1, &Ja { bestaetigt: &[Nachfrage::Geheimes], ..JA });
        // Eine geheime Stelle braucht das nicht.
        ort.angenommen(&akte, 2, &JA);
    }

    /// Der ganze Weg von „Neu schreiben lassen, nur mit Offenem“: Die Antwort
    /// kennt nur die offene Fassung, geschrieben wird in die ganze.
    #[test]
    fn korrektur_nur_offenes_laesst_sich_annehmen() {
        let ort = Probeort::neu();
        ort.aendere("Stadt.md", "absaetze:\n", "herkunft:\n  notiz: intern\nabsaetze:\n");
        let vorher = Artikel::lies_datei(&ort.datei("Stadt.md")).unwrap();
        let schreibe_neu = |stelle: &str, text: &str| {
            let wunsch = Wunsch { absatz: Some(id(stelle)), text: "Bitte lebendiger.".into(), dazu: vec![k("bund00001"), k("fest00001")], ..wunsch(Art::Korrektur, Some("stadt0001")) };
            let akte = ort.akte(&wunsch, &[], antwort(&json!({ "zusammenfassung": "", "texte": [{ "text": text, "grund": "Weil.", "nr": 1 }] })));
            assert_eq!((akte.blick, akte.artikel.iter().any(|a| a.geheim || a.kennung == k("bund00001"))), (Blick::NurOffenes, false));
            akte
        };
        // Offen, für eine Auswahl freigegeben, mit Verweis auf Geheimes.
        for (nr, stelle, neu, verliert_geheim) in [(1, "st0001", "Drei Tore hat die Stadtmauer.", 0), (4, "st0004", "Den Keller kennt nur Anna.", 0), (5, "st0005", "Leute trifft man hier.", 1)] {
            let akte = schreibe_neu(stelle, neu);
            assert_eq!(akte.bericht.as_ref().unwrap().vorschlaege[0].verliert_geheim, verliert_geheim);
            // Der Auftrag kannte nichts Geheimes, also fragt auch niemand nach.
            let e = ort.angenommen(&akte, 1, &JA);
            let nachher = Artikel::lies_datei(&ort.datei("Stadt.md")).unwrap();
            let mut soll = vorher.absaetze.clone();
            soll[nr - 1].text = neu.into();
            assert_eq!(nachher.absaetze, soll);
            assert_eq!((&nachher.kopf.absaetze, &nachher.kopf.weitere, &nachher.kopf.sicht), (&vorher.kopf.absaetze, &vorher.kopf.weitere, &vorher.kopf.sicht));
            assert!(std::fs::read_to_string(ort.datei("Stadt.md")).unwrap().contains("notiz: intern"));
            // Der alte Verweis führt zu Geheimem, das fragt die App erst.
            assert_eq!(matches!(ort.nimm_zurueck(&e, false), Ruecknahme::Nachfragen { .. }), verliert_geheim > 0);
            if verliert_geheim > 0 {
                assert_eq!(ort.nimm_zurueck(&e, true), Ruecknahme::Zurueckgenommen);
            }
            assert_eq!(absatz::fassung(&Artikel::lies_datei(&ort.datei("Stadt.md")).unwrap()).unwrap(), absatz::fassung(&vorher).unwrap());
        }
        // Rät Claude einen geheimen Namen, hilft auch keine Bestätigung.
        let vorher = ort.alles();
        assert_eq!(worte(&ort.nimm_an(&schreibe_neu("st0001", "Die Mauer gehört dem Stillen Bund."), 1, &ALLES)), ["Stillen Bund"]);
        assert_eq!(ort.alles(), vorher);
    }

    // K14

    #[test]
    fn geaenderte_stelle_laesst_sich_nicht_annehmen() {
        let ort = Probeort::neu();
        let akte = ort.marktakte();
        ort.aendere("Markt.md", "um sechs", "um sieben");
        let vorher = ort.alles();
        for ja in [JA, ALLES, Ja { text: Some("Der Markt öffnet um acht."), ..ALLES }] {
            let neu = ja.text.unwrap_or("Der Markt öffnet um neun.").to_string();
            assert_eq!(ort.nimm_an(&akte, 1, &ja), Annahme::Geaendert { jetzt: Some("Der Markt öffnet um sieben.".into()), alt: "Der Markt öffnet um sechs.".into(), neu });
        }
        assert_eq!((ort.alles(), ort.protokoll()), (vorher, vec![]));
        ort.aendere("Markt.md", "<!--^ma0002-->", "<!--^ma0009-->");
        assert!(matches!(ort.nimm_an(&akte, 2, &ALLES), Annahme::Geaendert { jetzt: None, .. }));
        std::fs::remove_file(ort.datei("Markt.md")).unwrap();
        assert!(matches!(ort.nimm_an(&akte, 1, &ALLES), Annahme::Geaendert { jetzt: None, .. }));
        // Zweimal annehmen geht auch nicht.
        let ort = Probeort::neu();
        let akte = ort.marktakte();
        let e = ort.angenommen(&akte, 1, &JA);
        assert!(matches!(ort.nimm_an(&akte, 1, &ALLES), Annahme::Geaendert { jetzt: Some(j), .. } if j == e.neu));
        assert_eq!(ort.protokoll().len(), 1);
    }

    #[test]
    fn geaenderte_sicht_laesst_sich_nicht_annehmen() {
        // Ein Absatz wird geheim, ein geheimer offen, der ganze Artikel geheim.
        for (von, nach, nr) in [("absaetze:\n", "absaetze:\n  st0001:\n    sicht: spielleiter\n", 1), ("  st0003:\n    sicht: spielleiter\n", "", 2), ("sicht: alle", "sicht: spielleiter", 1)] {
            let ort = Probeort::neu();
            let akte = ort.stadtakte(&[(1, "drei", "fünf"), (3, "Tunnel", "Gang")]);
            ort.aendere("Stadt.md", von, nach);
            let vorher = ort.alles();
            assert!(matches!(ort.nimm_an(&akte, nr, &ALLES), Annahme::Geaendert { jetzt: Some(_), .. }), "{nach}");
            assert_eq!(ort.alles(), vorher);
        }
    }

    #[test]
    fn anderswo_geaendert_fragt_nach() {
        let ort = Probeort::neu();
        let akte = ort.marktakte();
        ort.aendere("Markt.md", "vierzig", "achtzig");
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)), [Nachfrage::ArtikelGeaendert]);
        ort.aendere("Fest.md", "um neun", "um zehn");
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)), [Nachfrage::ArtikelGeaendert, Nachfrage::FundstelleGeaendert]);
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &Ja { bestaetigt: &[Nachfrage::ArtikelGeaendert], ..JA })), [Nachfrage::FundstelleGeaendert]);
        // Vorschlag 3 gehört zu keinem Fund.
        assert_eq!(gruende(ort.nimm_an(&akte, 3, &JA)), [Nachfrage::ArtikelGeaendert]);
        // Eine Fundstelle, die es nicht mehr gibt, ist auch geändert.
        std::fs::remove_file(ort.datei("Fest.md")).unwrap();
        assert_eq!(gruende(ort.nimm_an(&akte, 1, &JA)).len(), 2);
        ort.angenommen(&akte, 1, &ALLES);
        assert_eq!(ort.absatz("Markt.md", 2), "Er hat achtzig Stände.");
    }

    #[test]
    fn zweite_annahme_derselben_akte_fragt_nicht() {
        let ort = Probeort::neu();
        let (akte, fremde) = (ort.marktakte(), ort.marktakte());
        let erster = ort.angenommen(&akte, 2, &JA);
        ort.angenommen(&akte, 1, &JA);
        // Für einen anderen Bericht ist das eine Änderung wie jede andere.
        assert_eq!(gruende(ort.nimm_an(&fremde, 3, &JA)), [Nachfrage::ArtikelGeaendert]);
        // Dazwischen von Hand geändert: Die Kette reißt.
        let vorher = ort.alles();
        ort.aendere("Markt.md", "titel: Markt", "titel: Großer Markt");
        assert_eq!(gruende(ort.nimm_an(&akte, 3, &JA)), [Nachfrage::ArtikelGeaendert]);
        std::fs::write(ort.datei("Markt.md"), &vorher[&ort.datei("Markt.md")]).unwrap();
        ort.angenommen(&akte, 3, &JA);
        assert_eq!(erster.fassung_vor, akte.bericht.unwrap().vorschlaege[0].fassung);
    }

    /// Stellen, die keine Absätze mit Kennung sind.
    #[test]
    fn fundstelle_in_angaben_entscheidung_und_ohne_kennung() {
        let ort = Probeort::neu();
        ort.aendere("Fest.md", "<!--^fe0001-->\n", "");
        ort.aendere("Fest.md", "stand: Altstand\n", "stand: Altstand\nnamen: [Fest der vielen Lichter]\n");
        let mut e = entscheidung("Öffnung", "Der Markt öffnet immer um neun.", &["markt0001"]);
        e.sicht = Sicht::Alle;
        let datei = ort.ordner.entscheidungen(&k("bereich000001")).join(format!("{}.json", e.id));
        ort.ordner.schreibe(&datei, &e).unwrap();
        let hier = ("markt0001", 1, "Der Markt öffnet um sechs.");
        let funde = [("fest00001", 1, "Am Festtag öffnet der Markt um neun."), ("fest00001", 0, "Fest der vielen Lichter"), (e.id.als_str(), 1, "Der Markt öffnet immer um neun.")].map(|dort| befund("widerspruch", &[hier, dort]));
        let vorschlaege: Vec<_> = (1..=3).map(|n| ersetze("markt0001", 1, "sechs", "neun", n)).collect();
        let akte = ort.akte(&nur("markt0001", &["fest00001"]), std::slice::from_ref(&e), antwort(&befunde(&funde, &vorschlaege)));
        assert_eq!(akte.bericht.as_ref().unwrap().funde.iter().map(|f| f.stellen[1].ort).collect::<Vec<_>>(), [Ort::Absatz, Ort::Angaben, Ort::Entscheidung]);
        let ja = |nr| {
            let e = ort.angenommen(&akte, nr, &JA);
            assert_eq!(ort.nimm_zurueck(&e, false), Ruecknahme::Zurueckgenommen);
        };
        (1..=3).for_each(ja);
        // Beim Speichern bekommt der Absatz eine Kennung. Das ist keine Änderung.
        let mut fest = Artikel::lies_datei(&ort.datei("Fest.md")).unwrap();
        fest.speichere_datei(&ort.datei("Fest.md")).unwrap();
        ja(1);
        ort.aendere("Fest.md", "vielen Lichter", "hellen Lichter");
        e.status = Status::Aufgehoben;
        ort.ordner.schreibe(&datei, &e).unwrap();
        ja(1);
        for nr in [2, 3] {
            assert_eq!(gruende(ort.nimm_an(&akte, nr, &JA)), [Nachfrage::FundstelleGeaendert], "{nr}");
        }
    }
}
