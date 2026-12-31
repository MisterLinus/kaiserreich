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
    // Punkte von vor 0.6.21 hoben die alte Zahl nie. Zurückgenommen bleibt sie stehen (0.6.22).
    let mut wirkungslos = Bogen { proben: vec![Punkte { id: "p1".into(), punkte: 2, ..Default::default() }], ..alt.clone() };
    wirkungslos.uebernommen[0].text = "2".into();
    let ohne = crate::altbogen::fuehre_mit(&r, &wirkungslos, &Bogen { proben: vec![], ..wirkungslos.clone() });
    assert_eq!((punkte(&wirkungslos), punkte(&ohne)), (2, 2));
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

/// 0.6.22: Bis dahin blieb eine Form auf Zahlen aus einem alten Bogen ohne Wirkung.
#[test]
fn eine_form_wirkt_auch_auf_uebernommene_werte() {
    use crate::bogen::{Abweichung, Seite, Stufe, Uebernommen};
    let r = regeln();
    let plus = |ziel: &str, n: i32| Abweichung { id: format!("w-{ziel}"), ziel: ziel.into(), art: "plus".into(), wert: Bruch::ganz(n), ..Default::default() };
    let nimm = |ziel: &str, n: i32| Uebernommen { id: ziel.into(), ziel: ziel.into(), zahl: Some(Bruch::ganz(n)), quelle: "Tinka.xlsx".into(), ..Default::default() };
    let mit = |hieb: i32, art: &str| {
        let mut b = figur(5, &[]);
        b.gegenstaende = vec![Gegenstand { id: "alt".into(), art: "waffe".into(), angelegt: true, ..Default::default() }];
        b.uebernommen = vec![nimm("hieb", hieb), nimm("spuersinn", 45), nimm("waffe:alt", 5), nimm("p1", 5), nimm("g1", 9)];
        let wirkung = vec![plus("hieb", 2), plus("spuersinn", 20), plus("waffenangriff", 2), plus("p1", 3), plus("g1", 4)];
        b.seiten = vec![Seite { id: "s".into(), art: art.into(), stufen: vec![Stufe { id: "t".into(), titel: "Dornenform".into(), geschafft: true, wirkung, ..Default::default() }], ..Default::default() }];
        b
    };
    let sieht = |b: &Bogen| {
        let e = rechne(&r, b);
        let z = |id: &str| e.wert(id).unwrap().zahl;
        ([z("hieb"), z("spuersinn"), z("waffe:alt"), e.proben.iter().find(|p| p.id == "p1").unwrap().punkte, z("g1")], e.wert("hieb").unwrap().gedeckelt)
    };
    let mut b = mit(5, "form");
    // Eine Probe endet bei 6, ein Grundwert darf darüber. Der höhere Grundwert
    // zieht den Hieb mit, bis an seinen Deckel.
    assert_eq!(sieht(&b), ([8, 65, 7, 6, 13], Some(8)));
    let teile = rechne(&r, &b).wert("hieb").unwrap().teile.iter().map(|t| format!("{}/{}", t.quelle, t.zahl)).collect::<Vec<_>>();
    assert_eq!(teile, ["Tinka.xlsx/= 5", "andere Grundwerte/+2", "Dornenform/+2"]);
    b.seiten[0].stufen[0].geschafft = false;
    assert_eq!(sieht(&b), ([5, 45, 5, 5, 9], None), "zurückverwandelt");
    // Am Deckel ist Schluss wie bei gerechneten Werten. Was darüber lag, bleibt.
    assert_eq!((sieht(&mit(7, "form")).0[0], sieht(&mit(7, "form")).1), (8, Some(8)));
    assert_eq!((sieht(&mit(11, "form")).0[0], sieht(&mit(11, "form")).1), (11, Some(11)));
    // Eine Besonderheit geht weiter darüber und zählt neben der Form.
    let mut beides = mit(8, "form");
    beides.abweichungen = vec![Abweichung { besonderheit: "x".into(), ..plus("hieb", 1) }];
    assert_eq!(sieht(&beides).0[0], 9);
    // Bei Effekten und Pfaden kann es schon in der alten Zahl stecken.
    for art in ["effekte", "pfad"] {
        assert_eq!(sieht(&mit(5, art)).0, [5, 45, 5, 5, 9]);
    }
    // Ein Aufstieg in der Form schreibt sie nicht in die alten Zahlen.
    let (vorher, aus) = (mit(7, "form"), |b: &Bogen| { let mut b = b.clone(); b.seiten.clear(); b });
    let hoeher = |b: &Bogen| { let mut n = b.clone(); n.aufstiege.push(Aufstieg { id: "stufe-6".into(), level: 6, ..Default::default() }); crate::altbogen::fuehre_mit(&r, b, &n).uebernommen };
    assert_eq!(hoeher(&vorher), hoeher(&aus(&vorher)));
    // Die Prüfung vergleicht die alte Zahl ohne die Form.
    let fehler = |b: &Bogen| bogenpruefung::befunde(&r, b).into_iter().filter(|x| x.text.contains("gerechnet sind es")).map(|x| x.text).collect::<Vec<_>>();
    assert!(!fehler(&vorher).is_empty());
    assert_eq!(fehler(&vorher), fehler(&aus(&vorher)));
}

