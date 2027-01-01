//! Die Spiele neben Kaiserle (0.6.24): Seite, Züge, Bilder, Ranglisten und
//! der Abgleich mit dem Dienst. Die Regeln stehen in `kaiserreich_kern::spiele`.
//!
//! Wie bei Kaiserle verlässt keine Lösung den Kern, bevor sie aufgedeckt ist.
//! Bilder kommen deshalb ohne ihren Dateinamen.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::{Arbeitsbereich, Datenordner};
use kaiserreich_kern::raetsel::tag_plus;
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::spiele::blind::{self, Blindansicht, Blindgruppe};
use kaiserreich_kern::spiele::rangliste::{self, Liste, Tafel};
use kaiserreich_kern::spiele::stand::{self, Bereichsstand, Brief, Hoeheransicht, Kaiserle, Nachschlag, Rateansicht, SPIELARTEN, Spielart, Tagesspiel, Uebersicht, Zeitansicht};
use kaiserreich_kern::spiele::{self, Spielefassung, Stufe};
use kaiserreich_kern::spiele::tages::{Netz, Raetselbericht, Raetseldatei, Vorrat, Welt};
use kaiserreich_kern::spiele::zuege::{self, Jahransicht, Laufansicht, Pruefung, Schritt, Viereransicht};
use kaiserreich_kern::wiki::{Verzeichnis, Wiki};
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::raetselbefehle::{Auskunft, NACHFRIST, RUECKBLICK, anzeigename, frage, heute, konto};
use crate::sammlerbefehle::{Weg, weg, wer};
use crate::wikibefehle::mit_bereich;
use crate::{Zustand, sperre};

/// Lesen, Spielen und Schreiben des Stands gehören zusammen.
static STAND: Mutex<()> = Mutex::new(());
/// Das zuletzt gebaute Netz mit der Sicht, aus der es entstand. In einer
/// großen Welt dauert es spürbar, und die Seite fragt bei jedem Öffnen.
static NETZ: Mutex<Option<(Arc<Verzeichnis>, Netz)>> = Mutex::new(None);
/// Davor gab es diese Spiele nicht.
const BEGINN: &str = "2026-12-31";

fn nein<T>(grund: &str) -> Result<T, Fehler> {
    Err(Fehler::Raetsel { grund: grund.into() })
}

/// Wie bei Kaiserle: Spieler haben ihre Fassung aus dem Abgleich, die
/// Spielleitung die bereitgelegte; mit `frisch` wird der Plan vorher gepflegt.
fn fassung(zustand: &Zustand, daten: &Datenordner, id: &str, frisch: bool) -> Result<Option<Spielefassung>, Fehler> {
    let bereich = daten.arbeitsbereich(id)?;
    if !bereich.angaben.einstellungen.wiki.raetsel {
        return Ok(None);
    }
    if sperre(&zustand.spieler).is_some() {
        return Ok(bereich.spielefassung());
    }
    let ganz = sperre(&zustand.betrachter).ist_spielleiter();
    if !frisch || !ganz {
        if let Some(f) = daten.bereitgelegte_spiele(&bereich) {
            return Ok(Some(f));
        }
        if !ganz {
            return Ok(None);
        }
    }
    // Zuerst Kaiserle: Dessen Charakter des Tages kommt hier nicht vor.
    crate::raetselbefehle::fassung(zustand, daten, id, true)?;
    mit_welt(zustand, id, |w, welt, offen, b| daten.bereite_spiele_fuer(b, &spiele::stoff(w, offen, w.aufbau), Some(welt), &heute()).map(Some))
}

/// Der Arbeitsbereich mit dem, was alle darin sehen.
fn mit_welt<T>(zustand: &Zustand, id: &str, tu: impl FnOnce(&Wiki, &Welt, &Verzeichnis, &Arbeitsbereich) -> Result<T, Fehler>) -> Result<T, Fehler> {
    mit_bereich(zustand, id, |w, einst, b| {
        let offen = zustand.wiki.sicht(&b.artikel_ordner(), &Betrachter::Zuschauer, w.verzeichnis);
        let medien = b.medien_ordner();
        let netz = {
            let mut merk = NETZ.lock().unwrap_or_else(|e| e.into_inner());
            match merk.as_ref().filter(|(s, _)| Arc::ptr_eq(s, &offen)) {
                Some((_, n)) => n.clone(),
                None => merk.insert((offen.clone(), Netz::aus(w.verzeichnis, &offen))).1.clone(),
            }
        };
        tu(w, &Welt::mit_netz(w.verzeichnis, &offen, w.aufbau, &medien, einst, netz), &offen, b)
    })
}

