//! Tipps aus den Artikeln (0.5.5). Alles erfunden.

use std::fs;

use super::*;
use crate::raetsel::tests::{erfunden, loesung};
use crate::sicht::Betrachter;
use crate::wiki::tests::{artikel, bereich_mit_welt};

const HEUTE: &str = "2026-12-24";
const CHARAKTER: Raetselart = Raetselart::Charakter;

fn vier(vorn: &str) -> Vec<Quelltipp> {
    (1..=4).map(|n| Quelltipp { text: format!("{vorn} {n}"), quellen: vec![Quelle { artikel: "q".into(), absatz: format!("ab000{n}"), pruefsumme: "00".into() }] }).collect()
}

/// Eine Lage, in der die Charaktere `von..bis` Tipps haben.
fn lage(von: u32, bis: u32) -> Tipplage {
    Tipplage { gueltig: (von..bis).map(|i| (format!("figur{i:05}"), vier(&format!("Spur {i}")))).collect(), ..Default::default() }
}

#[test]
fn umgestellt_wird_ab_morgen_und_nur_mit_genug_tipps() {
    let b = erfunden(300);
    let mut p = Raetselplan::default();
    p.pflege(&b, &Tipplage::default(), HEUTE);
    let alt = p.clone();
    // 29 reichen nicht: Alles bleibt, wie es war.
    p.pflege(&b, &lage(0, 29), HEUTE);
    assert_eq!(p, alt);
    p.pflege(&b, &lage(0, 100), HEUTE);
    assert_eq!(p.tage[HEUTE], alt.tage[HEUTE], "heute bleibt");
    for (tag, t) in p.tage.range("2026-12-25".to_string()..) {
        let l = &t[&CHARAKTER];
        assert!(l.kennung.as_str() < "figur00100" && l.tipps.len() == 4, "{tag}: {l:?}");
        assert_eq!(t[&Raetselart::Ort], alt.tage[tag][&Raetselart::Ort], "Orte haben noch keine Tipps");
        if alt.tage[tag][&CHARAKTER].kennung.as_str() < "figur00100" {
            assert_eq!(l.kennung, alt.tage[tag][&CHARAKTER].kennung, "Festgelegtes mit Tipps bleibt");
        }
    }
    // Ein zweites Pflegen ändert nichts; mehr Tipps tauschen keine Lösung.
    let mit = p.clone();
    p.pflege(&b, &lage(0, 100), HEUTE);
    assert_eq!(p, mit);
    p.pflege(&b, &lage(0, 300), HEUTE);
    assert_eq!(p, mit);
    // Raten darf man weiter alle, und niemand erfährt die Quellen.
    let f = p.fassung(&b);
    assert_eq!(f.artikel[&CHARAKTER].len(), 300);
    assert!(!serde_json::to_string(&f).unwrap().contains("quellen"));
}

#[test]
fn was_geheim_wird_verschwindet_auch_heute() {
    let b = erfunden(60);
    let mut p = Raetselplan::default();
    p.pflege(&b, &lage(0, 60), HEUTE);
    let morgen = loesung(&p, "2026-12-25", CHARAKTER).unwrap();
    assert_eq!(p.tage[HEUTE][&CHARAKTER].tipps.len(), 4, "ein ganz neuer Plan beginnt gleich mit Tipps");
    let mut neu = lage(0, 60);
    neu.gueltig.remove(&morgen);
    neu.verborgen.insert(("q".into(), "ab0002".into()));
    p.pflege(&b, &neu, HEUTE);
    let texte: Vec<_> = p.tage[HEUTE][&CHARAKTER].tipps.iter().map(|t| t.text.chars().last().unwrap()).collect();
    assert_eq!(texte, ['1', '3', '4']);
    assert_ne!(loesung(&p, "2026-12-25", CHARAKTER), Some(morgen), "ohne Tipps keine Lösung");
}

#[test]
fn jeder_fehlversuch_zeigt_genau_einen_tipp() {
    let b = erfunden(60);
    let mut p = Raetselplan::default();
    p.pflege(&b, &lage(0, 60), HEUTE);
    let f = p.fassung(&b);
    let richtig = loesung(&p, HEUTE, CHARAKTER).unwrap();
    let falsch: Vec<String> = b[&CHARAKTER].keys().filter(|k| **k != richtig).take(4).cloned().collect();
    let mut s = Spielstand::default();
    for n in 0..=4 {
        let a = ansicht(&f, &s, "w", HEUTE, CHARAKTER);
        assert_eq!((a.aus_artikel.len(), a.weitere), (n, 4 - n));
        assert_eq!(a.hinweise.iter().map(|h| h.name).collect::<Vec<_>>(), ["Wörter", "Verlinkungen"]);
        let json = serde_json::to_string(&a).unwrap();
        for spaeter in &p.tage[HEUTE][&CHARAKTER].tipps[n..] {
            assert!(!json.contains(&spaeter.text), "Tipp zu früh");
        }
        if n < 4 {
            s.rate("w", &f, HEUTE, CHARAKTER, &falsch[n]).unwrap();
        }
    }
    s.rate("w", &f, HEUTE, CHARAKTER, &richtig).unwrap();
    assert_eq!(ansicht(&f, &s, "w", HEUTE, CHARAKTER).lage, Lage::Geloest);
}

