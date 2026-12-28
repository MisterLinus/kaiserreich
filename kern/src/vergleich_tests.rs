//! Alles erfunden: der Garten aus den Regelwerktests.

use super::*;
use crate::bogen::{Abweichung, Aufstieg, Formel, Gegenstand, Wahl};
use crate::regelwerk::Glied;
use crate::regelwerk::tests::garten;

fn rosa() -> Bogen {
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![Wahl { id: "w".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }];
    b.aufstiege = (0..=2).map(|level| Aufstieg { id: format!("stufe-{level}"), level, ..Default::default() }).collect();
    b
}

fn plus(ziel: &str, wert: i32) -> Abweichung {
    Abweichung { id: format!("a-{ziel}"), ziel: ziel.into(), art: "plus".into(), wert: wert.into(), ..Default::default() }
}

#[test]
fn der_vergleich_zeigt_die_zahlen_des_bogens() {
    let (r, b) = (garten(), rosa());
    let (level, werte) = bogenwerte(&r, &b);
    let bogen = rechner::rechne(&r, &b);
    assert_eq!(level, 2);
    let hier: Vec<_> = werte.iter().map(|w| (w.id.clone(), w.name.clone(), w.text.clone())).collect();
    assert_eq!(hier, bogen.uebersicht(), "jeder Wert, keiner anders");
    assert!(werte.iter().all(|w| w.eigen.is_empty() && w.ohne.is_empty()));
    let art = |id: &str| werte.iter().find(|w| w.id == id).map(|w| (w.art, w.gruppe.as_str()));
    assert_eq!((art("hieb"), art("probe:p1"), art("merkmal:Nachtsicht")), (Some(("wert", "kampf")), Some(("probe", "draussen")), Some(("merkmal", ""))));
}

#[test]
fn was_von_hand_ist_und_was_nur_daraus_folgt() {
    let r = garten();
    let mut b = rosa();
    b.abweichungen = vec![plus("g2", 2)];
    let werte = bogenwerte(&r, &b).1;
    let w = |id: &str| werte.iter().find(|w| w.id == id).unwrap();
    assert_eq!((w("g2").eigen, w("g2").text.as_str(), w("g2").ohne.as_str()), ("hand", "7", "5"));
    // Der Hieb rechnet mit dem Schwung, ohne selbst geändert zu sein.
    assert_eq!(w("hieb").eigen, "folge");
    assert!(!w("hieb").ohne.is_empty() && w("hieb").ohne != w("hieb").text);
    assert_eq!((w("g3").eigen, w("g3").ohne.as_str()), ("", ""));
    // Ruht sie, zählt sie nicht und steht auch nicht da.
    b.abweichungen[0].ruht = true;
    assert!(bogenwerte(&r, &b).1.iter().all(|w| w.eigen.is_empty()));
}

#[test]
fn musterfiguren_ueber_alle_level() {
    let r = garten();
    let f = |volk: &str| Figurwahl { volk: volk.into(), unterklasse: "u1".into(), ..Default::default() };
    let m = muster(&r, &[f("v1"), f("v2")]);
    assert_eq!(m.level, 20);
    for (n, volk) in ["v1", "v2"].into_iter().enumerate() {
        for level in [0, 2, 7, 20] {
            let e = rechner::rechne(&r, &musterfigur(&r, &Figurwahl { level, ..f(volk) }));
            for w in &e.werte {
                let z = m.zeilen.iter().find(|z| z.art == "wert" && z.id == w.id).unwrap();
                assert_eq!(z.zahlen[n][level as usize], Some(w.zahl), "{volk} {level} {}", w.id);
            }
        }
    }
    assert!(m.zeilen.iter().all(|z| z.zahlen.len() == 2 && z.zahlen.iter().all(|l| l.len() == 21)));
    // Mehr als vier nimmt der Kern nicht an.
    assert_eq!(muster(&r, &vec![f("v1"); 9]).zeilen[0].zahlen.len(), 4);
}

#[test]
fn wuerfe_im_durchschnitt_und_der_sonderzuwachs_nur_wo_es_ihn_gibt() {
    let mut r = garten();
    r.eintraege.push(serde_json::from_value(serde_json::json!({ "id": "wuerfel_bonus", "liste": "zahl", "name": "Bonuswürfel", "tabelle": [{ "ab": 0, "wert": 6 }] })).unwrap());
    let b = musterfigur(&r, &Figurwahl { level: 5, volk: "v1".into(), ..Default::default() });
    // Der Garten kennt ihn nur auf Level 2.
    let wo: Vec<u32> = b.aufstiege.iter().filter(|a| a.gewaehlt.iter().any(|g| g.starts_with("bonus:"))).map(|a| a.level).collect();
    assert_eq!(wo, [2]);
    let wuerfe: i64 = b.aufstiege.iter().flat_map(|a| &a.wuerfe).filter(|w| w.wofuer == "bonus:saft").map(|w| w.ergebnis).sum();
    assert!((3..=4).contains(&wuerfe), "{wuerfe}");
    // Eine Kampagne kann weiter reichen als die Grundregeln.
    r.eintraege.push(serde_json::from_value(serde_json::json!({ "id": "stufe-40", "liste": "stufe", "name": "Level 40" })).unwrap());
    assert_eq!(letztes_level(&r), 40);
}

/// Funde des Gegenlesers, alle erfunden nachgestellt.
#[test]
fn waffen_und_ruhende_formeln_stehen_richtig_da() {
    let r = garten();
    let mit = |kennungen: &[&str]| {
        let mut b = rosa();
        b.gegenstaende = kennungen.iter().map(|k| Gegenstand { id: (*k).into(), art: "waffe".into(), vorlage: "w1".into(), name: "Harke".into(), angelegt: true, ..Default::default() }).collect();
        bogenwerte(&r, &b).1.into_iter().filter(|w| w.id.starts_with("waffe:")).map(|w| w.id).collect::<Vec<_>>()
    };
    assert_eq!(mit(&["zufall1"]), mit(&["zufall2"]), "dieselbe Waffe, dieselbe Zeile");
    assert_eq!(mit(&["a", "b"]).len(), 2);
    assert_ne!(mit(&["a", "b"])[0], mit(&["a", "b"])[1], "zwei gleiche bleiben zwei");

    let mut b = rosa();
    let formel = |ruht| Formel { id: "f".into(), ziel: "hieb".into(), glieder: vec![Glied { faktor: 3.into(), ..Default::default() }], ruht, ..Default::default() };
    let eigen = |b: &Bogen| bogenwerte(&r, b).1.iter().find(|w| w.id == "hieb").unwrap().eigen;
    b.formeln = vec![formel(false)];
    assert_eq!(eigen(&b), "formel");
    b.formeln = vec![formel(true)];
    assert_eq!(eigen(&b), "");
}