/// Eine Form mit eigener Obergrenze, eigenem Vorrat und halben Kosten (0.6.22).
fn dornenform(an: bool) -> crate::bogen::Seite {
    serde_json::from_value(serde_json::json!({ "id": "s", "art": "form", "stufen": [{
        "id": "t", "titel": "Dornenform", "geschafft": an, "deckel_plus": 1, "kosten_mal": "1/2", "nach_schlaf_voll": ["fass"],
        "wirkung": [{ "id": "a", "ziel": "hieb", "art": "plus", "wert": 2 }, { "id": "b", "ziel": "fass", "art": "plus", "wert": 200, "zeitweilig": true }],
        "faehigkeiten": [{ "id": "welle", "art": "eigen", "name": "Dornenwelle", "aktionsarten": ["haupt"], "kosten": [{ "vorrat": "fass", "menge": 25 }], "felder": { "Schaden": "4W10+22", "Reichweite": "15 ft" } },
                          { "id": "tau", "art": "eigen", "name": "Tautropfen", "aktionsarten": ["haupt"], "kosten": [{ "vorrat": "mana", "menge": 15 }, { "vorrat": "fass", "menge": 15 }] }]
    }] })).unwrap()
}

fn mit_mana() -> Regelwerk {
    let mut r = regeln();
    r.eintraege.iter_mut().filter(|e| matches!(e.id.as_str(), "hieb" | "waffenangriff")).for_each(|e| e.gruppe = "kampfwert".into());
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(serde_json::json!([{ "id": "mana", "liste": "vorrat", "name": "Mana" }])).unwrap());
    r
}

fn plus(ziel: &str, n: i32) -> crate::bogen::Abweichung {
    crate::bogen::Abweichung { id: format!("w-{ziel}"), ziel: ziel.into(), art: "plus".into(), wert: Bruch::ganz(n), ..Default::default() }
}

fn nimm(ziel: &str, n: i32) -> crate::bogen::Uebernommen {
    crate::bogen::Uebernommen { id: ziel.into(), ziel: ziel.into(), zahl: Some(Bruch::ganz(n)), quelle: "Tinka.xlsx".into(), ..Default::default() }
}

