//! Der Prüfknopf an erfundenen Figuren nach den erfundenen Gartenregeln.

use super::*;
use crate::bogen::{Abweichung, Aufstieg, Punkte, Schreiber, Wahl, Wurf, vermerke};
use crate::regelwerk::tests::garten;

/// Die Gartenregeln und dazu, was es auszusuchen gibt.
fn regeln() -> Regelwerk {
    let mut r = garten();
    let mehr = serde_json::json!([
        { "id": "grundwert_kauf_hoechstens", "liste": "zahl", "name": "Höchster Kauf", "formel": [{ "faktor": 8 }] },
        { "id": "anzahl_skill", "liste": "zahl", "name": "Skills", "formel": [{ "faktor": 1 }] },
        { "id": "hoechstens_eigenschaft_sonnig", "liste": "zahl", "name": "Höchstens Eigenschaften: Sonnig", "formel": [{ "faktor": 2 }] },
        { "id": "unterschied_eigenschaft_sonnig_schattig", "liste": "zahl", "name": "Sonnige und schattige", "formel": [{ "faktor": 0 }] },
        { "id": "wuerfel_bonus", "liste": "zahl", "name": "Würfel", "tabelle": [{ "ab": 2, "wert": 4 }] },
        { "id": "drinnen", "liste": "probengruppe", "name": "Drinnen" },
        { "id": "p2", "liste": "probe", "gruppe": "drinnen", "name": "Tee kochen", "bezug": ["g3", "g3", "g1"] },
        { "id": "p3", "liste": "probe", "gruppe": "draussen", "name": "Harken", "bezug": ["g2", "g2", "g1"] },
        { "id": "sk1", "liste": "skill", "name": "Frühaufsteher" },
        { "id": "sk2", "liste": "skill", "name": "Vielfraß" },
        { "id": "e-hell", "liste": "eigenschaft", "gruppe": "Sonnig", "name": "Heiter", "schliesst_aus": ["e-dunkel"], "wirkungen": [{ "ziel": "punkte:drinnen", "art": "plus", "wert": 2 }] },
        { "id": "e-dunkel", "liste": "eigenschaft", "gruppe": "Schattig", "name": "Mürrisch" },
        { "id": "e-kuehl", "liste": "eigenschaft", "gruppe": "Schattig", "name": "Kühl" },
        { "id": "r1", "liste": "ruestung", "name": "Kürbispanzer", "braucht": ["g1>=9", "merkmal:Nachtsicht"] },
        { "id": "w2", "liste": "waffe", "name": "Spaten", "schliesst_aus": ["liste:schild"], "formel": [{ "von": "g2", "faktor": 1 }] },
        { "id": "sk3", "liste": "skill", "name": "Plaudertasche", "wirkungen": [{ "ziel": "wahl:vorteil", "art": "plus", "wert": 1, "nur": ["drinnen"] }] },
        { "id": "v3", "liste": "volk", "name": "Altvolk", "nicht_waehlbar": true }
    ]);
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(mehr).unwrap());
    let klasse = r.eintraege.iter_mut().find(|e| e.id == "k1").unwrap();
    klasse.wirkungen = serde_json::from_str(r#"[{ "ziel": "punkte:draussen", "art": "setzt", "wert": 6 }, { "ziel": "punkte:drinnen", "art": "setzt", "wert": 3 }]"#).unwrap();
    r
}

fn wahl(art: &str, id: &str) -> Wahl {
    Wahl { id: format!("{art}-{id}"), art: art.into(), vorlage: id.into(), ..Default::default() }
}

fn punkte(l: &[(&str, i64)]) -> Vec<Punkte> {
    l.iter().map(|(id, n)| Punkte { id: (*id).into(), punkte: *n, ..Default::default() }).collect()
}

