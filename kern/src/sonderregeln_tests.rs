//! Schutz, bedingte Wirkungen und das Nachholen (0.6.21), nach erfundenen Regeln.

use super::*;
use crate::bogen::{Gegenstand, Punkte, Wahl};
use crate::bogenpruefung::{self, Gruppe};
use crate::regelwerk::tests::garten;

fn regeln() -> Regelwerk {
    let mut r = garten();
    let aendere = |r: &mut Regelwerk, id: &str, mit: serde_json::Value| {
        let e = r.eintraege.iter_mut().find(|e| e.id == id).unwrap();
        let mut w = serde_json::to_value(&*e).unwrap();
        w.as_object_mut().unwrap().extend(mit.as_object().unwrap().clone());
        *e = serde_json::from_value(w).unwrap();
    };
    aendere(&mut r, "v1", serde_json::json!({ "schutz": [{ "art": "immunitaet", "name": "Mehltau" }, { "art": "resistenz", "name": "Frost", "ab_level": 5 }], "bedingt": [{ "bei": "immer", "wirkungen": [
        { "ziel": "geuebt:w1", "art": "hat" },
        { "ziel": "wurf:saft", "art": "plus", "wert": 2, "je": "w4", "ab_level": 1 },
        { "ziel": "bringt:weg-a", "art": "hat", "ab_level": 3, "nur": ["k1"] },
        { "ziel": "bringt:weg-b", "art": "hat", "ab_level": 3, "nur": ["k2"] } ] }] }));
    aendere(&mut r, "k1", serde_json::json!({ "schutz": [{ "art": "resistenz", "name": "Fluch", "ab_level_neben": 11 }] }));
    aendere(&mut r, "k2", serde_json::json!({ "schutz": [{ "art": "resistenz", "name": "Sturz", "ab_level_neben": 11 }, { "art": "immunitaet", "name": "Mehltau" }] }));
    aendere(&mut r, "saft", serde_json::json!({}));
    let mehr = serde_json::json!([
        { "id": "fass", "liste": "vorrat", "name": "Regenfass", "fuellt_aus": "saft" },
        { "id": "weg-a", "liste": "eigenschaft", "name": "Weg des Beets", "nicht_waehlbar": true, "wirkungen": [{ "ziel": "saft", "art": "plus", "wert": 7, "ab_level": 3 }, { "ziel": "wahl:kampfkunst", "art": "plus", "wert": 1, "ab_level": 4, "nur": ["k2"] }] },
        { "id": "weg-b", "liste": "eigenschaft", "name": "Weg des Seils", "nicht_waehlbar": true, "wirkungen": [{ "ziel": "saft", "art": "plus", "wert": 1, "ab_level": 3 }] },
        { "id": "wissen", "liste": "probengruppe", "name": "Wissen" },
        { "id": "p2", "liste": "probe", "gruppe": "wissen", "name": "Pflanzenkunde", "bezug": ["g1", "g2", "g3"] },
        { "id": "anzahl_geuebt", "liste": "zahl", "name": "Geübt", "formel": [{ "faktor": 1 }] },
        { "id": "anzahl_skill", "liste": "zahl", "name": "Skills", "formel": [{ "faktor": 1 }] },
        { "id": "hoechstens_skill_beet", "liste": "zahl", "name": "Höchstens Beet-Skills", "formel": [{ "faktor": 1 }] },
        { "id": "w2", "liste": "waffe", "name": "Spaten", "formel": [{ "von": "g1", "faktor": 1 }] },
        { "id": "s-deckel", "liste": "skill", "name": "Deckelheld", "gruppe": "Beet", "schutz": [{ "art": "resistenz", "name": "Hagel", "text": "leicht", "bei": "schild" }], "bedingt": [{ "bei": "schild", "wirkungen": [{ "ziel": "spuersinn", "art": "plus", "wert": 2 }] }] },
        { "id": "s-anfang", "liste": "skill", "name": "Frühaufsteher", "gruppe": "Beet", "bedingt": [{ "bei": "kampfbeginn", "wirkungen": [{ "ziel": "kampf:schild", "art": "plus", "wert": 2, "je": "level" }] }] },
        { "id": "s-ende", "liste": "skill", "name": "Erntedank", "gruppe": "Tisch", "bedingt": [{ "bei": "kampf", "wirkungen": [{ "ziel": "kampf:bonusschaden", "art": "plus", "wert": 3, "je": "anzahl:skill" }] }] },
        { "id": "s-vorteil", "liste": "skill", "name": "Glückspilz", "gruppe": "Tisch", "wirkungen": [{ "ziel": "wahl:vorteil", "art": "plus", "wert": 2, "nur": ["wissen"] }] },
        { "id": "ks-fremd", "liste": "kampfkunst", "name": "Seilsprung", "gruppe": "Unterklasse", "bezug": ["u2"] },
        { "id": "ks-volk", "liste": "kampfkunst", "name": "Böenstoß", "gruppe": "Volk", "bezug": ["v2"] },
        { "id": "ks-eigen", "liste": "kampfkunst", "name": "Wurzelgriff", "gruppe": "Volk", "bezug": ["v1"] },
        { "id": "ks-gibt", "liste": "kampfkunst", "name": "Balancieren", "gruppe": "Klasse", "bezug": ["k2"] },
        { "id": "stufe-6", "liste": "stufe", "name": "Level 6", "wirkungen": [{ "ab_level": 6, "ziel": "wahl:kampfkunst", "art": "plus", "wert": 1, "nur": ["Volk"] }] }
    ]);
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(mehr).unwrap());
    let u2 = r.eintraege.iter_mut().find(|e| e.id == "k2").unwrap();
    u2.wirkungen.push(serde_json::from_value(serde_json::json!({ "ziel": "gibt:ks-gibt", "art": "hat" })).unwrap());
    r
}

