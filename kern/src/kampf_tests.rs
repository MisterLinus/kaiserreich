//! Kampfansicht und Aufstieg an erfundenen Figuren nach den Gartenregeln.

use super::*;
use crate::bogen::{Gegenstand, Verbrauch, Vorrat, Wahl};
use crate::regelwerk::Wirkung;
use crate::regelwerk::tests::garten;

fn regeln() -> Regelwerk {
    let mut r = garten();
    let mehr = serde_json::json!([
        { "id": "kampfkunst_je_kampf", "liste": "zahl", "name": "Je Kampf", "formel": [{ "faktor": 1 }] },
        { "id": "abwehrzaehler", "liste": "zahl", "name": "Duckzähler", "bezug": ["hieb"] },
        { "id": "wuerfel_bonus", "liste": "zahl", "name": "Würfel", "tabelle": [{ "ab": 2, "wert": 4 }] },
        { "id": "kk-gabe", "liste": "kampfkunst", "name": "Rosenwall", "aktionsarten": ["reaktiv"] },
        { "id": "kk-frei", "liste": "kampfkunst", "name": "Gießkannenwurf", "bezug": ["v1"], "aktionsarten": ["neben"], "begrenzungen": [{ "je": "kampf", "anzahl": 2 }] },
        { "id": "t1", "liste": "kampftechnik", "name": "Harkenzug", "bezug": ["w1"], "aktionsarten": ["haupt"], "begrenzungen": [{ "je": "kampf", "anzahl": 1 }] },
        { "id": "t2", "liste": "kampftechnik", "name": "Rundumharken", "gruppe": "Nah allgemein", "aktionsarten": ["haupt"] },
        { "id": "t3", "liste": "kampftechnik", "name": "Weitwurf", "gruppe": "Fern allgemein", "aktionsarten": ["haupt"] },
        { "id": "w2", "liste": "waffe", "name": "Spaten", "gruppe": "Nah schwer", "felder": { "Schaden": "1W4" }, "formel": [{ "von": "g1", "faktor": 1 }] },
        { "id": "st", "liste": "faehigkeit", "gruppe": "Standardaktion", "name": "Gießen", "aktionsarten": ["neben"] },
        { "id": "e2", "liste": "element", "name": "Staub" },
        { "id": "e3", "liste": "element", "name": "Reif", "bezug": ["e1"] },
        { "id": "z1", "liste": "zauber", "name": "Morgentau", "element": "e1", "aktionsarten": ["schnell"], "begrenzungen": [{ "je": "tag", "anzahl": 3 }], "kosten": [{ "vorrat": "saft", "menge": 10 }] },
        { "id": "stufe-2", "liste": "stufe", "name": "Level 2", "text": "Mehr Saft", "wirkungen": [{ "ab_level": 2, "ziel": "wahl:kampfkunst", "art": "plus", "wert": 1 }] }
    ]);
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(mehr).unwrap());
    let dazu = |r: &mut Regelwerk, id: &str, w: &str| r.eintraege.iter_mut().find(|e| e.id == id).unwrap().wirkungen.extend(serde_json::from_str::<Vec<crate::regelwerk::Wirkung>>(w).unwrap());
    dazu(&mut r, "k1", r#"[{ "ab_level": 0, "ab_level_neben": 11, "ziel": "gibt:kk-gabe", "art": "hat" }]"#);
    dazu(&mut r, "u1", r#"[{ "ziel": "kosten:saft", "art": "mal", "wert": "3/4", "wenn": "eigenes_element" }, { "ziel": "kosten:saft", "art": "mal", "wert": "5/4", "wenn": "anderes_element" }]"#);
    dazu(&mut r, "v1", r#"[{ "ab_level": 1, "ziel": "aktionsart:kk-frei", "art": "statt", "statt": "neben", "je": "schnell" }]"#);
    r
}

fn wahl(art: &str, id: &str) -> Wahl {
    Wahl { id: format!("{art}-{id}"), art: art.into(), vorlage: id.into(), ..Default::default() }
}

fn figur(level: u32) -> Bogen {
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("volk", "v1"), wahl("unterklasse", "u1"), wahl("kampfkunst", "kk-frei")];
    b.aufstiege = (0..=level).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() }).collect();
    b
}