/// Eine Figur, an der alles stimmt: Geduld 6, Schwung 6 von 5, Witz 5.
fn rosa() -> Bogen {
    let mut b = Bogen::neu("Rosa");
    b.wahl = vec![wahl("volk", "v1"), wahl("unterklasse", "u1"), wahl("herkunft", "h1"), wahl("skill", "sk1")];
    // 6 auf 7: 1. 6 auf 8: 1 + 4. 5 auf 6: 1. Zusammen 7.
    b.grundwerte = punkte(&[("g1", 1), ("g2", 2), ("g3", 1)]);
    // Draußen 6: 4 Punkte kosten 5, dazu 1. Drinnen 3.
    b.proben = punkte(&[("p1", 4), ("p3", 1), ("p2", 3)]);
    b.aufstiege = vec![Aufstieg { id: "stufe-0".into(), wuerfe: vec![Wurf { wofuer: "start:saft".into(), ergebnis: 2, ..Default::default() }], ..Default::default() }];
    b
}

/// 0.6.4: Was die Spielleitung von Hand gibt, wirkt, zählt aber nirgends mit
/// und ist kein Fehler.
#[test]
fn von_hand_gegebenes_ist_eine_abweichung_und_kein_fehler() {
    let mut b = rosa();
    let hand = |art: &str, id: &str| Wahl { von_hand: true, text: "Geschenk".into(), ..wahl(art, id) };
    b.wahl.extend([hand("skill", "sk2"), hand("eigenschaft", "e-hell"), hand("eigenschaft", "e-dunkel")]);
    let da = kurz(&b);
    assert!(da.iter().all(|(g, s)| *g != Gruppe::Grenze && (*g != Gruppe::Fehler || s.starts_with("budget:"))), "{da:?}");
    assert_eq!(da.iter().filter(|(g, _)| *g == Gruppe::Abweichung).count(), 3, "{da:?}");
    assert!(pruefe(&regeln(), &b).befunde.iter().any(|x| x.text == "„Vielfraß“ von der Spielleitung gegeben: Geschenk."));
    // Dasselbe ohne diese Kennzeichnung fällt auf.
    b.wahl.iter_mut().for_each(|w| w.von_hand = false);
    assert!(kurz(&b).iter().any(|(g, s)| *g == Gruppe::Fehler && s.starts_with("wahl:")));
}

/// Eine Kampfkunst für ein Volk, das es nicht gibt, kann niemand wählen.
#[test]
fn eine_kampfkunst_ohne_gueltiges_volk_faellt_auf() {
    let mut r = regeln();
    r.eintraege.push(serde_json::from_value(serde_json::json!({ "id": "kk-fremd", "liste": "kampfkunst", "name": "Kürbiswurf", "felder": { "Volk": "Kürbisse" } })).unwrap());
    let mut b = rosa();
    b.wahl.push(wahl("kampfkunst", "kk-fremd"));
    assert!(pruefe(&r, &b).befunde.iter().any(|x| x.gruppe == Gruppe::Grenze && x.text == "„Kürbiswurf“ ist nicht wählbar."));
}

fn vermutlich(x: &Befund) -> &str {
    x.vermutungen.first().map_or("", |v| v.stelle.as_str())
}

fn kurz(b: &Bogen) -> Vec<(Gruppe, String)> {
    pruefe(&regeln(), b).befunde.into_iter().map(|x| (x.gruppe, x.stelle)).collect()
}

#[test]
fn an_einem_richtigen_bogen_gibt_es_nichts_auszusetzen() {
    assert_eq!(pruefe(&regeln(), &rosa()).befunde, []);
    assert!(pruefe(&Regelwerk::leer("grund"), &rosa()).befunde.is_empty(), "ohne Regeln gibt es nichts zu prüfen");
}

#[test]
fn ein_leerer_bogen_hat_nur_offenes() {
    let alles = pruefe(&regeln(), &Bogen::neu(""));
    assert!(!alles.befunde.is_empty() && alles.befunde.iter().all(|x| x.gruppe == Gruppe::Offen), "{alles:?}");
}