fn mit_nachschlag<T>(w: &Wiki, tu: impl FnOnce(&Nachschlag) -> T) -> T {
    let titel = |k: &str| w.verzeichnis.finde_str(k).map(|e| e.titel.clone());
    // Ohne Kalender stünde vor der Gründung nur ein Minus da (0.6.26).
    let jahr = |j: i32| {
        let t = w.standardjahr_in_worten(j);
        if t == j.to_string() && j < 0 { format!("{} v.d.g.K.", j.unsigned_abs()) } else { t }
    };
    tu(&Nachschlag { titel: &titel, jahr: &jahr })
}

/// Liest den Stand, lässt `tu` daran arbeiten und schreibt ihn, wenn er sich
/// geändert hat. `tag` ist der Tag, den die Seite zeigt: Nach Mitternacht
/// zählt kein Zug für das neue Spiel.
fn spiele_mit<T>(zustand: &Zustand, id: &str, tag: Option<&str>, tu: impl FnOnce(&mut Bereichsstand, &Spielefassung, &str, &Nachschlag) -> Result<T, Fehler>) -> Result<T, Fehler> {
    spiele_mit_wiki(zustand, id, tag, |s, f, heute, w| mit_nachschlag(w, |n| tu(s, f, heute, n)))
}

/// Ebenso, mit dem Wiki zum Lesen.
fn spiele_mit_wiki<T>(zustand: &Zustand, id: &str, tag: Option<&str>, tu: impl FnOnce(&mut Bereichsstand, &Spielefassung, &str, &Wiki) -> Result<T, Fehler>) -> Result<T, Fehler> {
    let (konto, daten, heute) = (konto(zustand)?, zustand.datenordner()?, heute());
    if tag.is_some_and(|t| t != heute) {
        return nein("Inzwischen ist ein neuer Tag, und es gibt neue Spiele.");
    }
    let Some(f) = fassung(zustand, &daten, id, false)? else { return nein("Hier gibt es gerade keine Spiele.") };
    mit_bereich(zustand, id, |w, _, _| {
        let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
        let mut alle = daten.lies_spielestand(&konto);
        let mut s = alle.bereiche.get(id).cloned().unwrap_or_default();
        let vorher = s.clone();
        let aus = tu(&mut s, &f, &heute, w)?;
        if s != vorher {
            alle.bereiche.insert(id.into(), s);
            daten.schreibe_spielestand(&konto, &alle)?;
        }
        Ok(aus)
    })
}

// ---------- Seite ----------

#[derive(Debug, Serialize)]
pub(crate) struct Spieleseite {
    tag: String,
    /// Fehlt, solange noch nichts zum Spielen angekommen ist.
    spiele: Option<Uebersicht>,
}

#[tauri::command]
pub(crate) async fn spiele_seite(zustand: State<'_, Zustand>, id: String) -> Result<Spieleseite, Fehler> {
    let (konto, daten, tag) = (konto(&zustand)?, zustand.datenordner()?, heute());
    let f = fassung(&zustand, &daten, &id, true)?;
    // Ist nur Kaiserle da, etwa vor dem Update der Spielleitung, steht es allein.
    let kaiserle = crate::raetselbefehle::fassung(&zustand, &daten, &id, false)?;
    if f.is_none() && kaiserle.is_none() {
        return Ok(Spieleseite { tag, spiele: None });
    }
    let f = f.unwrap_or_default();
    let raetselstand = daten.lies_raetselstand(&konto);
    let spiele = mit_bereich(&zustand, &id, |w, _, _| {
        let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
        let mut s = daten.lies_spielestand(&konto).bereiche.remove(&id).unwrap_or_default();
        s.bereinige(&f);
        Ok(mit_nachschlag(w, |n| stand::uebersicht(&f, &s, &Kaiserle { fassung: kaiserle.as_ref(), stand: &raetselstand }, &id, &tag, n)))
    })?;
    Ok(Spieleseite { tag, spiele: Some(spiele) })
}

// ---------- Höher oder Tiefer ----------

#[derive(Debug, Serialize)]
pub(crate) struct Hoeherseite {
    tag: String,
    spiel: Hoeheransicht,
}

fn hoeherseite(s: &Bereichsstand, f: &Spielefassung, tag: &str, n: &Nachschlag) -> Hoeherseite {
    Hoeherseite { tag: tag.into(), spiel: stand::hoeher(f.tage.get(tag), s.spiel(tag, Spielart::Hoeher), n) }
}

