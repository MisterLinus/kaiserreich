//! Der Vermittlungsdienst der Kaiserreich-App (Schritt 12).
//!
//! Er läuft auf einem kleinen Server hinter Caddy, das die verschlüsselte
//! Verbindung (HTTPS) übernimmt; der Dienst selbst hört nur auf der eigenen
//! Maschine (`127.0.0.1`). Er sieht nie Inhalte: Was die Apps hochladen, ist
//! vorher von ihnen verschlüsselt. In 12a kann er:
//!
//! - `GET /gesund`: ob er läuft, mit Version. Ohne Anmeldung.
//! - `GET /admin/uebersicht`: belegter und freier Speicher, seit wann er
//!   läuft und wann zuletzt gesichert wurde. Nur mit dem Admin-Schlüssel.
//! - `GET /admin/sicherung`: alle Daten als ein Archiv für die
//!   Rück-Sicherung auf den PC der Spielleitung.
//! - `PUT /admin/sicherung`: ein solches Archiv zurückspielen, aber nur auf
//!   einen leeren Dienst. Einen gefüllten überschreibt er nie.
//!
//! Ab 12b führt er die Spielerkonten: Einladung, Anmeldung mit Bremse und
//! zweitem Faktor, Geräte und Sitzungen, Sperre und Mindestversion, und
//! die Reset-Mail für „Passwort vergessen“ (siehe `konten`).
//!
//! Ab 12c liegt dort das gemeinsame Archiv: das Wiki in verschlossenen
//! Teilen, je Spieler ein verschlossener Schlüsselbund (siehe `spielerarchiv`).
//!
//! Ab 12e hat jedes Konto dort seine persönliche Cloud: Lese-Ecke, Notizen
//! und Einstellungen, dazu den Feed für die Spielleitung (siehe `cloud`).
//!
//! Ab 0.5.0 zählt er die KI-Kosten aller Geräte der Spielleitung gemeinsam
//! (siehe `ki`).
//!
//! Den Admin-Schlüssel kennt nur die App der Spielleitung. Der Dienst
//! speichert nur seinen SHA-256-Fingerabdruck (`admin` in der
//! Einstellungsdatei); wer die Datei liest, kann sich damit nicht anmelden.

pub mod archiv;
pub mod aufraeumen;
pub mod blogs;
pub mod boegen;
pub mod cloud;
pub mod einstellungen;
pub mod feedback;
pub mod geraete;
pub mod ki;
pub mod konten;
pub mod mail;
pub mod melder;
pub mod seite;
pub mod server;
pub mod spielerarchiv;
mod wege;
pub mod raetsel;
pub mod zaehler;

pub use einstellungen::Einstellungen;

/// Die Version des Dienstes, wie sie `/gesund` meldet.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
