//! „Auf Null“ mit einem erfundenen Charakter.

use super::*;
use crate::bogen::{Abweichung, Aufstieg, Begleiter, Faehigkeit, Formel, Gegenstand, Punkte, Schutz, Seite, Stufe, Uebernommen, Verbrauch, Vorrat, Wahl, Wurf};
use crate::bruch::Bruch;
use crate::rechner::rechne;
use crate::regelwerk::Glied;
use crate::regelwerk::tests::garten;

fn wahl(id: &str, art: &str, vorlage: &str, von_hand: bool) -> Wahl {
    Wahl { id: id.into(), art: art.into(), vorlage: vorlage.into(), von_hand, ..Default::default() }
}
fn frei(id: &str, ziel: &str, ruht: bool) -> Abweichung {
    Abweichung { id: id.into(), ziel: ziel.into(), art: "plus".into(), wert: Bruch::ganz(3), grund: "Segen".into(), ruht, ..Default::default() }
}
fn kunst(id: &str, art: &str) -> Faehigkeit {
    Faehigkeit { id: id.into(), art: art.into(), name: format!("Fähigkeit {id}"), ..Default::default() }
}

fn voller() -> Bogen {
    Bogen {
        titel: "die Geduldige".into(),
        besitzer: "konto1".into(),
        bild: "bild-1.jpg".into(),
        kampagnen: vec!["k/p1".into()],
        wahl: vec![wahl("volk-v1", "volk", "v1", false), wahl("skill-s1", "skill", "s1", false), wahl("skill-s2", "skill", "s2", true)],
        grundwerte: vec![Punkte { id: "g1".into(), punkte: 2, ..Default::default() }],
        proben: vec![Punkte { id: "p1".into(), punkte: 4, ..Default::default() }],
        aufstiege: vec![
            Aufstieg { id: "stufe-0".into(), wuerfe: vec![Wurf { wofuer: "start:leben".into(), ergebnis: 5, ..Default::default() }], ..Default::default() },
            Aufstieg { id: "stufe-3".into(), level: 3, dazu: vec!["buff".into(), "buffzahl".into()], ..Default::default() },
        ],
        faehigkeiten: vec![kunst("z", "zauber"), kunst("kk", "kampfkunst"), kunst("buff", "buff"), kunst("e", "eigen")],
        gegenstaende: vec![Gegenstand { id: "geld".into(), art: "geld".into(), anzahl: Bruch::ganz(50), ..Default::default() }],
        abweichungen: vec![frei("a1", "g2", false), frei("a2", "g2", true), frei("buffzahl", "g3", false)],
        formeln: vec![Formel { id: "f1".into(), ziel: "zaehler:x/y".into(), glieder: vec![Glied { faktor: Bruch::ganz(7), ..Default::default() }], ..Default::default() }],
        uebernommen: vec![Uebernommen { id: "u1".into(), ziel: "level".into(), zahl: Some(Bruch::ganz(9)), ..Default::default() }],
        vorraete: vec![Vorrat { id: "leben".into(), aktuell: Some(Bruch::ganz(1)), ..Default::default() }],
        verbraucht: vec![Verbrauch { id: "z@kampf".into(), ..Default::default() }],
        schutz: vec![Schutz { id: "r1".into(), art: "resistenz".into(), name: "Frost".into(), ..Default::default() }],
        seiten: vec![
            Seite { id: "n1".into(), art: "notiz".into(), text: "Nicht vergessen.".into(), ..Default::default() },
            Seite { id: "pf".into(), art: "pfad".into(), stufen: vec![Stufe { id: "st1".into(), geschafft: true, wirkung: vec![frei("w1", "g1", false)], ..Default::default() }, Stufe { id: "st2".into(), ..Default::default() }], ..Default::default() },
        ],
        begleiter: vec![Begleiter { id: "igel".into(), name: "Igel".into(), ..Default::default() }],
        ..Bogen::neu("Alva")
    }
}

