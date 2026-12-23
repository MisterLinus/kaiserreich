//! Import eines Kanka-Exports in einen Arbeitsbereich (Phase 2, Schritt 3).
//!
//! Jeder Kanka-Eintrag wird zu einem Artikel mit der festen Kennung
//! `kanka<Nummer>`. Dadurch erkennt ein späterer Import denselben Eintrag
//! wieder. Was der Import tut:
//!
//! * Neue Einträge legt er direkt an.
//! * Hat sich ein Eintrag in Kanka seit dem letzten Import geändert oder ist
//!   er dort verschwunden, kommt er auf die Prüfliste. Erst die Entscheidung
//!   („Übernehmen“ oder „Behalten“) ändert den Artikel.
//! * Unveränderte Einträge fasst er nicht an, auch wenn der Artikel in der
//!   App bearbeitet wurde.
//!
//! Alles, was zum Import gehört, liegt im Ordner `kanka` des Arbeitsbereichs:
//! die Zuordnung, der Stand des letzten Imports, die Prüfliste mit den
//! neuen Fassungen und der Importbericht. Der Export selbst wird nur gelesen.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::html::Verweis;
use super::markdown::{self, klartext, maskiere};
use super::pruefung::{Regel, Zuordnung};
use super::{Eintrag, Export, geheim, modulname, sichtnummer};
use crate::ablage;
use crate::artikel::{AbsatzAngaben, Absatz, Angabe, Artikel, Beziehung, Feld, Wert};
use crate::aufbau::{Aufbau, Feldart, Kategorie};
use crate::dateiname::{dateiname, freier_pfad};
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::kalender::{Kalender, Kalenderregeln, Kalenderwerk, genauigkeit, ist_kanka_kalender};
use crate::kennung::{AbsatzId, Kennung};
use crate::papierkorb;
use crate::sicht::Sicht;
use crate::zeit::{Weltdatum, Zeitraum};

/// Ordner im Arbeitsbereich mit allem, was zum Kanka-Import gehört.
pub const ORDNER: &str = "kanka";
pub const ZUORDNUNG: &str = "zuordnung.toml";
pub const BERICHT: &str = "importbericht.md";
const STAND: &str = "stand.json";
const PRUEFLISTE: &str = "pruefliste.json";
/// Neue Fassungen geänderter Einträge, bis über sie entschieden ist.
const NEU: &str = "neu";
/// Hier entstehen die neuen Fassungen eines laufenden Imports. Erst wenn er
/// fertig ist, ersetzen sie den Ordner `neu` (B-36).
const NEU_WERDEND: &str = "neu-werdend";
/// Unterordner im Medienordner für die Bilder aus Kanka.
const MEDIEN: &str = "kanka";
const FORMATVERSION: u32 = 1;

/// Module, deren besondere Daten (Monate, Monde, Marker …) im Artikel
/// mitkommen, bis sie in einer späteren Phase eine eigene Ansicht haben.
const MIT_DATEN: &[&str] = &["calendars", "timelines", "maps"];

/// Kanka-Erinnerungen: 2 Geburt, 3 Tod, 5 Gründung.
const GEBURT: u64 = 2;
const TOD: u64 = 3;
const GRUENDUNG: u64 = 5;

/// Was beim Import gerade geschieht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Umwandeln,
    Bilder,
    Schreiben,
}

/// Stand des letzten Imports: was zuletzt aus Kanka kam.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Stand {
    formatversion: u32,
    #[serde(default)]
    letzter_import: Option<Timestamp>,
    #[serde(default)]
    export: Option<String>,
    /// Nach Kennung des Artikels.
    #[serde(default)]
    eintraege: BTreeMap<String, Merk>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Merk {
    /// Fingerabdruck der Fassung, die zuletzt aus Kanka kam.
    fingerabdruck: String,
    /// In Kanka entfernt, Linus hat den Artikel behalten.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    entfernt_behalten: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fallart {
    /// In Kanka geändert.
    Aenderung,
    /// In Kanka entfernt.
    Entfernung,
}

/// Ein Punkt der Prüfliste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prueffall {
    pub kennung: String,
    pub titel: String,
    pub kategorie: String,
    pub art: Fallart,
    /// Pfad des Artikels in der App, ab dem Arbeitsbereich. Fehlt, wenn er
    /// dort gelöscht wurde.
    pub datei: Option<String>,
    /// Fingerabdruck der neuen Fassung (nur bei Änderungen).
    #[serde(default)]
    pub fingerabdruck: Option<String>,
    /// Wurde der Artikel auch in der App geändert, seit er zuletzt aus Kanka
    /// kam?
    #[serde(default)]
    pub hier_geaendert: bool,
    /// Was sich unterscheidet, etwa „Text“ oder „Felder“.
    #[serde(default)]
    pub unterschiede: Vec<String>,
}

/// Beide Fassungen eines Punkts der Prüfliste, als Text der Artikeldatei.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Vergleich {
    pub alt: Option<String>,
    pub neu: Option<String>,
}

/// Zahlen einer Kategorie im Importbericht.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Zahlen {
    pub neu: usize,
    pub unveraendert: usize,
    pub zur_pruefung: usize,
}

/// Was ein Import getan hat.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Importergebnis {
    pub je_kategorie: BTreeMap<String, Zahlen>,
    pub neu: usize,
    pub unveraendert: usize,
    pub geaendert: usize,
    pub entfernt: usize,
    pub uebersprungen: usize,
    pub bilder_kopiert: usize,
    pub bilder_vorhanden: usize,
    pub handarbeit: usize,
    /// Unveränderte Artikel, in denen jetzt Beiträge gekennzeichnet sind.
    pub beitraege_nachgetragen: usize,
    /// In Kanka geändert, aber die Übernahme ergäbe genau die App-Fassung.
    pub gleich_geblieben: usize,
    pub bericht: PathBuf,
}

/// Was nötig ist, um eine Entscheidung im Kanka-Abgleich zurückzunehmen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kankaruecknahme {
    pub fall: Prueffall,
    /// Wo der Fall in der Prüfliste stand.
    pub stelle: usize,
    /// Die Kanka-Fassung, wie sie vor der Entscheidung bereitlag.
    pub fassung: Option<String>,
    /// Der Artikel vor der Entscheidung: Pfad ab dem Arbeitsbereich und Text.
    pub vorher: Option<(String, String)>,
    /// Ein Artikel, den erst die Entscheidung angelegt hat.
    pub angelegt: Option<String>,
    /// Was danach in der Datei stand. Nur dann wird zurückgenommen.
    pub nachher: Option<String>,
    /// Der Papierkorb-Eintrag, wenn der Artikel dorthin kam.
    pub papierkorb: Option<String>,
    /// Der gemerkte Stand des Eintrags vorher: Fingerabdruck und „entfernt
    /// behalten“.
    pub merk: Option<(String, bool)>,
}

/// Eine Zeile des Umzugsnachweises: ein Kanka-Eintrag und was von ihm in
/// der App angekommen ist (Z-01).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Umzugszeile {
    pub kennung: String,
    pub titel: String,
    pub kategorie: String,
    /// Liegt der Artikel im Papierkorb?
    pub im_papierkorb: bool,
    /// Was fehlt, etwa „Text“ oder „Feld „Volk““. Leer: vollständig.
    pub fehlt: Vec<String>,
}

/// Der Umzugsnachweis: Was aus dem Kanka-Export in der App angekommen ist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Umzugsnachweis {
    pub export: String,
    pub erstellt: Timestamp,
    /// Kanka-Einträge, die laut Zuordnung Artikel werden.
    pub eintraege: usize,
    pub vollstaendig: usize,
    /// Einträge ohne passende Regel; sie kommen nie in die App.
    pub ohne_regel: usize,
    /// Nur die Einträge, bei denen etwas fehlt, nach Kategorie und Titel.
    pub luecken: Vec<Umzugszeile>,
}

