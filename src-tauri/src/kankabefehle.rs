//! Befehle für den Kanka-Import eines Arbeitsbereichs. Die Regeln stehen im
//! Kern (`kern/src/kanka/import.rs`). Hier werden Dateien gewählt, der Lauf
//! gestartet und sein Fortschritt gemeldet.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::aufbau::Aufbau;
use kaiserreich_kern::datenordner::Arbeitsbereich;
use kaiserreich_kern::fehlerbericht::Quelle as Fehlerquelle;
use kaiserreich_kern::kanka::Export;
use kaiserreich_kern::kanka::import::{Importergebnis, Importstand, Kankaruecknahme, Phase, Prueffall, Umzugsnachweis, Vergleich};
use kaiserreich_kern::wiki::Ansicht;
use kaiserreich_kern::sicherung::Anlass;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::{Zustand, melde, sichere};

/// Der Stand eines laufenden oder gerade beendeten Imports.
#[derive(Clone, Default, Serialize)]
struct Fortschritt {
    bereich: String,
    /// `sichern`, `lesen`, `umwandeln`, `bilder` oder `schreiben`.
    phase: &'static str,
    fertig: u64,
    gesamt: u64,
    laeuft: bool,
    fehler: Option<String>,
    abgebrochen: bool,
    ergebnis: Option<Importergebnis>,
}

fn bereich(zustand: &Zustand, id: &str) -> Result<Arbeitsbereich, Fehler> {
    zustand.datenordner()?.arbeitsbereich(id)
}

#[tauri::command]
pub(crate) fn kanka_stand(zustand: State<'_, Zustand>, id: String) -> Result<Importstand, Fehler> {
    bereich(&zustand, &id)?.kanka_importstand()
}

/// Lässt eine .toml-Datei wählen. `None`, wenn der Nutzer abbricht.
fn waehle_toml(app: &AppHandle, titel: &str) -> Result<Option<String>, Fehler> {
    let wahl = app.dialog().file().set_title(titel).add_filter("TOML-Datei", &["toml"]).blocking_pick_file();
    let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    Ok(Some(kaiserreich_kern::ablage::lies_text(&pfad)?))
}