#[test]
fn zu_viele_punkte_nennen_die_vermutete_probe() {
    let mut b = rosa();
    // Zuletzt geändert: Harken, von 1 auf 3.
    let alt = b.clone();
    vermerke(None, &mut b, Schreiber { wer: "a", geraet: "g" }, 1_000);
    b.proben[1].punkte = 3;
    let vorher = Bogen { buch: b.buch.clone(), ..alt };
    vermerke(Some(&vorher), &mut b, Schreiber { wer: "a", geraet: "g" }, 9_000);
    let x = pruefe(&regeln(), &b).befunde;
    assert_eq!(x.len(), 1);
    assert_eq!((x[0].text.as_str(), vermutlich(&x[0])), ("2 Punkte zu viel ausgegeben bei „Draußen“: 8 statt 6.", "probe:p3"));
    assert_eq!(x[0].vermutungen[0].text, "Bei „Harken“ stehen 3 Punkte, mit 1 ginge es auf.");
}

#[test]
fn was_mehrere_fehler_zugleich_erklaert_kommt_zuerst() {
    // Heiter ist zu viel: ohne Gegenstück, und seine zwei Punkte fehlen dann auch.
    let mut b = rosa();
    b.wahl.push(wahl("eigenschaft", "e-hell"));
    let x = pruefe(&regeln(), &b).befunde;
    assert_eq!(x.iter().map(|x| (x.gruppe, x.stelle.as_str())).collect::<Vec<_>>(), [(Gruppe::Fehler, "wahl:eigenschaft"), (Gruppe::Offen, "budget:drinnen")]);
    assert_eq!(vermutlich(&x[0]), "wahl:eigenschaft:e-hell");
    b.wahl.push(wahl("eigenschaft", "e-dunkel"));
    b.proben[2].punkte = 4;
    assert_eq!(kurz(&b), [(Gruppe::Fehler, "wahl:eigenschaft:e-dunkel".into())], "Heiter und Mürrisch schließen sich aus");
    b.wahl.pop();
    b.wahl.push(wahl("eigenschaft", "e-kuehl"));
    assert_eq!(kurz(&b), []);
}

#[test]
fn ein_befund_verdaechtigt_was_er_selbst_nennt() {
    let r = regeln();
    let mut b = rosa();
    b.wahl.extend([wahl("eigenschaft", "e-hell"), wahl("eigenschaft", "e-kuehl")]);
    let alle = versuche(&Pruefer::neu(&r, &b));
    let fremd = || vec![Vermutung { stelle: "wahl:eigenschaft:e-kuehl".into(), text: String::new(), sicher: false }];
    let mut art = Befund { gruppe: Gruppe::Fehler, text: "Zu viele: „Heiter“.".into(), stelle: "wahl:eigenschaft".into(), vermutungen: fremd(), folge_von: String::new() };
    nenne_genanntes(&r, &mut art, &alle);
    assert_eq!(art.vermutungen.iter().map(|v| v.stelle.as_str()).collect::<Vec<_>>(), ["wahl:eigenschaft:e-hell"], "die andere Sorte führt in die Irre");
    let mut eine = Befund { stelle: "wahl:eigenschaft:e-hell".into(), vermutungen: fremd(), ..art };
    nenne_genanntes(&r, &mut eine, &alle);
    assert_eq!(eine.vermutungen.len(), 2, "die bessere Erklärung bleibt vorn, die genannte Wahl kommt dazu");
    assert_eq!(eine.vermutungen[1].stelle, "wahl:eigenschaft:e-hell");
}

#[test]
fn unerreichbares_steht_fuer_sich() {
    let mut b = rosa();
    b.proben = punkte(&[("p1", 7), ("p2", 3)]);
    b.aufstiege[0].wuerfe[0].ergebnis = 9;
    let g = kurz(&b);
    assert!(g.contains(&(Gruppe::Grenze, "probe:p1".into())) && g.contains(&(Gruppe::Grenze, "wurf:start:saft".into())), "{g:?}");
    let mut b = rosa();
    b.wahl[0] = wahl("volk", "v3");
    b.wahl.push(wahl("nebenunterklasse", "u2"));
    let g = kurz(&b);
    assert!(g.contains(&(Gruppe::Grenze, "wahl:volk:v3".into())) && g.contains(&(Gruppe::Grenze, "wahl:nebenunterklasse".into())), "{g:?}");
}

