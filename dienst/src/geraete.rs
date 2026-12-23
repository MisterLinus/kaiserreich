//! Der Abgleich zwischen den Geräten der Spielleitung (Schritt 12f).
//!
//! Das ganze Wiki der Spielleitung, auch Geheimes, liegt in Teilen im selben
//! Speicher wie das Spielerarchiv (`spielerarchiv/teile`), jeder Teil auf
//! ihrem PC mit einem eigenen Schlüssel verschlossen. Welche Datei aus
//! welchem Teil kommt, steht im Bund der Geräte, verschlossen mit dem
//! Hauptschlüssel der Spielleitung. Offen steht hier nur, welche Teile er
//! braucht, damit das Aufräumen sie nicht entfernt, und eine Fassung, die
//! mit jedem Schreiben hochzählt.
//!
//! Für ein neues Gerät liegt daneben der Kasten: das, womit sich dort der
//! Hauptschlüssel öffnen lässt (die Schutzdatei, deren Fächer nur Passwort
//! oder Notfall-Code aufschließen) und der verschlossene Zugang zum Dienst.
//! Heraus gibt der Dienst ihn nur gegen einen Prüfwert, der aus dem Passwort
//! oder einem Notfall-Code entsteht; hier liegt davon nur der Fingerabdruck.
//! Fehlversuche bremsen wie bei den Spielern.
//!
//! ```text
//! geraete/stand.json   Fassung und gebrauchte Teile
//! geraete/bund.txt     der verschlossene Bund (Hex)
//! geraete/kasten.json  Salz, Fingerabdrücke der Prüfwerte, Inhalt
//! ```
//!
//! Für alle: `GET /geraete/salz`, `POST /geraete/kasten`. Für die
//! Spielleitung: `GET /admin/geraete/stand`, `GET` und `PUT /admin/geraete/bund`,
//! `PUT /admin/geraete/kasten`.

use crate::server::{Anfrage, Antwort, Lage, jetzt};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "geraete";
const STAND: &str = "stand.json";
const BUND: &str = "bund.txt";
const KASTEN: &str = "kasten.json";
const BUND_HOECHSTENS: u64 = 128 * 1024 * 1024;
const KASTEN_HOECHSTENS: u64 = 1024 * 1024;
const BREMSE: &str = "geraete:kasten";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stand {
    #[serde(default)]
    pub version: u64,
    #[serde(default)]
    pub teile: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geaendert: Option<u64>,
    /// Kennung des Zurückspielens, aus dem dieser Stand kam (siehe `cloud.rs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stamm: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Kasten {
    salz: String,
    /// SHA-256 der Prüfwerte, Hex.
    pruefwerte: Vec<String>,
    inhalt: String,
}

fn ordner(daten: &Path) -> PathBuf {
    daten.join(ORDNER)
}

