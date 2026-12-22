//! Die Zähler für den Jahresrückblick „Kaiserreich Wrapped“ (Schritt 13).
//!
//! Jede App schickt ihren Zählerstand verschlossen her: ein Spieler mit
//! seinem Kontoschlüssel, die Spielleitung mit ihrem. Der Dienst kann nichts
//! davon lesen; er hebt je Konto den letzten Stand auf. So überstehen die
//! Zähler einen neuen PC, und die App der Spielleitung liest alle für die
//! Gesamtansicht und die Rangliste.
//!
//! ```text
//! zaehler/<Konto>.txt        verschlossen (Hex), der Stand eines Spielers
//! zaehler/spielleitung.txt   verschlossen (Hex), der Stand der Spielleitung
//! zaehler/sammeln.json       {"aus": false}, der Schalter der Spielleitung
//! ```
//!
//! Spieler mit Sitzung: `GET` und `PUT /spieler/zaehler`, nur der eigene
//! Stand. Spielleitung: `GET /admin/zaehler` (alle), `PUT
//! /admin/zaehler/eigen` und `PUT /admin/zaehler/sammeln`.

use crate::server::{Anfrage, Antwort, Lage};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "zaehler";
const SPIELLEITUNG: &str = "spielleitung";
/// So groß darf ein Stand verschlossen sein (Hex). Ein Jahr mit allen
/// Artikeln gelesen bleibt weit darunter.
const HOECHSTENS: u64 = 8 * 1024 * 1024;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Schalter {
    #[serde(default)]
    aus: bool,
}

#[derive(Deserialize)]
struct Stand {
    daten: String,
}

pub(crate) fn ist_kontoname(k: &str) -> bool {
    (1..=64).contains(&k.len())
        && k != SPIELLEITUNG
        && k.bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
}

fn ist_hex(d: &str) -> bool {
    !d.is_empty() && d.len().is_multiple_of(2) && d.bytes().all(|b| b.is_ascii_hexdigit())
}

fn datei(daten: &Path, name: &str) -> PathBuf {
    daten.join(ORDNER).join(format!("{name}.txt"))
}

fn sperre(lage: &Lage) -> std::sync::MutexGuard<'_, ()> {
    lage.zaehler.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ob die Spielleitung das Sammeln eingeschaltet hat (ab Werk an).
pub fn sammeln(daten: &Path) -> bool {
    std::fs::read(daten.join(ORDNER).join("sammeln.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Schalter>(&b).ok())
        .is_none_or(|s| !s.aus)
}

fn lies(daten: &Path, name: &str) -> Option<String> {
    std::fs::read_to_string(datei(daten, name))
        .ok()
        .filter(|d| ist_hex(d))
}

fn schreibe(daten: &Path, name: &str, inhalt: &str) -> Result<(), Antwort> {
    if !ist_hex(inhalt) {
        return Err(Antwort::fehler(400, "Der Zählerstand ist unlesbar."));
    }
    crate::spielerarchiv::schreibe_atomar(&datei(daten, name), inhalt.as_bytes()).map_err(|f| {
        Antwort::fehler(
            500,
            &format!("Der Zählerstand ließ sich nicht speichern: {f}"),
        )
    })
}

/// Alle Stände der Spieler, nach Konto.
pub fn alle(daten: &Path) -> std::collections::BTreeMap<String, String> {
    let mut aus = std::collections::BTreeMap::new();
    let Ok(e) = std::fs::read_dir(daten.join(ORDNER)) else {
        return aus;
    };
    for d in e.flatten() {
        let name = d.file_name().to_string_lossy().to_string();
        let Some(konto) = name.strip_suffix(".txt").filter(|k| ist_kontoname(k)) else {
            continue;
        };
        if let Some(s) = lies(daten, konto) {
            aus.insert(konto.to_string(), s);
        }
    }
    aus
}

async fn stand(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Result<Stand, Antwort> {
    let b = crate::spielerarchiv::koerper(anfrage, leser, HOECHSTENS).await?;
    serde_json::from_slice(&b).map_err(|f| Antwort::fehler(400, &format!("Unlesbar: {f}")))
}

/// Der Weg eines angemeldeten Spielers. `konto` steht durch die Sitzung fest.
pub(crate) async fn spieler(
    lage: &Lage,
    konto: &str,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    let daten = lage.einstellungen.daten.clone();
    if !ist_kontoname(konto) {
        return Antwort::fehler(400, "Unbekanntes Konto.");
    }
    match anfrage.methode.as_str() {
        "GET" => {
            let _s = sperre(lage);
            Antwort::json(
                200,
                &serde_json::json!({ "daten": lies(&daten, konto), "sammeln": sammeln(&daten) }),
            )
        }
        "PUT" => {
            let s = match stand(anfrage, leser).await {
                Ok(s) => s,
                Err(a) => return a,
            };
            let _s = sperre(lage);
            match schreibe(&daten, konto, &s.daten) {
                Ok(()) => Antwort::json(200, &serde_json::json!({ "sammeln": sammeln(&daten) })),
                Err(a) => a,
            }
        }
        _ => Antwort::fehler(404, "Gibt es nicht."),
    }
}

/// Die Wege der Spielleitung.
pub(crate) async fn admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    let daten = lage.einstellungen.daten.clone();
    match (anfrage.methode.as_str(), anfrage.pfad.as_str()) {
        ("GET", "/admin/zaehler") => {
            let _s = sperre(lage);
            Antwort::json(
                200,
                &serde_json::json!({ "konten": alle(&daten), "spielleitung": lies(&daten, SPIELLEITUNG), "sammeln": sammeln(&daten) }),
            )
        }
        ("PUT", "/admin/zaehler/eigen") => {
            let s = match stand(anfrage, leser).await {
                Ok(s) => s,
                Err(a) => return a,
            };
            let _s = sperre(lage);
            match schreibe(&daten, SPIELLEITUNG, &s.daten) {
                Ok(()) => Antwort::json(200, &serde_json::json!({ "sammeln": sammeln(&daten) })),
                Err(a) => a,
            }
        }
        ("PUT", "/admin/zaehler/sammeln") => {
            let b = match crate::spielerarchiv::koerper(anfrage, leser, 1024).await {
                Ok(b) => b,
                Err(a) => return a,
            };
            let Ok(s) = serde_json::from_slice::<Schalter>(&b) else {
                return Antwort::fehler(400, "Unlesbar.");
            };
            let _s = sperre(lage);
            match crate::spielerarchiv::schreibe_atomar(
                &daten.join(ORDNER).join("sammeln.json"),
                &serde_json::to_vec(&s).unwrap_or_default(),
            ) {
                Ok(()) => Antwort::json(200, &serde_json::json!({ "sammeln": !s.aus })),
                Err(f) => Antwort::fehler(500, &f.to_string()),
            }
        }
        _ => Antwort::fehler(404, "Gibt es nicht."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staende_je_konto_und_der_schalter() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path();
        assert!(sammeln(d), "ab Werk an");
        assert!(schreibe(d, "bena", "abcd").is_ok());
        assert!(schreibe(d, SPIELLEITUNG, "ef01").is_ok());
        assert!(schreibe(d, "cora", "kein hex").is_err());
        let a = alle(d);
        assert_eq!(a.len(), 1, "die Spielleitung steht nicht bei den Spielern");
        assert_eq!(a["bena"], "abcd");
        std::fs::write(d.join(ORDNER).join("sammeln.json"), br#"{"aus":true}"#).unwrap();
        assert!(!sammeln(d));
        assert!(!ist_kontoname("../x") && !ist_kontoname(SPIELLEITUNG));
    }
}