fn von<'a>(k: &'a Kampf, id: &str) -> &'a Aktion {
    k.aktionen.iter().find(|a| a.id == id).unwrap_or_else(|| panic!("{id} fehlt in {:?}", k.aktionen.iter().map(|a| &a.id).collect::<Vec<_>>()))
}

fn zeige(b: &Bogen) -> Kampf {
    let r = regeln();
    kampf(&r, b, &rechne(&r, b))
}

#[test]
fn alles_steht_in_seinem_block_und_zaehlt_seine_grenze() {
    let mut b = figur(0);
    b.verbraucht = vec![Verbrauch { id: "kk-frei@kampf".into(), faehigkeit: "kk-frei".into(), anzahl: 1, je: "kampf".into(), ..Default::default() }];
    let k = zeige(&b);
    let grenzen = |a: &Aktion| a.grenzen.iter().map(|g| (g.je.clone(), g.anzahl, g.benutzt)).collect::<Vec<_>>();
    assert_eq!((von(&k, "kk-gabe").quelle.as_str(), grenzen(von(&k, "kk-gabe"))), ("Gärtner", vec![("kampf".into(), 1, 0)]), "von selbst, einmal je Kampf");
    assert_eq!((von(&k, "kk-frei").aktionsarten.clone(), grenzen(von(&k, "kk-frei"))), (vec!["neben".to_string()], vec![("kampf".into(), 2, 1)]));
    assert_eq!(von(&k, "kk-frei").quelle, "Wurzelvolk");
    assert_eq!(von(&k, "st").art, "standard");
    assert_eq!(von(&zeige(&figur(1)), "kk-frei").aktionsarten, ["schnell"], "das Volk macht sie ab Level 1 schneller");
}

#[test]
fn zwei_waffen_haben_je_eigene_werte_und_ihre_technik() {
    let mut b = figur(0);
    let waffe = |id: &str, v: &str, an: bool| Gegenstand { id: id.into(), art: "waffe".into(), vorlage: v.into(), angelegt: an, ..Default::default() };
    b.gegenstaende = vec![waffe("a", "w1", true), waffe("b", "w2", true), waffe("c", "w2", false)];
    b.gegenstaende[1].felder.insert("Schaden".into(), "1W6+1".into());
    let k = zeige(&b);
    // Ungeübt kostet 4: Harke mit Schwung 5, Spaten mit Geduld 6.
    assert_eq!((von(&k, "a").angriff, von(&k, "b").angriff), (Some(1), Some(2)));
    assert_eq!(von(&k, "b").felder["Schaden"], "1W6+1", "der eigene Schaden gilt vor dem der Regeln");
    assert_eq!(von(&k, "t1").quelle, "Harke");
    assert_eq!(["a", "b", "t1"].map(|i| von(&k, i).zu.as_str()), ["a", "b", "a"], "die Technik gehört zu ihrer Waffe");
    assert!(!von(&k, "t2").zu.is_empty(), "auch eine Technik der ganzen Gattung");
    let ids: Vec<&str> = k.aktionen.iter().map(|a| a.id.as_str()).collect();
    assert!(ids.contains(&"t2") && !ids.contains(&"t3") && !ids.contains(&"c"), "{ids:?}");
}