impl Umzugsnachweis {
    /// Der Nachweis als Markdown, zum Speichern.
    pub fn als_markdown(&self) -> String {
        let mut w = String::new();
        let _ = writeln!(w, "# Umzugsnachweis Kanka
");
        let _ = writeln!(w, "Erstellt am {} aus `{}`.
", self.erstellt.strftime("%d.%m.%Y um %H:%M UTC"), self.export);
        let _ = writeln!(w, "**{} von {} Einträgen vollständig angekommen.**
", self.vollstaendig, self.eintraege);
        if self.ohne_regel > 0 {
            let _ = writeln!(w, "{} Einträge haben keine Regel in der Zuordnung und kommen nicht in die App.
", self.ohne_regel);
        }
        if self.luecken.is_empty() {
            let _ = writeln!(w, "Es fehlt nichts.");
            return w;
        }
        let _ = writeln!(w, "| Artikel | Kategorie | Was fehlt |\n|---|---|---|");
        for z in &self.luecken {
            let wo = if z.im_papierkorb { " (im Papierkorb)" } else { "" };
            let _ = writeln!(w, "| {}{wo} | {} | {} |", z.titel.replace('|', "\\|"), z.kategorie, z.fehlt.join(", ").replace('|', "\\|"));
        }
        w
    }
}

/// Stand des Imports für die Oberfläche.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Importstand {
    pub aufbau: bool,
    pub zuordnung: bool,
    pub letzter_import: Option<Timestamp>,
    pub export: Option<String>,
    pub artikel: usize,
    pub offen: usize,
    pub bericht: Option<String>,
}

/// Was der Import für Handarbeit festhält, je Abschnitt des Berichts.
#[derive(Default)]
struct Notizen {
    ohne_kategorie: Vec<String>,
    verweise_ohne_ziel: Vec<String>,
    feldverweise_ohne_ziel: Vec<String>,
    umleitungen: Vec<String>,
    weitere_daten: Vec<String>,
    abschnittsorte: Vec<String>,
    bilder_fehlen: Vec<String>,
    felder_ohne_aufbau: BTreeMap<String, usize>,
    unlesbar: Vec<String>,
    ohne_datei: Vec<String>,
    /// Daten aus einem anderen Kalender, in den des Artikels umgerechnet.
    umgerechnet: Vec<String>,
}

/// Ein Kanka-Eintrag, wie er als Artikel aussähe.
struct Vorlage {
    artikel: Artikel,
    /// Ordner unter `artikel`, etwa `Lebewesen/NPC`.
    ordner: PathBuf,
    kategorie: String,
    bilder: Vec<(PathBuf, String)>,
    fingerabdruck: String,
}

struct Ziel {
    kennung: Kennung,
}

/// Alles, was zum Umwandeln eines Eintrags gebraucht wird.
struct Kontext<'a> {
    export: &'a Export,
    zuordnung: &'a Zuordnung,
    aufbau: &'a Aufbau,
    /// Eigene Nummer je Ordner → Nummer über alle Ordner.
    nach_eigener: HashMap<(&'a str, u64), u64>,
    /// Alle Einträge, die zu Artikeln werden, nach Nummer.
    ziele: HashMap<u64, Ziel>,
    /// Kanka-Titel aller Einträge, auch der nicht übernommenen.
    titel: HashMap<u64, String>,
    umleitung: HashMap<u64, u64>,
    /// Der Medienordner des Bereichs, für den Vergleich der Bilder (B-46).
    medien: PathBuf,
    /// Die Kalender der App und des Exports, zum Umrechnen (B-32).
    kalender: Kalenderwerk,
}

/// Die feste Kennung des Artikels zu einem Kanka-Eintrag.
pub fn kennung_fuer(entity: u64) -> Kennung {
    Kennung::parse(&format!("kanka{entity}")).expect("kanka und Ziffern sind eine gültige Kennung")
}

/// Trägt in einem unverändert gebliebenen Artikel nach, wo Kanka-Posts als
/// Beiträge beginnen. Nur Absätze mit gleicher ID und gleichem Text bekommen
/// das Kennzeichen; der Text und der Änderungszeitpunkt bleiben, wie sie sind.
/// Liefert 1, wenn der Artikel etwas bekam.
fn trage_beitraege_nach(pfad: &Path, vorlage: &Artikel) -> Ergebnis<usize> {
    let starts: Vec<&AbsatzId> = vorlage.kopf.absaetze.iter().filter(|(_, x)| x.beitrag).map(|(id, _)| id).collect();
    if starts.is_empty() {
        return Ok(0);
    }
    let mut artikel = Artikel::lies_datei(pfad)?;
    if artikel.kopf.absaetze.values().any(|x| x.beitrag) {
        return Ok(0);
    }
    let mut neu = false;
    for id in starts {
        let text_vorlage = vorlage.absaetze.iter().find(|a| a.id.as_ref() == Some(id)).map(|a| a.text.as_str());
        let passt = artikel.absaetze.iter().any(|a| a.id.as_ref() == Some(id) && Some(a.text.as_str()) == text_vorlage);
        if passt {
            artikel.kopf.absaetze.entry(id.clone()).or_default().beitrag = true;
            neu = true;
        }
    }
    if !neu {
        return Ok(0);
    }
    artikel.raeume_auf();
    ablage::schreibe_atomar(pfad, artikel.schreibe()?.as_bytes())?;
    Ok(1)
}

/// Fingerabdruck eines Artikels ohne seine Zeitstempel. Die Kennzeichen für
/// Beiträge zählen nicht mit: Sie kamen erst später dazu und sollen ältere
/// Importe nicht als geändert erscheinen lassen.
pub fn fingerabdruck(artikel: &Artikel) -> String {
    let mut a = artikel.clone();
    a.kopf.erstellt = Timestamp::UNIX_EPOCH;
    a.kopf.geaendert = Timestamp::UNIX_EPOCH;
    a.kopf.inhalt_geaendert = None;
    for x in a.kopf.absaetze.values_mut() {
        x.beitrag = false;
    }
    a.kopf.absaetze.retain(|_, x| !x.ist_leer());
    let text = a.schreibe().unwrap_or_default();
    Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Fingerabdruck für den Vergleich zweier Fassungen desselben Artikels:
/// Absatz-IDs, die die App neu vergibt, zählen nicht.
fn vergleichsabdruck(artikel: &Artikel) -> String {
    let mut a = artikel.clone();
    a.raeume_auf();
    fingerabdruck(&a)
}

/// Ob zwei Dateien denselben Inhalt haben. Erst die Größe, dann die Bytes.
/// Ob das Bild `a` aus dem Export denselben Inhalt hat wie `b` im
/// Medienordner. In einer verschlüsselten Welt liegt `b` verschlüsselt; es
/// wird dann vor dem Vergleich entschlüsselt (Schritt 4c). Zuerst zählt die
/// Größe, so muss nur bei gleich großen Bildern etwas gelesen werden.
fn gleiche_datei(a: &Path, b: &Path) -> bool {
    let (Ok(x), Ok(y)) = (fs::metadata(a), fs::metadata(b)) else { return false };
    let groesse_b = if crate::krypto::datei_ist_verschluesselt(b) { crate::krypto::klartextgroesse(y.len()) } else { Some(y.len()) };
    if groesse_b != Some(x.len()) {
        return false;
    }
    match (fs::read(a), crate::ablage::lies_bytes(b)) {
        (Ok(roh), Ok(da)) => roh == da,
        _ => false,
    }
}

fn ist_geheim(sicht: Option<&Sicht>) -> bool {
    sicht.is_some_and(|s| *s != Sicht::Alle)
}

/// Die laufende Nummer in einer Absatz-ID, die der Import vergeben hat.
fn kankanummer(id: &AbsatzId) -> Option<u32> {
    id.als_str().strip_prefix("ka").filter(|n| n.len() >= 4 && n.bytes().all(|b| b.is_ascii_digit())).and_then(|n| n.parse().ok())
}

/// Gibt den Absätzen aus Kanka die IDs, die ihr Text in der App schon hat,
/// und hält geheim, was dort geheim ist. Der Import nummeriert die Absätze
/// nur der Reihe nach; kommt in Kanka einer dazu oder fällt einer weg, sagt
/// die Nummer nichts mehr. Darum zählt der Text. Ist ein geheimer Absatz
/// nicht sicher wiederzufinden, bleibt jeder Text geheim, der seiner sein
/// könnte.
fn ordne_absaetze(alt: &Artikel, neu: &mut Artikel) {
    use crate::wiki::schreiben::{bleibt_geheim, ordne_ids, verwandt, wortpaare};
    let teile: Vec<String> = neu.absaetze.iter().map(|x| x.text.clone()).collect();
    let steht_da = |t: &str| teile.iter().any(|x| x.trim() == t.trim());
    let sicht_von = |id: &AbsatzId| alt.kopf.absaetze.get(id).and_then(|x| x.sicht.as_ref()).filter(|s| **s != Sicht::Alle);
    // Was es nur in der App gibt, tauscht seine ID nicht gegen Text aus Kanka.
    let aus_kanka: Vec<Absatz> = alt.absaetze.iter().filter(|x| x.id.as_ref().is_some_and(|id| kankanummer(id).is_some()) || steht_da(&x.text)).cloned().collect();
    let ids = ordne_ids(&aus_kanka, &teile);

    let ist = |x: &&Absatz| x.id.as_ref().and_then(&sicht_von).is_some();
    let geheime: Vec<&str> = alt.absaetze.iter().filter(ist).map(|x| x.text.as_str()).collect();
    let offene: Vec<&str> = alt.absaetze.iter().filter(|x| !ist(x)).map(|x| x.text.as_str()).collect();
    let paare: Vec<_> = teile.iter().map(|t| wortpaare(t)).collect();
    let offene_paare: Vec<_> = offene.iter().map(|t| wortpaare(t)).collect();
    let mut geheim = bleibt_geheim(&teile, &offene, &geheime);
    let verschwunden: Vec<_> = aus_kanka
        .iter()
        .filter(ist)
        .filter(|x| !steht_da(&x.text))
        // Auch in Kanka geheim und nur umgeschrieben: wiedergefunden.
        .filter(|x| !ids.iter().zip(&neu.absaetze).any(|(id, n)| id == &x.id && n.id.as_ref().and_then(|i| neu.kopf.absaetze.get(i)).is_some_and(|a| ist_geheim(a.sicht.as_ref()))))
        .map(|x| wortpaare(&x.text))
        .filter(|p| !paare.iter().zip(&geheim).any(|(t, g)| *g && verwandt(t, p)))
        .collect();
    if !verschwunden.is_empty() {
        for (i, t) in teile.iter().enumerate() {
            let gleich = offene.iter().any(|o| o.trim() == t.trim());
            let aehnlich = offene_paare.iter().any(|o| verwandt(o, &paare[i])) && !verschwunden.iter().any(|p| verwandt(p, &paare[i]));
            geheim[i] |= !gleich && !aehnlich;
        }
    }
    for (g, id) in geheim.iter_mut().zip(&ids) {
        *g |= id.as_ref().and_then(&sicht_von).is_some();
    }
    // Ein neuer Absatz neben einem geheimen, dessen Text sich geändert hat,
    // kann von ihm abgetrennt sein.
    let geteilt = |i: usize| ids[i].is_some() && geheim[i] && !geheime.iter().any(|g| g.trim() == teile[i].trim());
    let daneben: Vec<bool> = (0..teile.len())
        .map(|i| {
            let bekannt = |j: &usize| ids[*j].is_some();
            ids[i].is_none() && ((0..i).rev().find(bekannt).is_some_and(&geteilt) || (i + 1..teile.len()).find(bekannt).is_some_and(&geteilt))
        })
        .collect();
    geheim.iter_mut().zip(daneben).for_each(|(g, d)| *g |= d);

    let mut naechste = alt.absaetze.iter().filter_map(|x| x.id.as_ref()).filter_map(kankanummer).max().unwrap_or(0) + 1;
    let mut angaben = std::mem::take(&mut neu.kopf.absaetze);
    for (i, absatz) in neu.absaetze.iter_mut().enumerate() {
        let mut x = absatz.id.as_ref().and_then(|id| angaben.remove(id)).unwrap_or_default();
        let id = ids[i].clone().unwrap_or_else(|| {
            naechste += 1;
            AbsatzId::parse(&format!("ka{:04}", naechste - 1)).expect("gültige Absatz-ID")
        });
        if geheim[i] && !ist_geheim(x.sicht.as_ref()) {
            // Eine Freigabe an Einzelne gilt nur für den Text, den die
            // Spielleitung kannte.
            let kennt = alt.absaetze.iter().find(|a| a.id.as_ref() == Some(&id)).is_some_and(|a| a.text.trim() == absatz.text.trim() || verwandt(&wortpaare(&a.text), &paare[i]));
            x.sicht = sicht_von(&id).filter(|_| kennt).cloned().or(Some(Sicht::Spielleiter));
        }
        if !x.ist_leer() {
            neu.kopf.absaetze.insert(id.clone(), x);
        }
        absatz.id = Some(id);
    }
}

/// Die Fassung aus Kanka, wie sie nach „Übernehmen“ in der Datei stünde.
///
/// Was in der App festgelegt oder ergänzt ist, bleibt (B-05): Kategorie,
/// Gruppierung, Oberartikel, Stand, Tags, Schlagworte, Alternativnamen,
/// Rahmen, Stammbaum, Kartenverweise, Bildausschnitt und Kalenderregeln,
/// Felder, die Kanka nicht kennt, Beziehungen aus der App und geheime
/// Absätze, die es nur in der App gibt. Ob ein Absatz geheim ist, hängt an
/// seinem Text, nicht an seiner Nummer. Was eine Seite geheim macht, bleibt
/// geheim, auch eine Beziehung, die erst in Kanka geheim wurde (B-06).
pub fn fuehre_zusammen(alt: &Artikel, mut neu: Artikel) -> Artikel {
    let a = &alt.kopf;
    let k = &mut neu.kopf;
    k.typ = a.typ.clone();
    k.unter = a.unter.clone();
    k.uebergeordnet = a.uebergeordnet.clone();
    k.stand = a.stand.clone();
    k.tags = a.tags.clone();
    k.erstellt = a.erstellt;
    k.schlagworte = a.schlagworte.clone();
    k.schlagworte_fest = a.schlagworte_fest;
    k.mitglieder_verbergen = a.mitglieder_verbergen;
    k.zeitlos = a.zeitlos;
    for n in &a.namen {
        if !k.namen.contains(n) {
            k.namen.push(n.clone());
        }
    }
    if a.sicht != Sicht::Alle {
        k.sicht = a.sicht.clone();
    }
    k.rahmen = a.rahmen.clone();
    k.stammbaum = a.stammbaum.clone();
    for (schluessel, wert) in &a.weitere {
        k.weitere.insert(schluessel.clone(), wert.clone());
    }
    if k.bild.is_none() {
        k.bild = a.bild.clone();
    }
    if k.kopfbild.is_none() {
        k.kopfbild = a.kopfbild.clone();
    }
    if k.zeit.is_none() {
        k.zeit = a.zeit.clone();
    }
    for (schluessel, feld) in &a.felder {
        k.felder.entry(schluessel.clone()).or_insert_with(|| feld.clone());
    }
    // „Ehemalig“ kennt Kanka nicht: Der Haken aus der App bleibt.
    crate::artikel::ehemalig::setze(k, crate::artikel::ehemalig::sammle(a));
    // Beziehungen aus der App bleiben; neue aus Kanka kommen dazu, und was
    // Kanka geheim macht, wird auch hier geheim.
    let aus_kanka = std::mem::replace(&mut k.beziehungen, a.beziehungen.clone());
    for b in aus_kanka {
        match k.beziehungen.iter_mut().find(|x| x.art == b.art && x.ziel == b.ziel && x.name == b.name) {
            Some(x) => {
                if ist_geheim(b.sicht.as_ref()) && !ist_geheim(x.sicht.as_ref()) {
                    x.sicht = b.sicht;
                }
            }
            None => k.beziehungen.push(b),
        }
    }
    ordne_absaetze(alt, &mut neu);
    // Geheime Absätze, die Kanka nicht (mehr) kennt, bleiben hinter ihrem
    // Vorgänger stehen.
    let ids: HashSet<AbsatzId> = neu.absaetze.iter().filter_map(|x| x.id.clone()).collect();
    let mut vorgaenger: Option<AbsatzId> = None;
    for absatz in &alt.absaetze {
        let Some(id) = &absatz.id else { continue };
        let geheim = a.absaetze.get(id).is_some_and(|x| ist_geheim(x.sicht.as_ref()));
        if !ids.contains(id) && geheim {
            let stelle = vorgaenger.as_ref().and_then(|v| neu.absaetze.iter().position(|x| x.id.as_ref() == Some(v))).map_or(0, |i| i + 1);
            neu.absaetze.insert(stelle, absatz.clone());
            neu.kopf.absaetze.insert(id.clone(), a.absaetze[id].clone());
        }
        if ids.contains(id) || geheim {
            vorgaenger = Some(id.clone());
        }
    }
    neu
}

/// Was „Übernehmen“ ändern würde, in Worten für die Liste. Steht ein
/// geheimer Absatz so nicht mehr in Kanka, nennt sie das immer: Sein Inhalt
/// kann dort in einen anderen Absatz gewandert sein.
fn unterschiede_zu_kanka(alt: &Artikel, kanka: &Artikel) -> Vec<String> {
    const GEHEIM: &str = "Geheime Absätze";
    let neu = fuehre_zusammen(alt, kanka.clone());
    let mut liste = unterschiede(alt, &neu);
    let vermisst = neu.absaetze.iter().any(|x| {
        let Some(id) = x.id.as_ref().filter(|id| kankanummer(id).is_some()) else { return false };
        ist_geheim(neu.kopf.absaetze.get(id).and_then(|a| a.sicht.as_ref())) && !kanka.absaetze.iter().any(|k| k.text.trim() == x.text.trim())
    });
    if vermisst && !liste.iter().any(|u| u == GEHEIM) {
        liste.retain(|u| u != "Kleinigkeiten");
        liste.push(GEHEIM.into());
    }
    liste
}

/// Was sich zwischen zwei Fassungen unterscheidet, in Worten für die Liste.
pub fn unterschiede(alt: &Artikel, neu: &Artikel) -> Vec<String> {
    let (a, n) = (&alt.kopf, &neu.kopf);
    let mut liste = Vec::new();
    let mut teil = |ja: bool, name: &str| {
        if ja {
            liste.push(name.to_string());
        }
    };
    teil(a.titel != n.titel, "Titel");
    teil(a.sicht != n.sicht, "Sichtbarkeit");
    teil(a.bild != n.bild || a.kopfbild != n.kopfbild, "Bild");
    teil(a.zeit != n.zeit, "Zeit");
    teil(a.felder != n.felder, "Felder");
    teil(a.beziehungen != n.beziehungen, "Beziehungen");
    let teile = |x: &Artikel| -> (Vec<String>, Vec<String>) {
        let erster = x.absaetze.iter().position(|b| b.id.as_ref().is_some_and(|id| x.kopf.absaetze.get(id).is_some_and(|y| y.beitrag))).unwrap_or(x.absaetze.len());
        let text = |v: &[Absatz]| v.iter().map(|b| b.text.trim().to_string()).collect();
        (text(&x.absaetze[..erster]), text(&x.absaetze[erster..]))
    };
    let ((ta, ba), (tn, bn)) = (teile(alt), teile(neu));
    teil(ta != tn, "Text");
    teil(ba != bn, "Beiträge");
    // Verglichen wird der Text: Kommt einer dazu, der vorsichtshalber geheim
    // bleibt, soll die Liste es sagen, auch wenn sich ohnehin „Text“ ändert.
    let geheim = |x: &Artikel| {
        let mut l: Vec<(String, String)> = x
            .absaetze
            .iter()
            .filter_map(|b| {
                let s = x.kopf.absaetze.get(b.id.as_ref()?)?.sicht.as_ref().filter(|s| **s != Sicht::Alle)?;
                Some((b.text.trim().to_string(), format!("{s:?}")))
            })
            .collect();
        l.sort();
        l
    };
    if geheim(alt) != geheim(neu) {
        liste.push("Geheime Absätze".into());
    }
    if liste.is_empty() {
        liste.push("Kleinigkeiten".into());
    }
    liste
}

fn zeitpunkt(wert: &Value) -> Option<Timestamp> {
    let t: Timestamp = wert.as_str()?.parse().ok()?;
    Timestamp::from_second(t.as_second()).ok()
}

/// Ein Kanka-Datum. Ein Jahr 0 gibt es nicht, es wird zum Jahr 1.
fn datum(r: &Value) -> Option<Weltdatum> {
    let jahr = i32::try_from(r["year"].as_i64()?).ok()?;
    let jahr = if jahr == 0 { 1 } else { jahr };
    let klein = |w: &Value| w.as_u64().and_then(|z| u16::try_from(z).ok()).filter(|z| *z >= 1);
    Some(match (klein(&r["month"]), klein(&r["day"])) {
        (Some(m), Some(t)) => Weltdatum::tag(jahr, m, t),
        (Some(m), None) => Weltdatum::monat(jahr, m),
        _ => Weltdatum::jahr(jahr),
    })
}

/// Zu welchem Ordner eine Nummer gehört, die unter diesem Schlüssel steht.
/// `None`: Es ist die Nummer über alle Ordner.
fn ordner_der_nummer(schluessel: &str) -> Option<&'static str> {
    match schluessel {
        "race_id" => Some("races"),
        "family_id" => Some("families"),
        "organisation_id" => Some("organisations"),
        "location_id" => Some("locations"),
        "calendar_id" => Some("calendars"),
        _ => None,
    }
}

/// Alle Werte unter einem Pfad wie `character_races[].race_id`, je mit dem
/// Listeneintrag, in dem sie stehen (für Rolle und Sichtbarkeit).
fn werte<'a>(wurzel: &'a Value, pfad: &str) -> Vec<(&'a Value, Option<&'a Value>)> {
    let mut stand: Vec<(&Value, Option<&Value>)> = vec![(wurzel, None)];
    for teil in pfad.split('.') {
        let (name, liste) = match teil.strip_suffix("[]") {
            Some(n) => (n, true),
            None => (teil, false),
        };
        let mut naechste = Vec::new();
        for (w, element) in stand {
            let unter = &w[name];
            if liste {
                naechste.extend(unter.as_array().into_iter().flatten().map(|x| (x, Some(x))));
            } else if !unter.is_null() {
                naechste.push((unter, element));
            }
        }
        stand = naechste;
    }
    stand
}

impl<'a> Kontext<'a> {
    fn neu(export: &'a Export, zuordnung: &'a Zuordnung, aufbau: &'a Aufbau, medien: PathBuf, app_kalender: Vec<Kalender>, notizen: &mut Notizen) -> Self {
        let mut k = Kontext {
            export,
            zuordnung,
            aufbau,
            nach_eigener: HashMap::new(),
            ziele: HashMap::new(),
            titel: HashMap::new(),
            umleitung: HashMap::new(),
            medien,
            kalender: Kalenderwerk::default(),
        };
        // Die Regeln der App gehen vor; Kalender, die es dort noch nicht
        // gibt, kommen aus dem Export.
        let mut kalender = app_kalender;
        for e in export.im_modul("calendars") {
            let Some(entity) = e.entity_id() else { continue };
            let kennung = kennung_fuer(entity);
            if kalender.iter().any(|x| x.kennung.as_ref() == Some(&kennung)) || !ist_kanka_kalender(&e.roh) {
                continue;
            }
            kalender.push(Kalender::neu(Some(kennung), klartext(e.name()), Kalenderregeln::aus_kanka(&e.roh)));
        }
        k.kalender = Kalenderwerk::neu(kalender);
        for e in &export.eintraege {
            let Some(entity) = e.entity_id() else { continue };
            if let Some(eigene) = e.eigene_id() {
                k.nach_eigener.insert((e.modul.as_str(), eigene), entity);
            }
            let titel = k.titel_von(e);
            k.titel.insert(entity, titel);
            if k.kategorie_fuer(e).is_some() {
                k.ziele.insert(entity, Ziel { kennung: kennung_fuer(entity) });
            }
        }
        for u in &zuordnung.umbenennungen {
            if !export.im_modul(&u.modul).any(|e| klartext(e.name()).eq_ignore_ascii_case(u.von.trim())) {
                notizen.umleitungen.push(format!("Umbenennung „{}“ in „{}“ ({}): kein passender Eintrag gefunden.", u.von, u.nach, modulname(&u.modul)));
            }
        }
        for u in &zuordnung.umleitungen {
            let finde = |name: &str| {
                export.im_modul(&u.modul).filter(|e| klartext(e.name()).eq_ignore_ascii_case(name.trim())).filter_map(Eintrag::entity_id).collect::<Vec<_>>()
            };
            match (finde(&u.von).as_slice(), finde(&u.nach).as_slice()) {
                ([von], [nach]) => {
                    k.umleitung.insert(*von, *nach);
                }
                (von, nach) => notizen.umleitungen.push(format!(
                    "„{}“ nach „{}“ ({}): {} und {} passende Einträge gefunden, nötig ist je genau einer.",
                    u.von,
                    u.nach,
                    modulname(&u.modul),
                    von.len(),
                    nach.len()
                )),
            }
        }
        k
    }

    /// Der Titel eines Eintrags, nach der Umbenennungsliste.
    fn titel_von(&self, e: &Eintrag) -> String {
        let titel = klartext(e.name());
        self.zuordnung.neuer_titel(&e.modul, &titel).map(str::to_string).unwrap_or(titel)
    }

    fn kategorie_fuer(&self, e: &Eintrag) -> Option<(&'a Regel, &'a Kategorie)> {
        let regel = self.zuordnung.fuer(&e.modul, e.typ(), e.name())?;
        Some((regel, self.aufbau.kategorie_namens(&regel.kategorie)?))
    }

    /// Wohin ein Verweis auf diese Nummer zeigt, nach der Umleitungsliste.
    fn ziel(&self, entity: u64) -> Option<&Ziel> {
        self.ziele.get(self.umleitung.get(&entity).unwrap_or(&entity))
    }

    fn nummer(&self, schluessel: &str, wert: u64) -> u64 {
        match ordner_der_nummer(schluessel) {
            Some(ordner) => self.nach_eigener.get(&(ordner, wert)).copied().unwrap_or(0),
            None => wert,
        }
    }

    fn bild_aus_galerie(&self, uuid: &str) -> Result<(PathBuf, String), String> {
        let g = self.export.galerie.get(uuid).ok_or_else(|| format!("Galeriebild {uuid} steht nicht in der Galerie"))?;
        if g.datei.is_none() {
            return Err(format!("Die Datei zum Galeriebild „{}“ fehlt im Export", g.name));
        }
        let datei = format!("{uuid}.{}", g.endung);
        let quelle = self.export.wurzel.join("gallery").join(&datei);
        let ziel = self.freier_bildname(&quelle, &format!("{MEDIEN}/{datei}"));
        Ok((quelle, ziel))
    }

    fn altbild(&self, pfad: &str) -> Result<(PathBuf, String), String> {
        let pfad = pfad.trim_start_matches('/');
        if !self.export.altbilder.contains_key(pfad) {
            return Err(format!("Das Bild {pfad} fehlt im Export"));
        }
        let quelle = self.export.wurzel.join(pfad);
        let ziel = self.freier_bildname(&quelle, &format!("{MEDIEN}/{pfad}"));
        Ok((quelle, ziel))
    }

    /// Wo ein Bild aus Kanka im Medienordner liegt. Liegt dort unter dem Namen
    /// schon ein anderes Bild, bekommt das neue einen eigenen Namen mit einem
    /// Stück seines Fingerabdrucks (B-46). Das alte bleibt für den Artikel,
    /// bis die Kanka-Fassung übernommen wird.
    fn freier_bildname(&self, quelle: &Path, ziel: &str) -> String {
        let vorhanden = self.medien.join(ziel);
        if !vorhanden.is_file() || gleiche_datei(quelle, &vorhanden) {
            return ziel.to_string();
        }
        let Ok(inhalt) = fs::read(quelle) else { return ziel.to_string() };
        let abdruck: String = Sha256::digest(&inhalt).iter().take(4).map(|b| format!("{b:02x}")).collect();
        let (stamm, endung) = match ziel.rsplit_once('.') {
            Some((s, e)) if !s.ends_with('/') => (s, format!(".{e}")),
            _ => (ziel, String::new()),
        };
        format!("{stamm}-{abdruck}{endung}")
    }

    /// Wandelt einen Eintrag in einen Artikel. `None` heißt: Er wird nicht übernommen.
    fn wandle(&self, e: &Eintrag, notizen: &mut Notizen) -> Option<Vorlage> {
        let entity = e.entity_id()?;
        let titel = self.titel_von(e);
        let wer = format!("{titel} ({})", modulname(&e.modul));
        let Some((regel, kategorie)) = self.kategorie_fuer(e) else {
            notizen.ohne_kategorie.push(wer);
            return None;
        };
        let mut a = Artikel::neu(titel.clone(), kategorie.kennung.clone());
        let k = &mut a.kopf;
        k.id = kennung_fuer(entity);
        k.unter = Some(kategorie.unter_heute(&regel.unter).to_string()).filter(|u| !u.trim().is_empty());
        k.sicht = if e.privat() { Sicht::Spielleiter } else { Sicht::Alle };
        k.stand = self.aufbau.start_stand.clone().or_else(|| self.aufbau.staende.first().cloned());
        k.uebergeordnet = e.entity()["parent_id"].as_u64().and_then(|p| self.ziele.get(&p)).map(|z| z.kennung.clone());
        if let Some(t) = zeitpunkt(&e.entity()["created_at"]) {
            k.erstellt = t;
        }
        if let Some(t) = zeitpunkt(&e.entity()["updated_at"]).or_else(|| zeitpunkt(&e.entity()["created_at"])) {
            k.geaendert = t;
        }

        let mut herkunft = Map::new();
        herkunft.insert("entity".into(), json!(entity));
        herkunft.insert("ordner".into(), json!(e.modul));
        if let Some(n) = e.eigene_id() {
            herkunft.insert("nummer".into(), json!(n));
        }

        // Bilder.
        let mut bilder = Vec::new();
        let mut bild = |uuid: Option<&str>, pfad: Option<&str>, notizen: &mut Notizen| -> Option<String> {
            let ergebnis = match (uuid, pfad) {
                (Some(u), _) => self.bild_aus_galerie(u),
                (None, Some(p)) => self.altbild(p),
                (None, None) => return None,
            };
            match ergebnis {
                Ok((quelle, ziel)) => {
                    bilder.push((quelle, ziel.clone()));
                    Some(ziel)
                }
                Err(grund) => {
                    notizen.bilder_fehlen.push(format!("{wer}: {grund}"));
                    None
                }
            }
        };
        let ent = e.entity();
        k.bild = bild(ent["image_uuid"].as_str(), ent["image_path"].as_str(), notizen);
        k.kopfbild = bild(ent["header_uuid"].as_str(), ent["header_image"].as_str(), notizen);
        if let (Some(x), Some(y)) = (ent["focus_x"].as_f64(), ent["focus_y"].as_f64()) {
            herkunft.insert("bildmitte".into(), json!({ "x": x, "y": y }));
        }

        // Zeit aus den Kalenderdaten.
        let mut von = None;
        let mut bis = None;
        let mut kal_von = None;
        let mut kal_bis = None;
        let mut weitere_daten = Vec::new();
        for r in ent["reminders"].as_array().into_iter().flatten() {
            let Some(d) = datum(r) else { continue };
            let typ = r["type_id"].as_u64();
            let kal = r["calendar_id"].as_u64().map(|c| self.nummer("calendar_id", c)).and_then(|c| self.ziele.get(&c)).map(|z| z.kennung.clone());
            let passt = match typ {
                Some(GEBURT | GRUENDUNG) if von.is_none() => {
                    von = Some(d);
                    kal_von = kal.clone();
                    true
                }
                Some(TOD) if bis.is_none() => {
                    bis = Some(d);
                    kal_bis = kal.clone();
                    true
                }
                None if e.modul == "events" && von.is_none() => {
                    von = Some(d);
                    kal_von = kal.clone();
                    true
                }
                _ => false,
            };
            if !passt {
                let anmerkung = r["comment"].as_str().map(klartext).filter(|c| !c.is_empty());
                weitere_daten.push(json!({ "datum": d.to_string(), "art": typ, "anmerkung": anmerkung }));
            }
        }
        // Stammen Beginn und Ende aus verschiedenen Kalendern, wird das Ende
        // in den Kalender des Beginns umgerechnet. Das Kanka-Datum bleibt
        // unter herkunft stehen. Lässt es sich nicht umrechnen, steht es nur
        // dort, und der Bericht nennt es (B-32).
        let kalender = kal_von.clone().or_else(|| kal_bis.clone());
        if let (Some(d), Some(kv), Some(kb)) = (bis, &kal_von, &kal_bis)
            && kv != kb
        {
            let name = |k: &Kennung| self.kalender.finde(k).map_or_else(|| k.to_string(), |x| x.name.clone());
            let umgerechnet = self.kalender.finde(kb).zip(self.kalender.finde(kv)).and_then(|(q, z)| {
                let t = q.tageszahl(&d).ok()?;
                let neu = z.datum(t)?;
                Some(match genauigkeit(&d) {
                    0 => Weltdatum { monat: None, tag: None, ..neu },
                    1 => Weltdatum { tag: None, ..neu },
                    _ => neu,
                })
            });
            weitere_daten.push(json!({ "datum": d.to_string(), "art": TOD, "kalender": kb.to_string(), "anmerkung": "Ende in einem anderen Kalender als der Beginn" }));
            match umgerechnet {
                Some(u) => {
                    notizen.umgerechnet.push(format!("{wer}: Ende {d} ({}) umgerechnet in {} ({})", name(kb), u, name(kv)));
                    bis = Some(u);
                }
                None => {
                    notizen.umgerechnet.push(format!("{wer}: Ende {d} ({}) ließ sich nicht in {} umrechnen und steht nur unter herkunft", name(kb), name(kv)));
                    bis = None;
                }
            }
        }
        if von.is_some() || bis.is_some() {
            k.zeit = Some(Zeitraum { von, bis, kalender });
        }
        if !weitere_daten.is_empty() {
            notizen.weitere_daten.push(format!("{wer}: {} weitere Kalenderdaten, abgelegt unter herkunft", weitere_daten.len()));
            herkunft.insert("kalenderdaten".into(), Value::Array(weitere_daten));
        }

        // Felder nach der Zuordnung.
        for regel in self.zuordnung.felder.iter().filter(|r| r.modul == e.modul) {
            let def = kategorie.felder.iter().find(|f| f.kennung == regel.feld);
            if def.is_none() {
                *notizen.felder_ohne_aufbau.entry(format!("{} in {}", regel.feld, kategorie.name)).or_default() += 1;
            }
            let verweis = def.is_some_and(|d| d.art == Feldart::Verweis);
            let schluessel = regel.kanka.rsplit('.').next().unwrap_or("");
            let mut angaben = Vec::new();
            for (w, element) in werte(&e.roh, &regel.kanka) {
                let wert = if verweis {
                    let Some(nr) = w.as_u64() else { continue };
                    match self.ziel(self.nummer(schluessel, nr)) {
                        Some(z) => z.kennung.to_string(),
                        None => {
                            notizen.feldverweise_ohne_ziel.push(format!("{wer}: Feld {} zeigt auf Nummer {nr}", regel.feld));
                            continue;
                        }
                    }
                } else {
                    match w {
                        Value::String(s) => klartext(s),
                        Value::Number(n) => n.to_string(),
                        _ => continue,
                    }
                };
                if wert.is_empty() {
                    continue;
                }
                let rolle = element.and_then(|x| x["role"].as_str()).map(klartext).filter(|r| !r.is_empty());
                let sicht = element.filter(|x| geheim(&x["is_private"])).map(|_| Sicht::Spielleiter);
                angaben.push(Angabe { wert: Wert::Text(wert), zeit: None, sicht, rolle, ehemalig: false });
            }
            if angaben.is_empty() {
                continue;
            }
            let schlicht = angaben.iter().all(|a| a.rolle.is_none() && a.sicht.is_none());
            let feld = match (def.is_some_and(|d| d.mehrfach), schlicht) {
                (_, false) => Feld::Angaben(angaben),
                (true, true) => Feld::Einfach(Wert::Liste(angaben.into_iter().map(|a| match a.wert {
                    Wert::Text(t) => t,
                    _ => String::new(),
                }).collect())),
                (false, true) => Feld::Einfach(angaben.swap_remove(0).wert),
            };
            k.felder.insert(regel.feld.clone(), feld);
        }
        if let Some(nr) = e.status()
            && let Some(st) = self.zuordnung.status_fuer(&e.modul, nr, Some(&regel.unter))
        {
            k.felder.insert(st.feld.clone(), Feld::Einfach(Wert::Text(st.wert.clone())));
        }

        // Beziehungen.
        for r in ent["relationships"].as_array().into_iter().flatten() {
            let Some(ziel) = r["target_id"].as_u64().and_then(|t| self.ziel(t)) else {
                notizen.feldverweise_ohne_ziel.push(format!("{wer}: Beziehung ohne Ziel"));
                continue;
            };
            let sicht = (sichtnummer(&r["visibility_id"]).is_some_and(|v| v != 1) || geheim(&r["is_private"])).then_some(Sicht::Spielleiter);
            k.beziehungen.push(Beziehung {
                art: "eigenes".into(),
                ziel: ziel.kennung.clone(),
                name: r["relation"].as_str().map(klartext).filter(|n| !n.is_empty()),
                zeit: None,
                sicht,
            });
        }

        // Text und Unterabschnitte.
        let mut verlinkt: HashSet<u64> = HashSet::new();
        let mut bloecke: Vec<(String, bool)> = Vec::new();
        let mut beitraege: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        let mut verweis_ohne_ziel = Vec::new();
        {
            let mut wandle_text = |html_text: &str, geheim: bool, bloecke: &mut Vec<(String, bool)>| {
                let mut link = |v: &Verweis| -> String {
                    let name = v.anzeige.as_deref().map(klartext).filter(|n| !n.is_empty()).or_else(|| self.titel.get(&v.id).cloned()).unwrap_or_default();
                    match self.ziel(v.id) {
                        None => {
                            verweis_ohne_ziel.push(format!("[{}:{}] „{}“", v.art, v.id, name));
                            maskiere(&name)
                        }
                        Some(z) => {
                            let ziel_nr = self.umleitung.get(&v.id).copied().unwrap_or(v.id);
                            if verlinkt.insert(ziel_nr) {
                                format!("[{}](artikel:{})", maskiere(&name), z.kennung)
                            } else {
                                maskiere(&name)
                            }
                        }
                    }
                };
                bloecke.extend(markdown::zu_markdown(html_text, &mut link).into_iter().map(|b| (b, geheim)));
            };
            wandle_text(e.text(), false, &mut bloecke);
            let mut orte = Vec::new();
            for p in e.abschnitte() {
                let geheim = p.sichtbarkeit.is_some_and(|s| s != 1);
                let name = klartext(p.name);
                let start = bloecke.len();
                if !name.is_empty() {
                    bloecke.push((format!("## {}", maskiere(&name)), geheim));
                }
                wandle_text(p.text, geheim, &mut bloecke);
                // Jeder Kanka-Post ist ein Beitrag, der mit seinem ersten Absatz beginnt.
                if bloecke.len() > start {
                    beitraege.insert(start);
                }
            }
            for p in ent["posts"].as_array().into_iter().flatten() {
                if let Some(ort) = p["location_id"].as_u64().map(|o| self.nummer("location_id", o)).and_then(|o| self.ziele.get(&o)) {
                    orte.push(json!({ "abschnitt": klartext(p["name"].as_str().unwrap_or("")), "ort": ort.kennung.to_string() }));
                }
            }
            if !orte.is_empty() {
                notizen.abschnittsorte.push(format!("{wer}: {} Unterabschnitte mit Ort", orte.len()));
                herkunft.insert("abschnittsorte".into(), Value::Array(orte));
            }
        }
        for v in verweis_ohne_ziel {
            notizen.verweise_ohne_ziel.push(format!("{wer}: {v}"));
        }
        for (i, (text, geheim)) in bloecke.into_iter().enumerate() {
            let id = AbsatzId::parse(&format!("ka{:04}", i + 1)).expect("gültige Absatz-ID");
            if geheim || beitraege.contains(&i) {
                let sicht = geheim.then_some(Sicht::Spielleiter);
                k.absaetze.insert(id.clone(), AbsatzAngaben { sicht, zeit: None, beitrag: beitraege.contains(&i) });
            }
            a.absaetze.push(Absatz { id: Some(id), text });
        }

        // Besondere Daten von Kalendern, Zeitleisten und Karten.
        if MIT_DATEN.contains(&e.modul.as_str()) {
            let mut daten = e.roh.as_object().cloned().unwrap_or_default();
            daten.remove("entity");
            let roh = serde_json::to_string(&daten).unwrap_or_default();
            for (uuid, g) in self.export.galerie.iter().filter(|(u, g)| !g.ordner && roh.contains(u.as_str())) {
                match self.bild_aus_galerie(uuid) {
                    Ok(b) => bilder.push(b),
                    Err(grund) => notizen.bilder_fehlen.push(format!("{wer}: {grund} ({})", g.name)),
                }
            }
            a.kopf.herkunft.insert("kanka".into(), Value::Object(herkunft));
            a.kopf.herkunft.insert("daten".into(), Value::Object(daten));
        } else {
            a.kopf.herkunft.insert("kanka".into(), Value::Object(herkunft));
        }

        let mut ordner = PathBuf::from(dateiname(&kategorie.name));
        if let Some(u) = &a.kopf.unter {
            ordner.push(dateiname(u));
        }
        let fingerabdruck = fingerabdruck(&a);
        Some(Vorlage { artikel: a, ordner, kategorie: kategorie.name.clone(), bilder, fingerabdruck })
    }
}

fn relativ(bereich: &Arbeitsbereich, pfad: &Path) -> String {
    pfad.strip_prefix(&bereich.ordner).unwrap_or(pfad).components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

fn lies_json<T: for<'de> Deserialize<'de> + Default>(datei: &Path) -> Ergebnis<T> {
    if !datei.is_file() {
        return Ok(T::default());
    }
    serde_json::from_str(&ablage::lies_text(datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei.to_path_buf(), grund: e.to_string() })
}

fn schreibe_json<T: Serialize>(datei: &Path, wert: &T) -> Ergebnis<()> {
    let text = serde_json::to_string_pretty(wert).expect("immer als JSON schreibbar");
    ablage::schreibe_atomar(datei, text.as_bytes())
}

impl Arbeitsbereich {
    pub fn kanka_ordner(&self) -> PathBuf {
        self.ordner.join(ORDNER)
    }

    pub fn medien_ordner(&self) -> PathBuf {
        self.ordner.join("medien")
    }

    /// Die Zuordnung für den Kanka-Import, falls schon hinterlegt.
    pub fn kanka_zuordnung(&self) -> Ergebnis<Option<Zuordnung>> {
        let datei = self.kanka_ordner().join(ZUORDNUNG);
        if !datei.is_file() {
            return Ok(None);
        }
        Zuordnung::aus_toml(&ablage::lies_text(&datei)?).map(Some).map_err(|e| Fehler::ZuordnungUngueltig(e.to_string()))
    }

    /// Hinterlegt die Zuordnung, wenn sie lesbar ist.
    pub fn speichere_kanka_zuordnung(&self, text: &str) -> Ergebnis<()> {
        Zuordnung::aus_toml(text).map_err(|e| Fehler::ZuordnungUngueltig(e.to_string()))?;
        ablage::schreibe_atomar(&self.kanka_ordner().join(ZUORDNUNG), text.as_bytes())
    }

    fn kanka_stand_lesen(&self) -> Ergebnis<Stand> {
        lies_json(&self.kanka_ordner().join(STAND))
    }

    pub fn kanka_pruefliste(&self) -> Ergebnis<Vec<Prueffall>> {
        lies_json(&self.kanka_ordner().join(PRUEFLISTE))
    }

    pub fn kanka_importstand(&self) -> Ergebnis<Importstand> {
        let stand = self.kanka_stand_lesen()?;
        let bericht = self.kanka_ordner().join(BERICHT);
        Ok(Importstand {
            aufbau: !self.aufbau()?.kategorien.is_empty(),
            zuordnung: self.kanka_ordner().join(ZUORDNUNG).is_file(),
            letzter_import: stand.letzter_import,
            export: stand.export,
            artikel: stand.eintraege.len(),
            offen: self.kanka_pruefliste()?.len(),
            bericht: bericht.is_file().then(|| bericht.to_string_lossy().into_owned()),
        })
    }

    /// Alle Artikel des Bereichs nach Kennung. Unlesbare stehen in `unlesbar`.
    fn artikelverzeichnis(&self, unlesbar: &mut Vec<String>) -> HashMap<String, PathBuf> {
        self.artikelverzeichnis_mit(unlesbar, &mut Vec::new())
    }

    /// Wie [`Self::artikelverzeichnis`], sammelt dabei die Kalender.
    fn artikelverzeichnis_mit(&self, unlesbar: &mut Vec<String>, kalender: &mut Vec<Kalender>) -> HashMap<String, PathBuf> {
        let mut aus = HashMap::new();
        let mut stapel = vec![self.artikel_ordner()];
        while let Some(ordner) = stapel.pop() {
            for e in fs::read_dir(&ordner).into_iter().flatten().flatten() {
                let pfad = e.path();
                if pfad.is_dir() {
                    stapel.push(pfad);
                } else if pfad.extension().is_some_and(|x| x.eq_ignore_ascii_case("md")) {
                    match Artikel::lies_datei(&pfad) {
                        Ok(a) => {
                            if let Some(regeln) = Kalenderregeln::aus_kopf(&a.kopf.weitere, &a.kopf.herkunft) {
                                kalender.push(Kalender::neu(Some(a.kopf.id.clone()), a.kopf.titel.clone(), regeln));
                            }
                            aus.insert(a.kopf.id.to_string(), pfad);
                        }
                        Err(f) => unlesbar.push(format!("{}: {f}", relativ(self, &pfad))),
                    }
                }
            }
        }
        aus
    }

    /// Liest einen Kanka-Export in diesen Arbeitsbereich ein. Der Aufbau des
    /// Bereichs und die hinterlegte Zuordnung bestimmen, was wohin kommt.
    pub fn importiere_kanka(&self, export: &Export, abbruch: &AtomicBool, fortschritt: &mut dyn FnMut(Phase, u64, u64)) -> Ergebnis<Importergebnis> {
        let aufbau = self.aufbau()?;
        if aufbau.kategorien.is_empty() {
            return Err(Fehler::KankaVorbereitung("der Aufbau mit den Kategorien"));
        }
        let zuordnung = self.kanka_zuordnung()?.ok_or(Fehler::KankaVorbereitung("die Zuordnung"))?;
        let mut notizen = Notizen::default();
        let mut app_kalender = Vec::new();
        let verzeichnis = self.artikelverzeichnis_mit(&mut notizen.unlesbar, &mut app_kalender);
        let kontext = Kontext::neu(export, &zuordnung, &aufbau, self.medien_ordner(), app_kalender, &mut notizen);
        let mut stand = self.kanka_stand_lesen()?;
        stand.formatversion = FORMATVERSION;
        let kanka = self.kanka_ordner();
        // Die neuen Fassungen entstehen erst neben der alten Prüfliste. Bricht
        // der Import ab, bleibt die alte vollständig nutzbar (B-36).
        let neu_ordner = kanka.join(NEU_WERDEND);
        if neu_ordner.is_dir() {
            crate::platte::remove_dir_all(&neu_ordner).map_err(Fehler::datei(&neu_ordner))?;
        }
        let mut pruefliste: Vec<Prueffall> = Vec::new();
        let mut ergebnis = Importergebnis::default();
        let mut bilder: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut gesehen: HashSet<String> = HashSet::new();

        let gesamt = export.eintraege.len() as u64;
        for (i, e) in export.eintraege.iter().enumerate() {
            if abbruch.load(Ordering::Relaxed) {
                return Err(Fehler::Abgebrochen);
            }
            fortschritt(Phase::Umwandeln, i as u64, gesamt);
            if e.entity_id().is_none() || e.vorlage() {
                ergebnis.uebersprungen += 1;
                continue;
            }
            let Some(mut v) = kontext.wandle(e, &mut notizen) else {
                ergebnis.uebersprungen += 1;
                continue;
            };
            for (quelle, ziel) in v.bilder.drain(..) {
                bilder.insert(ziel, quelle);
            }
            let kennung = v.artikel.kopf.id.to_string();
            gesehen.insert(kennung.clone());
            let zahlen = ergebnis.je_kategorie.entry(v.kategorie.clone()).or_default();
            let vorhanden = verzeichnis.get(&kennung);
            let merk = stand.eintraege.get(&kennung);
            if merk.is_some_and(|m| m.fingerabdruck == v.fingerabdruck) {
                if let Some(pfad) = vorhanden {
                    ergebnis.beitraege_nachgetragen += trage_beitraege_nach(pfad, &v.artikel)?;
                }
                zahlen.unveraendert += 1;
                ergebnis.unveraendert += 1;
                if let Some(m) = stand.eintraege.get_mut(&kennung) {
                    m.entfernt_behalten = false;
                }
                continue;
            }
            match (vorhanden, merk) {
                (None, None) => {
                    let ordner = self.artikel_ordner().join(&v.ordner);
                    crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
                    let pfad = freier_pfad(&ordner, &dateiname(&v.artikel.kopf.titel), "md");
                    v.artikel.speichere_datei(&pfad)?;
                    stand.eintraege.insert(kennung, Merk { fingerabdruck: v.fingerabdruck, entfernt_behalten: false });
                    zahlen.neu += 1;
                    ergebnis.neu += 1;
                }
                (Some(pfad), None) if Artikel::lies_datei(pfad).map(|a| fingerabdruck(&a)).ok().as_deref() == Some(&v.fingerabdruck) => {
                    // Schon da und gleich, nur der Stand fehlte.
                    ergebnis.beitraege_nachgetragen += trage_beitraege_nach(pfad, &v.artikel)?;
                    stand.eintraege.insert(kennung, Merk { fingerabdruck: v.fingerabdruck, entfernt_behalten: false });
                    zahlen.unveraendert += 1;
                    ergebnis.unveraendert += 1;
                }
                (vorhanden, _) => {
                    let alt = vorhanden.and_then(|p| Artikel::lies_datei(p).ok());
                    // Was die Übernahme ergäbe, gleicht der App-Fassung aufs Haar:
                    // Dann bleibt still die App-Fassung, und nichts wird gefragt.
                    if let Some(a) = &alt
                        && vergleichsabdruck(&fuehre_zusammen(a, v.artikel.clone())) == vergleichsabdruck(a)
                    {
                        stand.eintraege.insert(kennung, Merk { fingerabdruck: v.fingerabdruck, entfernt_behalten: false });
                        zahlen.unveraendert += 1;
                        ergebnis.unveraendert += 1;
                        ergebnis.gleich_geblieben += 1;
                        continue;
                    }
                    let hier_geaendert = match (&alt, merk) {
                        (Some(a), Some(m)) => fingerabdruck(a) != m.fingerabdruck,
                        (Some(_), None) => true,
                        _ => false,
                    };
                    let unterschiede = match &alt {
                        Some(a) => unterschiede_zu_kanka(a, &v.artikel),
                        None => vec!["In der App nicht mehr da".into()],
                    };
                    ablage::schreibe_atomar(&neu_ordner.join(format!("{kennung}.md")), v.artikel.schreibe()?.as_bytes())?;
                    pruefliste.push(Prueffall {
                        kennung,
                        titel: v.artikel.kopf.titel.clone(),
                        kategorie: v.kategorie.clone(),
                        art: Fallart::Aenderung,
                        datei: vorhanden.map(|p| relativ(self, p)),
                        fingerabdruck: Some(v.fingerabdruck),
                        hier_geaendert,
                        unterschiede,
                    });
                    zahlen.zur_pruefung += 1;
                    ergebnis.geaendert += 1;
                }
            }
        }

        // In Kanka verschwunden.
        for (kennung, merk) in &stand.eintraege {
            if gesehen.contains(kennung) || merk.entfernt_behalten {
                continue;
            }
            let Some(pfad) = verzeichnis.get(kennung) else { continue };
            let artikel = Artikel::lies_datei(pfad).ok();
            pruefliste.push(Prueffall {
                kennung: kennung.clone(),
                titel: artikel.as_ref().map(|a| a.kopf.titel.clone()).unwrap_or_else(|| kennung.clone()),
                kategorie: artikel.and_then(|a| aufbau.kategorie(&a.kopf.typ).map(|k| k.name.clone())).unwrap_or_default(),
                art: Fallart::Entfernung,
                datei: Some(relativ(self, pfad)),
                fingerabdruck: None,
                hier_geaendert: false,
                unterschiede: vec!["In Kanka entfernt".into()],
            });
            ergebnis.entfernt += 1;
        }
        // Weder in Kanka noch in der App: vergessen.
        stand.eintraege.retain(|k, _| gesehen.contains(k) || verzeichnis.contains_key(k));

        // Bilder.
        let medien = self.medien_ordner();
        let anzahl = bilder.len() as u64;
        for (i, (ziel, quelle)) in bilder.iter().enumerate() {
            if abbruch.load(Ordering::Relaxed) {
                return Err(Fehler::Abgebrochen);
            }
            fortschritt(Phase::Bilder, i as u64, anzahl);
            let ziel = medien.join(ziel);
            if ziel.is_file() {
                ergebnis.bilder_vorhanden += 1;
                continue;
            }
            if let Some(ordner) = ziel.parent() {
                crate::platte::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
            }
            ablage::uebernimm(quelle, &ziel, ablage::Zustand::WieAmPlatz)?;
            ergebnis.bilder_kopiert += 1;
        }

        fortschritt(Phase::Schreiben, 0, 1);
        // Erst jetzt ersetzt die neue Prüfliste die alte.
        let alte_fassungen = kanka.join(NEU);
        if alte_fassungen.is_dir() {
            crate::platte::remove_dir_all(&alte_fassungen).map_err(Fehler::datei(&alte_fassungen))?;
        }
        if neu_ordner.is_dir() {
            crate::platte::rename(&neu_ordner, &alte_fassungen).map_err(Fehler::datei(&neu_ordner))?;
        }
        pruefliste.sort_by(|a, b| a.kategorie.cmp(&b.kategorie).then_with(|| a.titel.to_lowercase().cmp(&b.titel.to_lowercase())));
        stand.letzter_import = Some(crate::artikel::kopf::jetzt());
        stand.export = Some(export.wurzel.to_string_lossy().into_owned());
        schreibe_json(&kanka.join(STAND), &stand)?;
        schreibe_json(&kanka.join(PRUEFLISTE), &pruefliste)?;
        ergebnis.bericht = kanka.join(BERICHT);
        ergebnis.handarbeit = notizen.anzahl();
        let bericht = bericht(&ergebnis, &notizen, export, &pruefliste);
        ablage::schreibe_atomar(&ergebnis.bericht, bericht.as_bytes())?;
        fortschritt(Phase::Schreiben, 1, 1);
        Ok(ergebnis)
    }

    /// Wo der Artikel mit dieser Kennung jetzt liegt. Der Pfad der Prüfliste
    /// ist nur ein Hinweis: Wurde der Artikel inzwischen verschoben, wird er
    /// über seine Kennung gesucht (B-08).
    fn finde_artikel(&self, kennung: &str, hinweis: Option<&str>) -> Option<PathBuf> {
        if let Some(p) = hinweis.map(|d| self.ordner.join(d)).filter(|p| p.is_file())
            && Artikel::lies_datei(&p).is_ok_and(|a| a.kopf.id.als_str() == kennung)
        {
            return Some(p);
        }
        let mut unlesbar = Vec::new();
        self.artikelverzeichnis(&mut unlesbar).remove(kennung)
    }

    /// Die App-Fassung eines Punkts der Prüfliste und, bei einer Änderung,
    /// was nach „Übernehmen“ in der Datei stünde.
    pub fn kanka_fassungen(&self, kennung: &str) -> Ergebnis<(Prueffall, Option<Artikel>, Option<Artikel>)> {
        let fall = self.kanka_pruefliste()?.into_iter().find(|f| f.kennung == kennung).ok_or(Fehler::PrueffallFehlt)?;
        let alt = self.finde_artikel(kennung, fall.datei.as_deref()).map(|p| Artikel::lies_datei(&p)).transpose()?;
        let neu = match fall.art {
            Fallart::Aenderung => {
                let neu = Artikel::lies_datei(&self.kanka_ordner().join(NEU).join(format!("{kennung}.md")))?;
                Some(match &alt {
                    Some(a) => fuehre_zusammen(a, neu),
                    None => neu,
                })
            }
            Fallart::Entfernung => None,
        };
        Ok((fall, alt, neu))
    }

    /// Der Umzugsnachweis (Z-01): Für jeden Kanka-Eintrag, der laut Zuordnung
    /// ein Artikel wird, steht da, ob er in der App angekommen ist und was
    /// fehlt. Was in der App bewusst geändert wurde (Titel, Text), zählt als
    /// angekommen; es fehlt nur, was ganz weg ist. Liest den Export und die
    /// Artikel nur.
    pub fn kanka_umzugsnachweis(&self, export: &Export) -> Ergebnis<Umzugsnachweis> {
        let aufbau = self.aufbau()?;
        let zuordnung = self.kanka_zuordnung()?.ok_or(Fehler::KankaVorbereitung("die Zuordnung"))?;
        let mut notizen = Notizen::default();
        let mut app_kalender = Vec::new();
        let verzeichnis = self.artikelverzeichnis_mit(&mut notizen.unlesbar, &mut app_kalender);
        let kontext = Kontext::neu(export, &zuordnung, &aufbau, self.medien_ordner(), app_kalender, &mut notizen);
        let im_korb: HashSet<String> = self.papierkorb().eintraege().into_iter().filter_map(|e| e.artikel).collect();
        let medien = self.medien_ordner();
        let mut nachweis = Umzugsnachweis {
            export: export.wurzel.to_string_lossy().into_owned(),
            erstellt: crate::artikel::kopf::jetzt(),
            eintraege: 0,
            vollstaendig: 0,
            ohne_regel: 0,
            luecken: Vec::new(),
        };
        for e in &export.eintraege {
            if e.entity_id().is_none() || e.vorlage() {
                continue;
            }
            let Some(v) = kontext.wandle(e, &mut notizen) else {
                nachweis.ohne_regel += 1;
                continue;
            };
            nachweis.eintraege += 1;
            let kennung = v.artikel.kopf.id.to_string();
            let mut fehlt = Vec::new();
            match verzeichnis.get(&kennung).and_then(|p| Artikel::lies_datei(p).ok()) {
                None => fehlt.push("der ganze Artikel".to_string()),
                Some(a) => {
                    let (k, x) = (&v.artikel.kopf, &a.kopf);
                    let ist_beitrag = |art: &Artikel, b: &Absatz| b.id.as_ref().is_some_and(|id| art.kopf.absaetze.get(id).is_some_and(|y| y.beitrag));
                    let hat_text = v.artikel.absaetze.iter().take_while(|b| !ist_beitrag(&v.artikel, b)).any(|b| !b.text.trim().is_empty());
                    // Text heißt: was vor dem ersten Beitrag steht, in beiden Fassungen.
                    if hat_text && a.absaetze.iter().take_while(|b| !ist_beitrag(&a, b)).all(|b| b.text.trim().is_empty()) {
                        fehlt.push("Text".into());
                    }
                    if k.bild.is_some() && x.bild.as_deref().is_none_or(|b| !medien.join(b).is_file()) {
                        fehlt.push("Bild".into());
                    }
                    if k.zeit.is_some() && x.zeit.is_none() {
                        fehlt.push("Zeit".into());
                    }
                    for name in k.felder.keys().filter(|f| !x.felder.contains_key(*f)) {
                        let anzeige = aufbau.kategorie(&x.typ).and_then(|c| c.felder.iter().find(|f| &f.kennung == name)).map_or(name.as_str(), |f| f.name.as_str());
                        fehlt.push(format!("Feld „{anzeige}“"));
                    }
                    for b in k.beziehungen.iter().filter(|b| !x.beziehungen.iter().any(|y| y.ziel == b.ziel)) {
                        let ziel = kontext.titel.get(&b.ziel.als_str().trim_start_matches("kanka").parse().unwrap_or(0)).cloned().unwrap_or_else(|| b.ziel.to_string());
                        fehlt.push(format!("Beziehung zu „{ziel}“"));
                    }
                    let texte: HashSet<&str> = a.absaetze.iter().map(|b| b.text.trim()).collect();
                    for b in v.artikel.absaetze.iter().filter(|b| ist_beitrag(&v.artikel, b)) {
                        if !texte.contains(b.text.trim()) {
                            let name = b.text.trim().trim_start_matches('#').trim();
                            fehlt.push(format!("Beitrag „{}“", name.chars().take(40).collect::<String>()));
                        }
                    }
                }
            }
            if fehlt.is_empty() {
                nachweis.vollstaendig += 1;
            } else {
                nachweis.luecken.push(Umzugszeile { im_papierkorb: im_korb.contains(&kennung), kennung, titel: v.artikel.kopf.titel.clone(), kategorie: v.kategorie.clone(), fehlt });
            }
        }
        nachweis.luecken.sort_by(|a, b| a.kategorie.cmp(&b.kategorie).then_with(|| a.titel.to_lowercase().cmp(&b.titel.to_lowercase())));
        Ok(nachweis)
    }

    /// Beide Fassungen eines Punkts der Prüfliste.
    pub fn kanka_vergleich(&self, kennung: &str) -> Ergebnis<Vergleich> {
        let fall = self.kanka_pruefliste()?.into_iter().find(|f| f.kennung == kennung).ok_or(Fehler::PrueffallFehlt)?;
        let alt = match self.finde_artikel(kennung, fall.datei.as_deref()) {
            Some(p) => Some(ablage::lies_text(&p)?),
            None => None,
        };
        let neu_datei = self.kanka_ordner().join(NEU).join(format!("{kennung}.md"));
        let neu = if fall.art == Fallart::Aenderung { Some(ablage::lies_text(&neu_datei)?) } else { None };
        Ok(Vergleich { alt, neu })
    }

    /// Entscheidet über einen Punkt der Prüfliste. Übernehmen setzt die
    /// Fassung aus Kanka ein (bei einer Entfernung: Der Artikel kommt in den
    /// Papierkorb). Behalten lässt den Artikel, wie er ist. Liefert die
    /// verbleibende Prüfliste.
    pub fn kanka_entscheide(&self, kennung: &str, uebernehmen: bool) -> Ergebnis<Vec<Prueffall>> {
        self.kanka_entscheide_mit_ruecknahme(kennung, uebernehmen).map(|(liste, _)| liste)
    }

    /// Wie [`Self::kanka_entscheide`], liefert dazu, was zum Zurücknehmen nötig ist.
    pub fn kanka_entscheide_mit_ruecknahme(&self, kennung: &str, uebernehmen: bool) -> Ergebnis<(Vec<Prueffall>, Kankaruecknahme)> {
        let mut liste = self.kanka_pruefliste()?;
        let i = liste.iter().position(|f| f.kennung == kennung).ok_or(Fehler::PrueffallFehlt)?;
        let fall = liste[i].clone();
        let mut stand = self.kanka_stand_lesen()?;
        let kanka = self.kanka_ordner();
        let neu_datei = kanka.join(NEU).join(format!("{kennung}.md"));
        // Gesucht wird über die Kennung, nicht über den alten Pfad (B-08).
        let alt_pfad = self.finde_artikel(kennung, fall.datei.as_deref());
        let mut ruecknahme = Kankaruecknahme {
            fall: fall.clone(),
            stelle: i,
            fassung: if neu_datei.is_file() { Some(ablage::lies_text(&neu_datei)?) } else { None },
            vorher: match &alt_pfad {
                Some(p) => Some((relativ(self, p), ablage::lies_text(p)?)),
                None => None,
            },
            angelegt: None,
            nachher: None,
            papierkorb: None,
            merk: stand.eintraege.get(kennung).map(|m| (m.fingerabdruck.clone(), m.entfernt_behalten)),
        };
        match (fall.art, uebernehmen) {
            (Fallart::Aenderung, true) => {
                let mut neu = Artikel::lies_datei(&neu_datei)?;
                let pfad = match &alt_pfad {
                    Some(p) => {
                        neu = fuehre_zusammen(&Artikel::lies_datei(p)?, neu);
                        neu.kopf.inhalt_geaendert = Some(crate::artikel::kopf::jetzt());
                        p.clone()
                    }
                    None => {
                        let ordner = self.artikel_ordner().join(dateiname(&fall.kategorie));
                        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
                        freier_pfad(&ordner, &dateiname(&neu.kopf.titel), "md")
                    }
                };
                neu.speichere_datei(&pfad)?;
                if alt_pfad.is_none() {
                    ruecknahme.angelegt = Some(relativ(self, &pfad));
                }
                ruecknahme.nachher = Some(ablage::lies_text(&pfad)?);
                stand.eintraege.insert(kennung.into(), Merk { fingerabdruck: fall.fingerabdruck.clone().unwrap_or_default(), entfernt_behalten: false });
            }
            (Fallart::Aenderung, false) => {
                stand.eintraege.insert(kennung.into(), Merk { fingerabdruck: fall.fingerabdruck.clone().unwrap_or_default(), entfernt_behalten: false });
            }
            (Fallart::Entfernung, true) => {
                if let Some(p) = &alt_pfad {
                    ruecknahme.papierkorb = Some(self.papierkorb().wirf_weg(p, papierkorb::Art::Artikel, &fall.titel)?);
                }
                stand.eintraege.remove(kennung);
            }
            (Fallart::Entfernung, false) => {
                if let Some(m) = stand.eintraege.get_mut(kennung) {
                    m.entfernt_behalten = true;
                }
            }
        }
        if neu_datei.is_file() {
            crate::ablage::entferne(&neu_datei).map_err(Fehler::datei(&neu_datei))?;
        }
        liste.remove(i);
        schreibe_json(&kanka.join(STAND), &stand)?;
        schreibe_json(&kanka.join(PRUEFLISTE), &liste)?;
        Ok((liste, ruecknahme))
    }

    /// Nimmt eine Entscheidung im Kanka-Abgleich zurück: Der Fall steht
    /// wieder auf der Prüfliste, und der Artikel ist wie vorher. Wurde der
    /// Artikel seither anders geändert, bleibt er und die App sagt es
    /// (E-071).
    pub fn kanka_nimm_zurueck(&self, r: &Kankaruecknahme) -> Ergebnis<Vec<Prueffall>> {
        let kanka = self.kanka_ordner();
        let kennung = r.fall.kennung.as_str();
        let jetzt = |rel: &str| ablage::lies_text(&self.ordner.join(rel)).ok();
        let pfad_nachher = r.angelegt.clone().or_else(|| r.vorher.as_ref().map(|(p, _)| p.clone()));
        if let (Some(rel), Some(nachher)) = (&pfad_nachher, &r.nachher)
            && jetzt(rel).as_deref() != Some(nachher.as_str())
        {
            return Err(Fehler::ArtikelGeaendert(r.fall.titel.clone()));
        }
        if let Some(id) = &r.papierkorb {
            self.papierkorb().stelle_wieder_her(id)?;
        } else if let Some(rel) = &r.angelegt {
            let p = self.ordner.join(rel);
            ablage::entferne(&p).map_err(Fehler::datei(&p))?;
        } else if let (Some((rel, text)), Some(_)) = (&r.vorher, &r.nachher) {
            ablage::schreibe_atomar(&self.ordner.join(rel), text.as_bytes())?;
        }
        if let Some(text) = &r.fassung {
            ablage::schreibe_atomar(&kanka.join(NEU).join(format!("{kennung}.md")), text.as_bytes())?;
        }
        let mut stand = self.kanka_stand_lesen()?;
        match &r.merk {
            Some((abdruck, behalten)) => {
                stand.eintraege.insert(kennung.into(), Merk { fingerabdruck: abdruck.clone(), entfernt_behalten: *behalten });
            }
            None => {
                stand.eintraege.remove(kennung);
            }
        }
        let mut liste = self.kanka_pruefliste()?;
        liste.retain(|f| f.kennung != kennung);
        liste.insert(r.stelle.min(liste.len()), r.fall.clone());
        schreibe_json(&kanka.join(STAND), &stand)?;
        schreibe_json(&kanka.join(PRUEFLISTE), &liste)?;
        Ok(liste)
    }
}

impl Notizen {
    fn anzahl(&self) -> usize {
        self.ohne_kategorie.len()
            + self.verweise_ohne_ziel.len()
            + self.feldverweise_ohne_ziel.len()
            + self.umleitungen.len()
            + self.bilder_fehlen.len()
            + self.unlesbar.len()
            + self.ohne_datei.len()
    }
}

fn bericht(e: &Importergebnis, n: &Notizen, export: &Export, pruefliste: &[Prueffall]) -> String {
    let mut w = String::new();
    let _ = writeln!(w, "# Importbericht Kanka\n");
    let _ = writeln!(w, "Erstellt am {} aus `{}`.\n", crate::artikel::kopf::jetzt().strftime("%d.%m.%Y um %H:%M UTC"), export.wurzel.display());
    let teile: Vec<String> = [
        (e.beitraege_nachgetragen > 0).then(|| format!("{} mit nachgetragenen Beiträgen", e.beitraege_nachgetragen)),
        (e.gleich_geblieben > 0).then(|| format!("{} in Kanka geändert, aber gleich wie in der App", e.gleich_geblieben)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let davon = if teile.is_empty() { String::new() } else { format!(" (davon {})", teile.join(", ")) };
    let _ = writeln!(w, "## 1. Zahlen\n");
    let _ = writeln!(
        w,
        "- Neu angelegt: {}\n- Unverändert: {}{}\n- In Kanka geändert, auf der Prüfliste: {}\n- In Kanka entfernt, auf der Prüfliste: {}\n- Nicht übernommen: {}\n- Bilder kopiert: {}, schon vorhanden: {}\n",
        e.neu,
        e.unveraendert,
        davon,
        e.geaendert,
        e.entfernt,
        e.uebersprungen,
        e.bilder_kopiert,
        e.bilder_vorhanden
    );
    let _ = writeln!(w, "| Kategorie | neu | unverändert | zur Prüfung |\n|---|---:|---:|---:|");
    for (k, z) in &e.je_kategorie {
        let _ = writeln!(w, "| {k} | {} | {} | {} |", z.neu, z.unveraendert, z.zur_pruefung);
    }
    let _ = writeln!(w);
    if !pruefliste.is_empty() {
        let _ = writeln!(w, "## Prüfliste\n");
        for f in pruefliste {
            let art = match f.art {
                Fallart::Aenderung => "geändert",
                Fallart::Entfernung => "entfernt",
            };
            let _ = writeln!(w, "- {} ({}): in Kanka {art}", f.titel, f.kategorie);
        }
        let _ = writeln!(w);
    }
    let _ = writeln!(w, "## 2. Was Handarbeit braucht\n");
    let abschnitt = |w: &mut String, titel: &str, erklaerung: &str, liste: &[String]| {
        let _ = writeln!(w, "### {titel} ({})\n", liste.len());
        if !erklaerung.is_empty() {
            let _ = writeln!(w, "{erklaerung}\n");
        }
        if liste.is_empty() {
            let _ = writeln!(w, "- keine\n");
            return;
        }
        for z in liste {
            let _ = writeln!(w, "- {z}");
        }
        let _ = writeln!(w);
    };
    abschnitt(&mut w, "Verweise ohne Ziel", "Diese Verweise zeigen auf Einträge, die es im Export nicht gibt. Im Text steht nur ihr Anzeigetext; fehlt der, steht dort nichts.", &n.verweise_ohne_ziel);
    abschnitt(&mut w, "Bezüge ohne Ziel", "Felder und Beziehungen, deren Ziel nicht übernommen wurde. Sie fehlen im Artikel.", &n.feldverweise_ohne_ziel);
    abschnitt(&mut w, "Einträge ohne Kategorie", "Für sie passt keine Regel der Zuordnung. Sie wurden nicht übernommen.", &n.ohne_kategorie);
    abschnitt(&mut w, "Umleitungen, die nicht greifen", "", &n.umleitungen);
    abschnitt(&mut w, "Bilder, die fehlen", "", &n.bilder_fehlen);
    abschnitt(&mut w, "Artikel, die sich nicht lesen ließen", "Diese Dateien im Arbeitsbereich ließen sich nicht lesen. Der Import hat sie nicht angefasst.", &n.unlesbar);
    let _ = writeln!(w, "## 3. Zur Kenntnis\n");
    abschnitt(&mut w, "Daten aus einem anderen Kalender", "Beginn und Ende stammen in Kanka aus verschiedenen Kalendern. Das Ende ist in den Kalender des Beginns umgerechnet; das Kanka-Datum steht im Artikel unter `herkunft`.", &n.umgerechnet);
    abschnitt(&mut w, "Weitere Kalenderdaten", "Kalenderdaten außer Geburt, Tod und Gründung (etwa eine Krönung) stehen im Artikel unter `herkunft`.", &n.weitere_daten);
    abschnitt(&mut w, "Unterabschnitte mit Ort", "Kanka kennt einen Ort je Unterabschnitt. Er steht im Artikel unter `herkunft`.", &n.abschnittsorte);
    if !n.felder_ohne_aufbau.is_empty() {
        let liste: Vec<String> = n.felder_ohne_aufbau.iter().map(|(f, z)| format!("{f}: {z} Einträge")).collect();
        abschnitt(&mut w, "Felder, die der Aufbau nicht kennt", "Sie wurden trotzdem übernommen.", &liste);
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::{Art, Datenordner};
    use std::sync::atomic::AtomicBool;

    const AUFBAU: &str = r#"
        formatversion = 1
        staende = ["Altstand", "Neu"]
        start_stand = "Altstand"

        [[kategorie]]
        kennung = "lebewesen"
        name = "Lebewesen"
        unter = ["NPC", "Sonstiges"]
        [[kategorie.feld]]
        kennung = "status"
        name = "Status"
        art = "auswahl"
        optionen = ["lebendig", "tot"]
        [[kategorie.feld]]
        kennung = "volk"
        name = "Volk"
        art = "verweis"
        ziel = ["voelker"]
        mehrfach = true
        [[kategorie.feld]]
        kennung = "mitgliedschaft"
        name = "Mitgliedschaft"
        art = "verweis"
        ziel = ["voelker"]
        mehrfach = true
        mit_rolle = true
        [[kategorie.feld]]
        kennung = "art"
        name = "Art"
        art = "text"

        [[kategorie]]
        kennung = "voelker"
        name = "Völker"
        unter = ["Sterbliche"]
    "#;

    const ZUORDNUNG: &str = r#"
        [[regel]]
        modul = "characters"
        kategorie = "Lebewesen"
        unter = "NPC"
        [[regel]]
        modul = "races"
        kategorie = "Völker"
        unter = "Sterbliche"
        [[regel]]
        modul = "organisations"
        kategorie = "Völker"
        unter = "Sterbliche"
        [[feld]]
        modul = "characters"
        kanka = "entity.type"
        feld = "art"
        [[feld]]
        modul = "characters"
        kanka = "character_races[].race_id"
        feld = "volk"
        [[feld]]
        modul = "characters"
        kanka = "organisation_memberships[].organisation_id"
        feld = "mitgliedschaft"
        [[status]]
        modul = "characters"
        nummer = 3
        wert = "tot"
        [[umleitung]]
        modul = "characters"
        von = "Bert"
        nach = "Bert der Zweite"
        [[umbenennung]]
        modul = "organisations"
        von = "orden"
        nach = "Der Graue Orden"
    "#;

    fn schreibe(ordner: &Path, modul: &str, datei: &str, wert: Value) {
        let o = ordner.join(modul);
        fs::create_dir_all(&o).unwrap();
        fs::write(o.join(datei), wert.to_string()).unwrap();
    }

    /// Ein kleiner erfundener Export.
    fn export(ordner: &Path, anna_text: &str, mit_bert: bool) -> Export {
        let _ = fs::remove_dir_all(ordner);
        fs::create_dir_all(ordner.join("gallery")).unwrap();
        fs::write(ordner.join("campaign.json"), "{}").unwrap();
        fs::write(ordner.join("gallery/bild-1.png"), b"PNG").unwrap();
        fs::write(ordner.join("gallery/bild-1.json"), r#"{"id": "bild-1", "ext": "png", "name": "Anna", "visibility_id": 1}"#).unwrap();
        schreibe(ordner, "characters", "anna.json", json!({
            "id": 1, "name": "Anna &amp; Co", "sex": "weiblich",
            "character_races": [{"race_id": 10}],
            "organisation_memberships": [{"organisation_id": 10, "role": "Hüterin", "is_private": 1}],
            "entity": {"id": 100, "type": "NPC", "is_private": false, "status_id": 3, "image_uuid": "bild-1",
                "created_at": "2024-12-16T20:40:35.000000Z", "entry": anna_text,
                "reminders": [{"type_id": 2, "year": 0, "month": 3, "day": 4, "calendar_id": 5}, {"type_id": 3, "year": -12}],
                "posts": [{"name": "Geheimes", "entry": "<p>Nur für die Spielleitung</p>", "visibility_id": 2, "position": 1}]}
        }));
        if mit_bert {
            schreibe(ordner, "characters", "bert.json", json!({"id": 2, "name": "Bert", "entity": {"id": 101, "type": "NPC", "is_private": true, "parent_id": 100, "entry": "<p>[character:100]</p>"}}));
        }
        schreibe(ordner, "characters", "bert2.json", json!({"id": 3, "name": "Bert der Zweite", "entity": {"id": 102, "type": "NPC", "is_private": false, "entry": ""}}));
        schreibe(ordner, "races", "elfen.json", json!({"id": 10, "name": "Elfen", "entity": {"id": 110, "type": "Volk", "is_private": false, "entry": "<p>Alt.</p>"}}));
        schreibe(ordner, "organisations", "orden.json", json!({"id": 10, "name": "Orden", "entity": {"id": 120, "type": "Orden", "is_private": false, "entry": ""}}));
        Export::lies(ordner).unwrap()
    }

    fn bereich(tmp: &Path) -> Arbeitsbereich {
        let daten = Datenordner::neu(tmp.join("Daten"));
        let b = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        b.speichere_aufbau(&Aufbau::aus_toml(AUFBAU).unwrap()).unwrap();
        b.speichere_kanka_zuordnung(ZUORDNUNG).unwrap();
        b
    }

    fn lies(b: &Arbeitsbereich, kennung: &str) -> Artikel {
        let mut unlesbar = Vec::new();
        Artikel::lies_datei(&b.artikelverzeichnis(&mut unlesbar)[kennung]).unwrap()
    }

    #[test]
    fn erster_import_legt_artikel_mit_allem_an() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let text = "<p>Anna kennt [character:101] und [character:101|den Bert], die [race:110|Elfen] und [location:999|einen Ort].</p>";
        let ex = export(&tmp.path().join("export"), text, true);
        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!((e.neu, e.unveraendert, e.geaendert, e.bilder_kopiert), (5, 0, 0, 1));

        let anna = lies(&b, "kanka100");
        assert_eq!(anna.kopf.titel, "Anna & Co");
        assert_eq!(lies(&b, "kanka120").kopf.titel, "Der Graue Orden", "umbenannt nach der Zuordnung");
        assert_eq!((anna.kopf.typ.as_str(), anna.kopf.unter.as_deref(), anna.kopf.stand.as_deref()), ("lebewesen", Some("NPC"), Some("Altstand")));
        assert_eq!(anna.kopf.sicht, Sicht::Alle);
        assert_eq!(anna.kopf.bild.as_deref(), Some("kanka/bild-1.png"));
        assert!(b.medien_ordner().join("kanka/bild-1.png").is_file());
        let zeit = anna.kopf.zeit.clone().unwrap();
        assert_eq!((zeit.von, zeit.bis), (Some(Weltdatum::tag(1, 3, 4)), Some(Weltdatum::jahr(-12))), "Jahr 0 wird 1");
        assert_eq!(anna.kopf.felder["status"], Feld::Einfach(Wert::Text("tot".into())));
        assert_eq!(anna.kopf.felder["art"], Feld::Einfach(Wert::Text("NPC".into())));
        assert_eq!(anna.kopf.felder["volk"], Feld::Einfach(Wert::Liste(vec!["kanka110".into()])));
        assert!(!anna.kopf.felder.contains_key("geschlecht"), "ohne Regel kein Feld");
        let Feld::Angaben(m) = &anna.kopf.felder["mitgliedschaft"] else { panic!() };
        assert_eq!((m[0].wert.clone(), m[0].rolle.as_deref(), &m[0].sicht), (Wert::Text("kanka120".into()), Some("Hüterin"), &Some(Sicht::Spielleiter)));
        // Bert ist umgeleitet, der zweite Verweis auf dasselbe Ziel bleibt Text, der fehlende Ort auch.
        assert_eq!(
            anna.absaetze[0].text,
            "Anna kennt [Bert](artikel:kanka102) und den Bert, die [Elfen](artikel:kanka110) und einen Ort."
        );
        assert_eq!(anna.absaetze[1].text, "## Geheimes");
        let geheim = anna.absaetze[2].id.clone().unwrap();
        assert_eq!(anna.kopf.absaetze[&geheim].sicht, Some(Sicht::Spielleiter));
        let post = anna.absaetze[1].id.clone().unwrap();
        assert!(anna.kopf.absaetze[&post].beitrag, "der Kanka-Post beginnt als Beitrag");
        assert!(!anna.kopf.absaetze[&geheim].beitrag);
        assert_eq!(anna.kopf.herkunft["kanka"]["entity"], json!(100));

        let bert = lies(&b, "kanka101");
        assert_eq!((bert.kopf.sicht.clone(), bert.kopf.uebergeordnet.as_ref().map(|k| k.to_string())), (Sicht::Spielleiter, Some("kanka100".into())));
        let bericht = fs::read_to_string(&e.bericht).unwrap();
        assert!(bericht.contains("[location:999] „einen Ort“"), "{bericht}");
    }

    #[test]
    fn erneuter_import_neu_direkt_aenderungen_und_entfernungen_auf_die_pruefliste() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let export_ordner = tmp.path().join("export");
        let ex = export(&export_ordner, "<p>Erste Fassung.</p>", true);
        b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();

        // In der App bearbeitet, in Kanka unverändert: bleibt still.
        let mut unlesbar = Vec::new();
        let pfad_elfen = b.artikelverzeichnis(&mut unlesbar)["kanka110"].clone();
        let mut elfen = Artikel::lies_datei(&pfad_elfen).unwrap();
        elfen.kopf.unter = Some("Eigene Gruppe".into());
        elfen.speichere_datei(&pfad_elfen).unwrap();

        // Zweiter Export: Anna geändert, Bert entfernt, ein Neuer dazu.
        let ex = export(&export_ordner, "<p>Zweite Fassung.</p>", false);
        schreibe(&export_ordner, "characters", "cora.json", json!({"id": 4, "name": "Cora", "entity": {"id": 103, "type": "NPC", "is_private": false, "entry": ""}}));
        let ex = Export::lies(&ex.wurzel).unwrap();
        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!((e.neu, e.unveraendert, e.geaendert, e.entfernt), (1, 3, 1, 1));
        let liste = b.kanka_pruefliste().unwrap();
        assert_eq!(liste.iter().map(|f| (f.kennung.as_str(), f.art)).collect::<Vec<_>>(), [("kanka100", Fallart::Aenderung), ("kanka101", Fallart::Entfernung)]);
        assert_eq!(lies(&b, "kanka100").absaetze[0].text, "Erste Fassung.", "noch nichts geändert");
        let v = b.kanka_vergleich("kanka100").unwrap();
        assert!(v.alt.unwrap().contains("Erste Fassung.") && v.neu.unwrap().contains("Zweite Fassung."));
        assert_eq!(lies(&b, "kanka110").kopf.unter.as_deref(), Some("Eigene Gruppe"));

        // Anna übernehmen: Text neu, der in der App gesetzte Stand bleibt.
        let pfad_anna = b.artikelverzeichnis(&mut unlesbar)["kanka100"].clone();
        let mut anna = Artikel::lies_datei(&pfad_anna).unwrap();
        anna.kopf.stand = Some("Neu".into());
        anna.kopf.weitere.insert("bildmitte".into(), json!({"x": 30.0, "y": 70.0}));
        anna.speichere_datei(&pfad_anna).unwrap();
        let rest = b.kanka_entscheide("kanka100", true).unwrap();
        assert_eq!(rest.len(), 1);
        let anna = lies(&b, "kanka100");
        assert_eq!((anna.absaetze[0].text.as_str(), anna.kopf.stand.as_deref()), ("Zweite Fassung.", Some("Neu")));
        assert_eq!(anna.kopf.weitere["bildmitte"], json!({"x": 30.0, "y": 70.0}), "der Bildausschnitt bleibt");
        // Bert behalten: bleibt und wird nicht wieder gefragt.
        assert!(b.kanka_entscheide("kanka101", false).unwrap().is_empty());
        assert!(matches!(b.kanka_entscheide("kanka101", false), Err(Fehler::PrueffallFehlt)));

        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!((e.neu, e.geaendert, e.entfernt, e.unveraendert), (0, 0, 0, 5));
        assert!(b.kanka_pruefliste().unwrap().is_empty());
        assert_eq!(lies(&b, "kanka101").kopf.titel, "Bert");
    }

    #[test]
    fn traegt_beitraege_in_frueheren_importen_nach() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ex = export(&tmp.path().join("export"), "<p>Text.</p>", true);
        b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        // So sah ein Import vor den Beiträgen aus: ohne Kennzeichen.
        let mut unlesbar = Vec::new();
        let pfad = b.artikelverzeichnis(&mut unlesbar)["kanka100"].clone();
        let mut alt = Artikel::lies_datei(&pfad).unwrap();
        for x in alt.kopf.absaetze.values_mut() {
            x.beitrag = false;
        }
        alt.speichere_datei(&pfad).unwrap();
        let geaendert = lies(&b, "kanka100").kopf.geaendert;

        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!((e.geaendert, e.beitraege_nachgetragen), (0, 1), "kein Fall für die Prüfliste");
        let anna = lies(&b, "kanka100");
        assert!(anna.kopf.absaetze.values().any(|x| x.beitrag));
        assert_eq!(anna.kopf.geaendert, geaendert, "der Änderungszeitpunkt bleibt");
        let e = b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert_eq!(e.beitraege_nachgetragen, 0, "nur einmal");
    }

    #[test]
    fn entfernt_uebernehmen_legt_in_den_papierkorb() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let export_ordner = tmp.path().join("export");
        b.importiere_kanka(&export(&export_ordner, "", true), &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        b.importiere_kanka(&export(&export_ordner, "", false), &AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
        assert!(b.kanka_entscheide("kanka101", true).unwrap().is_empty());
        let mut unlesbar = Vec::new();
        assert!(!b.artikelverzeichnis(&mut unlesbar).contains_key("kanka101"));
        assert_eq!(b.papierkorb().eintraege().len(), 1);
    }

    #[test]
    fn ohne_aufbau_oder_zuordnung_geht_es_nicht() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let b = daten.lege_arbeitsbereich_an("Leer", Art::Welt).unwrap();
        let ex = export(&tmp.path().join("export"), "", false);
        assert!(matches!(b.importiere_kanka(&ex, &AtomicBool::new(false), &mut |_, _, _| {}), Err(Fehler::KankaVorbereitung(_))));
        assert!(matches!(b.speichere_kanka_zuordnung("[[regel]\nkaputt"), Err(Fehler::ZuordnungUngueltig(_))));
    }

    // ---------- Fehlerblock C ----------

    fn importiere(b: &Arbeitsbereich, ex: &Export) -> Importergebnis {
        b.importiere_kanka(ex, &AtomicBool::new(false), &mut |_, _, _| {}).unwrap()
    }

    fn pfad(b: &Arbeitsbereich, kennung: &str) -> PathBuf {
        let mut unlesbar = Vec::new();
        b.artikelverzeichnis(&mut unlesbar)[kennung].clone()
    }

    #[test]
    fn uebernahme_laesst_eigene_angaben_stehen() {
        // B-05: Schlagworte, Kartenverweise, geheime Absätze und Felder der App bleiben.
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Erste Fassung.</p><p>Zweiter Absatz.</p>", true));
        let p = pfad(&b, "kanka100");
        let mut anna = Artikel::lies_datei(&p).unwrap();
        anna.kopf.schlagworte = vec!["Turmwächterin".into()];
        anna.kopf.schlagworte_fest = true;
        anna.kopf.weitere.insert(crate::wiki::schreiben::KARTEN.into(), json!(["kanka110"]));
        anna.kopf.felder.insert("eigenes".into(), Feld::Einfach(Wert::Text("nur hier".into())));
        // Ein Kanka-Absatz wird hier geheim, dazu kommt ein eigener geheimer Absatz.
        let zweiter = anna.absaetze[1].id.clone().unwrap();
        anna.kopf.absaetze.entry(zweiter.clone()).or_default().sicht = Some(Sicht::Spielleiter);
        let eigener = crate::kennung::AbsatzId::neu();
        anna.absaetze.insert(1, Absatz { id: Some(eigener.clone()), text: "Nur die Spielleitung weiß das.".into() });
        anna.kopf.absaetze.entry(eigener.clone()).or_default().sicht = Some(Sicht::Spielleiter);
        anna.speichere_datei(&p).unwrap();

        importiere(&b, &export(&ordner, "<p>Neue Fassung.</p><p>Zweiter Absatz.</p>", true));
        assert_eq!(b.kanka_pruefliste().unwrap().len(), 1);
        b.kanka_entscheide("kanka100", true).unwrap();
        let anna = lies(&b, "kanka100");
        assert_eq!(anna.absaetze[0].text, "Neue Fassung.", "der Text kommt aus Kanka");
        assert_eq!(anna.kopf.schlagworte, ["Turmwächterin"]);
        assert!(anna.kopf.schlagworte_fest);
        assert_eq!(anna.kopf.weitere[crate::wiki::schreiben::KARTEN], json!(["kanka110"]));
        assert_eq!(anna.kopf.felder["eigenes"], Feld::Einfach(Wert::Text("nur hier".into())));
        let eigen = anna.absaetze.iter().position(|x| x.id.as_ref() == Some(&eigener)).expect("der eigene geheime Absatz bleibt");
        assert_eq!(eigen, 1, "an seiner Stelle hinter dem Vorgänger");
        assert_eq!(anna.kopf.absaetze[&eigener].sicht, Some(Sicht::Spielleiter));
        assert_eq!(anna.kopf.absaetze[&zweiter].sicht, Some(Sicht::Spielleiter), "der hier geheim gemachte Kanka-Absatz bleibt geheim");
    }

    /// Wie ein Absatz in Kanka auch wandert: Was hier geheim ist, bleibt es,
    /// in der Ansicht eines Spielers und in seinem Paket.
    #[test]
    fn geheimer_absatz_bleibt_geheim_wenn_sich_in_kanka_etwas_verschiebt() {
        const PROBE: crate::krypto::Kosten = crate::krypto::Kosten::PROBE;
        use crate::spielerpaket::tests::{ADMIN, JETZT, Welt, als_text, auspacken};
        const VORHER: &str = "<p>Anna lebt am Fluss.</p><p>Anna ist in Wahrheit die Kaiserin.</p><p>Sie mag Birnen.</p>";
        // Der neue Text, was offen bleiben muss, was geheim sein muss, und ob
        // die Liste geheime Absätze nennt.
        let faelle: [(&str, &str, &[&str], &[&str], bool); 6] = [
            ("davor kommt einer dazu", "<p>Anna lebt am Fluss.</p><p>Sie kocht gut.</p><p>Anna ist in Wahrheit die Kaiserin.</p><p>Sie mag Birnen.</p>", &["am fluss", "sie kocht gut", "sie mag birnen"], &["kaiserin"], false),
            ("davor fällt einer weg", "<p>Anna ist in Wahrheit die Kaiserin.</p><p>Sie mag Birnen.</p>", &["sie mag birnen"], &["kaiserin"], false),
            ("er wandert ans Ende", "<p>Sie mag Birnen.</p><p>Anna lebt am Fluss.</p><p>Anna ist in Wahrheit die Kaiserin.</p>", &["am fluss", "sie mag birnen"], &["kaiserin"], false),
            ("er wird geteilt", "<p>Anna lebt am Fluss.</p><p>Anna ist in Wahrheit</p><p>die Kaiserin.</p><p>Sie mag Birnen.</p>", &["am fluss", "sie mag birnen"], &["kaiserin", "in wahrheit"], true),
            ("er wird ergänzt", "<p>Neu davor.</p><p>Anna lebt am Fluss.</p><p>Anna ist in Wahrheit die Kaiserin des Nordens.</p><p>Sie mag Birnen.</p>", &["am fluss", "neu davor", "sie mag birnen"], &["kaiserin"], true),
            ("er ist nicht wiederzufinden", "<p>Etwas ganz Neues hier.</p><p>Anna lebt am Fluss.</p><p>Der Thron gehört ihr.</p><p>Sie mag Birnen.</p>", &["am fluss", "sie mag birnen"], &["kaiserin", "thron", "ganz neues"], true),
        ];
        for (fall, nachher, offen, geheim, genannt) in faelle {
            let tmp = tempfile::tempdir().unwrap();
            let b = bereich(tmp.path());
            let ordner = tmp.path().join("export");
            importiere(&b, &export(&ordner, VORHER, true));
            let p = pfad(&b, "kanka100");
            let mut anna = Artikel::lies_datei(&p).unwrap();
            let zweiter = anna.absaetze[1].id.clone().unwrap();
            assert!(anna.absaetze[1].text.contains("Kaiserin"));
            anna.kopf.absaetze.entry(zweiter).or_default().sicht = Some(Sicht::Spielleiter);
            anna.speichere_datei(&p).unwrap();

            importiere(&b, &export(&ordner, nachher, true));
            let liste = b.kanka_pruefliste().unwrap();
            assert_eq!(liste.len(), 1, "{fall}");
            assert_eq!(liste[0].unterschiede.iter().any(|u| u == "Geheime Absätze"), genannt, "{fall}: {:?}", liste[0].unterschiede);
            b.kanka_entscheide("kanka100", true).unwrap();

            let daten = Datenordner::neu(tmp.path().join("Daten"));
            daten.richte_schutz_ein_mit(ADMIN, PROBE, PROBE).map(|(a, _)| daten.schliesse_auf(&a)).unwrap();
            let brief = daten.lege_konto_an_mit("bena", "Bena", &[], JETZT, PROBE, PROBE).unwrap();
            let w = Welt { _tmp: tmp, daten, bereich: b, konto: brief.konto.kennung, startkennwort: brief.startkennwort };
            let mut v = crate::wiki::verzeichnis::Verzeichnis::neu(w.bereich.artikel_ordner());
            v.aktualisiere().unwrap();
            let bena = crate::sicht::Betrachter::Spieler { konto: w.konto.clone(), gruppen: vec![] };
            let sicht = v.fuer(&bena);
            let ansicht = sicht.lies(&Kennung::parse("kanka100").unwrap()).unwrap().schreibe().unwrap().to_lowercase();
            let paket = w.daten.erstelle_spielerpaket(&w.konto, &w._tmp.path().join("Pakete"), true, JETZT).unwrap();
            let paket = als_text(&auspacken(&w, &paket.datei));
            for (wo, text) in [("Ansicht", &ansicht), ("Paket", &paket)] {
                for g in geheim {
                    assert!(!text.contains(g), "{fall}, {wo}: „{g}“ ist geheim\n{ansicht}");
                }
                for o in offen {
                    assert!(text.contains(o), "{fall}, {wo}: „{o}“ bleibt offen\n{ansicht}");
                }
            }
            // Derselbe Export noch einmal bringt nichts Neues.
            let ex = export(&w._tmp.path().join("export"), nachher, true);
            importiere(&w.bereich, &ex);
            assert!(w.bereich.kanka_pruefliste().unwrap().is_empty(), "{fall}");
            let a = lies(&w.bereich, "kanka100");
            let v = fuehre_zusammen(&a, a.clone());
            assert_eq!(vergleichsabdruck(&v), vergleichsabdruck(&a), "{fall}: dieselbe Fassung ändert nichts");
        }
    }

    /// Verschwindet ein geheimer Absatz und ein offener wird länger, sagt es
    /// die Liste: Vielleicht steht das Geheime jetzt dort.
    #[test]
    fn ein_verschwundener_geheimer_absatz_steht_immer_auf_der_liste() {
        const LANG: &str = "Anna lebt seit vielen Jahren in einem kleinen Haus am Fluss und kennt dort jeden Fischer, jede Wirtin und jeden Weg";
        for (dazu, genannt) in [(", denn sie war einst Kaiserin", true), ("", false)] {
            let tmp = tempfile::tempdir().unwrap();
            let b = bereich(tmp.path());
            let ordner = tmp.path().join("export");
            importiere(&b, &export(&ordner, &format!("<p>{LANG}.</p><p>Sie ist die Herrscherin.</p><p>Sie mag Birnen.</p>"), true));
            let p = pfad(&b, "kanka100");
            let mut anna = Artikel::lies_datei(&p).unwrap();
            let id = anna.absaetze[1].id.clone().unwrap();
            anna.kopf.absaetze.entry(id).or_default().sicht = Some(Sicht::Spielleiter);
            anna.speichere_datei(&p).unwrap();
            let rest = if genannt { "" } else { "<p>Sie ist die Herrscherin.</p>" };
            importiere(&b, &export(&ordner, &format!("<p>{LANG}{dazu}.</p>{rest}<p>Sie mag Birnen sehr.</p>"), true));
            let liste = b.kanka_pruefliste().unwrap();
            assert_eq!(liste[0].unterschiede.iter().filter(|u| *u == "Geheime Absätze").count(), usize::from(genannt), "{:?}", liste[0].unterschiede);
        }
    }

    #[test]
    fn in_kanka_geheime_beziehung_wird_hier_geheim() {
        // B-06
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        let mit_beziehung = |geheim: bool| {
            let ex = export(&ordner, "<p>Text.</p>", true);
            let mut anna: Value = serde_json::from_str(&fs::read_to_string(ordner.join("characters/anna.json")).unwrap()).unwrap();
            anna["entity"]["relationships"] = json!([{"target_id": 102, "relation": "Freundin", "visibility_id": if geheim { 2 } else { 1 }}]);
            fs::write(ordner.join("characters/anna.json"), anna.to_string()).unwrap();
            let _ = ex;
            Export::lies(&ordner).unwrap()
        };
        importiere(&b, &mit_beziehung(false));
        assert_eq!(lies(&b, "kanka100").kopf.beziehungen[0].sicht, None);
        importiere(&b, &mit_beziehung(true));
        b.kanka_entscheide("kanka100", true).unwrap();
        let anna = lies(&b, "kanka100");
        assert_eq!(anna.kopf.beziehungen.len(), 1, "keine doppelte Beziehung");
        assert_eq!(anna.kopf.beziehungen[0].sicht, Some(Sicht::Spielleiter));
    }

    #[test]
    fn unklare_sichtangaben_werden_spielleitung() {
        // B-37: Text statt Zahl oder Wahrheitswert gilt als geheim, nur
        // ausdrücklich Öffentliches bleibt öffentlich.
        for (wert, geheim_erwartet) in [(json!("1"), true), (json!("true"), true), (json!("ja"), true), (json!("0"), false), (json!("false"), false), (json!(""), false), (json!(1), true), (json!(null), false)] {
            assert_eq!(super::super::geheim(&wert), geheim_erwartet, "{wert}");
        }
        assert_eq!(super::super::sichtnummer(&json!("2")), Some(2));
        assert_eq!(super::super::sichtnummer(&json!("kaputt")), Some(0), "unlesbar gilt nicht als öffentlich");
        assert_eq!(super::super::sichtnummer(&json!(null)), None);
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        export(&ordner, "", false);
        schreibe(&ordner, "characters", "cora.json", json!({"id": 4, "name": "Cora", "entity": {"id": 103, "type": "NPC", "is_private": "1", "entry": "",
            "relationships": [{"target_id": 102, "relation": "Feindin", "visibility_id": "geheim"}]}}));
        importiere(&b, &Export::lies(&ordner).unwrap());
        let cora = lies(&b, "kanka103");
        assert_eq!(cora.kopf.sicht, Sicht::Spielleiter);
        assert_eq!(cora.kopf.beziehungen[0].sicht, Some(Sicht::Spielleiter));
    }

    #[test]
    fn entscheidung_trifft_den_verschobenen_artikel() {
        // B-08: Der Artikel wurde verschoben, während die Prüfliste offen war.
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Erste Fassung.</p>", true));
        importiere(&b, &export(&ordner, "<p>Zweite Fassung.</p>", true));
        let alt = pfad(&b, "kanka100");
        let neu = b.ordner.join("artikel").join("Woanders").join("Anna.md");
        fs::create_dir_all(neu.parent().unwrap()).unwrap();
        fs::rename(&alt, &neu).unwrap();
        b.kanka_entscheide("kanka100", true).unwrap();
        assert!(!alt.exists(), "am alten Ort entsteht keine zweite Datei");
        assert_eq!(Artikel::lies_datei(&neu).unwrap().absaetze[0].text, "Zweite Fassung.");
        let mut unlesbar = Vec::new();
        let alle: Vec<_> = b.artikelverzeichnis(&mut unlesbar).into_iter().filter(|(k, _)| k == "kanka100").collect();
        assert_eq!(alle.len(), 1);
    }

    #[test]
    fn abgebrochener_import_laesst_die_alte_pruefliste_stehen() {
        // B-36
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Erste Fassung.</p>", true));
        importiere(&b, &export(&ordner, "<p>Zweite Fassung.</p>", true));
        let kanka = b.kanka_ordner();
        fn sammle(o: &Path, wurzel: &Path, alles: &mut Vec<(String, Vec<u8>)>) {
            for e in fs::read_dir(o).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    sammle(&p, wurzel, alles);
                } else {
                    alles.push((p.strip_prefix(wurzel).unwrap().to_string_lossy().replace('\\', "/"), fs::read(&p).unwrap()));
                }
            }
        }
        let schnappschuss = |o: &Path| {
            let mut alles = Vec::new();
            sammle(o, o, &mut alles);
            // Was ein abgebrochener Lauf halb angelegt hat, liegt nur in
            // neu-werdend und wird beim nächsten Lauf geleert.
            alles.retain(|(n, _)| n.starts_with("pruefliste") || n.starts_with("neu/"));
            alles.sort();
            alles
        };
        let vorher = schnappschuss(&kanka);
        assert!(vorher.iter().any(|(n, _)| n.starts_with("neu")));
        // Ein dritter Export, abgebrochen mitten im Umwandeln.
        let ex = export(&ordner, "<p>Dritte Fassung.</p>", false);
        let abbruch = AtomicBool::new(false);
        let r = b.importiere_kanka(&ex, &abbruch, &mut |phase, fertig, _| {
            if phase == Phase::Umwandeln && fertig > 0 {
                abbruch.store(true, Ordering::Relaxed);
            }
        });
        assert!(r.is_err(), "der Lauf bricht ab");
        assert_eq!(schnappschuss(&kanka), vorher, "Prüfliste und bereitliegende Fassungen bleiben Byte für Byte");
        b.kanka_entscheide("kanka100", true).unwrap();
        assert_eq!(lies(&b, "kanka100").absaetze[0].text, "Zweite Fassung.");
    }

    #[test]
    fn neues_bild_mit_gleichem_namen_wird_uebernommen() {
        // B-46
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Text.</p>", true));
        assert_eq!(fs::read(b.medien_ordner().join("kanka/bild-1.png")).unwrap(), b"PNG");
        export(&ordner, "<p>Text.</p>", true);
        fs::write(ordner.join("gallery/bild-1.png"), b"PNG neu gemalt").unwrap();
        let e = importiere(&b, &Export::lies(&ordner).unwrap());
        assert_eq!(e.geaendert, 1, "Anna steht wegen des neuen Bildes auf der Liste");
        let liste = b.kanka_pruefliste().unwrap();
        assert!(liste[0].unterschiede.contains(&"Bild".to_string()), "{:?}", liste[0].unterschiede);
        assert_eq!(fs::read(b.medien_ordner().join("kanka/bild-1.png")).unwrap(), b"PNG", "das alte Bild bleibt, solange du nicht übernimmst");
        b.kanka_entscheide("kanka100", true).unwrap();
        let anna = lies(&b, "kanka100");
        let bild = anna.kopf.bild.unwrap();
        assert_ne!(bild, "kanka/bild-1.png");
        assert_eq!(fs::read(b.medien_ordner().join(&bild)).unwrap(), b"PNG neu gemalt");
    }

    #[test]
    fn unveraendertes_bild_in_verschluesselter_welt_bleibt_wie_es_ist() {
        // Schritt 4c: Der Bildvergleich (B-46) verglich das Bild aus dem
        // Export mit der verschlüsselten Datei und hielt so jedes Bild für neu.
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let (id, s) = (crate::krypto::zufall(), crate::krypto::Schluessel::neu());
        crate::krypto::merke_schluessel(id, s);
        crate::krypto::verschluessle_unter(&tmp.path().join("Daten"), id);
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Text.</p>", true));
        let bild = b.medien_ordner().join("kanka/bild-1.png");
        assert!(crate::krypto::datei_ist_verschluesselt(&bild), "das Bild liegt verschlüsselt");

        // Derselbe Export noch einmal: kein Doppel, nichts im Abgleich.
        let e = importiere(&b, &export(&ordner, "<p>Text.</p>", true));
        assert_eq!((e.geaendert, e.bilder_kopiert), (0, 0), "{e:?}");
        assert!(b.kanka_pruefliste().unwrap().is_empty());
        let bilder: Vec<_> = fs::read_dir(b.medien_ordner().join("kanka")).unwrap().flatten().map(|d| d.file_name()).collect();
        assert_eq!(bilder.len(), 1, "kein Doppel: {bilder:?}");

        // Ein neu gemaltes Bild kommt dagegen in den Abgleich.
        export(&ordner, "<p>Text.</p>", true);
        fs::write(ordner.join("gallery/bild-1.png"), b"PNG neu gemalt").unwrap();
        let e = importiere(&b, &Export::lies(&ordner).unwrap());
        assert_eq!(e.geaendert, 1);
        assert!(b.kanka_pruefliste().unwrap()[0].unterschiede.contains(&"Bild".to_string()));
        crate::krypto::vergiss_schluessel(id);
    }

    #[test]
    fn ende_aus_anderem_kalender_wird_umgerechnet() {
        // B-32: Geburt im Kalender A (zwei Monate zu 10 Tagen), Tod in B (ein Monat zu 20 Tagen).
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        b.speichere_kanka_zuordnung(&format!("{ZUORDNUNG}\n[[regel]]\nmodul = \"calendars\"\nkategorie = \"Völker\"\nunter = \"Sterbliche\"\n")).unwrap();
        let ordner = tmp.path().join("export");
        export(&ordner, "", false);
        schreibe(&ordner, "calendars", "a.json", json!({"id": 1, "name": "Kalender A", "months": [{"name": "Eins", "length": 10}, {"name": "Zwei", "length": 10}], "entity": {"id": 301, "type": "", "is_private": false, "entry": ""}}));
        schreibe(&ordner, "calendars", "b.json", json!({"id": 2, "name": "Kalender B", "months": [{"name": "Lang", "length": 20}], "entity": {"id": 302, "type": "", "is_private": false, "entry": ""}}));
        schreibe(&ordner, "characters", "cora.json", json!({"id": 4, "name": "Cora", "entity": {"id": 103, "type": "NPC", "is_private": false, "entry": "",
            "reminders": [{"type_id": 2, "year": 1, "month": 1, "day": 1, "calendar_id": 1}, {"type_id": 3, "year": 2, "month": 1, "day": 15, "calendar_id": 2}]}}));
        let e = importiere(&b, &Export::lies(&ordner).unwrap());
        let cora = lies(&b, "kanka103");
        let zeit = cora.kopf.zeit.unwrap();
        assert_eq!(zeit.kalender.as_ref().map(|k| k.to_string()).as_deref(), Some("kanka301"), "es gilt der Kalender der Geburt");
        assert_eq!(zeit.von, Some(Weltdatum::tag(1, 1, 1)));
        assert_eq!(zeit.bis, Some(Weltdatum::tag(2, 2, 5)), "Tag 15 des Jahres 2 in B ist der 5. Zwei des Jahres 2 in A");
        let daten = &cora.kopf.herkunft["kanka"]["kalenderdaten"];
        assert_eq!(daten[0]["kalender"], json!("kanka302"), "das Kanka-Datum bleibt unter herkunft: {daten}");
        let bericht = fs::read_to_string(&e.bericht).unwrap();
        assert!(bericht.contains("umgerechnet"), "{bericht}");
    }

    #[test]
    fn eingelesene_kalenderregeln_bleiben_beim_erneuten_import() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Alt.</p>", true));
        let p = pfad(&b, "kanka110");
        let mut elfen = Artikel::lies_datei(&p).unwrap();
        elfen.kopf.weitere.insert("kalender".into(), json!({"monate": [{"name": "Eigener Monat", "tage": 403}]}));
        elfen.speichere_datei(&p).unwrap();
        export(&ordner, "<p>Alt.</p>", true);
        schreibe(&ordner, "races", "elfen.json", json!({"id": 10, "name": "Elfen", "entity": {"id": 110, "type": "Volk", "is_private": false, "entry": "<p>Neu.</p>"}}));
        importiere(&b, &Export::lies(&ordner).unwrap());
        b.kanka_entscheide("kanka110", true).unwrap();
        let elfen = lies(&b, "kanka110");
        assert_eq!(elfen.absaetze[0].text, "Neu.");
        assert_eq!(elfen.kopf.weitere["kalender"]["monate"][0]["tage"], json!(403), "die Regeln aus der App bleiben");
    }

    #[test]
    fn gleich_gebliebene_artikel_kommen_nicht_auf_die_liste() {
        // In Kanka und in der App gleich geändert: Die Fassungen sind 1:1
        // gleich, also bleibt alles still in der App-Fassung.
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Erste Fassung.</p>", true));
        let p = pfad(&b, "kanka100");
        let mut anna = Artikel::lies_datei(&p).unwrap();
        anna.absaetze[0].text = "Zweite Fassung.".into();
        anna.kopf.schlagworte = vec!["Eigen".into()];
        anna.speichere_datei(&p).unwrap();
        let vorher = fs::read(&p).unwrap();
        let e = importiere(&b, &export(&ordner, "<p>Zweite Fassung.</p>", true));
        assert_eq!((e.geaendert, e.gleich_geblieben), (0, 1));
        assert!(b.kanka_pruefliste().unwrap().is_empty());
        assert_eq!(fs::read(&p).unwrap(), vorher, "der Artikel bleibt unberührt");
        // Ändert Kanka danach wieder etwas, kommt er auf die Liste.
        importiere(&b, &export(&ordner, "<p>Dritte Fassung.</p>", true));
        assert_eq!(b.kanka_pruefliste().unwrap().len(), 1);
    }

    #[test]
    fn abgleich_kennt_unterschiede_und_auch_hier_geaendert() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Erste Fassung.</p>", true));
        let p = pfad(&b, "kanka100");
        let mut anna = Artikel::lies_datei(&p).unwrap();
        anna.absaetze[0].text = "Hier umgeschrieben.".into();
        anna.speichere_datei(&p).unwrap();
        importiere(&b, &export(&ordner, "<p>Zweite Fassung.</p>", true));
        let fall = &b.kanka_pruefliste().unwrap()[0];
        assert!(fall.hier_geaendert);
        assert_eq!(fall.unterschiede, ["Text"]);
        let (_, app, kanka) = b.kanka_fassungen("kanka100").unwrap();
        assert_eq!(app.unwrap().absaetze[0].text, "Hier umgeschrieben.");
        assert_eq!(kanka.unwrap().absaetze[0].text, "Zweite Fassung.");
    }

