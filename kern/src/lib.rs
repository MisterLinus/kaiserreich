//! Kern von Kaiserreich.
//!
//! Hier liegt die gesamte Fachlogik (Daten, Suche, Sicherung, Rechte).
//! Der Kern weiß nichts von Fenstern oder der Oberfläche. Dadurch lässt er
//! sich vollständig automatisch testen und später auch von anderen Hüllen
//! (z. B. Spieltisch oder Kommandozeile) nutzen.

use serde::Serialize;

/// Anzeigename der App.
pub const APP_NAME: &str = "Kaiserreich";

/// Version der App. Kommt aus der zentralen Angabe in der obersten Cargo.toml.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Grundangaben zur App, wie sie die Oberfläche anzeigt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

pub fn app_info() -> AppInfo {
    AppInfo {
        name: APP_NAME.to_string(),
        version: APP_VERSION.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_nennt_name_und_version() {
        let info = app_info();
        assert_eq!(info.name, "Kaiserreich");
        assert!(!info.version.is_empty());
        assert_eq!(info.version.split('.').count(), 3, "Version hat die Form x.y.z");
    }

    #[test]
    fn app_info_geht_als_json_an_die_oberflaeche() {
        let json = serde_json::to_value(app_info()).unwrap();
        assert_eq!(json["name"], "Kaiserreich");
        assert_eq!(json["version"], APP_VERSION);
    }
}