#[test]
fn ein_begleiter_wirkt_nur_wenn_er_dabei_ist() {
    use crate::bogen::{Abweichung, Begleiter, Kachelzeile, Seite, Stufe};
    let r = regeln();
    let kann = |id: &str| Faehigkeit { id: id.into(), name: "Biss".into(), aktionsarten: vec!["haupt".into()], ..Default::default() };
    let gibt = |n: i32| vec![Abweichung { id: format!("w{n}"), ziel: "saft".into(), art: "plus".into(), wert: Bruch::ganz(n), ..Default::default() }];
    let sieht = |b: &Bogen| {
        let e = rechne(&r, b);
        let k = kampf(&r, b, &e);
        (e.wert("saft").unwrap().zahl, k.begleitung.iter().map(|x| (x.name.clone(), x.aktionen.len())).collect::<Vec<_>>(), k.aktionen.iter().filter(|a| a.name == "Biss").count())
    };
    let mut b = figur(0);
    let ohne = sieht(&b).0;
    b.begleiter = vec![Begleiter { id: "x".into(), name: "Moppel".into(), faehigkeiten: vec![kann("f1")], wirkung: gibt(4), ..Default::default() }];
    // Seine Fähigkeit steht bei ihm, nicht unter denen des Charakters.
    assert_eq!(sieht(&b), (ohne + 4, vec![("Moppel".into(), 1)], 0));
    b.begleiter[0].ruht = true;
    assert_eq!(sieht(&b), (ohne, vec![], 0));
    // Eine zweite Form gilt, solange sie eingeschaltet ist.
    b.seiten = vec![Seite { id: "s".into(), art: "form".into(), stufen: vec![Stufe { id: "t".into(), titel: "Wolf".into(), geschafft: true, faehigkeiten: vec![kann("f2")], wirkung: gibt(3), ..Default::default() }], zeilen: vec![Kachelzeile::default()], ..Default::default() }];
    assert_eq!(sieht(&b), (ohne + 3, vec![], 1));
    b.seiten[0].stufen[0].geschafft = false;
    assert_eq!(sieht(&b), (ohne, vec![], 0));
}

#[test]
fn ein_variables_element_waehlt_man_beim_wirken() {
    let mut r = regeln();
    r.eintraege.push(serde_json::from_value(serde_json::json!({ "id": "frei", "liste": "element", "name": "Beliebig", "felder": { "Beim Wirken wählen": "ja" } })).unwrap());
    let zauber = |gewirkt: &str| Faehigkeit { id: "f".into(), art: "zauber".into(), name: "Guss".into(), element: "frei".into(), gewirkt: gewirkt.into(), kosten: vec![Kosten { vorrat: "saft".into(), menge: Bruch::ganz(8), ..Default::default() }], ..Default::default() };
    let sieht = |gewirkt: &str| {
        let mut b = figur(0);
        b.wahl.push(wahl("element", "e1"));
        b.faehigkeiten.push(zauber(gewirkt));
        let k = kampf(&r, &b, &rechne(&r, &b));
        let a = k.aktionen.iter().find(|a| a.id == "f").unwrap().clone();
        assert!(a.element_frei);
        (a.element, a.kosten[0].menge)
    };
    // Noch nichts gewählt: der Preis, wie er dasteht. Danach zählt die Wahl.
    assert_eq!(sieht(""), (String::new(), 8));
    assert_eq!(sieht("e1"), ("e1".into(), 6));
    assert_eq!(sieht("e2"), ("e2".into(), 10));
    // Sich selbst oder etwas Unbekanntes kann man nicht wählen.
    assert_eq!(sieht("frei").0, "");
    assert_eq!(sieht("weg").0, "");
}

#[test]
fn zauber_kosten_je_nach_element() {
    let mut b = figur(0);
    let zauber = |id: &str, element: &str| Faehigkeit { id: id.into(), art: "zauber".into(), name: id.into(), element: element.into(), kosten: vec![Kosten { vorrat: "saft".into(), menge: Bruch::ganz(8), ..Default::default() }], ..Default::default() };
    b.faehigkeiten = vec![zauber("x", "Tau"), zauber("y", "e2"), zauber("z", ""), Faehigkeit { id: "geteilt".into(), art: "zauber".into(), vorlage: "z1".into(), ..Default::default() }];
    let preis = |k: &Kampf, id: &str| (von(k, id).kosten[0].menge, von(k, id).kosten[0].sonst);
    assert_eq!(preis(&zeige(&b), "x"), (8, None), "noch kein eigenes Element");
    b.wahl.push(wahl("element", "e1"));
    let k = zeige(&b);
    assert_eq!([preis(&k, "x"), preis(&k, "y"), preis(&k, "z"), preis(&k, "geteilt")], [(6, Some(8)), (10, Some(8)), (8, None), (8, Some(10))]);
    // Reif steht unter Tau und zählt dazu, Tau aber nicht zu Reif.
    b.faehigkeiten.push(zauber("unter", "e3"));
    assert_eq!(preis(&zeige(&b), "unter"), (6, Some(8)));
    let mut nur_reif = b.clone();
    nur_reif.wahl.last_mut().unwrap().vorlage = "e3".into();
    let n = zeige(&nur_reif);
    assert_eq!([preis(&n, "unter"), preis(&n, "x"), preis(&n, "geteilt")], [(6, Some(8)), (10, Some(8)), (13, Some(10))]);
    let geteilt = von(&k, "geteilt");
    assert_eq!((geteilt.name.as_str(), geteilt.aktionsarten[0].as_str(), geteilt.grenzen[0].id.as_str()), ("Morgentau", "schnell", "geteilt@tag"));
}