    #[test]
    fn eine_entscheidung_laesst_sich_zuruecknehmen() {
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        importiere(&b, &export(&ordner, "<p>Erste Fassung.</p>", true));
        importiere(&b, &export(&ordner, "<p>Zweite Fassung.</p>", false));
        let p = pfad(&b, "kanka100");
        let vorher = fs::read(&p).unwrap();
        let liste_vorher = b.kanka_pruefliste().unwrap();
        let stand_vorher = fs::read(b.kanka_ordner().join(STAND)).unwrap();

        // Übernehmen und zurück.
        let (_, r) = b.kanka_entscheide_mit_ruecknahme("kanka100", true).unwrap();
        assert_eq!(lies(&b, "kanka100").absaetze[0].text, "Zweite Fassung.");
        assert_eq!(b.kanka_nimm_zurueck(&r).unwrap(), liste_vorher);
        assert_eq!(fs::read(&p).unwrap(), vorher);
        assert_eq!(fs::read(b.kanka_ordner().join(STAND)).unwrap(), stand_vorher);
        // Danach geht die Übernahme noch einmal.
        b.kanka_entscheide("kanka100", true).unwrap();
        assert_eq!(lies(&b, "kanka100").absaetze[0].text, "Zweite Fassung.");

        // Ein entfernter Artikel in den Papierkorb und zurück.
        let (_, r) = b.kanka_entscheide_mit_ruecknahme("kanka101", true).unwrap();
        let mut unlesbar = Vec::new();
        assert!(!b.artikelverzeichnis(&mut unlesbar).contains_key("kanka101"));
        b.kanka_nimm_zurueck(&r).unwrap();
        assert!(b.artikelverzeichnis(&mut unlesbar).contains_key("kanka101"));
        assert_eq!(b.kanka_pruefliste().unwrap().len(), 1);

        // Wurde der Artikel seither anders geändert, bleibt er.
        let (_, r) = b.kanka_entscheide_mit_ruecknahme("kanka101", false).unwrap();
        let _ = r;
        importiere(&b, &export(&ordner, "<p>Dritte Fassung.</p>", true));
        let (_, r) = b.kanka_entscheide_mit_ruecknahme("kanka100", true).unwrap();
        let p = pfad(&b, "kanka100");
        let mut anna = Artikel::lies_datei(&p).unwrap();
        anna.absaetze[0].text = "Inzwischen anders.".into();
        anna.speichere_datei(&p).unwrap();
        assert!(matches!(b.kanka_nimm_zurueck(&r), Err(Fehler::ArtikelGeaendert(_))));
        assert_eq!(lies(&b, "kanka100").absaetze[0].text, "Inzwischen anders.");
    }