fn wahl(art: &str, id: &str) -> Wahl {
    Wahl { id: format!("{art}-{id}"), art: art.into(), vorlage: id.into(), ..Default::default() }
}

fn figur(level: u32, dazu: &[(&str, &str)]) -> Bogen {
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("volk", "v1"), wahl("unterklasse", "u1")];
    b.wahl.extend(dazu.iter().map(|(a, i)| wahl(a, i)));
    b.aufstiege = (0..=level).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() }).collect();
    b
}

fn schutz(b: &Bogen) -> Vec<(String, String)> {
    rechne(&regeln(), b).schutz.into_iter().map(|s| (s.name, s.quellen.join(" + "))).collect()
}

#[test]
fn schutz_kommt_von_selbst_mit_quelle_und_erst_ab_seinem_level() {
    let z = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(schutz(&figur(4, &[])), [z("Mehltau", "Wurzelvolk"), z("Fluch", "Gärtner")]);
    assert_eq!(schutz(&figur(5, &[]))[1], z("Frost", "Wurzelvolk, Level 5"));
    // Als Nebenklasse gilt nur, was dafür ein Level nennt.
    let neben = figur(11, &[("nebenunterklasse", "u2")]);
    assert_eq!(schutz(&neben).last(), Some(&z("Sturz", "Seiltänzer, Level 11")));
    assert_eq!(schutz(&neben)[0], z("Mehltau", "Wurzelvolk"), "die Nebenklasse gibt ihn nicht");
    // Derselbe aus zwei Quellen steht einmal da.
    let mut b = figur(0, &[]);
    b.wahl[1] = wahl("unterklasse", "u2");
    assert_eq!(schutz(&b)[0], z("Mehltau", "Wurzelvolk + Seiltänzer"));
}

#[test]
fn der_deckelheld_verliert_alles_sobald_der_schild_weg_ist() {
    let r = regeln();
    let mut b = figur(0, &[("skill", "s-deckel")]);
    b.gegenstaende = vec![Gegenstand { id: "d".into(), art: "schild".into(), vorlage: "s1".into(), angelegt: true, ..Default::default() }];
    let sinn = |b: &Bogen| rechne(&r, b).wert("spuersinn").unwrap().zahl;
    let mit = (sinn(&b), schutz(&b).iter().any(|s| s.0 == "Hagel"));
    b.gegenstaende[0].angelegt = false;
    assert_eq!((mit, sinn(&b), schutz(&b).iter().any(|s| s.0 == "Hagel")), ((7, true), 5, false));
}

#[test]
fn im_kampf_steht_was_zu_beginn_kommt_und_was_nur_genannt_wird() {
    let r = regeln();
    let b = figur(4, &[("skill", "s-anfang"), ("skill", "s-ende")]);
    let k = kampf(&r, &b, &rechne(&r, &b));
    assert_eq!(k.beginn, [Zugabe { was: "schild".into(), zahl: 8, quelle: "Frühaufsteher".into() }]);
    assert_eq!(k.hinweise, [Zugabe { was: "bonusschaden".into(), zahl: 6, quelle: "Erntedank".into() }], "drei je Skill, zwei Skills");
    assert_eq!(k.schild, 0, "von allein ändert sich nichts");
}

