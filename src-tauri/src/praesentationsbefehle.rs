//! Befehle für die Präsentationen eines Arbeitsbereichs.

use kaiserreich_kern::Fehler;
use kaiserreich_kern::praesentationen::{Artikelpraesentation, Dateiart, Folienverweis, Ordnung, Praesentation, Praesentationsansicht, Uebersicht};
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::Zustand;
use crate::wikibefehle::{entkodiere, mit_bereich};

/// Die Präsentationen, die der Betrachter sehen darf (Schritt 11).
#[tauri::command]
pub(crate) async fn praesentationen(zustand: State<'_, Zustand>, id: String) -> Result<Uebersicht, Fehler> {
    let betrachter = crate::sperre(&zustand.betrachter).clone();
    zustand.datenordner()?.arbeitsbereich(&id)?.praesentationen_fuer(&betrachter)
}

/// Eine Präsentation. Wer sie nicht sehen darf, bekommt „gibt es nicht“;
/// Spieler sehen nur Verweise auf Artikel, die sie sehen, und keine
/// Freigaben anderer.
#[tauri::command]
pub(crate) async fn praesentation(zustand: State<'_, Zustand>, id: String, praesentation: String) -> Result<Praesentationsansicht, Fehler> {
    let betrachter = crate::sperre(&zustand.betrachter).clone();
    mit_bereich(&zustand, &id, |w, _, b| {
        if !betrachter.darf_sehen(&b.praesentationssicht(&praesentation)?) {
            return Err(Fehler::PraesentationFehlt);
        }
        let mut ansicht = w.praesentationsansicht(b, &praesentation)?;
        if !betrachter.ist_spielleiter() {
            let p = &mut ansicht.praesentation;
            p.freigabe = None;
            p.verweise.retain(|v| ansicht.artikel.contains_key(&v.artikel));
        }
        Ok(ansicht)
    })
}

/// Die Präsentationen zu einem Artikel (0.6.28). Wer den Artikel nicht sieht, bekommt keine.
#[tauri::command]
pub(crate) async fn praesentationen_zu_artikel(app: AppHandle, id: String, artikel: String) -> Result<Vec<Artikelpraesentation>, Fehler> {
    crate::kampagnenbefehle::nebenher(app, move |_, z| zu_artikel(z, &id, &artikel)).await
}

fn zu_artikel(zustand: &Zustand, id: &str, artikel: &str) -> Result<Vec<Artikelpraesentation>, Fehler> {
    let betrachter = crate::sperre(&zustand.betrachter).clone();
    // Das Wiki wartet nicht, bis die Dateien gelesen sind.
    let Some(bereich) = mit_bereich(zustand, id, |w, _, b| Ok(w.verzeichnis.finde_str(artikel).map(|_| b.clone())))? else { return Ok(vec![]) };
    bereich.praesentationen_zu(artikel, &betrachter)
}

/// Legt eine Präsentation von Hand zu einem Artikel oder nimmt sie dort weg (0.6.28).
#[tauri::command]
pub(crate) async fn praesentation_beilegen(zustand: State<'_, Zustand>, id: String, praesentation: String, artikel: String, dabei: bool) -> Result<(), Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    zustand.datenordner()?.arbeitsbereich(&id)?.lege_praesentation_bei(&praesentation, &artikel, dabei)
}

/// Speichert eine PDF-Präsentation als Datei an einem Ort der Wahl
/// (Schritt 11). Eine PowerPoint druckt die Oberfläche Folie für Folie
/// über „Als PDF speichern“ im Druckfenster. Liefert den Pfad oder nichts,
/// wenn der Dialog abgebrochen wurde.
#[tauri::command]
pub(crate) async fn praesentation_als_pdf(app: AppHandle, zustand: State<'_, Zustand>, id: String, praesentation: String) -> Result<Option<String>, Fehler> {
    let betrachter = crate::sperre(&zustand.betrachter).clone();
    let bereich = zustand.datenordner()?.arbeitsbereich(&id)?;
    if !betrachter.darf_sehen(&bereich.praesentationssicht(&praesentation)?) {
        return Err(Fehler::PraesentationFehlt);
    }
    let u = bereich.praesentationen_fuer(&betrachter)?;
    let p = u.ordner.into_iter().flat_map(|o| o.praesentationen).chain(u.ohne_ordner).find(|p| p.id == praesentation).ok_or(Fehler::PraesentationFehlt)?;
    if p.art != Dateiart::Pdf {
        return Err(Fehler::KeinePraesentation(format!("{}.pptx", p.name)));
    }
    let daten = kaiserreich_kern::ablage::lies_bytes(&p.datei)?;
    let name = format!("{}.pdf", kaiserreich_kern::dateiname::dateiname(&p.name));
    let Some(ziel) = app.dialog().file().set_title("Als PDF speichern").set_file_name(&name).add_filter("PDF", &["pdf"]).blocking_save_file() else {
        return Ok(None);
    };
    let ziel = ziel.into_path().map_err(|_| Fehler::PraesentationFehlt)?;
    kaiserreich_kern::platte::write(&ziel, daten).map_err(|quelle| Fehler::Datei { pfad: ziel.clone(), quelle })?;
    Ok(Some(ziel.to_string_lossy().into_owned()))
}