#[tauri::command]
pub(crate) async fn spiele_hoeher(zustand: State<'_, Zustand>, id: String) -> Result<Hoeherseite, Fehler> {
    spiele_mit(&zustand, &id, None, |s, f, tag, n| Ok(hoeherseite(s, f, tag, n)))
}

#[tauri::command]
pub(crate) async fn spiele_hoeher_antworten(zustand: State<'_, Zustand>, id: String, tag: String, schritt: usize, hoeher: bool) -> Result<Hoeherseite, Fehler> {
    spiele_mit(&zustand, &id, Some(&tag), |s, f, tag, n| {
        let Some(t) = f.tage.get(tag) else { return nein("Für heute ist noch nichts angekommen.") };
        s.entscheide(t, tag, schritt, hoeher)?;
        Ok(hoeherseite(s, f, tag, n))
    })
}

// ---------- Charakterraten ----------

#[derive(Debug, Serialize)]
pub(crate) struct Rateseite {
    tag: String,
    stufen: Vec<Rateansicht>,
}

fn rateseite(s: &Bereichsstand, f: &Spielefassung, tag: &str, n: &Nachschlag) -> Rateseite {
    Rateseite { tag: tag.into(), stufen: stand::raten(f.tage.get(tag), s, tag, n) }
}

#[tauri::command]
pub(crate) async fn spiele_raten(zustand: State<'_, Zustand>, id: String) -> Result<Rateseite, Fehler> {
    spiele_mit(&zustand, &id, None, |s, f, tag, n| Ok(rateseite(s, f, tag, n)))
}

#[tauri::command]
pub(crate) async fn spiele_raten_antworten(zustand: State<'_, Zustand>, id: String, tag: String, stufe: Stufe, kennung: String) -> Result<Rateseite, Fehler> {
    spiele_mit(&zustand, &id, Some(&tag), |s, f, tag, n| {
        let Some(t) = f.tage.get(tag) else { return nein("Für heute ist noch nichts angekommen.") };
        s.rate(t, tag, stufe, &kennung, f, n)?;
        Ok(rateseite(s, f, tag, n))
    })
}

#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Namensvorschlag {
    kennung: String,
    titel: String,
}

const VORSCHLAEGE: usize = 12;

/// Namen zum Vervollständigen, aus allen, die es zu raten gibt.
#[tauri::command]
pub(crate) async fn spiele_namen(zustand: State<'_, Zustand>, id: String, text: String) -> Result<Vec<Namensvorschlag>, Fehler> {
    let daten = zustand.datenordner()?;
    let Some(f) = fassung(&zustand, &daten, &id, false)? else { return Ok(Vec::new()) };
    mit_bereich(&zustand, &id, |w, _, _| Ok(vorschlaege(f.charaktere.iter().filter_map(|k| w.verzeichnis.finde_str(k)).map(|e| (e.kennung.als_str(), e.titel.as_str())), &text)))
}

fn vorschlaege<'a>(namen: impl Iterator<Item = (&'a str, &'a str)>, text: &str) -> Vec<Namensvorschlag> {
    use kaiserreich_kern::wiki::suche::grundform;
    let such = grundform(text.trim());
    if such.is_empty() {
        return Vec::new();
    }
    let mut aus: Vec<(u8, Namensvorschlag)> = namen
        .filter_map(|(kennung, titel)| {
            let t = grundform(titel);
            let rang = if t.starts_with(&such) { 0 } else if t.split_whitespace().any(|w| w.starts_with(&such)) { 1 } else if t.contains(&such) { 2 } else { return None };
            Some((rang, Namensvorschlag { kennung: kennung.into(), titel: titel.into() }))
        })
        .collect();
    aus.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| kaiserreich_kern::wiki::vergleich(&a.1.titel, &b.1.titel)));
    aus.truncate(VORSCHLAEGE);
    aus.into_iter().map(|(_, v)| v).collect()
}

// ---------- Bilder ----------

/// Breiter braucht es keine Karte.
const BREITE: u32 = 900;
const KARTENBREITE: u32 = 420;

/// Wo das Viertel bei „Schwer“ liegt: 0 ganz links oder oben, 1 ganz rechts
/// oder unten. Ausgelost aus Tag und Artikel, damit es bei allen dasselbe ist
/// (0.6.25, vorher um die festgelegte Bildmitte).
fn viertelstelle(tag: &str, kennung: &str) -> (f64, f64) {
    let h = Sha256::digest(format!("viertel\0{tag}\0{kennung}").as_bytes());
    let zahl = |i: usize| f64::from(u16::from_be_bytes([h[i], h[i + 1]])) / f64::from(u16::MAX);
    (zahl(0), zahl(2))
}

