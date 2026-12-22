//! Sucht Bilddoppel in einem Arbeitsbereich. Liest nur.
//! `cargo run --release -p kaiserreich-kern --example bilddoppelprobe -- <Arbeitsbereich>`

use kaiserreich_kern::datenordner::Arbeitsbereich;
use kaiserreich_kern::wiki::{Verzeichnis, Wiki};

fn main() {
    let ordner = std::path::PathBuf::from(std::env::args().nth(1).expect("Ordner fehlt"));
    let bereich = Arbeitsbereich::lies(&ordner).expect("Arbeitsbereich nicht lesbar");
    let (aufbau, medien) = (bereich.aufbau().unwrap(), bereich.medien_ordner());
    let mut v = Verzeichnis::neu(bereich.artikel_ordner());
    v.aktualisiere().unwrap();
    let w = Wiki::neu(&v, &aufbau, &medien);
    let start = std::time::Instant::now();
    let funde = w.bilddoppel(&bereich, None).unwrap();
    println!("{} Doppel, {} MB, {:.1?}", funde.len(), funde.iter().map(|d| d.groesse).sum::<u64>() / 1_000_000, start.elapsed());
    let u = w.bildverwendungen(&bereich.ordner).unwrap();
    println!("{} Bilder, {} benutzt, {} unbenutzt", u.bilder, u.benutzt.len(), u.unbenutzt.len());
    let benutzt: Vec<&str> = u.benutzt.iter().map(|b| b.bild.as_str()).collect();
    println!("davon laut Bildverwendungen benutzt: {}", funde.iter().filter(|d| benutzt.contains(&d.bild.as_str())).count());
}
