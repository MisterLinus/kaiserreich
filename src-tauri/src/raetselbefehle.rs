//! Kaiserreich-dle (0.4.6): die Spielseite, das Raten und der Haken
//! „Nicht als Rätsel verwenden“. Die Regeln stehen in `kaiserreich_kern::raetsel`.
//!
//! Die Lösung verlässt den Kern erst, wenn das Rätsel beendet ist, auch bei
//! der Spielleitung.

use std::sync::Mutex;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::{Arbeitsbereich, Datenordner};
use kaiserreich_kern::raetsel::{self, ARTEN, Fassung, Raetselansicht, Raetselart, Spielstand, Vorschlag};
use kaiserreich_kern::sicht::Betrachter;
use serde::Serialize;
use tauri::State;

use crate::sammlerbefehle::wer;
use crate::wikibefehle::mit_bereich;
use crate::{Zustand, sperre};

/// Lesen, Raten und Schreiben des Spielstands gehören zusammen.
static STAND: Mutex<()> = Mutex::new(());

#[derive(Debug, Serialize)]
pub(crate) struct Raetselseite {
    tag: String,
    /// Fehlt, solange noch nichts zum Spielen angekommen ist.
    raetsel: Option<Vec<Raetselansicht>>,
}

fn heute() -> String {
    raetsel::heute(kaiserreich_kern::nutzung::jetzt())
}

fn konto(zustand: &Zustand) -> Result<String, Fehler> {
    wer(zustand).ok_or(Fehler::NurSpielleitung)
}

/// Ein Spieler hat seine Fassung aus dem Abgleich. Die Spielleitung nimmt
/// die bereitgelegte; mit `frisch` wird der Plan vorher gepflegt.
fn fassung(zustand: &Zustand, daten: &Datenordner, id: &str, frisch: bool) -> Result<Option<Fassung>, Fehler> {
    let bereich: Arbeitsbereich = daten.arbeitsbereich(id)?;
    if !bereich.angaben.einstellungen.wiki.raetsel {
        return Ok(None);
    }
    if sperre(&zustand.spieler).is_some() {
        return Ok(bereich.raetselfassung());
    }
    let ganz = sperre(&zustand.betrachter).ist_spielleiter();
    if !frisch || !ganz {
        if let Some(f) = daten.bereitgelegte_raetsel(&bereich) {
            return Ok(Some(f));
        }
        if !ganz {
            return Ok(None);
        }
    }
    let bestand = mit_bereich(zustand, id, |w, _, b| {
        let offen = zustand.wiki.sicht(&b.artikel_ordner(), &Betrachter::Zuschauer, w.verzeichnis);
        Ok(raetsel::bestand(w.verzeichnis, &offen, w.aufbau))
    })?;
    daten.bereite_raetsel_fuer(&bereich, &bestand, &heute()).map(Some)
}

fn seite(id: &str, f: Option<&Fassung>, stand: &Spielstand, tag: String) -> Raetselseite {
    Raetselseite { raetsel: f.map(|f| ARTEN.iter().map(|art| raetsel::ansicht(f, stand, id, &tag, *art)).collect()), tag }
}

/// Die Rätsel von heute, so weit sie schon gelöst sind.
#[tauri::command]
pub(crate) async fn raetsel_seite(zustand: State<'_, Zustand>, id: String) -> Result<Raetselseite, Fehler> {
    let (konto, daten, tag) = (konto(&zustand)?, zustand.datenordner()?, heute());
    let f = fassung(&zustand, &daten, &id, true)?;
    let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
    let mut stand = daten.lies_raetselstand(&konto);
    if let Some(f) = &f
        && f.tage.contains_key(&tag)
        && stand.merke_ohne(&id, f, &tag)
    {
        daten.schreibe_raetselstand(&konto, &stand)?;
    }
    Ok(seite(&id, f.as_ref(), &stand, tag))
}

/// Ein Tipp. `tag` ist der Tag, den die Seite zeigt: Nach Mitternacht zählt
/// ein Tipp nicht versehentlich für das neue Rätsel.
#[tauri::command]
pub(crate) async fn raetsel_raten(zustand: State<'_, Zustand>, id: String, tag: String, art: Raetselart, kennung: String) -> Result<Raetselseite, Fehler> {
    let (konto, daten) = (konto(&zustand)?, zustand.datenordner()?);
    if tag != heute() {
        return Err(Fehler::Raetsel { grund: "Inzwischen ist ein neuer Tag, und es gibt neue Rätsel.".into() });
    }
    let Some(f) = fassung(&zustand, &daten, &id, false)? else {
        return Err(Fehler::Raetsel { grund: "Hier gibt es gerade keine Rätsel.".into() });
    };
    let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
    let mut stand = daten.lies_raetselstand(&konto);
    stand.rate(&id, &f, &tag, art, &kennung)?;
    daten.schreibe_raetselstand(&konto, &stand)?;
    Ok(seite(&id, Some(&f), &stand, tag))
}

/// Artikel zum Vervollständigen der Eingabe, nur solche, die der Leser sieht.
#[tauri::command]
pub(crate) async fn raetsel_vorschlaege(zustand: State<'_, Zustand>, id: String, art: Raetselart, text: String) -> Result<Vec<Vorschlag>, Fehler> {
    let daten = zustand.datenordner()?;
    let Some(f) = fassung(&zustand, &daten, &id, false)? else { return Ok(Vec::new()) };
    mit_bereich(&zustand, &id, |w, _, _| Ok(f.vorschlaege(art, &text, |k| w.verzeichnis.finde_str(k).is_some())))
}

#[derive(Debug, Serialize)]
pub(crate) struct Ausgeschlossen {
    kennung: String,
    titel: String,
}

fn ausschluss(zustand: &Zustand, daten: &Datenordner, id: &str) -> Result<Vec<Ausgeschlossen>, Fehler> {
    let plan = daten.arbeitsbereich(id)?.raetselplan()?;
    mit_bereich(zustand, id, |w, _, _| {
        // Was im Papierkorb liegt, bleibt gemerkt, steht aber nicht in der Liste.
        let mut v: Vec<_> = plan.ausgeschlossen.iter().filter_map(|k| w.verzeichnis.finde_str(k)).map(|e| Ausgeschlossen { kennung: e.kennung.als_str().into(), titel: e.titel.clone() }).collect();
        v.sort_by(|a, b| kaiserreich_kern::wiki::vergleich(&a.titel, &b.titel));
        Ok(v)
    })
}

/// Was nie Lösung sein soll. Nur für die Spielleitung.
#[tauri::command]
pub(crate) async fn raetsel_ausschluss(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Ausgeschlossen>, Fehler> {
    ausschluss(&zustand, &zustand.datenordner()?, &id)
}

/// Setzt oder entfernt den Haken an einem Artikel. Nur für die Spielleitung.
#[tauri::command]
pub(crate) async fn raetsel_ausschliessen(zustand: State<'_, Zustand>, id: String, kennung: String, aus: bool) -> Result<Vec<Ausgeschlossen>, Fehler> {
    let daten = zustand.datenordner()?;
    daten.schliesse_raetsel_aus(&daten.arbeitsbereich(&id)?, &kennung, aus)?;
    ausschluss(&zustand, &daten, &id)
}