#[test]
fn eine_form_hebt_die_obergrenze_und_halbiert_mana() {
    let r = mit_mana();
    let mut b = figur(5, &[]);
    b.seiten = vec![dornenform(true)];
    for (alt, soll) in [(4, 6), (7, 9), (8, 9), (11, 11)] {
        b.uebernommen = vec![nimm("hieb", alt)];
        assert_eq!(rechne(&r, &b).wert("hieb").unwrap().zahl, soll, "aus {alt}");
    }
    let zeige = |b: &Bogen| crate::kampf::kampf(&r, b, &rechne(&r, b));
    let k = zeige(&b);
    let preise = |id: &str| k.aktionen.iter().find(|a| a.id == id).unwrap().kosten.iter().map(|p| (p.vorrat.clone(), p.menge, p.sonst)).collect::<Vec<_>>();
    assert_eq!(preise("tau"), [("mana".into(), 8, Some(15)), ("fass".into(), 15, None)], "der eigene Vorrat kostet voll");
    let welle = k.aktionen.iter().find(|a| a.id == "welle").unwrap();
    assert_eq!((welle.felder["Schaden"].as_str(), welle.felder["Reichweite"].as_str()), ("4W10+22", "15 ft"));
    let fass = |k: &crate::kampf::Kampf| k.staende.iter().find(|s| s.id == "fass").map(|s| (s.hoechstens, s.aktuell, s.voll));
    assert_eq!(fass(&k), Some((200, 200, 200)));
    b.seiten = vec![dornenform(false)];
    b.uebernommen = vec![nimm("hieb", 7)];
    assert_eq!(rechne(&r, &b).wert("hieb").unwrap().zahl, 7, "danach gilt der alte Wert");
    assert!(zeige(&b).aktionen.iter().all(|a| a.id != "welle"));
    assert_eq!(fass(&zeige(&b)), Some((0, 0, 200)), "auch wer unverwandelt schläft, hat danach alles");
}

/// Hebt eine Form alle Grundwerte, steigen auch Zahlen aus einem alten Bogen mit.
#[test]
fn hoehere_grundwerte_ziehen_uebernommene_werte_mit() {
    let r = mit_mana();
    let mut b = figur(5, &[]);
    let mut form = dornenform(true);
    form.stufen[0].wirkung = ["g1", "g2", "g3"].iter().map(|g| plus(g, 2)).collect();
    b.uebernommen = vec![nimm("hieb", 5), nimm("g1", 9)];
    let vorher = rechne(&r, &b);
    b.seiten = vec![form];
    let nachher = rechne(&r, &b);
    let z = |e: &Rechnung, id: &str| e.wert(id).unwrap().zahl;
    // Hieb ist je die Hälfte von zwei Grundwerten, beide steigen um zwei.
    assert_eq!((z(&vorher, "hieb"), z(&nachher, "hieb")), (5, 7));
    assert_eq!((z(&vorher, "g1"), z(&nachher, "g1")), (9, 11));
    // Eine Besonderheit an einem Grundwert bleibt wie bisher ohne Einfluss.
    b.seiten.clear();
    b.abweichungen = vec![crate::bogen::Abweichung { besonderheit: "x".into(), ..plus("g1", 4) }];
    assert_eq!(z(&rechne(&r, &b), "hieb"), 5);
}

