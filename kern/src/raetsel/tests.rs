use std::fs;

use super::*;
use crate::sicht::Betrachter;
use crate::wiki::tests::{artikel, bereich_mit_welt};

fn werte(titel: &str, n: u32) -> Werte {
    Werte { titel: titel.into(), typ: "NPC".into(), woerter: n, ..Default::default() }
}

/// `n` Charaktere und halb so viele Orte, alle geeignet.
pub(super) fn erfunden(n: u32) -> Bestand {
    let viele = |vorne: &str, n: u32| (0..n).map(|i| (format!("{vorne}{i:05}"), Kandidat { werte: werte(&format!("{vorne} {i}"), 100 + i), geeignet: true })).collect();
    BTreeMap::from([(Raetselart::Charakter, viele("figur", n)), (Raetselart::Ort, viele("ort", n / 2))])
}

pub(super) fn loesung(p: &Raetselplan, tag: &str, art: Raetselart) -> Option<String> {
    p.tage.get(tag)?.get(&art).map(|l| l.kennung.clone())
}

#[test]
fn der_tag_wechselt_um_mitternacht_in_deutschland() {
    let tag = |t: &str| heute(t.parse().unwrap());
    // Winterzeit, Sommerzeit und beide Umstellungen 2026 (29.3. und 25.10.).
    assert_eq!((tag("2026-12-22T22:59:59Z"), tag("2026-12-22T23:00:00Z")), ("2026-12-22".into(), "2026-12-23".into()));
    assert_eq!((tag("2026-07-01T21:59:59Z"), tag("2026-07-01T22:00:00Z")), ("2026-07-01".into(), "2026-07-02".into()));
    assert_eq!((tag("2026-03-28T22:59:59Z"), tag("2026-03-28T23:00:00Z")), ("2026-03-28".into(), "2026-03-29".into()));
    assert_eq!((tag("2026-03-29T21:59:59Z"), tag("2026-03-29T22:00:00Z")), ("2026-03-29".into(), "2026-03-30".into()));
    assert_eq!((tag("2026-10-24T22:00:00Z"), tag("2026-10-25T22:59:59Z"), tag("2026-10-25T23:00:00Z")), ("2026-10-25".into(), "2026-10-25".into(), "2026-10-26".into()));
    assert_eq!((tag("2026-12-31T23:00:00Z"), tag_plus("2026-12-31", 1), tag_plus("2027-03-01", -1)), ("2027-01-01".into(), "2027-01-01".into(), "2027-02-28".into()));
}

#[test]
fn der_vorrat_reicht_90_tage_und_festgelegtes_bleibt() {
    let b = erfunden(300);
    let mut p = Raetselplan::default();
    p.pflege(&b, &Tipplage::default(), "2026-12-22");
    assert!(p.tage.contains_key("2026-12-22") && p.tage.contains_key(&tag_plus("2026-12-22", 97)));
    let alt = p.clone();
    // Eine Woche lang ändert sich nichts, dann kommen Tage dazu.
    for n in 0..=7 {
        p.pflege(&b, &Tipplage::default(), &tag_plus("2026-12-22", n));
        assert_eq!(p, alt, "Tag {n}");
    }
    p.pflege(&b, &Tipplage::default(), &tag_plus("2026-12-22", 8));
    assert!(p.tage.len() > alt.tage.len());
    assert!(p.tage.contains_key(&tag_plus("2026-12-30", VORRAT)));
    for (t, x) in &alt.tage {
        assert_eq!(p.tage[t], *x);
    }
}

#[test]
fn wiederholt_wird_erst_wenn_alle_dran_waren() {
    let b = erfunden(40); // 20 Orte
    let mut p = Raetselplan::default();
    p.pflege(&b, &Tipplage::default(), "2027-01-01");
    let orte: Vec<String> = p.tage.values().map(|t| t[&Raetselart::Ort].kennung.clone()).collect();
    for runde in orte.chunks_exact(20) {
        assert_eq!(runde.iter().collect::<HashSet<_>>().len(), 20);
    }
    // Auch über den Wechsel der Runde nie dicht hintereinander.
    for i in 1..orte.len() {
        assert!(!orte[i.saturating_sub(5)..i].contains(&orte[i]), "{i}: {orte:?}");
    }
}

