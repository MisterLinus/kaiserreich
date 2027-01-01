//! Speicherplätze für Einstellungen.
//!
//! Bis zu fünf Stände der Einstellungen lassen sich ablegen und später
//! wieder laden, etwa „Spielabend am Beamer“ und „Schreiben am Laptop“.
//! Sie liegen als `einstellungsprofile/platz-1.toml` bis `platz-5.toml` im
//! Datenordner und reisen damit auf dem Stick mit.
//!
//! Ein Speicherplatz enthält Aussehen, Hauptmenü, Bildschirmschoner,
//! Tastenkürzel und die Darstellung des Fensters. Die Einstellungen der
//! Sicherung bleiben beim Laden, wie sie sind. Platz und Größe der Fenster gehören zum
//! jeweiligen PC und bleiben beim Laden, wie sie sind.

use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::artikel::kopf::jetzt;
use crate::dateiname::vereinheitliche;
use crate::datenordner::Datenordner;
use crate::einstellungen::Einstellungen;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};

pub const PLAETZE: u8 = 5;
const ORDNER: &str = "einstellungsprofile";
const NAME_MAX: usize = 60;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Profil {
    formatversion: u32,
    name: String,
    gespeichert: Timestamp,
    einstellungen: Einstellungen,
}

/// Was die Oberfläche über einen Speicherplatz anzeigt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Speicherplatz {
    /// 1 bis 5
    pub platz: u8,
    /// Fehlt, wenn der Platz leer ist.
    pub name: Option<String>,
    pub gespeichert: Option<Timestamp>,
    /// Gesetzt, wenn die Datei des Platzes nicht lesbar ist.
    pub problem: Option<String>,
}

/// Was sich beim Laden eines Speicherplatzes einzeln wählen lässt (0.4.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platzbereich {
    Aussehen,
    Hauptmenue,
    Bildschirmschoner,
    Hotkeys,
    Fenster,
    /// Alles andere: Startseite, Hinweise, Updates, Abgleich und Export.
    Uebriges,
}

impl Datenordner {
    fn profil_datei(&self, platz: u8) -> Ergebnis<PathBuf> {
        if !(1..=PLAETZE).contains(&platz) {
            return Err(Fehler::SpeicherplatzFehlt(platz));
        }
        Ok(self.wurzel.join(ORDNER).join(format!("platz-{platz}.toml")))
    }

