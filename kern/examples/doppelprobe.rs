//! Doppelprobe: sucht mögliche Doppelartikel, führt die ersten zusammen und
//! nimmt alles wieder zurück. NUR an einer Kopie benutzen, sie wird beschrieben.
//!
//! `cargo run --release -p kaiserreich-kern --example doppelprobe -- <Arbeitsbereich> [Anzahl]`

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use kaiserreich_kern::datenordner::Arbeitsbereich;
use kaiserreich_kern::wiki::zusammenfuehren::{Auftrag, Grund, nimm_zurueck};
use kaiserreich_kern::wiki::{Verzeichnis, Wiki};

fn dateien(ordner: &Path, aus: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for e in std::fs::read_dir(ordner).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            if p.file_name().is_none_or(|n| n != "papierkorb" && n != "medien") {
                dateien(&p, aus);
            }
        } else {
            aus.insert(p.clone(), std::fs::read(&p).unwrap());
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let ordner = PathBuf::from(args.next().expect("Ordner der Kopie fehlt"));
    let anzahl: usize = args.next().map_or(20, |n| n.parse().expect("Anzahl ist keine Zahl"));
    let bereich = Arbeitsbereich::lies(&ordner).expect("Arbeitsbereich nicht lesbar");
    let (aufbau, medien) = (bereich.aufbau().unwrap(), bereich.medien_ordner());
    let mut v = Verzeichnis::neu(bereich.artikel_ordner());
    v.aktualisiere().unwrap();
    let start = Instant::now();
    let paare = Wiki::neu(&v, &aufbau, &medien).moegliche_doppel(&[]);
    println!("{} Artikel, {} Paare in {:.0?}", v.anzahl(), paare.len(), start.elapsed());
    for g in [Grund::GleicherName, Grund::WeitererName, Grund::AehnlicherName] {
        println!("  {g:?}: {}", paare.iter().filter(|p| p.grund == g).count());
    }
    for p in &paare {
        println!("    {:?} | {} ({}) | {} ({})", p.grund, p.a.titel, p.a.kategorie, p.b.titel, p.b.kategorie);
    }
    let mut vorher = BTreeMap::new();
    dateien(&ordner, &mut vorher);
    let mut wege = Vec::new();
    for p in &paare {
        if wege.len() == anzahl {
            break;
        }
        // Ein Artikel kann in mehreren Paaren stehen und ist dann schon fort.
        let echt = |k: &str| v.finde_str(k).is_some_and(|e| e.kennung.als_str() == k);
        if !echt(&p.a.kennung) || !echt(&p.b.kennung) {
            continue;
        }
        let auftrag = Auftrag { bleibt: p.a.kennung.clone(), weg: p.b.kennung.clone(), wahl: BTreeMap::new() };
        let w = Wiki::neu(&v, &aufbau, &medien).mit_papierkorb(bereich.papierkorb());
        let start = Instant::now();
        let schau = w.zusammenfuehren_vorschau(&bereich, &auftrag).unwrap();
        let t = start.elapsed();
        if let Some(h) = schau.hindernis {
            println!("übersprungen: {} ({h})", p.a.titel);
            continue;
        }
        let start = Instant::now();
        let r = w.fuehre_zusammen(&bereich, &auftrag).unwrap();
        println!("zusammengeführt, {} andere Artikel, Vorschau {t:.0?}, Schritt {:.0?}", schau.betroffen, start.elapsed());
        wege.push(r);
        v.aktualisiere().unwrap();
    }
    let leer = v.eintraege().flat_map(|e| e.verweise.iter()).filter(|x| wege.iter().any(|r| r.weg == x.ziel.als_str()) && v.finde(&x.ziel).is_none()).count();
    println!("{} Paare zusammengeführt, {leer} Verweise ins Leere", wege.len());
    for r in wege.iter().rev() {
        nimm_zurueck(&bereich, r).unwrap();
    }
    let mut nachher = BTreeMap::new();
    dateien(&ordner, &mut nachher);
    println!("nach dem Zurücknehmen alles wie vorher: {}", vorher == nachher);
}
