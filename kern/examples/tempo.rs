//! Tempo-Messung des Wikis an einem Probe-Datenordner.
//!
//! ```text
//! cargo run -p kaiserreich-kern --release --example tempo -- <Datenordner>
//! ```
//!
//! Misst für jede Welt im Datenordner, wie lange das erste Einlesen, jede
//! spätere Anfrage, die Übersicht, Listen, Artikel, die Suche und das Lesen
//! der Bilder dauern. Gelesen wird nur; der Ordner sollte trotzdem eine Kopie
//! sein, nie der echte Datenordner.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use kaiserreich_kern::datenordner::{Art, Datenordner};
use kaiserreich_kern::wiki::suche::Suchanfrage;
use kaiserreich_kern::wiki::{Listenanfrage, Verzeichnis, Wiki};

fn ms(d: Duration) -> String {
    format!("{:.1} ms", d.as_secs_f64() * 1000.0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [ordner] = args.as_slice() else {
        eprintln!("Aufruf: tempo <Datenordner>");
        std::process::exit(2);
    };
    let daten = Datenordner::neu(PathBuf::from(ordner));
    for eintrag in daten.arbeitsbereiche().expect("Datenordner lesbar") {
        let Ok(bereich) = eintrag.ergebnis else { continue };
        if bereich.angaben.art != Art::Welt {
            continue;
        }
        println!("Welt „{}“", bereich.angaben.name);
        let einst = bereich.angaben.einstellungen.wiki.clone().bereinigt();
        let aufbau = bereich.aufbau().expect("Aufbau lesbar");
        let medien = bereich.medien_ordner();

        let mut v = Verzeichnis::neu(bereich.artikel_ordner());
        let t = Instant::now();
        v.aktualisiere().expect("Verzeichnis lesbar");
        println!("  Erstes Einlesen von {} Artikeln: {}", v.anzahl(), ms(t.elapsed()));
        let t = Instant::now();
        for _ in 0..10 {
            v.aktualisiere().expect("Verzeichnis lesbar");
        }
        println!("  Abgleich vor jeder Anfrage: {}", ms(t.elapsed() / 10));

        let w = Wiki::neu(&v, &aufbau, &medien);
        let t = Instant::now();
        let u = w.uebersicht(&einst);
        println!("  Übersicht ({} Kategorien): {}", u.kategorien.len(), ms(t.elapsed()));

        // Schritt 13: Statistik-Seite, Spielleitung und Spieler.
        let standard = w.standardkalender(&einst);
        let t = Instant::now();
        let st = w.statistik(true, standard.as_ref());
        println!("  Statistik der Spielleitung ({} Artikel, {} Wörter): {}", st.artikel, st.woerter, ms(t.elapsed()));
        let spieler = v.fuer(&kaiserreich_kern::sicht::Betrachter::Spieler { konto: kaiserreich_kern::kennung::Kennung::neu(), gruppen: Vec::new() });
        let ws = Wiki::neu(&spieler, &aufbau, &medien);
        let t = Instant::now();
        let st = ws.statistik(false, standard.as_ref());
        println!("  Statistik eines Spielers ({} Artikel): {} (ohne Sicht bauen)", st.artikel, ms(t.elapsed()));

        let groesste = u.kategorien.iter().max_by_key(|k| k.anzahl).expect("eine Kategorie");
        let t = Instant::now();
        let anfrage = Listenanfrage { kategorie: groesste.kennung.clone(), unter: None, merkmale: Default::default(), sortierung: Default::default(), seite: 1, je_seite: 15 };
        let l = w.liste(&anfrage);
        println!("  Liste „{}“ ({} Artikel), erste Seite: {}", groesste.name, groesste.anzahl, ms(t.elapsed()));
        drop(l);

        let kennungen: Vec<_> = v.eintraege().map(|e| e.kennung.clone()).collect();
        let mut laengste = (Duration::ZERO, String::new());
        let t = Instant::now();
        for k in &kennungen {
            let s = Instant::now();
            let a = w.ansicht(&k.to_string(), &einst).expect("Artikel lesbar");
            let _ = w.erwaehnungen(k);
            if s.elapsed() > laengste.0 {
                laengste = (s.elapsed(), a.titel);
            }
        }
        println!(
            "  Artikel mit Erwähnungen, alle {}: im Mittel {}, am längsten {} („{}“)",
            kennungen.len(),
            ms(t.elapsed() / kennungen.len().max(1) as u32),
            ms(laengste.0),
            laengste.1
        );

        for text in ["Kaiser", "Drache", "a"] {
            let t = Instant::now();
            let s = w.suche(&Suchanfrage { text: text.into(), ..Default::default() });
            println!("  Suche „{text}“: {} Treffer in {}", s.gesamt, ms(t.elapsed()));
        }

        let t = Instant::now();
        let bilder = w.bilder();
        println!("  Bilderliste ({}): {}", bilder.len(), ms(t.elapsed()));
        let t = Instant::now();
        let mut bytes = 0u64;
        let mut groesstes = 0u64;
        let mut zahl = 0;
        for e in v.eintraege() {
            if let Some(b) = &e.bild
                && let Ok(inhalt) = std::fs::read(medien.join(b))
            {
                bytes += inhalt.len() as u64;
                groesstes = groesstes.max(inhalt.len() as u64);
                zahl += 1;
            }
        }
        let dauer = t.elapsed();
        println!(
            "  Alle {zahl} Artikelbilder gelesen: {:.0} MB in {:.1} s ({:.0} MB/s), größtes {:.1} MB, im Mittel {}",
            bytes as f64 / 1e6,
            dauer.as_secs_f64(),
            bytes as f64 / 1e6 / dauer.as_secs_f64(),
            groesstes as f64 / 1e6,
            ms(dauer / zahl.max(1))
        );
    }
}