#[test]
fn level_wahlen_und_wuerfe() {
    let mut b = rosa();
    let stufe = |l: u32, g: &[&str]| Aufstieg { id: format!("stufe-{l}"), level: l, gewaehlt: g.iter().map(|x| (*x).to_string()).collect(), ..Default::default() };
    b.aufstiege.extend([stufe(1, &["zuwachs:saft", "punkte:draussen"]), stufe(2, &["zuwachs:saft", "punkte:draussen", "bonus:saft"]), stufe(3, &["zuwachs:saft", "punkte:draussen", "vorteil:p1"])]);
    b.aufstiege[2].wuerfe = vec![Wurf { wofuer: "bonus:saft".into(), ergebnis: 3, ..Default::default() }];
    // Dreimal zwei Punkte mehr: Harken von 1 auf 5 kostet 6 mehr.
    b.proben[1].punkte = 5;
    assert_eq!(kurz(&b), []);
    let mut c = b.clone();
    c.aufstiege[3].level = 4;
    c.aufstiege[3].id = "stufe-4".into();
    assert!(kurz(&c).contains(&(Gruppe::Fehler, "level:3".into())));
    let mut c = b.clone();
    c.aufstiege[1].gewaehlt.push("vorteil:p3".into());
    let x = pruefe(&regeln(), &c).befunde;
    assert_eq!(x[0].stelle, "wahl:vorteil");
    assert_eq!(vermutlich(&x[0]), "level:1", "der Vorteil steht zu früh da: {x:?}");
    let mut c = b.clone();
    c.aufstiege[2].wuerfe[0].ergebnis = 5;
    assert_eq!(kurz(&c), [(Gruppe::Grenze, "wurf:bonus:saft:2".into())]);
    let mut c = b;
    c.aufstiege[1].gewaehlt[1] = "punkte:drinnen".into();
    let x = pruefe(&regeln(), &c).befunde;
    assert_eq!((x[0].stelle.as_str(), vermutlich(&x[0])), ("budget:draussen", "level:1"), "{x:?}");
}

#[test]
fn bedingungen_aus_den_regeln() {
    let ding = |art: &str, id: &str| crate::bogen::Gegenstand { id: id.into(), art: art.into(), vorlage: id.into(), angelegt: true, ..Default::default() };
    let mut b = rosa();
    b.gegenstaende = vec![ding("ruestung", "r1")];
    assert_eq!(kurz(&b), [], "das Wurzelvolk sieht nachts");
    let mut r = regeln();
    r.eintraege.iter_mut().find(|e| e.id == "v1").unwrap().wirkungen.retain(|w| w.art != "hat");
    let x = pruefe(&r, &b).befunde;
    assert_eq!((x[0].gruppe, x[0].text.as_str()), (Gruppe::Grenze, "„Kürbispanzer“ braucht mindestens 9 Geduld oder „Nachtsicht“."));
    b.gegenstaende = vec![ding("waffe", "w2"), ding("schild", "s1")];
    assert_eq!(kurz(&b), [(Gruppe::Fehler, "gegenstand:s1".into())]);
    b.gegenstaende[1].angelegt = false;
    assert_eq!(kurz(&b), []);
    let mut b = rosa();
    b.wahl[3] = wahl("skill", "sk3");
    b.aufstiege[0].gewaehlt = vec!["vorteil:p2".into()];
    assert_eq!(kurz(&b), []);
    b.aufstiege[0].gewaehlt = vec!["vorteil:p3".into()];
    assert_eq!(kurz(&b), [(Gruppe::Fehler, "level:0".into())]);
}

