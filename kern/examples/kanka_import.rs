//! Probelauf des Kanka-Imports in einen eigenen Testordner.
//!
//! ```text
//! cargo run -p kaiserreich-kern --release --example kanka_import -- <Export> <Testordner> <aufbau.toml> <zuordnung.toml>
//! ```
//!
//! Legt im Testordner einen Datenordner mit dem Arbeitsbereich „Probelauf“
//! an, liest den Export zweimal ein und meldet beide Male, was geschah. Der
//! zweite Lauf muss alles als unverändert erkennen. Der Export wird nur
//! gelesen; der Testordner muss leer sein oder fehlen.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use kaiserreich_kern::aufbau::Aufbau;
use kaiserreich_kern::datenordner::{Art, Datenordner};
use kaiserreich_kern::kanka::Export;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [export, ziel, aufbau, zuordnung] = args.as_slice() else {
        eprintln!("Aufruf: kanka_import <Export> <Testordner> <aufbau.toml> <zuordnung.toml>");
        std::process::exit(2);
    };
    let ziel = PathBuf::from(ziel);
    if std::fs::read_dir(&ziel).is_ok_and(|mut d| d.next().is_some()) {
        eprintln!("Der Testordner {} ist nicht leer.", ziel.display());
        std::process::exit(2);
    }
    let start = Instant::now();
    let export = Export::lies(&PathBuf::from(export)).expect("Export lesbar");
    println!("Export gelesen: {} Einträge in {:.1} s", export.eintraege.len(), start.elapsed().as_secs_f64());

    let daten = Datenordner::neu(&ziel);
    let bereich = daten.lege_arbeitsbereich_an("Probelauf", Art::Welt).expect("Arbeitsbereich angelegt");
    let aufbau = Aufbau::aus_toml(&std::fs::read_to_string(aufbau).expect("Aufbau lesbar")).expect("Aufbau gültig");
    bereich.speichere_aufbau(&aufbau).expect("Aufbau gespeichert");
    bereich.speichere_kanka_zuordnung(&std::fs::read_to_string(zuordnung).expect("Zuordnung lesbar")).expect("Zuordnung gültig");

    for lauf in 1..=2 {
        let t = Instant::now();
        let e = bereich.importiere_kanka(&export, &AtomicBool::new(false), &mut |_, _, _| {}).expect("Import gelungen");
        println!(
            "Lauf {lauf}: {:.1} s, neu {}, unverändert {}, geändert {}, entfernt {}, nicht übernommen {}, Bilder kopiert {} (schon da {}), Handarbeit {}",
            t.elapsed().as_secs_f64(),
            e.neu,
            e.unveraendert,
            e.geaendert,
            e.entfernt,
            e.uebersprungen,
            e.bilder_kopiert,
            e.bilder_vorhanden,
            e.handarbeit
        );
        println!("  Bericht: {}", e.bericht.display());
    }
}
