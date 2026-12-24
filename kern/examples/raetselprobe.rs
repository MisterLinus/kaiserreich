//! Zählt an einer Kopie eines Datenordners, wie viele Artikel für das
//! Kaiserle (0.4.6) in Frage kommen. Liest nur.
//!
//! ```text
//! cargo run -p kaiserreich-kern --release --example raetselprobe -- <Kopie des Datenordners>
//! ```

use std::collections::BTreeMap;

use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::raetsel::{self, Raetselplan};
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::wiki::Verzeichnis;

fn main() {
    let daten = Datenordner::neu(std::path::Path::new(&std::env::args().nth(1).expect("Kopie des Datenordners")));
    for eintrag in daten.arbeitsbereiche().expect("Bereiche lesbar") {
        let b = eintrag.ergebnis.expect("Bereich lesbar");
        let mut v = Verzeichnis::neu(b.artikel_ordner());
        v.aktualisiere().expect("Verzeichnis lesbar");
        let t = std::time::Instant::now();
        let bestand = raetsel::bestand(&v, &v.fuer(&Betrachter::Zuschauer), &b.aufbau().expect("Aufbau lesbar"));
        println!("{}: {:?}", b.angaben.name, t.elapsed());
        for (art, alle) in &bestand {
            let gut: Vec<_> = alle.values().filter(|k| k.geeignet).map(|k| &k.werte).collect();
            let mut je: BTreeMap<&str, usize> = BTreeMap::new();
            gut.iter().for_each(|w| *je.entry(&w.typ).or_default() += 1);
            let mit = |f: fn(&raetsel::Werte) -> bool| gut.iter().filter(|w| f(w)).count();
            println!("  {}: {} geeignet von {} offenen, {je:?}", art.wort(), gut.len(), alle.len());
            println!("    mit Status {}, mit Volk/Land {}, mit Art {}, ohne Verlinkung {}", mit(|w| w.status.is_some()), mit(|w| !w.zugehoerig.is_empty()), mit(|w| w.art.is_some()), mit(|w| w.verlinkungen == 0));
        }
        let mut p = Raetselplan::default();
        p.pflege(&bestand, &raetsel::Tipplage::default(), "2026-12-22");
        println!("  Fassung für Spieler: {} Bytes", p.fassung(&bestand).als_datei().len());
    }
}
