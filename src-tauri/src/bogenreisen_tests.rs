//! Bögen auf Reisen gegen einen echten Dienst auf diesem PC: die App der
//! Spielleitung und zwei Spieler. Alles erfunden.

use super::*;
use crate::archivbefehle::tests::{Spieler, Welt, alles, starte};
use kaiserreich_kern::bogen::{Bogen, Bogenordner, Faehigkeit, Schreiber};

fn wache() -> Wache {
    Wache::neu(Default::default(), Default::default())
}

fn als_spieler(w: &Welt, s: &Spieler) -> Lage<'static> {
    let weg = Weg::Spieler { sitzung: s.sitzung.clone(), konto: s.kennung.clone(), schluessel: s.anmeldung.schluessel.clone() };
    Lage { daten: s.daten.clone(), fern: w.fern(), weg, geraet: format!("g{}", s.kennung), wache: wache(), sieht: Box::new(|_, _| false) }
}

fn als_leitung(w: &Welt) -> Lage<'static> {
    Lage { daten: w.spielleitung.clone(), fern: w.fern(), weg: Weg::Spielleitung { zugang: w.zugang.clone() }, geraet: "gleitung".into(), wache: wache(), sieht: Box::new(|_, _| false) }
}

fn lege_an(l: &Lage, name: &str, besitzer: &str) -> Bogen {
    let b = Bogen { besitzer: besitzer.into(), ..Bogen::neu(name) };
    Bogenordner::neu(&l.daten).unwrap().speichere(None, &b, Schreiber { wer: besitzer, geraet: &l.geraet }).unwrap()
}

fn ruhig(alle: &[&Lage]) {
    for _ in 0..5 {
        let e: Vec<Ergebnisse> = alle.iter().map(|l| gleiche_ab_mit(l).unwrap().unwrap()).collect();
        assert!(e.iter().all(|e| e.probleme.is_empty()), "{e:?}");
        if !e.iter().any(Ergebnisse::etwas) {
            return;
        }
    }
    panic!("kommt nicht zur Ruhe");
}

#[test]
fn boegen_kommen_an_und_liegen_verschlossen_beim_dienst() {
    boegen_reisen(&starte());
}

