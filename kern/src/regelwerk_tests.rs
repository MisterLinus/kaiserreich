use super::*;
use crate::bogen::{Aufstieg, Faehigkeit, Punkte, Uebernommen, Wahl};
use crate::rechner::{Figurwahl, dezimal, figur, probefiguren, rechne};

fn br(t: &str) -> Bruch {
    t.parse().unwrap()
}

/// Ein kleines, frei erfundenes Regelwerk: Gärtner und Seiltänzer.
pub(crate) fn garten() -> Regelwerk {
    let text = r#"{ "formatversion": 1, "id": "grund", "name": "Gartenregeln", "eintraege": [
      { "id": "g1", "liste": "grundwert", "name": "Geduld" },
      { "id": "g2", "liste": "grundwert", "name": "Schwung" },
      { "id": "g3", "liste": "grundwert", "name": "Witz" },
      { "id": "grundwert_start", "liste": "zahl", "name": "Start", "formel": [{ "faktor": 5 }] },
      { "id": "grundwert_hoechstens", "liste": "zahl", "name": "Höchstens", "formel": [{ "faktor": 9 }] },
      { "id": "kaufpunkte", "liste": "zahl", "name": "Kaufpunkte", "formel": [{ "faktor": 7 }] },
      { "id": "kosten_grundwert", "liste": "zahl", "name": "Kosten", "tabelle": [{ "ab": 0, "wert": 1 }, { "ab": 8, "wert": 4 }] },
      { "id": "probe_hoechstens", "liste": "zahl", "name": "Höchstens je Probe", "formel": [{ "faktor": 6 }] },
      { "id": "kosten_probe", "liste": "zahl", "name": "Kosten Probe", "tabelle": [{ "ab": 1, "wert": 1 }, { "ab": 4, "wert": 2 }] },
      { "id": "punkte_je_level", "liste": "zahl", "name": "Je Level", "formel": [{ "faktor": 2 }] },
      { "id": "ungeuebt", "liste": "zahl", "name": "Ungeübt", "formel": [{ "faktor": -4 }] },
      { "id": "probe_wuerfel", "liste": "zahl", "name": "Würfel", "formel": [{ "faktor": 10 }] },
      { "id": "probe_immer_erfolg", "liste": "zahl", "name": "Immer gut", "formel": [{ "faktor": 1 }] },
      { "id": "probe_immer_fehlschlag", "liste": "zahl", "name": "Immer schlecht", "formel": [{ "faktor": 10 }] },
      { "id": "start_saft_fest", "liste": "zahl", "name": "Anfang", "runden": "ab", "formel": [{ "von": "g1", "faktor": "1/2" }] },
      { "id": "saft_je_level", "liste": "zahl", "name": "Saft je Level", "tabelle_nach": "g1", "tabelle": [{ "ab": 0, "wert": 1 }, { "ab": 6, "wert": 3 }] },
      { "id": "hieb", "liste": "wert", "gruppe": "kampf", "name": "Hieb", "deckel": 8, "formel": [{ "von": "g2", "faktor": "1/2" }, { "von": "g1", "faktor": "1/2" }] },
      { "id": "waffenangriff", "liste": "wert", "gruppe": "kampf", "name": "Angriff", "deckel": 8 },
      { "id": "spuersinn", "liste": "wert", "gruppe": "sinne", "name": "Spürsinn", "formel": [{ "von": "g3", "faktor": 1 }, { "von": "probe:p1", "faktor": "1/4" }] },
      { "id": "regeneration_saft", "liste": "wert", "gruppe": "sinne", "name": "Erholung", "formel": [{ "faktor": 10 }, { "von": "g1", "faktor": 1 }] },
      { "id": "saft", "liste": "vorrat", "name": "Saft" },
      { "id": "draussen", "liste": "probengruppe", "name": "Draußen" },
      { "id": "p1", "liste": "probe", "gruppe": "draussen", "name": "Unkraut jäten", "bezug": ["g1", "g1", "g2"] },
      { "id": "stufen", "liste": "stufe", "name": "Level", "wirkungen": [{ "ab_level": 2, "ziel": "bonus:saft", "art": "plus", "wert": 4 }, { "ab_level": 3, "ziel": "wahl:vorteil", "art": "plus", "wert": 1 }] },
      { "id": "v1", "liste": "volk", "name": "Wurzelvolk", "wirkungen": [
        { "ziel": "g1", "art": "setzt", "wert": 6 }, { "ziel": "saft", "art": "setzt", "wert": 10 }, { "ziel": "merkmal:Nachtsicht", "art": "hat" },
        { "ab_level": 3, "ziel": "saft", "art": "plus", "wert": 5 }, { "ab_level": 4, "ziel": "g1", "art": "plus", "wert": 2 } ] },
      { "id": "v2", "liste": "volk", "name": "Windvolk", "wirkungen": [{ "ziel": "saft", "art": "setzt", "wert": 0 }, { "ab_level": 1, "ziel": "saft", "art": "plus", "wert": 1, "je": "level_seit" }] },
      { "id": "k1", "liste": "klasse", "name": "Gärtner", "wirkungen": [{ "ab_level_neben": 13, "ziel": "punkte:draussen", "art": "plus", "wert": 3, "je": "level_seit" }] },
      { "id": "k2", "liste": "klasse", "name": "Seiltänzer" },
      { "id": "u1", "liste": "unterklasse", "name": "Rosengärtner", "bezug": ["k1"], "wirkungen": [
        { "ziel": "saft_je_level", "art": "mindestens", "wert": 2, "ab_level_neben": 11 }, { "ziel": "p1", "art": "vorteil", "wert": 1, "ab_level_neben": 12 } ] },
      { "id": "u2", "liste": "unterklasse", "name": "Hochseil", "bezug": ["k2"], "wirkungen": [
        { "ziel": "hieb", "art": "formel", "glieder": [{ "von": "g3", "faktor": 1 }] }, { "ziel": "deckel:hieb", "art": "setzt", "wert": 9 } ] },
      { "id": "u3", "liste": "unterklasse", "name": "Trockengärtner", "bezug": ["k1"], "wirkungen": [{ "ziel": "saft", "art": "fest", "wert": 0, "ab_level_neben": 11 }, { "ziel": "saft_je_level", "art": "statt", "statt": "g1", "je": "g3" }] },
      { "id": "kombi", "liste": "kombination", "name": "Rankender", "bezug": ["k1", "k2"], "wirkungen": [{ "ab_level": 14, "ziel": "gruppe:kampf", "art": "plus", "wert": "1/10", "je": "g1" }] },
      { "id": "h1", "liste": "herkunft", "name": "Vom Hof", "wirkungen": [{ "ziel": "g2", "art": "plus", "wert": 1 }] },
      { "id": "w1", "liste": "waffe", "name": "Harke", "formel": [{ "von": "g2", "faktor": 1 }] },
      { "id": "s1", "liste": "schild", "name": "Deckel", "wirkungen": [{ "ziel": "hieb", "art": "plus", "wert": 1 }] },
      { "id": "e1", "liste": "element", "name": "Tau" }
    ] }"#;
    serde_json::from_str(text).unwrap()
}

fn wahl(art: &str, id: &str) -> Wahl {
    Wahl { id: format!("{art}-{id}"), art: art.into(), vorlage: id.into(), ..Default::default() }
}

fn stufen(bis: u32, je: &[(u32, &str)]) -> Vec<Aufstieg> {
    (0..=bis).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, gewaehlt: je.iter().filter(|(x, _)| *x == l).map(|x| x.1.to_string()).collect(), ..Default::default() }).collect()
}

fn zahl(r: &Regelwerk, b: &Bogen, id: &str) -> i64 {
    rechne(r, b).wert(id).unwrap_or_else(|| panic!("{id} fehlt")).zahl
}

