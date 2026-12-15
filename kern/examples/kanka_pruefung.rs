//! Prüflauf über einen Kanka-Export (Phase 2, Schritt 1).
//!
//! Aufruf:
//!   cargo run -p kaiserreich-kern --example kanka_pruefung -- <Export> <Bericht.md> [Zuordnung.toml] [Aufbau.toml]
//!
//! Der Export wird nur gelesen. Der Bericht darf nicht im Exportordner
//! liegen. Die Zuordnung (Kanka-Typ zu Kategorie) liegt außerhalb des
//! Repositorys, weil sie Namen aus der Welt enthält.

use std::path::PathBuf;

use kaiserreich_kern::aufbau::Aufbau;
use kaiserreich_kern::kanka::Export;
use kaiserreich_kern::kanka::pruefung::{Zuordnung, pruefe};

fn main() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let (Some(export), Some(ziel)) = (args.first(), args.get(1)) else {
        eprintln!("Aufruf: kanka_pruefung <Export> <Bericht.md> [Zuordnung.toml] [Aufbau.toml]");
        std::process::exit(2);
    };
    let export = export.canonicalize().expect("Exportordner nicht gefunden");
    // Windows liefert lange Pfade mit dem Vorsatz \\?\, der im Bericht nur stört.
    let export = PathBuf::from(export.to_string_lossy().trim_start_matches(r"\\?\").to_string());
    let ziel_ordner = ziel.parent().map(|p| p.canonicalize().expect("Zielordner nicht gefunden")).unwrap_or_default();
    if ziel_ordner.starts_with(&export) {
        eprintln!("Der Bericht darf nicht in den Exportordner geschrieben werden.");
        std::process::exit(2);
    }
    let zuordnung = match args.get(2) {
        Some(datei) => Zuordnung::aus_toml(&std::fs::read_to_string(datei).expect("Zuordnung nicht lesbar")).expect("Zuordnung ist kein gültiges TOML"),
        None => Zuordnung::default(),
    };
    let aufbau = args.get(3).map(|datei| Aufbau::aus_toml(&std::fs::read_to_string(datei).expect("Aufbau nicht lesbar")).unwrap_or_else(|e| panic!("{e}")));
    let beginn = std::time::Instant::now();
    let gelesen = Export::lies(&export).unwrap_or_else(|e| panic!("{e}"));
    let bericht = pruefe(&gelesen, &zuordnung, aufbau.as_ref());
    std::fs::write(ziel, bericht.markdown()).expect("Bericht ließ sich nicht schreiben");
    let gesamt: usize = bericht.module.iter().map(|m| m.eintraege).sum();
    println!("{gesamt} Einträge geprüft in {:.1} s, Bericht: {}", beginn.elapsed().as_secs_f64(), ziel.display());
}
