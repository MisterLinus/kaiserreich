//! Kern von Kaiserreich.
//!
//! Hier liegt die gesamte Fachlogik (Daten, Suche, Sicherung, Rechte).
//! Der Kern weiß nichts von Fenstern oder der Oberfläche. Dadurch lässt er
//! sich vollständig automatisch testen und später auch von anderen Hüllen
//! (z. B. Spieltisch oder Kommandozeile) nutzen.
//!
//! Aufbau des Datenfundaments:
//!
//! * [`datenordner`]: wo die Daten liegen (Stick-Modus) und welche
//!   Arbeitsbereiche es gibt
//! * [`einstellungen`]: allgemeine Einstellungen, zuerst das Aussehen
//! * [`hauptmenue`]: Hintergründe, Musik und Einstellungen des Hauptmenüs,
//!   dazu die zuletzt offenen Tabs
//! * [`fensterplatz`]: wo Fenster zuletzt standen
//! * [`profile`]: bis zu fünf Speicherplätze für Einstellungen
//! * [`papierkorb`]: Gelöschtes aufbewahren und zurückholen
//! * [`sicherung`], [`archiv`]: Sicherungen in einen zweiten Ordner
//! * [`staende`]: bis zu fünf Speicherplätze je Arbeitsbereich
//! * [`schoner`]: der Bildschirmschoner und seine eigenen Bilder
//! * [`schutz`], [`krypto`]: Admin-Schutz und Verschlüsselung
//! * [`export`]: der Komplett-Export als .zip
//! * [`update`]: neuere Versionen finden, laden, prüfen, austauschen
//! * [`fehlerbericht`]: was schiefging, lokal festgehalten
//! * [`nutzung`]: wie lange die App geöffnet war
//! * [`kennung`]: feste IDs für Artikel und Absätze
//! * [`artikel`]: das Artikelformat mit Kopfbereich und Absätzen
//! * [`sicht`]: Geheimnisstufen und wer was sehen darf
//! * [`zeit`]: Daten und Zeiträume der Spielwelt
//! * [`bildmass`]: Breite und Höhe eines Bildes aus dem Kopf der Datei
//! * [`bogen`], [`bruch`]: der Charakterbogen als Datei und exakte Brüche
//! * [`format`]: Formatversion und Anpassung älterer Daten
//! * [`ablage`], [`dateiname`]: sicheres Schreiben und erlaubte Dateinamen

pub mod ablage;
pub mod archiv;
pub mod cloud;
pub mod aufbau;
pub mod artikel;
pub mod base64;
pub mod bildmass;
pub mod blog;
pub mod blogreise;
pub mod beute;
pub mod bogen;
pub mod altbogen;
pub mod aufnull;
pub mod bogenhinweise;
pub mod bogenpruefung;
pub mod bogenreise;
pub mod bogenverlauf;
pub mod bruch;
pub mod dateiname;
pub mod dateiordner;
pub mod datenordner;
pub mod debug;
pub mod effekte;
pub mod einrichtung;
pub mod einspielen;
pub mod entwuerfe;
pub mod dienstzugang;
pub mod einstellungen;
pub mod export;
pub mod fassungen;
pub mod fehler;
pub mod fehlerbericht;
pub mod fensterplatz;
pub mod format;
pub mod hauptmenue;
pub mod kacheldatei;
pub mod kaiserleliste;
pub mod kalender;
pub mod festkopie;
pub mod geschichte;
pub mod lebenslauf;
pub mod kampagne;
pub mod kampagnenpaket;
pub mod kampagnentexte;
pub mod kampf;
pub mod karte;
pub mod reise;
pub mod machtapparat;
pub mod kanka;
pub mod kennung;
pub mod fernkonto;
pub mod feedback;
pub mod geraete;
pub mod kommentare;
pub mod konten;
pub mod ki;
pub mod kontowechsel;
pub mod krypto;
pub mod leseecke;
pub mod nutzung;
pub mod papierkorb;
pub mod platte;
pub mod postfach;
pub mod praesentationen;
pub mod profile;
pub mod raetsel;
pub mod spiele;
pub mod rechner;
pub mod regelwerk;
pub mod rueckgabe;
pub mod schoner;
pub mod sammler;
pub mod schaden;
pub mod schutz;
pub mod spielerarchiv;
pub mod spielerpaket;
pub mod aussehensfreigaben;
pub mod spielerprofil;
pub mod spielerwelt;
pub mod spielserie;
pub mod unterschriften;
pub mod vergleich;
pub mod sicherung;
pub mod sicht;
pub mod staende;
pub mod tausch;
pub mod testlaeufe;
pub mod testwelt;
pub mod update;
pub mod wiki;
pub mod wikitexte;
pub mod zeit;

use serde::Serialize;

pub use fehler::{Ergebnis, Fehler};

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
    pub formatversion: u32,
    /// Ob die KI ohne Schalter da ist, also in der Testversion; die Hülle setzt
    /// das. In der gewöhnlichen App sagt es der Befehl `ki_schalter`.
    pub ki: bool,
}

pub fn app_info() -> AppInfo {
    AppInfo {
        name: APP_NAME.to_string(),
        version: APP_VERSION.to_string(),
        formatversion: format::FORMATVERSION,
        ki: false,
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
        let nummer = info.version.split('-').next().unwrap();
        assert_eq!(nummer.split('.').count(), 3, "Version hat die Form x.y.z, dahinter höchstens „-test.n“");
    }

    #[test]
    fn app_info_geht_als_json_an_die_oberflaeche() {
        let json = serde_json::to_value(app_info()).unwrap();
        assert_eq!(json["name"], "Kaiserreich");
        assert_eq!(json["version"], APP_VERSION);
        assert_eq!(json["formatversion"], 1);
    }
}
