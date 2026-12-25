//! Der Ordner „Wiki-Texte“ (0.5.5): Schalter und Nachziehen.
//!
//! Der Schalter gehört zu diesem PC und diesem Datenordner. Er steht deshalb
//! beim Windows-Konto und nicht im Datenordner: So reist er weder mit dem
//! Abgleich noch mit einer Sicherung zu einem anderen PC.
//!
//! Ein Faden schaut jede Sekunde nach, ob sich etwas geändert hat, gleich ob
//! durch Speichern, Löschen, Umbenennen oder den Abgleich der Geräte. Nur
//! solange die Spielleitung angemeldet ist, schreibt er.

use std::collections::{BTreeMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, atomic::Ordering};
use std::time::{Duration, Instant};

use kaiserreich_kern::datenordner::{Arbeitsbereich, Datenordner};
use kaiserreich_kern::wiki::Verzeichnis;
use kaiserreich_kern::wikitexte::zusammen::{Bestand, GRENZE, Uebersicht};
use kaiserreich_kern::wikitexte::{self, Schreiber};
use kaiserreich_kern::{Fehler, ablage, platte, raetsel};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::{Zustand, melde, sperre};

/// Auch ohne bemerkte Änderung wird so oft nachgesehen, etwa für Dateien,
/// die von außen kamen.
const SICHERHEITSNETZ: Duration = Duration::from_secs(10 * 60);
/// Klappte es nicht, so lange bis zum nächsten Versuch.
const NOCHMAL: Duration = Duration::from_secs(30);

/// Der Merkzettel beim Windows-Konto: eingeschaltet, und wo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Zettel {
    datenordner: PathBuf,
    ordner: PathBuf,
}

/// Was der Faden weiß.
#[derive(Debug, Default)]
pub(crate) struct Textlage {
    /// Schreibt gerade; wer den Schalter umlegt, wartet darauf.
    arbeit: Mutex<Arbeit>,
    anzeige: Mutex<Anzeige>,
}

#[derive(Debug, Default)]
struct Arbeit {
    schreiber: Option<Schreiber>,
    /// Woraus der letzte Durchgang entstand.
    stand: Option<u64>,
    zaehler: Option<u64>,
    zuletzt: Option<Instant>,
    nicht_vor: Option<Instant>,
}

#[derive(Debug, Clone, Default)]
struct Anzeige {
    artikel: Option<usize>,
    problem: Option<String>,
}

/// Was die Einstellungen zeigen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Textstand {
    an: bool,
    ordner: String,
    /// Der Ort sieht nach einem Ordner aus, der sich von selbst hochlädt.
    cloud: bool,
    /// So viele Artikel liegen dort; `None`, solange es noch nicht feststeht.
    artikel: Option<usize>,
    problem: Option<String>,
    /// Ordner von Datenordnern, die es an ihrem Platz nicht mehr gibt.
    verwaist: Vec<String>,
}

fn abgelehnt(grund: &str) -> Fehler {
    Fehler::Wikitexte { grund: grund.into() }
}

fn zettelordner(zustand: &Zustand) -> Result<PathBuf, Fehler> {
    zustand.umgebung.merkdatei.as_deref().and_then(Path::parent).map(|o| o.join("wikitexte")).ok_or_else(|| abgelehnt("Auf diesem Gerät gibt es keinen Platz, um sich den Schalter zu merken."))
}

fn zetteldatei(zustand: &Zustand, daten: &Datenordner) -> Result<PathBuf, Fehler> {
    Ok(zettelordner(zustand)?.join(format!("{}.json", wikitexte::merkname(&daten.wurzel))))
}

fn lies_zettel(datei: &Path) -> Option<Zettel> {
    serde_json::from_slice(&std::fs::read(datei).ok()?).ok()
}

fn zettel(zustand: &Zustand, daten: &Datenordner) -> Option<Zettel> {
    lies_zettel(&zetteldatei(zustand, daten).ok()?)
}

/// Nur die Spielleitung, nie ein Spieler und nie ein Spielerordner. Die
/// Testansicht „als Spieler“ ändert daran nichts: Geschrieben wird immer aus
/// dem ganzen Wiki.
fn darf(zustand: &Zustand) -> Option<Datenordner> {
    let daten = zustand.datenordner().ok()?;
    let angemeldet = sperre(&zustand.anmeldung).is_some() || !daten.ist_geschuetzt();
    (angemeldet && sperre(&zustand.spieler).is_none() && !daten.ist_spielerordner()).then_some(daten)
}