#[test]
fn jede_zahl_nennt_ihre_teile_und_rundet_genau() {
    let r = garten();
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("volk", "v1"), wahl("herkunft", "h1")];
    b.grundwerte = vec![Punkte { id: "g2".into(), punkte: 1, ..Default::default() }];
    // Geduld 6, Schwung 5 + 1 + 1 = 7, Hieb 3,5 + 3 = 6,5 wird 7.
    let e = rechne(&r, &b);
    let hieb = e.wert("hieb").unwrap();
    assert_eq!((hieb.zahl, hieb.genau.as_str()), (7, "6,5"));
    assert_eq!(hieb.teile.iter().map(|t| format!("{} {}", t.text, t.zahl)).collect::<Vec<_>>(), ["0,5 × Schwung 7 +3,5", "0,5 × Geduld 6 +3"]);
    let schwung = e.wert("g2").unwrap();
    assert_eq!(schwung.teile.iter().map(|t| format!("{}/{}/{}", t.text, t.quelle, t.zahl)).collect::<Vec<_>>(), ["Startwert//= 5", "/Vom Hof/+1", "gesteigert/Erstellung/+1"]);
    assert!(e.werte.iter().all(|w| !w.teile.is_empty()), "keine Zahl ohne Herkunft");
    assert_eq!(e.merkmale[0].quellen, ["Wurzelvolk"]);
    // Kosten zählen ab Volk und Herkunft: von 6 auf 7 kostet 1, auf 8 schon 4.
    assert_eq!(e.budgets[0].ausgegeben, 1);
    b.grundwerte[0].punkte = 2;
    assert_eq!(rechne(&r, &b).budgets[0].ausgegeben, 5);
    assert_eq!([dezimal(br("-1/4")), dezimal(br("13/2")), dezimal(br("1/3"))], ["−0,25", "6,5", "0,333"]);
}