/// 0.6.22: Je Wirkung steht fest, ob sie schon in der alten Zahl steckt.
#[test]
fn was_obendrauf_kommt_steht_an_jeder_wirkung() {
    use crate::bogen::{Abweichung, Begleiter, Seite, Stufe};
    let r = mit_mana();
    let wirkung = |obendrauf: bool| vec![Abweichung { obendrauf, ..plus("hieb", 1) }, plus("spuersinn", 20)];
    let mit = |wo: &str, obendrauf: bool| {
        let mut b = figur(5, &[]);
        b.uebernommen = vec![nimm("hieb", 5), nimm("spuersinn", 45)];
        match wo {
            "ding" => b.gegenstaende = vec![Gegenstand { id: "d".into(), art: "artefakt".into(), angelegt: true, wirkung: wirkung(obendrauf), ..Default::default() }],
            "begleiter" => b.begleiter = vec![Begleiter { id: "d".into(), wirkung: wirkung(obendrauf), ..Default::default() }],
            art => b.seiten = vec![Seite { id: "s".into(), art: art.into(), stufen: vec![Stufe { id: "t".into(), geschafft: true, wirkung: wirkung(obendrauf), ..Default::default() }], ..Default::default() }],
        }
        b
    };
    let sieht = |b: &Bogen| { let e = rechne(&r, b); (e.wert("hieb").unwrap().zahl, e.wert("spuersinn").unwrap().zahl) };
    for wo in ["ding", "begleiter", "effekte", "pfad"] {
        assert_eq!(sieht(&mit(wo, false)), (5, 45), "{wo}: Altes ändert keine Zahl");
        assert_eq!(sieht(&mit(wo, true)), (6, 45), "{wo}: jede Wirkung für sich");
    }
    // Ablegen nimmt sie wieder weg, ohne die alte Zahl anzufassen.
    let an = mit("ding", true);
    let mut ab = an.clone();
    ab.gegenstaende[0].angelegt = false;
    let ab = crate::altbogen::fuehre_mit(&r, &an, &ab);
    assert_eq!((sieht(&ab).0, ab.uebernommen[0].zahl), (5, Some(Bruch::ganz(5))));
}

/// Ein Schild kann mit seiner Formel obendrauf kommen, während ein anderer
/// Wert schon in der alten Zahl steckt.
#[test]
fn die_formel_eines_schilds_kommt_je_wert_dazu() {
    let mut r = mit_mana();
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(serde_json::json!([
        { "id": "schirm", "liste": "schild", "name": "Schirm", "wirkungen": [{ "ziel": "hieb", "art": "formel", "glieder": [{ "von": "g1", "faktor": 1 }] }, { "ziel": "spuersinn", "art": "plus", "wert": 3 }] }
    ])).unwrap());
    let mut b = figur(5, &[]);
    let frei = rechne(&r, &b).wert("hieb").unwrap().zahl;
    b.uebernommen = vec![nimm("hieb", 5), nimm("spuersinn", 20)];
    b.gegenstaende = vec![Gegenstand { id: "s".into(), art: "schild".into(), vorlage: "schirm".into(), angelegt: true, ..Default::default() }];
    let sieht = |b: &Bogen| { let e = rechne(&r, b); (e.wert("hieb").unwrap().zahl, e.wert("spuersinn").unwrap().zahl) };
    assert_eq!(sieht(&b), (5, 20), "ohne Angabe steckt alles schon drin");
    b.gegenstaende[0].regeln_obendrauf = vec!["hieb".into()];
    let g1 = rechne(&r, &b).wert("g1").unwrap().zahl;
    assert_eq!(sieht(&b), ((5 + g1 - frei).min(8), 20));
    assert_ne!(g1, frei);
    // Ablegen nimmt beides weg: die Formel und was in der alten Zahl steckte.
    let mut ab = b.clone();
    ab.gegenstaende[0].angelegt = false;
    let ab = crate::altbogen::fuehre_mit(&r, &b, &ab);
    assert_eq!(sieht(&ab), (5, 17));
    let wieder = crate::altbogen::fuehre_mit(&r, &ab, &Bogen { gegenstaende: b.gegenstaende.clone(), ..ab.clone() });
    assert_eq!(wieder, b);
}