/// Rechnet ein Bild neu: Name, Herkunft und alles, was in der Datei noch
/// steht, bleiben zurück. Mit `viertel` kommt nur ein Viertel der Fläche mit,
/// an dieser Stelle.
fn neutral(roh: &[u8], breite: u32, viertel: Option<(f64, f64)>) -> Option<Vec<u8>> {
    let mut bild = image::load_from_memory(roh).ok()?;
    if let Some((x, y)) = viertel {
        let (w, h) = (bild.width(), bild.height());
        let (b, t) = ((w / 2).max(1), (h / 2).max(1));
        let ecke = |anteil: f64, ganz: u32, teil: u32| (anteil * f64::from(ganz - teil)).round() as u32;
        bild = bild.crop_imm(ecke(x, w, b), ecke(y, h, t), b, t);
    }
    if bild.width() > breite {
        bild = bild.resize(breite, u32::MAX, image::imageops::FilterType::Triangle);
    }
    let mut aus = std::io::Cursor::new(Vec::new());
    // Durchsichtige Bilder behalten ihren Grund.
    let art = if bild.color().has_alpha() { image::ImageFormat::Png } else { image::ImageFormat::Jpeg };
    bild.write_to(&mut aus, art).ok()?;
    Some(aus.into_inner())
}

/// Fehlt das Bild auf diesem Gerät, ist die Antwort leer.
fn bildantwort(zustand: &Zustand, id: &str, kennung: &str, breite: u32, viertel: Option<(f64, f64)>) -> Result<tauri::ipc::Response, Fehler> {
    let gefunden = mit_bereich(zustand, id, |w, _, _| Ok(w.verzeichnis.finde_str(kennung).and_then(|e| w.bildpfad(&e.bild))))?;
    let bild = gefunden.and_then(|pfad| neutral(&kaiserreich_kern::ablage::lies_bytes(pfad.as_ref()).ok()?, breite, viertel));
    Ok(tauri::ipc::Response::new(bild.unwrap_or_default()))
}