fn boegen_reisen(w: &Welt) {
    let (bena, caro) = (w.spieler("bena"), w.spieler("caro"));
    let (b, c, sl) = (als_spieler(w, &bena), als_spieler(w, &caro), als_leitung(w));
    let eigener = lege_an(&b, "Flitzefuchs", bena.kennung.als_str());
    ruhig(&[&b, &c, &sl]);
    let ordner = |l: &Lage| Bogenordner::neu(&l.daten).unwrap();
    assert_eq!(ordner(&sl).lies(&eigener.id).unwrap().name, "Flitzefuchs");
    assert!(ordner(&c).alle().is_empty(), "ein anderer Spieler bekommt nichts");
    let da = ordner(&sl).lies(&eigener.id).unwrap();
    let mut neu = da.clone();
    neu.faehigkeiten.push(Faehigkeit { id: "f1".into(), name: "Schattenkunst".into(), verdeckt: true, ..Default::default() });
    neu.faehigkeiten.push(Faehigkeit { id: "f2".into(), name: "Purzelbaum".into(), ..Default::default() });
    ordner(&sl).speichere(Some(&da), &neu, Schreiber { wer: "spielleitung", geraet: "gleitung" }).unwrap();
    ruhig(&[&sl, &b, &c]);
    let bei_bena = ordner(&b).lies(&eigener.id).unwrap();
    assert_eq!(bei_bena.faehigkeiten.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Purzelbaum"]);
    let server = alles(&w.dienstdaten);
    for wort in ["flitzefuchs", "purzelbaum", "schattenkunst"] {
        assert!(!server.contains(wort), "„{wort}“ steht lesbar auf dem Server");
    }
}

/// R1: Mit fremden Kennungen, fremden Wegen oder ohne Sitzung kommt niemand
/// an einen Bogen, der ihm nicht gehört.
#[test]
fn fremde_boegen_gibt_der_dienst_nicht_her() {
    fremde_boegen(&starte());
}

fn fremde_boegen(w: &Welt) {
    let (bena, caro) = (w.spieler("dora"), w.spieler("emil"));
    let (b, c, sl) = (als_spieler(w, &bena), als_spieler(w, &caro), als_leitung(w));
    let id = lege_an(&b, "Flitzefuchs", bena.kennung.als_str()).id;
    ruhig(&[&b, &sl]);
    let caros = format!("Sitzung {}", caro.sitzung);
    let k = &bena.kennung;
    for pfad in [
        format!("/spieler/boegen/{id}"),
        format!("/spieler/boegen/../{k}/{id}"),
        format!("/spieler/boegen/%2e%2e/{k}/{id}"),
        format!("/spieler/boegen/..%2f{k}%2f{id}"),
        format!("/spieler/boegen/{k}/{id}"),
        format!("/spieler/boegen?konto={k}"),
        format!("/admin/boegen/{k}/{id}"),
        "/admin/boegen".into(),
    ] {
        let (status, text) = c.fern.rufe_roh("GET", &pfad, caros.clone(), None).unwrap();
        assert!(status != 200 || text == "{\"boegen\":{}}", "{pfad}: {status} {text}");
        assert!(!text.contains(id.als_str()), "{pfad}");
    }
    let ueberschreiben = json!({ "basis": 1, "weg": true });
    for pfad in [format!("/spieler/boegen/{k}/{id}"), format!("/admin/boegen/{k}/{id}")] {
        let (status, _) = c.fern.rufe_roh("POST", &pfad, caros.clone(), Some(ueberschreiben.clone())).unwrap();
        assert_ne!(status, 200, "{pfad}");
    }
    // Unter derselben Kennung im eigenen Fach: berührt den fremden nicht.
    c.fern.rufe_roh("POST", &format!("/spieler/boegen/{id}"), caros.clone(), Some(json!({ "basis": 0, "daten": "00ff" }))).unwrap();
    let (status, _) = c.fern.rufe_roh("POST", "/spieler/boegen/regeln", caros, Some(json!({ "basis": 0, "daten": "00ff" }))).unwrap();
    assert_eq!(status, 403, "Regeln ändert kein Spieler");
    for anmeldung in ["", "Sitzung falsch", "Bearer falsch"] {
        for pfad in ["/spieler/boegen", "/admin/boegen"] {
            assert_ne!(c.fern.rufe_roh("GET", pfad, anmeldung.into(), None).unwrap().0, 200, "{pfad} {anmeldung}");
        }
    }
    let _ = gleiche_ab_mit(&sl).unwrap();
    ruhig(&[&b]);
    assert_eq!(Bogenordner::neu(&sl.daten).unwrap().lies(&id).unwrap().name, "Flitzefuchs");
    assert_eq!(Bogenordner::neu(&b.daten).unwrap().lies(&id).unwrap().besitzer, k.als_str());
}

#[test]
fn ein_alter_server_haelt_nichts_auf() {
    let w = starte();
    let bena = w.spieler("bena");
    let l = als_spieler(&w, &bena);
    assert!(hole_liste::<Eigene>(&l.fern, "/gibt/es/nicht", "").unwrap().is_none());
}

/// Dieselben zwei Prüfungen am echten Testserver, über das Netz. Nur von Hand:
/// In `KAISERREICH_TESTSCHLUESSEL` steht der Pfad zum Schlüssel, der dort als
/// Spielleitung gilt. Der Testserver muss vorher leer sein.
#[test]
#[ignore = "braucht den Testserver"]
fn boegen_reisen_ueber_den_testserver() {
    let mut w = starte();
    w.adresse = kaiserreich_kern::dienstzugang::TESTADRESSE.into();
    w.zugang.schluessel = std::fs::read_to_string(std::env::var("KAISERREICH_TESTSCHLUESSEL").unwrap()).unwrap().trim().into();
    boegen_reisen(&w);
    fremde_boegen(&w);
}

// ---------- Angriffe: was ein Spieler mit selbst gebauten Daten versuchen kann ----------

#[test]
fn b01_wege_methoden_und_tricks() {
    let w = starte();
    let (bena, caro) = (w.spieler("bena"), w.spieler("caro"));
    let (b, sl) = (als_spieler(&w, &bena), als_leitung(&w));
    let eigener = lege_an(&b, "Flitzefuchs", bena.kennung.als_str());
    let id = eigener.id.clone();
    ruhig(&[&b, &sl]);
    let (f, k) = (w.fern(), &bena.kennung);
    let caros = format!("Sitzung {}", caro.sitzung);
    let vorher = alles(&w.dienstdaten.join("boegen").join(k.als_str()));
    let mut gesehen = vec![];
    for methode in ["GET", "POST"] {
        for pfad in [
            format!("/spieler/boegen//{k}//{id}"), format!("/spieler/boegen/{id}/stand"), format!("/spieler/boegen/{id}/stand.json"),
            format!("/spieler/boegen/%2e%2e%2f{k}/{id}"), format!("/spieler/boegen/../../boegen/{k}/{id}"), format!("/spieler/boegen/./{id}"),
            format!("/spieler/boegenx/{id}"), format!("//admin/boegen/{k}/{id}"), format!("/spieler/../admin/boegen/{k}/{id}"),
            format!("/admin/boegen/{k}"), format!("/admin/boegen/{k}/{id}/x"), format!("/spieler/boegen/{}/{id}", k.als_str().to_uppercase()),
            format!("/spieler/boegen/{id}?konto={k}"), "/spieler/boegen//regeln".into(), "/spieler/boegen/regeln/bild".into(),
        ] {
            for anmeldung in [caros.clone(), format!("Bearer {}", caro.sitzung), String::new()] {
                let koerper = (methode == "POST").then(|| json!({ "basis": 1, "daten": "00ff", "konto": k.als_str(), "weg": false }));
                let Ok((status, text)) = f.rufe_roh(methode, &pfad, anmeldung, koerper) else { continue };
                assert!(status != 200, "{methode} {pfad}: {status} {text}");
                assert!(!text.contains(&w.dienstdaten.to_string_lossy().to_string()), "{text}");
                gesehen.push(status);
            }
        }
    }
    assert!(gesehen.len() > 60, "{}", gesehen.len());
    assert_eq!(alles(&w.dienstdaten.join("boegen").join(k.als_str())), vorher, "Benas Fach ist unberührt");
    // Unter ihrem eigenen Fach: nur Verschlossenes, Regeln nie.
    for (daten, soll) in [("{\"name\":1}", 400), ("", 400), ("00ff", 200)] {
        assert_eq!(f.rufe_roh("POST", "/spieler/boegen/eigenes00001", caros.clone(), Some(json!({ "basis": 0, "daten": daten }))).unwrap().0, soll);
    }
    assert_eq!(f.rufe_roh("POST", "/spieler/boegen//regeln", caros, Some(json!({ "basis": 0, "daten": "00ff" }))).unwrap().0, 403);
}

#[test]
fn b02_umgehaengt_bleibt_beim_alten_nichts_und_fremde_pakete_oeffnen_nicht() {
    let w = starte();
    let (bena, caro) = (w.spieler("bena"), w.spieler("caro"));
    let (b, c, sl) = (als_spieler(&w, &bena), als_spieler(&w, &caro), als_leitung(&w));
    let id = lege_an(&b, "Flitzefuchs", bena.kennung.als_str()).id;
    let ordner = |l: &Lage| Bogenordner::neu(&l.daten).unwrap();
    ruhig(&[&b, &sl]);
    let da = ordner(&sl).lies(&id).unwrap();
    let bild = ordner(&sl).lege_bild(&id, &[0xFF, 0xD8, 0xFF, 5]).unwrap();
    let mit = Bogen { bild: bild.clone(), ..da.clone() };
    let da = ordner(&sl).speichere(Some(&da), &mit, Schreiber { wer: "spielleitung", geraet: "gleitung" }).unwrap();
    ruhig(&[&sl, &b]);
    let kurz = bild.trim_end_matches(".jpg").to_string();
    let benas = format!("Sitzung {}", bena.sitzung);
    let weg = |p: &str| w.fern().rufe_roh("GET", p, benas.clone(), None).unwrap().0;
    assert_eq!(weg(&format!("/spieler/boegen/{id}/{kurz}")), 200);
    // Umhängen an Caro.
    ordner(&sl).speichere(Some(&da), &Bogen { besitzer: caro.kennung.to_string(), ..da.clone() }, Schreiber { wer: "spielleitung", geraet: "gleitung" }).unwrap();
    ruhig(&[&sl, &b, &c]);
    assert!(ordner(&c).lies(&id).is_ok() && ordner(&b).lies(&id).is_err());
    assert_eq!(weg(&format!("/spieler/boegen/{id}/{kurz}")), 404);
    // Bena schreibt ihn sich zurück: Die Spielleitung nimmt ihn nicht.
    let (_, text) = w.fern().rufe_roh("GET", &format!("/spieler/boegen/{id}"), benas.clone(), None).unwrap();
    let f = serde_json::from_str::<Value>(&text).unwrap()["fassung"].as_u64().unwrap();
    assert_eq!(w.fern().rufe_roh("POST", &format!("/spieler/boegen/{id}"), benas, Some(json!({ "basis": f, "daten": "00ff" }))).unwrap().0, 200);
    let _ = gleiche_ab_mit(&sl).unwrap();
    assert_eq!(ordner(&sl).lies(&id).unwrap().besitzer, caro.kennung.als_str());
    // Das Paket aus Caros Fach, auf der Platte in Benas kopiert, öffnet Bena nicht.
    let ort = |k: &Kennung| w.dienstdaten.join("boegen").join(k.als_str()).join(id.als_str()).join("stand.json");
    std::fs::copy(ort(&caro.kennung), ort(&bena.kennung)).unwrap();
    let e = gleiche_ab_mit(&b).unwrap().unwrap();
    assert!(e.probleme.contains_key(id.als_str()), "{e:?}");
    assert!(ordner(&b).lies(&id).is_err());
}