#[test]
fn vorteile_von_hand_heben_sich_auf_und_sind_begrenzt() {
    use crate::bogen::Abweichung;
    let r = mit_mana();
    let mit = |ziel: &str, wie: &[(&str, i32)]| {
        let mut b = figur(5, &[]);
        b.abweichungen = wie.iter().enumerate().map(|(i, (art, n))| Abweichung { id: format!("v{i}"), art: (*art).into(), wert: Bruch::ganz(*n), grund: "Kleeblatt".into(), besonderheit: "x".into(), ..plus(ziel, 0) }).collect();
        rechne(&r, &b)
    };
    let probe = |wie: &[(&str, i32)]| mit("p2", wie).proben.into_iter().find(|p| p.id == "p2").unwrap();
    let ohne = probe(&[]);
    assert_eq!(ohne.vorteil, 0);
    let einer = probe(&[("vorteil", 1)]);
    assert_eq!((einer.vorteil, einer.punkte), (1, ohne.punkte));
    assert!(einer.teile.iter().any(|t| t.text == "Vorteil" && t.quelle == "Kleeblatt"));
    assert_eq!(probe(&[("vorteil", 2), ("vorteil", 1)]).vorteil, 2);
    assert_eq!(probe(&[("vorteil", 1), ("nachteil", 1)]).vorteil, 0);
    assert_eq!(probe(&[("nachteil", 1)]).vorteil, -1);
    for (ziel, wie, soll) in [("hieb", &[("vorteil", 2)][..], 1), ("g1", &[("nachteil", 1)][..], -1)] {
        assert_eq!(mit(ziel, wie).wert(ziel).unwrap().vorteil, soll, "{ziel}");
    }
}

/// Waffenlose Angriffe (0.6.22): Attacke ohne Waffe, Schaden der Klasse.
fn mit_faeusten() -> Regelwerk {
    let mut r = mit_mana();
    r.eintraege.iter_mut().find(|e| e.id == "g1").unwrap().andere_namen = vec!["GD".into()];
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(serde_json::json!([
        { "id": "at", "liste": "wert", "gruppe": "kampfwert", "name": "Attacke ohne Gerät", "deckel": 16, "formel": [{ "von": "g2", "faktor": 1 }] },
        { "id": "faust", "liste": "waffe", "name": "Faust", "gruppe": "Waffenlos", "felder": { "Schaden": "1W4" } },
        { "id": "ungeuebt", "liste": "zahl", "name": "Ungeübt", "formel": [{ "faktor": -3 }] },
        { "id": "std", "liste": "faehigkeit", "gruppe": "Standardaktion", "name": "Boxen", "aktionsarten": ["haupt"], "text": "1W4 Schaden, mit der Attacke ohne Waffe." },
        { "id": "std2", "liste": "faehigkeit", "gruppe": "Standardaktion", "name": "Schubsen", "aktionsarten": ["neben"], "text": "1W4 Schaden, mit der Attacke ohne Waffe, um 3 verringert." },
        { "id": "u-faust", "liste": "unterklasse", "name": "Boxer", "bezug": ["k2"], "wirkungen": [
            { "ziel": "at", "art": "formel", "glieder": [{ "von": "g1", "faktor": "3/5" }, { "von": "g2", "faktor": "2/5" }] },
            { "ziel": "waffenlos:1W6+0,3×GD+LVL", "art": "hat" }] }
    ])).unwrap());
    r
}

fn boxer() -> Bogen {
    let mut b = figur(5, &[]);
    b.wahl = vec![wahl("volk", "v2"), wahl("unterklasse", "u-faust")];
    let setzt = |ziel: &str, n: i32| crate::bogen::Abweichung { art: "setzt".into(), ..plus(ziel, n) };
    b.abweichungen = vec![setzt("g1", 15), setzt("g2", 15)];
    b
}