#[test]
fn ein_vorrat_der_sich_aus_einem_anderen_fuellt_beginnt_leer() {
    let mut r = regeln();
    r.eintraege.iter_mut().find(|e| e.id == "u1").unwrap().wirkungen.push(serde_json::from_value(serde_json::json!({ "ziel": "fass", "art": "plus", "wert": 10 })).unwrap());
    let b = figur(0, &[]);
    let k = kampf(&r, &b, &rechne(&r, &b));
    let fass = k.staende.iter().find(|s| s.id == "fass").unwrap();
    assert_eq!((fass.hoechstens, fass.aktuell, fass.fuellt_aus.as_str()), (10, 0, "saft"));
    let saft = k.staende.iter().find(|s| s.id == "saft").unwrap();
    assert_eq!(saft.hoechstens, saft.aktuell);
}

#[test]
fn das_volk_ist_geuebt_und_die_freie_wahl_bleibt_frei() {
    let r = regeln();
    let mut b = figur(0, &[("geuebt", "w1")]);
    b.gegenstaende = vec![Gegenstand { id: "h".into(), art: "waffe".into(), vorlage: "w1".into(), angelegt: true, ..Default::default() }];
    let zaehlt = |b: &Bogen| rechne(&r, b).wahlen.iter().find(|w| w.id == "geuebt").map(|w| (w.hat, w.ausgegeben)).unwrap();
    assert_eq!(zaehlt(&b), (1, 0), "was das Volk schon kann, verbraucht keine Wahl");
    b.wahl.push(wahl("geuebt", "w2"));
    assert_eq!(zaehlt(&b), (1, 1));
    let ohne = figur(0, &[]);
    let ohne = Bogen { gegenstaende: b.gegenstaende.clone(), ..ohne };
    let e = rechne(&r, &ohne);
    assert_eq!(e.wert("waffe:h").unwrap().zahl, 5, "kein Abzug für Ungeübte");
    assert_eq!(e.geuebt[0].name, "Harke");
}

#[test]
fn der_weg_kommt_nach_der_ersten_klasse_und_nur_einer() {
    let r = regeln();
    let teile = |b: &Bogen| rechne(&r, b).wert("saft").unwrap().teile.iter().map(|t| t.quelle.clone()).filter(|q| q.starts_with("Weg")).collect::<Vec<_>>();
    assert!(teile(&figur(2, &[])).is_empty());
    assert_eq!(teile(&figur(3, &[])), ["Weg des Beets, Level 3"]);
    assert_eq!(teile(&figur(3, &[("eigenschaft", "weg-b")])), ["Weg des Seils, Level 3"], "von Hand gegeben geht vor");
}

#[test]
fn mitgebrachtes_wirkt_erst_ab_seinem_level() {
    let mut r = regeln();
    let weg = r.eintraege.iter_mut().find(|e| e.id == "weg-a").unwrap();
    weg.wirkungen[0].ab_level = 0;
    weg.schutz = serde_json::from_value(serde_json::json!([{ "art": "resistenz", "name": "Hagel" }])).unwrap();
    let hat = |l| {
        let e = rechne(&r, &figur(l, &[]));
        (e.wert("saft").unwrap().teile.iter().any(|t| t.quelle.starts_with("Weg")), e.schutz.iter().any(|s| s.name == "Hagel"), e.gebracht.len())
    };
    assert_eq!((hat(2), hat(3)), ((false, false, 0), (true, true, 1)));
}

