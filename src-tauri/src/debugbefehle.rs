//! Befehle für das Debug-Menü: Fehlerbericht als Zip, Datenprüfung,
//! Systemangaben, Werkzeuge und das ausführliche Protokoll. Die Regeln
//! stehen im Kern (`kern/src/debug.rs`, `kern/src/wiki/pruefung.rs`).
//!
//! Das Menü ist nur für den Admin; die Oberfläche zeigt es Spielern nie.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Ortsart;
use kaiserreich_kern::debug::{self, Berichtsdatei, Systemangaben};
use kaiserreich_kern::fehlerbericht::Quelle;
use kaiserreich_kern::wiki::pruefung::Pruefbericht;
use kaiserreich_kern::wiki::verzeichnis::Verzeichnis;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::berichtbefehle::halte_fest;
use crate::{Zustand, melde};

fn ortsart(art: Ortsart) -> &'static str {
    match art {
        Ortsart::Stick => "neben der App (Stick)",
        Ortsart::Gewaehlt => "selbst gewählt",
        Ortsart::Standard => "Standardordner",
        Ortsart::Vorgabe => "vorgegeben",
    }
}

#[cfg(windows)]
fn breit(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Name und Ausgabe von Windows, etwa „Windows 11 Home 24H2 (Build 26100)“.
#[cfg(windows)]
fn betriebssystem() -> String {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let lies = |wert: &str| -> Option<String> {
        let schluessel = breit(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
        let name = breit(wert);
        let mut puffer = [0u16; 256];
        let mut groesse = (puffer.len() * 2) as u32;
        // SAFETY: Alle Zeiger zeigen auf gültigen, ausreichend großen Speicher dieser Funktion.
        let ergebnis = unsafe {
            RegGetValueW(HKEY_LOCAL_MACHINE, schluessel.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), puffer.as_mut_ptr().cast(), &mut groesse)
        };
        if ergebnis != 0 {
            return None;
        }
        let laenge = (groesse as usize / 2).saturating_sub(1).min(puffer.len());
        Some(String::from_utf16_lossy(&puffer[..laenge]).trim().to_string()).filter(|s| !s.is_empty())
    };
    let build = lies("CurrentBuild");
    // Windows 11 meldet sich in der Registry noch als „Windows 10“; die Build-Nummer verrät es.
    let mut name = lies("ProductName").unwrap_or_else(|| "Windows".into());
    if build.as_deref().and_then(|b| b.parse::<u32>().ok()).is_some_and(|b| b >= 22000) {
        name = name.replace("Windows 10", "Windows 11");
    }
    let ausgabe = lies("DisplayVersion").map(|a| format!(" {a}")).unwrap_or_default();
    match build {
        Some(b) => format!("{name}{ausgabe} (Build {b})"),
        None => format!("{name}{ausgabe}"),
    }
}

#[cfg(not(windows))]
fn betriebssystem() -> String {
    format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH)
}

/// Freier Speicher auf dem Laufwerk eines Ordners.
#[cfg(windows)]
fn frei(ordner: &std::path::Path) -> Option<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let pfad = breit(&ordner.to_string_lossy());
    let mut frei = 0u64;
    // SAFETY: Der Pfad endet mit 0; die übrigen Zeiger dürfen null sein.
    let ok = unsafe { GetDiskFreeSpaceExW(pfad.as_ptr(), &mut frei, std::ptr::null_mut(), std::ptr::null_mut()) };
    (ok != 0).then_some(frei)
}

#[cfg(not(windows))]
fn frei(_ordner: &std::path::Path) -> Option<u64> {
    None
}

fn systemangaben(zustand: &Zustand) -> Result<Systemangaben, Fehler> {
    let ort = zustand.ort().ok_or(Fehler::KeinDatenort)?;
    let daten = zustand.datenordner()?;
    crate::berichtbefehle::zaehle_nutzung(zustand);
    let sitzung = daten.lies_nutzung().map(|n| n.sekunden_der_sitzung(zustand.sitzungsbeginn)).unwrap_or(0);
    Ok(Systemangaben {
        app: kaiserreich_kern::APP_NAME.into(),
        version: kaiserreich_kern::APP_VERSION.into(),
        formatversion: kaiserreich_kern::format::FORMATVERSION,
        betriebssystem: betriebssystem(),
        datenordner: ort.pfad.to_string_lossy().into_owned(),
        ortsart: ortsart(ort.art).into(),
        frei_bytes: frei(&ort.pfad),
        ordner: debug::ordnergroessen(&ort.pfad),
        sitzung_sekunden: sitzung,
        startzeiten: crate::sperre(&zustand.startzeiten).clone(),
    })
}

