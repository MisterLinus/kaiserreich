use super::*;
use crate::bogen::{Beitrag, Seite, Wahl};
use crate::kampagne::{Ereignis, Fraktion, Platz, Quest, Schritt, Sitzung, Sympathie, Ziel};
use crate::regelwerk::tests::garten;
use crate::rueckgabe::{Umfeld, lies};

fn n(id: &str) -> Nennung {
    Nennung { id: id.into(), ..Default::default() }
}

/// Was die App schreibt, kann sie auch wieder lesen, und Kontonamen stehen
/// nirgends.
#[test]
fn die_texte_enthalten_alles_und_lassen_sich_wieder_einlesen() {
    const X: &str = "figur00000001";
    let r = garten();
    let mut b = Bogen::neu("Alva");
    b.besitzer = "konto00000001".into();
    b.id = crate::kennung::Kennung::parse(X).unwrap();
    b.wahl = vec![Wahl { id: "w".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }];
    let mut k = Kampagne::neu("Das Honigfest: Teil 1");
    b.blog = vec![Beitrag { id: "b".into(), kampagne: k.id.to_string(), titel: "Erster Tag".into(), text: "Es regnet.".into(), am: 1, ..Default::default() }];
    k.plaetze = vec![Platz { id: "p1".into(), bogen: X.into(), ..Default::default() }];
    k.nur_voelker = true;
    k.voelker = vec![n("v1")];
    k.mit_fraktionen = true;
    k.seiten = vec![Seite { id: "s".into(), art: "notiz".into(), titel: "Wer es war".into(), text: "Der Fischer.".into(), ..Default::default() }];
    k.fraktionen = vec![
        Fraktion { id: "f1".into(), name: "Imker".into(), sicht: "alle".into(), charaktere: vec![n(X)], ziele: vec![Ziel { id: "z1".into(), art: "haupt".into(), text: "Honig: ernten".into(), stand: "offen".into(), ..Default::default() }], sympathien: vec![Sympathie { id: "f2".into(), wert: -1, ..Default::default() }], ..Default::default() },
        Fraktion { id: "f2".into(), name: "Fischer".into(), ..Default::default() },
    ];
    k.quests = vec![Quest { id: "q1".into(), titel: "Suche".into(), art: "haupt".into(), stand: "laeuft".into(), schritte: vec![Schritt { id: "s".into(), text: "Garten".into(), ..Default::default() }], ..Default::default() }];
    k.sitzungen = vec![Sitzung { id: "a1".into(), nummer: 1, titel: "Ankunft".into(), protokoll: "Streit am Tor.".into(), zusammenfassung: "Ihr kamt an.".into(), frei: true, charaktere: vec![n(X)], ..Default::default() }];
    k.ereignisse = vec![Ereignis { id: "e1".into(), text: "Das Tor brennt.".into(), sitzung: "a1".into(), ..Default::default() }, Ereignis { id: "e2".into(), text: "GELOESCHT".into(), weg: 5, ..Default::default() }];
    let boegen = BTreeMap::from([(X.to_string(), b)]);
    let t = texte(&[k.clone(), k.clone()], &boegen, &r);
    let alles = t.iter().map(|(p, i)| format!("{p}\n{i}")).collect::<Vec<_>>().join("\n");
    for w in ["Alva", "Wurzelvolk", "Streit am Tor.", "Das Tor brennt.", "Es regnet.", "Der Fischer.", "Suche"] {
        assert!(alles.contains(w), "{w} fehlt: {alles}");
    }
    assert!(!alles.contains("konto0") && !alles.contains("GELOESCHT"));
    let offen: String = t.iter().filter(|(p, _)| p.contains("/texte_spieler/")).map(|(_, i)| i.as_str()).collect();
    assert!(offen.contains("Ihr kamt an.") && !offen.contains("Streit"));
    assert_eq!(t.keys().filter(|p| p.ends_with("/kampagne.yaml")).count(), 2, "gleicher Name, zwei Ordner");

    // Schreiben, einlesen: nichts Neues außer der Kennung der Lieferung.
    let tmp = tempfile::tempdir().unwrap();
    let (daten, ziel) = (tmp.path().join("Daten"), tmp.path().join(ORDNER));
    std::fs::create_dir_all(&daten).unwrap();
    let mut s = crate::wikitexte::Schreiber::neu(&ziel, &daten).mit(BEIGABEN);
    s.gleiche_ab(&t, &Default::default()).unwrap();
    assert!(ziel.join("LIESMICH.md").is_file() && !ziel.join("suche.py").exists());
    let erster = t.keys().next().unwrap().split('/').next().unwrap();
    let v = lies(&ziel.join(erster), &Umfeld { regeln: &r, artikel: &|_, _| None }).unwrap().vorschau(&k);
    assert!(v.geht && v.maengel.is_empty(), "{:?}", v.maengel);
    assert_eq!(v.zeilen.iter().map(|z| z.id.as_str()).collect::<Vec<_>>(), ["kennung"], "{:?}", v.zeilen);
    std::fs::write(ziel.join("eigenes.txt"), "meins").unwrap();
    assert!(s.entferne().unwrap());
    assert_eq!(std::fs::read_dir(&ziel).unwrap().count(), 1);
}