    #[test]
    fn umzugsnachweis_findet_jede_luecke() {
        // Z-01
        let tmp = tempfile::tempdir().unwrap();
        let b = bereich(tmp.path());
        let ordner = tmp.path().join("export");
        let text = "<p>Anna kennt den Turm.</p>";
        let ex = export(&ordner, text, true);
        let mut roh: Value = serde_json::from_str(&fs::read_to_string(ordner.join("characters/anna.json")).unwrap()).unwrap();
        roh["entity"]["relationships"] = json!([{"target_id": 102, "relation": "Freundin", "visibility_id": 1}]);
        fs::write(ordner.join("characters/anna.json"), roh.to_string()).unwrap();
        let _ = ex;
        let ex = Export::lies(&ordner).unwrap();
        importiere(&b, &ex);
        let n = b.kanka_umzugsnachweis(&ex).unwrap();
        assert_eq!((n.eintraege, n.vollstaendig), (5, 5), "{:?}", n.luecken);
        assert!(n.als_markdown().contains("5 von 5"));

        // Nach und nach geht etwas verloren.
        let p = pfad(&b, "kanka100");
        let mut anna = Artikel::lies_datei(&p).unwrap();
        anna.absaetze.clear();
        anna.kopf.felder.remove("volk");
        anna.kopf.beziehungen.clear();
        anna.speichere_datei(&p).unwrap();
        fs::remove_file(b.medien_ordner().join("kanka/bild-1.png")).unwrap();
        fs::remove_file(pfad(&b, "kanka120")).unwrap();
        let mut elfen = Artikel::lies_datei(&pfad(&b, "kanka110")).unwrap();
        elfen.kopf.titel = "Elfen".into();
        elfen.speichere_datei(&pfad(&b, "kanka110")).unwrap();

        let n = b.kanka_umzugsnachweis(&ex).unwrap();
        assert_eq!(n.vollstaendig, 3);
        let anna = n.luecken.iter().find(|l| l.kennung == "kanka100").unwrap();
        for teil in ["Text", "Bild", "Feld „Volk“", "Beziehung zu „Bert der Zweite“", "Beitrag „Geheimes“"] {
            assert!(anna.fehlt.iter().any(|f| f == teil), "{teil} fehlt nicht in {:?}", anna.fehlt);
        }
        let orden = n.luecken.iter().find(|l| l.kennung == "kanka120").unwrap();
        assert_eq!(orden.fehlt, ["der ganze Artikel"]);
        assert!(n.als_markdown().contains("| Anna & Co |"), "{}", n.als_markdown());
    }
}
