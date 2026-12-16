//! Probe für einen wiederholten Kanka-Import.
//!
//! ```text
//! cargo run -p kaiserreich-kern --release --example kanka_wiederholung -- <alter Export> <neuer Export> <Testordner> <aufbau.toml> <zuordnung.toml>
//! ```
//!
//! Legt im Testordner einen Datenordner an, liest erst den alten Export ein
//! und dann den neuen, so wie es bei Linus geschieht, wenn er nach einiger
//! Zeit einen frischen Export holt. Danach wird jeder zweite Prüffall
//! übernommen und jeder andere behalten, und der neue Export ein zweites Mal
//! gelesen: Dann darf nichts mehr zur Prüfung stehen. Beide Exporte werden
//! nur gelesen; der Testordner muss leer sein oder fehlen.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use kaiserreich_kern::aufbau::Aufbau;
use kaiserreich_kern::datenordner::{Art, Datenordner};
use kaiserreich_kern::kanka::Export;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [alt, neu, ziel, aufbau, zuordnung] = args.as_slice() else {
        eprintln!("Aufruf: kanka_wiederholung <alter Export> <neuer Export> <Testordner> <aufbau.toml> <zuordnung.toml>");
        std::process::exit(2);
    };
    let ziel = PathBuf::from(ziel);
    if std::fs::read_dir(&ziel).is_ok_and(|mut d| d.next().is_some()) {
        eprintln!("Der Testordner {} ist nicht leer.", ziel.display());
        std::process::exit(2);
    }
    let daten = Datenordner::neu(&ziel);
    let bereich = daten.lege_arbeitsbereich_an("Wiederholung", Art::Welt).expect("Arbeitsbereich angelegt");
    let aufbau = Aufbau::aus_toml(&std::fs::read_to_string(aufbau).expect("Aufbau lesbar")).expect("Aufbau gültig");
    bereich.speichere_aufbau(&aufbau).expect("Aufbau gespeichert");
    bereich.speichere_kanka_zuordnung(&std::fs::read_to_string(zuordnung).expect("Zuordnung lesbar")).expect("Zuordnung gültig");

    let lauf = |name: &str, pfad: &str| {
        let t = Instant::now();
        let export = Export::lies(&PathBuf::from(pfad)).expect("Export lesbar");
        let e = bereich.importiere_kanka(&export, &AtomicBool::new(false), &mut |_, _, _| {}).expect("Import gelungen");
        println!(
            "{name}: {} Einträge, {:.1} s, neu {}, unverändert {}, geändert {}, entfernt {}, nicht übernommen {}, Bilder kopiert {} (schon da {}), Handarbeit {}",
            export.eintraege.len(),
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
    };

    lauf("Alter Export", alt);
    lauf("Neuer Export", neu);

    let liste = bereich.kanka_pruefliste().expect("Prüfliste lesbar");
    let mut je_art: BTreeMap<String, usize> = BTreeMap::new();
    for f in &liste {
        *je_art.entry(format!("{:?} in {}", f.art, f.kategorie)).or_default() += 1;
    }
    println!("Prüfliste: {} Punkte", liste.len());
    for (art, zahl) in &je_art {
        println!("  {art}: {zahl}");
    }
    for f in liste.iter().take(15) {
        let v = bereich.kanka_vergleich(&f.kennung).expect("Vergleich lesbar");
        println!("  - {:?} „{}“ ({}): alt {} Zeichen, neu {} Zeichen", f.art, f.titel, f.kategorie, v.alt.map_or(0, |t| t.len()), v.neu.map_or(0, |t| t.len()));
    }

    for (i, f) in liste.iter().enumerate() {
        bereich.kanka_entscheide(&f.kennung, i % 2 == 0).expect("Entscheidung gespeichert");
    }
    println!("Entschieden: {} übernommen, {} behalten", liste.len().div_ceil(2), liste.len() / 2);
    lauf("Neuer Export noch einmal", neu);
    println!("Prüfliste danach: {} Punkte", bereich.kanka_pruefliste().expect("Prüfliste lesbar").len());
}