/// Das Bild einer Karte, die ihren Namen schon nennt.
#[tauri::command]
pub(crate) async fn spiele_kartenbild(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<tauri::ipc::Response, Fehler> {
    bildantwort(&zustand, &id, &kennung, KARTENBREITE, None)
}

/// Das Bild zu einer Stufe von Charakterraten; bei „Schwer“ vor der Antwort
/// nur ein ausgelostes Viertel.
#[tauri::command]
pub(crate) async fn spiele_ratebild(zustand: State<'_, Zustand>, id: String, tag: String, stufe: Stufe) -> Result<tauri::ipc::Response, Fehler> {
    let (kennung, fertig) = spiele_mit(&zustand, &id, Some(&tag), |s, f, tag, _| {
        let Some(b) = f.tage.get(tag).and_then(|t| t.raten.get(&stufe)) else { return nein("Dieses Bild gibt es heute nicht.") };
        Ok((b.kennung.clone(), s.spiel(tag, Spielart::von(stufe)).is_some_and(|x| x.fertig)))
    })?;
    bildantwort(&zustand, &id, &kennung, BREITE, (stufe == Stufe::Schwer && !fertig).then(|| viertelstelle(&tag, &kennung)))
}

// ---------- Wiki-Wettlauf (0.6.25) ----------

#[derive(Debug, Serialize)]
pub(crate) struct Laufseite {
    tag: String,
    spiel: Laufansicht,
    /// Die ersten Zeilen des Ziels.
    zielanfang: String,
    /// Der Artikel, in dem man steht, als HTML je Absatz.
    text: Vec<String>,
}

const ZIELANFANG: usize = 320;

fn laufseite(s: &Bereichsstand, f: &Spielefassung, tag: &str, w: &Wiki) -> Laufseite {
    let spiel = mit_nachschlag(w, |n| zuege::wettlauf(f, s, tag, n));
    let netz = &f.mehr.netz;
    let zielanfang = spiel.ziel.as_ref().map(|z| netz.anfang(w, &z.kennung, ZIELANFANG)).unwrap_or_default();
    let text = spiel.hier.as_ref().map(|h| netz.text(w, &h.kennung)).unwrap_or_default();
    Laufseite { tag: tag.into(), spiel, zielanfang, text }
}

#[tauri::command]
pub(crate) async fn spiele_wettlauf(zustand: State<'_, Zustand>, id: String) -> Result<Laufseite, Fehler> {
    spiele_mit_wiki(&zustand, &id, None, |s, f, tag, w| Ok(laufseite(s, f, tag, w)))
}

#[tauri::command]
pub(crate) async fn spiele_wettlauf_schritt(zustand: State<'_, Zustand>, id: String, tag: String, stufe: usize, schritt: Schritt) -> Result<Laufseite, Fehler> {
    spiele_mit_wiki(&zustand, &id, Some(&tag), |s, f, tag, w| {
        s.laufe(f, tag, stufe, &schritt)?;
        Ok(laufseite(s, f, tag, w))
    })
}

// ---------- Jahr schätzen (0.6.25) ----------

#[derive(Debug, Serialize)]
pub(crate) struct Jahrseite {
    tag: String,
    spiel: Jahransicht,
}

#[tauri::command]
pub(crate) async fn spiele_jahr(zustand: State<'_, Zustand>, id: String) -> Result<Jahrseite, Fehler> {
    spiele_mit(&zustand, &id, None, |s, f, tag, n| Ok(Jahrseite { tag: tag.into(), spiel: zuege::jahr(f, s, tag, n) }))
}

#[tauri::command]
pub(crate) async fn spiele_jahr_schaetzen(zustand: State<'_, Zustand>, id: String, tag: String, karte: usize, jahr: Option<u32>, davor: Option<bool>) -> Result<Jahrseite, Fehler> {
    spiele_mit(&zustand, &id, Some(&tag), |s, f, tag, n| {
        s.schaetze(f, tag, karte, jahr, davor)?;
        Ok(Jahrseite { tag: tag.into(), spiel: zuege::jahr(f, s, tag, n) })
    })
}

// ---------- Vierergruppen (0.6.25) ----------

#[derive(Debug, Serialize)]
pub(crate) struct Viererseite {
    tag: String,
    spiel: Viereransicht,
    /// Nur als Antwort auf „Prüfen“.
    ergebnis: Option<Pruefung>,
}

#[tauri::command]
pub(crate) async fn spiele_vierer(zustand: State<'_, Zustand>, id: String) -> Result<Viererseite, Fehler> {
    spiele_mit(&zustand, &id, None, |s, f, tag, _| Ok(Viererseite { tag: tag.into(), spiel: zuege::vierer(f, s, tag), ergebnis: None }))
}

#[tauri::command]
pub(crate) async fn spiele_vierer_pruefen(zustand: State<'_, Zustand>, id: String, tag: String, felder: Vec<u8>) -> Result<Viererseite, Fehler> {
    spiele_mit(&zustand, &id, Some(&tag), |s, f, tag, _| {
        let ergebnis = Some(s.pruefe_vier(f, tag, &felder)?);
        Ok(Viererseite { tag: tag.into(), spiel: zuege::vierer(f, s, tag), ergebnis })
    })
}

// ---------- Rätsel einlesen (0.6.25) ----------

/// Bis wann die eingelesenen Rätsel reichen. Nur für die Spielleitung.
#[tauri::command]
pub(crate) async fn spiele_vorrat(zustand: State<'_, Zustand>, id: String) -> Result<Vorrat, Fehler> {
    let daten = zustand.datenordner()?;
    daten.raetselvorrat(&daten.arbeitsbereich(&id)?, &heute())
}

/// Nur Anzahlen: Die Spielleitung spielt selbst mit.
#[derive(Debug, Serialize)]
pub(crate) struct Eingelesen {
    bericht: Raetselbericht,
    vorrat: Vorrat,
}

const GROESSTE_RAETSELDATEI: u64 = 32 * 1024 * 1024;

fn lies_raetsel(zustand: &Zustand, id: &str, pfade: &[PathBuf]) -> Result<Eingelesen, Fehler> {
    let mut dateien = Vec::new();
    for pfad in pfade {
        if std::fs::metadata(pfad).is_ok_and(|m| m.len() > GROESSTE_RAETSELDATEI) {
            return nein("Diese Datei ist zu groß für eine Rätseldatei.");
        }
        let Ok(bytes) = std::fs::read(pfad) else { return nein("Die Datei lässt sich nicht lesen.") };
        dateien.push(Raetseldatei::lies(&bytes)?);
    }
    let bericht = mit_welt(zustand, id, |_, welt, _, b| b.lies_raetsel_ein(dateien, welt, &heute()))?;
    let daten = zustand.datenordner()?;
    // Gleich spielbar, nicht erst mit der nächsten Spielseite.
    fassung(zustand, &daten, id, true)?;
    Ok(Eingelesen { bericht, vorrat: daten.raetselvorrat(&daten.arbeitsbereich(id)?, &heute())? })
}

/// Lässt Rätseldateien wählen und liest sie ein. `None`, wenn die
/// Spielleitung abbricht.
#[tauri::command]
pub(crate) async fn spiele_raetsel_einlesen(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<Eingelesen>, Fehler> {
    let wahl = app.dialog().file().set_title("Rätsel für die Spiele einlesen").add_filter("Rätseldatei (.json)", &["json"]).blocking_pick_files();
    let pfade: Vec<PathBuf> = wahl.into_iter().flatten().filter_map(|w| w.into_path().ok()).collect();
    if pfade.is_empty() { Ok(None) } else { lies_raetsel(&zustand, &id, &pfade).map(Some) }
}

// ---------- Zeitstrahl ----------

#[tauri::command]
pub(crate) async fn spiele_zeitstrahl(zustand: State<'_, Zustand>, id: String) -> Result<Zeitansicht, Fehler> {
    spiele_mit(&zustand, &id, None, |s, f, _, n| {
        s.bereinige(f);
        Ok(stand::zeitstrahl(f, &s.zeit, n))
    })
}

#[tauri::command]
pub(crate) async fn spiele_zeitstrahl_beginnen(zustand: State<'_, Zustand>, id: String) -> Result<Zeitansicht, Fehler> {
    spiele_mit(&zustand, &id, None, |s, f, heute, n| {
        s.beginne_zeitstrahl(f, heute)?;
        Ok(stand::zeitstrahl(f, &s.zeit, n))
    })
}

#[tauri::command]
pub(crate) async fn spiele_zeitstrahl_legen(zustand: State<'_, Zustand>, id: String, stelle: usize, punkte: u32) -> Result<Zeitansicht, Fehler> {
    spiele_mit(&zustand, &id, None, |s, f, heute, n| {
        s.lege(f, stelle, punkte, heute)?;
        Ok(stand::zeitstrahl(f, &s.zeit, n))
    })
}

// ---------- Blindranking ----------

#[derive(Debug, Serialize)]
pub(crate) struct Blindkategorie {
    typ: String,
    name: String,
    anzahl: usize,
    /// Unter-Kategorien mit ihrer Zahl.
    unter: Vec<(String, usize)>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Blindseite {
    #[serde(flatten)]
    ansicht: Blindansicht,
    kategorien: Vec<Blindkategorie>,
}

fn blindzug(zustand: &Zustand, id: &str, tu: impl FnOnce(&mut Bereichsstand, &Spielefassung, &str, &Nachschlag) -> Result<(), Fehler>) -> Result<Blindansicht, Fehler> {
    let name = anzeigename(zustand);
    spiele_mit(zustand, id, None, |s, f, heute, n| {
        tu(s, f, heute, n)?;
        s.frische_blind(f, heute, n);
        Ok(blind::ansicht(f, &s.blind, &name, n))
    })
}

#[tauri::command]
pub(crate) async fn spiele_blind(zustand: State<'_, Zustand>, id: String) -> Result<Blindseite, Fehler> {
    let name = anzeigename(&zustand);
    let (ansicht, zahlen) = spiele_mit(&zustand, &id, None, |s, f, heute, n| {
        s.frische_blind(f, heute, n);
        let zaehle = |typ: &str, unter: Option<&str>| blind::verfuegbar(f, &[Blindgruppe { typ: typ.into(), unter: unter.map(Into::into) }], n);
        let zahlen: Vec<_> = f.artikel.iter().map(|(typ, u)| (typ.clone(), zaehle(typ, None), u.keys().filter(|u| !u.is_empty()).map(|u| (u.clone(), zaehle(typ, Some(u)))).collect::<BTreeMap<_, _>>())).collect();
        Ok((blind::ansicht(f, &s.blind, &name, n), zahlen))
    })?;
    let kategorien = mit_bereich(&zustand, &id, |w, _, _| {
        // In der Reihenfolge des Wikis.
        Ok(w.aufbau
            .kategorien
            .iter()
            .filter_map(|k| {
                let (_, anzahl, unter) = zahlen.iter().find(|(typ, n, _)| *typ == k.kennung && *n > 0)?;
                let unter = k.unter.iter().filter_map(|u| Some((u.clone(), *unter.get(u).filter(|n| **n > 0)?))).collect();
                Some(Blindkategorie { typ: k.kennung.clone(), name: k.name.clone(), anzahl: *anzahl, unter })
            })
            .collect())
    })?;
    Ok(Blindseite { ansicht, kategorien })
}

/// Wie viele Artikel eine Auswahl hergibt.
#[tauri::command]
pub(crate) async fn spiele_blind_zahl(zustand: State<'_, Zustand>, id: String, gruppen: Vec<Blindgruppe>) -> Result<usize, Fehler> {
    spiele_mit(&zustand, &id, None, |_, f, _, n| Ok(blind::verfuegbar(f, &gruppen, n)))
}

#[tauri::command]
pub(crate) async fn spiele_blind_beginnen(zustand: State<'_, Zustand>, id: String, gruppen: Vec<Blindgruppe>, anzahl: usize, motto: String) -> Result<Blindansicht, Fehler> {
    blindzug(&zustand, &id, |s, f, _, n| s.beginne_blind(f, &gruppen, anzahl, &motto, n))
}

#[tauri::command]
pub(crate) async fn spiele_blind_code(zustand: State<'_, Zustand>, id: String, code: String) -> Result<Blindansicht, Fehler> {
    blindzug(&zustand, &id, |s, f, _, n| s.beginne_blind_mit(f, &code, n))
}

#[tauri::command]
pub(crate) async fn spiele_blind_setzen(zustand: State<'_, Zustand>, id: String, schritt: usize, platz: usize) -> Result<Blindansicht, Fehler> {
    blindzug(&zustand, &id, |s, f, heute, n| s.setze_blind(f, schritt, platz, heute, n))
}

/// Verwirft die laufende Runde.
#[tauri::command]
pub(crate) async fn spiele_blind_abbrechen(zustand: State<'_, Zustand>, id: String) -> Result<Blindansicht, Fehler> {
    blindzug(&zustand, &id, |s, _, _, _| {
        s.verwirf_blind();
        Ok(())
    })
}

#[tauri::command]
pub(crate) async fn spiele_blind_loeschen(zustand: State<'_, Zustand>, id: String, liste: String) -> Result<Blindansicht, Fehler> {
    blindzug(&zustand, &id, |s, _, _, _| {
        s.loesche_blind(&liste);
        Ok(())
    })
}

// ---------- Ranglisten ----------

/// Fehlt, solange die App der Spielleitung noch keine gerechnet hat.
#[tauri::command]
pub(crate) async fn spiele_rangliste(zustand: State<'_, Zustand>, id: String, liste: Liste) -> Result<Option<Tafel>, Fehler> {
    let (konto, daten) = (konto(&zustand)?, zustand.datenordner()?);
    let f = fassung(&zustand, &daten, &id, liste == Liste::Kaiserle)?;
    Ok(f.and_then(|f| f.ranglisten).map(|r| rangliste::tafel(&r, liste, &konto, &heute())))
}

// ---------- Über den Dienst ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Mitspieler {
    konto: String,
    name: String,
    punkte: u32,
    geloest: bool,
}

/// Wer ein Spiel von heute beendet hat, außer einem selbst.
pub(crate) type Mitspielende = BTreeMap<Spielart, Vec<Mitspieler>>;

/// Gleicht die Spiele eines Arbeitsbereichs mit dem Dienst ab, wie Kaiserle:
/// erst holen, dann schicken, was dort fehlt.
fn gleiche_ab(weg: &Weg, daten: &Datenordner, konto: &str, name: &str, bereich: &str, f: &Spielefassung, heute: &str) -> Result<Mitspielende, Fehler> {
    let arten: BTreeMap<String, Spielart> = SPIELARTEN.iter().map(|a| (stand::fach(bereich, *a), *a)).collect();
    let zuletzt = tag_plus(heute, -NACHFRIST);
    let abgeglichen = daten.lies_spielestand(konto).bereiche.get(bereich).map(|s| s.abgeglichen.clone()).filter(|t| !t.is_empty());
    let fruehestens = tag_plus(heute, -RUECKBLICK).max(BEGINN.into());
    let mut tag = abgeglichen.map(|t| tag_plus(&t, -NACHFRIST)).unwrap_or_default().max(fruehestens).min(zuletzt.clone());
    let mut fragen = Vec::new();
    while tag.as_str() <= heute {
        fragen.extend(arten.keys().map(|fach| json!({ "fach": fach, "tag": tag })));
        tag = tag_plus(&tag, 1);
    }
    let erste = frage(weg, fragen)?;
    let uebernimm = |auskuenfte: &[Auskunft], fertig: bool| -> Result<Vec<serde_json::Value>, Fehler> {
        let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
        let mut alle = daten.lies_spielestand(konto);
        let s = alle.bereiche.entry(bereich.into()).or_default();
        for a in auskuenfte {
            let (Some(art), Some(e)) = (arten.get(&a.fach), &a.eigenes) else { continue };
            if let Some(b) = f.oeffne_brief(bereich, &a.tag, *art, &e.daten) {
                s.uebernimm(&a.tag, *art, &b.spiel);
            }
        }
        s.abgeglichen = heute.into();
        let rekorde: BTreeMap<String, u32> = if fertig { BTreeMap::new() } else { s.zeit.zu_melden(heute, NACHFRIST).into_iter().collect() };
        let neue = auskuenfte
            .iter()
            .filter(|a| !fertig && a.tag >= zuletzt && !a.eigenes.as_ref().is_some_and(|e| e.fertig))
            .filter_map(|a| {
                let art = *arten.get(&a.fach)?;
                let spiel = if art == Spielart::Zeitstrahl {
                    Tagesspiel { punkte: *rekorde.get(&a.tag)?, geloest: true, fertig: true, ..Default::default() }
                } else {
                    s.mein(&a.tag, art).filter(|e| !e.gesendet && (e.spiel.fertig || !e.spiel.schritte.is_empty() || !e.spiel.zuege.is_empty()))?.spiel.clone()
                };
                let fertig = spiel.fertig;
                let neu = f.verschliesse_brief(bereich, &a.tag, art, &Brief { name: name.into(), spiel })?;
                Some(json!({ "fach": a.fach, "tag": a.tag, "neu": { "daten": neu, "fertig": fertig }, "davor": a.eigenes.as_ref().map(|e| &e.daten) }))
            })
            .collect();
        daten.schreibe_spielestand(konto, &alle)?;
        Ok(neue)
    };
    let neue = uebernimm(&erste, false)?;
    let zweite = if neue.is_empty() { Vec::new() } else { frage(weg, neue)? };
    uebernimm(&zweite, true)?;

    let mut aus = Mitspielende::new();
    for a in erste.iter().chain(&zweite).filter(|a| a.tag == heute) {
        let (Some(art), Some(andere)) = (arten.get(&a.fach), &a.andere) else { continue };
        if *art == Spielart::Zeitstrahl {
            continue;
        }
        let mut leute: Vec<_> =
            andere.iter().filter_map(|(k, d)| Some((k, f.oeffne_brief(bereich, heute, *art, d)?))).map(|(k, b)| Mitspieler { konto: k.clone(), name: b.name, punkte: b.spiel.punkte, geloest: b.spiel.geloest }).collect();
        leute.sort_by(|a, b| b.punkte.cmp(&a.punkte).then_with(|| kaiserreich_kern::wiki::vergleich(&a.name, &b.name)));
        aus.insert(*art, leute);
    }
    Ok(aus)
}

/// Gleicht mit dem Dienst ab und liefert, wer heute wie weit kam. `None` ohne Server.
#[tauri::command]
pub(crate) async fn spiele_abgleichen(app: AppHandle, id: String) -> Result<Option<Mitspielende>, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let (konto, daten) = (konto(&zustand)?, zustand.datenordner()?);
        match (fassung(&zustand, &daten, &id, false)?, weg(&zustand)) {
            (Some(f), Some((weg, _, k))) if k == konto => gleiche_ab(&weg, &daten, &konto, &anzeigename(&zustand), &id, &f, &heute()).map(Some),
            _ => Ok(None),
        }
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// Schickt nach, was offline gespielt wurde, auch ohne offene Spielseite.
pub(crate) fn sende_offene(zustand: &Zustand) -> Result<(), Fehler> {
    let (Some(konto), Ok(daten)) = (wer(zustand), zustand.datenordner()) else { return Ok(()) };
    let tag = heute();
    let zuletzt = tag_plus(&tag, -NACHFRIST);
    for (id, s) in daten.lies_spielestand(&konto).bereiche {
        let offen = s.wartet(&zuletzt) || !s.zeit.clone().zu_melden(&tag, NACHFRIST).is_empty();
        if !offen {
            continue;
        }
        let (Ok(Some(f)), Some((weg, _, k))) = (fassung(zustand, &daten, &id, false), weg(zustand)) else { continue };
        if k == konto {
            gleiche_ab(&weg, &daten, &konto, &anzeigename(zustand), &id, &f, &tag)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "spiele_tests.rs"]
mod tests;