    fn lies_profil(&self, platz: u8) -> Ergebnis<Option<Profil>> {
        let datei = self.profil_datei(platz)?;
        if !datei.is_file() {
            return Ok(None);
        }
        let unlesbar = |grund: String| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund };
        let tabelle: toml::Table = toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| unlesbar(e.to_string()))?;
        let version = tabelle.get("formatversion").and_then(|v| v.as_integer()).and_then(|v| u32::try_from(v).ok()).unwrap_or(1);
        format::pruefe_version(version)?;
        let profil: Profil = tabelle.try_into().map_err(|e: toml::de::Error| unlesbar(e.to_string()))?;
        Ok(Some(profil))
    }

    /// Alle fünf Speicherplätze, belegt oder leer.
    pub fn speicherplaetze(&self) -> Vec<Speicherplatz> {
        (1..=PLAETZE)
            .map(|platz| match self.lies_profil(platz) {
                Ok(Some(p)) => Speicherplatz { platz, name: Some(p.name), gespeichert: Some(p.gespeichert), problem: None },
                Ok(None) => Speicherplatz { platz, name: None, gespeichert: None, problem: None },
                Err(fehler) => Speicherplatz { platz, name: None, gespeichert: None, problem: Some(fehler.to_string()) },
            })
            .collect()
    }

    /// Legt die jetzigen Einstellungen auf einem Speicherplatz ab. Was dort
    /// lag, wird ersetzt.
    pub fn speichere_auf_platz(&self, platz: u8, name: &str) -> Ergebnis<()> {
        let datei = self.profil_datei(platz)?;
        let name: String = vereinheitliche(&name.split_whitespace().collect::<Vec<_>>().join(" ")).chars().take(NAME_MAX).collect();
        let profil = Profil {
            formatversion: FORMATVERSION,
            name: if name.is_empty() { format!("Speicherplatz {platz}") } else { name },
            gespeichert: jetzt(),
            einstellungen: self.lies_einstellungen()?,
        };
        self.stelle_wurzel_sicher()?;
        let text = toml::to_string(&profil).expect("Ein Speicherplatz ist immer schreibbar");
        ablage::schreibe_atomar(&datei, text.as_bytes())
    }

    /// Macht die Einstellungen eines Speicherplatzes zu den geltenden. Platz
    /// und Größe der Fenster und die erledigte Einrichtung bleiben erhalten.
    /// Mit `bereiche` gelten nur die genannten, der Rest bleibt, wie er ist (0.4.5).
    pub fn lade_von_platz(&self, platz: u8, bereiche: Option<&[Platzbereich]>) -> Ergebnis<Einstellungen> {
        let profil = self.lies_profil(platz)?.ok_or(Fehler::SpeicherplatzFehlt(platz))?;
        let bisher = self.lies_einstellungen()?;
        let mut neu = profil.einstellungen.bereinigt();
        neu.allgemein.eingerichtet = bisher.allgemein.eingerichtet;
        neu.fenster.breite = bisher.fenster.breite;
        neu.fenster.hoehe = bisher.fenster.hoehe;
        neu.fenster.maximiert = bisher.fenster.maximiert;
        neu.fenster.x = bisher.fenster.x;
        neu.fenster.y = bisher.fenster.y;
        // Wohin und wann gesichert wird, soll kein Speicherplatz verstellen.
        neu.sicherung = bisher.sicherung.clone();
        // Gespeicherte Anordnungen für Bögen gehören zum Konto, nicht zu einem Speicherplatz (0.6.11).
        neu.allgemein.bogenplaetze = bisher.allgemein.bogenplaetze.clone();
        neu.allgemein.bogensterne = bisher.allgemein.bogensterne.clone();
        // Ebenso wenig, was in der Testansicht festgehalten ist.
        neu.versuche = bisher.versuche.clone();
        if let Some(bereiche) = bereiche {
            let geladen = std::mem::replace(&mut neu, bisher);
            for bereich in bereiche {
                match bereich {
                    Platzbereich::Aussehen => neu.aussehen = geladen.aussehen.clone(),
                    Platzbereich::Hauptmenue => neu.hauptmenue = geladen.hauptmenue.clone(),
                    Platzbereich::Bildschirmschoner => neu.bildschirmschoner = geladen.bildschirmschoner.clone(),
                    Platzbereich::Hotkeys => neu.tastenkuerzel = geladen.tastenkuerzel.clone(),
                    Platzbereich::Fenster => neu.fenster = geladen.fenster.clone(),
                    Platzbereich::Uebriges => {
                        neu.allgemein = geladen.allgemein.clone();
                        neu.export = geladen.export.clone();
                        neu.updates = geladen.updates.clone();
                        neu.live = geladen.live.clone();
                        neu.cloud = geladen.cloud.clone();
                        neu.weitere = geladen.weitere.clone();
                    }
                }
            }
        }
        self.speichere_einstellungen(&neu)?;
        Ok(neu)
    }

    /// Leert einen Speicherplatz.
    pub fn leere_platz(&self, platz: u8) -> Ergebnis<()> {
        let datei = self.profil_datei(platz)?;
        match crate::platte::remove_file(&datei) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Fehler::datei(&datei)(e)),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use super::*;
    use crate::einstellungen::{Design, Fenstermodus};

    #[test]
    fn speichern_wechseln_und_zurueck() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        assert_eq!(daten.speicherplaetze().len(), 5);
        assert!(daten.speicherplaetze().iter().all(|p| p.name.is_none() && p.problem.is_none()));

        let mut e = Einstellungen::default();
        e.allgemein.eingerichtet = true;
        e.aussehen.design = Design::Hell;
        e.aussehen.schriftgrad = 150;
        e.fenster.modus = Fenstermodus::Vollbild;
        e.fenster.x = Some(100);
        e.hauptmenue.takt = 30;
        e.tastenkuerzel.insert("tab.neu".into(), "F2".into());
        daten.speichere_einstellungen(&e).unwrap();
        daten.speichere_auf_platz(2, "  Spielabend   am Beamer ").unwrap();

        let plaetze = daten.speicherplaetze();
        assert_eq!(plaetze[1].name.as_deref(), Some("Spielabend am Beamer"));
        assert!(plaetze[1].gespeichert.is_some());
        assert!(plaetze[0].name.is_none());

        // Danach wird anders weitergearbeitet, auf einem anderen Bildschirm.
        let mut anders = e.clone();
        anders.aussehen.design = Design::Dunkel;
        anders.aussehen.schriftgrad = 100;
        anders.fenster.modus = Fenstermodus::Fenster;
        anders.fenster.x = Some(-1500);
        anders.fenster.breite = 1600;
        anders.hauptmenue.takt = 10;
        anders.tastenkuerzel.clear();
        daten.speichere_einstellungen(&anders).unwrap();
        daten.speichere_auf_platz(1, "").unwrap();
        assert_eq!(daten.speicherplaetze()[0].name.as_deref(), Some("Speicherplatz 1"));

        let geladen = daten.lade_von_platz(2, None).unwrap();
        assert_eq!(daten.lies_einstellungen().unwrap(), geladen);
        assert_eq!((geladen.aussehen.design, geladen.aussehen.schriftgrad), (Design::Hell, 150));
        assert_eq!((geladen.fenster.modus, geladen.hauptmenue.takt), (Fenstermodus::Vollbild, 30));
        assert_eq!(geladen.tastenkuerzel.get("tab.neu").map(String::as_str), Some("F2"));
        assert_eq!((geladen.fenster.x, geladen.fenster.breite), (Some(-1500), 1600), "Platz und Größe gehören zum PC");
        assert!(geladen.allgemein.eingerichtet);

        assert_eq!(daten.lade_von_platz(1, None).unwrap().aussehen.design, Design::Dunkel);
    }

    #[test]
    fn laedt_nur_die_gewaehlten_bereiche() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let mut platz = Einstellungen::default();
        platz.aussehen.schriftgrad = 150;
        platz.hauptmenue.takt = 30;
        platz.bildschirmschoner.minuten = 3;
        platz.tastenkuerzel.insert("tab.neu".into(), "F2".into());
        platz.fenster.modus = Fenstermodus::Vollbild;
        platz.allgemein.hinweisdauer = 30;
        daten.speichere_einstellungen(&platz).unwrap();
        daten.speichere_auf_platz(1, "Alles anders").unwrap();
        let jetzt = Einstellungen::default();
        use Platzbereich::*;
        for bereich in [Aussehen, Hauptmenue, Bildschirmschoner, Hotkeys, Fenster, Uebriges] {
            daten.speichere_einstellungen(&jetzt).unwrap();
            let neu = daten.lade_von_platz(1, Some(&[bereich])).unwrap();
            assert_eq!(daten.lies_einstellungen().unwrap(), neu);
            assert_eq!(neu.aussehen != jetzt.aussehen, bereich == Aussehen, "{bereich:?}");
            assert_eq!(neu.hauptmenue != jetzt.hauptmenue, bereich == Hauptmenue, "{bereich:?}");
            assert_eq!(neu.bildschirmschoner != jetzt.bildschirmschoner, bereich == Bildschirmschoner, "{bereich:?}");
            assert_eq!(neu.tastenkuerzel != jetzt.tastenkuerzel, bereich == Hotkeys, "{bereich:?}");
            assert_eq!(neu.fenster != jetzt.fenster, bereich == Fenster, "{bereich:?}");
            assert_eq!(neu.allgemein != jetzt.allgemein, bereich == Uebriges, "{bereich:?}");
        }
        // Alle zusammen ist dasselbe wie ohne Auswahl.
        daten.speichere_einstellungen(&jetzt).unwrap();
        let einzeln = daten.lade_von_platz(1, Some(&[Aussehen, Hauptmenue, Bildschirmschoner, Hotkeys, Fenster, Uebriges])).unwrap();
        daten.speichere_einstellungen(&jetzt).unwrap();
        assert_eq!(einzeln, daten.lade_von_platz(1, None).unwrap());
    }

    #[test]
    fn leeren_und_grenzen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        daten.speichere_auf_platz(5, "Fünf").unwrap();
        daten.leere_platz(5).unwrap();
        daten.leere_platz(5).unwrap();
        assert!(daten.speicherplaetze()[4].name.is_none());
        assert!(matches!(daten.lade_von_platz(5, None), Err(Fehler::SpeicherplatzFehlt(5))));
        for falsch in [0, 6, 200] {
            assert!(matches!(daten.speichere_auf_platz(falsch, "x"), Err(Fehler::SpeicherplatzFehlt(_))));
            assert!(matches!(daten.leere_platz(falsch), Err(Fehler::SpeicherplatzFehlt(_))));
        }

        fs::write(tmp.path().join(ORDNER).join("platz-3.toml"), "kein toml [").unwrap();
        let plaetze = daten.speicherplaetze();
        assert!(plaetze[2].problem.is_some(), "ein kaputter Platz wird gemeldet");
        assert!(matches!(daten.lade_von_platz(3, None), Err(Fehler::EinstellungUnlesbar { .. })));
        daten.speichere_auf_platz(3, "Neu").unwrap();
        assert_eq!(daten.speicherplaetze()[2].name.as_deref(), Some("Neu"), "überschreiben repariert ihn");
        assert!(daten.arbeitsbereiche().unwrap().is_empty(), "der Ordner der Speicherplätze ist kein Arbeitsbereich");
    }
}