#[test]
fn der_besitz_bleibt_und_der_rest_beginnt_von_vorn() {
    let vorher = voller();
    let b = auf_null(&vorher);
    assert!(b.wahl.is_empty() && b.grundwerte.is_empty() && b.proben.is_empty() && b.aufstiege.is_empty() && b.faehigkeiten.is_empty());
    assert!(b.uebernommen.is_empty() && b.verbraucht.is_empty() && b.vorraete.is_empty() && b.pruefliste.is_empty());
    assert_eq!((&b.id, &b.name, &b.titel, &b.besitzer, &b.bild), (&vorher.id, &vorher.name, &vorher.titel, &vorher.besitzer, &vorher.bild));
    assert_eq!((&b.kampagnen, &b.gegenstaende, &b.begleiter, &b.seiten[0]), (&vorher.kampagnen, &vorher.gegenstaende, &vorher.begleiter, &vorher.seiten[0]));
    // Gerechnet steht er da wie einer, an dem noch niemand etwas gewählt hat.
    let (r, leer) = (garten(), Bogen { gegenstaende: vorher.gegenstaende.clone(), ..Bogen::neu("Alva") });
    let (ist, soll) = (rechne(&r, &b), rechne(&r, &leer));
    assert_eq!(ist.level, 0);
    assert_eq!(ist.uebersicht(), soll.uebersicht());
    assert!(ist.eigene.is_empty());
}

#[test]
fn von_hand_eingetragenes_wartet_ausgeschaltet() {
    let b = auf_null(&voller());
    assert_eq!(b.abweichungen.iter().map(|a| (a.id.as_str(), a.ruht, a.genullt)).collect::<Vec<_>>(), [("a1", true, true), ("a2", true, false)], "der Buff vom Aufstieg geht mit ihm");
    assert!(b.formeln[0].ruht && b.formeln[0].genullt);
    assert_eq!(b.seiten[1].stufen.iter().map(|s| (s.geschafft, s.genullt)).collect::<Vec<_>>(), [(false, true), (false, false)]);
    assert_eq!(b.ausgeschaltet.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["wahl-skill-s2", "faehigkeit-e", "schutz-r1"]);
    // Ein zweites Mal ändert nichts mehr.
    assert_eq!(auf_null(&b), b);
}

/// Verdecktes bleibt verdeckt: Beim Spieler steht davon weder Name noch Kennung.
#[test]
fn verdecktes_bleibt_auch_ausgeschaltet_verdeckt() {
    let mut b = voller();
    b.wahl.push(Wahl { verdeckt: true, ..wahl("skill-GEHEIM", "skill", "GEHEIM", true) });
    b.faehigkeiten.push(Faehigkeit { verdeckt: true, ..kunst("GEHEIM", "eigen") });
    b.schutz.push(Schutz { id: "GEHEIM".into(), verdeckt: true, ..Default::default() });
    let neu = auf_null(&b);
    assert_eq!(neu.ausgeschaltet.iter().filter(|a| a.verdeckt).count(), 3);
    let seiner = crate::bogenreise::fuer_spieler(&neu, None);
    assert!(!serde_json::to_string(&seiner).unwrap().contains("GEHEIM"), "LECK");
    assert_eq!(seiner.ausgeschaltet.len() + 3, neu.ausgeschaltet.len());
}

/// 0.6.23: Bis 0.6.22 verschwand hier der Geldbeutel.
#[test]
fn das_geld_bleibt_im_beutel() {
    let mut b = Bogen::neu("Rosa");
    b.vorraete = vec![crate::bogen::Vorrat { id: "geld:knopf".into(), aktuell: Some(Bruch::ganz(12)), ..Default::default() }, crate::bogen::Vorrat { id: "leben".into(), aktuell: Some(Bruch::ganz(3)), ..Default::default() }];
    b.beute = vec![crate::bogen::Beute { id: "v".into(), geld: [("knopf".to_string(), 5)].into(), ..Default::default() }];
    let neu = auf_null(&b);
    assert_eq!((neu.muenzen("knopf"), neu.vorraete.len()), (Bruch::ganz(17), 1));
}
