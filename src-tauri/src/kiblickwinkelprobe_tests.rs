//! Die echte Probe zum „Blickwinkel“ (0.5.9): ein erfundener Artikel mit vier
//! eingebauten Schwächen, je eine für jede Rolle, und derselbe ohne sie.
//!
//! ```text
//! KI_PAKETE=<Ordner mit Figuren> KI_PROBE=<Bericht.json> [KI_TESTORDNER=<Testversion>] [KI_RUNDEN=5]
//!   cargo test -p kaiserreich --lib -- --ignored echte_probe --nocapture
//! ```
//!
//! Ohne `KI_TESTORDNER` wird nur gerechnet. Mit ihm fragt die Probe mit dem
//! Schlüssel der Testversion und bucht in deren Kostenbuch.

use kaiserreich_kern::ki::blickwinkel::{self, Stimme, Stimmenstand};
use kaiserreich_kern::ki::preise::DOLLAR;
use kaiserreich_kern::testwelt::Testordner;
use serde_json::json;

use super::blickwinkel::plane;
use super::tests::{Aufbau, MUEHLE, beide, schreibe_artikel};
use super::*;

/// Alle Proben zusammen, über alle Monate.
const DECKEL: u64 = 5 * DOLLAR;

const HANNA: &str = "<!--^ha0001-->\nHanna Vossberg war Glasmacherin und die Gründerin der [Glasmühle](artikel:muehle0001). Sie kam 1171 mit zwei Karren Quarzsand nach Erlenbrück.\n\n<!--^ha0002-->\nSie starb im Winter 1201 an einem Lungenleiden, wie es viele Glasmacher trifft. Ihre Tochter Ida übernahm das Haus.";
const STADT: &str = "<!--^er0001-->\nErlenbrück liegt an der Sill, wo die Handelsstraße den Fluss quert. Am Nordufer steht die [Glasmühle](artikel:muehle0001).\n\n<!--^er0002-->\nDie Stadt lebt vom Brückenzoll und vom Glas.";

/// Je Rolle Wörter, die nur an ihrer Stelle stehen, in beiden Artikeln.
const SCHWAECHEN: [(&str, &[&str]); 4] = [
    ("wiki-lektor", &["1209", "1201", "jüngerer Bruder", "der ältere"]),
    ("kreativ-lektor", &["einzigartig", "weswegen"]),
    ("bildarchivar", &["Spiegel", "sehr berühmt", "Gesicht"]),
    ("entwicklungsassistent", &["Der Brand", "Erlenbrück", "Spitznamen", "Hafen Lorn"]),
];

/// Der zweite Artikel: länger, die Schwächen fallen weniger auf.
const JORIS: &str = "<!--^jo0001-->\nJoris Tamm fährt seit dreißig Jahren die Küste zwischen Lorn und den Salzinseln ab. Er bringt Wolle hinaus und Salz zurück, und im Winter flickt er Segel in einem Schuppen, der nach Teer und kaltem Tabak riecht.\n\n\
<!--^jo0002-->\n## Familie\n\n<!--^jo0003-->\nSein Vater war Netzmacher, seine Mutter führte die Bücher der Fischer. Mit elf ging Joris zur See, sein jüngerer Bruder Wim folgte ihm zwei Sommer später.\n\n\
<!--^jo0004-->\n## Die Möwe\n\n<!--^jo0005-->\nSein Schiff ist die [Möwe](artikel:hanna00001), die er, nachdem er sie, weswegen man in den Schenken noch lange lachte, einem Händler, der sie, weil sie leckte, loswerden wollte, für ein Fass Heringe abgekauft hatte, in einem einzigen Winter, der freilich lang war, wieder seetüchtig machte.\n\n\
<!--^jo0006-->\nSeitdem hat er kein anderes Schiff mehr geführt. Wenn der Rumpf im Seegang ächzt, antwortet er ihr halblaut, und die Mannschaft tut, als hörte sie es nicht.\n\n\
<!--^jo0007-->\n## Auftreten\n\n<!--^jo0008-->\nJoris hat ein Gesicht, das man nicht vergisst. Er spricht wenig, zahlt pünktlich und verliert beim Würfeln mit Absicht, wenn sein Gegenüber Kinder hat.\n\n\
<!--^jo0009-->\nWie er zu seinem Spitznamen kam, wurde oben schon erzählt. In der Hafenmeisterei von Hafen Lorn hört er ihn bis heute nicht gern.";
const MOEWE: &str = "<!--^mo0001-->\nDie Möwe ist ein zweimastiger Küstensegler aus Lärchenholz. [Joris Tamm](artikel:muehle0001) führt sie, Wim, der ältere der beiden Brüder Tamm, steht am Steuer.\n\n<!--^mo0002-->\nSie trägt vierzig Ballen Wolle und braucht sechs Leute.";
const LORN: &str = "<!--^lo0001-->\nHafen Lorn ist der größte Wollhafen der Küste. Zu den Stammgästen der Hafenmeisterei zählt [Joris Tamm](artikel:muehle0001).\n\n<!--^lo0002-->\nBei Ebbe liegt das halbe Becken trocken.";