#[test]
fn eine_abweichung_mit_grund_ist_kein_fehler() {
    let mut b = rosa();
    let a = |grund: &str, ziel: &str| Abweichung { id: "a".into(), ziel: ziel.into(), art: "plus".into(), wert: Bruch::ganz(2), grund: grund.into(), ..Default::default() };
    b.abweichungen = vec![a("Segen der Gießkanne", "hieb")];
    let x = pruefe(&regeln(), &b).befunde;
    assert_eq!((x.len(), x[0].gruppe, x[0].text.as_str()), (1, Gruppe::Abweichung, "„Hieb“ +2: Segen der Gießkanne."));
    b.abweichungen = vec![a(" ", "hieb")];
    assert_eq!(kurz(&b), [(Gruppe::Fehler, "wert:hieb".into())]);
    // Auch was ein Begleiter gibt, erfährt die Spielleitung, mit seinem Namen als Grund.
    b.abweichungen = vec![];
    b.begleiter = vec![crate::bogen::Begleiter { id: "m".into(), name: "Moppel".into(), wirkung: vec![a("", "hieb")], ..Default::default() }];
    assert!(pruefe(&regeln(), &b).befunde.iter().any(|x| x.gruppe == Gruppe::Abweichung && x.text.contains("Moppel")));
    b.begleiter.clear();
    b.abweichungen = vec![a("Weil", "gibtsnicht")];
    assert_eq!(kurz(&b), [(Gruppe::Fehler, "wert:gibtsnicht".into())]);
}

#[test]
fn uebernommene_zahlen_verraten_den_falschen_grundwert() {
    let mut b = rosa();
    let r = regeln();
    let richtig = rechne(&r, &b);
    let nimm = |id: &str| Uebernommen { id: id.into(), ziel: id.into(), zahl: Some(Bruch::neu(richtig.wert(id).unwrap().zahl, 1).unwrap()), ..Default::default() };
    b.uebernommen = vec![nimm("g2"), nimm("g1"), nimm("g3"), nimm("spuersinn")];
    assert_eq!(kurz(&b), []);
    b.grundwerte[2].punkte = 0;
    let x = pruefe(&r, &b).befunde;
    let falsch: Vec<_> = x.iter().filter(|x| schlimm(x)).map(|x| (x.stelle.as_str(), vermutlich(x))).collect();
    assert_eq!(falsch, [("wert:g3", "grundwert:g3"), ("wert:spuersinn", "grundwert:g3")]);
}

