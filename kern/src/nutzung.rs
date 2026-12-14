//! Nutzungszeit: wie lange die App geöffnet war.
//!
//! Gezählt wird gesamt, je Tag, je Arbeitsbereich und je Sitzung (ein Start
//! der App bis zum Schließen). Leerlauf wird nicht abgezogen. Alles steht in
//! `nutzung.toml` im Datenordner und verlässt das Gerät nie.

use std::collections::BTreeMap;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};

pub const DATEI: &str = "nutzung.toml";

/// Ein Zeitpunkt, auf die Sekunde genau.
pub type Zeitpunkt = Timestamp;

/// Die Uhrzeit von jetzt.
pub fn jetzt() -> Zeitpunkt {
    crate::artikel::kopf::jetzt()
}
/// So viele Sitzungen bleiben einzeln aufgeführt. Ältere stecken weiter in
/// den Summen.
pub const SITZUNGEN_MAX: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sitzungszeit {
    /// Wann die App gestartet wurde.
    pub beginn: Timestamp,
    pub sekunden: u64,
}

/// Inhalt der Datei `nutzung.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nutzung {
    pub formatversion: u32,
    #[serde(default)]
    pub gesamt_sekunden: u64,
    /// Sekunden je Tag, Schlüssel in der Form 2026-12-14 (Ortszeit).
    #[serde(default)]
    pub tage: BTreeMap<String, u64>,
    /// Sekunden je Arbeitsbereich, Schlüssel ist dessen Kennung.
    #[serde(default)]
    pub bereiche: BTreeMap<String, u64>,
    /// Die letzten Sitzungen, die älteste zuerst.
    #[serde(default)]
    pub sitzungen: Vec<Sitzungszeit>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Nutzung {
    fn default() -> Self {
        Self { formatversion: FORMATVERSION, gesamt_sekunden: 0, tage: BTreeMap::new(), bereiche: BTreeMap::new(), sitzungen: Vec::new(), weitere: toml::Table::new() }
    }
}

/// Der Tag, zu dem ein Zeitpunkt nach der Uhr dieses Geräts gehört.
pub fn tag_von(zeit: Timestamp) -> String {
    zeit.to_zoned_datetime(TimeZone::system()).strftime("%Y-%m-%d").to_string()
}

impl Nutzung {
    /// Zählt Sekunden dazu. `beginn` ist der Start der laufenden Sitzung,
    /// `tag` der Tag, an dem die Sekunden anfielen, `bereich` der gerade
    /// offene Arbeitsbereich, falls einer offen ist.
    pub fn zaehle(&mut self, beginn: Timestamp, tag: &str, sekunden: u64, bereich: Option<&str>) {
        if sekunden == 0 {
            return;
        }
        self.gesamt_sekunden = self.gesamt_sekunden.saturating_add(sekunden);
        let je_tag = self.tage.entry(tag.to_string()).or_default();
        *je_tag = je_tag.saturating_add(sekunden);
        if let Some(id) = bereich.filter(|id| !id.is_empty()) {
            let je_bereich = self.bereiche.entry(id.to_string()).or_default();
            *je_bereich = je_bereich.saturating_add(sekunden);
        }
        match self.sitzungen.last_mut() {
            Some(letzte) if letzte.beginn == beginn => letzte.sekunden = letzte.sekunden.saturating_add(sekunden),
            _ => self.sitzungen.push(Sitzungszeit { beginn, sekunden }),
        }
        if self.sitzungen.len() > SITZUNGEN_MAX {
            let zu_viel = self.sitzungen.len() - SITZUNGEN_MAX;
            self.sitzungen.drain(..zu_viel);
        }
    }

    pub fn sekunden_am(&self, tag: &str) -> u64 {
        self.tage.get(tag).copied().unwrap_or(0)
    }

    pub fn sekunden_der_sitzung(&self, beginn: Timestamp) -> u64 {
        self.sitzungen.iter().rev().find(|s| s.beginn == beginn).map(|s| s.sekunden).unwrap_or(0)
    }
}

impl Datenordner {
    fn nutzung_datei(&self) -> std::path::PathBuf {
        self.wurzel.join(DATEI)
    }