#[cfg(all(test, windows, not(feature = "testversion")))]
pub(crate) fn probe_berichtsinhalt(zustand: &Zustand) -> Result<Vec<Berichtsdatei>, Fehler> {
    Ok(debug::berichtsinhalt(&zustand.datenordner()?, &systemangaben(zustand)?))
}

#[tauri::command]
pub(crate) fn debug_system(zustand: State<'_, Zustand>) -> Result<Systemangaben, Fehler> {
    systemangaben(&zustand)
}

/// Was in den Fehlerbericht käme, zum Ansehen vor dem Speichern.
#[tauri::command]
pub(crate) fn debug_bericht_vorschau(zustand: State<'_, Zustand>) -> Result<Vec<Berichtsdatei>, Fehler> {
    let system = systemangaben(&zustand)?;
    Ok(debug::berichtsinhalt(&zustand.datenordner()?, &system))
}

/// Speichert den Fehlerbericht als Zip-Datei. Vorgeschlagen ist der Desktop.
/// Liefert den Pfad, oder nichts, wenn der Nutzer abbricht.
#[tauri::command]
pub(crate) async fn debug_bericht_speichern(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Option<String>, Fehler> {
    let system = systemangaben(&zustand)?;
    let inhalt = debug::berichtsinhalt(&zustand.datenordner()?, &system);
    let tag = kaiserreich_kern::nutzung::tag_von(kaiserreich_kern::nutzung::jetzt());
    let mut dialog = app.dialog().file().set_title("Fehlerbericht speichern").set_file_name(format!("Kaiserreich-Fehlerbericht-{tag}.zip")).add_filter("Zip-Datei", &["zip"]);
    if let Ok(desktop) = app.path().desktop_dir() {
        dialog = dialog.set_directory(desktop);
    }
    let Some(ziel) = dialog.blocking_save_file().and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    debug::schreibe_zip(&inhalt, &ziel)?;
    Ok(Some(ziel.to_string_lossy().into_owned()))
}

/// Tausche, die nicht zu Ende kamen, etwa nach einem Stromausfall mitten
/// im Zurückspielen einer Sicherung.
#[tauri::command]
pub(crate) fn taeusche_offen(zustand: State<'_, Zustand>) -> Result<Vec<kaiserreich_kern::tausch::OffenerTausch>, Fehler> {
    let wurzel = zustand.datenordner()?.wurzel;
    // Was von fertigen Tauschen noch daliegt, verschwindet bei der Gelegenheit.
    kaiserreich_kern::tausch::raeume_reste(&wurzel);
    Ok(kaiserreich_kern::tausch::offene(&wurzel))
}

/// Löst einen offenen Tausch auf: zurück zum vorigen Stand oder zu Ende.
/// Fragt nie selbst; die Oberfläche fragt vorher nach.
#[tauri::command]
pub(crate) fn tausch_loesen(zustand: State<'_, Zustand>, tausch: String, zurueck: bool) -> Result<Vec<kaiserreich_kern::tausch::OffenerTausch>, Fehler> {
    let wurzel = zustand.datenordner()?.wurzel;
    kaiserreich_kern::tausch::loese(&wurzel, &tausch, zurueck)?;
    Ok(kaiserreich_kern::tausch::offene(&wurzel))
}

/// Prüft das Wiki eines Arbeitsbereichs. Ändert nichts.
#[tauri::command]
pub(crate) async fn debug_pruefen(zustand: State<'_, Zustand>, id: String) -> Result<Pruefbericht, Fehler> {
    crate::wikibefehle::mit_bereich(&zustand, &id, |w, _, _| Ok(w.pruefe()))
}

/// Baut das Verzeichnis und den Suchindex eines Arbeitsbereichs ganz neu
/// aus den Dateien auf. Ändert keinen Artikel. Liefert die Zahl der Artikel.
#[tauri::command]
pub(crate) async fn debug_suchindex_neu(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<usize, Fehler> {
    let bereich = zustand.datenordner()?.arbeitsbereich(&id)?;
    let ordner = bereich.artikel_ordner();
    let mut neu = Verzeichnis::neu(&ordner);
    neu.aktualisiere()?;
    let anzahl = neu.anzahl();
    {
        let mut alle = zustand.wiki.0.lock().unwrap_or_else(|e| e.into_inner());
        alle.insert(ordner, Arc::new(Mutex::new(neu)));
    }
    melde(&app, "wiki", "app", id);
    Ok(anzahl)
}

/// Vergisst die verkleinerten Bilder; sie entstehen beim nächsten Ansehen neu.
#[tauri::command]
pub(crate) fn debug_vorschaubilder_neu() -> usize {
    crate::medien::leere_vorschaulager()
}

/// Öffnet einen Ordner der App im Explorer.
#[tauri::command]
pub(crate) fn debug_ordner_oeffnen(app: AppHandle, zustand: State<'_, Zustand>, welcher: String) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    let ordner: PathBuf = match welcher.as_str() {
        "daten" => daten.wurzel.clone(),
        "bericht" => daten.fehlerbericht().datei().parent().map(PathBuf::from).unwrap_or_else(|| daten.wurzel.clone()),
        "sicherungen" => {
            let einstellung = daten.lies_einstellungen()?.sicherung;
            crate::sicherungsbasis(&zustand, &einstellung)?
        }
        _ => return Err(Fehler::OrdnerNichtGeoeffnet { pfad: PathBuf::from(welcher), grund: "Diesen Ordner kennt die App nicht.".into() }),
    };
    if !ordner.is_dir() {
        return Err(Fehler::OrdnerNichtGeoeffnet { pfad: ordner, grund: "Es gibt ihn (noch) nicht.".into() });
    }
    app.opener().open_path(ordner.to_string_lossy(), None::<&str>).map_err(|e| Fehler::OrdnerNichtGeoeffnet { pfad: ordner.clone(), grund: e.to_string() })
}

// ---------- Ausführliches Protokoll ----------

/// Schaltet das ausführliche Protokoll für diese Sitzung ein oder aus. Nach
/// einem Neustart ist es immer aus.
#[tauri::command]
pub(crate) fn protokoll_setzen(app: AppHandle, zustand: State<'_, Zustand>, an: bool) -> bool {
    let vorher = zustand.protokoll.swap(an, Ordering::Relaxed);
    if vorher != an {
        let text = if an { "Ausführliches Protokoll eingeschaltet." } else { "Ausführliches Protokoll ausgeschaltet." };
        halte_fest(&zustand, Quelle::Protokoll, text, "");
    }
    melde(&app, "protokoll", "app", an);
    an
}

#[tauri::command]
pub(crate) fn protokoll_stand(zustand: State<'_, Zustand>) -> bool {
    zustand.protokoll.load(Ordering::Relaxed)
}

/// Die Oberfläche meldet einen langsamen oder fehlgeschlagenen Aufruf. Nur
/// der Name des Befehls, die Dauer und die Fehlermeldung, nie die Daten.
#[tauri::command]
pub(crate) fn protokoll_melden(zustand: State<'_, Zustand>, befehl: String, dauer_ms: u64, fehler: Option<String>) {
    if !zustand.protokoll.load(Ordering::Relaxed) || zustand.protokolliert.fetch_add(1, Ordering::Relaxed) >= 1_000 {
        return;
    }
    let befehl: String = befehl.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(60).collect();
    let meldung = match &fehler {
        Some(_) => format!("{befehl} schlug nach {dauer_ms} ms fehl"),
        None => format!("{befehl} brauchte {dauer_ms} ms"),
    };
    halte_fest(&zustand, Quelle::Protokoll, &meldung, fehler.as_deref().unwrap_or_default());
}

/// Schaltet den Hinweis auf neue Fehler unten rechts ein oder aus.
#[tauri::command]
pub(crate) fn fehlerhinweis_setzen(fenster: WebviewWindow, zustand: State<'_, Zustand>, an: bool) -> Result<kaiserreich_kern::einstellungen::Allgemein, Fehler> {
    let neu = zustand.aendere(|e| e.allgemein.fehlerhinweis = an)?.allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}
