//! Speicherplätze je Arbeitsbereich.
//!
//! Jeder Arbeitsbereich hat fünf Plätze, auf denen sich sein jetziger Stand
//! ablegen lässt, etwa „vor dem großen Umbau“. Ein Platz enthält alle Texte
//! des Bereichs (Artikel, Angaben, Einstellungen) als Archiv im Ordner
//! `speicherplaetze` des Bereichs. Bilder, Musik und Videos gehören nicht
//! dazu; sie bleiben beim Laden einfach liegen. Auch der Papierkorb und die
//! Speicherplätze selbst bleiben beim Laden unberührt.

#[cfg(test)]
use std::fs;
use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::archiv::{self, Datei};
use crate::artikel::kopf::jetzt;
use crate::dateiname::vereinheitliche;
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::profile::{PLAETZE, Speicherplatz};

pub const ORDNER: &str = "speicherplaetze";
const BELEG: &str = "speicherplatz.toml";
const NAME_MAX: usize = 60;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Beleg {
    formatversion: u32,
    name: String,
    gespeichert: Timestamp,
}

impl Arbeitsbereich {
    fn platz_datei(&self, platz: u8) -> Ergebnis<PathBuf> {
        if !(1..=PLAETZE).contains(&platz) {
            return Err(Fehler::SpeicherplatzFehlt(platz));
        }
        Ok(self.ordner.join(ORDNER).join(format!("platz-{platz}.zip")))
    }

    /// Die Texte, die zu einem Stand gehören.
    fn texte(&self) -> Ergebnis<Vec<Datei>> {
        let aussen = |rel: &str| rel == ORDNER || rel == crate::papierkorb::ORDNER;
        Ok(archiv::sammle(&self.ordner, &aussen)?.into_iter().filter(Datei::ist_text).collect())
    }

    fn lies_beleg(&self, platz: u8) -> Ergebnis<Option<Beleg>> {
        let datei = self.platz_datei(platz)?;
        if !datei.is_file() {
            return Ok(None);
        }
        let unlesbar = |grund: String| Fehler::Archiv { pfad: datei.clone(), grund };
        let bytes = archiv::lies_eintrag(&datei, BELEG)?.ok_or_else(|| unlesbar("Der Beleg fehlt.".into()))?;
        let beleg: Beleg = toml::from_str(&String::from_utf8_lossy(&bytes)).map_err(|e| unlesbar(e.to_string()))?;
        format::pruefe_version(beleg.formatversion)?;
        Ok(Some(beleg))
    }

    /// Alle fünf Speicherplätze dieses Bereichs, belegt oder leer.
    pub fn speicherplaetze(&self) -> Vec<Speicherplatz> {
        (1..=PLAETZE)
            .map(|platz| match self.lies_beleg(platz) {
                Ok(Some(b)) => Speicherplatz { platz, name: Some(b.name), gespeichert: Some(b.gespeichert), problem: None },
                Ok(None) => Speicherplatz { platz, name: None, gespeichert: None, problem: None },
                Err(fehler) => Speicherplatz { platz, name: None, gespeichert: None, problem: Some(fehler.to_string()) },
            })
            .collect()
    }

    /// Legt den jetzigen Stand auf einem Platz ab. Was dort lag, wird ersetzt.
    pub fn speichere_auf_platz(&self, platz: u8, name: &str) -> Ergebnis<()> {
        let datei = self.platz_datei(platz)?;
        let name: String = vereinheitliche(&name.split_whitespace().collect::<Vec<_>>().join(" ")).chars().take(NAME_MAX).collect();
        let beleg = Beleg {
            formatversion: FORMATVERSION,
            name: if name.is_empty() { format!("Speicherplatz {platz}") } else { name },
            gespeichert: jetzt(),
        };
        let text = toml::to_string(&beleg).expect("Ein Beleg ist immer schreibbar");
        archiv::packe(&datei, &self.texte()?, &[(BELEG, text.as_bytes())])?;
        archiv::pruefe(&datei).map(|_| ())
    }

    /// Macht den Stand eines Platzes zum geltenden. Name und Ordner des
    /// Bereichs bleiben, wie sie jetzt sind.
    pub fn lade_von_platz(&self, platz: u8) -> Ergebnis<Arbeitsbereich> {
        let datei = self.platz_datei(platz)?;
        if self.lies_beleg(platz)?.is_none() {
            return Err(Fehler::SpeicherplatzFehlt(platz));
        }
        let enthalten = archiv::pruefe(&datei)?;
        for d in self.texte()? {
            if !enthalten.contains(&d.rel) {
                crate::ablage::entferne(&d.pfad).map_err(Fehler::datei(&d.pfad))?;
            }
        }
        archiv::entpacke(&datei, &self.ordner, &[BELEG])?;
        let mut geladen = Arbeitsbereich::lies(&self.ordner)?;
        if geladen.angaben.name != self.angaben.name || geladen.angaben.id != self.angaben.id {
            geladen.angaben.name = self.angaben.name.clone();
            geladen.angaben.id = self.angaben.id.clone();
            geladen.speichere()?;
        }
        Ok(geladen)
    }