#[test]
fn staende_schild_und_zaehler() {
    let mut b = figur(0);
    let steht = |id: &str, n: i32| Vorrat { id: id.into(), aktuell: Some(Bruch::ganz(n)), ..Default::default() };
    b.vorraete = vec![steht("saft", 4), steht(SCHILD, 7), steht(ZAEHLER, 2)];
    let k = zeige(&b);
    assert_eq!((k.staende[0].aktuell, k.staende[0].hoechstens, k.schild, k.zaehler), (4, 13, 7, 2));
    // Hieb: 5,5 wird 6, der Zähler geht ab.
    assert_eq!((k.abwehr[0].sonst, k.abwehr[0].jetzt, k.zaehlername.as_str()), (6, 4, "Duckzähler"));
}

#[test]
fn das_angebot_nennt_was_ein_level_bringt() {
    let r = regeln();
    let mut b = figur(2);
    let a = angebot(&r, &b, 2);
    assert_eq!((a.text.as_str(), a.zuwachs[0].zahl, a.sonder[0].zahl, a.seiten, a.punkte, a.nebenklasse), ("Mehr Saft", 3, 4, 4, 2, false));
    assert_eq!(a.wahlen, [Angebot { id: "kampfkunst".into(), anzahl: 1, nur: vec![], eintraege: vec![] }]);
    b.aufstiege[2].gewaehlt = vec!["zuwachs:saft".into()];
    let neu = angebot(&r, &b, 2).neues;
    assert_eq!(neu.last(), Some(&Wechsel { name: "Saft".into(), vorher: "13".into(), nachher: "16".into() }));
    assert_eq!(neu.len(), 2, "Saft und Saft bei Schlaf: {neu:?}");
    let a = angebot(&r, &figur(11), 11);
    assert!(a.nebenklasse && a.wahlen.is_empty());
    b = figur(11);
    b.wahl[1] = wahl("unterklasse", "u2");
    b.wahl.push(wahl("nebenunterklasse", "u1"));
    let a = angebot(&r, &b, 11);
    assert!(!a.nebenklasse);
    assert_eq!(a.gibt[0].0, "Rosenwall");
}

#[test]
fn werte_bei_level_raten_nichts_und_lassen_den_bogen_stehen() {
    let r = regeln();
    let mut b = Bogen::neu("Tinka");
    b.wahl = vec![Wahl { id: "v".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }];
    let vorher = b.clone();
    let zahl = |b: &Bogen, id: &str| rechne(&r, b).wert(id).unwrap().zahl;
    assert_eq!(zahl(&b, "saft"), 13);
    let (auf4, geschaetzt) = bei_level(&r, &b, 4, "saft");
    // Volk 10, Anfang 3, vier Level zu je 3, Sonderzuwachs 4 und im Schnitt 2 von 1W4, ab Level 3 noch 5.
    assert_eq!((zahl(&auf4, "saft"), geschaetzt), (10 + 3 + 4 * 3 + 4 + 2 + 5, 1));
    // Zwei Geduld bringt das Volk auf Level 4 von selbst.
    assert_eq!(zahl(&auf4, "g1"), zahl(&b, "g1") + 2);
    // Freie Wahlen bleiben offen, und schon Gewähltes zählt, wie es ist.
    assert!(rechne(&r, &auf4).wahlen.iter().any(|w| w.id == "kampfkunst" && w.hat > w.ausgegeben));
    let mut eigen = b.clone();
    eigen.aufstiege = vec![Aufstieg { id: "stufe-2".into(), level: 2, gewaehlt: vec!["zuwachs:saft".into(), "bonus:saft".into()], wuerfe: vec![Wurf { wofuer: "bonus:saft".into(), ergebnis: 4, ..Default::default() }], ..Default::default() }];
    let (auf4, geschaetzt) = bei_level(&r, &eigen, 4, "saft");
    assert_eq!((zahl(&auf4, "saft"), geschaetzt), (10 + 3 + 4 * 3 + 4 + 4 + 5, 0));
    assert_eq!(b, vorher);
}

