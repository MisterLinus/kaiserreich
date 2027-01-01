//! Kopien aus festen Fassungen (0.6.26). Alles ist erfunden.

use super::*;
use crate::bogen::{Aufstieg, Beitrag, Gegenstand, Lebenseintrag, Seite, Wahl};
use crate::datenordner::Datenordner;
use crate::regelwerk::tests::garten;
use crate::spielerwelt::{Weltordner, friere_ein};

const A: &str = "konto00000001";
const S: Schreiber = Schreiber { wer: "spielleitung", geraet: "pc1" };

fn figur() -> Bogen {
    let mut b = Bogen::neu("Alva");
    b.besitzer = A.into();
    b.zustand = "gefallen".into();
    b.blume = true;
    b.kampagnen = vec!["kampagne00001/p1".into()];
    b.wahl = vec![Wahl { id: "v".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }];
    b.aufstiege = vec![Aufstieg { id: "stufe-1".into(), level: 1, am: 7, ..Default::default() }];
    b.seiten = vec![Seite { id: "s1".into(), text: "GEHEIM".into(), verdeckt: true, ..Default::default() }];
    b.blog = vec![Beitrag { id: "b1".into(), ..Default::default() }];
    b.lebenslauf = vec![Lebenseintrag { id: "l1".into(), ..Default::default() }];
    b
}

#[test]
fn die_kopie_ist_frei_und_das_original_bleibt() {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    let (boegen, welt) = (Bogenordner::neu(&daten).unwrap(), Weltordner::neu(&daten).unwrap());
    let mut b = figur();
    let jpeg = |x: u8| vec![0xFF, 0xD8, 0xFF, x];
    b.bild = boegen.lege_bild(&b.id, &jpeg(1)).unwrap();
    b.gegenstaende = vec![Gegenstand { id: "g".into(), name: "Hut".into(), bild: boegen.lege_bild(&b.id, &jpeg(2)).unwrap(), ..Default::default() }];
    let b = boegen.speichere(None, &b, S).unwrap();
    let f = welt.friere(&garten(), &b, "", &|_| true, 5).unwrap();
    welt.lege_fest_ab(&f).unwrap();
    let vorher = welt.lies_fest(&b.id, &f.id).unwrap();
    let bild = |n: &str| welt.archivbild(&b.id, n).and_then(|p| std::fs::read(p).ok());
    let k = lege_an(&boegen, &f.spieler, A, "Alva (Kopie)", &bild, Schreiber { wer: A, geraet: "sp" }).unwrap();
    assert_eq!((k.name.as_str(), k.art.as_str(), k.besitzer.as_str(), k.zustand.as_str()), ("Alva (Kopie)", "baukasten", A, ""));
    assert!(k.id != b.id && !k.blume && k.kampagnen.is_empty() && k.blog.is_empty() && k.lebenslauf.is_empty());
    assert!(!k.als_text().contains("GEHEIM"));
    assert_eq!(std::fs::read(boegen.bildpfad(&k.id, &k.bild).unwrap()).unwrap(), jpeg(1));
    assert_eq!(std::fs::read(boegen.bildpfad(&k.id, &k.gegenstaende[0].bild).unwrap()).unwrap(), jpeg(2));
    assert_eq!((welt.lies_fest(&b.id, &f.id).unwrap(), boegen.lies(&b.id).unwrap()), (vorher, b));
    // Ihr Lebenslauf beginnt neu.
    assert!(crate::lebenslauf::lebenslauf(&daten, &k, false).unwrap().is_empty());
}

#[test]
fn die_vorschau_nennt_was_heute_anders_ist() {
    let f = friere_ein(&garten(), &figur(), "", &|_| true, 5);
    assert_eq!(vorschau(&garten(), &f.leitung), Kopievorschau::default(), "gleiche Regeln, gleiche Zahlen");
    let mut r = garten();
    r.eintraege.retain(|e| e.id != "v1");
    let v = vorschau(&r, &f.leitung);
    assert_eq!(v.fehlt, ["Wurzelvolk"]);
    assert!(v.werte.iter().any(|w| w.0 == "Geduld" && w.1 != w.2), "{v:?}");
}