#[test]
fn waffenlose_angriffe_folgen_der_attacke_ohne_waffe() {
    use crate::bogen::{Faehigkeit, Schadensteil};
    let r = mit_faeusten();
    let zeige = |b: &Bogen| crate::kampf::kampf(&r, b, &rechne(&r, b));
    let von = |k: &crate::kampf::Kampf, id: &str| k.aktionen.iter().find(|a| a.id == id).map(|a| (a.angriff, a.felder.get("Schaden").cloned().unwrap_or_default(), a.aktionsarten.clone()));
    let mut b = boxer();
    let k = zeige(&b);
    assert_eq!(von(&k, "std"), Some((Some(15), "1W6+10".into(), vec!["haupt".into()])), "4,5 + 5 gerundet");
    assert_eq!(von(&k, "std2").unwrap().0, Some(12));
    assert_eq!(k.aktionen.iter().find(|a| a.id == "std").unwrap().schadensformel, "1W6+0,3×GD+LVL");
    // Ohne diese Klasse bleibt es beim Faustschlag.
    let mut andere = boxer();
    andere.wahl.pop();
    assert_eq!(von(&zeige(&andere), "std").unwrap().1, "1W4");

    // Zwölf Tierformen an einem Artefakt, jede an ihrem Platz.
    let teil = |hoehe: &str, art: &str| Schadensteil { id: format!("t{hoehe}"), hoehe: hoehe.into(), art: art.into(), ..Default::default() };
    let form = |i: usize| Faehigkeit { id: format!("form{i}"), art: "waffenlos".into(), name: format!("Form {i}"), aktionsarten: vec![if i % 2 == 0 { "haupt" } else { "neben" }.into()], schadensteile: vec![teil("1W8", "Klinge"), teil("3W10+LVL", "Feuer")], felder: [("Zustand".to_string(), "Zerkratzt".to_string()), ("Reichweite".into(), "5 ft".into())].into(), ..Default::default() };
    b.gegenstaende = vec![Gegenstand { id: "art".into(), art: "artefakt".into(), name: "Fellmantel".into(), angelegt: true, faehigkeiten: (0..12).map(form).collect(), ..Default::default() }];
    let k = zeige(&b);
    assert_eq!(k.aktionen.iter().filter(|a| a.art == "waffenlos").count(), 12);
    let eine = k.aktionen.iter().find(|a| a.id == "form1").unwrap();
    assert_eq!((eine.angriff, eine.felder["Schaden"].as_str(), eine.felder["Zustand"].as_str(), eine.quelle.as_str()), (Some(15), "1W8 Klinge und 3W10+5 Feuer", "Zerkratzt", "Fellmantel"));
    assert_eq!(eine.aktionsarten, ["neben"]);
    // Ein Bonus auf die Attacke ohne Waffe zählt einmal, bei allen.
    b.abweichungen.push(plus("at", 1));
    assert!(zeige(&b).aktionen.iter().filter(|a| a.art == "waffenlos").all(|a| a.angriff == Some(16)));
    // Abgelegt sind sie weg, aber noch gespeichert.
    b.gegenstaende[0].angelegt = false;
    assert_eq!(zeige(&b).aktionen.iter().filter(|a| a.art == "waffenlos").count(), 0);
    assert_eq!(b.gegenstaende[0].faehigkeiten.len(), 12);
}

#[test]
fn ein_faustschlag_trifft_auch_ungeuebt_mit_der_attacke_ohne_waffe() {
    let r = mit_faeusten();
    let mut b = boxer();
    b.gegenstaende = vec![Gegenstand { id: "f".into(), art: "waffe".into(), vorlage: "faust".into(), angelegt: true, ..Default::default() }];
    assert_eq!(rechne(&r, &b).wert("waffe:f").unwrap().zahl, 15);
    b.abweichungen.push(plus("at", 1));
    b.abweichungen.push(plus("waffe:f", 1));
    assert_eq!(rechne(&r, &b).wert("waffe:f").unwrap().zahl, 17);
}

#[test]
fn der_alte_wert_eines_boxers_wird_einmal_hinterfragt() {
    let r = mit_faeusten();
    let mut b = boxer();
    assert_eq!(rechne(&r, &b).formelfrage, None);
    b.uebernommen = vec![nimm("at", 13)];
    assert_eq!(rechne(&r, &b).formelfrage, Some((13, 15)));
    b.uebernommen[0].bleibt = true;
    assert_eq!((rechne(&r, &b).formelfrage, rechne(&r, &b).wert("at").unwrap().zahl), (None, 13));
}