#[test]
fn die_attacke_in_der_liste_ist_die_auf_dem_bogen() {
    let r = regeln();
    let mut b = Bogen::neu("Tinka");
    b.wahl = vec![Wahl { id: "v".into(), art: "volk".into(), vorlage: "v1".into(), ..Default::default() }];
    b.gegenstaende = vec![Gegenstand { id: "start-waffe".into(), art: "waffe".into(), vorlage: "w2".into(), angelegt: true, ..Default::default() }];
    let auf_dem_bogen = |b: &Bogen| rechne(&r, b).wert("waffe:start-waffe").unwrap().zahl;
    let liste = crate::rechner::angriffe(&r, &b)["w2"];
    assert_eq!(liste.1, auf_dem_bogen(&b));
    b.wahl.push(Wahl { id: "ge".into(), art: "geuebt".into(), vorlage: "w2".into(), ..Default::default() });
    assert_eq!(liste.0, auf_dem_bogen(&b));
    assert!(liste.0 > liste.1);
}

#[test]
fn ein_schild_stellt_die_parade_um_und_abgelegt_bleibt_nichts_davon() {
    let mut r = regeln();
    r.eintraege.extend(serde_json::from_str::<Vec<crate::regelwerk::Eintrag>>(r#"[
        { "id": "schirm", "liste": "schild", "name": "Schirm", "wirkungen": [{ "ziel": "hieb", "art": "formel", "glieder": [{ "faktor": 2 }] }, { "ziel": "spuersinn", "art": "plus", "wert": 3 }] },
        { "id": "tz", "liste": "kampftechnik", "name": "Zuklappen", "bezug": ["schirm"], "aktionsarten": ["reaktiv"] } ]"#).unwrap());
    let mut b = Bogen::neu("Tinka");
    let stand = |b: &Bogen| {
        let e = rechne(&r, b);
        let technik = kampf(&r, b, &e).aktionen.iter().any(|a| a.name == "Zuklappen");
        (e.wert("hieb").unwrap().zahl, e.wert("spuersinn").unwrap().zahl, technik)
    };
    let (ohne, sinn, _) = stand(&b);
    let liste = crate::rechner::schilde(&r, &b);
    assert_eq!((liste["schirm"].id.as_str(), liste["schirm"].zahl, liste[""].zahl), ("hieb", 2, ohne));
    b.gegenstaende = vec![Gegenstand { id: "s".into(), art: "schild".into(), vorlage: "schirm".into(), angelegt: true, ..Default::default() }];
    assert_eq!(stand(&b), (2, sinn + 3, true));
    assert_eq!(crate::rechner::schilde(&r, &b), liste);
    b.gegenstaende[0].angelegt = false;
    assert_eq!(stand(&b), (ohne, sinn, false));
    assert!(crate::bogenpruefung::befunde(&r, &b).iter().all(|x| !x.stelle.starts_with("gegenstand:") && !x.text.contains("Schirm")));
    // Auch übernommene Werte eines alten Bogens gehen mit und kommen genau zurück.
    b.uebernommen = vec![crate::bogen::Uebernommen { id: "u".into(), ziel: "hieb".into(), zahl: Some(crate::bruch::Bruch::from(11)), ..Default::default() }];
    let an = crate::altbogen::fuehre_mit(&r, &b, &Bogen { gegenstaende: vec![Gegenstand { angelegt: true, ..b.gegenstaende[0].clone() }], ..b.clone() });
    assert_eq!(rechne(&r, &an).wert("hieb").unwrap().zahl, 11 + 2 - ohne);
    assert_eq!(crate::altbogen::fuehre_mit(&r, &an, &Bogen { gegenstaende: b.gegenstaende.clone(), ..an.clone() }), b);
}

/// Die Regeln mit einem Skill, der eine Kampfkunst tauschen und eine freie doppelt nehmen lässt (0.6.11).
fn mit_doppel() -> Regelwerk {
    let mut r = regeln();
    let mehr = serde_json::json!([
        { "id": "kk-a", "liste": "kampfkunst", "gruppe": "Frei", "name": "Heckenschnitt", "aktionsarten": ["neben"] },
        { "id": "kk-b", "liste": "kampfkunst", "gruppe": "Zunft", "name": "Zunftgriff", "aktionsarten": ["neben"] },
        { "id": "sk-doppel", "liste": "skill", "name": "Immer dasselbe", "wirkungen": [
            { "ziel": "wahl:kampfkunsttausch", "art": "plus", "wert": 1 }, { "ziel": "doppelt:kampfkunst", "art": "plus", "wert": 1, "nur": ["Frei"] } ] },
        { "id": "e-trocken", "liste": "eigenschaft", "name": "Trocken", "braucht": ["saft>=1"], "wirkungen": [
            { "ziel": "saft", "art": "fest", "wert": 0 }, { "ziel": "wahl:grundwert", "art": "plus", "wert": 1 } ] }
    ]);
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(mehr).unwrap());
    r
}

