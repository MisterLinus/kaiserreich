//! Weltdaten einlesen: eine Markdown-Übersicht, die jedem Kanka-Artikel ein
//! Weltdatum (einen Stand) zuordnet.
//!
//! Die Datei enthält Tabellen mit den Spalten Artikel, Kanka-ID, Weltdatum,
//! Grundlage und Begründung, etwa
//!
//! ```text
//! | Aki Ana | [8836778](https://app.kanka.io/w/1/entities/8836778) | 1227 | Direkt | Tod 1227 · **abgeschlossen** |
//! ```
//!
//! Eingelesen werden der Stand, und bei abgeschlossenen Artikeln das
//! Schlagwort „abgeschlossen“. Was „Prüfen“ trägt, sammelt die Oberfläche in
//! der Lese-Ecke. Der Änderungszeitpunkt der Artikel bleibt.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Wiki;
use super::verzeichnis::Verzeichnis;
use crate::ablage;
use crate::artikel::Artikel;
use crate::fehler::Ergebnis;
use crate::kennung::Kennung;

/// Das Schlagwort für abgeschlossene Artikel.
pub const ABGESCHLOSSEN: &str = "abgeschlossen";

/// Eine Tabellenzeile der Datei.
#[derive(Debug, Clone, PartialEq)]
struct Zeile {
    kanka: u64,
    name: String,
    stand: String,
    grundlage: String,
    begruendung: String,
    abgeschlossen: bool,
}

/// Was beim Einlesen mit einem Artikel geschieht, samt dem bisherigen Stand
/// für das Zurücknehmen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Weltuebernahme {
    pub kennung: String,
    pub titel: String,
    /// Der Name, wie er in der Datei steht.
    pub name: String,
    pub name_passt: bool,
    pub stand: String,
    pub alt_stand: Option<String>,
    pub abgeschlossen: bool,
    /// Die Zuordnung ist unsicher und soll geprüft werden.
    pub pruefen: bool,
    pub grundlage: String,
    pub begruendung: String,
    pub alt_schlagworte: Vec<String>,
    pub alt_fest: bool,
}

/// Die Vorschau vor dem Einlesen.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Weltdatenplan {
    pub uebernahmen: Vec<Weltuebernahme>,
    /// Kanka-Nummern ohne passenden Artikel, mit dem Namen aus der Datei.
    pub ohne_artikel: Vec<(u64, String)>,
    /// Stände aus der Datei, die es im Aufbau noch nicht gibt.
    pub neue_staende: Vec<String>,
    /// Nummern, die mehrfach vorkommen; es gilt die letzte Zeile.
    pub doppelt: Vec<u64>,
}

/// Liest die Tabellenzeilen; alles andere in der Datei zählt nicht.
fn lies_zeilen(text: &str) -> Vec<Zeile> {
    let mut zeilen = Vec::new();
    for zeile in text.lines() {
        let zeile = zeile.trim();
        if !zeile.starts_with('|') || !zeile.contains("](") {
            continue;
        }
        let spalten: Vec<&str> = zeile.trim_matches('|').split('|').map(str::trim).collect();
        if spalten.len() < 5 {
            continue;
        }
        // Die Kanka-Nummer steht als Verweis nach draußen da: [8836778](https://…).
        // Verweise innerhalb der Datei (#anker) gehören zur Übersicht.
        if !spalten[1].contains("](http") {
            continue;
        }
        let Some(nummer) = spalten[1].strip_prefix('[').and_then(|r| r.split(']').next()).and_then(|n| n.trim().parse::<u64>().ok()) else {
            continue;
        };
        let begruendung = spalten[4..].join(" | ");
        let ohne_sterne = begruendung.replace("**", "");
        zeilen.push(Zeile {
            kanka: nummer,
            name: spalten[0].replace("**", "").trim().to_string(),
            stand: spalten[2].replace("**", "").trim().to_string(),
            grundlage: spalten[3].replace("**", "").trim().to_string(),
            abgeschlossen: begruendung.to_lowercase().contains("**abgeschlossen**"),
            begruendung: ohne_sterne.trim().to_string(),
        });
    }
    zeilen
}

