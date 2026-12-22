//! Probelauf des KI-Exports (0.4.5) an einer Kopie eines Datenordners:
//! jeder Artikel mit und ohne Geheimes. Meldet Kennungen und geheime
//! Stellen, die ohne Haken im Text stünden. Liest nur, und speichert die
//! Einstellungen einmal unverändert zurück.
//!
//! ```text
//! cargo run -p kaiserreich-kern --release --example kiprobe -- <Kopie des Datenordners>
//! ```

use std::collections::HashSet;
use std::time::Instant;

use kaiserreich_kern::artikel::Hauptteil;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::sicht::{Betrachter, Sicht};
use kaiserreich_kern::wiki::kiexport::KiTeil;
use kaiserreich_kern::wiki::{Verzeichnis, Wiki};

fn main() {
    let daten = Datenordner::neu(std::path::Path::new(&std::env::args().nth(1).expect("Kopie des Datenordners")));
    let e = daten.lies_einstellungen().expect("Einstellungen lesbar");
    daten.speichere_einstellungen(&e).expect("Einstellungen gespeichert");
    for eintrag in daten.arbeitsbereiche().expect("Bereiche lesbar") {
        let b = eintrag.ergebnis.expect("Bereich lesbar");
        let mut v = Verzeichnis::neu(b.artikel_ordner());
        v.aktualisiere().expect("Verzeichnis lesbar");
        let (aufbau, medien) = (b.aufbau().expect("Aufbau lesbar"), b.medien_ordner());
        let einst = b.angaben.einstellungen.wiki.clone();
        let t = Instant::now();
        let sicht = v.fuer(&Betrachter::Zuschauer);
        let bis_sicht = t.elapsed();
        let (voll, offen) = (Wiki::neu(&v, &aufbau, &medien), Wiki::neu(&sicht, &aufbau, &medien));
        let kennungen: HashSet<String> = v.eintraege().map(|e| e.kennung.als_str().to_string()).collect();
        let (mut offene, mut ganz_geheim, mut mit_geheimem, mut lecks, mut technisch, mut groesste) = (0, 0, 0, 0, 0, 0);
        let mut langsamster = 0.0f64;
        for k in &kennungen {
            let t = Instant::now();
            let haupt = Hauptteil::von(&v.lies(&kaiserreich_kern::kennung::Kennung::parse(k).unwrap()).unwrap());
            // Hauptartikel und Beiträge hintereinander, wie bis 0.4.5.
            let beide = |w: &Wiki| {
                let a = w.ki_export(k, &einst, KiTeil::Artikel, &haupt).ok()??;
                Some(a + &w.ki_export(k, &einst, KiTeil::Beitraege, &haupt).expect("Export gelungen").unwrap_or_default())
            };
            let alles = beide(&voll).expect("Export gelungen");
            langsamster = langsamster.max(t.elapsed().as_secs_f64());
            groesste = groesste.max(alles.chars().count());
            let ohne = beide(&offen);
            for text in [Some(&alles), ohne.as_ref()].into_iter().flatten() {
                if text.contains("artikel:") || text.split(|c: char| !c.is_alphanumeric()).any(|w| kennungen.contains(w)) {
                    technisch += 1;
                }
            }
            let Some(ohne) = ohne else {
                ganz_geheim += 1;
                continue;
            };
            offene += 1;
            mit_geheimem += usize::from(ohne != alles);
            let a = v.lies(&kaiserreich_kern::kennung::Kennung::parse(k).unwrap()).unwrap();
            assert_eq!(a.kopf.sicht, Sicht::Alle, "ein geheimer Artikel kam ohne Haken heraus");
            for p in &a.absaetze {
                let geheim = p.id.as_ref().and_then(|id| a.kopf.absaetze.get(id)).and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle);
                let zeile = p.text.lines().find(|z| z.chars().count() > 25 && ohne.contains(*z));
                if let Some(z) = zeile.filter(|_| geheim) {
                    // Steht dieselbe Zeile auch in einem offenen Absatz, ist sie nicht geheim.
                    let auch_offen = a.absaetze.iter().any(|q| {
                        let g = q.id.as_ref().and_then(|id| a.kopf.absaetze.get(id)).and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle);
                        !g && q.text.contains(z)
                    });
                    println!("  {k}: auch offen {auch_offen}, {} Zeichen, Anfang {:?}", z.chars().count(), z.chars().take(40).collect::<String>());
                    lecks += usize::from(!auch_offen);
                }
            }
            lecks += usize::from(ohne.contains("GEHEIM"));
        }
        println!(
            "{}: {} Artikel, davon ganz geheim {ganz_geheim}, offen {offene} (mit geheimen Stellen {mit_geheimem}); Lecks {lecks}, Exporte mit Kennungen {technisch}; Sicht {:.2} s, langsamster Export {langsamster:.3} s, längster Text {groesste} Zeichen",
            b.angaben.name,
            kennungen.len(),
            bis_sicht.as_secs_f64()
        );
    }
}