/// Das ganze Verzeichnis als Kopie, unabhängig vom Betrachter.
fn ganz(zustand: &Zustand, bereich: &Arbeitsbereich) -> Result<Verzeichnis, Fehler> {
    let ordner = bereich.artikel_ordner();
    let eintrag = sperre(&zustand.wiki.0).entry(ordner.clone()).or_insert_with(|| Arc::new(Mutex::new(Verzeichnis::neu(&ordner)))).clone();
    let mut v = sperre(&eintrag);
    v.aktualisiere_falls_noetig()?;
    Ok(v.clone())
}

fn fingerabdruck(bereich: &Arbeitsbereich, v: &Verzeichnis) -> Result<u64, Fehler> {
    let mut h = DefaultHasher::new();
    bereich.ordner.hash(&mut h);
    v.stand_nr().hash(&mut h);
    format!("{:?}{:?}", bereich.angaben, bereich.aufbau()?).hash(&mut h);
    if let Ok(m) = std::fs::metadata(bereich.ordner.join(raetsel::TIPPDATEI)) {
        (m.len(), m.modified().ok()).hash(&mut h);
    }
    Ok(h.finish())
}

/// Ein Durchgang. `Ok(None)`, wenn nichts zu tun war.
fn ziehe_nach(zustand: &Zustand, daten: &Datenordner, zettel: &Zettel, a: &mut Arbeit) -> Result<Option<usize>, Fehler> {
    // Ein abgezogener Stick ist kein leeres Wiki.
    if daten.kennung().is_none() {
        return Err(abgelehnt("Der Datenordner ist gerade nicht erreichbar. Die Wiki-Texte bleiben, wie sie sind."));
    }
    // Vorher lesen: Was währenddessen gespeichert wird, kommt gleich danach.
    let zaehler = ablage::aenderungen();
    if a.schreiber.as_ref().is_none_or(|s| s.ordner() != zettel.ordner) {
        *a = Arbeit { schreiber: Some(Schreiber::neu(&zettel.ordner, &daten.wurzel)), ..Default::default() };
    }
    let (mut unberuehrt, mut problem) = (HashSet::new(), None);
    let mut welten = Vec::new();
    let mut h = DefaultHasher::new();
    for e in daten.arbeitsbereiche()? {
        let gelesen = e.ergebnis.and_then(|b| {
            let v = ganz(zustand, &b)?;
            fingerabdruck(&b, &v)?.hash(&mut h);
            Ok((b, v))
        });
        match gelesen {
            Ok(w) => welten.push(w),
            Err(f) => {
                unberuehrt.insert(e.ordner.file_name().unwrap_or_default().to_string_lossy().into_owned());
                problem = Some(f);
            }
        }
    }
    let stand = h.finish();
    if problem.is_none() && a.stand == Some(stand) {
        (a.zaehler, a.zuletzt) = (Some(zaehler), Some(Instant::now()));
        return Ok(None);
    }
    a.stand = None;
    let mut soll = BTreeMap::new();
    for (b, v) in &welten {
        match wikitexte::texte(b, v) {
            Ok(t) => soll.extend(t),
            Err(f) => {
                unberuehrt.insert(b.ordnername());
                problem = Some(f);
            }
        }
    }
    // Abgemeldet, während gelesen wurde: Dann gilt das Ergebnis nicht mehr.
    if darf(zustand).is_none_or(|d| d.wurzel != daten.wurzel) {
        return Err(Fehler::Abgebrochen);
    }
    let d = a.schreiber.as_mut().expect("eben gesetzt").gleiche_ab(&soll, &unberuehrt)?;
    if let Some(f) = problem {
        return Err(f);
    }
    (a.stand, a.zaehler, a.zuletzt) = (Some(stand), Some(zaehler), Some(Instant::now()));
    Ok(Some(d.artikel))
}

/// Sieht nach, ob etwas zu tun ist, und tut es. Meldet, ob sich die Anzeige
/// geändert hat.
fn runde(zustand: &Zustand) -> bool {
    let Some(daten) = darf(zustand) else { return false };
    let mut a = sperre(&zustand.wikitexte.arbeit);
    let Some(zettel) = zettel(zustand, &daten) else { return false };
    let jetzt = Instant::now();
    if a.nicht_vor.is_some_and(|n| jetzt < n) {
        return false;
    }
    let selber_ort = a.schreiber.as_ref().is_some_and(|s| s.ordner() == zettel.ordner);
    if selber_ort && a.zaehler == Some(ablage::aenderungen()) && a.zuletzt.is_some_and(|z| z.elapsed() < SICHERHEITSNETZ) {
        return false;
    }
    let ergebnis = ziehe_nach(zustand, &daten, &zettel, &mut a);
    a.nicht_vor = None;
    let mut anzeige = sperre(&zustand.wikitexte.anzeige);
    match ergebnis {
        Ok(None) => anzeige.problem.take().is_some(),
        Ok(Some(n)) => {
            *anzeige = Anzeige { artikel: Some(n), problem: None };
            true
        }
        Err(Fehler::Abgebrochen | Fehler::Gesperrt) => false,
        Err(f) => {
            a.nicht_vor = Some(Instant::now() + NOCHMAL);
            let neu = Some(f.to_string());
            std::mem::replace(&mut anzeige.problem, neu.clone()) != neu
        }
    }
}