/// 0.6.12: Im Stand stehen auch die Werkzeuge, was die Spieler in ein Buch
/// geschrieben haben, und alle Werte der Charaktere nach den eigenen Regeln.
#[test]
fn werkzeuge_und_bogenwerte_stehen_im_stand() {
    use crate::bogen::{Buchfeld, Bucheintrag, Versuch};
    use crate::kampagne::{Feld, Register, Werkzeug, Werkzeugzeile};
    const X: &str = "figur00000001";
    let r = garten();
    let mut k = Kampagne::neu("Das Honigfest");
    let mut b = Bogen::neu("Alva");
    b.besitzer = "konto00000001".into();
    b.id = crate::kennung::Kennung::parse(X).unwrap();
    b.wahl = vec![Wahl { id: "w".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }];
    b.bucheintraege = vec![Bucheintrag {
        id: "e1".into(),
        buch: format!("{}/buch1", k.id.als_str()),
        register: "Beete".into(),
        name: "Das Beet am Zaun".into(),
        felder: vec![Buchfeld { id: "Lage".into(), wert: "sonnig".into(), ..Default::default() }],
        versuche: vec![Versuch { id: "1".into(), gut: true, ..Default::default() }, Versuch { id: "2".into(), ..Default::default() }],
        ..Default::default()
    }];
    k.plaetze = vec![Platz { id: "p1".into(), bogen: X.into(), ..Default::default() }];
    k.werkzeuge = vec![
        Werkzeug {
            id: "guertel".into(),
            art: "faecher".into(),
            name: "Gartengürtel".into(),
            anzahl: 3,
            bogen: X.into(),
            sicht: "zugeordnet".into(),
            zeilen: vec![Werkzeugzeile { id: "z1".into(), platz: 1, name: "Gießkanne".into(), felder: vec![Feld { id: "Herkunft".into(), wert: "Vom Markt".into(), ..Default::default() }], ..Default::default() }, Werkzeugzeile { id: "z2".into(), name: "Verborgene Schere".into(), verdeckt: true, ..Default::default() }],
            ..Default::default()
        },
        Werkzeug { id: "buch1".into(), art: "buch".into(), name: "Gartenbuch".into(), sicht: "alle".into(), register: vec![Register { id: "Beete".into(), ..Default::default() }], ..Default::default() },
    ];
    let boegen = BTreeMap::from([(X.to_string(), b)]);
    let t = texte(std::slice::from_ref(&k), &boegen, &r);
    let datei = |ende: &str| t.iter().find(|(p, _)| p.ends_with(ende)).map(|(_, i)| i.as_str()).unwrap_or_else(|| panic!("{ende} fehlt: {:?}", t.keys().collect::<Vec<_>>()));
    let w = datei("/werkzeuge.yaml");
    for wort in ["Gartengürtel", "Gießkanne", "Vom Markt", "Verborgene Schere", "nur_spielleitung: true", "gehoert_zu: Alva", "Das Beet am Zaun", "sonnig", "gelungen: 1", "misslungen: 1"] {
        assert!(w.contains(wort), "{wort} fehlt in:\n{w}");
    }
    let c = datei("/charaktere/Alva.yaml");
    assert!(c.contains("level: 0") && c.contains("Geduld: '6'") || c.contains("Geduld: \"6\"") || c.contains("Geduld: 6"), "{c}");
    assert!(!t.values().any(|i| i.contains("konto0")), "Kontonamen stehen nie darin");
    // Der Stand lässt sich weiter als Lieferung lesen: Die neuen Dateien stören nicht.
    let tmp = tempfile::tempdir().unwrap();
    let (daten, ziel) = (tmp.path().join("Daten"), tmp.path().join(ORDNER));
    std::fs::create_dir_all(&daten).unwrap();
    crate::wikitexte::Schreiber::neu(&ziel, &daten).mit(BEIGABEN).gleiche_ab(&t, &Default::default()).unwrap();
    let erster = t.keys().next().unwrap().split('/').next().unwrap();
    let v = lies(&ziel.join(erster), &Umfeld { regeln: &r, artikel: &|_, _| None }).unwrap().vorschau(&k);
    assert!(v.geht && v.maengel.is_empty(), "{:?}", v.maengel);
}

