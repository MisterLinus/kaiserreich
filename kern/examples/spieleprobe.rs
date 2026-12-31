//! Zählt an einer Kopie eines Datenordners, ob es für die Spiele (0.6.24)
//! genug Artikel, Jahre und Bilder gibt. Liest nur und nennt nur Zahlen.
//!
//! ```text
//! cargo run -p kaiserreich-kern --release --example spieleprobe -- <Kopie des Datenordners>
//! ```

use std::collections::{BTreeMap, BTreeSet};

use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::raetsel::Raetselplan;
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::spiele::{Gruppe, Spieleplan, stoff};
use kaiserreich_kern::wiki::{Verzeichnis, Wiki};

fn main() {
    let daten = Datenordner::neu(std::path::Path::new(&std::env::args().nth(1).expect("Kopie des Datenordners")));
    for eintrag in daten.arbeitsbereiche().expect("Bereiche lesbar") {
        let b = eintrag.ergebnis.expect("Bereich lesbar");
        let aufbau = b.aufbau().expect("Aufbau lesbar");
        let mut v = Verzeichnis::neu(b.artikel_ordner());
        v.aktualisiere().expect("Verzeichnis lesbar");
        let offen = v.fuer(&Betrachter::Zuschauer);
        let medien = b.medien_ordner();
        let wiki = Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&b.angaben.einstellungen.wiki);
        let t = std::time::Instant::now();
        let s = stoff(&wiki, &offen, &aufbau);
        println!("{}: {} von {} Artikeln sehen alle, gelesen in {:?}", b.angaben.name, s.len(), v.eintraege().count(), t.elapsed());
        for g in Gruppe::ALLE {
            let da: Vec<_> = s.values().filter(|x| x.gruppe == Some(g)).collect();
            let mit = |f: fn(&&&kaiserreich_kern::spiele::Stueck) -> bool| da.iter().filter(f).count();
            println!(
                "  {}: {}, mit Text {}, mit Erwähnung {}, Beginn {}, Ende {}, Bild {}",
                g.wort(),
                da.len(),
                mit(|x| x.woerter > 0),
                mit(|x| x.erwaehnungen > 0),
                mit(|x| x.beginn.is_some()),
                mit(|x| x.ende.is_some()),
                mit(|x| x.bild)
            );
        }
        // Liegt jedes Bild auch da?
        let bilder: BTreeSet<_> = offen.eintraege().filter_map(|e| wiki.bildpfad(&e.bild)).collect();
        println!("  Bilder: {} verschiedene, davon fehlt {}", bilder.len(), bilder.iter().filter(|p| !std::path::Path::new(p).is_file()).count());

        let mut p = Spieleplan::default();
        let t = std::time::Instant::now();
        p.pflege(&s, &Raetselplan::default(), "2026-12-31");
        let mut themen: BTreeMap<&str, usize> = BTreeMap::new();
        p.tage.values().filter_map(|t| t.hoeher.as_ref()).for_each(|h| *themen.entry(&h.thema).or_default() += 1);
        println!("  Plan für {} Tage in {:?}: ohne Höher oder Tiefer {}, mit weniger als drei Bildern {}", p.tage.len(), t.elapsed(), p.tage.values().filter(|t| t.hoeher.is_none()).count(), p.tage.values().filter(|t| t.raten.len() < 3).count());
        println!("  {} Vergleiche kommen vor: {themen:?}", themen.len());
        let f = p.fassung(&s, &BTreeSet::new(), "2026-12-31", None);
        let mut je: BTreeMap<String, usize> = BTreeMap::new();
        f.karten.iter().for_each(|k| *je.entry(format!("{:?}", k.art)).or_default() += 1);
        println!("  Zeitstrahl: {} Karten {je:?}, {} verschiedene Jahre", f.karten.len(), f.karten.iter().map(|k| k.jahr).collect::<BTreeSet<_>>().len());
        println!("  Fassung für Spieler: {} Bytes", f.als_datei().len());
    }
}