#[test]
fn aeltere_fassungen_und_apps_vertragen_sich() {
    // Eine Fassung ohne Tipps zeigt die alten Hinweise.
    let b = erfunden(60);
    let mut p = Raetselplan::default();
    p.pflege(&b, &Tipplage::default(), HEUTE);
    let a = ansicht(&p.fassung(&b), &Spielstand::default(), "w", HEUTE, CHARAKTER);
    assert_eq!((a.aus_artikel.len(), a.weitere), (0, 4));
    assert!(!serde_json::to_string(&p).unwrap().contains("tipps"), "ohne Tipps ist der Plan wie früher");
    // Eine ältere App kennt das Feld nicht und liest den Rest.
    #[derive(Deserialize)]
    struct AlteLoesung {
        kennung: String,
        werte: Werte,
    }
    p.pflege(&b, &lage(0, 60), HEUTE);
    let json = serde_json::to_string(&p.fassung(&b).tage["2026-12-25"][&CHARAKTER]).unwrap();
    let alt: AlteLoesung = serde_json::from_str(&json).unwrap();
    assert!(!alt.kennung.is_empty() && !alt.werte.titel.is_empty());
}

#[test]
fn namen_werden_erkannt() {
    assert_eq!(namensworte("Der Rote Hafen"), ["rote", "hafen"]);
    assert_eq!(namensworte("Aya"), ["aya"]);
    assert_eq!(namensworte("Turm über dem See"), ["turm"]);
}