#[test]
fn vorraete_wachsen_mit_dem_grundwert_von_damals() {
    let r = garten();
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("volk", "v1")];
    b.aufstiege = stufen(4, &[(1, "zuwachs:saft"), (2, "zuwachs:saft"), (2, "bonus:saft"), (4, "zuwachs:saft"), (3, "vorteil:p1")]);
    b.aufstiege[0].wuerfe = serde_json::from_str(r#"[{ "wofuer": "start:saft", "ergebnis": 2 }]"#).unwrap();
    b.aufstiege[2].wuerfe = serde_json::from_str(r#"[{ "wofuer": "bonus:saft", "ergebnis": 1 }]"#).unwrap();
    // 10 + abgerundet 3 + 2, dreimal 3, Level 2: 4 + 1, Volk ab 3: 5.
    assert_eq!(zahl(&r, &b, "saft"), 10 + 3 + 2 + 9 + 5 + 5);
    let e = rechne(&r, &b);
    assert_eq!((e.wert("g1").unwrap().zahl, e.wert("regeneration_saft").unwrap().zahl), (8, 18));
    assert_eq!(e.wert("schlaf:saft").unwrap().zahl, 6, "18 % von 34 sind 6,12");
    assert_eq!((e.wahlen[0].hat, e.wahlen[0].ausgegeben, e.proben[0].vorteil), (1, 1, 1));
    // Weniger Geduld am Anfang: Die Level davor zählen noch mit dem alten Wert.
    b.abweichungen = serde_json::from_str(r#"[{ "id": "a", "ziel": "g1", "art": "setzt", "wert": 4, "seit_level": 3, "grund": "Fluch" }]"#).unwrap();
    assert_eq!(zahl(&r, &b, "saft"), 10 + 3 + 2 + 3 + 3 + 1 + 5 + 5);
    // Zeitweiliges ändert die Kampfwerte, nie den Vorrat.
    b.abweichungen = serde_json::from_str(r#"[{ "id": "a", "ziel": "g1", "art": "plus", "wert": 6, "zeitweilig": true, "grund": "Verwandlung" }]"#).unwrap();
    assert_eq!((zahl(&r, &b, "saft"), zahl(&r, &b, "g1")), (34, 14), "zeitweilig darf über den Deckel");
    b.abweichungen[0].ruht = true;
    assert_eq!(zahl(&r, &b, "g1"), 8);
    // Wer mit null beginnt, bekommt keinen Anfang, aber was ihm zusteht.
    b.wahl = vec![wahl("volk", "v2")];
    b.aufstiege.iter_mut().for_each(|a| a.gewaehlt.clear());
    assert_eq!(zahl(&r, &b, "saft"), 4);
}

#[test]
fn neben_kombination_deckel_und_fest() {
    let r = garten();
    let mut b = Bogen::neu("Seil");
    b.wahl = vec![wahl("volk", "v1"), wahl("unterklasse", "u2"), wahl("nebenunterklasse", "u1")];
    b.grundwerte = vec![Punkte { id: "g3".into(), punkte: 7, ..Default::default() }];
    b.aufstiege = stufen(10, &[]);
    let vorher = rechne(&r, &b);
    // Eigene Formel (Witz 12), Deckel 9 statt 8.
    assert_eq!((vorher.wert("hieb").unwrap().zahl, vorher.wert("hieb").unwrap().gedeckelt), (9, Some(9)));
    assert_eq!((vorher.budgets[1].hat, vorher.proben[0].vorteil), (0, 0), "die Nebenklasse wirkt noch nicht");
    b.aufstiege = stufen(14, &[(14, "punkte:draussen")]);
    let e = rechne(&r, &b);
    assert_eq!((e.budgets[1].hat, e.proben[0].vorteil), (2 * 3 + 2, 1), "ab 13 je Level 3, dazu die 2 des Levels");
    assert!(e.wert("hieb").unwrap().teile.iter().any(|t| t.quelle == "Rankender, Level 14" && t.zahl == "+0,8"));
    // „fest“ schlägt jeden Bonus.
    b.wahl[2] = wahl("nebenunterklasse", "u3");
    assert_eq!(zahl(&r, &b, "saft"), 0);
    // Und ein übernommener Wert schlägt alles und bleibt bei jeder Regel gleich.
    b.uebernommen = vec![Uebernommen { id: "u".into(), ziel: "saft".into(), zahl: Some(br("77")), quelle: "alter Bogen".into(), ..Default::default() }];
    let w = rechne(&r, &b).wert("saft").unwrap().clone();
    assert_eq!((w.zahl, w.uebernommen, w.teile.len()), (77, true, 1));
}

#[test]
fn ersetzter_grundwert_beim_aufstieg() {
    let r = garten();
    let mut b = Bogen::neu("Trocken");
    b.wahl = vec![wahl("unterklasse", "u3")];
    b.aufstiege = stufen(1, &[(1, "zuwachs:saft")]);
    let mut ohne = r.clone();
    ohne.eintraege.iter_mut().find(|e| e.id == "u3").unwrap().wirkungen.remove(0);
    assert_eq!(zahl(&ohne, &b, "saft"), 1, "Witz 5 zählt wie Geduld 5");
    b.grundwerte = vec![Punkte { id: "g3".into(), punkte: 1, ..Default::default() }];
    assert_eq!(zahl(&ohne, &b, "saft"), 3);
}

#[test]
fn eine_probe_wuerfelt_auf_einen_anderen_grundwert() {
    let mut r = garten();
    let tausch = serde_json::from_value(serde_json::json!({ "ziel": "gruppe:draussen", "art": "statt", "statt": "g1", "je": "g3" })).unwrap();
    r.eintraege.iter_mut().find(|e| e.id == "h1").unwrap().wirkungen.push(tausch);
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("volk", "v1")];
    let namen = |b: &Bogen| rechne(&r, b).proben[0].werte.iter().map(|w| w.0.clone()).collect::<Vec<_>>();
    let name = |id: &str| r.eintrag(id).unwrap().name.clone();
    assert_eq!(namen(&b), [name("g1"), name("g1"), name("g2")]);
    b.wahl.push(wahl("herkunft", "h1"));
    assert_eq!(namen(&b), [name("g3"), name("g3"), name("g2")]);
}

#[test]
fn waffen_schilde_und_proben() {
    let r = garten();
    let mut b = figur(&r, &Figurwahl { waffe: "w1".into(), schild: "s1".into(), ..Default::default() });
    // Schwung 7, geübt.
    assert_eq!((zahl(&r, &b, "waffe:waffe"), zahl(&r, &b, "hieb")), (7, 8));
    b.wahl.clear();
    assert_eq!(zahl(&r, &b, "waffe:waffe"), 3, "ungeübt");
    b.gegenstaende[1].angelegt = false;
    assert_eq!(zahl(&r, &b, "hieb"), 7);
    // Alle Würfe eines W10 durchgezählt: Ziel 7, 7, 7 und drei Punkte.
    let mut gut = 0;
    for w in 0..1000 {
        let w = [w % 10 + 1, w / 10 % 10 + 1, w / 100 + 1];
        gut += i64::from(!w.contains(&10) && (w.contains(&1) || w.iter().map(|x| (x - 7).max(0)).sum::<i32>() <= 3));
    }
    let p = &rechne(&r, &b).proben[0];
    assert_eq!((p.punkte, i64::from(p.chance)), (3, gut));
    // Vorteil und Nachteil heben sich auf, mehr als doppelt gibt es nicht.
    let mut r2 = r.clone();
    let mut nimm = |arten: &[&str]| {
        r2.eintraege.iter_mut().find(|e| e.id == "stufen").unwrap().wirkungen = arten.iter().map(|a| Wirkung { ziel: "p1".into(), art: a.to_string(), wert: br("1"), ..Default::default() }).collect();
        let p = rechne(&r2, &b).proben[0].clone();
        (p.vorteil, p.chance)
    };
    assert_eq!(nimm(&["vorteil", "nachteil"]), (0, p.chance));
    assert_eq!(nimm(&["vorteil"; 5]).0, 2);
    assert!(nimm(&["vorteil"]).1 > p.chance && nimm(&["nachteil"]).1 < p.chance);
}

// ---------- Ablage, Prüfen, Übernehmen ----------

fn platz() -> (tempfile::TempDir, Regelordner) {
    let t = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(t.path());
    let o = Regelordner::neu(&daten).unwrap();
    (t, o)
}

const ICH: Schreiber = Schreiber { wer: "spielleitung", geraet: "a" };

fn richte_ein(o: &Regelordner) -> Regelwerk {
    let e = o.aus_datei(serde_json::to_string(&garten()).unwrap().as_bytes()).unwrap();
    o.uebernimm(&e, &o.pruefe(&e).unwrap().stand, ICH).unwrap()
}

fn geaendert(r: &Regelwerk, id: &str, tu: impl FnOnce(&mut Eintrag)) -> Entwurf {
    let mut e = r.eintrag(id).unwrap().clone();
    tu(&mut e);
    Entwurf { eintraege: vec![e], ..Default::default() }
}

#[test]
fn einlesen_pruefen_uebernehmen_und_zurueck() {
    let (_t, o) = platz();
    assert!(o.lies().unwrap().eintraege.is_empty());
    assert!(o.aus_datei(b"{}").is_err() && o.aus_datei(b"Unsinn").is_err());
    let r = richte_ein(&o);
    assert_eq!((r.eintraege.len(), r.verlauf.len()), (garten().eintraege.len(), 1));
    assert_eq!(o.lies().unwrap(), r);

    // Zwei echte Charaktere, nur einer vom Wurzelvolk.
    let boegen = Bogenordner::neu(&o.daten).unwrap();
    for (name, volk) in [("Rosa", "v1"), ("Wendel", "v2")] {
        let mut b = Bogen::neu(name);
        b.wahl = vec![wahl("volk", volk)];
        b.aufstiege = stufen(1, &[]);
        boegen.speichere(None, &b, ICH).unwrap();
    }
    let mut e = geaendert(&r, "v1", |e| e.wirkungen[1].wert = br("12"));
    let p = o.pruefe(&e).unwrap();
    assert_eq!((p.charaktere, p.aenderungen.len(), p.aenderungen[0].was), (2, 1, "geaendert"));
    let echte: Vec<_> = p.betroffen.iter().filter(|b| !b.probefigur).collect();
    assert_eq!(echte.len(), 1);
    assert_eq!((echte[0].name.as_str(), echte[0].werte[0].name.as_str(), echte[0].werte[0].alt.as_str(), echte[0].werte[0].neu.as_str()), ("Rosa", "Saft", "13", "15"));
    assert!(p.betroffen.iter().any(|b| b.probefigur));
    assert_eq!(o.lies().unwrap(), r, "Prüfen ändert nichts");

    // Ein anderer Stand als der geprüfte gilt nicht.
    let stand = p.stand.clone();
    e.eintraege[0].wirkungen[1].wert = br("99");
    assert!(o.uebernimm(&e, &stand, ICH).is_err());
    e.eintraege[0].wirkungen[1].wert = br("12");
    let mut dritte = Bogen::neu("Neu");
    dritte.wahl = vec![wahl("volk", "v1")];
    boegen.speichere(None, &dritte, ICH).unwrap();
    assert!(o.uebernimm(&e, &stand, ICH).is_err(), "ein neuer Charakter muss auch zu sehen sein");
    assert_eq!(o.lies().unwrap(), r);
    let zwei = o.uebernimm(&e, &o.pruefe(&e).unwrap().stand, ICH).unwrap();
    assert_eq!((zwei.verlauf.len(), o.vorhandene_fassungen().len()), (2, 2));

    // Zurück zur ersten Fassung, wieder mit Prüfen.
    let zurueck = o.aus_fassung(&r.fassung().unwrap().id).unwrap();
    assert_eq!((zurueck.eintraege.len(), zurueck.entfernt.len()), (1, 0));
    let drei = o.uebernimm(&zurueck, &o.pruefe(&zurueck).unwrap().stand, ICH).unwrap();
    assert_eq!(drei.eintraege, r.eintraege);
    assert!(o.uebernimm(&Entwurf::default(), &o.pruefe(&Entwurf::default()).unwrap().stand, ICH).is_err());
}

#[test]
fn umbenennen_sperren_und_loeschen() {
    let (_t, o) = platz();
    let r = richte_ein(&o);
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("unterklasse", "u1")];
    b.faehigkeiten = vec![Faehigkeit { id: "f".into(), art: "zauber".into(), name: "Eigener Regen".into(), text: "tropft".into(), ..Default::default() }];
    let boegen = Bogenordner::neu(&o.daten).unwrap();
    let b = boegen.speichere(None, &b, ICH).unwrap();
    // Umbenannt bleibt es dieselbe, und niemandes Werte ändern sich.
    let e = geaendert(&r, "k1", |e| e.name = "Landschaftsgärtner".into());
    let p = o.pruefe(&e).unwrap();
    assert!(p.betroffen.iter().all(|b| b.probefigur) && p.befunde.is_empty(), "{:?}", p.befunde);
    let neu = o.uebernimm(&e, &p.stand, ICH).unwrap();
    assert_eq!(rechne(&neu, &b).uebersicht(), rechne(&r, &b).uebersicht());
    assert_eq!(boegen.lies(&b.id).unwrap(), b, "der Bogen selbst bleibt unberührt, samt eigenem Zauber");
    // Gelöscht wird nichts, womit jemand spielt oder worauf etwas verweist.
    for id in ["u1", "k1", "g1"] {
        let e = Entwurf { entfernt: vec![id.into()], ..Default::default() };
        let p = o.pruefe(&e).unwrap();
        assert!(p.befunde.iter().any(|b| b.fehler), "{id}");
        assert!(o.uebernimm(&e, &p.stand, ICH).is_err());
    }
    let e = Entwurf { entfernt: vec!["w1".into()], ..Default::default() };
    let p = o.pruefe(&e).unwrap();
    assert_eq!(p.aenderungen[0].was, "entfernt");
    assert!(o.uebernimm(&e, &p.stand, ICH).unwrap().eintrag("w1").is_none());
    let e = geaendert(&r, "u1", |e| e.nicht_waehlbar = true);
    assert!(!o.pruefe(&e).unwrap().befunde.iter().any(|b| b.fehler));
}

#[test]
fn was_nicht_stimmt_haelt_das_uebernehmen_auf() {
    let (_t, o) = platz();
    let r = richte_ein(&o);
    let fehler = |e: Entwurf| -> Vec<String> { o.pruefe(&e).unwrap().befunde.into_iter().filter(|b| b.fehler).map(|b| b.text).collect() };
    let zauber = Eintrag { id: "z1".into(), liste: "zauber".into(), name: "Tauregen".into(), ..Default::default() };
    assert_eq!(fehler(Entwurf { eintraege: vec![zauber.clone()], ..Default::default() }), ["Ein Zauber braucht noch: Aktionsart, Begrenzung, Element."]);
    let fertig = Eintrag { aktionsarten: vec!["haupt".into()], begrenzungen: vec![Begrenzung { je: "kampf".into(), anzahl: 1, ..Default::default() }], element: "e1".into(), ..zauber };
    assert!(fehler(Entwurf { eintraege: vec![fertig], ..Default::default() }).is_empty());
    for tu in [
        (|e: &mut Eintrag| e.name.clear()) as fn(&mut Eintrag),
        |e| e.formel[0].von = "gibtsnicht".into(),
        |e| e.formel[0].von = "hieb".into(),
        |e| e.formel[0].von = "waffenangriff".into(),
        |e| e.wirkungen.push(Wirkung { ziel: "nirgends".into(), art: "plus".into(), ..Default::default() }),
        |e| e.wirkungen.push(Wirkung { ziel: "g1".into(), art: "irgendwie".into(), ..Default::default() }),
        |e| e.wirkungen.push(Wirkung { ziel: "g1".into(), art: "hat".into(), ..Default::default() }),
        |e| e.liste = "volk".into(),
    ] {
        let mut e = geaendert(&r, "hieb", tu);
        if e.eintraege[0].formel[0].von == "waffenangriff" {
            // Ein Kreis über zwei Einträge.
            e.eintraege.push(Eintrag { formel: vec![Glied { von: "hieb".into(), faktor: br("1"), ..Default::default() }], ..r.eintrag("waffenangriff").unwrap().clone() });
        }
        assert!(!fehler(e).is_empty());
    }
    // Ein Kreis, der trotzdem in der Datei steht, hält die Rechnung nicht an.
    let mut kreis = r.clone();
    kreis.eintraege.iter_mut().find(|e| e.id == "hieb").unwrap().formel[0].von = "hieb".into();
    rechne(&kreis, &Bogen::neu("x"));
}

#[test]
fn zwei_geraete_und_der_entwurf() {
    let (_t, o) = platz();
    let r = richte_ein(&o);
    let auf = |id: &str, name: &str, g: &'static str, jetzt: i64| {
        let mut neu = r.clone();
        neu.eintraege.iter_mut().find(|e| e.id == id).unwrap().name = name.into();
        neu.verlauf.push(Fassung { id: Kennung::neu().als_str().into(), am: jetzt, ..Default::default() });
        vermerke(Some(&r), &mut neu, Schreiber { wer: "spielleitung", geraet: g }, jetzt);
        neu
    };
    let spaet = r.fassung().unwrap().am + 1000;
    let (a, b) = (auf("v1", "Wurzelleute", "a", spaet), auf("v2", "Windleute", "b", spaet + 5));
    let beide = vereine_regeln(&a, &b).unwrap();
    assert_eq!((beide.eintrag("v1").unwrap().name.as_str(), beide.eintrag("v2").unwrap().name.as_str(), beide.verlauf.len()), ("Wurzelleute", "Windleute", 3));
    assert!(beide.ersetzt.is_empty());
    let c = auf("v1", "Knollenleute", "b", spaet + 9);
    let streit = vereine_regeln(&a, &c).unwrap();
    assert_eq!(streit.eintrag("v1").unwrap().name, "Knollenleute");
    assert_eq!(ersetzter_eintrag(&streit.ersetzt[0]).unwrap().name, "Wurzelleute");
    assert_eq!(streit, vereine_regeln(&c, &a).unwrap());
    // Gesehen ist gesehen.
    schreibe_verschluesselt(&o.daten, &o.pfad(), &streit.text()).unwrap();
    let id = streit.ersetzt[0].id.clone();
    assert!(o.erledige(&id, ICH).unwrap().ersetzt[0].erledigt > 0);

    let e = geaendert(&r, "v1", |e| e.name = "Halb fertig".into());
    o.speichere_entwurf("geraet/../x", &e).unwrap();
    assert_eq!(o.lies_entwurf("geraet/../x").unwrap(), e);
    assert!(o.lies_entwurf("anderes").unwrap().ist_leer());
    o.speichere_entwurf("geraet/../x", &Entwurf::default()).unwrap();
    assert!(!o.entwurfspfad("geraet/../x").exists());
    assert!(ist_regelwerk("regelwerk/grund/regeln.json") && !ist_regelwerk("regelwerk/grund/entwurf-a.json"));
}

