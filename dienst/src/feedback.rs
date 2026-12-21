//! Feedback der Spieler an die Spielleitung (Schritt 12g).
//!
//! Ein Spieler schickt Text und Bilder, mit seinem Kontoschlüssel
//! verschlossen. Der Dienst hebt es auf, bis die App der Spielleitung es
//! abholt, und kann nichts davon lesen. Kein Spieler kommt an Feedback
//! heran, auch nicht an sein eigenes: Für Spieler gibt es nur das Abgeben.
//!
//! ```text
//! feedback/<Konto>/<Kennung>.json   {id, zeit, daten}, daten verschlossen (Hex)
//! ```
//!
//! Für Spieler mit Sitzung: `POST /spieler/feedback`. Für die Spielleitung:
//! `GET /admin/feedback`, `GET /admin/feedback/<Konto>/<Kennung>` und
//! `POST /admin/feedback/abgeholt`.

use crate::server::{Anfrage, Antwort, Lage, jetzt};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "feedback";
/// So groß darf ein Feedback verschlossen sein (Hex, also doppelt so viel
/// wie die Bytes). Fünf verkleinerte Bilder passen gut hinein.
const HOECHSTENS: u64 = 32 * 1024 * 1024;
/// So viel darf je Konto auf das Abholen warten.
const FACH_ANZAHL: usize = 40;
const FACH_GROESSE: u64 = 200 * 1024 * 1024;

/// Ein Feedback, wie es hier liegt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Eingang {
    pub id: String,
    pub zeit: u64,
    pub daten: String,
}

/// Was die Spielleitung in der Liste sieht.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Blick {
    pub konto: String,
    pub id: String,
    pub zeit: u64,
    pub groesse: u64,
}

#[derive(Deserialize)]
struct Abgeben {
    id: String,
    daten: String,
}

#[derive(Deserialize)]
struct Abgeholt {
    #[serde(default)]
    eintraege: Vec<Paar>,
}

#[derive(Deserialize)]
struct Paar {
    konto: String,
    id: String,
}

fn ist_kontoname(k: &str) -> bool {
    (1..=64).contains(&k.len())
        && k.bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
}

/// Die Kennung eines Feedbacks vergibt die App: 32 Zeichen Hex.
fn ist_kennung(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn ist_hex(d: &str) -> bool {
    !d.is_empty() && d.len().is_multiple_of(2) && d.bytes().all(|b| b.is_ascii_hexdigit())
}

fn datei(daten: &Path, konto: &str, id: &str) -> PathBuf {
    daten.join(ORDNER).join(konto).join(format!("{id}.json"))
}

fn sperre(lage: &Lage) -> std::sync::MutexGuard<'_, ()> {
    lage.feedback.lock().unwrap_or_else(|e| e.into_inner())
}

/// Nimmt ein Feedback an. Kommt dieselbe Kennung zweimal (die App hat nach
/// einem Abbruch noch einmal geschickt), bleibt es bei einem.
pub(crate) fn nimm_an(
    daten: &Path,
    konto: &str,
    id: &str,
    inhalt: &str,
    zeit: u64,
) -> Result<bool, Antwort> {
    if !ist_kontoname(konto) || !ist_kennung(id) || !ist_hex(inhalt) {
        return Err(Antwort::fehler(400, "Das Feedback ist unvollständig."));
    }
    let ziel = datei(daten, konto, id);
    if ziel.exists() {
        return Ok(false);
    }
    let (anzahl, groesse) = fach(daten, konto);
    if anzahl >= FACH_ANZAHL || groesse + inhalt.len() as u64 > FACH_GROESSE {
        return Err(Antwort::fehler(
            429,
            "Beim Server wartet schon viel Feedback von dir. Die App schickt es später.",
        ));
    }
    let wert = Eingang {
        id: id.into(),
        zeit,
        daten: inhalt.into(),
    };
    crate::spielerarchiv::schreibe_atomar(&ziel, &serde_json::to_vec(&wert).unwrap_or_default())
        .map_err(|f| {
            Antwort::fehler(500, &format!("Das Feedback ließ sich nicht speichern: {f}"))
        })?;
    Ok(true)
}

/// Wie viel von einem Konto wartet: Anzahl und Größe.
fn fach(daten: &Path, konto: &str) -> (usize, u64) {
    let Ok(e) = std::fs::read_dir(daten.join(ORDNER).join(konto)) else {
        return (0, 0);
    };
    e.flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
        .fold((0, 0), |(n, g), e| {
            (n + 1, g + e.metadata().map(|m| m.len()).unwrap_or(0))
        })
}

/// Alles, was auf das Abholen wartet, das älteste zuerst.
pub fn liste(daten: &Path) -> Vec<Blick> {
    let mut aus = Vec::new();
    let Ok(konten) = std::fs::read_dir(daten.join(ORDNER)) else {
        return aus;
    };
    for k in konten.flatten() {
        let konto = k.file_name().to_string_lossy().to_string();
        if !ist_kontoname(&konto) {
            continue;
        }
        let Ok(dateien) = std::fs::read_dir(k.path()) else {
            continue;
        };
        for d in dateien.flatten() {
            let name = d.file_name().to_string_lossy().to_string();
            let Some(id) = name.strip_suffix(".json").filter(|i| ist_kennung(i)) else {
                continue;
            };
            let Some(e) = lies(&d.path()) else { continue };
            aus.push(Blick {
                konto: konto.clone(),
                id: id.into(),
                zeit: e.zeit,
                groesse: e.daten.len() as u64 / 2,
            });
        }
    }
    aus.sort_by(|a, b| (a.zeit, &a.konto, &a.id).cmp(&(b.zeit, &b.konto, &b.id)));
    aus
}

