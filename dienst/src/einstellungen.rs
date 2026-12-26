//! Die Einstellungsdatei des Dienstes, auf dem Server
//! `/etc/kaiserreich/dienst.toml`:
//!
//! ```toml
//! adresse = "127.0.0.1:8470"            # nur die eigene Maschine
//! daten = "/var/lib/kaiserreich/daten"  # was gesichert wird
//! zustand = "/var/lib/kaiserreich/zustand.toml"
//! admin = "…"                           # SHA-256 des Admin-Schlüssels, hex
//! ```

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use subtle::ConstantTimeEq;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Einstellungen {
    pub adresse: String,
    pub daten: PathBuf,
    pub zustand: PathBuf,
    /// Fingerabdruck des Admin-Schlüssels. Leer: keine Admin-Anfragen.
    #[serde(default)]
    pub admin: String,
    /// Nur für Prüfungen: Mails landen als Dateien in diesem Ordner.
    #[serde(default)]
    pub briefkasten: Option<PathBuf>,
    /// Das Programm, das Mails verschickt (Standard `/usr/bin/msmtp`).
    #[serde(default)]
    pub mailprogramm: Option<String>,
    /// Ab welcher Version die App der Spielleitung hier etwas holen oder
    /// ablegen darf, etwa "0.6.0". Leer: jede.
    #[serde(default)]
    pub ab_version: Option<String>,
}

impl Einstellungen {
    pub fn lies(pfad: &std::path::Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
        toml::from_str(&text).map_err(|e| format!("{}: {e}", pfad.display()))
    }

    /// Stimmt der Schlüssel? Vergleicht in fester Zeit.
    pub fn ist_admin(&self, schluessel: &str) -> bool {
        let Some(erwartet) = aus_hex(self.admin.trim()).filter(|b| b.len() == 32) else {
            return false;
        };
        let ist = Sha256::digest(schluessel.as_bytes());
        !schluessel.is_empty() && bool::from(ist.as_slice().ct_eq(&erwartet))
    }
}

/// Der Fingerabdruck eines Admin-Schlüssels, wie er in `admin` steht.
pub fn fingerabdruck(schluessel: &str) -> String {
    Sha256::digest(schluessel.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn aus_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mit(admin: &str) -> Einstellungen {
        Einstellungen {
            adresse: "127.0.0.1:0".into(),
            daten: "d".into(),
            zustand: "z".into(),
            admin: admin.into(),
            briefkasten: None,
            mailprogramm: None,
            ab_version: None,
        }
    }

    #[test]
    fn nur_der_richtige_schluessel_ist_admin() {
        let e = mit(&fingerabdruck("geheim-123"));
        assert!(e.ist_admin("geheim-123"));
        assert!(!e.ist_admin("geheim-124"));
        assert!(!e.ist_admin(""));
        assert!(
            !mit(&fingerabdruck("")).ist_admin(""),
            "ein leerer Schlüssel öffnet nie etwas"
        );
        assert!(
            !mit("").ist_admin("geheim-123"),
            "ohne Fingerabdruck gibt es keinen Admin"
        );
        assert!(!mit("zz").ist_admin("geheim-123"));
    }
}
