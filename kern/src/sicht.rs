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
    /// Geschrieben wird `spielleiter`; `spielleitung` wird ebenso verstanden.
    #[serde(alias = "spielleitung")]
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

/// Für wen etwas Geheimes außer der Spielleitung freigegeben ist (Schritt 9).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Freigabe {
    pub spieler: Vec<Kennung>,
    pub gruppen: Vec<Kennung>,
}

impl Freigabe {
    pub fn ist_leer(&self) -> bool {
        self.spieler.is_empty() && self.gruppen.is_empty()
    }
}

impl Sicht {
    /// Was beide erlauben: Wer es danach sieht, durfte es vorher in beiden.
    /// Bei verschiedenen Auswahlen bleibt nur, wer in beiden genannt ist;
    /// bleibt niemand, sieht es nur die Spielleitung.
    pub fn engere(&self, andere: &Sicht) -> Sicht {
        match (self, andere) {
            (Sicht::Alle, s) | (s, Sicht::Alle) => s.clone(),
            (Sicht::Spielleiter, _) | (_, Sicht::Spielleiter) => Sicht::Spielleiter,
            (Sicht::Auswahl { spieler: s1, gruppen: g1 }, Sicht::Auswahl { spieler: s2, gruppen: g2 }) => {
                let beide = |a: &[Kennung], b: &[Kennung]| a.iter().filter(|k| b.contains(k)).cloned().collect::<Vec<_>>();
                let (spieler, gruppen) = (beide(s1, s2), beide(g1, g2));
                if spieler.is_empty() && gruppen.is_empty() { Sicht::Spielleiter } else { Sicht::Auswahl { spieler, gruppen } }
            }
        }
    }

    /// Für wen außer der Spielleitung freigegeben ist; `None`, wenn niemand.
    /// Sieht es allein die Spielleitung? Eine Auswahl, in der niemand steht,
    /// zählt dazu.
    pub fn nur_spielleiter(&self) -> bool {
        match self {
            Sicht::Alle => false,
            Sicht::Spielleiter => true,
            Sicht::Auswahl { spieler, gruppen } => spieler.is_empty() && gruppen.is_empty(),
        }
    }

    pub fn freigabe(&self) -> Option<Freigabe> {
        match self {
            Sicht::Auswahl { spieler, gruppen } => Some(Freigabe { spieler: spieler.clone(), gruppen: gruppen.clone() }),
            _ => None,
        }
    }

    /// Die Sicht nach einer Wahl im Editor: `geheim` ist „Nur Spielleitung“,
    /// `freigabe` die Spieler und Gruppen, die es trotzdem sehen. Fehlt die
    /// Freigabe (ältere Oberfläche), bleibt eine bisherige Auswahl stehen.
    /// `None` heißt „für alle“.
    pub fn nach_wahl(alt: Option<&Sicht>, geheim: bool, freigabe: Option<&Freigabe>) -> Option<Sicht> {
        if !geheim {
            return None;
        }
        Some(match (freigabe, alt) {
            (Some(f), _) if !f.ist_leer() => Sicht::Auswahl { spieler: f.spieler.clone(), gruppen: f.gruppen.clone() },
            (Some(_), _) => Sicht::Spielleiter,
            (None, Some(s @ Sicht::Auswahl { .. })) => s.clone(),
            (None, _) => Sicht::Spielleiter,
        })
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

/// Die Teile der App. Wer einen Teil nicht öffnen darf, bekommt ihn im
/// Menü gar nicht erst angeboten, und der Kern gibt nichts daraus heraus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bereich {
    Wiki,
    /// Karte, Beziehungsnetz und Zeitstrahl.
    Uebersichten,
    Spieltisch,
    Musik,
    EigeneNotizen,
    Novel,
    Ablage,
    Agent,
    Bildwerkstatt,
    Spielleiternotizen,
    Widerspruchspruefung,
    /// Arbeitsbereiche anlegen, ändern und löschen.
    Arbeitsbereiche,
    /// Sicherungen, Speicherplätze, Papierkorb und Export.
    Sicherung,
    /// Passwort, zweiter Faktor und Verschlüsselung.
    Schutz,
}

impl Bereich {
    pub const ALLE: [Bereich; 14] = [
        Bereich::Wiki,
        Bereich::Uebersichten,
        Bereich::Spieltisch,
        Bereich::Musik,
        Bereich::EigeneNotizen,
        Bereich::Novel,
        Bereich::Ablage,
        Bereich::Agent,
        Bereich::Bildwerkstatt,
        Bereich::Spielleiternotizen,
        Bereich::Widerspruchspruefung,
        Bereich::Arbeitsbereiche,
        Bereich::Sicherung,
        Bereich::Schutz,
    ];

    /// Bereiche, die nur die Spielleitung öffnet (Admin-Inhalte).
    pub fn nur_spielleiter(self) -> bool {
        !matches!(self, Bereich::Wiki | Bereich::Uebersichten | Bereich::Spieltisch | Bereich::Musik | Bereich::EigeneNotizen)
    }
}

impl Betrachter {
    /// Ob dieser Betrachter einen Teil der App überhaupt öffnen darf. Was
    /// er darin sieht, entscheidet danach die Sicht der einzelnen Inhalte.
    pub fn darf_oeffnen(&self, bereich: Bereich) -> bool {
        match self {
            Betrachter::Spielleiter => true,
            Betrachter::Spieler { .. } => !bereich.nur_spielleiter(),
            Betrachter::Zuschauer => !bereich.nur_spielleiter() && bereich != Bereich::EigeneNotizen,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_inhalte_oeffnet_nur_die_spielleitung() {
        let spieler = Betrachter::Spieler { konto: k("annaanna"), gruppen: vec![] };
        for bereich in Bereich::ALLE {
            assert!(Betrachter::Spielleiter.darf_oeffnen(bereich));
        }
        for geheim in [Bereich::Novel, Bereich::Ablage, Bereich::Agent, Bereich::Bildwerkstatt, Bereich::Spielleiternotizen, Bereich::Widerspruchspruefung, Bereich::Arbeitsbereiche, Bereich::Sicherung, Bereich::Schutz] {
            assert!(!spieler.darf_oeffnen(geheim) && !Betrachter::Zuschauer.darf_oeffnen(geheim), "{geheim:?}");
        }
        for offen in [Bereich::Wiki, Bereich::Uebersichten, Bereich::Spieltisch, Bereich::Musik] {
            assert!(spieler.darf_oeffnen(offen) && Betrachter::Zuschauer.darf_oeffnen(offen), "{offen:?}");
        }
        assert!(spieler.darf_oeffnen(Bereich::EigeneNotizen) && !Betrachter::Zuschauer.darf_oeffnen(Bereich::EigeneNotizen));
        assert_eq!(serde_json::to_string(&Bereich::EigeneNotizen).unwrap(), "\"eigene_notizen\"");
    }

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
        assert_eq!(serde_json::from_str::<Sicht>("\"spielleitung\"").unwrap(), Sicht::Spielleiter, "beide Schreibweisen gelten");
        assert_eq!(serde_json::to_string(&Sicht::Spielleiter).unwrap(), "\"spielleiter\"", "geschrieben wird immer eine");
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