#[test]
fn probefiguren_benutzen_was_sich_aendert() {
    let r = garten();
    assert_eq!(probefiguren(&r, &[]).len(), 3);
    for id in ["v2", "u2", "w1", "h1"] {
        assert!(probefiguren(&r, &[id]).iter().any(|b| b.wahl.iter().any(|w| w.vorlage == id)), "{id}");
    }
    let kombi = probefiguren(&r, &["kombi"]);
    assert!(rechne(&r, &kombi[2]).wert("hieb").unwrap().teile.iter().any(|t| t.quelle.starts_with("Rankender")));
    assert!(probefiguren(&Regelwerk::leer("grund"), &[]).is_empty());
}

/// Rechnet eigene Bögen nach einem eigenen Regelwerk nach. Beides liegt
/// außerhalb des Repositorys: `KAISERREICH_REGELPROBE` nennt den Ordner mit
/// `regeln.json` und `probe/*.json` aus `bogen` und `soll`.
#[test]
#[ignore = "braucht eigene Regeln"]
fn eigene_boegen_nachrechnen() {
    let ordner = std::path::PathBuf::from(std::env::var("KAISERREICH_REGELPROBE").unwrap());
    let r = Regelwerk::aus_bytes(&std::fs::read(ordner.join("regeln.json")).unwrap(), &ordner).unwrap();
    let leer = Regelwerk::leer("grund");
    for b in befunde(&leer, &r, &Entwurf { eintraege: r.eintraege.clone(), ..Default::default() }, &[]) {
        println!("{} {}: {}", if b.fehler { "FEHLER" } else { "Hinweis" }, b.name, b.text);
    }
    let mut anders = 0;
    for d in std::fs::read_dir(ordner.join("probe")).unwrap().flatten() {
        let w: Value = serde_json::from_slice(&std::fs::read(d.path()).unwrap()).unwrap();
        let b: Bogen = serde_json::from_value(w["bogen"].clone()).unwrap();
        let e = rechne(&r, &b);
        println!("== {}", b.name);
        // Auf Wunsch auch so, wie die Oberfläche es bekommt, und was der Prüfknopf sagt.
        if let Ok(ziel) = std::env::var("KAISERREICH_REGELPROBE_AUS") {
            let bericht = crate::bogenpruefung::pruefe(&r, &b);
            let auf = Aufstieg { level: e.level as u32 + 1, ..Default::default() };
            let mut hoeher = b.clone();
            hoeher.aufstiege.push(auf);
            let aufstieg = serde_json::json!({ "angebot": crate::kampf::angebot(&r, &hoeher, e.level as u32 + 1), "rechnung": rechne(&r, &hoeher) });
            let alles = serde_json::json!({ "bogen": b, "rechnung": e, "kampf": crate::kampf::kampf(&r, &b, &e), "bericht": bericht, "aufstieg": aufstieg, "level": { "rechnung": rechne(&r, &crate::kampf::bei_level(&r, &b, 20, "leben").0), "geschaetzt": crate::kampf::bei_level(&r, &b, 20, "leben").1, "nebenklasse": true } });
            std::fs::write(std::path::Path::new(&ziel).join(d.file_name()), serde_json::to_vec(&alles).unwrap()).unwrap();
        }
        for (id, soll) in w["soll"].as_object().unwrap() {
            let budget = id.strip_prefix("budget:").and_then(|g| e.budgets.iter().find(|x| x.id == g)).map(|x| x.hat);
            let ist = budget.or(e.wert(id).map(|x| x.zahl)).unwrap_or(0);
            if soll.as_i64() != Some(ist) {
                anders += 1;
                println!("  {id}: Bogen {soll}, gerechnet {ist} {:?}", e.wert(id).map(|x| x.teile.iter().map(|t| format!("{} {} {}", t.quelle, t.text, t.zahl)).collect::<Vec<_>>()));
            }
        }
        println!("  Budgets {:?}", e.budgets.iter().map(|x| (&x.name, x.hat, x.ausgegeben)).collect::<Vec<_>>());
        println!("  Wahlen {:?}", e.wahlen.iter().map(|x| (&x.name, x.hat, x.ausgegeben)).collect::<Vec<_>>());
        println!("  Vorteile {:?}", e.proben.iter().filter(|p| p.vorteil != 0).map(|p| (&p.name, p.vorteil)).collect::<Vec<_>>());
        println!("  Merkmale {:?}", e.merkmale.iter().map(|m| &m.name).collect::<Vec<_>>());
    }
    println!("{anders} Abweichungen");
}