fn lies(pfad: &Path) -> Option<Eingang> {
    std::fs::read(pfad)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
}

/// Entfernt, was die Spielleitung abgeholt hat.
pub fn entferne(daten: &Path, konto: &str, id: &str) -> bool {
    if !ist_kontoname(konto) || !ist_kennung(id) {
        return false;
    }
    let ziel = datei(daten, konto, id);
    let weg = std::fs::remove_file(&ziel).is_ok();
    // Ein leerer Ordner bleibt nicht liegen.
    if let Some(o) = ziel.parent() {
        let _ = std::fs::remove_dir(o);
    }
    weg
}

/// Der Weg eines angemeldeten Spielers. `konto` steht durch die Sitzung fest.
pub(crate) async fn spieler(
    lage: &Lage,
    konto: &str,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    if (anfrage.methode.as_str(), anfrage.pfad.as_str()) != ("POST", "/spieler/feedback") {
        return Antwort::fehler(404, "Gibt es nicht.");
    }
    let a: Abgeben = match crate::spielerarchiv::koerper(anfrage, leser, HOECHSTENS).await {
        Ok(b) => match serde_json::from_slice(&b) {
            Ok(a) => a,
            Err(f) => return Antwort::fehler(400, &format!("Unlesbar: {f}")),
        },
        Err(a) => return a,
    };
    let _s = sperre(lage);
    match nimm_an(&lage.einstellungen.daten, konto, &a.id, &a.daten, jetzt()) {
        Ok(_) => Antwort::json(200, &serde_json::json!({ "angekommen": true })),
        Err(a) => a,
    }
}

/// Die Wege der Spielleitung.
pub(crate) async fn admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    let daten = lage.einstellungen.daten.clone();
    let pfad = anfrage.pfad.as_str();
    match anfrage.methode.as_str() {
        "GET" if pfad == "/admin/feedback" || pfad == "/admin/feedback/" => {
            let _s = sperre(lage);
            Antwort::json(200, &serde_json::json!({ "eingaenge": liste(&daten) }))
        }
        "GET" => {
            let teile: Vec<&str> = pfad
                .trim_start_matches("/admin/feedback/")
                .split('/')
                .collect();
            let [konto, id] = teile[..] else {
                return Antwort::fehler(404, "Gibt es nicht.");
            };
            if !ist_kontoname(konto) || !ist_kennung(id) {
                return Antwort::fehler(404, "Gibt es nicht.");
            }
            let _s = sperre(lage);
            match lies(&datei(&daten, konto, id)) {
                Some(e) => Antwort::json(200, &e),
                None => Antwort::fehler(404, "Dieses Feedback gibt es nicht mehr."),
            }
        }
        "POST" if pfad == "/admin/feedback/abgeholt" => {
            let a: Abgeholt = match crate::spielerarchiv::koerper(anfrage, leser, 1024 * 1024).await
            {
                Ok(b) => match serde_json::from_slice(&b) {
                    Ok(a) => a,
                    Err(f) => return Antwort::fehler(400, &format!("Unlesbar: {f}")),
                },
                Err(a) => return a,
            };
            let _s = sperre(lage);
            let n = a
                .eintraege
                .iter()
                .filter(|p| entferne(&daten, &p.konto, &p.id))
                .count();
            Antwort::json(200, &serde_json::json!({ "entfernt": n }))
        }
        _ => Antwort::fehler(404, "Gibt es nicht."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn dasselbe_feedback_bleibt_eines_und_verschwindet_nach_dem_abholen() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path();
        assert!(matches!(nimm_an(d, "bena", ID, "abcd", 5), Ok(true)));
        assert!(matches!(nimm_an(d, "bena", ID, "abcd", 6), Ok(false)));
        let l = liste(d);
        assert_eq!(
            l,
            vec![Blick {
                konto: "bena".into(),
                id: ID.into(),
                zeit: 5,
                groesse: 2
            }]
        );
        assert!(entferne(d, "bena", ID));
        assert!(liste(d).is_empty());
        assert!(!d.join(ORDNER).join("bena").exists());
    }

    #[test]
    fn unsinn_wird_nicht_angenommen() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path();
        assert!(nimm_an(d, "bena", "../../etc", "abcd", 1).is_err());
        assert!(nimm_an(d, "../x", ID, "abcd", 1).is_err());
        assert!(nimm_an(d, "bena", ID, "kein hex", 1).is_err());
        assert!(nimm_an(d, "bena", ID, "", 1).is_err());
        assert!(!entferne(d, "bena", "../konten"));
        assert!(liste(d).is_empty());
    }

    #[test]
    fn ein_volles_fach_nimmt_nichts_mehr() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path();
        for i in 0..FACH_ANZAHL {
            assert!(nimm_an(d, "bena", &format!("{i:032x}"), "ab", 1).is_ok());
        }
        assert!(nimm_an(d, "bena", &format!("{:032x}", 999), "ab", 1).is_err());
        // Andere Konten trifft das nicht.
        assert!(matches!(nimm_an(d, "cora", ID, "ab", 1), Ok(true)));
    }
}
