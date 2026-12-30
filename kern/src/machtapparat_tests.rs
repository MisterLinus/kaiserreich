use super::*;
use crate::kalender::{Kalenderregeln, Monat};

/// Zwölf erfundene Monate, der erste mit 31 Tagen, der zweite mit 28.
fn kalender() -> Kalender {
    let namen = ["Taumond", "Kornmond", "Reifmond"];
    let tage = [31, 28, 30];
    let monate = namen.iter().zip(tage).map(|(n, t)| Monat { name: (*n).into(), tage: t, farbe: None }).collect();
    Kalender::neu(None, "Probekalender", Kalenderregeln { monate, ..serde_json::from_str(r#"{"monate":[]}"#).unwrap() })
}

fn plan(beginn: &str, dauern: &[i64]) -> Plan {
    Plan {
        id: "p".into(),
        titel: "Der Umzug".into(),
        stand: "laeuft".into(),
        beginn: beginn.into(),
        schritte: dauern.iter().enumerate().map(|(i, d)| Planschritt { id: format!("s{i}"), text: format!("Schritt {i}"), dauer: *d, ..Default::default() }).collect(),
        ..Default::default()
    }
}

fn kampagne(heute: &str, plaene: Vec<Plan>) -> Kampagne {
    let mut k = Kampagne::neu("Probe");
    k.heute = heute.into();
    k.fraktionen = vec![crate::kampagne::Fraktion { id: "f".into(), name: "Die Gilde".into(), plaene, ..Default::default() }];
    k
}

fn gruppe<'a>(l: &'a Lage, g: &str) -> Vec<&'a Faellig> {
    l.faellig.iter().filter(|f| f.gruppe == g).collect()
}

/// Kriterium 1: 4, 6, 4, 6 und 4 Tage ab dem 4. enden am 28. Um drei Tage
/// verschoben enden sie am 31. und kommen gegen den 30. zu spät.
#[test]
fn ein_plan_rechnet_seine_schritte_zusammen() {
    let kal = kalender();
    let mut p = Plan { bis: "30. Taumond 1252".into(), ..plan("4. Taumond 1252", &[4, 6, 4, 6, 4]) };
    let l = lage(&kampagne("4. Taumond 1252", vec![p.clone()]), Some(&kal));
    assert_eq!((l.plaene[0].ende.as_str(), l.plaene[0].zu_spaet), ("28. Taumond 1252 n.d.g.K", 0));
    assert_eq!(l.plaene[0].schritte.iter().map(|s| s.ende.split('.').next().unwrap()).collect::<Vec<_>>(), ["8", "14", "18", "24", "28"]);
    assert!(gruppe(&l, "spaet").is_empty());
    p.beginn = verschoben(&kal, &p.beginn, 3).unwrap();
    let l = lage(&kampagne("4. Taumond 1252", vec![p.clone()]), Some(&kal));
    assert_eq!((l.plaene[0].ende.as_str(), l.plaene[0].zu_spaet), ("31. Taumond 1252 n.d.g.K", 1));
    let spaet = gruppe(&l, "spaet");
    assert_eq!((spaet.len(), spaet[0].tage), (1, 1));
    assert!(spaet[0].zusatz.contains("30. Taumond"));
    // Dasselbe, wenn der letzte Schritt den festen Termin trägt.
    p.bis.clear();
    p.schritte[4].termin = "30. Taumond 1252".into();
    let l = lage(&kampagne("4. Taumond 1252", vec![p]), Some(&kal));
    assert_eq!((l.plaene[0].schritte[4].zu_spaet, l.plaene[0].ende.as_str(), gruppe(&l, "spaet").len()), (1, "31. Taumond 1252 n.d.g.K", 1));
}

/// Kriterium 2: über Monat und Jahr hinweg, vor und zurück, auch über die Zeitenwende.
#[test]
fn es_geht_ueber_monate_und_jahre_und_wieder_zurueck() {
    let kal = kalender();
    let v = |t: &str, n: i64| verschoben(&kal, t, n).unwrap();
    assert_eq!(v("31. Taumond 1252", 1), "1. Kornmond 1252 n.d.g.K");
    assert_eq!(v("30. Reifmond 1252", 1), "1. Taumond 1253 n.d.g.K");
    assert_eq!(v("1. Taumond 1", -1), "30. Reifmond 1 v.d.g.K");
    for (t, n) in [("4. Taumond 1252", 500), ("28. Kornmond 12", 89), ("2. Reifmond 3", -700)] {
        assert_eq!(v(&v(t, n), -n), v(t, 0), "{t} und {n}");
    }
    let p = plan("25. Reifmond 1252", &[4, 6]);
    assert_eq!(lage(&kampagne("", vec![p]), Some(&kal)).plaene[0].ende, "5. Taumond 1253 n.d.g.K");
    assert!(tag(&kal, "Taumond 1252").unwrap_err().contains("fehlt der Tag"));
    assert!(tag(&kal, "29. Kornmond 1252").is_err());
}

#[test]
fn die_faelligliste_ordnet_nach_dem_tag_der_handlung() {
    let kal = kalender();
    let wartend = Plan { id: "w".into(), titel: "Rache".into(), stand: "idee".into(), ausloeser: "Jemand weigert sich".into(), beginn: String::new(), ..plan("", &[3]) };
    let mut k = kampagne("9. Taumond 1252", vec![plan("4. Taumond 1252", &[4, 6, 90]), wartend]);
    k.termine = vec![Termin { id: "t".into(), datum: "14. Taumond 1252".into(), titel: "Große Sitzung".into(), ..Default::default() }, Termin { id: "u".into(), datum: "irgendwann".into(), ..Default::default() }];
    let l = lage(&k, Some(&kal));
    let kurz = |g: &str| gruppe(&l, g).iter().map(|f| (f.titel.clone(), f.tage)).collect::<Vec<_>>();
    assert_eq!(kurz("heute"), [("Schritt 0".to_string(), -1)]);
    assert_eq!(kurz("bald"), [("Große Sitzung".to_string(), 5), ("Schritt 1".to_string(), 5)]);
    assert_eq!(kurz("wartet"), [("Rache".to_string(), 0)]);
    assert!(!l.termine[1].fehler.is_empty());
    // Kriterium 3: Ein anderer Tag ändert sonst nichts, und Abgehaktes verschwindet.
    let mut morgen = k.clone();
    morgen.heute = verschoben(&kal, &k.heute, 1).unwrap();
    assert_eq!(lage(&morgen, Some(&kal)).plaene, l.plaene);
    assert_eq!((&morgen.fraktionen, &morgen.termine), (&k.fraktionen, &k.termine));
    k.fraktionen[0].plaene[0].schritte[0].fertig = true;
    assert!(gruppe(&lage(&k, Some(&kal)), "heute").is_empty());
    // Was ruht oder gescheitert ist, meldet sich nicht.
    for stand in ["ruht", "gescheitert", "erledigt"] {
        k.fraktionen[0].plaene.iter_mut().for_each(|p| p.stand = stand.into());
        assert!(lage(&k, Some(&kal)).faellig.iter().all(|f| f.art == "termin"), "{stand}");
    }
}

#[test]
fn ohne_kalender_oder_mit_unsinn_gibt_es_einen_grund() {
    let k = kampagne("gestern", vec![plan("bald", &[1])]);
    assert!(lage(&k, None).fehler.contains("keinen Kalender"));
    let l = lage(&k, Some(&kalender()));
    assert!(!l.fehler.is_empty() && l.heute.is_empty() && l.plaene[0].fehler.len() == 1);
}