/// Fassung und Teile des Bundes der Geräte; leer, solange es keinen gibt.
pub fn lies_stand(daten: &Path) -> Stand {
    std::fs::read(ordner(daten).join(STAND))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Kennzeichnet den Bund einer ausgepackten Rück-Sicherung (`neu`), bevor sie
/// die bisherigen Daten (`alt`) ablöst: Was ihm fehlt, hat kein Gerät gelöscht.
pub fn nach_ruecksicherung(alt: &Path, neu: &Path, stamm: &str) -> std::io::Result<()> {
    if !ordner(neu).join(STAND).is_file() {
        return Ok(());
    }
    let mut s = lies_stand(neu);
    s.version = s.version.max(lies_stand(alt).version) + 1;
    s.stamm = Some(stamm.into());
    let b = serde_json::to_vec(&s).map_err(std::io::Error::other)?;
    crate::spielerarchiv::schreibe_atomar(&ordner(neu).join(STAND), &b)
}

/// Die Teile, die der Bund der Geräte braucht.
pub fn teile(daten: &Path) -> BTreeSet<String> {
    lies_stand(daten).teile
}

fn lies_kasten(daten: &Path) -> Option<Kasten> {
    std::fs::read(ordner(daten).join(KASTEN))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn fingerabdruck(pruefwert: &str) -> String {
    hex(&Sha256::digest(pruefwert.trim().as_bytes()))
}

fn sperre(lage: &Lage) -> std::sync::MutexGuard<'_, ()> {
    lage.geraete.lock().unwrap_or_else(|e| e.into_inner())
}

async fn json<T: serde::de::DeserializeOwned>(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
    hoechstens: u64,
) -> Result<T, Antwort> {
    let b = crate::spielerarchiv::koerper(anfrage, leser, hoechstens).await?;
    serde_json::from_slice(&b).map_err(|f| Antwort::fehler(400, &format!("Unlesbar: {f}")))
}

fn fehler500(f: impl std::fmt::Display) -> Antwort {
    Antwort::fehler(500, &f.to_string())
}

#[derive(Deserialize)]
struct Hochladen {
    basis: u64,
    teile: BTreeSet<String>,
    bund: String,
}

/// Bis zu zwei Prüfwerte: Die App weiß nicht, ob ein Passwort oder ein
/// Notfall-Code eingegeben wurde, und schickt beide Lesarten.
#[derive(Deserialize)]
struct AnfrageKasten {
    pruefwerte: Vec<String>,
}

/// Die Wege ohne Anmeldung: das Salz und der Kasten für ein neues Gerät.
pub(crate) async fn offen(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Antwort {
    let daten = &lage.einstellungen.daten;
    match (anfrage.methode.as_str(), anfrage.pfad.as_str()) {
        ("GET", "/geraete/salz") => match lies_kasten(daten) {
            Some(k) => Antwort::json(200, &serde_json::json!({ "salz": k.salz })),
            None => Antwort::fehler(404, "Auf diesem Server ist noch kein Gerät eingerichtet."),
        },
        ("POST", "/geraete/kasten") => {
            let a: AnfrageKasten = match json(anfrage, leser, 4096).await {
                Ok(a) => a,
                Err(f) => return f,
            };
            let t = jetzt();
            let schluessel = vec![BREMSE.to_string()];
            if lage
                .bremse
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .pruefe(&schluessel, t)
                .is_err()
            {
                return Antwort::fehler(429, "Zu viele Fehlversuche. Bitte warte etwas.");
            }
            let passt = |k: &Kasten| {
                a.pruefwerte.len() <= 2
                    && a.pruefwerte
                        .iter()
                        .any(|p| p.len() >= 16 && k.pruefwerte.contains(&fingerabdruck(p)))
            };
            match lies_kasten(daten) {
                Some(k) if passt(&k) => {
                    lage.bremse
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .loese(&schluessel);
                    Antwort::json(200, &serde_json::json!({ "inhalt": k.inhalt }))
                }
                _ => {
                    lage.bremse
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .zaehle(&schluessel, t);
                    Antwort::fehler(401, "Passwort oder Notfall-Code stimmen nicht.")
                }
            }
        }
        _ => Antwort::fehler(404, "Gibt es nicht."),
    }
}

/// Die Wege der Spielleitung.
pub(crate) async fn admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Antwort {
    match weg_admin(lage, anfrage, leser).await {
        Ok(a) | Err(a) => a,
    }
}

async fn weg_admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Result<Antwort, Antwort> {
    let daten = lage.einstellungen.daten.clone();
    let o = ordner(&daten);
    match (anfrage.methode.as_str(), anfrage.pfad.as_str()) {
        ("GET", "/admin/geraete/stand") => {
            let s = lies_stand(&daten);
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "version": s.version, "teile": s.teile.len(), "geaendert": s.geaendert, "stamm": s.stamm, "kasten": lies_kasten(&daten).is_some() }),
            ))
        }
        ("GET", "/admin/geraete/bund") => {
            let _s = sperre(lage);
            let s = lies_stand(&daten);
            anfrage.pruefe_stamm(s.stamm.as_deref())?;
            let bund = std::fs::read_to_string(o.join(BUND)).ok();
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "version": s.version, "bund": bund, "stamm": s.stamm }),
            ))
        }
        ("PUT", "/admin/geraete/bund") => {
            let h: Hochladen = json(anfrage, leser, BUND_HOECHSTENS).await?;
            if h.teile
                .iter()
                .any(|t| !crate::spielerarchiv::ist_teilname(t))
                || h.bund.is_empty()
                || !h.bund.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err(Antwort::fehler(400, "Der Bund ist ungültig."));
            }
            let teilordner = daten
                .join(crate::spielerarchiv::ORDNER)
                .join(crate::spielerarchiv::TEILE);
            let fehlende: Vec<&String> = h
                .teile
                .iter()
                .filter(|t| !teilordner.join(t).is_file())
                .collect();
            if !fehlende.is_empty() {
                return Err(Antwort::json(
                    409,
                    &serde_json::json!({ "art": "fehlende", "fehlende": fehlende }),
                ));
            }
            let _s = sperre(lage);
            let alt = lies_stand(&daten);
            anfrage.pruefe_stamm(alt.stamm.as_deref())?;
            if h.basis != alt.version {
                return Err(Antwort::json(
                    409,
                    &serde_json::json!({ "art": "konflikt", "version": alt.version }),
                ));
            }
            let neu = Stand {
                version: alt.version + 1,
                teile: h.teile,
                geaendert: Some(jetzt()),
                stamm: alt.stamm,
            };
            crate::spielerarchiv::schreibe_atomar(&o.join(BUND), h.bund.as_bytes())
                .map_err(fehler500)?;
            crate::spielerarchiv::schreibe_atomar(
                &o.join(STAND),
                &serde_json::to_vec(&neu).map_err(fehler500)?,
            )
            .map_err(fehler500)?;
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "version": neu.version }),
            ))
        }
        ("PUT", "/admin/geraete/kasten") => {
            let k: Kasten = json(anfrage, leser, KASTEN_HOECHSTENS).await?;
            if k.salz.is_empty()
                || k.inhalt.is_empty()
                || k.pruefwerte.is_empty()
                || k.pruefwerte.iter().any(|p| p.len() < 16)
            {
                return Err(Antwort::fehler(400, "Der Kasten ist unvollständig."));
            }
            // Nur Fingerabdrücke der Prüfwerte bleiben hier.
            let k = Kasten {
                pruefwerte: k.pruefwerte.iter().map(|p| fingerabdruck(p)).collect(),
                ..k
            };
            let _s = sperre(lage);
            crate::spielerarchiv::schreibe_atomar(
                &o.join(KASTEN),
                &serde_json::to_vec(&k).map_err(fehler500)?,
            )
            .map_err(fehler500)?;
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "gespeichert": true }),
            ))
        }
        _ => Err(Antwort::fehler(404, "Gibt es nicht.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vom_pruefwert_bleibt_nur_der_fingerabdruck() {
        let f = fingerabdruck("abc");
        assert_eq!(f.len(), 64);
        assert_ne!(f, "abc");
        assert_eq!(f, fingerabdruck(" abc "));
    }

    #[test]
    fn ohne_bund_ist_der_stand_leer() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(lies_stand(tmp.path()), Stand::default());
        assert!(teile(tmp.path()).is_empty());
    }
}