/// 0.6.23: Zwei Plätze am Volk, zwei weitere an einer mitgebrachten Eigenschaft.
#[test]
fn mehrere_resistenzen_zum_aussuchen_ueber_volk_und_eigenschaft() {
    use crate::bogen::Schutz;
    let mut r = regeln();
    let auswahl = ["Frost", "Hagel", "Dürre", "Sturm", "Nebel"];
    let schutz = |level: u32, anzahl: u32| serde_json::from_value(serde_json::json!([{ "art": "resistenz", "name": "Wetterfest", "auswahl": auswahl, "ab_level": level, "anzahl": anzahl }])).unwrap();
    let volk = r.eintraege.iter_mut().find(|e| e.id == "v2").unwrap();
    volk.schutz = schutz(4, 2);
    volk.bedingt = serde_json::from_value(serde_json::json!([{ "bei": "immer", "wirkungen": [{ "ziel": "bringt:weg", "art": "hat", "ab_level": 11 }] }])).unwrap();
    r.eintraege.push(serde_json::from_value(serde_json::json!({ "id": "weg", "liste": "eigenschaft", "name": "Wetterweg" })).unwrap());
    r.eintraege.last_mut().unwrap().schutz = schutz(18, 2);
    let mit = |level: u32, wahlen: &[(&str, &str)]| {
        let mut b = figur(level, &[]);
        b.wahl[0] = wahl("volk", "v2");
        b.schutz = wahlen.iter().map(|(aus, n)| Schutz { id: format!("s{aus}"), art: "resistenz".into(), name: (*n).into(), aus: (*aus).into(), ..Default::default() }).collect();
        b
    };
    let plaetze = |r: &Regelwerk, b: &Bogen| rechne(r, b).schutzwahlen.into_iter().map(|w| (w.aus, w.gewaehlt, w.auswahl.join(","))).collect::<Vec<_>>();
    let zeile = |a: &str, g: &str, w: &str| (a.to_string(), g.to_string(), w.to_string());
    let offen = |b: &Bogen| crate::bogenpruefung::befunde(&r, b).into_iter().filter(|x| x.stelle.starts_with("schutz:")).count();
    assert!(plaetze(&r, &mit(3, &[])).is_empty());
    // Eine von zweien gewählt: Der zweite Platz bleibt offen und bietet sie nicht noch einmal an.
    let halb = mit(4, &[("v2/4", "Hagel")]);
    assert_eq!(plaetze(&r, &halb), [zeile("v2/4", "Hagel", "Frost,Hagel,Dürre,Sturm,Nebel"), zeile("v2/4/2", "", "Frost,Dürre,Sturm,Nebel")]);
    assert_eq!(offen(&halb), 1);
    // Die Eigenschaft ist ab Level 11 da, ihre Auswahl erst ab 18. Bis dahin fragt niemand.
    let beide = [("v2/4", "Hagel"), ("v2/4/2", "Frost")];
    assert_eq!((plaetze(&r, &mit(17, &beide)).len(), offen(&mit(17, &beide))), (2, 0));
    assert_eq!(plaetze(&r, &mit(18, &beide))[2..], [zeile("weg/18", "", "Dürre,Sturm,Nebel"), zeile("weg/18/2", "", "Dürre,Sturm,Nebel")]);
    // Alle vier gelten je einmal, mit ihrer Herkunft.
    let voll = mit(18, &[("v2/4", "Hagel"), ("v2/4/2", "Frost"), ("weg/18", "Nebel"), ("weg/18/2", "Sturm")]);
    let gilt: Vec<_> = rechne(&r, &voll).schutz.into_iter().filter(|s| auswahl.contains(&s.name.as_str())).map(|s| (s.name, s.quellen.len(), s.quellen[0].ends_with("Level 18"))).collect();
    assert_eq!((gilt, offen(&voll)), (vec![("Hagel".into(), 1, false), ("Frost".into(), 1, false), ("Nebel".into(), 1, true), ("Sturm".into(), 1, true)], 0));
    assert_eq!(rechne(&r, &voll).werte, rechne(&r, &mit(18, &[])).werte);
    // Doppelt Eingetragenes zählt nur einmal, der andere Platz ist wieder offen.
    let doppelt = mit(18, &[("v2/4", "Hagel"), ("weg/18", "Hagel")]);
    assert_eq!((plaetze(&r, &doppelt)[2].1.as_str(), offen(&doppelt)), ("", 3));
    // Eine Eigenschaft mit nur einem Platz.
    let mut einer = r.clone();
    einer.eintraege.last_mut().unwrap().schutz = schutz(18, 1);
    assert_eq!(plaetze(&einer, &mit(18, &beide)).len(), 3);
}

