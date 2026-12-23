//! Befehle zum Einspielen eines Exports oder einer Sicherung aus einer
//! Datei. Die Regeln stehen im Kern (`kern/src/einspielen.rs`). Hier wird
//! die Datei gewählt, der Ablauf gestartet und der Fortschritt gemeldet.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::einspielen::{Art, Phase, Vorschau};
use kaiserreich_kern::fehlerbericht::Quelle as Fehlerquelle;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::{Zustand, beginne_frisch, melde, sicherungsbasis, sperre};

/// Der Stand eines laufenden oder gerade beendeten Einspielens.
#[derive(Clone, Default, Serialize)]
struct Fortschritt {
    /// `pruefen`, `sichern` oder `entpacken`.
    phase: &'static str,
    fertig: u64,
    gesamt: u64,
    laeuft: bool,
    fehler: Option<String>,
    abgebrochen: bool,
}

/// Was die App nach dem Einspielen einmal meldet.
#[derive(Clone, Serialize)]
pub(crate) struct Abschluss {
    art: Art,
    dateien: usize,
    medien: usize,
    medien_fehlen: usize,
    /// Wo die Sicherung des Standes von vorher liegt, falls es einen gab.
    vorher: Option<String>,
}

/// Lässt den Nutzer eine Datei wählen und sagt, was darin steckt. Geändert
/// wird dabei nichts.
#[tauri::command]
pub(crate) async fn einspielen_waehlen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Option<Vorschau>, Fehler> {
    let daten = zustand.datenordner()?;
    let wahl = app.dialog().file().set_title("Export oder Sicherung zum Einspielen wählen").add_filter("Export oder Sicherung (.zip)", &["zip"]).blocking_pick_file();
    let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    *sperre(&zustand.einspiel_datei) = None;
    let vorschau = daten.einspielvorschau(&pfad)?;
    *sperre(&zustand.einspiel_datei) = Some((pfad, vorschau.fingerabdruck.clone()));
    Ok(Some(vorschau))
}

/// Spielt die zuvor gewählte Datei ein. Der Befehl kehrt sofort zurück; der
/// Fortschritt kommt über die Nachricht „einspielen“. Am Ende beginnt die
/// App frisch, wie nach dem Zurückspielen einer Sicherung.
#[tauri::command]
pub(crate) async fn einspielen_starten(app: AppHandle, zustand: State<'_, Zustand>, fingerabdruck: Option<String>) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    let (datei, gesehen) = sperre(&zustand.einspiel_datei).clone().ok_or_else(|| Fehler::Fenster { grund: "Bitte wähle zuerst eine Datei.".into() })?;
    // Die Oberfläche nennt, welche Vorschau sie gezeigt hat. Passt die nicht
    // zur gewählten Datei, wird nichts eingespielt.
    if fingerabdruck.as_deref().is_some_and(|f| f != gesehen) {
        return Err(Fehler::EinspielDateiGeaendert);
    }
    let regeln = daten.lies_einstellungen().map(|e| e.sicherung).unwrap_or_default();
    let basis = sicherungsbasis(&zustand, &regeln)?;
    if zustand.export_laeuft.load(Ordering::Relaxed) {
        return Err(Fehler::ExportLaeuft);
    }
    if zustand.update_laeuft.load(Ordering::Relaxed) {
        return Err(Fehler::UpdateLaeuft);
    }
    if zustand.einspielen_laeuft.swap(true, Ordering::Relaxed) {
        return Err(Fehler::EinspielenLaeuft);
    }
    zustand.einspielen_abbruch.store(false, Ordering::Relaxed);

    let griff = app.clone();
    std::thread::spawn(move || {
        let zustand = griff.state::<Zustand>();
        let mut zuletzt = Instant::now() - Duration::from_secs(1);
        let mut vorige = "";
        let ergebnis = {
            // Währenddessen läuft keine Sicherung, und niemand sonst schreibt Einstellungen.
            // Ein laufender Abgleich zwischen den Geräten endet vorher.
            let _halt = crate::geraetebefehle::halte_alles_an(&zustand);
            daten.spiele_ein_wie(&datei, Some(&gesehen), &basis, &regeln, &zustand.einspielen_abbruch, &mut |phase, fertig, gesamt| {
                let phase = match phase {
                    Phase::Pruefen => "pruefen",
                    Phase::Sichern => "sichern",
                    Phase::Entpacken => "entpacken",
                };
                if phase != vorige || fertig == gesamt || zuletzt.elapsed() >= Duration::from_millis(150) {
                    vorige = phase;
                    zuletzt = Instant::now();
                    melde(&griff, "einspielen", "app", Fortschritt { phase, fertig, gesamt, laeuft: true, ..Default::default() });
                }
            })
        };
        zustand.einspielen_laeuft.store(false, Ordering::Relaxed);
        match ergebnis {
            Ok(fertig) => {
                *sperre(&zustand.einspiel_datei) = None;
                *sperre(&zustand.einspiel_ergebnis) = Some(Abschluss {
                    art: fertig.art,
                    dateien: fertig.dateien,
                    medien: fertig.medien,
                    medien_fehlen: fertig.medien_fehlen,
                    vorher: fertig.vorher.map(|p| p.to_string_lossy().into_owned()),
                });
                if fertig.gesperrt {
                    // Jetzt gilt der Admin-Schutz der Datei: Die App zeigt die Anmeldung.
                    crate::schutzbefehle::vergiss_anmeldung(&zustand);
                }
                melde(&griff, "einspielen", "app", Fortschritt::default());
                beginne_frisch(&griff, &zustand);
            }
            Err(Fehler::Abgebrochen) => melde(&griff, "einspielen", "app", Fortschritt { abgebrochen: true, ..Default::default() }),
            Err(fehler) => {
                crate::berichtbefehle::halte_fest(&zustand, Fehlerquelle::Kern, "Das Einspielen aus einer Datei hat nicht geklappt.", &fehler.to_string());
                melde(&griff, "einspielen", "app", Fortschritt { fehler: Some(fehler.to_string()), ..Default::default() });
            }
        }
    });
    Ok(())
}

/// Bricht ab, solange die Datei noch geprüft wird.
#[tauri::command]
pub(crate) fn einspielen_abbrechen(zustand: State<'_, Zustand>) {
    zustand.einspielen_abbruch.store(true, Ordering::Relaxed);
}

/// Liefert einmal, was das letzte Einspielen getan hat.
#[tauri::command]
pub(crate) fn einspielen_ergebnis(zustand: State<'_, Zustand>) -> Option<Abschluss> {
    if zustand.datenordner().is_err() {
        // Gesperrt wartet die Meldung, bis jemand angemeldet ist.
        return None;
    }
    sperre(&zustand.einspiel_ergebnis).take()
}