#[test]
fn ein_offener_tausch_steht_bei_jedem_aufstieg_bis_er_benutzt_ist() {
    let r = mit_doppel();
    let tausch = |b: &Bogen, level: u32| angebot(&r, b, level).wahlen.into_iter().filter(|w| w.id.ends_with("tausch")).map(|w| w.anzahl).collect::<Vec<_>>();
    let mut b = figur(4);
    assert!(tausch(&b, 3).is_empty(), "ohne den Skill gibt es nichts zu tauschen");
    b.wahl.push(wahl("skill", "sk-doppel"));
    assert_eq!((tausch(&b, 3), tausch(&b, 4)), (vec![1], vec![1]), "er kommt vom Skill und steht auf jedem Level");
    b.aufstiege[3].gewaehlt.push("kampfkunsttausch:kk-a".into());
    assert_eq!(tausch(&b, 3), [1], "was gerade gewählt wird, lässt die Stelle stehen");
    assert!(tausch(&b, 4).is_empty(), "danach ist er verbraucht");
}

#[test]
fn eine_freie_kampfkunst_darf_mit_dem_skill_doppelt_dastehen() {
    let r = mit_doppel();
    let doppelt = |b: &Bogen| crate::bogenpruefung::pruefe(&r, b).befunde.iter().filter(|x| x.text.contains("steht doppelt")).map(|x| x.text.clone()).collect::<Vec<_>>();
    let mut b = figur(1);
    b.wahl.extend([wahl("kampfkunst", "kk-a"), Wahl { id: "kampfkunst-kk-a-2".into(), ..wahl("kampfkunst", "kk-a") }]);
    assert_eq!(doppelt(&b).len(), 1, "ohne den Skill bleibt es ein Fehler");
    b.wahl.push(wahl("skill", "sk-doppel"));
    assert!(doppelt(&b).is_empty(), "{:?}", doppelt(&b));
    let k = kampf(&r, &b, &rechne(&r, &b));
    assert_eq!(von(&k, "kk-a").grenzen.iter().map(|g| g.anzahl).collect::<Vec<_>>(), [2], "zweimal je Kampf");
    assert_eq!(k.aktionen.iter().filter(|a| a.id == "kk-a").count(), 1);
    // Nur eine, und nur aus der erlaubten Gruppe.
    b.wahl.extend([wahl("kampfkunst", "kk-b"), Wahl { id: "kampfkunst-kk-b-2".into(), ..wahl("kampfkunst", "kk-b") }]);
    assert_eq!(doppelt(&b), ["„Zunftgriff“ steht doppelt da und zählt nur einmal."]);
}