#[test]
fn fremde_kampfkuenste_sind_nur_so_oft_erlaubt_wie_vorgesehen() {
    let r = regeln();
    let fehler = |b: &Bogen| bogenpruefung::befunde(&r, b).into_iter().filter(|x| x.gruppe == Gruppe::Fehler && x.stelle.starts_with("wahl:kampfkunst:")).map(|x| x.stelle).collect::<Vec<_>>();
    // Auf Level 4 eine aus der anderen Klasse, auch die der Unterklasse und die, die jene von selbst gibt.
    let a = angebot(&r, &figur(4, &[]), 4);
    let w = a.wahlen.iter().find(|w| w.id == "kampfkunst").unwrap();
    assert_eq!(w.eintraege, ["ks-fremd", "ks-gibt"]);
    assert!(fehler(&figur(4, &[("kampfkunst", "ks-gibt")])).is_empty());
    assert_eq!(fehler(&figur(3, &[("kampfkunst", "ks-fremd")])).len(), 1, "vor dem Level nicht");
    assert_eq!(fehler(&figur(4, &[("kampfkunst", "ks-fremd"), ("kampfkunst", "ks-gibt")])).len(), 1, "nur eine");
    // Auf Level 6 eine fremde Volkskunst, die eigene gehört nicht dazu.
    let a = angebot(&r, &figur(6, &[]), 6);
    assert_eq!(a.wahlen.iter().find(|w| w.id == "kampfkunst").unwrap().eintraege, ["ks-volk"]);
    let beide = figur(6, &[("kampfkunst", "ks-volk"), ("kampfkunst", "ks-fremd")]);
    assert!(fehler(&beide).is_empty());
    assert!(rechne(&r, &beide).fremde.is_empty());
    assert_eq!(rechne(&r, &figur(6, &[("kampfkunst", "ks-volk")])).fremde, ["ks-fremd", "ks-gibt"]);
}

#[test]
fn der_wurf_je_level_zaehlt_zusaetzlich_und_laesst_sich_nachholen() {
    let r = regeln();
    let mut b = figur(2, &[]);
    let saft = |b: &Bogen| rechne(&r, b).wert("saft").unwrap().zahl;
    let ohne = saft(&b);
    let a = angebot(&r, &b, 2);
    assert_eq!((a.wuerfe[0].wofuer.as_str(), a.wuerfe[0].anzahl, a.wuerfe[0].seiten), ("wurf:saft", 2, 4));
    b.aufstiege[2].wuerfe.push(Wurf { wofuer: "wurf:saft".into(), ergebnis: 5, ..Default::default() });
    assert_eq!(saft(&b), ohne + 5);
    let e = rechne(&r, &b);
    assert_eq!(e.nachholbar.iter().filter(|n| n.wurf.is_some()).map(|n| n.level).collect::<Vec<_>>(), [1]);
    assert!(!bogenpruefung::befunde(&r, &b).iter().any(|x| x.text.contains("zu keiner Wahl")));
    b.aufstiege[2].wuerfe[0].ergebnis = 9;
    assert!(bogenpruefung::befunde(&r, &b).iter().any(|x| x.text.contains("mit 2W4 geht das nicht")));
}

#[test]
fn eine_fehlende_probengruppe_laesst_sich_nachholen() {
    let r = regeln();
    let mut b = figur(2, &[]);
    let fehlt = |b: &Bogen| rechne(&r, b).nachholbar.iter().filter(|n| n.was == "punkte").map(|n| (n.level, n.punkte)).collect::<Vec<_>>();
    let hat = |b: &Bogen| rechne(&r, b).budgets.iter().find(|x| x.id == "wissen").unwrap().hat;
    assert_eq!((fehlt(&b), hat(&b)), (vec![(1, 2), (2, 2)], 0));
    b.aufstiege[1].gewaehlt.push("punkte:wissen".into());
    assert_eq!((fehlt(&b), hat(&b)), (vec![(2, 2)], 2));
}

#[test]
fn der_glueckspilz_bekommt_seine_vorteile_im_selben_aufstieg() {
    let r = regeln();
    let mut b = figur(2, &[("skill", "s-vorteil")]);
    let vorteile = |b: &Bogen| angebot(&r, b, 2).wahlen.into_iter().find(|w| w.id == "vorteil").map(|w| (w.anzahl, w.nur));
    assert_eq!(vorteile(&b), None, "längst gewählt");
    b.aufstiege[2].dazu = vec!["skill-s-vorteil".into()];
    assert_eq!(vorteile(&b), Some((2, vec!["wissen".to_string()])));
    // Zusammen mit einer freien Wahl gilt die Einschränkung nur für zwei.
    let w = rechne(&r, &figur(3, &[("skill", "s-vorteil")])).wahlen.into_iter().find(|w| w.id == "vorteil").unwrap();
    assert_eq!((w.hat, w.nur.len(), w.teils), (3, 0, Some((vec!["wissen".to_string()], 1))));
}

