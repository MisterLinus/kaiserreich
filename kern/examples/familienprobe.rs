//! Vorschau einer Familien-Datei an einer Kopie: `familienprobe <Datenordner> <familien.jsonl>`.
//! Liest nur.

use std::path::PathBuf;

use kaiserreich_kern::datenordner::{Art, Datenordner};
use kaiserreich_kern::wiki::{Verzeichnis, Wiki};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [ordner, datei] = args.as_slice() else {
        eprintln!("Aufruf: familienprobe <Datenordner> <familien.jsonl>");
        std::process::exit(2);
    };
    let text = std::fs::read_to_string(datei).expect("Datei lesbar");
    let daten = Datenordner::neu(PathBuf::from(ordner));
    for eintrag in daten.arbeitsbereiche().expect("Datenordner lesbar") {
        let Ok(bereich) = eintrag.ergebnis else { continue };
        if bereich.angaben.art != Art::Welt {
            continue;
        }
        let aufbau = bereich.aufbau().expect("Aufbau lesbar");
        let medien = bereich.medien_ordner();
        let mut v = Verzeichnis::neu(bereich.artikel_ordner());
        v.aktualisiere().expect("Verzeichnis lesbar");
        let w = Wiki::neu(&v, &aufbau, &medien);
        let plan = w.pruefe_familien(&text);
        println!(
            "{} Personen, {} ohne Artikel, {} fehlerhaft, {} doppelt, {} neue Linien, {} unsicher, {} Namen weichen ab",
            plan.personen.len(),
            plan.ohne_artikel.len(),
            plan.fehlerhaft.len(),
            plan.doppelt.len(),
            plan.neue_linien,
            plan.personen.iter().filter(|p| !p.sicher).count(),
            plan.personen.iter().filter(|p| !p.name_passt).count()
        );
        for b in &plan.baeume {
            println!("Baum {}: Artikel {:?}, vorhanden {:?}, {} Personen, {} Platzhalter", b.familie, b.artikel, b.vorhanden, b.personen, b.platzhalter);
        }
        for p in plan.personen.iter().filter(|p| !p.name_passt) {
            println!("  Name: {} ≠ {}", p.name, p.titel);
        }
        for f in &plan.fehlerhaft {
            println!("  {f}");
        }
    }
}
