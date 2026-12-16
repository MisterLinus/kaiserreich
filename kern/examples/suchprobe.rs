//! Probe der Suche in einer Kopie: `suchprobe <Datenordner> <Suchtext>`.
//! Liest nur.

use std::path::PathBuf;

use kaiserreich_kern::datenordner::{Art, Datenordner};
use kaiserreich_kern::wiki::suche::{Suchanfrage, Umfang};
use kaiserreich_kern::wiki::{Verzeichnis, Wiki};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [ordner, text] = args.as_slice() else {
        eprintln!("Aufruf: suchprobe <Datenordner> <Suchtext>");
        std::process::exit(2);
    };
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
        let s = w.suche(&Suchanfrage { text: text.clone(), umfang: Umfang::NurTitel, anzahl: 12, ..Default::default() });
        println!("{} Treffer", s.gesamt);
        for t in s.treffer {
            println!("  {} ({})", t.artikel.titel, t.artikel.kennung);
        }
    }
}
