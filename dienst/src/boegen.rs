//! Die Charakterbögen zwischen Spielern und Spielleitung (0.6.4).
//!
//! Jeder Bogen liegt hier verschlossen mit dem Kontoschlüssel des Spielers,
//! dem er gehört. Öffnen können ihn nur seine App und die der Spielleitung.
//! Der Dienst zählt nur die Fassungen hoch: Wer auf einer überholten aufbaut,
//! bekommt 409 und führt erst zusammen. Welchem Konto ein Bogen gehört, steht
//! durch die Sitzung fest, nie durch etwas in der Anfrage.
//!
//! Auf demselben Weg reisen die Regeln, die ein Spieler zum Rechnen braucht.
//! Die darf er nur holen.
//!
//! ```text
//! boegen/<Konto>/<Bogen>/stand.json    Fassung, weggeworfen, verschlossener Bogen
//! boegen/<Konto>/<Bogen>/<Bild>.hex    ein verschlossenes Bild
//! boegen/<Konto>/regeln/stand.json     die Regeln für diesen Spieler
//! ```
//!
//! Für Spieler mit Sitzung: `GET /spieler/boegen`, `GET` und `POST
//! /spieler/boegen/<Bogen>`, `GET` und `POST /spieler/boegen/<Bogen>/<Bild>`.
//! Für die Spielleitung: `GET /admin/boegen` und dasselbe unter
//! `/admin/boegen/<Konto>/…`.

use crate::cloud::ist_kontoname;
use crate::server::{Anfrage, Antwort, Lage, jetzt};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "boegen";
/// Unter diesem Namen liegen die Regeln. Kein Bogen heißt so.
pub const REGELN: &str = "regeln";
const STAND: &str = "stand.json";
/// So groß darf ein verschlossener Bogen, ein Bild oder der Regelsatz sein.
const HOECHSTENS: u64 = 6 * 1024 * 1024;
/// So viele Bögen darf ein Konto haben, weggeworfene eingeschlossen.
const BOEGEN_JE_KONTO: usize = 300;
/// So viele Bilder darf ein Bogen haben.
const BILDER_JE_BOGEN: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stand {
    /// Zählt mit jedem Schreiben hoch.
    #[serde(default)]
    pub fassung: u64,
    #[serde(default)]
    pub geaendert: u64,
    /// Weggeworfen. Dann liegt hier kein Inhalt mehr.
    #[serde(default)]
    pub weg: bool,
    /// Ob die Spielleitung zuletzt geschrieben hat, nicht der Spieler.
    #[serde(default)]
    pub spielleitung: bool,
    /// Verschlossen, als Hex. Der Dienst kann es nicht lesen.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub daten: String,
}

/// Eine Zeile der Liste, ohne Inhalt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zeile {
    pub fassung: u64,
    pub weg: bool,
    pub spielleitung: bool,
}

#[derive(Deserialize)]
struct Schreiben {
    basis: u64,
    #[serde(default)]
    weg: bool,
    #[serde(default)]
    daten: String,
}

#[derive(Serialize, Deserialize)]
struct Bild {
    daten: String,
}

/// Kennungen und Bildnamen: nur, was nie aus dem Ordner führt.
pub(crate) fn ist_name(n: &str) -> bool {
    (1..=80).contains(&n.len())
        && !n.starts_with('-')
        && n.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase() || b == b'-')
}

pub(crate) fn ist_hex(d: &str) -> bool {
    !d.is_empty() && d.len().is_multiple_of(2) && d.bytes().all(|b| b.is_ascii_hexdigit())
}