#[test]
fn geheim_ausgeschlossen_oder_geloescht() {
    let h = "2026-12-22";
    let mut b = erfunden(300);
    let mut p = Raetselplan::default();
    p.pflege(&b, &Tipplage::default(), h);
    let (heute_c, morgen_c) = (loesung(&p, h, Raetselart::Charakter).unwrap(), loesung(&p, "2026-12-23", Raetselart::Charakter).unwrap());
    let ort = loesung(&p, h, Raetselart::Ort).unwrap();
    // Ausschließen tauscht nur künftige Tage.
    p.ausgeschlossen.extend([ort.clone(), morgen_c.clone()]);
    // Verschwindet der Artikel von heute, entfällt das Rätsel.
    b.get_mut(&Raetselart::Charakter).unwrap().remove(&heute_c);
    p.pflege(&b, &Tipplage::default(), h);
    assert_eq!(loesung(&p, h, Raetselart::Charakter), None);
    assert_eq!(loesung(&p, h, Raetselart::Ort), Some(ort));
    assert_ne!(loesung(&p, "2026-12-23", Raetselart::Charakter), Some(morgen_c.clone()));
    let f = p.fassung(&b);
    assert!(!f.artikel[&Raetselart::Charakter].contains_key(&morgen_c), "Ausgeschlossenes steht nicht zur Wahl");
    let a = ansicht(&f, &Spielstand::default(), "w", h, Raetselart::Charakter);
    assert_eq!((a.lage, a.loesung, a.hinweise.len()), (Lage::Entfaellt, None, 0));
    // Entfallen bleibt entfallen.
    p.pflege(&b, &Tipplage::default(), h);
    assert_eq!(loesung(&p, h, Raetselart::Charakter), None);
}

fn kleine_fassung() -> Fassung {
    let mut artikel = BTreeMap::new();
    let mut alle = BTreeMap::new();
    for i in 0..8u32 {
        alle.insert(format!("figur{i}"), werte(&format!("Figur {i}"), 100 + i));
    }
    let l = Werte { titel: "die Älteste".into(), typ: "Gottheit".into(), status: Some("tot".into()), zugehoerig: vec!["Elfen".into(), "Zwerge".into()], woerter: 104, verlinkungen: 2, art: None };
    alle.get_mut("figur1").unwrap().zugehoerig = vec!["Elfen".into()];
    alle.insert("loesung".into(), l.clone());
    artikel.insert(Raetselart::Charakter, alle);
    let tag = |k: &str, w: &Werte| Tag::from([(Raetselart::Charakter, Loesung { kennung: k.into(), werte: w.clone(), tipps: vec![] })]);
    Fassung { schluessel: hex(&[7; 32]), tage: BTreeMap::from([("2026-12-22".into(), tag("loesung", &l)), ("2026-12-23".into(), Tag::new())]), artikel }
}

#[test]
fn ein_spiel_von_anfang_bis_ende() {
    use Vergleich::*;
    let (f, h, art) = (kleine_fassung(), "2026-12-22", Raetselart::Charakter);
    let mut s = Spielstand::default();
    let sieh = |s: &Spielstand| ansicht(&f, s, "w", h, art);
    let a = sieh(&s);
    assert_eq!(a.hinweise.iter().map(|h| (h.name, h.wert.as_str())).collect::<Vec<_>>(), [("Wörter", "104"), ("Verlinkungen", "2")]);
    assert_eq!((a.lage, a.weitere), (Lage::Offen, 4));
    s.rate("w", &f, h, art, "figur1").unwrap();
    assert!(s.rate("w", &f, h, art, "figur1").is_err() && s.rate("w", &f, h, art, "gibtsnicht").is_err(), "kostet nichts");
    let a = sieh(&s);
    assert_eq!(a.tipps.len(), 1);
    assert_eq!(a.tipps[0].vergleich.iter().map(|v| v.ergebnis).collect::<Vec<_>>(), [Anders, Anders, Teilweise, Mehr, Mehr]);
    assert_eq!((a.hinweise[2].name, a.hinweise[2].wert.as_str()), ("Status", "tot"));
    for i in [4, 5, 6] {
        s.rate("w", &f, h, art, &format!("figur{i}")).unwrap();
    }
    let a = sieh(&s);
    assert_eq!(a.tipps[1].vergleich[3].ergebnis, Gleich);
    assert_eq!(a.tipps[2].vergleich[3].ergebnis, Weniger);
    assert_eq!(a.hinweise.last().map(|h| (h.name, h.wert.as_str())), Some(("Anfangsbuchstabe", "D")));
    // Bis zuletzt verrät die Ansicht die Lösung nicht (S11).
    let json = serde_json::to_string(&a).unwrap();
    assert!(a.loesung.is_none() && !json.contains("Älteste") && !json.contains("loesung\":\"") && !json.contains("\"loesung\":{"), "{json}");
    let mut verloren = s.clone();
    s.rate("w", &f, h, art, "loesung").unwrap();
    let a = sieh(&s);
    assert_eq!((a.lage, a.loesung.unwrap().titel, a.statistik.verteilung), (Lage::Geloest, "die Älteste".into(), [0, 0, 0, 0, 1]));
    assert!(s.rate("w", &f, h, art, "figur7").is_err(), "beendet ist beendet");
    verloren.rate("w", &f, h, art, "figur7").unwrap();
    let a = sieh(&verloren);
    assert_eq!((a.lage, a.statistik.geloest, a.statistik.gespielt), (Lage::Verloren, 0, 1));
    // Kein Rätsel, kein Vorrat.
    assert_eq!(ansicht(&f, &s, "w", "2026-12-23", art).lage, Lage::Entfaellt);
    assert_eq!(ansicht(&f, &s, "w", "2026-12-24", art).lage, Lage::Leer);
}