/// Linus' Fall vom 25.12.: gekauft bis zur Grenze, dazu zwei Eigenschaften.
/// Der Wert stand über dem, was vor dem ersten Aufstieg möglich ist.
#[test]
fn eigenschaften_heben_nicht_ueber_die_grenze_der_erstellung() {
    let mut r = garten();
    let mehr = r#"[
      { "id": "grundwert_kauf_hoechstens", "liste": "zahl", "name": "Kauf", "formel": [{ "faktor": 8 }] },
      { "id": "gut", "liste": "eigenschaft", "name": "Flink", "wirkungen": [{ "ziel": "g2", "art": "plus", "wert": 1 }] },
      { "id": "gut2", "liste": "eigenschaft", "name": "Rege", "wirkungen": [{ "ziel": "g2", "art": "plus", "wert": 1 }] },
      { "id": "schlecht", "liste": "eigenschaft", "name": "Lahm", "wirkungen": [{ "ziel": "g2", "art": "plus", "wert": -1 }] },
      { "id": "kk", "liste": "klasse", "name": "Springer", "wirkungen": [{ "ab_level": 1, "ziel": "g2", "art": "plus", "wert": 1 }, { "ab_level": 3, "ziel": "g2", "art": "plus", "wert": 1 }] } ]"#;
    r.eintraege.extend(serde_json::from_str::<Vec<Eintrag>>(mehr).unwrap());
    let bogen = |wahlen: &[(&str, &str)], punkte: i64, level: u32| {
        let mut b = Bogen::neu("Tinka");
        b.wahl = wahlen.iter().map(|(a, i)| wahl(a, i)).collect();
        b.grundwerte = vec![Punkte { id: "g2".into(), punkte, ..Default::default() }];
        b.aufstiege = (1..=level).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() }).collect();
        b
    };
    let stand = |b: &Bogen| {
        let e = rechne(&r, b);
        (e.wert("g2").unwrap().zahl, e.preise["g2"].wert, e.preise["g2"].verfaellt, e.preise["g2"].naechster)
    };
    // Eigenschaften machen das Steigern weder teurer noch früher unmöglich, die Herkunft schon.
    assert_eq!(stand(&bogen(&[("eigenschaft", "gut")], 2, 0)), (8, 7, 0, Some(4)));
    assert_eq!(stand(&bogen(&[("herkunft", "h1")], 2, 0)), (8, 8, 0, None));
    // Zusammen bleibt es bei der Grenze, und die Punkte verfallen.
    let voll = bogen(&[("eigenschaft", "gut"), ("eigenschaft", "gut2"), ("klasse", "kk")], 3, 0);
    assert_eq!(stand(&voll), (8, 8, 2, None));
    let fehler = |b: &Bogen| crate::bogenpruefung::befunde(&r, b).into_iter().filter(|x| x.stelle == "grundwert:g2").map(|x| (x.gruppe, x.text)).collect::<Vec<_>>();
    let text = "„Schwung“ käme bei der Erstellung mit allem zusammen auf 10. Vor dem ersten Aufstieg sind höchstens 8 möglich, 2 Punkte verfallen.";
    assert_eq!(fehler(&voll), [(crate::bogenpruefung::Gruppe::Fehler, text.to_string())]);
    // Rauf und runter heben sich auf, bevor die Grenze greift.
    let auf = bogen(&[("eigenschaft", "gut"), ("eigenschaft", "schlecht")], 3, 0);
    assert_eq!((stand(&auf), fehler(&auf).len()), ((8, 8, 0, None), 0));
    // Ab dem ersten Aufstieg geht es bis zum Höchstwert, danach nicht mehr.
    let gestiegen = |level| stand(&bogen(&[("eigenschaft", "gut"), ("klasse", "kk")], 3, level)).0;
    assert_eq!([gestiegen(0), gestiegen(1), gestiegen(3)], [8, 9, 9]);
}

#[test]
fn doppelten_vorteil_gibt_es_nur_auf_proben() {
    let mut r = garten();
    r.eintraege.extend(serde_json::from_str::<Vec<Eintrag>>(r#"[
      { "id": "a", "liste": "eigenschaft", "name": "Eins", "wirkungen": [{ "ziel": "g1", "art": "vorteil", "wert": 1 }, { "ziel": "hieb", "art": "nachteil", "wert": 1 }, { "ziel": "p1", "art": "vorteil", "wert": 1 }] },
      { "id": "b", "liste": "eigenschaft", "name": "Zwei", "wirkungen": [{ "ziel": "g1", "art": "vorteil", "wert": 1 }, { "ziel": "hieb", "art": "nachteil", "wert": 2 }, { "ziel": "p1", "art": "vorteil", "wert": 1 }] } ]"#).unwrap());
    let mut b = Bogen::neu("Tinka");
    b.wahl = vec![wahl("eigenschaft", "a"), wahl("eigenschaft", "b")];
    let e = rechne(&r, &b);
    assert_eq!((e.wert("g1").unwrap().vorteil, e.wert("hieb").unwrap().vorteil, e.proben[0].vorteil), (1, -1, 2));
    let doppelt = |b: &Bogen| crate::bogenpruefung::befunde(&r, b).iter().filter(|x| x.text.contains("doppelt im Vorteil")).map(|x| x.stelle.clone()).collect::<Vec<_>>();
    assert!(doppelt(&b).is_empty(), "was von selbst zusammenkommt, ist kein Fehler");
    // Selbst gewählt bringt ein zweiter nichts. Er bleibt stehen und wird gemeldet.
    b.wahl.pop();
    b.aufstiege = stufen(3, &[(3, "grundwertvorteil:g1")]);
    assert_eq!(rechne(&r, &b).wert("g1").unwrap().vorteil, 1);
    assert_eq!(doppelt(&b), ["level:3"]);
    // Vorteil auf den Grundwert und auf die Probe zählen in der Probe zusammen.
    let chance = |arten: &[&str]| {
        let mut b = Bogen::neu("Tinka");
        b.aufstiege = stufen(1, &arten.iter().map(|a| (1, *a)).collect::<Vec<_>>());
        rechne(&r, &b).proben[0].chance
    };
    let beides = chance(&["vorteil:p1", "grundwertvorteil:g1", "grundwertvorteil:g2"]);
    assert_eq!(beides, chance(&["vorteil:p1", "vorteil:p1"]));
    assert!(beides > chance(&["vorteil:p1"]));
}

#[test]
fn eine_neue_regeldatei_nimmt_nichts_aus_der_app_weg() {
    let (_t, o) = platz();
    let r = richte_ein(&o);
    let z = Eintrag { id: "z9".into(), liste: "zauber".into(), name: "Funke".into(), element: "glut".into(), aktionsarten: vec!["haupt".into()], begrenzungen: vec![Default::default()], ..Default::default() };
    let glut = Eintrag { id: "glut".into(), liste: "element".into(), name: "Glut".into(), ..Default::default() };
    let e = Entwurf { eintraege: vec![glut.clone(), z], ..Default::default() };
    o.uebernimm(&e, &o.pruefe(&e).unwrap().stand, ICH).unwrap();
    let fassungen = o.lies().unwrap().verlauf.len();
    let offen = geaendert(&r, "v1", |e| e.text = "Entwurf".into());
    o.speichere_entwurf("a", &offen).unwrap();
    o.setze_oeffentlich(&["z9".into(), "v1".into()], true, ICH).unwrap();
    o.setze_artikel(&[("v1".to_string(), "welt/wurzel".to_string())].into(), ICH).unwrap();
    let da = o.lies().unwrap();
    assert!(da.eintrag("z9").unwrap().oeffentlich && !da.eintrag("v1").unwrap().oeffentlich, "nur Zauber");
    assert_eq!(da.verlauf.len(), fassungen, "keine neue Fassung");
    assert_eq!(o.lies_entwurf("a").unwrap().eintraege[0].artikel, "welt/wurzel", "der Entwurf weiß es auch");
    let mut datei = garten();
    datei.eintraege.push(glut);
    let e = o.aus_datei(serde_json::to_string(&datei).unwrap().as_bytes()).unwrap();
    assert!(e.eintraege.is_empty() && e.entfernt.is_empty(), "{e:?}");
}

/// 0.6.12: Eine Kampagne legt eigene Regeln über die Grundregeln. Erfunden:
/// zwölf Level, die Stufen der Klasse auf den Leveln 2, 5 und 9, eine zweite
/// und dritte Klasse, Punkte und Zuwachs nach dem Level.
fn hochbeet() -> Vec<Eintrag> {
    serde_json::from_str(
        r#"[
      { "id": "ersetzt:stufe", "liste": "ersetzt", "name": "Eigene Level" },
      { "id": "probe_hoechstens", "liste": "entfaellt", "name": "Kein Höchstwert" },
      { "id": "kombination_waehlen", "liste": "zahl", "name": "Paare aussuchen", "formel": [{ "faktor": 1 }] },
      { "id": "zuwachs_fest", "liste": "zahl", "name": "Zuwachs ohne Wahl", "formel": [{ "faktor": 1 }] },
      { "id": "klassenstufen", "liste": "zahl", "name": "Stufen der Klasse", "tabelle": [{ "ab": 1, "wert": 2 }, { "ab": 2, "wert": 5 }, { "ab": 3, "wert": 9 }] },
      { "id": "nebenstufen_2", "liste": "zahl", "name": "Zweite Klasse", "tabelle": [{ "ab": 11, "wert": 6 }, { "ab": 12, "wert": 7 }, { "ab": 13, "wert": 8 }] },
      { "id": "nebenstufen_3", "liste": "zahl", "name": "Dritte Klasse", "tabelle": [{ "ab": 11, "wert": 10 }, { "ab": 12, "wert": 11 }] },
      { "id": "punkte_je_level", "liste": "zahl", "name": "Je Level", "tabelle": [{ "ab": 0, "wert": 2 }, { "ab": 4, "wert": 0 }] },
      { "id": "saft_je_level", "liste": "zahl", "name": "Saft je Level", "tabelle_nach": "level", "tabelle": [{ "ab": 0, "wert": 0 }, { "ab": 4, "wert": 3 }, { "ab": 8, "wert": 1 }] },
      { "id": "hb-3", "liste": "stufe", "name": "Level 3", "text": "Ein Wort der Spielleitung", "wirkungen": [{ "ab_level": 3, "ziel": "wahl:kombination1", "art": "plus", "wert": 1 }] },
      { "id": "k1", "liste": "klasse", "name": "Gärtner", "wirkungen": [
        { "ab_level": 1, "ziel": "g2", "art": "plus", "wert": 1 }, { "ab_level": 3, "ziel": "g3", "art": "plus", "wert": 1 },
        { "ab_level_neben": 13, "ziel": "punkte:draussen", "art": "plus", "wert": 3 } ] }
    ]"#,
    )
    .unwrap()
}