/// 0.6.12: Ein aus einer alten Datei eingelesener Bogen gilt bis zu seinem
/// Level als gegeben. Statt vieler Folgefehler steht dort ein Hinweis, die
/// Werte bleiben, und was danach dazukommt, wird weiter geprüft.
#[test]
fn ein_eingelesener_bogen_ist_ein_fester_startstand() {
    let r = regeln();
    let mut b = Bogen::neu("Alt");
    b.wahl = vec![wahl("volk", "v1"), wahl("unterklasse", "u1"), wahl("herkunft", "h1"), wahl("skill", "sk1"), wahl("skill", "sk2")];
    let zahl = |id: &str, n: i64| Uebernommen { id: id.into(), ziel: id.into(), zahl: Some(Bruch::neu(n, 1).unwrap()), ..Default::default() };
    b.uebernommen = vec![zahl("g1", 14), zahl("g2", 15), zahl("p1", 9), zahl("saft", 77)];
    b.aufstiege = vec![Aufstieg { id: "stufe-3".into(), level: 3, notiz: "Aus alt.xlsx".into(), ..Default::default() }];
    assert_eq!(crate::altbogen::startstand(&b), Some(3));
    let vorher = rechne(&r, &b);
    let x = pruefe(&r, &b).befunde;
    assert_eq!(x.iter().filter(|x| schlimm(x)).map(|x| x.text.as_str()).collect::<Vec<_>>(), Vec::<&str>::new(), "kein Fehler aus den Leveln davor");
    assert_eq!(x.iter().filter(|x| x.gruppe == Gruppe::Offen).count(), 0, "nichts Offenes aus der Zeit davor");
    let hinweis: Vec<_> = x.iter().filter(|x| x.stelle == "start").collect();
    assert_eq!(hinweis.len(), 1);
    assert!(hinweis[0].text.contains("bis Level 3") && hinweis[0].gruppe == Gruppe::Abweichung, "{}", hinweis[0].text);
    assert_eq!(rechne(&r, &b), vorher, "die Prüfung ändert keinen Wert");

    // Ein Aufstieg danach wird wie jeder andere geprüft: Hier fehlt noch alles.
    b.aufstiege.push(Aufstieg { id: "stufe-4".into(), level: 4, ..Default::default() });
    let x = pruefe(&r, &b).befunde;
    assert!(x.iter().any(|x| x.stelle == "level:4" && x.gruppe == Gruppe::Offen), "{x:?}");
    assert!(!x.iter().any(|x| x.stelle.starts_with("level:") && x.stelle != "level:4"), "nur das neue Level: {x:?}");
    // Zwei Zuwächse auf dem neuen Level sind ein Fehler.
    b.aufstiege[1].gewaehlt = vec!["zuwachs:saft".into(), "zuwachs:saft".into()];
    assert!(pruefe(&r, &b).befunde.iter().any(|x| x.stelle == "level:4" && x.gruppe == Gruppe::Fehler));

    // Sind alle Level davor nachgetragen und das eingelesene ausgefüllt, wird wieder alles verglichen.
    let mut ganz = b.clone();
    ganz.aufstiege.truncate(1);
    ganz.aufstiege[0].gewaehlt = vec!["zuwachs:saft".into()];
    for l in 1..3 {
        ganz.aufstiege.push(Aufstieg { id: format!("stufe-{l}"), level: l, gewaehlt: vec!["zuwachs:saft".into()], ..Default::default() });
    }
    assert_eq!(crate::altbogen::startstand(&ganz), None);
    assert!(pruefe(&r, &ganz).befunde.iter().any(|x| x.stelle.starts_with("wert:")), "der Vergleich mit der Rechnung ist wieder da");
}

