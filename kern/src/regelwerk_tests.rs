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