fn sperre(lage: &Lage) -> std::sync::MutexGuard<'_, ()> {
    lage.boegen.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn lies<T: serde::de::DeserializeOwned>(pfad: &Path) -> Result<Option<T>, Antwort> {
    match std::fs::read(pfad) {
        Ok(b) => serde_json::from_slice(&b)
            .map(Some)
            .map_err(|_| Antwort::fehler(500, "Der Bogen ist auf dem Server unlesbar.")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(Antwort::fehler(500, "Der Bogen ließ sich nicht lesen.")),
    }
}

pub(crate) fn schreibe(pfad: &Path, wert: &impl Serialize) -> Result<(), Antwort> {
    let b = serde_json::to_vec(wert).unwrap_or_default();
    crate::spielerarchiv::schreibe_atomar(pfad, &b)
        .map_err(|f| Antwort::fehler(500, &format!("Der Bogen ließ sich nicht speichern: {f}")))
}

fn unterordner(ordner: &Path) -> Vec<String> {
    std::fs::read_dir(ordner)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Alle Bögen eines Kontos und seine Regeln, ohne Inhalt.
fn liste(konto: &Path) -> Result<BTreeMap<String, Zeile>, Antwort> {
    let mut aus = BTreeMap::new();
    for name in unterordner(konto).into_iter().filter(|n| ist_name(n)) {
        if let Some(s) = lies::<Stand>(&konto.join(&name).join(STAND))? {
            aus.insert(name, Zeile { fassung: s.fassung, weg: s.weg, spielleitung: s.spielleitung });
        }
    }
    Ok(aus)
}

pub(crate) async fn json<T: serde::de::DeserializeOwned>(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Result<T, Antwort> {
    let b = crate::spielerarchiv::koerper(anfrage, leser, HOECHSTENS).await?;
    serde_json::from_slice(&b).map_err(|_| Antwort::fehler(400, "Die Anfrage ist unlesbar."))
}

fn schreibe_bogen(konto: &Path, name: &str, s: Schreiben, spielleitung: bool) -> Result<Antwort, Antwort> {
    if !s.weg && !ist_hex(&s.daten) {
        return Err(Antwort::fehler(400, "Der Bogen ist nicht verschlossen."));
    }
    let ordner = konto.join(name);
    let da: Option<Stand> = lies(&ordner.join(STAND))?;
    if da.is_none() && unterordner(konto).len() >= BOEGEN_JE_KONTO {
        return Err(Antwort::fehler(413, "Dieses Konto hat zu viele Bögen."));
    }
    let da = da.unwrap_or_default();
    if s.basis != da.fassung {
        return Err(Antwort::json(
            409,
            &serde_json::json!({
                "fehler": "Der Bogen wurde inzwischen geändert. Die App führt erst zusammen.",
                "art": "konflikt",
                "fassung": da.fassung,
            }),
        ));
    }
    let neu = Stand {
        fassung: da.fassung + 1,
        geaendert: jetzt(),
        weg: s.weg,
        spielleitung,
        daten: if s.weg { String::new() } else { s.daten },
    };
    schreibe(&ordner.join(STAND), &neu)?;
    if neu.weg {
        for e in std::fs::read_dir(&ordner).into_iter().flatten().flatten() {
            if e.file_name() != STAND {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Ok(Antwort::json(200, &serde_json::json!({ "fassung": neu.fassung })))
}

fn schreibe_bild(konto: &Path, name: &str, bild: &str, b: &Bild) -> Result<Antwort, Antwort> {
    if !ist_hex(&b.daten) {
        return Err(Antwort::fehler(400, "Das Bild ist nicht verschlossen."));
    }
    let ordner = konto.join(name);
    // Bilder gibt es nur zu einem Bogen, der hier liegt.
    if lies::<Stand>(&ordner.join(STAND))?.is_none_or(|s| s.weg) {
        return Err(Antwort::fehler(404, "Gibt es nicht."));
    }
    let pfad = ordner.join(format!("{bild}.hex"));
    let zahl = std::fs::read_dir(&ordner).into_iter().flatten().count();
    if !pfad.exists() && zahl > BILDER_JE_BOGEN {
        return Err(Antwort::fehler(413, "Dieser Bogen hat zu viele Bilder."));
    }
    schreibe(&pfad, b)?;
    Ok(Antwort::json(200, &serde_json::json!({ "gespeichert": true })))
}

/// Unter diesem Namen nennt die Spielleitung, welche Bilder noch gebraucht
/// werden (0.6.10). Kein Bild heißt so.
pub const BEHALTEN: &str = "behalten";

#[derive(Deserialize)]
struct Behalten {
    /// Die Fassung, zu der die Liste gehört.
    fassung: u64,
    bilder: std::collections::BTreeSet<String>,
}

/// Räumt Bilder und Dateiteile weg, die in der jetzigen Fassung nicht mehr
/// vorkommen. Gehört die Liste zu einer anderen Fassung, bleibt alles liegen.
fn behalte(konto: &Path, name: &str, b: &Behalten) -> Result<Antwort, Antwort> {
    let ordner = konto.join(name);
    let da: Stand = lies(&ordner.join(STAND))?.ok_or_else(|| Antwort::fehler(404, "Gibt es nicht."))?;
    if da.fassung != b.fassung {
        return Err(Antwort::json(409, &serde_json::json!({ "fehler": "Inzwischen gibt es eine neuere Fassung.", "art": "konflikt", "fassung": da.fassung })));
    }
    let mut weg = 0;
    for e in std::fs::read_dir(&ordner).into_iter().flatten().flatten() {
        let datei = e.file_name().to_string_lossy().into_owned();
        if datei.strip_suffix(".hex").is_some_and(|n| !b.bilder.contains(n)) && std::fs::remove_file(e.path()).is_ok() {
            weg += 1;
        }
    }
    Ok(Antwort::json(200, &serde_json::json!({ "entfernt": weg })))
}

/// Alles unterhalb eines Kontos. `rest` beginnt nach dem Konto, ohne `/`.
async fn im_konto(
    lage: &Lage,
    konto: &str,
    rest: &str,
    spielleitung: bool,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Result<Antwort, Antwort> {
    let gibt_es_nicht = || Antwort::fehler(404, "Gibt es nicht.");
    if !ist_kontoname(konto) {
        return Err(gibt_es_nicht());
    }
    let ordner: PathBuf = lage.einstellungen.daten.join(ORDNER).join(konto);
    let teile: Vec<&str> = rest.split('/').filter(|t| !t.is_empty()).collect();
    if teile.iter().any(|t| !ist_name(t)) {
        return Err(gibt_es_nicht());
    }
    let schreiben = anfrage.methode == "POST";
    if schreiben && !spielleitung && teile.first() == Some(&REGELN) {
        return Err(Antwort::fehler(403, "Die Regeln ändert nur die Spielleitung."));
    }
    match (anfrage.methode.as_str(), teile.as_slice()) {
        ("GET", []) => {
            let _s = sperre(lage);
            Ok(Antwort::json(200, &serde_json::json!({ "boegen": liste(&ordner)? })))
        }
        ("GET", [name]) => {
            let _s = sperre(lage);
            let s: Stand = lies(&ordner.join(name).join(STAND))?.ok_or_else(gibt_es_nicht)?;
            Ok(Antwort::json(200, &s))
        }
        ("POST", [name]) => {
            let s: Schreiben = json(anfrage, leser).await?;
            let _s = sperre(lage);
            schreibe_bogen(&ordner, name, s, spielleitung)
        }
        ("GET", [name, bild]) => {
            let _s = sperre(lage);
            let b: Bild = lies(&ordner.join(name).join(format!("{bild}.hex")))?.ok_or_else(gibt_es_nicht)?;
            Ok(Antwort::json(200, &b))
        }
        ("POST", [name, BEHALTEN]) if spielleitung => {
            let b: Behalten = json(anfrage, leser).await?;
            let _s = sperre(lage);
            behalte(&ordner, name, &b)
        }
        ("POST", [name, bild]) => {
            let b: Bild = json(anfrage, leser).await?;
            let _s = sperre(lage);
            schreibe_bild(&ordner, name, bild, &b)
        }
        _ => Err(gibt_es_nicht()),
    }
}

/// Die Wege eines angemeldeten Spielers. `konto` steht durch die Sitzung fest.
pub(crate) async fn spieler(
    lage: &Lage,
    konto: &str,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    let rest = anfrage.pfad.strip_prefix("/spieler/boegen").unwrap_or("/?");
    match im_konto(lage, konto, rest, false, anfrage, leser).await {
        Ok(a) | Err(a) => a,
    }
}

/// Die Wege der Spielleitung.
pub(crate) async fn admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    let rest = anfrage.pfad.strip_prefix("/admin/boegen").unwrap_or("/?").trim_start_matches('/');
    let ergebnis = if rest.is_empty() && anfrage.methode == "GET" {
        let _s = sperre(lage);
        let alle = lage.einstellungen.daten.join(ORDNER);
        unterordner(&alle)
            .into_iter()
            .filter(|k| ist_kontoname(k))
            .map(|k| liste(&alle.join(&k)).map(|l| (k, l)))
            .collect::<Result<BTreeMap<_, _>, _>>()
            .map(|k| Antwort::json(200, &serde_json::json!({ "konten": k })))
    } else {
        let (konto, rest) = rest.split_once('/').unwrap_or((rest, ""));
        im_konto(lage, konto, rest, true, anfrage, leser).await
    };
    match ergebnis {
        Ok(a) | Err(a) => a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_namen_die_im_ordner_bleiben() {
        for gut in ["bogen00000001", "regeln", "bild-abc123"] {
            assert!(ist_name(gut), "{gut}");
        }
        for schlecht in ["", "..", ".", "-x", "a/b", "a\\b", "A", "a.b", "a b", "stand.json", &"a".repeat(81)] {
            assert!(!ist_name(schlecht), "{schlecht}");
        }
        assert!(ist_hex("00ff") && !ist_hex("") && !ist_hex("0") && !ist_hex("{\"name\":1}"));
    }
}