    /// Liest die Nutzungszeit. Fehlt die Datei, ist alles null.
    pub fn lies_nutzung(&self) -> Ergebnis<Nutzung> {
        let datei = self.nutzung_datei();
        if !datei.is_file() {
            return Ok(Nutzung::default());
        }
        let unlesbar = |grund: String| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund };
        let nutzung: Nutzung = toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| unlesbar(e.to_string()))?;
        format::pruefe_version(nutzung.formatversion)?;
        Ok(nutzung)
    }

    /// Zählt Sekunden dazu und speichert. Gibt es den Datenordner noch
    /// nicht, wird er dafür nicht angelegt. Ist die Datei unlesbar oder zu
    /// neu, bleibt sie unberührt.
    pub fn zaehle_nutzung(&self, beginn: Timestamp, tag: &str, sekunden: u64, bereich: Option<&str>) -> Ergebnis<Nutzung> {
        let mut nutzung = self.lies_nutzung()?;
        if self.kennung().is_none() {
            return Ok(nutzung);
        }
        nutzung.zaehle(beginn, tag, sekunden, bereich);
        nutzung.formatversion = FORMATVERSION;
        let text = toml::to_string(&nutzung).expect("Die Nutzungszeit ist immer schreibbar");
        ablage::schreibe_atomar(&self.nutzung_datei(), text.as_bytes())?;
        Ok(nutzung)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::Art;

    fn zeit(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    #[test]
    fn zaehlt_gesamt_je_tag_je_bereich_und_je_sitzung() {
        let mut n = Nutzung::default();
        let erste = zeit("2026-12-14T18:00:00Z");
        n.zaehle(erste, "2026-12-14", 60, None);
        n.zaehle(erste, "2026-12-14", 60, Some("welt1234abcd"));
        n.zaehle(erste, "2026-12-15", 30, Some("welt1234abcd"));
        let zweite = zeit("2026-12-16T09:00:00Z");
        n.zaehle(zweite, "2026-12-16", 10, Some("novel999xyz1"));
        n.zaehle(zweite, "2026-12-16", 0, Some("novel999xyz1"));

        assert_eq!(n.gesamt_sekunden, 160);
        assert_eq!((n.sekunden_am("2026-12-14"), n.sekunden_am("2026-12-15"), n.sekunden_am("2026-12-16"), n.sekunden_am("2027-01-01")), (120, 30, 10, 0));
        assert_eq!(n.bereiche["welt1234abcd"], 90);
        assert_eq!(n.bereiche["novel999xyz1"], 10);
        assert_eq!(n.sitzungen.len(), 2);
        assert_eq!((n.sekunden_der_sitzung(erste), n.sekunden_der_sitzung(zweite)), (150, 10));
    }

    #[test]
    fn alte_sitzungen_fallen_heraus_die_summe_bleibt() {
        let mut n = Nutzung::default();
        for nr in 0..SITZUNGEN_MAX as i64 + 5 {
            n.zaehle(Timestamp::from_second(1_800_000_000 + nr * 3600).unwrap(), "2027-01-15", 10, None);
        }
        assert_eq!(n.sitzungen.len(), SITZUNGEN_MAX);
        assert_eq!(n.gesamt_sekunden, (SITZUNGEN_MAX as u64 + 5) * 10);
        assert_eq!(n.sitzungen[0].beginn, Timestamp::from_second(1_800_000_000 + 5 * 3600).unwrap());
    }

    #[test]
    fn speichert_im_datenordner_und_liest_wieder() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let beginn = zeit("2026-12-14T18:00:00Z");
        let vorher = daten.zaehle_nutzung(beginn, "2026-12-14", 60, None).unwrap();
        assert_eq!(vorher.gesamt_sekunden, 0, "ohne Datenordner wird nichts gezählt");
        assert!(!daten.wurzel.exists(), "und keiner angelegt");

        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        daten.zaehle_nutzung(beginn, "2026-12-14", 60, Some(welt.angaben.id.als_str())).unwrap();
        daten.zaehle_nutzung(beginn, "2026-12-14", 60, None).unwrap();
        let gelesen = daten.lies_nutzung().unwrap();
        assert_eq!(gelesen.gesamt_sekunden, 120);
        assert_eq!(gelesen.bereiche[welt.angaben.id.als_str()], 60);
        assert_eq!(gelesen.sitzungen, vec![Sitzungszeit { beginn, sekunden: 120 }]);
    }

    #[test]
    fn unlesbare_oder_zu_neue_datei_bleibt_unberuehrt() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let datei = tmp.path().join(DATEI);
        std::fs::write(&datei, "formatversion = 99\ngesamt_sekunden = 5\n").unwrap();
        assert!(matches!(daten.zaehle_nutzung(zeit("2026-12-14T18:00:00Z"), "2026-12-14", 60, None), Err(Fehler::FormatZuNeu { .. })));
        assert_eq!(std::fs::read_to_string(&datei).unwrap(), "formatversion = 99\ngesamt_sekunden = 5\n");
    }

    #[test]
    fn unbekannte_angaben_bleiben_erhalten() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        std::fs::write(tmp.path().join(DATEI), "formatversion = 1\ngesamt_sekunden = 5\nspaeter = \"bleibt\"\n").unwrap();
        daten.zaehle_nutzung(zeit("2026-12-14T18:00:00Z"), "2026-12-14", 5, None).unwrap();
        let text = std::fs::read_to_string(tmp.path().join(DATEI)).unwrap();
        assert!(text.contains("spaeter = \"bleibt\"") && text.contains("gesamt_sekunden = 10"));
    }
}