fn muehle(mit_schwaechen: bool) -> String {
    let stadt = if mit_schwaechen { "Erlenbrück" } else { "[Erlenbrück](artikel:stadt00001)" };
    let saal = if mit_schwaechen {
        "Im großen Saal hängt der Spiegel der Familie. Er ist sehr berühmt und sehr wertvoll, und viele Besucher kommen nur seinetwegen."
    } else {
        "Im großen Saal hängt der Spiegel der Familie, mannshoch und in schwarzes Birnholz gefasst. Sein Glas ist leicht grün und wirft Wellen, sodass jeder darin aussieht, als stünde er unter Wasser."
    };
    let mut absaetze = vec![
        format!("Die Glasmühle steht am Nordufer der Sill, am Rand von {stadt}. Ihr Wasserrad treibt kein Mahlwerk an, sondern die Blasebälge von drei Schmelzöfen."),
        "[Hanna Vossberg](artikel:hanna00001) gründete sie 1174 und begann mit einem einzigen Ofen. Den zweiten baute sie 1180 aus den Steinen einer verlassenen Kapelle.".to_owned(),
    ];
    if mit_schwaechen {
        absaetze.push("Den dritten Ofen ließ Hanna 1209 selbst anzünden, vor der ganzen Stadt.".into());
        absaetze.push("Die Glasmühle ist wirklich etwas ganz Besonderes. Sie ist einzigartig und unvergleichlich, und wer sie einmal gesehen hat, vergisst sie nie. In der ganzen Gegend gibt es nichts, was so besonders ist wie sie, denn sie ist in jeder Hinsicht einzigartig.".into());
    } else {
        absaetze.push("Den dritten Ofen zündete ihre Tochter Ida 1209 an, acht Jahre nach Hannas Tod.".into());
    }
    absaetze.push("Bei Nacht leuchten die Ofenlöcher orange über das Wasser. Der Boden knirscht von Scherben, und aus den Fenstern riecht es nach Buchenasche.".into());
    absaetze.push(saal.into());
    if mit_schwaechen {
        absaetze.push("Seit dem Unglück im Westflügel arbeitet niemand mehr am zweiten Ofen. Was damals geschah, steht unten im Abschnitt „Der Brand“.".into());
        absaetze.push("Heute beschäftigt das Haus vierzig Leute und liefert Fensterglas die Sill hinunter.".into());
    } else {
        absaetze.push("Heute beschäftigt das Haus vierzig Leute und liefert Fensterglas die Sill hinunter.".into());
    }
    absaetze.iter().enumerate().map(|(i, a)| format!("<!--^mu{:04}-->\n{a}", i + 1)).collect::<Vec<_>>().join("\n\n")
}

fn trifft(s: &Stimme) -> bool {
    let woerter = SCHWAECHEN.iter().find(|(p, _)| *p == s.profil).unwrap().1;
    s.belege.iter().any(|b| woerter.iter().any(|w| b.zitat.contains(w)))
}

fn lade_figuren(a: &Aufbau) {
    for datei in std::fs::read_dir(std::env::var("KI_PAKETE").unwrap()).unwrap().map(|d| d.unwrap().path()) {
        crate::kibilder::lies_paket_ein(&a.zustand, &datei).unwrap();
    }
}

