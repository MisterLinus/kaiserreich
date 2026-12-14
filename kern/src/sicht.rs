//! Geheimnisstufen: wer was sehen darf.
//!
//! Jeder Artikel, jeder Absatz und jede einzelne Angabe kann eine [`Sicht`]
//! tragen. Der Kern liefert einem [`Betrachter`] nur, was dessen Rolle sehen
//! darf. Geheimes wird also gar nicht erst herausgegeben.

use serde::{Deserialize, Serialize};

use crate::kennung::Kennung;

/// In der Datei: `alle`, `spielleiter` oder `{ spieler: [...], gruppen: [...] }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SichtRoh", into = "SichtRoh")]
pub enum Sicht {
    /// Öffentlich, auch für Zuschauer.
    Alle,
    /// Nur die Spielleitung.
    Spielleiter,
    /// Die Spielleitung und ausgewählte Spieler oder Gruppen.
    Auswahl { spieler: Vec<Kennung>, gruppen: Vec<Kennung> },
}

/// Fehlt die Angabe, gilt die sichere Seite.
impl Default for Sicht {
    fn default() -> Self {
        Sicht::Spielleiter
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Stufe {
    Alle,
    Spielleiter,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum SichtRoh {
    Stufe(Stufe),
    Auswahl {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        spieler: Vec<Kennung>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        gruppen: Vec<Kennung>,
    },
}

impl From<SichtRoh> for Sicht {
    fn from(roh: SichtRoh) -> Self {
        match roh {
            SichtRoh::Stufe(Stufe::Alle) => Sicht::Alle,
            SichtRoh::Stufe(Stufe::Spielleiter) => Sicht::Spielleiter,
            SichtRoh::Auswahl { spieler, gruppen } => Sicht::Auswahl { spieler, gruppen },
        }
    }
}

impl From<Sicht> for SichtRoh {
    fn from(sicht: Sicht) -> Self {
        match sicht {
            Sicht::Alle => SichtRoh::Stufe(Stufe::Alle),
            Sicht::Spielleiter => SichtRoh::Stufe(Stufe::Spielleiter),
            Sicht::Auswahl { spieler, gruppen } => SichtRoh::Auswahl { spieler, gruppen },
        }
    }
}

/// Wer gerade fragt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Betrachter {
    Spielleiter,
    Spieler { konto: Kennung, gruppen: Vec<Kennung> },
    Zuschauer,
}

impl Betrachter {
    pub fn ist_spielleiter(&self) -> bool {
        matches!(self, Betrachter::Spielleiter)
    }

    pub fn darf_sehen(&self, sicht: &Sicht) -> bool {
        match (self, sicht) {
            (Betrachter::Spielleiter, _) | (_, Sicht::Alle) => true,
            (Betrachter::Spieler { konto, gruppen: meine }, Sicht::Auswahl { spieler, gruppen }) => {
                spieler.contains(konto) || gruppen.iter().any(|g| meine.contains(g))
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(s: &str) -> Kennung {
        Kennung::parse(s).unwrap()
    }

    #[test]
    fn wer_darf_was() {
        let anna = Betrachter::Spieler { konto: k("annaanna"), gruppen: vec![k("heldenrunde")] };
        let ben = Betrachter::Spieler { konto: k("benbenben"), gruppen: vec![] };
        let nur_anna = Sicht::Auswahl { spieler: vec![k("annaanna")], gruppen: vec![] };
        let runde = Sicht::Auswahl { spieler: vec![], gruppen: vec![k("heldenrunde")] };

        for sicht in [Sicht::Alle, Sicht::Spielleiter, nur_anna.clone(), runde.clone()] {
            assert!(Betrachter::Spielleiter.darf_sehen(&sicht));
        }
        assert!(anna.darf_sehen(&Sicht::Alle) && Betrachter::Zuschauer.darf_sehen(&Sicht::Alle));
        assert!(!anna.darf_sehen(&Sicht::Spielleiter) && !Betrachter::Zuschauer.darf_sehen(&Sicht::Spielleiter));
        assert!(anna.darf_sehen(&nur_anna) && anna.darf_sehen(&runde));
        assert!(!ben.darf_sehen(&nur_anna) && !ben.darf_sehen(&runde));
        assert!(!Betrachter::Zuschauer.darf_sehen(&runde));
    }

    #[test]
    fn schreibweise_in_dateien() {
        assert_eq!(serde_json::to_string(&Sicht::Alle).unwrap(), "\"alle\"");
        assert_eq!(serde_json::from_str::<Sicht>("\"spielleiter\"").unwrap(), Sicht::Spielleiter);
        let auswahl: Sicht = serde_json::from_str(r#"{"spieler": ["annaanna"]}"#).unwrap();
        assert_eq!(auswahl, Sicht::Auswahl { spieler: vec![k("annaanna")], gruppen: vec![] });
        assert_eq!(serde_json::to_string(&auswahl).unwrap(), r#"{"spieler":["annaanna"]}"#);
        assert!(serde_json::from_str::<Sicht>("\"jeder\"").is_err());
    }

    #[test]
    fn ohne_angabe_bleibt_es_geheim() {
        assert_eq!(Sicht::default(), Sicht::Spielleiter);
    }
}
