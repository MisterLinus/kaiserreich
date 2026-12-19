//! Befehle für die Präsentationen eines Arbeitsbereichs.

use kaiserreich_kern::Fehler;
use kaiserreich_kern::praesentationen::{Folienverweis, Ordnung, Praesentation, Praesentationsansicht, Uebersicht};
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::Zustand;
use crate::wikibefehle::{entkodiere, mit_bereich};

#[tauri::command]
pub(crate) async fn praesentationen(zustand: State<'_, Zustand>, id: String) -> Result<Uebersicht, Fehler> {
    zustand.datenordner()?.arbeitsbereich(&id)?.praesentationen()
}

#[tauri::command]
pub(crate) async fn praesentation(zustand: State<'_, Zustand>, id: String, praesentation: String) -> Result<Praesentationsansicht, Fehler> {
    mit_bereich(&zustand, &id, |w, _, b| w.praesentationsansicht(b, &praesentation))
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