/// Übernimmt einen Aufbau (Kategorien, Felder, Stände) aus einer Datei.
#[tauri::command]
pub(crate) async fn kanka_aufbau_waehlen(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<Importstand>, Fehler> {
    let b = bereich(&zustand, &id)?;
    let Some(text) = waehle_toml(&app, "Aufbau des Arbeitsbereichs wählen (aufbau.toml)")? else {
        return Ok(None);
    };
    b.speichere_aufbau(&Aufbau::aus_toml(&text)?)?;
    Ok(Some(b.kanka_importstand()?))
}

/// Übernimmt die Zuordnung (Kanka zu Kategorien und Feldern) aus einer Datei.
#[tauri::command]
pub(crate) async fn kanka_zuordnung_waehlen(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<Importstand>, Fehler> {
    let b = bereich(&zustand, &id)?;
    let Some(text) = waehle_toml(&app, "Zuordnung für den Kanka-Import wählen (zuordnung.toml)")? else {
        return Ok(None);
    };
    b.speichere_kanka_zuordnung(&text)?;
    Ok(Some(b.kanka_importstand()?))
}

/// Lässt den Ordner des entpackten Kanka-Exports wählen und liest ihn ein.
/// Kehrt sofort zurück; der Fortschritt kommt über die Nachricht „kanka“.
/// Liefert falsch, wenn der Nutzer keinen Ordner gewählt hat.
#[tauri::command]
pub(crate) async fn kanka_import_starten(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<bool, Fehler> {
    let b = bereich(&zustand, &id)?;
    let stand = b.kanka_importstand()?;
    if !stand.aufbau {
        return Err(Fehler::KankaVorbereitung("der Aufbau mit den Kategorien"));
    }
    if !stand.zuordnung {
        return Err(Fehler::KankaVorbereitung("die Zuordnung"));
    }
    let wahl = app.dialog().file().set_title("Ordner des entpackten Kanka-Exports wählen").blocking_pick_folder();
    let Some(ordner) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(false);
    };
    if !ordner.join("campaign.json").is_file() && !ordner.join("characters").is_dir() {
        return Err(Fehler::KeinKankaExport(ordner));
    }
    if zustand.kanka_laeuft.swap(true, Ordering::Relaxed) {
        return Err(Fehler::KankaImportLaeuft);
    }
    zustand.kanka_abbruch.store(false, Ordering::Relaxed);

    let griff = app.clone();
    std::thread::spawn(move || {
        let zustand = griff.state::<Zustand>();
        let melde_stand = |f: Fortschritt| melde(&griff, "kanka", "app", f);
        let laufend = |phase, fertig, gesamt| Fortschritt { bereich: id.clone(), phase, fertig, gesamt, laeuft: true, ..Default::default() };
        melde_stand(laufend("sichern", 0, 0));
        let ergebnis = sichere(&zustand, Anlass::Import).and_then(|_| {
            melde_stand(laufend("lesen", 0, 0));
            let export = Export::lies(&ordner)?;
            let mut zuletzt = Instant::now() - Duration::from_secs(1);
            let mut vorige = Phase::Schreiben;
            b.importiere_kanka(&export, &zustand.kanka_abbruch, &mut |phase, fertig, gesamt| {
                if phase != vorige || fertig + 1 >= gesamt || zuletzt.elapsed() >= Duration::from_millis(150) {
                    vorige = phase;
                    zuletzt = Instant::now();
                    let name = match phase {
                        Phase::Umwandeln => "umwandeln",
                        Phase::Bilder => "bilder",
                        Phase::Schreiben => "schreiben",
                    };
                    melde_stand(laufend(name, fertig, gesamt));
                }
            })
        });
        zustand.kanka_laeuft.store(false, Ordering::Relaxed);
        let ende = Fortschritt { bereich: id.clone(), ..Default::default() };
        match ergebnis {
            Ok(e) => melde_stand(Fortschritt { ergebnis: Some(e), ..ende }),
            Err(Fehler::Abgebrochen) => melde_stand(Fortschritt { abgebrochen: true, ..ende }),
            Err(fehler) => {
                crate::berichtbefehle::halte_fest(&zustand, Fehlerquelle::Kern, "Der Kanka-Import hat nicht geklappt.", &fehler.to_string());
                melde_stand(Fortschritt { fehler: Some(fehler.to_string()), ..ende });
            }
        }
    });
    Ok(true)
}

#[tauri::command]
pub(crate) fn kanka_abbrechen(zustand: State<'_, Zustand>) {
    zustand.kanka_abbruch.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub(crate) fn kanka_pruefliste(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Prueffall>, Fehler> {
    bereich(&zustand, &id)?.kanka_pruefliste()
}

#[tauri::command]
pub(crate) fn kanka_vergleich(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Vergleich, Fehler> {
    bereich(&zustand, &id)?.kanka_vergleich(&kennung)
}

/// „Übernehmen“ oder „Behalten“ für einen Punkt der Prüfliste.
#[tauri::command]
pub(crate) fn kanka_entscheiden(zustand: State<'_, Zustand>, id: String, kennung: String, uebernehmen: bool) -> Result<Vec<Prueffall>, Fehler> {
    if zustand.kanka_laeuft.load(Ordering::Relaxed) {
        return Err(Fehler::KankaImportLaeuft);
    }
    bereich(&zustand, &id)?.kanka_entscheide(&kennung, uebernehmen)
}

/// Ein Punkt der Prüfliste für die Seite „Kanka-Abgleich“: beide Fassungen
/// so, wie sie im Artikel erscheinen. `kanka` ist, was nach „Übernehmen“ in
/// der Datei stünde, mit allem, was aus der App bleibt.
#[derive(Serialize)]
pub(crate) struct Kankaabgleich {
    fall: Prueffall,
    app: Option<Ansicht>,
    kanka: Option<Ansicht>,
}

#[tauri::command]
pub(crate) fn kanka_abgleich(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Kankaabgleich, Fehler> {
    let (fall, alt, neu) = bereich(&zustand, &id)?.kanka_fassungen(&kennung)?;
    crate::wikibefehle::mit_bereich(&zustand, &id, |w, einst, _| {
        Ok(Kankaabgleich { fall, app: alt.map(|a| w.ansicht_von(&a, einst)), kanka: neu.map(|n| w.ansicht_von(&n, einst)) })
    })
}

#[derive(Serialize)]
pub(crate) struct Kankaentscheidung {
    liste: Vec<Prueffall>,
    ruecknahme: Kankaruecknahme,
}

/// Eine Entscheidung im Kanka-Abgleich, mit allem, was Strg+Z braucht.
#[tauri::command]
pub(crate) fn kanka_abgleich_entscheiden(zustand: State<'_, Zustand>, id: String, kennung: String, uebernehmen: bool) -> Result<Kankaentscheidung, Fehler> {
    if zustand.kanka_laeuft.load(Ordering::Relaxed) {
        return Err(Fehler::KankaImportLaeuft);
    }
    let (liste, ruecknahme) = bereich(&zustand, &id)?.kanka_entscheide_mit_ruecknahme(&kennung, uebernehmen)?;
    Ok(Kankaentscheidung { liste, ruecknahme })
}

#[tauri::command]
pub(crate) fn kanka_zuruecknehmen(zustand: State<'_, Zustand>, id: String, ruecknahme: Kankaruecknahme) -> Result<Vec<Prueffall>, Fehler> {
    if zustand.kanka_laeuft.load(Ordering::Relaxed) {
        return Err(Fehler::KankaImportLaeuft);
    }
    bereich(&zustand, &id)?.kanka_nimm_zurueck(&ruecknahme)
}

/// Der Umzugsnachweis gegen den zuletzt eingelesenen Export (Z-01).
#[tauri::command]
pub(crate) async fn kanka_umzugsnachweis(zustand: State<'_, Zustand>, id: String) -> Result<Umzugsnachweis, Fehler> {
    let b = bereich(&zustand, &id)?;
    let pfad = b.kanka_importstand()?.export.map(std::path::PathBuf::from).filter(|p| p.is_dir()).ok_or(Fehler::KankaExportWeg)?;
    b.kanka_umzugsnachweis(&Export::lies(&pfad)?)
}

/// Speichert den Umzugsnachweis als Markdown an einen Ort nach Wahl.
#[tauri::command]
pub(crate) async fn kanka_umzugsnachweis_speichern(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<String>, Fehler> {
    let nachweis = kanka_umzugsnachweis(zustand, id).await?;
    let mut dialog = app.dialog().file().set_title("Umzugsnachweis speichern").set_file_name("Umzugsnachweis Kanka.md").add_filter("Markdown", &["md"]);
    if let Ok(desktop) = app.path().desktop_dir() {
        dialog = dialog.set_directory(desktop);
    }
    let Some(ziel) = dialog.blocking_save_file().and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    kaiserreich_kern::ablage::schreibe_atomar(&ziel, nachweis.als_markdown().as_bytes())?;
    Ok(Some(ziel.to_string_lossy().into_owned()))
}

/// Der Importbericht als Text.
#[tauri::command]
pub(crate) fn kanka_bericht(zustand: State<'_, Zustand>, id: String) -> Result<Option<String>, Fehler> {
    let b = bereich(&zustand, &id)?;
    let datei = b.kanka_ordner().join(kaiserreich_kern::kanka::import::BERICHT);
    if !datei.is_file() {
        return Ok(None);
    }
    Ok(Some(kaiserreich_kern::ablage::lies_text(&datei)?))
}
