//! Befehle für den Komplett-Export. Der Export läuft nebenher und meldet
//! seinen Fortschritt an die Fenster.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::export::{Exporteinstellung, Umfang};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::{Zustand, melde, sicherungsbasis};

/// Was die Oberfläche vor einem Export wissen muss.
#[derive(Clone, Serialize)]
pub(crate) struct Exportstand {
    /// Zielordner, Zeitpunkt und Dauer des letzten Exports.
    einstellung: Exporteinstellung,
    /// Wie viel ein Export jetzt umfassen würde.
    umfang: Umfang,
    laeuft: bool,
}

/// Der Stand eines laufenden oder gerade beendeten Exports.
#[derive(Clone, Default, Serialize)]
struct Fortschritt {
    fertig: u64,
    gesamt: u64,
    laeuft: bool,
    /// Gesetzt, sobald die Datei fertig ist.
    datei: Option<String>,
    fehler: Option<String>,
    abgebrochen: bool,
}

fn exportstand(zustand: &Zustand) -> Result<Exportstand, Fehler> {
    let daten = zustand.datenordner()?;
    let einstellungen = daten.lies_einstellungen().unwrap_or_default();
    let basis = sicherungsbasis(zustand, &einstellungen.sicherung)?;
    Ok(Exportstand { umfang: daten.exportumfang(&[&basis])?, einstellung: einstellungen.export, laeuft: zustand.export_laeuft.load(Ordering::Relaxed) })
}

#[tauri::command]
pub(crate) async fn export_stand(zustand: State<'_, Zustand>) -> Result<Exportstand, Fehler> {
    exportstand(&zustand)
}

/// Lässt den Nutzer den Zielordner für Exporte wählen.
#[tauri::command]
pub(crate) async fn export_ordner_waehlen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Option<Exportstand>, Fehler> {
    zustand.datenordner()?.lies_einstellungen()?;
    let wahl = app.dialog().file().set_title("Ordner für den Export wählen").blocking_pick_folder();
    let Some(wahl) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    zustand.aendere(|e| e.export.ordner = Some(wahl))?;
    exportstand(&zustand).map(Some)
}

/// Startet den Export in den gewählten Ordner. Der Befehl kehrt sofort
/// zurück; der Fortschritt kommt über die Nachricht „export“.
#[tauri::command]
pub(crate) async fn export_starten(app: AppHandle, zustand: State<'_, Zustand>) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    let einstellungen = daten.lies_einstellungen()?;
    let ziel = einstellungen.export.ordner.clone().ok_or_else(|| Fehler::Fenster { grund: "Bitte wähle zuerst einen Ordner für den Export.".into() })?;
    let basis = sicherungsbasis(&zustand, &einstellungen.sicherung)?;
    if zustand.export_laeuft.swap(true, Ordering::Relaxed) {
        return Err(Fehler::ExportLaeuft);
    }
    zustand.export_abbruch.store(false, Ordering::Relaxed);

    let griff = app.clone();
    std::thread::spawn(move || {
        let zustand = griff.state::<Zustand>();
        let beginn = Instant::now();
        let mut zuletzt = Instant::now() - Duration::from_secs(1);
        let ergebnis = daten.exportiere(&ziel, &[&basis], &zustand.export_abbruch, &mut |fertig, gesamt| {
            if zuletzt.elapsed() >= Duration::from_millis(150) {
                zuletzt = Instant::now();
                melde(&griff, "export", "app", Fortschritt { fertig, gesamt, laeuft: true, ..Default::default() });
            }
        });
        zustand.export_laeuft.store(false, Ordering::Relaxed);
        let ende = match ergebnis {
            Ok(export) => {
                let dauer = beginn.elapsed().as_secs().max(1);
                let _ = zustand.aendere(|e| {
                    e.export.zuletzt = Some(export.erstellt);
                    e.export.dauer_sekunden = Some(dauer);
                    e.export.umfang = Some(export.umfang);
                });
                Fortschritt { fertig: export.umfang, gesamt: export.umfang, datei: Some(export.datei.to_string_lossy().into_owned()), ..Default::default() }
            }
            Err(Fehler::Abgebrochen) => Fortschritt { abgebrochen: true, ..Default::default() },
            Err(fehler) => Fortschritt { fehler: Some(fehler.to_string()), ..Default::default() },
        };
        melde(&griff, "export", "app", ende);
    });
    Ok(())
}

#[tauri::command]
pub(crate) fn export_abbrechen(zustand: State<'_, Zustand>) {
    zustand.export_abbruch.store(true, Ordering::Relaxed);
}