pub(crate) fn starte_wache(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(Ordering::Relaxed) {
                return;
            }
            if runde(&zustand) {
                melde(&app, "wikitexte", "app", ());
            }
        }
    });
}

fn stand(zustand: &Zustand) -> Result<Textstand, Fehler> {
    let daten = darf(zustand).ok_or(Fehler::NurSpielleitung)?;
    let eigener = zetteldatei(zustand, &daten)?;
    let da = lies_zettel(&eigener);
    let ordner = match &da {
        Some(z) => z.ordner.clone(),
        None => wikitexte::ordner_neben(&daten.wurzel)?,
    };
    let anzeige = da.as_ref().map(|_| sperre(&zustand.wikitexte.anzeige).clone()).unwrap_or_default();
    let mut verwaist: Vec<String> = std::fs::read_dir(zettelordner(zustand)?)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path() != eigener)
        .filter_map(|e| lies_zettel(&e.path()))
        .filter(|z| z.ordner.is_dir() && !z.datenordner.is_dir() && z.ordner != ordner)
        .map(|z| z.ordner.to_string_lossy().into_owned())
        .collect();
    verwaist.sort();
    Ok(Textstand { an: da.is_some(), cloud: wikitexte::in_einer_cloud(&ordner), ordner: ordner.to_string_lossy().into_owned(), artikel: anzeige.artikel, problem: anzeige.problem, verwaist })
}

fn schalte_ein(zustand: &Zustand) -> Result<(), Fehler> {
    let daten = darf(zustand).ok_or(Fehler::NurSpielleitung)?;
    let datei = zetteldatei(zustand, &daten)?;
    let neu = Zettel { datenordner: daten.wurzel.clone(), ordner: wikitexte::ordner_neben(&daten.wurzel)? };
    let mut a = sperre(&zustand.wikitexte.arbeit);
    *a = Arbeit::default();
    // Erst den Zettel: Endet die App mittendrin, macht sie beim nächsten Mal weiter.
    platte::create_dir_all(datei.parent().expect("liegt in einem Ordner")).and_then(|_| platte::write(&datei, serde_json::to_vec_pretty(&neu).expect("immer schreibbar"))).map_err(|e| abgelehnt(&format!("Der Schalter lässt sich nicht merken: {e}")))?;
    match ziehe_nach(zustand, &daten, &neu, &mut a) {
        Ok(n) => {
            *sperre(&zustand.wikitexte.anzeige) = Anzeige { artikel: n, problem: None };
            Ok(())
        }
        Err(f) => {
            if a.schreiber.as_ref().is_some_and(Schreiber::angelegt) {
                // Ein Teil liegt schon dort. Der Schalter bleibt an, zeigt
                // das Problem, und der Faden versucht es weiter.
                a.nicht_vor = Some(Instant::now() + NOCHMAL);
                *sperre(&zustand.wikitexte.anzeige) = Anzeige { artikel: None, problem: Some(f.to_string()) };
                return Ok(());
            }
            let _ = platte::remove_file(&datei);
            Err(f)
        }
    }
}

/// Entfernt den Ordner und merkt sich „aus“. `true`, wenn eigene Dateien
/// darin liegen blieben.
fn schalte_aus(zustand: &Zustand) -> Result<bool, Fehler> {
    let daten = darf(zustand).ok_or(Fehler::NurSpielleitung)?;
    let datei = zetteldatei(zustand, &daten)?;
    let mut a = sperre(&zustand.wikitexte.arbeit);
    let Some(z) = lies_zettel(&datei) else { return Ok(false) };
    let uebrig = Schreiber::neu(&z.ordner, &daten.wurzel).entferne()?;
    platte::remove_file(&datei).map_err(|e| abgelehnt(&format!("Der Schalter lässt sich nicht umlegen: {e}")))?;
    *a = Arbeit::default();
    *sperre(&zustand.wikitexte.anzeige) = Anzeige::default();
    Ok(uebrig)
}