#[test]
fn die_grenze_je_art_steht_in_der_rechnung_und_besonderheiten_zaehlen_nicht() {
    let r = regeln();
    let mut b = figur(0, &[("skill", "s-deckel")]);
    let grenze = |b: &Bogen| rechne(&r, b).grenzen.iter().find(|g| g.art == "skill").map(|g| (g.gruppe.clone(), g.hat, g.hoechstens)).unwrap();
    assert_eq!(grenze(&b), ("Beet".into(), 1, 1));
    let voll = |b: &Bogen| rechne(&r, b).wahlen.iter().find(|w| w.id == "skill").map(|w| (w.hat, w.ausgegeben)).unwrap();
    b.wahl.push(Wahl { von_hand: true, besonderheit: "x".into(), text: "Vom Mond geküsst".into(), id: "besonderheit-x-s-anfang".into(), ..wahl("skill", "s-anfang") });
    assert_eq!((grenze(&b).1, voll(&b)), (1, (1, 1)));
    let k = kampf(&r, &Bogen { aufstiege: figur(1, &[]).aufstiege, ..b.clone() }, &rechne(&r, &b));
    assert_eq!(k.beginn[0].zahl, 2, "er wirkt trotzdem");
    let befunde = bogenpruefung::befunde(&r, &b);
    assert!(!befunde.iter().any(|x| x.gruppe == Gruppe::Fehler && x.stelle.starts_with("wahl:skill")), "{befunde:?}");
    // Schon gewählt und noch einmal als Besonderheit: zählt und wirkt einmal.
    let mut doppelt = figur(1, &[("skill", "s-anfang")]);
    doppelt.wahl.push(b.wahl.last().unwrap().clone());
    assert_eq!(kampf(&r, &doppelt, &rechne(&r, &doppelt)).beginn.len(), 1);
}

#[test]
fn verteilte_punkte_heben_auch_eine_uebernommene_probe() {
    use crate::bogen::Uebernommen;
    let r = regeln();
    let mut alt = figur(0, &[]);
    alt.aufstiege = vec![Aufstieg { id: "stufe-3".into(), level: 3, notiz: "Aus Tinka.xlsx".into(), ..Default::default() }];
    let zeile = |ziel: &str, n: i32| Uebernommen { id: ziel.into(), ziel: ziel.into(), zahl: Some(Bruch::ganz(n)), quelle: "Tinka.xlsx".into(), ..Default::default() };
    alt.uebernommen = vec![zeile("p1", 2), zeile("saft", 30)];
    let punkte = |b: &Bogen| rechne(&r, b).proben.iter().find(|p| p.id == "p1").unwrap().punkte;
    let mit = |n: i64| crate::altbogen::fuehre_mit(&r, &alt, &Bogen { proben: vec![Punkte { id: "p1".into(), punkte: n, ..Default::default() }], ..alt.clone() });
    assert_eq!((punkte(&alt), punkte(&mit(1)), punkte(&mit(3))), (2, 3, 5));
    let preis = |b: &Bogen| rechne(&r, b).preise["p1"].clone();
    assert_eq!((preis(&alt).hoechstens, preis(&mit(4)).naechster), (Some(4), None), "mehr als sechs gibt es nicht");
    assert_eq!(rechne(&r, &mit(3)).wert("saft").unwrap().zahl, 30, "sonst bewegt sich nichts");
    let zurueck = crate::altbogen::fuehre_mit(&r, &mit(3), &Bogen { proben: vec![], ..mit(3) });
    assert_eq!(punkte(&zurueck), 2);
    // Die Punkte der Level davor lassen sich einer Gruppe zuteilen, je Level eine.
    let hat = |b: &Bogen, g: &str| rechne(&r, b).budgets.iter().find(|x| x.id == g).unwrap().hat;
    let offen = |b: &Bogen| rechne(&r, b).nachholbar.iter().find(|n| n.was == "offen").map_or(0, |n| n.punkte);
    let (vorher, frei) = (hat(&alt, "wissen"), offen(&alt));
    assert!(frei >= 2);
    let mut neu = alt.clone();
    neu.aufstiege.push(Aufstieg { id: "stufe-0".into(), level: 0, gewaehlt: vec!["offen:wissen".into()], ..Default::default() });
    assert_eq!((hat(&neu, "wissen"), offen(&neu)), (vorher + 2, frei - 2));
}

#[test]
fn die_regelpruefung_kennt_die_neuen_angaben() {
    let r = regeln();
    for w in r.eintraege.iter().flat_map(|e| &e.bedingt).flat_map(|b| &b.wirkungen) {
        crate::rechner::pruefe_bedingt(&r, w).unwrap();
        assert!(w.ziel == "spuersinn" || crate::rechner::pruefe_wirkung(&r, w).is_err(), "nur unter einer Bedingung: {}", w.ziel);
    }
}