#[tauri::command]
pub(crate) async fn praesentationsordnung_speichern(zustand: State<'_, Zustand>, id: String, ordnung: Ordnung) -> Result<Ordnung, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    zustand.datenordner()?.arbeitsbereich(&id)?.speichere_praesentationsordnung(ordnung)
}

/// Legt eine hineingezogene Präsentation ab. Der Inhalt kommt roh, Bereich,
/// Dateiname und Ordner in den Kopfzeilen `bereich`, `name` und `ordner`
/// (URL-kodiert). Liefert die Kennung.
#[tauri::command]
pub(crate) async fn praesentation_ablegen(zustand: State<'_, Zustand>, request: Request<'_>) -> Result<String, Fehler> {
    let kopf = |n: &str| entkodiere(request.headers().get(n).and_then(|v| v.to_str().ok()).unwrap_or_default());
    let (id, name, ordner) = (kopf("bereich"), kopf("name"), kopf("ordner"));
    let InvokeBody::Raw(daten) = request.body() else {
        return Err(Fehler::KeinePraesentation(name));
    };
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    zustand.datenordner()?.arbeitsbereich(&id)?.lege_praesentation_ab(&name, daten, Some(&ordner))
}

/// Lässt Präsentationen wählen und legt sie ab. Liefert ihre Kennungen.
#[tauri::command]
pub(crate) async fn praesentationen_waehlen(app: AppHandle, zustand: State<'_, Zustand>, id: String, ordner: Option<String>) -> Result<Vec<String>, Fehler> {
    let bereich = zustand.datenordner()?.arbeitsbereich(&id)?;
    let wahl = app.dialog().file().set_title("Präsentationen hinzufügen").add_filter("Präsentationen", &["pptx", "pdf"]).blocking_pick_files();
    let mut neu = Vec::new();
    for quelle in wahl.unwrap_or_default().into_iter().filter_map(|w| w.into_path().ok()) {
        let daten = kaiserreich_kern::ablage::lies_bytes(&quelle)?;
        let name = quelle.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
        neu.push(bereich.lege_praesentation_ab(&name, &daten, ordner.as_deref())?);
    }
    Ok(neu)
}

/// Speichert die bearbeitete Datei. Roh, mit den Kopfzeilen `bereich` und
/// `praesentation`.
#[tauri::command]
pub(crate) async fn praesentation_speichern(zustand: State<'_, Zustand>, request: Request<'_>) -> Result<Praesentation, Fehler> {
    let kopf = |n: &str| entkodiere(request.headers().get(n).and_then(|v| v.to_str().ok()).unwrap_or_default());
    let (id, praesentation) = (kopf("bereich"), kopf("praesentation"));
    let InvokeBody::Raw(daten) = request.body() else {
        return Err(Fehler::PraesentationFehlt);
    };
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    zustand.datenordner()?.arbeitsbereich(&id)?.speichere_praesentationsdatei(&praesentation, daten)
}

#[tauri::command]
pub(crate) async fn praesentation_aendern(
    zustand: State<'_, Zustand>,
    id: String,
    praesentation: String,
    name: String,
    nur_spielleitung: bool,
    freigabe: Option<kaiserreich_kern::sicht::Freigabe>,
    verweise: Vec<Folienverweis>,
) -> Result<Praesentationsansicht, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, b| {
        b.aendere_praesentation_frei(&praesentation, &name, nur_spielleitung, freigabe.as_ref(), verweise)?;
        w.praesentationsansicht(b, &praesentation)
    })
}

#[tauri::command]
pub(crate) async fn praesentation_wegwerfen(zustand: State<'_, Zustand>, id: String, praesentation: String) -> Result<String, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    zustand.datenordner()?.arbeitsbereich(&id)?.wirf_praesentation_weg(&praesentation)
}