    pub fn leere_platz(&self, platz: u8) -> Ergebnis<()> {
        let datei = self.platz_datei(platz)?;
        match crate::ablage::entferne(&datei) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Fehler::datei(&datei)(e)),
            _ => Ok(()),
        }
    }
}

/// Die Speicherplätze eines Arbeitsbereichs für die Übersicht „Gesichertes“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bereichsplaetze {
    pub id: String,
    pub name: String,
    pub plaetze: Vec<Speicherplatz>,
}

impl Datenordner {
    /// Die Speicherplätze aller Arbeitsbereiche.
    pub fn bereichsplaetze(&self) -> Ergebnis<Vec<Bereichsplaetze>> {
        Ok(self
            .arbeitsbereiche()?
            .into_iter()
            .filter_map(|e| e.ergebnis.ok())
            .map(|b| Bereichsplaetze { id: b.angaben.id.to_string(), name: b.angaben.name.clone(), plaetze: b.speicherplaetze() })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::Art;

    #[test]
    fn stand_ablegen_und_zurueckholen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let id = welt.angaben.id.to_string();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        let bild = welt.ordner.join("medien").join("Karte.png");
        fs::write(&artikel, "vor dem Umbau").unwrap();
        fs::write(&bild, b"karte").unwrap();
        assert!(welt.speicherplaetze().iter().all(|p| p.name.is_none() && p.problem.is_none()));

        welt.speichere_auf_platz(2, "  Vor dem   Umbau ").unwrap();
        welt.speichere_auf_platz(1, "").unwrap();
        let plaetze = daten.bereichsplaetze().unwrap();
        assert_eq!(plaetze[0].plaetze[1].name.as_deref(), Some("Vor dem Umbau"));
        assert_eq!(plaetze[0].plaetze[0].name.as_deref(), Some("Speicherplatz 1"));

        // Der Umbau: Texte ändern sich, der Bereich bekommt einen neuen Namen.
        fs::write(&artikel, "nach dem Umbau").unwrap();
        fs::write(welt.artikel_ordner().join("Neu.md"), "x").unwrap();
        let mut e = welt.angaben.einstellungen.clone();
        e.menue_hintergruende = false;
        let umbenannt = daten.aendere_arbeitsbereich(&id, "Neue Welt", Art::Kampagne, e).unwrap().bereich;
        fs::create_dir_all(daten.menue_ordner()).unwrap();
        fs::write(daten.menue_ordner().join("x.png"), b"x").unwrap();
        daten.loesche_menue_hintergrund(&daten.menue_ordner().join("x.png")).unwrap();

        let geladen = umbenannt.lade_von_platz(2).unwrap();
        assert_eq!(geladen.angaben.name, "Neue Welt", "der Name bleibt, damit er zum Ordner passt");
        assert_eq!((geladen.angaben.art, geladen.angaben.einstellungen.menue_hintergruende), (Art::Welt, true));
        assert_eq!(fs::read_to_string(umbenannt.artikel_ordner().join("Kaiser.md")).unwrap(), "vor dem Umbau");
        assert!(!umbenannt.artikel_ordner().join("Neu.md").exists());
        assert!(umbenannt.ordner.join("medien").join("Karte.png").is_file(), "Bilder bleiben liegen");
        assert_eq!(daten.papierkorb().unwrap().len(), 1, "der Papierkorb bleibt unberührt");
        assert_eq!(umbenannt.speicherplaetze()[0].name.as_deref(), Some("Speicherplatz 1"), "die anderen Plätze bleiben");
        assert_eq!(daten.arbeitsbereich(&id).unwrap().angaben.name, "Neue Welt");
    }

    #[test]
    fn leeren_und_grenzen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        welt.speichere_auf_platz(5, "Fünf").unwrap();
        welt.leere_platz(5).unwrap();
        welt.leere_platz(5).unwrap();
        assert!(matches!(welt.lade_von_platz(5), Err(Fehler::SpeicherplatzFehlt(5))));
        for falsch in [0, 6] {
            assert!(matches!(welt.speichere_auf_platz(falsch, "x"), Err(Fehler::SpeicherplatzFehlt(_))));
        }
        fs::write(welt.ordner.join(ORDNER).join("platz-3.zip"), b"kein zip").unwrap();
        assert!(welt.speicherplaetze()[2].problem.is_some());
        assert!(matches!(welt.lade_von_platz(3), Err(Fehler::Archiv { .. })));
        assert!(welt.artikel_ordner().is_dir());
    }
}
