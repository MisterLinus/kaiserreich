//! Fensterhülle von Kaiserreich.
//!
//! Diese Schicht bleibt bewusst dünn: Sie öffnet das Fenster und reicht
//! Anfragen der Oberfläche an den Kern weiter. Fachlogik gehört in `kern`.

use kaiserreich_kern::AppInfo;

#[tauri::command]
fn app_info() -> AppInfo {
    kaiserreich_kern::app_info()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("Kaiserreich konnte nicht gestartet werden");
}
