//! Spielerkonten über den Server (Schritt 12b): was die App rechnet, bevor
//! sie mit dem Dienst spricht. Der Dienst bekommt nie ein Passwort und nie
//! einen Code, nur daraus abgeleitete Werte:
//!
//! - Der **Prüfwert** entsteht mit Argon2 aus Passwort und einem Salz des
//!   Kontos. Der Dienst speichert davon nur den SHA-256-Fingerabdruck.
//! - Ein **Beweis** ist der SHA-256 eines Codes (Einladung, Rückhol-Code,
//!   Reset-Mail) mit seinem Zweck. Auch davon speichert der Dienst nur den
//!   Fingerabdruck.
//!
//! Die Akte des Kontos (die verschlossenen Fächer) schreibt die App wie
//! bisher; der Dienst bewahrt sie nur auf.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::fehler::Ergebnis;
use crate::krypto::{self, Kosten};
use crate::schutz;

/// So teuer ist der Prüfwert: wie das Passwort-Fach selbst.
pub const PRUEFKOSTEN: Kosten = Kosten::STARK;

fn sha(text: &str) -> String {
    schutz::hex(&Sha256::digest(text.as_bytes()))
}

fn beweis(zweck: &str, code: &str) -> String {
    sha(&format!("kaiserreich/{zweck}\0{}", schutz::saeubere(code)))
}

pub fn einladungsbeweis(code: &str) -> String {
    beweis("einladung", code)
}

pub fn rueckholbeweis(code: &str) -> String {
    beweis("rueckhol", code)
}

pub fn resetbeweis(code: &str) -> String {
    beweis("reset", code)
}

/// Der Fingerabdruck, den der Dienst von einem Beweis speichert.
pub fn abdruck(wert: &str) -> String {
    sha(wert.trim())
}

/// Der Prüfwert eines Passworts zu einem Salz des Dienstes.
pub fn pruefwert(passwort: &str, salz: &str, kosten: Kosten) -> Ergebnis<String> {
    let salz = schutz::aus_hex(salz)
        .filter(|s| s.len() >= 16)
        .ok_or_else(|| crate::Fehler::Dienst {
            grund: "Das Salz des Servers ist unlesbar.".into(),
        })?;
    Ok(schutz::hex(
        krypto::leite_ab(passwort.as_bytes(), &salz, kosten)?.bytes(),
    ))
}

/// Ob eine Eingabe ein Code der Authenticator-App ist (sonst ein Rückhol-Code).
pub fn ist_totp(eingabe: &str) -> bool {
    schutz::ist_totp(&schutz::saeubere(eingabe))
}

/// Liest einen Einladungscode, auch aus dem ganzen Link. Liefert die
/// Adresse des Servers, falls der Link eine nennt, und den Code.
pub fn lies_einladung(eingabe: &str) -> (Option<String>, String) {
    let eingabe = eingabe.trim();
    match eingabe.split_once('#') {
        Some((vorn, code)) => {
            let adresse = vorn
                .strip_suffix("/einladung")
                .or_else(|| vorn.strip_suffix("/einladung/"))
                .filter(|a| a.starts_with("https://"))
                .map(|a| a.trim_end_matches('/').to_string());
            (adresse, schutz::saeubere(code))
        }
        None => (None, schutz::saeubere(eingabe)),
    }
}

/// Eine Einladung, wie sie zum Dienst geht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Einladungsdaten {
    /// Fingerabdruck des Beweises.
    pub beweis: String,
    pub ablauf: u64,
    /// Die Akte, deren Fach der Einladungscode öffnet.
    pub akte: String,
}

/// Ein Konto, wie es die App der Spielleitung zum Dienst schickt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Abgleichskonto {
    pub kennung: String,
    pub name: String,
    pub anzeigename: String,
    pub gruppen: Vec<String>,
    pub gesperrt: bool,
    pub geloescht: bool,
    pub generation: u32,
    pub einladung: Option<Einladungsdaten>,
    pub resetfach: Option<String>,
}

/// Fach und Geheimnis für „Passwort vergessen“ per Mail. Wer beides hat,
/// öffnet den Kontoschlüssel; der Dienst hat beides (E-110).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Resetfach {
    pub geheimnis: String,
    pub tresor: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beweise_haengen_am_zweck_und_nicht_an_der_schreibweise() {
        assert_eq!(einladungsbeweis("abcd-efgh"), einladungsbeweis("ABCDEFGH"));
        assert_ne!(einladungsbeweis("ABCDEFGH"), rueckholbeweis("ABCDEFGH"));
        assert_ne!(rueckholbeweis("ABCDEFGH"), resetbeweis("ABCDEFGH"));
        assert_eq!(einladungsbeweis("X").len(), 64);
    }

    #[test]
    fn der_pruefwert_haengt_an_passwort_und_salz() {
        let salz = "00112233445566778899aabbccddeeff";
        let a = pruefwert("Mein Passwort 1", salz, Kosten::PROBE).unwrap();
        assert_eq!(
            a,
            pruefwert("Mein Passwort 1", salz, Kosten::PROBE).unwrap()
        );
        assert_ne!(
            a,
            pruefwert("Mein Passwort 2", salz, Kosten::PROBE).unwrap()
        );
        assert_ne!(
            a,
            pruefwert(
                "Mein Passwort 1",
                "ffeeddccbbaa99887766554433221100",
                Kosten::PROBE
            )
            .unwrap()
        );
        assert!(!a.contains("Passwort"));
        assert!(pruefwert("x", "zz", Kosten::PROBE).is_err());
    }

    #[test]
    fn der_code_kommt_auch_aus_dem_ganzen_link() {
        assert_eq!(
            lies_einladung("https://kaiserreich-pen-and-paper.com/einladung#ABCD-EFGH-JKLM-NPQR"),
            (
                Some("https://kaiserreich-pen-and-paper.com".into()),
                "ABCDEFGHJKLMNPQR".into()
            )
        );
        assert_eq!(lies_einladung(" abcd efgh "), (None, "ABCDEFGH".into()));
        assert_eq!(
            lies_einladung("http://fremd/einladung#AB").0,
            None,
            "nur https"
        );
    }
}