#[test]
fn eine_schicht_legt_eigene_regeln_ueber_die_grundregeln() {
    let grund = garten();
    let r = grund.mit_schicht(&hochbeet());
    assert_eq!(grund, garten(), "die Grundregeln bleiben unberührt");
    assert_eq!(grund.mit_schicht(&[]), grund);
    assert_eq!(r.liste("stufe").map(|e| e.id.as_str()).collect::<Vec<_>>(), ["hb-3"], "die Leveltabelle ist ganz ersetzt");
    assert_eq!(r.liste("klasse").filter(|e| e.id == "k1").count(), 1, "ein Eintrag mit derselben Kennung ersetzt den alten");
    assert!(r.eintrag("v1").is_some() && r.liste("ersetzt").next().is_none());
    let grenze = |r: &Regelwerk| rechne(r, &Bogen::neu("Beet")).preise["p1"].hoechstens;
    assert_eq!((grenze(&grund), grenze(&r)), (Some(6), None), "wie viele Punkte man höchstens tippen kann (0.6.18)");
    assert!(r.eintrag("probe_hoechstens").is_none() && r.liste("entfaellt").next().is_none(), "ein einzelner Eintrag lässt sich herausnehmen");

    // Die Stufen der ersten Klasse liegen auf eigenen Leveln.
    let mut b = Bogen::neu("Beet");
    b.wahl = vec![wahl("volk", "v1"), wahl("unterklasse", "u1")];
    let mut auf = |l: u32| {
        b.aufstiege = (1..=l).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() }).collect();
        rechne(&r, &b)
    };
    let g2 = |e: &Rechnung| e.wert("g2").unwrap().zahl;
    assert_eq!((g2(&auf(1)), g2(&auf(2))), (5, 6), "Stufe 1 der Klasse gilt ab Level 2");
    let g3 = |e: &Rechnung| e.wert("g3").unwrap().zahl;
    assert_eq!((g3(&auf(8)), g3(&auf(9))), (5, 6), "Stufe 3 der Klasse gilt ab Level 9");
    // Zuwachs ohne Wahl, nach dem Level: 0 bis Level 3, je 3 auf 4 bis 7, je 1 ab 8, wegen der Unterklasse aber mindestens 2.
    // Dazu 10 vom Volk, 3 vom Anfang und 5 ab Level 3.
    let saft = |e: &Rechnung| e.wert("saft").unwrap().zahl;
    assert_eq!((saft(&auf(2)), saft(&auf(3)), saft(&auf(5)), saft(&auf(9))), (17, 24, 30, 40));

    assert!(auf(9).werte.iter().all(|w| w.gruppe != "vorrat" || w.id.contains("saft")), "kein Vorrat taucht nur wegen des festen Zuwachses auf");
    // Punkte für Proben gibt es nur auf den Leveln, für die die Tabelle welche nennt.
    b.aufstiege = (1..=5).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, gewaehlt: vec!["punkte:draussen".into()], ..Default::default() }).collect();
    let hat = |e: &Rechnung| e.budgets.iter().find(|x| x.id == "draussen").unwrap().hat;
    assert_eq!(hat(&rechne(&r, &b)), 9, "je 2 auf Level 1 bis 3, danach nichts; dazu 3 von der Klasse");

    // Eine zweite und dritte Klasse wirken zusammen, jede ab ihren eigenen Leveln.
    b.wahl.push(wahl("nebenunterklasse", "u2"));
    b.wahl.push(wahl("nebenunterklasse3", "u3"));
    b.wahl.push(Wahl { id: "n3".into(), art: "nebenklasse3".into(), vorlage: "k1".into(), ..Default::default() });
    assert_eq!(crate::rechner::klassenplatz("nebenunterklasse"), 1);
    assert_eq!(crate::rechner::klassenplatz("nebenunterklasse3"), 2);
    assert_eq!(crate::rechner::klassenplatz("unterklasse"), 0);
    b.aufstiege = (1..=12).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() }).collect();
    let e = rechne(&r, &b);
    // Kein Paar kommt von selbst: Die Boni werden ausgesucht.
    assert!(e.merkmale.iter().all(|m| !m.quellen.iter().any(|q| q.contains("Rankender"))), "{:?}", e.merkmale);
    assert!(e.wahlen.iter().any(|w| w.id == "kombination1" && w.hat == 1), "{:?}", e.wahlen);
    // u3 als dritte Klasse hält den Saft ab Level 10 auf null fest (Stufe 11 der Nebenklasse).
    b.aufstiege.truncate(9);
    assert!(saft(&rechne(&r, &b)) > 0);
    b.aufstiege = (1..=10).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() }).collect();
    assert_eq!(saft(&rechne(&r, &b)), 0);
}