#[test]
#[ignore = "fragt mit KI_TESTORDNER wirklich Claude und kostet Geld"]
fn echte_probe() {
    let echt = std::env::var("KI_TESTORDNER").ok().map(|o| Kiplatz::der_testversion(Testordner::neu(Path::new(&o))));
    let runden: usize = std::env::var("KI_RUNDEN").ok().and_then(|r| r.parse().ok()).unwrap_or(5);
    let mut bericht = Vec::new();
    let mut summe = 0;
    'alles: for (name, schwach, figur) in [("schwach, mit Figur", true, true), ("schwach, ohne Figur", true, false), ("sauber, mit Figur", false, true), ("unauffällig, mit Figur", true, true)] {
        let [a, _] = beide();
        if name.starts_with("unauffällig") {
            schreibe_artikel(&a.artikel, MUEHLE, "Joris Tamm", JORIS);
            schreibe_artikel(&a.artikel, "hanna00001", "Die Möwe", MOEWE);
            schreibe_artikel(&a.artikel, "stadt00001", "Hafen Lorn", LORN);
        } else {
            schreibe_artikel(&a.artikel, MUEHLE, "Glasmühle", &muehle(schwach));
            schreibe_artikel(&a.artikel, "hanna00001", "Hanna Vossberg", HANNA);
            schreibe_artikel(&a.artikel, "stadt00001", "Erlenbrück", STADT);
        }
        if figur {
            lade_figuren(&a);
        }
        let ort = echt.as_ref().unwrap_or(&a.t);
        let wunsch = serde_json::from_value(json!({ "bereich": a.bereich, "artikel": MUEHLE })).unwrap();
        for nr in 1..=runden {
            let mut plan = plane(&a.zustand, ort, &wunsch).unwrap();
            assert_eq!(plan.gesendet.len(), 3, "beide verbundenen Artikel sind dabei");
            for anfrage in plan.anfragen.iter_mut().filter(|_| !figur) {
                // Auch die mitgelieferten Profile haben einen Ton. Hier zählt nur die Aufgabe.
                if let Some(ab) = anfrage.auftrag.text.find("Die Figur, nach der") {
                    anfrage.auftrag.text.replace_range(ab.., "Es gehört keine Figur dazu. Schreibe „saetze“ sachlich.");
                }
                assert!(anfrage.auftrag.text.ends_with("Schreibe „saetze“ sachlich."), "{}: {}", anfrage.profil, anfrage.auftrag.text);
            }
            let hoechstens = plan.vorschau.hoechstens;
            println!("{name} {nr}: höchstens {}", in_dollar(hoechstens));
            if echt.is_none() {
                summe += hoechstens;
                continue;
            }
            if let Some(grund) = plan.vorschau.hindernis {
                println!("Halt: {grund}");
                break 'alles;
            }
            if ort.kostenbuch().frei_fuer(blickwinkel::ZWECK, DECKEL).unwrap() < hoechstens {
                println!("Halt: Der Deckel von {} ist erreicht.", in_dollar(DECKEL));
                break 'alles;
            }
            let claude = zum_senden(ort).unwrap();
            for anfrage in &plan.anfragen {
                let s = blickwinkel::frage(&claude, &ort.kostenbuch(), anfrage, &plan.gesendet, &AtomicBool::new(false), &std::thread::sleep);
                summe += s.kosten;
                println!("  {}: {:?} {:?}, eigene Stelle: {}, {} verworfen, {} {}", s.profil, s.stand, s.urteil, trifft(&s), s.verworfen, in_dollar(s.kosten), s.meldung.as_deref().unwrap_or(""));
                bericht.push(json!({ "lauf": name, "nr": nr, "trifft": trifft(&s), "stimme": s }));
                std::fs::write(std::env::var("KI_PROBE").unwrap(), serde_json::to_vec_pretty(&bericht).unwrap()).unwrap();
                // Stimmt mit dem Schlüssel oder dem Guthaben etwas nicht, hilft Weiterfragen nicht.
                if s.stand == Stimmenstand::Gescheitert && s.kosten == 0 {
                    break 'alles;
                }
            }
        }
    }
    println!("{} {}", if echt.is_some() { "Gekostet:" } else { "Nur gerechnet, höchstens:" }, in_dollar(summe));
}

/// Die eingebauten Schwächen stehen nur im einen Artikel.
#[test]
fn der_probeartikel_hat_genau_die_vier_schwaechen() {
    let (schwach, sauber) = (muehle(true), muehle(false));
    for w in ["einzigartig", "Der Brand", "sehr berühmt"] {
        assert!(schwach.contains(w) && !sauber.contains(w), "{w}");
    }
    assert!(schwach.contains("ließ Hanna 1209") && sauber.contains("ihre Tochter Ida 1209"));
    assert!(!schwach.contains("(artikel:stadt00001)") && sauber.contains("(artikel:stadt00001)"));
}