/// Prüft die eigenen Bögen außerhalb des Repositorys, siehe
/// `eigene_boegen_nachrechnen`. In `verfaelscht/*.json` stehen Bögen mit
/// `bogen`, `original` und der gesuchten `stelle`.
#[test]
#[ignore = "braucht eigene Regeln"]
fn eigene_boegen_pruefen() {
    let ordner = std::path::PathBuf::from(std::env::var("KAISERREICH_REGELPROBE").unwrap());
    let r: Regelwerk = serde_json::from_slice(&std::fs::read(ordner.join("regeln.json")).unwrap()).unwrap();
    for teil in ["probe", "verfaelscht", "verfaelscht2"] {
        let mut dateien: Vec<_> = std::fs::read_dir(ordner.join(teil)).into_iter().flatten().flatten().map(|d| d.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        dateien.sort();
        for d in dateien {
            let w: serde_json::Value = serde_json::from_slice(&std::fs::read(&d).unwrap()).unwrap();
            let mut b: Bogen = serde_json::from_value(w["bogen"].clone()).unwrap();
            println!("== {teil}/{}", d.file_name().unwrap().to_string_lossy());
            // Als wäre der Fehler in der App entstanden: erst das Original, später die Änderung.
            if let Some(n) = w["original"].as_str() {
                let o: serde_json::Value = serde_json::from_slice(&std::fs::read(ordner.join("probe").join(format!("{n}.json"))).unwrap()).unwrap();
                let mut o: Bogen = serde_json::from_value(o["bogen"].clone()).unwrap();
                ausgeben("ohne Verlauf", &pruefe(&r, &b));
                vermerke(None, &mut o, Schreiber { wer: "a", geraet: "g" }, 1_000);
                vermerke(Some(&o), &mut b, Schreiber { wer: "a", geraet: "g" }, 9_000);
            }
            ausgeben("", &pruefe(&r, &b));
        }
    }
}

fn ausgeben(was: &str, x: &Bericht) {
    for b in &x.befunde {
        let v: Vec<String> = b.vermutungen.iter().map(|v| format!("[{}{}] {}", if v.sicher { "SICHER " } else { "" }, v.stelle, v.text)).collect();
        println!("  {was} {:?} {}: {} => {}{}", b.gruppe, b.stelle, b.text, if b.folge_von.is_empty() { String::new() } else { format!("(Folge von {}) ", b.folge_von) }, v.join(" | "));
    }
}

/// 0.6.19: Eine Nebenklasse aus der eigenen Klasse ist erlaubt und bringt keinen Kombinationsbonus.
#[test]
fn eine_nebenklasse_aus_der_eigenen_klasse_ist_kein_fehler() {
    let r = regeln();
    let mut b = rosa();
    b.wahl.push(wahl("nebenunterklasse", "u3"));
    let da = |b: &Bogen| befunde(&r, b).into_iter().filter(|x| x.stelle == "wahl:nebenunterklasse" && x.gruppe == Gruppe::Fehler).count();
    assert_eq!(da(&b), 0);
    b.aufstiege.push(Aufstieg { id: "stufe-14".into(), level: 14, ..Default::default() });
    assert!(rechne(&r, &b).werte.iter().flat_map(|w| &w.teile).all(|t| !t.quelle.starts_with("Rankender")));
    // Dieselbe Unterklasse zweimal bleibt einer.
    b.wahl.pop();
    b.wahl.push(wahl("nebenunterklasse", "u1"));
    assert_eq!(da(&b), 1);
}

/// 0.6.19: Eine Wahl nur aus einer Gruppe hebt deren Grenze an, erst ab ihrem Level.
#[test]
fn eine_zusaetzliche_wahl_aus_einer_gruppe() {
    let mut r = regeln();
    let mehr = serde_json::json!([
        { "id": "hoechstens_skill_garten-skill", "liste": "zahl", "name": "Höchstens Skills: Garten-Skill", "formel": [{ "faktor": 1 }] },
        { "id": "ga", "liste": "skill", "gruppe": "Garten-Skill", "name": "Jäter" },
        { "id": "gb", "liste": "skill", "gruppe": "Garten-Skill", "name": "Gießer" },
        { "id": "v9", "liste": "volk", "name": "Heckenvolk", "wirkungen": [{ "ab_level": 9, "ziel": "wahl:skill", "art": "plus", "wert": 1, "nur": ["Garten-Skill"] }], "schliesst_aus": ["u2"] }
    ]);
    r.eintraege.extend(serde_json::from_value::<Vec<Eintrag>>(mehr).unwrap());
    let zu_viele = |volk: &str, level: u32| {
        let b = Bogen { wahl: vec![wahl("volk", volk), wahl("skill", "ga"), wahl("skill", "gb")], aufstiege: vec![Aufstieg { id: "x".into(), level, ..Default::default() }], ..Bogen::neu("Dorn") };
        befunde(&r, &b).iter().any(|x| x.text.contains("höchstens"))
    };
    assert_eq!([zu_viele("v9", 9), zu_viele("v9", 8), zu_viele("v1", 9)], [false, true, true]);
    let b = Bogen { wahl: vec![wahl("volk", "v9")], aufstiege: vec![Aufstieg { id: "x".into(), level: 9, ..Default::default() }], ..Bogen::neu("Dorn") };
    let a = crate::kampf::angebot(&r, &b, 9);
    assert_eq!(a.wahlen.iter().map(|w| (w.id.as_str(), w.nur.join(","))).collect::<Vec<_>>(), [("skill", "Garten-Skill".to_string())]);
    // Was das Volk ausschließt, fällt auch als Nebenklasse auf.
    let b = Bogen { wahl: vec![wahl("volk", "v9"), wahl("nebenunterklasse", "u2")], ..Bogen::neu("Dorn") };
    assert!(befunde(&r, &b).iter().any(|x| x.text.contains("verträgt sich nicht")));
}