#[test]
fn eine_entfallene_eigenschaft_haelt_nur_noch_fest() {
    let r = mit_doppel();
    let mut b = figur(11);
    b.wahl.push(wahl("eigenschaft", "e-trocken"));
    let wahlen = |b: &Bogen| rechne(&r, b).wahlen.iter().find(|w| w.id == "grundwert").map(|w| w.hat);
    let saft = |b: &Bogen| rechne(&r, b).wert("saft").map(|w| w.zahl);
    assert_eq!((saft(&b), wahlen(&b)), (Some(0), Some(1)));
    let befunde = |b: &Bogen| crate::bogenpruefung::pruefe(&r, b).befunde.iter().filter(|x| x.text.contains("Trocken")).map(|x| (x.gruppe, x.text.clone())).collect::<Vec<_>>();
    assert!(befunde(&b).is_empty(), "mit Saft passt sie: {:?}", befunde(&b));
    // Die Nebenklasse hält den Saft selbst auf 0: Am alten Bogen steht nur ein Hinweis.
    b.wahl.push(wahl("nebenunterklasse", "u3"));
    let da = befunde(&b);
    assert_eq!(da.len(), 1, "{da:?}");
    assert!(da[0].0 == crate::bogenpruefung::Gruppe::Abweichung && da[0].1.contains("gilt mit der Nebenklasse „Trockengärtner“ nicht mehr"), "{da:?}");
    // Entfallen: Der Platz bleibt, der Punkt ist weg, der Saft bleibt 0, auch vor Level 11.
    b.wahl.iter_mut().filter(|w| w.vorlage == "e-trocken").for_each(|w| w.entfallen = true);
    assert_eq!((saft(&b), wahlen(&b)), (Some(0), None));
    assert!(befunde(&b).is_empty(), "{:?}", befunde(&b));
    b.aufstiege.retain(|a| a.level <= 10);
    assert_eq!(saft(&b), Some(0), "auch auf Level 10");
    assert_eq!(b.wahl.iter().filter(|w| w.art == "eigenschaft").count(), 1, "sie belegt weiter ihren Platz");
}

#[test]
fn eine_eigene_formel_gilt_statt_der_regeln_und_nennt_sich() {
    use crate::bogen::Formel;
    use crate::regelwerk::Glied;
    let r = regeln();
    let glied = |von: &str, faktor: &str| Glied { von: von.into(), faktor: faktor.parse().unwrap(), ..Default::default() };
    let formel = |ziel: &str, glieder: Vec<Glied>| Formel { id: format!("f-{ziel}"), ziel: ziel.into(), grund: "Hausregel".into(), glieder, ..Default::default() };
    let mut b = figur(3);
    b.gegenstaende = vec![Gegenstand { id: "a".into(), art: "waffe".into(), vorlage: "w1".into(), angelegt: true, ..Default::default() }];
    let vorher = rechne(&r, &b);
    // Hieb: sonst halb Schwung, halb Geduld. Jetzt 7/10 Geduld und 3/10 Schwung.
    b.formeln = vec![formel("hieb", vec![glied("g1", "7/10"), glied("g2", "3/10")])];
    let e = rechne(&r, &b);
    let hieb = e.wert("hieb").unwrap();
    assert_eq!(hieb.genau, "5,7", "6 Geduld und 5 Schwung: {:?}", hieb.teile);
    assert!(hieb.teile.iter().all(|t| t.quelle == "Eigene Formel: Hausregel"), "{:?}", hieb.teile);
    assert!(e.formelfehler.is_empty());
    // Für eine Waffe des Bogens, und ein eigener Höchstwert, der mit dem Level steigt.
    b.formeln = vec![formel("waffe:a", vec![glied("g1", "1")]), formel("zaehler:s1/z1", vec![glied("", "100"), glied("level", "10")])];
    let e = rechne(&r, &b);
    assert_ne!(e.wert("waffe:a").unwrap().zahl, vorher.wert("waffe:a").unwrap().zahl);
    assert_eq!(e.wert("hieb").unwrap().zahl, vorher.wert("hieb").unwrap().zahl, "ohne Formel gilt wieder die Regel");
    assert_eq!(e.eigene.iter().map(|w| (w.id.as_str(), w.zahl)).collect::<Vec<_>>(), [("zaehler:s1/z1", 130)]);
    b.aufstiege.push(Aufstieg { id: "stufe-4".into(), level: 4, ..Default::default() });
    assert_eq!(rechne(&r, &b).eigene[0].zahl, 140, "steigt beim Aufstieg mit");
    // Ruhend gilt sie nicht.
    b.formeln[1].ruht = true;
    assert!(rechne(&r, &b).eigene.is_empty());
    let texte: Vec<String> = crate::bogenpruefung::pruefe(&r, &b).befunde.iter().filter(|x| x.text.contains("igene")).map(|x| x.text.clone()).collect();
    assert_eq!(texte.len(), 2, "{texte:?}");
}