/// Vom Einlesen bis zum Zurückhalten, an echten Dateien.
#[test]
fn einlesen_prueft_quelle_titel_und_sicht() {
    let (_ort, b, mut v) = bereich_mit_welt();
    let o = b.artikel_ordner();
    let viel = "wort ".repeat(60);
    let schreibe = |k: &str, t: &str, geheim: &str, erster: &str| {
        let kopf = if geheim.is_empty() { String::new() } else { format!("absaetze:\n  {geheim}:\n    sicht: spielleiter\n") };
        let text = format!("<!--^ab0001-->\n{erster}\n\n<!--^ab0002-->\nZweiter   Absatz\nmit Umbruch.\n\nOhne eigene Kennung.\n\n<!--^ab0003-->\n{viel}");
        fs::write(o.join(format!("{t}.md")), artikel(k, t, "lebewesen", "NPC", &kopf, &text)).unwrap();
    };
    for (k, t) in [("mensch0001", "Alba Nordwind"), ("mensch0002", "Benno Kiesel"), ("mensch0003", "Cilla Torf"), ("mensch0004", "Dario Lamm")] {
        schreibe(k, t, "", "Erster Absatz.");
    }
    for i in 0..3 {
        let links = (1..=4).map(|n| format!("[x](artikel:mensch000{n})")).collect::<Vec<_>>().join(" ");
        fs::write(o.join(format!("Nennt {i}.md")), artikel(&format!("nennt000{i}"), &format!("Nennt {i}"), "schriften", "", "", &links)).unwrap();
    }
    v.aktualisiere().unwrap();
    let aufbau = b.aufbau().unwrap();
    let eins = pruefsumme("Erster Absatz.");
    let zwei = pruefsumme("Zweiter Absatz mit Umbruch. Ohne eigene Kennung.");
    let eintrag = |k: &str, letzter: &str, summe: &str| {
        let tipp = |text: &str, absatz: &str, s: &str| serde_json::json!({ "text": text, "quellen": [{ "artikel": k, "absatz": absatz, "pruefsumme": s }] });
        serde_json::json!({ "nummer": "C001", "art": "charakter", "reste": [100, 30, 5, 1], "tipps": [tipp("Vage Spur", "ab0001", &eins), tipp("Engere Spur", "ab0002", &zwei), tipp("Dritte Spur", "ab0001", &eins), tipp(letzter, "ab0001", summe)] })
    };
    let datei = |artikel: serde_json::Value| Tippdatei::lies(serde_json::json!({ "formatversion": 1, "stand": "2026-12-15", "artikel": artikel }).to_string().as_bytes()).unwrap();
    let lies_ein = |v: &Verzeichnis, d: Tippdatei| {
        let offen = v.fuer(&Betrachter::Zuschauer);
        b.lies_tipps_ein(vec![d], &bestand(v, &offen, &aufbau), v, &offen).unwrap()
    };
    let mut zu_kurz = eintrag("mensch0003", "x", &eins);
    zu_kurz["tipps"].as_array_mut().unwrap().pop();
    let bericht = lies_ein(
        &v,
        datei(serde_json::json!({
            "mensch0001": eintrag("mensch0001", "Klare Spur", &eins),
            "mensch0002": eintrag("mensch0002", "Der Ruf des Kiesels", &eins),
            "mensch0003": zu_kurz,
            "mensch0004": eintrag("mensch0004", "Klare Spur", "00ff"),
            "gibtsnicht1": eintrag("mensch0001", "Klare Spur", &eins),
        })),
    );
    assert_eq!(bericht, Einlesebericht { uebernommen: 1, verborgen: 0, geaendert: 1, titel: 1, unvollstaendig: 1, unbekannt: 1 });
    let roh = fs::read(b.ordner.join(TIPPDATEI)).unwrap();
    assert!(!String::from_utf8_lossy(&roh).contains("Spur"), "nicht im Klartext");

    let stand = |v: &Verzeichnis| {
        let offen = v.fuer(&Betrachter::Zuschauer);
        b.tipplage(v, &offen).unwrap().stand(&bestand(v, &offen, &aufbau), &b.raetselplan().unwrap())[0].clone()
    };
    assert_eq!(stand(&v), Tippstand { art: CHARAKTER, geeignet: 4, vollstaendig: 1, geaendert: 0, aktiv: false });
    // Die übrigen drei kommen nach: Jetzt haben alle Tipps.
    let rest = lies_ein(&v, datei(serde_json::json!({ "mensch0002": eintrag("mensch0002", "Klare Spur", &eins), "mensch0003": eintrag("mensch0003", "Klare Spur", &eins), "mensch0004": eintrag("mensch0004", "Klare Spur", &eins) })));
    assert_eq!((rest.uebernommen, stand(&v).aktiv), (3, true));

    // Geänderter Text: Die Tipps bleiben und werden gezählt. Geheimer: Sie gelten nicht mehr.
    schreibe("mensch0001", "Alba Nordwind", "", "Neuer Absatz.");
    schreibe("mensch0002", "Benno Kiesel", "ab0002", "Erster Absatz.");
    v.aktualisiere().unwrap();
    assert_eq!(stand(&v), Tippstand { art: CHARAKTER, geeignet: 4, vollstaendig: 3, geaendert: 1, aktiv: false });
    let nochmal = lies_ein(&v, datei(serde_json::json!({ "mensch0002": eintrag("mensch0002", "Klare Spur", &eins) })));
    assert_eq!((nochmal.uebernommen, nochmal.verborgen), (0, 1));
}

#[test]
fn zwei_geraete_vereinen_ihre_tipps() {
    let tmp = tempfile::tempdir().unwrap();
    let pfad = tmp.path().join(TIPPDATEI);
    let vorrat = |l: &[(&str, &str, u64)]| Tippvorrat { artikel: l.iter().map(|(k, t, zeit)| (k.to_string(), Eintrag { tipps: vier(t), zeit: *zeit })).collect() };
    let schreibe = |v: &Tippvorrat| ablage::schreibe_atomar(&pfad, &verschliesse(v, TIPPDATEI)).unwrap();
    schreibe(&vorrat(&[("a", "alt", 1), ("b", "neu", 5)]));
    let dort = verschliesse(&vorrat(&[("a", "neu", 2), ("b", "alt", 4), ("c", "neu", 1)]), TIPPDATEI);
    assert!(vereine_tippdatei(&pfad, &dort).unwrap());
    let da: Tippvorrat = oeffne_datei(&ablage::lies_bytes(&pfad).unwrap(), TIPPDATEI).unwrap();
    assert_eq!(da, vorrat(&[("a", "neu", 2), ("b", "neu", 5), ("c", "neu", 1)]));
    assert!(!vereine_tippdatei(&pfad, b"kaputt").unwrap());
}

#[test]
fn unlesbare_dateien_nennen_keinen_inhalt() {
    for (bytes, wort) in [(&b"Alba Nordwind"[..], "beschädigt"), (br#"{"formatversion":2,"artikel":{}}"#, "andere Version")] {
        let f = Tippdatei::lies(bytes).unwrap_err().to_string();
        assert!(f.contains(wort) && !f.contains("Alba"), "{f}");
    }
    assert!(Tippdatei::lies("\u{feff}{\"formatversion\":1,\"artikel\":{}}".as_bytes()).is_ok());
}
