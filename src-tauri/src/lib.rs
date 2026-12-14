//! Fensterhülle von Kaiserreich.
//!
//! Diese Schicht bleibt bewusst dünn: Sie öffnet das Fenster und reicht
//! Anfragen der Oberfläche an den Kern weiter. Fachlogik gehört in `kern`.
//!
//! Hinweis zu Rechten: Bis der Admin-Schutz eingebaut ist (Schritt 8), gilt
//! jede Anfrage aus dem Fenster als Anfrage der Spielleitung.

use kaiserreich_kern::datenordner::{Art, Datenordner, Datenort, Eintrag, Ortsart, Umgebung, bestimme_datenort};
use kaiserreich_kern::einstellungen::{Aussehen, Design};
use kaiserreich_kern::{AppInfo, Fehler};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, Theme, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;

struct Zustand {
    ort: Option<Datenort>,
}

impl Zustand {
    fn datenordner(&self) -> Result<Datenordner, Fehler> {
        let ort = self.ort.as_ref().ok_or(Fehler::KeinDatenort)?;
        Ok(Datenordner::neu(&ort.pfad))
    }
}

/// Ein Arbeitsbereich, wie ihn die Oberfläche in der Liste zeigt.
#[derive(Serialize)]
struct ArbeitsbereichZeile {
    id: Option<String>,
    name: String,
    art: Option<Art>,
    ordner: String,
    /// Gesetzt, wenn der Bereich beschädigt oder zu neu für diese App ist.
    problem: Option<String>,
}

impl From<Eintrag> for ArbeitsbereichZeile {
    fn from(eintrag: Eintrag) -> Self {
        let ordnername = eintrag.ordner.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match eintrag.ergebnis {
            Ok(bereich) => Self {
                id: Some(bereich.angaben.id.to_string()),
                name: bereich.angaben.name,
                art: Some(bereich.angaben.art),
                ordner: ordnername,
                problem: None,
            },
            Err(fehler) => Self {
                id: None,
                name: ordnername.clone(),
                art: None,
                ordner: ordnername,
                problem: Some(fehler.to_string()),
            },
        }
    }
}

#[tauri::command]
fn app_info() -> AppInfo {
    kaiserreich_kern::app_info()
}

#[tauri::command]
fn datenort(zustand: State<'_, Zustand>) -> Result<Datenort, Fehler> {
    zustand.ort.clone().ok_or(Fehler::KeinDatenort)
}

#[tauri::command]
fn arbeitsbereiche(zustand: State<'_, Zustand>) -> Result<Vec<ArbeitsbereichZeile>, Fehler> {
    Ok(zustand.datenordner()?.arbeitsbereiche()?.into_iter().map(Into::into).collect())
}

#[tauri::command]
fn arbeitsbereich_anlegen(zustand: State<'_, Zustand>, name: String, art: Art) -> Result<ArbeitsbereichZeile, Fehler> {
    let bereich = zustand.datenordner()?.lege_arbeitsbereich_an(&name, art)?;
    Ok(Eintrag { ordner: bereich.ordner.clone(), ergebnis: Ok(bereich) }.into())
}

/// Das Aussehen samt allem, was die Oberfläche zum Anzeigen braucht.
#[derive(Serialize)]
struct AussehenAntwort {
    aussehen: Aussehen,
    hintergrund_pfad: Option<String>,
    /// Gesetzt, wenn die Einstellungsdatei nicht lesbar war und Vorgaben gelten.
    warnung: Option<String>,
}

fn antwort(app: &AppHandle, daten: &Datenordner, aussehen: Aussehen, warnung: Option<String>) -> AussehenAntwort {
    let pfad = aussehen.hintergrund.as_deref().and_then(|name| daten.hintergrund_pfad(name));
    if pfad.is_some() {
        // Das Fenster darf nur Dateien aus dem Hintergrund-Ordner laden.
        let _ = app.asset_protocol_scope().allow_directory(daten.hintergrund_ordner(), false);
    }
    // Die Titelleiste von Windows folgt dem gewählten Design.
    if let Some(fenster) = app.get_webview_window("main") {
        let _ = fenster.set_theme(match aussehen.design {
            Design::System => None,
            Design::Hell => Some(Theme::Light),
            Design::Dunkel => Some(Theme::Dark),
        });
    }
    AussehenAntwort { hintergrund_pfad: pfad.map(|p| p.to_string_lossy().into_owned()), aussehen, warnung }
}

#[tauri::command]
fn aussehen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<AussehenAntwort, Fehler> {
    let daten = zustand.datenordner()?;
    Ok(match daten.lies_einstellungen() {
        Ok(e) => antwort(&app, &daten, e.aussehen, None),
        Err(fehler) => antwort(&app, &daten, Aussehen::default(), Some(fehler.to_string())),
    })
}

/// Speichert das Aussehen. Ist die Einstellungsdatei unlesbar oder zu neu,
/// wird sie nicht überschrieben, sondern der Fehler gemeldet.
#[tauri::command]
fn aussehen_speichern(app: AppHandle, zustand: State<'_, Zustand>, aussehen: Aussehen) -> Result<AussehenAntwort, Fehler> {
    let daten = zustand.datenordner()?;
    let mut einstellungen = daten.lies_einstellungen()?;
    einstellungen.aussehen = aussehen.bereinigt();
    daten.speichere_einstellungen(&einstellungen)?;
    Ok(antwort(&app, &daten, einstellungen.aussehen, None))
}

/// Lässt den Nutzer ein Bild wählen, kopiert es in den Datenordner und
/// setzt es als Hintergrund. Die Oberfläche nennt dabei nie selbst Pfade.
#[tauri::command]
async fn hintergrund_waehlen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Option<AussehenAntwort>, Fehler> {
    let daten = zustand.datenordner()?;
    let mut einstellungen = daten.lies_einstellungen()?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Hintergrundbild wählen")
        .add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp"])
        .blocking_pick_file();
    let Some(quelle) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    einstellungen.aussehen.hintergrund = Some(daten.uebernimm_hintergrund(&quelle)?);
    daten.speichere_einstellungen(&einstellungen)?;
    Ok(Some(antwort(&app, &daten, einstellungen.aussehen, None)))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let ort = bestimme_datenort(&Umgebung::aus_system()).ok();

            let fenster = app.config().app.windows.first().expect("Hauptfenster fehlt in tauri.conf.json").clone();
            let mut bauer = WebviewWindowBuilder::from_config(app.handle(), &fenster)?;
            // Im Stick-Modus bleibt auch der Zwischenspeicher des Fensters auf
            // dem Stick. Auf dem fremden PC wird nichts hinterlassen.
            if let Some(ort) = ort.as_ref().filter(|o| o.art == Ortsart::Stick) {
                bauer = bauer.data_directory(ort.pfad.join(".app").join("fenster"));
            }
            bauer.build()?;

            app.manage(Zustand { ort });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            datenort,
            arbeitsbereiche,
            arbeitsbereich_anlegen,
            aussehen,
            aussehen_speichern,
            hintergrund_waehlen
        ])
        .run(tauri::generate_context!())
        .expect("Kaiserreich konnte nicht gestartet werden");
}
