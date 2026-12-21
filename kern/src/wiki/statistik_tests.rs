//! Prüfungen der Wiki-Statistiken an der kleinen erfundenen Welt der
//! Wiki-Prüfungen, gegengezählt von Hand.

use super::*;
use crate::kennung::Kennung;
use crate::sicht::Betrachter;
use crate::wiki::tests::welt;

fn kalender() -> Kennung {
    Kennung::parse("kalender1").unwrap()
}

fn titel(l: &[Platz]) -> Vec<&str> {
    l.iter().map(|p| p.titel.as_str()).collect()
}

#[test]
fn die_zahlen_stimmen_mit_der_gegenzaehlung() {
    let (ort, v, aufbau) = welt();
    let wiki = Wiki::neu(&v, &aufbau, ort.path());
    let s = wiki.statistik(true, Some(&kalender()));
    assert_eq!(s.artikel, 10);
    let kat: Vec<(&str, usize)> = s.kategorien.iter().map(|k| (k.name.as_str(), k.anzahl)).collect();
    assert_eq!(kat, [("Lebewesen", 4), ("Völker", 1), ("Welt", 4), ("Welt-Zeit", 1)]);
    let lebewesen = &s.kategorien[0];
    let unter: Vec<(&str, usize)> = lebewesen.unter.iter().map(|u| (u.name.as_str(), u.anzahl)).collect();
    assert_eq!(unter, [("NPC", 2), ("Held", 1), ("Sonstiges", 1)]);
    assert_eq!(s.ohne_kategorie, 0);
    assert_eq!(s.woerter, s.kategorien.iter().map(|k| k.woerter).sum::<u64>());
    assert_eq!(s.laengste[0].titel, "Berta");
    assert_eq!(s.mit_bild, 2);
    // Berta hat ein Todesjahr, die anderen keinen Status.
    assert_eq!(s.lebewesen, Lebewesenzahl { lebendig: 0, tot: 1, unbekannt: 3 });
    // Nur Berta verweist: auf Eishafen, Kurt (geheim) und einen Artikel, den es nicht gibt.
    assert_eq!(titel(&s.meistverlinkt), ["Eishafen", "Kurt"]);
    assert_eq!(s.ohne_eigene_verweise, 8, "alle außer Berta und dem Kalender");
    assert_eq!((s.zeit.mit, s.zeit.zeitlos, s.zeit.ohne, s.zeit.anderer_kalender), (1, 0, 9, 0));
    assert_eq!(s.zeit.abschnitte, [Posten { name: "200–191 v.d.g.K".into(), anzahl: 1 }]);
    assert_eq!(s.zuletzt.len(), 10);

    let w = s.werkstatt.as_ref().expect("die Spielleitung sieht die Werkstatt");
    assert_eq!(w.staende, [Posten { name: "Altstand".into(), anzahl: 10 }, Posten { name: "Neu".into(), anzahl: 0 }]);
    assert_eq!(w.ohne_stand, 0);
    // Nordreich, Karte, Eisvolk und Zora: nichts verweist darauf, kein Ober-Artikel.
    assert_eq!(w.verwaist, 4);
    assert_eq!((w.verweise_ohne_ziel, w.mit_toten_verweisen), (1, 1));
    assert_eq!(w.geheim, Geheimzahl { offen: 9, teils_geheim: 1, einzeln: 0, nur_spielleitung: 0 });
    assert_eq!(w.verlauf.last().map(|p| p.anzahl), Some(10));
    assert_eq!(w.wochen.iter().map(|x| x.neu).sum::<usize>(), 10);

    let verwaist: Vec<String> = wiki.statistik_liste(&Auswahl::Verwaist, Some(&kalender())).into_iter().map(|k| k.titel).collect();
    assert_eq!(verwaist, ["Eisvolk", "Karte des Nordens", "Nordreich", "Zora"]);
    let tot: Vec<String> = wiki.statistik_liste(&Auswahl::Tot, None).into_iter().map(|k| k.titel).collect();
    assert_eq!(tot, ["Berta"]);
    let abschnitt = Auswahl::Abschnitt { name: "200–191 v.d.g.K".into() };
    assert_eq!(wiki.statistik_liste(&abschnitt, Some(&kalender())).len(), 1);
    // Ohne den Kalender als Standard zählt Bertas Jahr zu einem anderen Kalender.
    let ohne = wiki.statistik(true, None);
    assert_eq!((ohne.zeit.abschnitte.len(), ohne.zeit.anderer_kalender), (0, 1));
}

#[test]
fn ein_spieler_erschliesst_nichts_geheimes() {
    let (ort, v, aufbau) = welt();
    let ben = Betrachter::Spieler { konto: Kennung::parse("benbenben").unwrap(), gruppen: vec![] };
    let sicht = v.fuer(&ben);
    let spieler = Wiki::neu(&sicht, &aufbau, ort.path()).statistik(false, Some(&kalender()));
    let ganz = Wiki::neu(&v, &aufbau, ort.path()).statistik(true, Some(&kalender()));
    assert!(spieler.werkstatt.is_none(), "keine Stände, Waisen, toten Verweise oder Geheimnisstufen");
    // Der Verweis auf Kurt steht nur im geheimen Absatz.
    assert_eq!(titel(&spieler.meistverlinkt), ["Eishafen"]);
    let berta = |s: &Statistik| s.laengste.iter().find(|p| p.titel == "Berta").map(|p| p.zahl);
    assert!(berta(&spieler) < berta(&ganz), "der geheime Absatz zählt nicht mit");
    let json = serde_json::to_string(&spieler).unwrap();
    assert!(!json.contains("Altstand") && !json.contains("verwaist") && !json.contains("werkstatt\":{"));
    assert!(Auswahl::Verwaist.nur_werkstatt() && Auswahl::Stand { name: "x".into() }.nur_werkstatt() && !Auswahl::Tot.nur_werkstatt());
}

#[test]
fn zusammenzaehlen_fuer_eine_spaetere_gesamtansicht() {
    let (ort, v, aufbau) = welt();
    let s = Wiki::neu(&v, &aufbau, ort.path()).statistik(false, None);
    let mut summe = s.clone();
    summe.dazu(&s);
    assert_eq!(summe.artikel, 20);
    assert_eq!(summe.kategorien[0].anzahl, 8);
    assert_eq!(summe.meistverlinkt.len(), 4);
    let md = s.als_markdown("Kaiserreich");
    assert!(md.starts_with("## Statistik: Kaiserreich") && md.contains("- Artikel: 10") && !md.contains("Geheimnisstufen"));
}
