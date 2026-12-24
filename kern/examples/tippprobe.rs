//! Liest an einer Kopie eines Datenordners eine Tippdatei für Kaiserle ein
//! (0.5.5), schreibt daneben die Wiki-Texte, entfernt sie wieder und nennt
//! nur Anzahlen. Schreibt in die Kopie.
//!
//! ```text
//! cargo run -p kaiserreich-kern --release --example tippprobe -- <Kopie des Datenordners> <Tippdatei>
//! ```

use std::path::Path;
use std::time::Instant;

use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::raetsel::{self, Raetselplan, Tippdatei};
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::wiki::Verzeichnis;
use kaiserreich_kern::wikitexte;

fn main() {
    let mut args = std::env::args().skip(1);
    let (kopie, datei) = (args.next().expect("Kopie des Datenordners"), args.next().expect("Tippdatei"));
    let bytes = std::fs::read(datei).expect("Tippdatei lesbar");
    for eintrag in Datenordner::neu(Path::new(&kopie)).arbeitsbereiche().expect("Bereiche lesbar") {
        let b = eintrag.ergebnis.expect("Bereich lesbar");
        let mut v = Verzeichnis::neu(b.artikel_ordner());
        v.aktualisiere().expect("Verzeichnis lesbar");
        let (offen, aufbau) = (v.fuer(&Betrachter::Zuschauer), b.aufbau().expect("Aufbau lesbar"));
        let bestand = raetsel::bestand(&v, &offen, &aufbau);
        let t = Instant::now();
        let bericht = b.lies_tipps_ein(vec![Tippdatei::lies(&bytes).expect("Format stimmt")], &bestand, &v, &offen).expect("einlesbar");
        println!("Einlesen {:?}: {bericht:?}", t.elapsed());
        let t = Instant::now();
        let lage = b.tipplage(&v, &offen).expect("Lage lesbar");
        println!("Lage {:?}", t.elapsed());
        for s in lage.stand(&bestand, &Raetselplan::default()) {
            println!("  {s:?}");
        }
        let mut p = Raetselplan::default();
        p.pflege(&bestand, &lage, "2026-12-24");
        let mit = p.tage.values().flat_map(|t| t.values()).filter(|l| l.tipps.len() == 4).count();
        println!("Plan: {mit} von {} Rätseln mit vier Tipps, Fassung {} Bytes", p.tage.values().map(|t| t.len()).sum::<usize>(), p.fassung(&bestand).als_datei().len());
        let t = Instant::now();
        let texte = wikitexte::texte(&b, &v).expect("Texte lesbar");
        let mit = |wort: &str| texte.values().filter(|x| x.contains(wort)).count();
        println!("Wiki-Texte {:?}: {} von {} Artikeln, {} Bytes, geheim {}, teilweise {}, offen {}", t.elapsed(), texte.len(), v.anzahl(), texte.values().map(String::len).sum::<usize>(), mit("\ngeheim: ja\n"), mit("\ngeheim: teilweise\n"), mit("\ngeheim: nein\n"));
        let mut nochmal = Verzeichnis::neu(b.artikel_ordner());
        nochmal.aktualisiere().expect("Verzeichnis lesbar");
        let zweite = wikitexte::texte(&b, &nochmal).expect("Texte lesbar");
        println!("  beim zweiten Mal anders: {}", texte.iter().filter(|(k, x)| zweite.get(*k) != Some(x)).count());
        let ziel = wikitexte::ordner_neben(Path::new(&kopie)).expect("Platz daneben");
        let mut s = wikitexte::Schreiber::neu(&ziel, Path::new(&kopie));
        for _ in 0..2 {
            let t = Instant::now();
            println!("  Schreiben {:?} in {:?}", s.gleiche_ab(&texte, &Default::default()).expect("schreibbar"), t.elapsed());
        }
        println!("  Entfernt, Rest {}", s.entferne().expect("entfernbar"));
    }
}
