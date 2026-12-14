//! Feste Kennungen (IDs).
//!
//! GRUNDPFEILER: An diesen Kennungen hängen alle Verlinkungen. Ihre Form darf
//! sich nie mehr ändern.
//!
//! * [`Kennung`] benennt Artikel, Arbeitsbereiche, Konten und Gruppen. Sie ist
//!   unabhängig von Titel und Dateiname, ein Artikel darf also umbenannt und
//!   verschoben werden, ohne dass ein Link bricht. Erlaubt sind 8 bis 26
//!   Zeichen aus Ziffern und Kleinbuchstaben. Neue Kennungen sind 13 zufällige
//!   Zeichen (65 Bit). Sie entstehen ohne Zähler, damit Stick, Heim-PC und
//!   Spieler unabhängig voneinander Artikel anlegen können.
//! * [`AbsatzId`] benennt einen Absatz innerhalb eines Artikels (4 bis 12
//!   Zeichen, neu: 6 zufällige Zeichen). An ihr hängen Geheimnisstufe und
//!   Zeitangaben des Absatzes.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::fehler::Fehler;

/// Alphabet ohne die leicht verwechselbaren Buchstaben i, l, o und u.
const ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

fn zufallsfolge(laenge: usize) -> String {
    let mut bytes = vec![0u8; laenge];
    getrandom::fill(&mut bytes).expect("Das Betriebssystem liefert keine Zufallszahlen");
    bytes.iter().map(|b| ALPHABET[(b & 31) as usize] as char).collect()
}

fn gueltig(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len())
        && s.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
}

macro_rules! kennungstyp {
    ($(#[$doc:meta])* $name:ident, $min:expr, $max:expr, $neu:expr, $was:expr) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            /// Erzeugt eine neue, zufällige Kennung.
            pub fn neu() -> Self {
                Self(zufallsfolge($neu))
            }

            pub fn parse(s: &str) -> Result<Self, Fehler> {
                if gueltig(s, $min, $max) {
                    Ok(Self(s.to_string()))
                } else {
                    Err(Fehler::UngueltigeKennung { was: $was, wert: s.to_string() })
                }
            }

            pub fn als_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = Fehler;
            fn try_from(s: String) -> Result<Self, Fehler> {
                Self::parse(&s)
            }
        }

        impl From<$name> for String {
            fn from(k: $name) -> String {
                k.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

kennungstyp!(
    /// Feste Kennung eines Artikels, Arbeitsbereichs, Kontos oder einer Gruppe.
    Kennung, 8, 26, 13, "Kennung"
);

kennungstyp!(
    /// Feste Kennung eines Absatzes innerhalb eines Artikels.
    AbsatzId, 4, 12, 6, "Absatz-Kennung"
);

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn neue_kennungen_sind_gueltig_und_verschieden() {
        let viele: HashSet<_> = (0..2000).map(|_| Kennung::neu()).collect();
        assert_eq!(viele.len(), 2000);
        for k in &viele {
            assert_eq!(k.als_str().len(), 13);
            assert_eq!(&Kennung::parse(k.als_str()).unwrap(), k);
        }
        assert_eq!(AbsatzId::neu().als_str().len(), 6);
    }

    #[test]
    fn kanka_nummern_passen_in_die_form() {
        assert!(Kennung::parse("kanka7038164").is_ok());
    }

    #[test]
    fn ungueltiges_wird_abgelehnt() {
        for falsch in ["", "kurz", "Grossbuchstabe1", "mit leerzeichen", "ümlaut123", "a-b-c-d-e", &"x".repeat(27)] {
            assert!(Kennung::parse(falsch).is_err(), "{falsch}");
        }
        assert!(AbsatzId::parse("abc").is_err());
        assert!(AbsatzId::parse("abc1").is_ok());
    }

    #[test]
    fn beim_einlesen_wird_geprueft() {
        assert!(serde_json::from_str::<Kennung>("\"abcdefgh\"").is_ok());
        assert!(serde_json::from_str::<Kennung>("\"ABC\"").is_err());
    }
}
