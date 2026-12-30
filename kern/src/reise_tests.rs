//! Reisen auf der Landkarte (0.6.21). Orte, Wege und Tempo sind erfunden.

use super::*;
use crate::kalender::{Kalenderregeln, Monat};
use crate::karte::Provinz;

fn kalender() -> Kalender {
    let monate = [("Taumond", 31), ("Kornmond", 38), ("Reifmond", 30)].map(|(n, t)| Monat { name: n.into(), tage: t, farbe: None }).to_vec();
    Kalender::neu(None, "Probekalender", Kalenderregeln { monate, ..serde_json::from_str(r#"{"monate":[]}"#).unwrap() })
}

fn karte() -> Karte {
    let ort = |id: &str, name: &str, x: i64, y: i64, provinz: &str| Ort { id: id.into(), kennung: format!("k-{id}"), name: name.into(), provinz: provinz.into(), x, y, ..Default::default() };
    let weg = |id: &str, von: &str, nach: &str, km: i64, art: &str| Weg { id: id.into(), von: von.into(), nach: nach.into(), km, art: art.into(), ..Default::default() };
    Karte {
        id: "karte1".into(),
        breite_km: 1000,
        orte: vec![ort("moor", "Moorhof", 0, 0, ""), ort("furt", "Furt", 3000, 0, ""), ort("bucht", "Bucht", 3000, 8000, ""), ort("kap", "Kap", 9000, 0, ""), ort("insel", "Insel", 9500, 200, "fern")],
        provinzen: vec![Provinz { id: "fern".into(), kaestchen: true, ..Default::default() }],
        // Manche nennen die Kennung, manche die `id`.
        wege: vec![weg("w1", "k-moor", "k-furt", 550, "strasse"), weg("w2", "bucht", "k-furt", 300, "wasserweg"), weg("w3", "bucht", "kap", 500, "see"), weg("w4", "bucht", "kap", 900, "strasse")],
        reisearten: vec![
            Reiseart { id: "reiter".into(), name: "Zu Pferd".into(), strasse: 50, pfad: 38, ..Default::default() },
            Reiseart { id: "kahn".into(), name: "Kahn".into(), wasserweg: 50, ..Default::default() },
            Reiseart { id: "schiff".into(), name: "Schiff".into(), see: 150, ..Default::default() },
            Reiseart { id: "heer".into(), name: "Heer".into(), strasse: 20, ..Default::default() },
            Reiseart { id: "drache".into(), name: "Drache".into(), luft: 240, ..Default::default() },
        ],
        zuschlaege: vec![Zuschlag { id: "z".into(), name: "Einschiffen".into(), tage: 2, ..Default::default() }],
        ..Default::default()
    }
}

fn wunsch(aufbruch: &str, etappen: &[(&str, &str, &str)]) -> Reisewunsch {
    Reisewunsch { aufbruch: aufbruch.into(), etappen: etappen.iter().map(|(von, nach, art)| Etappenwunsch { von: (*von).into(), nach: (*nach).into(), art: (*art).into(), weg: String::new() }).collect(), zuschlaege: vec![], hoehe: 0.5 }
}

/// Wie R2: Land, Fluss und See mit je eigener Reiseart, 11 + 6 + 3⅓ Tage.
#[test]
fn drei_etappen_zaehlen_je_reiseart() {
    let (k, kal) = (karte(), kalender());
    let mut w = wunsch("4. Taumond 1252", &[("moor", "furt", "reiter"), ("furt", "bucht", "kahn"), ("bucht", "kap", "schiff")]);
    let r = reise(&k, &w, Some(&kal));
    assert_eq!((r.tage, r.km, r.geschaetzt, r.fehler.as_str()), (Some(21), 1350, false, ""));
    assert!(r.ankunft.starts_with("25. Taumond 1252"), "{}", r.ankunft);
    assert_eq!(r.etappen.iter().map(|e| e.tage.as_str()).collect::<Vec<_>>(), ["11", "6", "3,4"]);
    w.zuschlaege = vec!["z".into()];
    assert_eq!(reise(&k, &w, Some(&kal)).tage, Some(23));
    // Zwei Etappen mit derselben Reiseart runden erst zusammen: 3⅓ + 3⅓.
    let hin_und_her = wunsch("4. Taumond 1252", &[("bucht", "kap", "schiff"), ("kap", "bucht", "schiff")]);
    assert_eq!(reise(&k, &hin_und_her, Some(&kal)).tage, Some(7));
}

/// Wie R4: über das Ende eines Monats.
#[test]
fn die_ankunft_geht_ueber_das_monatsende() {
    let mut k = karte();
    k.wege[0].km = 120;
    let r = reise(&k, &wunsch("36. Kornmond 1252", &[("moor", "furt", "heer")]), Some(&kalender()));
    assert_eq!(r.tage, Some(6));
    assert!(r.ankunft.starts_with("4. Reifmond 1252"), "{}", r.ankunft);
}

/// Wie R3, R5 und R6: Wer fliegt, misst selbst; wer nicht kann, bekommt keine Dauer.
#[test]
fn luftlinie_und_was_nicht_geht() {
    let (mut k, kal) = (karte(), kalender());
    let r = reise(&k, &wunsch("4. Taumond 1252", &[("moor", "bucht", "drache")]), Some(&kal));
    // 300 km breit, 0,8 × 500 km hoch: genau 500 km.
    assert_eq!((r.km, r.geschaetzt, r.tage), (500, true, Some(3)));
    k.wege.push(Weg { id: "f".into(), von: "moor".into(), nach: "bucht".into(), km: 810, art: "luft".into(), ..Default::default() });
    let r = reise(&k, &wunsch("4. Taumond 1252", &[("moor", "bucht", "drache")]), Some(&kal));
    assert_eq!((r.km, r.geschaetzt, r.tage), (810, false, Some(4)));
    assert!(r.ankunft.starts_with("8. Taumond"));

    for (von, nach, art, wort) in [("moor", "furt", "kahn", "gibt es nur: Straße"), ("moor", "kap", "reiter", "kein Weg eingetragen"), ("kap", "insel", "drache", "Kästchen"), ("moor", "weg", "reiter", "nicht mehr auf der Karte")] {
        let r = reise(&k, &wunsch("4. Taumond 1252", &[(von, nach, art)]), Some(&kal));
        assert_eq!((r.tage, r.ankunft.as_str(), r.etappen[0].tage.as_str(), r.etappen[0].km), (None, "", "", 0));
        assert!(r.etappen[0].fehler.contains(wort), "{}", r.etappen[0].fehler);
    }
    k.breite_km = 0;
    assert!(reise(&k, &wunsch("", &[("moor", "kap", "drache")]), None).etappen[0].fehler.contains("Breite"));
}

/// R7: Ein geändertes Tempo gilt sofort. Gibt es zwei Wege, gilt der
/// schnellere, bis jemand den anderen wählt.
#[test]
fn tempo_und_wahl_des_wegs() {
    let (mut k, kal) = (karte(), kalender());
    k.reisearten[2].strasse = 100;
    let mut w = wunsch("4. Taumond 1252", &[("kap", "bucht", "schiff")]);
    let r = reise(&k, &w, Some(&kal));
    assert_eq!((r.etappen[0].weg.as_str(), r.etappen[0].auswahl.len(), r.tage), ("w3", 2, Some(4)));
    w.etappen[0].weg = "w4".into();
    assert_eq!(reise(&k, &w, Some(&kal)).tage, Some(9));
    k.reisearten[2].strasse = 300;
    assert_eq!(reise(&k, &w, Some(&kal)).tage, Some(3));
}

#[test]
fn direkte_ziele_eines_orts() {
    let z = ziele(&karte(), "bucht");
    assert_eq!(z.iter().map(|z| (z.name.as_str(), z.km, z.wegart.as_str())).collect::<Vec<_>>(), [("Furt", 300, "Wasserweg"), ("Kap", 500, "See"), ("Kap", 900, "Straße")]);
    assert_eq!(z[2].tage, [("Zu Pferd".to_string(), 18), ("Heer".to_string(), 45)]);
    assert!(ziele(&karte(), "insel").is_empty());
}