/// 0.6.23: Ein Volk lässt eine Resistenz aussuchen.
#[test]
fn eine_resistenz_zum_aussuchen_gilt_erst_nach_der_wahl() {
    use crate::bogen::Schutz;
    let mut r = regeln();
    let volk = r.eintraege.iter_mut().find(|e| e.id == "v2").unwrap();
    volk.schutz = serde_json::from_value(serde_json::json!([
        { "art": "resistenz", "name": "Wetterfest", "auswahl": ["Frost", "Hagel", "Dürre"] },
        { "art": "resistenz", "name": "Wetterfest", "auswahl": ["Frost", "Hagel", "Dürre"], "ab_level": 4 }
    ]))
    .unwrap();
    let name = volk.name.clone();
    let mit = |level: u32, volk: &str, schutz: &[(&str, &str)]| {
        let mut b = figur(level, &[]);
        b.wahl[0] = wahl("volk", volk);
        b.schutz = schutz.iter().map(|(aus, n)| Schutz { id: format!("s{aus}"), art: "resistenz".into(), name: (*n).into(), aus: (*aus).into(), ..Default::default() }).collect();
        b
    };
    let gilt = |b: &Bogen| rechne(&r, b).schutz.into_iter().filter(|s| s.quellen[0].starts_with(name.as_str())).map(|s| (s.name, s.quellen[0].clone())).collect::<Vec<_>>();
    let offen = |b: &Bogen| crate::bogenpruefung::befunde(&r, b).into_iter().filter(|x| x.stelle.starts_with("schutz:v2")).count();
    let leer = mit(0, "v2", &[]);
    assert_eq!((gilt(&leer), offen(&leer), rechne(&r, &leer).schutzwahlen.len()), (vec![], 1, 1));
    let eins = mit(0, "v2", &[("v2/0", "Hagel")]);
    assert_eq!((gilt(&eins), offen(&eins)), (vec![("Hagel".to_string(), name.clone())], 0));
    // Die Zahlen ändert die Wahl nicht.
    assert_eq!(rechne(&r, &leer).werte, rechne(&r, &eins).werte);
    // Auf dem späteren Level steht nicht noch einmal dasselbe zur Wahl.
    let e = rechne(&r, &mit(4, "v2", &[("v2/0", "Hagel")]));
    assert_eq!((e.schutzwahlen.len(), e.schutzwahlen[1].auswahl.join(","), e.schutzwahlen[1].gewaehlt.as_str()), (2, "Frost,Dürre".into(), ""));
    // Was die Regeln nicht nennen, gilt nicht, und andere Völker fragt niemand.
    assert!(gilt(&mit(0, "v2", &[("v2/0", "Mondlicht")])).is_empty());
    let fremd = mit(4, "v1", &[("v2/0", "Hagel")]);
    assert!(rechne(&r, &fremd).schutzwahlen.is_empty() && !rechne(&r, &fremd).schutz.iter().any(|s| s.name == "Hagel"));
    // „Auf Null“ behält nur, was von Hand eingetragen war.
    let mut b = eins.clone();
    b.schutz.push(Schutz { id: "hand".into(), art: "resistenz".into(), name: "Ruß".into(), ..Default::default() });
    assert_eq!(crate::aufnull::auf_null(&b).ausgeschaltet.iter().filter_map(|a| a.schutz.as_ref()).map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Ruß"]);
}
