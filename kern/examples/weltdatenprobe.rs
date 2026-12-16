//! Vorschau der Weltdaten an einer Kopie: `weltdatenprobe <Datenordner> <Datei.md>`.
//! Liest nur.

use std::path::PathBuf;

use kaiserreich_kern::datenordner::{Art, Datenordner};
use kaiserreich_kern::wiki::{Verzeichnis, Wiki};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [ordner, datei] = args.as_slice() else {
        eprintln!("Aufruf: weltdatenprobe <Datenordner> <Datei.md>");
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
        let plan = w.pruefe_weltdaten(&text);
        let anders = plan.uebernahmen.iter().filter(|u| u.alt_stand.as_deref() != Some(u.stand.as_str())).count();
        println!(
            "{} Artikel, davon {} mit anderem Stand, {} abgeschlossen, {} zu prüfen, {} Namen weichen ab",
            plan.uebernahmen.len(),
            anders,
            plan.uebernahmen.iter().filter(|u| u.abgeschlossen).count(),
            plan.uebernahmen.iter().filter(|u| u.pruefen).count(),
            plan.uebernahmen.iter().filter(|u| !u.name_passt).count()
        );
        println!("Ohne Artikel: {:?}", plan.ohne_artikel);
        println!("Neue Stände: {:?}", plan.neue_staende);
        println!("Doppelt: {:?}", plan.doppelt);
        for u in plan.uebernahmen.iter().filter(|u| !u.name_passt).take(10) {
            println!("  Name: {} / Titel: {}", u.name, u.titel);
        }
    }
}