/// 0.6.12: Eine Lieferung nennt den Stand, auf dem sie beruht. Hat sich die
/// Kampagne seither geändert, sagt die Vorschau das.
#[test]
fn eine_lieferung_auf_altem_stand_faellt_auf() {
    let r = garten();
    let mut k = Kampagne::neu("Das Honigfest");
    let t = texte(std::slice::from_ref(&k), &BTreeMap::new(), &r);
    let tmp = tempfile::tempdir().unwrap();
    let (daten, ziel) = (tmp.path().join("Daten"), tmp.path().join(ORDNER));
    std::fs::create_dir_all(&daten).unwrap();
    crate::wikitexte::Schreiber::neu(&ziel, &daten).mit(BEIGABEN).gleiche_ab(&t, &Default::default()).unwrap();
    let erster = t.keys().next().unwrap().split('/').next().unwrap();
    let l = lies(&ziel.join(erster), &Umfeld { regeln: &r, artikel: &|_, _| None }).unwrap();
    assert!(!l.vorschau(&k).veraltet, "gleicher Stand");
    k.kurz = "Inzwischen geändert".into();
    assert!(l.vorschau(&k).veraltet, "die App hat seither etwas geändert");
}

/// 0.6.12: Zu den Bildern steht im Stand, wo sie liegen.
#[test]
fn bilder_stehen_mit_ihrem_ort_im_stand() {
    let mut k = Kampagne::neu("Das Honigfest");
    k.aussehen.bild = "bild-abc.png".into();
    let t = texte_mit_bildern(std::slice::from_ref(&k), &BTreeMap::new(), &garten(), &|_, d| Some(std::path::PathBuf::from("ablage").join(d)));
    let b = t.iter().find(|(p, _)| p.ends_with("/bilder.yaml")).map(|(_, i)| i.as_str()).expect("bilder.yaml fehlt");
    assert!(b.contains("bild-abc.png") && b.contains("ablage"), "{b}");
    assert!(!texte(std::slice::from_ref(&k), &BTreeMap::new(), &garten()).keys().any(|p| p.ends_with("/bilder.yaml")), "ohne Ort keine Liste");
}

/// 0.6.12: Hat die Spielleitung dieselbe Stelle geändert, seit das Projekt
/// gelesen hat, zeigt genau diese Zeile alle Fassungen und ist nicht angehakt.
#[test]
fn dieselbe_stelle_zeigt_beide_fassungen() {
    let r = garten();
    let damals = Kampagne::neu("Das Honigfest");
    let mut liefert = damals.clone();
    liefert.kurz = "Vorschlag des Projekts".into();
    let t = texte(std::slice::from_ref(&liefert), &BTreeMap::new(), &r);
    let tmp = tempfile::tempdir().unwrap();
    let (daten, ziel) = (tmp.path().join("Daten"), tmp.path().join(ORDNER));
    std::fs::create_dir_all(&daten).unwrap();
    crate::wikitexte::Schreiber::neu(&ziel, &daten).mit(BEIGABEN).gleiche_ab(&t, &Default::default()).unwrap();
    let erster = t.keys().next().unwrap().split('/').next().unwrap();
    let l = lies(&ziel.join(erster), &Umfeld { regeln: &r, artikel: &|_, _| None }).unwrap();
    let mut heute = damals.clone();
    heute.kurz = "Von der Spielleitung geändert".into();
    let v = l.vorschau_seit(&heute, Some(&damals));
    let z = v.zeilen.iter().find(|z| z.id == "kurz").expect("Zeile fehlt");
    assert!(z.geaendert && !z.an, "{z:?}");
    assert_eq!((z.damals.as_str(), z.vorher.as_str(), z.nachher.as_str()), ("", "Von der Spielleitung geändert", "Vorschlag des Projekts"));
    // Ohne eigene Änderung bleibt die Zeile, wie sie war.
    let v = l.vorschau_seit(&damals, Some(&damals));
    assert!(v.zeilen.iter().all(|z| !z.geaendert));
}