#[test]
fn eine_formel_im_kreis_oder_ins_leere_rechnet_nicht() {
    use crate::bogen::Formel;
    use crate::regelwerk::Glied;
    let r = regeln();
    let glied = |von: &str| Glied { von: von.into(), faktor: "1".parse().unwrap(), ..Default::default() };
    let mut b = figur(1);
    let vorher = rechne(&r, &b);
    // Spürsinn hängt an Witz; Hieb an Spürsinn, Spürsinn an Hieb: ein Kreis.
    b.formeln = vec![
        Formel { id: "f1".into(), ziel: "hieb".into(), glieder: vec![glied("spuersinn")], ..Default::default() },
        Formel { id: "f2".into(), ziel: "spuersinn".into(), glieder: vec![glied("hieb")], ..Default::default() },
        Formel { id: "f3".into(), ziel: "regeneration_saft".into(), glieder: vec![glied("gibtsnicht")], ..Default::default() },
    ];
    let e = rechne(&r, &b);
    assert_eq!(e.formelfehler.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["f1", "f2", "f3"]);
    assert!(e.formelfehler[0].text.contains("eigenen Wert") && e.formelfehler[2].text.contains("gibtsnicht"), "{:?}", e.formelfehler);
    for id in ["hieb", "spuersinn", "regeneration_saft"] {
        assert_eq!(e.wert(id).map(|w| w.zahl), vorher.wert(id).map(|w| w.zahl), "{id} bleibt, wie die Regeln ihn rechnen");
    }
    let fehler = crate::bogenpruefung::pruefe(&r, &b).befunde.iter().filter(|x| x.gruppe == crate::bogenpruefung::Gruppe::Fehler && x.text.contains("rechnet nicht")).count();
    assert_eq!(fehler, 3);
}

/// Die Regelprüfung kennt jedes Ziel, mit dem der Rechner rechnet, auch das doppelte Wählen (0.6.11).
#[test]
fn die_regelpruefung_laesst_doppeltes_waehlen_zu() {
    let r = mit_doppel();
    for e in &r.eintraege {
        for w in &e.wirkungen {
            assert_eq!(crate::rechner::pruefe_wirkung(&r, w), Ok(()), "{}: {}", e.name, w.ziel);
        }
    }
    let leer = Wirkung { ziel: "doppelt: ".into(), ..r.eintrag("sk-doppel").unwrap().wirkungen[1].clone() };
    assert!(crate::rechner::pruefe_wirkung(&r, &leer).is_err());
}

/// 0.6.19: Wer einen Vorrat nie haben kann, bekommt ihn beim Aufstieg nicht angeboten.
#[test]
fn ohne_saft_steht_saft_nicht_zur_wahl() {
    let mut r = regeln();
    let mehr = serde_json::json!([
        { "id": "blatt", "liste": "vorrat", "name": "Blätter" },
        { "id": "blatt_je_level", "liste": "zahl", "name": "Blätter je Level", "formel": [{ "faktor": 2 }] },
        { "id": "steinvolk", "liste": "volk", "name": "Steinvolk", "wirkungen": [{ "ziel": "saft", "art": "fest", "wert": 0 }] }
    ]);
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(mehr).unwrap());
    let zur_wahl = |volk: &str| {
        let b = Bogen { wahl: vec![wahl("volk", volk)], aufstiege: vec![Aufstieg { id: "stufe-2".into(), level: 2, ..Default::default() }], ..Bogen::neu("Kiesel") };
        let a = angebot(&r, &b, 2);
        (a.zuwachs.iter().map(|z| z.id.clone()).collect::<Vec<_>>(), a.sonder.len())
    };
    assert_eq!(zur_wahl("steinvolk"), (vec!["blatt".to_string()], 0));
    assert_eq!(zur_wahl("v1"), (vec!["saft".to_string(), "blatt".to_string()], 1));
}