impl Wiki<'_> {
    /// Liest eine Weltdaten-Datei und zeigt, was sie ändern würde. Ändert nichts.
    pub fn pruefe_weltdaten(&self, text: &str) -> Weltdatenplan {
        let mut plan = Weltdatenplan::default();
        let mut je_nummer: BTreeMap<u64, Zeile> = BTreeMap::new();
        for z in lies_zeilen(text) {
            let nummer = z.kanka;
            if je_nummer.insert(nummer, z).is_some() {
                plan.doppelt.push(nummer);
            }
        }
        for (nummer, z) in je_nummer {
            if z.stand.is_empty() {
                continue;
            }
            let Ok(kennung) = Kennung::parse(&format!("kanka{nummer}")) else {
                plan.ohne_artikel.push((nummer, z.name));
                continue;
            };
            let Some(e) = self.verzeichnis.finde(&kennung) else {
                plan.ohne_artikel.push((nummer, z.name));
                continue;
            };
            let Ok(artikel) = self.verzeichnis.lies(&kennung) else { continue };
            if !self.aufbau.staende.contains(&z.stand) && !plan.neue_staende.contains(&z.stand) {
                plan.neue_staende.push(z.stand.clone());
            }
            plan.uebernahmen.push(Weltuebernahme {
                kennung: kennung.als_str().to_string(),
                titel: e.titel.clone(),
                name_passt: super::verlinkung::gleicher_name(&z.name, &e.titel),
                name: z.name,
                stand: z.stand,
                alt_stand: artikel.kopf.stand.clone(),
                abgeschlossen: z.abgeschlossen,
                pruefen: z.grundlage.eq_ignore_ascii_case("Prüfen"),
                grundlage: z.grundlage,
                begruendung: z.begruendung,
                alt_schlagworte: artikel.kopf.schlagworte.clone(),
                alt_fest: artikel.kopf.schlagworte_fest,
            });
        }
        plan.doppelt.sort_unstable();
        plan.doppelt.dedup();
        plan
    }
}

/// Schreibt Stand und Schlagwort in die Artikel, oder mit `zurueck` den
/// bisherigen Stand wieder hinein. Der Änderungszeitpunkt bleibt.
pub fn uebernimm_weltdaten(verzeichnis: &Verzeichnis, liste: &[Weltuebernahme], zurueck: bool) -> Ergebnis<usize> {
    let mut anzahl = 0;
    for u in liste {
        let kennung = Kennung::parse(&u.kennung)?;
        let Some(datei) = verzeichnis.datei(&kennung) else { continue };
        let mut artikel = Artikel::lies_datei(&datei)?;
        // Wurde der Stand seither von Hand geändert, nimmt Rückgängig ihn nicht zurück.
        if zurueck && artikel.kopf.stand.as_deref() != Some(u.stand.as_str()) {
            continue;
        }
        let (stand, worte, fest) = if zurueck {
            (u.alt_stand.clone(), u.alt_schlagworte.clone(), u.alt_fest)
        } else if u.abgeschlossen && !artikel.kopf.schlagworte.iter().any(|w| w.eq_ignore_ascii_case(ABGESCHLOSSEN)) {
            // Festgeschrieben, damit das automatische Erzeugen es nicht wieder entfernt.
            let mut worte = artikel.kopf.schlagworte.clone();
            worte.push(ABGESCHLOSSEN.to_string());
            (Some(u.stand.clone()), worte, true)
        } else {
            (Some(u.stand.clone()), artikel.kopf.schlagworte.clone(), artikel.kopf.schlagworte_fest)
        };
        if artikel.kopf.stand == stand && artikel.kopf.schlagworte == worte && artikel.kopf.schlagworte_fest == fest {
            continue;
        }
        artikel.kopf.stand = stand;
        artikel.kopf.schlagworte = worte;
        artikel.kopf.schlagworte_fest = fest;
        artikel.raeume_auf();
        ablage::schreibe_atomar(&datei, artikel.schreibe()?.as_bytes())?;
        anzahl += 1;
    }
    Ok(anzahl)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_nur_tabellenzeilen_mit_kanka_nummer() {
        let text = "# Weltdaten\n\n| Bereich | [Altstand](#altstand) |\n| --- | --- |\n\
            | Aki Ana | [8836778](https://app.kanka.io/w/1/entities/8836778) | 1227 | Direkt | Tod 1227 · **abgeschlossen** |\n\
            | **Leandro** | [6933389](https://x) | Altstand | Prüfen | Lebt · Tod 1227 |\n\
            | kaputt | [abc](https://x) | 1252 | Direkt | x |\n\
            | Charaktere | [98](#charaktere-altstand) | [253](#charaktere-1252) | x | y |\n";
        let z = lies_zeilen(text);
        assert_eq!(z.len(), 2);
        assert_eq!((z[0].kanka, z[0].stand.as_str(), z[0].abgeschlossen), (8836778, "1227", true));
        assert_eq!(z[0].begruendung, "Tod 1227 · abgeschlossen");
        assert_eq!((z[1].name.as_str(), z[1].grundlage.as_str(), z[1].abgeschlossen), ("Leandro", "Prüfen", false));
    }
}