#[test]
fn serien_reissen_nur_an_verpassten_tagen() {
    let t = |spiele: &[(&'static str, Option<usize>)], heute: &str, ohne: &[&str]| {
        let s = werte_aus(spiele.iter().copied(), heute, |x| ohne.contains(&x));
        (s.serie, s.laengste)
    };
    let drei = [("2026-12-30", Some(2)), ("2026-12-31", Some(5)), ("2027-01-01", Some(1))];
    assert_eq!(t(&drei, "2027-01-01", &[]), (3, 3));
    assert_eq!(t(&drei, "2027-01-02", &[]), (3, 3), "heute ist noch Zeit");
    assert_eq!(t(&drei, "2027-01-03", &[]), (0, 3));
    assert_eq!(t(&drei, "2027-01-03", &["2027-01-02"]), (3, 3), "ohne Rätsel reißt nichts");
    assert_eq!(t(&[("2026-12-30", Some(2)), ("2026-12-31", None), ("2027-01-01", Some(1))], "2027-01-01", &[]), (1, 1));
    assert_eq!(t(&[("2026-12-28", Some(2)), ("2026-12-30", Some(3))], "2026-12-30", &[]), (1, 1));
    assert_eq!(t(&[], "2026-12-30", &[]), (0, 0));
}

#[test]
fn zweites_geraet_und_verschlossene_ergebnisse() {
    let (f, h, art) = (kleine_fassung(), "2026-12-22", Raetselart::Charakter);
    let mut pc = Spielstand::default();
    pc.rate("w", &f, h, art, "figur1").unwrap();
    pc.rate("w", &f, h, art, "loesung").unwrap();
    let s = pc.spiel("w", h, art).unwrap();
    let brief = Ergebnisbrief { name: "Bena".into(), tipps: s.tipps.clone(), geloest: s.geloest, fertig: s.fertig };
    let zu = f.verschliesse_ergebnis("w", h, art, &brief).unwrap();
    assert!(!String::from_utf8_lossy(&aus_hex(&zu).unwrap()).contains("Bena"));
    assert_eq!(f.oeffne_ergebnis("w", h, art, &zu), Some(brief.clone()));
    assert_eq!(f.oeffne_ergebnis("w", "2026-12-23", art, &zu), None, "gilt nur für seinen Tag");
    // Der Laptop hat zwei andere Tipps und übernimmt das beendete Spiel.
    let mut laptop = Spielstand::default();
    laptop.rate("w", &f, h, art, "figur2").unwrap();
    laptop.uebernimm("w", h, art, &brief);
    assert!(laptop.rate("w", &f, h, art, "figur3").is_err());
    assert_eq!(laptop.statistik("w", &f, h, art), pc.statistik("w", &f, h, art));
    // Weniger weit Gespieltes überschreibt nichts.
    laptop.uebernimm("w", h, art, &Ergebnisbrief::default());
    assert!(laptop.spiel("w", h, art).unwrap().fertig);
    let jahr = raetseljahr(&BTreeMap::from([((art, h.to_string()), brief)]), &f, "2026", h);
    assert_eq!(jahr, Raetseljahr { gespielt: 1, geloest: 1, versuche: Some(2.0), laengste: 1 });
}

/// S8 bis S10 an echten Dateien: Geheimes zählt nirgends mit.
#[test]
fn bestand_nur_aus_dem_was_alle_sehen() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let o = b.artikel_ordner();
    let viel = "wort ".repeat(60);
    let schreibe = |k: &str, t: &str, typ: &str, unter: &str, kopf: &str, text: &str| fs::write(o.join(format!("{t}.md")), artikel(k, t, typ, unter, kopf, text)).unwrap();
    schreibe("land00001", "Nordland", "welt", "Länder", "", &viel);
    schreibe("bezirk001", "Bezirk", "welt", "Sonstiges", "uebergeordnet: land00001\n", "Ein Bezirk.");
    schreibe(
        "stadt0001",
        "Eisstadt",
        "welt",
        "Orte",
        "uebergeordnet: bezirk001\nfelder:\n  art: Hafenstadt\n  status:\n  - wert: zerstört\n    sicht: spielleiter\nabsaetze:\n  ab0002:\n    sicht: spielleiter\n  ab0003:\n    beitrag: true\n",
        &format!("<!--^ab0001-->\n{viel}[Nordland](artikel:land00001) und [Eisstadt](artikel:stadt0001)\n\n<!--^ab0002-->\ngeheim geheim [Bezirk](artikel:bezirk001)\n\n<!--^ab0003-->\n## Beitrag\n\n<!--^ab0004-->\n{viel}"),
    );
    schreibe("knapp0001", "Knappdorf", "welt", "Orte", "", "wort ".repeat(49).as_str());
    // Drei Artikel nennen die Stadt, einer davon nur geheim.
    for (i, kopf) in ["", "", "absaetze:\n  ab0001:\n    sicht: spielleiter\n"].iter().enumerate() {
        schreibe(&format!("nennt000{i}"), &format!("Nennt {i}"), "schriften", "", kopf, "<!--^ab0001-->\n[Eisstadt](artikel:stadt0001) und [Knappdorf](artikel:knapp0001)");
    }
    v.aktualisiere().unwrap();
    let aufbau = b.aufbau().unwrap();
    let sieh = |v: &Verzeichnis| bestand(v, &v.fuer(&Betrachter::Zuschauer), &aufbau);
    let orte = &sieh(&v)[&Raetselart::Ort];
    let stadt = &orte["stadt0001"];
    assert_eq!(stadt.werte, Werte { titel: "Eisstadt".into(), typ: "Orte".into(), art: Some("Hafenstadt".into()), status: None, zugehoerig: vec!["Nordland".into()], woerter: 63, verlinkungen: 1 });
    assert!(!stadt.geeignet, "nur zwei offene Erwähnungen");
    assert!(orte["land00001"].werte.zugehoerig.is_empty(), "ein Land verrät sich nicht selbst");
    schreibe("nennt0009", "Nennt 9", "schriften", "", "", "[Eisstadt](artikel:stadt0001) und [Knappdorf](artikel:knapp0001)");
    v.aktualisiere().unwrap();
    let nun = sieh(&v);
    assert!(nun[&Raetselart::Ort]["stadt0001"].geeignet);
    assert!(!nun[&Raetselart::Ort]["knapp0001"].geeignet, "49 Wörter reichen nicht");

    // Der Plan übersteht Speichern und Lesen und ist nicht im Klartext lesbar.
    let p = b.pflege_raetsel(&nun, &Tipplage::default(), "2026-12-22").unwrap();
    assert_eq!(b.raetselplan().unwrap(), p);
    let roh = fs::read(b.ordner.join(PLANDATEI)).unwrap();
    assert!(!String::from_utf8_lossy(&roh).contains("Eisstadt"));
    let f = p.fassung(&nun);
    fs::write(b.ordner.join(SPIELERDATEI), f.als_datei()).unwrap();
    assert_eq!(b.raetselfassung(), Some(f.clone()));
    let v = |t: &str, darf: bool| f.vorschlaege(Raetselart::Ort, t, |_| darf).len();
    assert_eq!((v("EISST", true), v("stadt", true), v("eis", false), v("knapp", true), v(" ", true)), (1, 1, 0, 0, 0));
    // Eine beschädigte Datei wird nicht durch einen neuen Plan ersetzt.
    fs::write(b.ordner.join(PLANDATEI), b"kaputt").unwrap();
    assert!(b.pflege_raetsel(&nun, &Tipplage::default(), "2026-12-22").is_err());
    assert_eq!(fs::read(b.ordner.join(PLANDATEI)).unwrap(), b"kaputt");
}