/// 0.6.12: Eine Kampagne kann die Stufen der Unterklasse einer weiteren Klasse
/// auf andere Level legen als die der Klasse selbst.
#[test]
fn unterklassen_weiterer_klassen_haben_eigene_level() {
    let tab = |id: &str, zeilen: &str| -> Eintrag { serde_json::from_str(&format!(r#"{{ "id": "{id}", "liste": "zahl", "name": "{id}", "tabelle": [{zeilen}] }}"#)).unwrap() };
    let saft_auf = |schicht: &[Eintrag], level: u32| {
        let r = garten().mit_schicht(schicht);
        let mut b = Bogen::neu("Beet");
        b.wahl = vec![wahl("volk", "v1"), wahl("unterklasse", "u1"), wahl("nebenunterklasse3", "u3")];
        b.aufstiege = (1..=level).map(|l| Aufstieg { id: format!("stufe-{l}"), level: l, ..Default::default() }).collect();
        rechne(&r, &b).wert("saft").map(|w| w.zahl)
    };
    // u3 setzt den Saft ab seiner Stufe 11 fest auf 0.
    let nur_klasse = [tab("nebenstufen_3", r#"{ "ab": 11, "wert": 9 }"#)];
    assert!(saft_auf(&nur_klasse, 8) != Some(0) && saft_auf(&nur_klasse, 9) == Some(0), "ohne eigene Tabelle gilt die der Klasse");
    let beide = [tab("nebenstufen_3", r#"{ "ab": 11, "wert": 9 }"#), tab("nebenstufen_3_unterklasse", r#"{ "ab": 11, "wert": 7 }"#)];
    assert!(saft_auf(&beide, 6) != Some(0) && saft_auf(&beide, 7) == Some(0), "die Unterklasse greift auf ihrem eigenen Level");
}

/// 0.6.16: Die Vorschau rechnet jeden nach den Regeln seiner Kampagne. Was sie
/// verspricht, steht nach dem Übernehmen auch auf dem Bogen.
#[test]
fn die_vorschau_rechnet_mit_den_regeln_der_kampagne() {
    use crate::kampagne::{Kampagne, Kampagnenordner, Platz, Schichten};
    let (_t, o) = platz();
    let r = richte_ein(&o);
    let boegen = Bogenordner::neu(&o.daten).unwrap();
    let mut k = Kampagne::neu("Hochbeet");
    // In dieser Kampagne ist das Wurzelvolk ein anderes.
    k.regeln = vec![Eintrag { wirkungen: vec![Wirkung { ziel: "saft".into(), art: "setzt".into(), wert: br("40"), ..Default::default() }], ..r.eintrag("v1").unwrap().clone() }];
    let anlegen = |name: &str, zustand: &str, art: &str| {
        let mut b = Bogen::neu(name);
        (b.zustand, b.art) = (zustand.into(), art.into());
        b.wahl = vec![wahl("volk", "v1")];
        b.aufstiege = stufen(1, &[(1, "zuwachs:saft")]);
        b
    };
    let mut drin = anlegen("Rosa", "", "charakter");
    let platz = Platz { id: "platz1".into(), bogen: drin.id.to_string(), ..Default::default() };
    k.plaetze = vec![platz];
    let k = Kampagnenordner::neu(&o.daten).unwrap().speichere(None, &k, ICH).unwrap();
    drin.kampagnen = vec![format!("{}/platz1", k.id)];
    // Wer nur bittet, aber keinen Platz hat, rechnet nach den Grundregeln.
    let mut bittet = anlegen("Wendel", "", "charakter");
    bittet.kampagnen = vec![format!("{}/platz1", k.id)];
    for b in [&drin, &bittet, &anlegen("Alt", "ruhestand", "charakter"), &anlegen("Tot", "gefallen", "charakter"), &anlegen("Profil", "", "profil")] {
        boegen.speichere(None, b, ICH).unwrap();
    }

    // Nur das Wurzelvolk der Grundregeln: Rosa trifft es nicht.
    let e = geaendert(&r, "v1", |e| e.wirkungen[1].wert = br("12"));
    let p = o.pruefe(&e).unwrap();
    let echte = |p: &Pruefung| -> Vec<(String, String, bool)> {
        let mut aus: Vec<_> = p.betroffen.iter().filter(|b| !b.probefigur).map(|b| (b.name.clone(), b.kampagne.clone(), b.ruhestand)).collect();
        aus.sort();
        aus
    };
    assert_eq!(echte(&p), [("Alt".into(), String::new(), true), ("Wendel".into(), String::new(), false)]);
    assert_eq!(p.charaktere, 3, "Gefallene und Profile zählen nicht");

    // Etwas, das auch Rosa trifft. Ihre Zahlen kommen aus den Kampagnenregeln.
    let mut e = geaendert(&r, "saft_je_level", |e| {
        e.tabelle.truncate(1);
        e.tabelle[0].wert = br("7");
    });
    e.notiz = "Mehr Saft".into();
    let p = o.pruefe(&e).unwrap();
    let rosa = p.betroffen.iter().find(|b| b.name == "Rosa").unwrap().clone();
    assert_eq!((rosa.kampagne.as_str(), rosa.bogen.as_str()), ("Hochbeet", drin.id.als_str()));

    // Ändert die Kampagne ihre Regeln, gilt die Prüfung nicht mehr.
    let mut anders = k.clone();
    anders.regeln[0].wirkungen[0].wert = br("50");
    let ordner = Kampagnenordner::neu(&o.daten).unwrap();
    let anders = ordner.speichere(Some(&k), &anders, ICH).unwrap();
    assert!(o.uebernimm(&e, &p.stand, ICH).is_err());

    let p = o.pruefe(&e).unwrap();
    let neu = o.uebernimm(&e, &p.stand, ICH).unwrap();
    let schichten = Schichten::neu(&o.daten, &neu);
    for b in p.betroffen.iter().filter(|b| !b.probefigur) {
        let bogen = boegen.lies(&crate::kennung::Kennung::parse(&b.bogen).unwrap()).unwrap();
        let jetzt = rechne(&schichten.regeln(&neu, &bogen), &bogen).uebersicht();
        for w in &b.werte {
            assert_eq!(jetzt.iter().find(|z| z.0 == w.id).map_or("–", |z| z.2.as_str()), w.neu, "{} {}", b.name, w.name);
        }
    }
    let saft = p.betroffen.iter().find(|b| b.name == "Rosa").unwrap().werte.iter().find(|w| w.id == "saft").unwrap().clone();
    assert!(saft.neu.parse::<i64>().unwrap() >= 50, "{saft:?}");
    assert_eq!(anders.plaetze.len(), 1);
}

#[test]
fn neue_hinweise_der_regelpruefung_stehen_in_der_vorschau() {
    let (_t, o) = platz();
    let r = richte_ein(&o);
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("volk", "v1")];
    b.aufstiege = stufen(1, &[]);
    Bogenordner::neu(&o.daten).unwrap().speichere(None, &b, ICH).unwrap();
    // Keine Zahl ändert sich, und trotzdem ist jemand betroffen.
    let p = o.pruefe(&geaendert(&r, "v1", |e| e.nicht_waehlbar = true)).unwrap();
    let rosa = p.betroffen.iter().find(|x| x.name == "Rosa").unwrap();
    assert!(rosa.werte.is_empty() && rosa.hinweise.iter().any(|h| h.contains("nicht wählbar")), "{rosa:?}");
    let p = o.pruefe(&geaendert(&r, "v1", |e| e.text = "Anders beschrieben".into())).unwrap();
    assert!(p.betroffen.iter().all(|x| x.probefigur), "was schon vorher fehlte, ist nicht neu");
    // Mehr Punkte zum Verteilen sind eine andere Zahl, kein neuer Hinweis.
    let p = o.pruefe(&geaendert(&r, "kaufpunkte", |e| e.formel[0].faktor = br("8"))).unwrap();
    let rosa = p.betroffen.iter().find(|x| x.name == "Rosa").unwrap();
    assert!(!rosa.werte.is_empty() && rosa.hinweise.is_empty(), "{rosa:?}");
}

#[test]
fn ein_entwurf_reist_als_regeldatei_in_eine_andere_welt() {
    let (_t, hier) = platz();
    let r = richte_ein(&hier);
    let mut e = geaendert(&r, "v1", |e| e.name = "Knollenvolk".into());
    (e.entfernt, e.notiz) = (vec!["e1".into()], "Probe".into());
    let datei = hier.als_datei(&e).unwrap();
    assert_eq!(hier.lies().unwrap(), r, "Speichern ändert nichts");
    let (_t2, dort) = platz();
    richte_ein(&dort);
    let an = dort.aus_datei(datei.as_bytes()).unwrap();
    assert_eq!((&an.eintraege, &an.entfernt), (&e.eintraege, &e.entfernt));
    assert_eq!(an.notiz, "Aus einer Datei: Probe");
}

fn gewaehlt_auf(level: u32, bis: u32, wahl_id: &str) -> Vec<Aufstieg> {
    let mut alle = stufen(bis, &[]);
    alle.iter_mut().filter(|a| a.level == level && level > 0).for_each(|a| a.dazu = vec![wahl_id.into()]);
    alle
}

/// 0.6.19: Ein Skill, der je Level nach der Wahl etwas bringt.
#[test]
fn ein_skill_zaehlt_erst_ab_seiner_wahl() {
    let mut r = garten();
    let skill = r#"{ "id": "sk", "liste": "skill", "name": "Tiefwurzler", "wirkungen": [{ "ziel": "saft", "art": "plus", "wert": 2, "je": "level_seit" }] }"#;
    r.eintraege.push(serde_json::from_str(skill).unwrap());
    let bringt = |b: &Bogen| {
        let mut ohne = b.clone();
        ohne.wahl.retain(|w| w.art != "skill");
        zahl(&r, b, "saft") - zahl(&r, &ohne, "saft")
    };
    let figur = |auf: u32, bis: u32| Bogen { wahl: vec![wahl("volk", "v1"), wahl("skill", "sk")], aufstiege: gewaehlt_auf(auf, bis, "skill-sk"), ..Bogen::neu("Wurz") };
    assert_eq!([bringt(&figur(4, 4)), bringt(&figur(4, 5)), bringt(&figur(4, 7))], [0, 2, 6]);
    assert_eq!([bringt(&figur(0, 0)), bringt(&figur(0, 1)), bringt(&figur(0, 7))], [0, 2, 14], "bei der Erstellung gewählt zählt er ab Level 1");
    // Von Hand auf Level 5 gegeben: ab dem nächsten.
    let mut hand = figur(0, 7);
    (hand.wahl[1].von_hand, hand.wahl[1].seit_level) = (true, 5);
    assert_eq!(bringt(&hand), 4);
    // Eine Zahl aus einem alten Bogen bleibt, wie sie ist.
    let mut alt = figur(4, 7);
    alt.uebernommen = vec![Uebernommen { id: "u".into(), ziel: "saft".into(), zahl: Some(br("77")), ..Default::default() }];
    assert_eq!(bringt(&alt), 0);
    // Steht schon etwas von Hand da, sagt es die Prüfung.
    let hinweise = |b: &Bogen| crate::bogenpruefung::befunde(&r, b).into_iter().filter(|x| x.text.contains("rechnet die App jetzt selbst")).count();
    let mut doppelt = figur(4, 7);
    assert_eq!(hinweise(&doppelt), 0);
    doppelt.abweichungen = vec![crate::bogen::Abweichung { id: "a".into(), ziel: "saft".into(), art: "plus".into(), wert: br("6"), grund: "Tiefwurzler".into(), ..Default::default() }];
    assert_eq!(hinweise(&doppelt), 1);
    doppelt.abweichungen[0].ruht = true;
    assert_eq!(hinweise(&doppelt), 0);
}

/// 0.6.19: Ein Volk mit eigenem Höchstwert, nach oben wie nach unten.
#[test]
fn ein_volk_hebt_oder_senkt_den_hoechstwert() {
    let mut r = garten();
    let mehr = r#"[
      { "id": "grundwert_kauf_hoechstens", "liste": "zahl", "name": "Kauf", "formel": [{ "faktor": 8 }] },
      { "id": "riesen", "liste": "volk", "name": "Riesenvolk", "wirkungen": [{ "ziel": "deckel:g2", "art": "setzt", "wert": 14 }] },
      { "id": "zwerge", "liste": "volk", "name": "Kleinvolk", "wirkungen": [{ "ziel": "deckel:g2", "art": "setzt", "wert": 6 }] },
      { "id": "flink", "liste": "eigenschaft", "name": "Flink", "wirkungen": [{ "ziel": "g2", "art": "plus", "wert": 3 }] },
      { "id": "kraft", "liste": "stufe", "name": "Kraft", "wirkungen": [{ "ab_level": 1, "ziel": "wahl:grundwert", "art": "plus", "wert": 9 }] } ]"#;
    r.eintraege.extend(serde_json::from_str::<Vec<Eintrag>>(mehr).unwrap());
    let figur = |volk: &str, punkte: i64, eigenschaft: bool, plus: usize| {
        let mut b = Bogen::neu("Test");
        b.wahl = vec![wahl("volk", volk)];
        if eigenschaft {
            b.wahl.push(wahl("eigenschaft", "flink"));
        }
        b.grundwerte = vec![Punkte { id: "g2".into(), punkte, ..Default::default() }];
        b.aufstiege = stufen(1, &vec![(1, "grundwert:g2"); plus]);
        b
    };
    // Über Level: Nur das Volk mit aufgehobener Grenze kommt über 9.
    assert_eq!(["riesen", "v1", "v2"].map(|v| zahl(&r, &figur(v, 3, false, 9), "g2")), [14, 9, 9]);
    // Bei der Erstellung bleibt die übliche Grenze, eine niedrigere eigene gilt auch da.
    assert_eq!(["riesen", "v1", "zwerge"].map(|v| zahl(&r, &figur(v, 3, true, 0), "g2")), [8, 8, 6]);
    let e = rechne(&r, &figur("zwerge", 1, false, 0));
    assert_eq!((e.preise["g2"].wert, e.preise["g2"].naechster), (6, None), "mehr lässt sich nicht kaufen");
    let zu_hoch = crate::bogenpruefung::befunde(&r, &figur("zwerge", 3, false, 0));
    assert!(zu_hoch.iter().any(|x| x.stelle == "grundwert:g2" && x.text.contains("höchstens 6")), "{zu_hoch:?}");
}

/// 0.6.22: Ein Volk hebt den Höchstwert nur für den Grundwert, der auf einem
/// bestimmten Level gewählt wird.
#[test]
fn ein_gewaehlter_grundwert_darf_hoeher() {
    let mut r = garten();
    let mehr = r#"[
      { "id": "dachse", "liste": "volk", "name": "Dachsvolk", "wirkungen": [{ "ziel": "wahl:grundwert", "art": "plus", "wert": 1, "ab_level": 3 }, { "ziel": "deckel:wahl:grundwert", "art": "setzt", "wert": 10, "ab_level": 3 }] } ]"#;
    r.eintraege.extend(serde_json::from_str::<Vec<Eintrag>>(mehr).unwrap());
    let volk = r.eintrag("dachse").unwrap();
    volk.wirkungen.iter().for_each(|w| crate::rechner::pruefe_wirkung(&r, w).unwrap());
    let figur = |volk: &str, level: u32, wahlen: &[(u32, &str)]| {
        let mut b = Bogen::neu("Test");
        b.wahl = vec![wahl("volk", volk)];
        b.aufstiege = stufen(level, wahlen);
        b
    };
    let viele: Vec<(u32, &str)> = [vec![(1, "grundwert:g2"), (1, "grundwert:g3")].repeat(6), vec![(2, "grundwert:g3"), (3, "grundwert:g2")]].concat();
    let werte = |volk: &str, level: u32| { let b = figur(volk, level, &viele); (zahl(&r, &b, "g2"), zahl(&r, &b, "g3")) };
    assert_eq!(werte("dachse", 3), (10, 9), "nur der auf Level 3 gewählte");
    assert_eq!(werte("dachse", 2), (9, 9), "davor gilt der übliche");
    assert_eq!(werte("riesen", 3), (9, 9), "ohne das Volk auch");
}

#[test]
fn ein_taeglicher_wurf_hebt_werte_und_proben_aber_keinen_vorrat() {
    let mut r = garten();
    let neu = |t: &str| serde_json::from_str::<Eintrag>(t).unwrap();
    r.eintraege.push(neu(r#"{ "id": "x1", "liste": "skill", "name": "Wechselhaft", "wirkungen": [{ "ziel": "taeglich:grundwert", "art": "plus", "wert": 3, "je": "w3" }] }"#));
    r.eintraege.push(neu(r#"{ "id": "x2", "liste": "skill", "name": "Saftig", "wirkungen": [{ "ziel": "saft", "art": "plus", "wert": 1, "je": "g1" }] }"#));
    for w in r.eintraege.iter().filter(|e| e.liste == "skill").flat_map(|e| &e.wirkungen) {
        crate::rechner::pruefe_wirkung(&r, w).unwrap();
    }
    let falsch: Wirkung = serde_json::from_str(r#"{ "ziel": "taeglich:grundwert", "art": "plus", "wert": 3, "je": "w6" }"#).unwrap();
    assert!(crate::rechner::pruefe_wirkung(&r, &falsch).is_err(), "der Würfel hat je Grundwert eine Seite");

    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("volk", "v1"), wahl("skill", "x2")];
    b.aufstiege = stufen(4, &[(1, "zuwachs:saft"), (4, "zuwachs:saft")]);
    let wurf = |ziel: &str| serde_json::from_value(serde_json::json!([{ "id": "taeglich", "ziel": ziel, "art": "plus", "wert": 3, "zeitweilig": true, "obendrauf": true, "am": 5 }])).unwrap();
    b.abweichungen = wurf("g1");
    assert_eq!((rechne(&r, &b).taeglich, zahl(&r, &b, "g1")), (None, 8), "ohne den Skill gilt auch ein alter Wurf nicht");
    b.wahl.push(wahl("skill", "x1"));
    b.abweichungen.clear();
    let ohne = rechne(&r, &b);
    let t = ohne.taeglich.clone().unwrap();
    assert_eq!((t.von.as_str(), t.name.as_str(), t.wert, t.ziele), ("x1", "Wechselhaft", 3, vec!["g1".to_string(), "g2".into(), "g3".into()]));
    for g in ["g1", "g2", "g3"] {
        b.abweichungen = wurf(g);
        let mit = rechne(&r, &b);
        assert_eq!(mit.wert(g).unwrap().zahl, ohne.wert(g).unwrap().zahl + 3, "{g}, auch über den Deckel");
        assert_eq!(mit.wert("saft").unwrap(), ohne.wert("saft").unwrap(), "{g}: der Vorrat bleibt");
    }
    b.abweichungen = wurf("g1");
    let mit = rechne(&r, &b);
    assert!(mit.wert("hieb").unwrap().zahl > ohne.wert("hieb").unwrap().zahl);
    assert_ne!(mit.proben[0].werte, ohne.proben[0].werte);
    // Auch auf die Zahlen aus einem alten Bogen.
    b.uebernommen = serde_json::from_str(r#"[{ "id": "u", "ziel": "g1", "zahl": 7 }, { "id": "v", "ziel": "saft", "zahl": 40 }]"#).unwrap();
    assert_eq!((zahl(&r, &b, "g1"), zahl(&r, &b, "saft")), (10, 40));
}