#[tauri::command]
pub(crate) async fn wikitexte_stand(zustand: State<'_, Zustand>) -> Result<Textstand, Fehler> {
    stand(&zustand)
}

/// Danach liegt auch Geheimes offen auf der Platte. Deshalb braucht es noch
/// einmal das Passwort.
#[tauri::command]
pub(crate) async fn wikitexte_einschalten(zustand: State<'_, Zustand>, passwort: Option<String>) -> Result<Textstand, Fehler> {
    if zustand.datenordner()?.ist_geschuetzt() {
        crate::schutzbefehle::mit_passwort(&zustand, passwort.as_deref().unwrap_or_default())?;
    }
    schalte_ein(&zustand)?;
    stand(&zustand)
}

#[derive(Debug, Serialize)]
pub(crate) struct Ausgeschaltet {
    stand: Textstand,
    eigene_dateien: bool,
}

#[tauri::command]
pub(crate) async fn wikitexte_ausschalten(zustand: State<'_, Zustand>) -> Result<Ausgeschaltet, Fehler> {
    let eigene_dateien = schalte_aus(&zustand)?;
    Ok(Ausgeschaltet { stand: stand(&zustand)?, eigene_dateien })
}

// ---------- „Für KI zusammenstellen“ (0.5.8) ----------

/// Die Datei zu diesen Kernartikeln, immer aus dem ganzen Wiki und auch ohne
/// den Ordner „Wiki-Texte“.
fn stelle_zusammen(zustand: &Zustand, id: &str, kern: &[String], auftrag: &str) -> Result<(String, Uebersicht), Fehler> {
    let bereich = darf(zustand).ok_or(Fehler::NurSpielleitung)?.arbeitsbereich(id)?;
    let texte = wikitexte::texte(&bereich, &ganz(zustand, &bereich)?)?;
    Bestand::neu(&texte).zusammenstellung(kern, auftrag, GRENZE).ok_or_else(|| Fehler::ArtikelFehlt(kern.first().cloned().unwrap_or_default()))
}

/// Sie enthält auch Geheimes: nie in den Datenordner, der mit Abgleich und
/// Sicherung reist, und nie zwischen die Dateien der App.
fn pruefe_ziel(zustand: &Zustand, ziel: &Path) -> Result<(), Fehler> {
    let daten = darf(zustand).ok_or(Fehler::NurSpielleitung)?;
    let mut verboten = vec![daten.wurzel.clone()];
    verboten.extend(wikitexte::ordner_neben(&daten.wurzel).ok());
    verboten.extend(zettel(zustand, &daten).map(|z| z.ordner));
    for o in verboten {
        if platte::liegt_in(ziel, &o).map_err(|e| abgelehnt(&format!("Der Ort lässt sich nicht prüfen: {e}")))? {
            return Err(abgelehnt("Bitte wähle einen Ort außerhalb des Datenordners und des Ordners „Wiki-Texte“."));
        }
    }
    Ok(())
}

/// Was hineinkäme. Geschrieben wird noch nichts.
#[tauri::command]
pub(crate) async fn ki_zusammenstellung(zustand: State<'_, Zustand>, id: String, kern: Vec<String>, auftrag: String) -> Result<Uebersicht, Fehler> {
    Ok(stelle_zusammen(&zustand, &id, &kern, &auftrag)?.1)
}

/// Fragt nach dem Ort und schreibt die Datei. Liefert den Pfad oder nichts,
/// wenn der Dialog abgebrochen wurde.
#[tauri::command]
pub(crate) async fn ki_zusammenstellung_sichern(app: AppHandle, zustand: State<'_, Zustand>, id: String, kern: Vec<String>, auftrag: String) -> Result<Option<String>, Fehler> {
    let (text, u) = stelle_zusammen(&zustand, &id, &kern, &auftrag)?;
    let titel = u.kern.first().or(u.ausgelassen.first()).cloned().unwrap_or_default();
    let name = format!("Für KI - {}.md", kaiserreich_kern::dateiname::dateiname(&titel));
    let Some(ziel) = app.dialog().file().set_title("Für KI speichern").set_file_name(&name).add_filter("Markdown", &["md"]).blocking_save_file().and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    pruefe_ziel(&zustand, &ziel)?;
    platte::write(&ziel, text).map_err(|quelle| Fehler::Datei { pfad: ziel.clone(), quelle })?;
    Ok(Some(ziel.to_string_lossy().into_owned()))
}

#[cfg(test)]
#[path = "wikitext_tests.rs"]
mod tests;
