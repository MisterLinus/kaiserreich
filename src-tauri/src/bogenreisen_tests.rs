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
    Lage { daten: s.daten.clone(), fern: w.fern(), weg, geraet: format!("g{}", s.kennung), wache: wache(), sieht: Box::new(|_, _| false), todestag: Box::new(|_, _| "im Honigmond".into()), figur: Box::new(|_| None) }
}

fn als_leitung(w: &Welt) -> Lage<'static> {
    Lage { daten: w.spielleitung.clone(), fern: w.fern(), weg: Weg::Spielleitung { zugang: w.zugang.clone() }, geraet: "gleitung".into(), wache: wache(), sieht: Box::new(|_, _| false), todestag: Box::new(|_, _| "im Honigmond".into()), figur: Box::new(|_| None) }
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

/// Die Landkarte (0.6.20): Sie kommt mit ihren Bildern an, bei wem ein Platz
/// ist, genau so, wie die Vorschau sie zeigt, und ohne das Verdeckte.
#[test]
fn eine_landkarte_kommt_an_wie_in_der_vorschau() {
    use kaiserreich_kern::kampagne::{Kampagne, Kampagnenordner, Nennung, Platz, Tor, beigelegt};
    use kaiserreich_kern::karte::{Besitzer, Karte, Ort, Pin, Provinz, sicht};
    use kaiserreich_kern::regelwerk::{Eintrag, Entwurf, Regelordner};
    let w = &starte();
    let (ida, jost) = (w.spieler("ida"), w.spieler("jost"));
    let (i, j, sl) = (als_spieler(w, &ida), als_spieler(w, &jost), als_leitung(w));
    let idas = lege_an(&i, "Flitzefuchs", ida.kennung.als_str());
    ruhig(&[&i, &j, &sl]);
    let wer = || Schreiber { wer: "spielleitung", geraet: "gleitung" };
    let regeln = Regelordner::neu(&sl.daten).unwrap();
    let r = Entwurf { eintraege: vec![Eintrag { id: "elf".into(), liste: "volk".into(), name: "Elf".into(), ..Default::default() }], ..Default::default() };
    regeln.uebernimm(&r, &regeln.pruefe(&r).unwrap().stand, wer()).unwrap();
    let ordner = Kampagnenordner::neu(&sl.daten).unwrap();
    let mut k = Kampagne { stand: "laeuft".into(), plaetze: vec![Platz { id: "p1".into(), bogen: idas.id.to_string(), ..Default::default() }], eingeladen: vec![Nennung { id: jost.kennung.to_string(), ..Default::default() }], ..Kampagne::neu("Seenot") };
    let bild = |n: u8| ordner.lege_datei(&k.id, &[0xFF, 0xD8, 0xFF, n]).unwrap();
    let (grund, wappen, geheim) = (bild(1), bild(2), bild(3));
    let provinz = |id: &str, bei: &str, offen: bool| Provinz { id: id.into(), name: format!("{id}land"), besitzer: bei.into(), umriss: vec!["0,0 9,0 9,9".into()], offen, notiz: "Moorgeheimnis".into(), ..Default::default() };
    k.karten = vec![Karte {
        id: "karte1".into(),
        name: "Seenland".into(),
        bild: grund.clone(),
        offen: true,
        kartenbesitzer: vec![Besitzer { id: "b-a".into(), name: "Moorkoenig".into(), wappen: geheim.clone(), wappen_spieler: wappen.clone(), unbekannt: true, ..Default::default() }],
        provinzen: vec![provinz("Ufer", "b-a", true), provinz("Tiefen", "b-a", false)],
        orte: vec![Ort { id: "o1".into(), name: "Steg".into(), artikel: "welt/steg".into(), offen: true, ..Default::default() }],
        pins: vec![Pin { id: "f1".into(), name: "Schattenbote".into(), bild: geheim.clone(), ..Default::default() }],
        ..Default::default()
    }];
    k.start.an = true;
    k.start.tore = vec![Tor { id: "t1".into(), art: "karte".into(), titel: "Lagetisch".into(), ..Default::default() }];
    let k = ordner.speichere(None, &k, wer()).unwrap();
    ruhig(&[&sl, &i, &j]);
    let regeltext = |l: &Lage| Regelordner::neu(&l.daten).unwrap().lies().unwrap();
    let bei_ida = beigelegt(&regeltext(&i)).remove(0);
    assert_eq!(Some(&bei_ida.karten[0]), sicht(&k.karten[0], &|_| String::new()).as_ref(), "Vorschau und Ankunft sind dasselbe");
    assert_eq!((bei_ida.zugaenge.len(), bei_ida.start.tore.len()), (1, 0));
    let da = |l: &Lage, name: &str| Kampagnenordner::neu(&l.daten).unwrap().dateipfad(&k.id, name).is_some();
    assert!(da(&i, &grund) && da(&i, &wappen) && !da(&i, &geheim), "nur die Bilder, die er sieht");
    let text = serde_json::to_string(&regeltext(&i)).unwrap();
    for wort in ["Moorkoenig", "Moorgeheimnis", "Tiefenland", "Schattenbote", "welt/steg", geheim.as_str(), "b-a"] {
        assert!(!text.contains(wort), "„{wort}“ liegt beim Spieler");
    }
    let bei_jost = serde_json::to_string(&regeltext(&j)).unwrap();
    assert!(bei_jost.contains("Seenot") && !bei_jost.contains("Seenland") && !bei_jost.contains("Lagetisch"), "ohne Platz keine Karte");
    let server = alles(&w.dienstdaten);
    for wort in ["seenland", "uferland", "moorkoenig"] {
        assert!(!server.contains(wort), "„{wort}“ steht lesbar auf dem Server");
    }
}

/// Blogs auf dem direkten Weg (0.6.10): Sie kommen ohne die App der
/// Spielleitung an, nur bei denen mit einem Platz, und niemand schreibt unter
/// fremdem Namen.
#[test]
fn blogs_kommen_ohne_die_app_der_spielleitung_an() {
    use kaiserreich_kern::bogen::Beitrag;
    use kaiserreich_kern::blogreise::sichten;
    use kaiserreich_kern::kampagne::{Ablage, Kampagne, Kampagnenordner, Nennung, Platz};
    use kaiserreich_kern::regelwerk::{Eintrag, Entwurf, Regelordner};
    let w = &starte();
    let (dora, emil, fee) = (w.spieler("dora"), w.spieler("emil"), w.spieler("fee"));
    let (d, e, f, sl) = (als_spieler(w, &dora), als_spieler(w, &emil), als_spieler(w, &fee), als_leitung(w));
    let (doras, emils) = (lege_an(&d, "Flitzefuchs", dora.kennung.als_str()), lege_an(&e, "Grummelbart", emil.kennung.als_str()));
    ruhig(&[&d, &e, &f, &sl]);
    let wer = || Schreiber { wer: "spielleitung", geraet: "gleitung" };
    let r = Entwurf { eintraege: vec![Eintrag { id: "elf".into(), liste: "volk".into(), name: "Elf".into(), ..Default::default() }], ..Default::default() };
    let regeln = Regelordner::neu(&sl.daten).unwrap();
    regeln.uebernimm(&r, &regeln.pruefe(&r).unwrap().stand, wer()).unwrap();
    let ordner = Kampagnenordner::neu(&sl.daten).unwrap();
    let platz = |id: &str, b: &Bogen| Platz { id: id.into(), bogen: b.id.to_string(), ..Default::default() };
    let k = Kampagne { stand: "laeuft".into(), plaetze: vec![platz("p1", &doras), platz("p2", &emils)], eingeladen: vec![Nennung { id: fee.kennung.to_string(), ..Default::default() }], ..Kampagne::neu("Nebelmoor") };
    let datei = ordner.lege_ablage(&k.id, "Brief.txt", b"Ein Brief vom Moor").unwrap();
    let k = Kampagne { ablage: vec![Ablage { id: "a1".into(), name: "Brief".into(), datei: datei.clone(), groesse: 18, frei: true, ..Default::default() }], ..k };
    let k = ordner.speichere(None, &k, wer()).unwrap();
    let mut bekannt = BTreeMap::new();
    ruhig(&[&sl, &d, &e, &f]);
    melde_mitglieder(&mut bekannt, &sl).unwrap();
    let blogs = |l: &Lage| sichten(&l.daten).unwrap().into_iter().flat_map(|k| k.blogs).map(|b| (b.name, b.beitraege.into_iter().map(|x| x.titel).collect::<Vec<_>>())).collect::<Vec<_>>();

    // Ab hier läuft die App der Spielleitung nicht mehr.
    let schreibe = |titel: &str| {
        let o = Bogenordner::neu(&d.daten).unwrap();
        let da = o.lies(&doras.id).unwrap();
        let mut neu = da.clone();
        neu.blog.push(Beitrag { id: titel.to_lowercase(), kampagne: k.id.to_string(), titel: titel.into(), text: "Es war sumpfig.".into(), am: neu.blog.len() as i64, ..Default::default() });
        o.speichere(Some(&da), &neu, Schreiber { wer: dora.kennung.als_str(), geraet: &d.geraet }).unwrap();
        gleiche_ab_mit(&d).unwrap();
        blogs_direkt(&d);
    };
    schreibe("Moorgang");
    assert!(blogs_direkt(&e), "Emil bekommt etwas Neues");
    assert_eq!(blogs(&e), [("Flitzefuchs".to_string(), vec!["Moorgang".to_string()])]);
    assert!(!blogs_direkt(&e), "danach ist Ruhe");
    blogs_direkt(&f);
    assert!(blogs(&f).is_empty(), "ohne Platz kein Blog");
    let server = alles(&w.dienstdaten);
    for wort in ["moorgang", "sumpfig", "flitzefuchs", "nebelmoor"] {
        assert!(!server.contains(wort), "„{wort}“ steht lesbar auf dem Server");
    }
    assert!(sichten(&e.daten).unwrap().iter().all(|k| k.blogtor.is_none()), "die Oberfläche bekommt den Schlüssel nicht");

    // Niemand schreibt unter fremdem Namen, und Fremde lesen nichts.
    let ruf = |l: &Lage, s: &Spieler, methode: &str, pfad: String, koerper| l.fern.rufe_roh(methode, &pfad, format!("Sitzung {}", s.sitzung), koerper).unwrap().0;
    let runde = bekannt[k.id.als_str()].runde;
    let hin = Some(json!({ "runde": runde, "daten": "00ff" }));
    assert_eq!(ruf(&e, &emil, "POST", format!("/spieler/blogs/{}/{}", k.id, doras.id), hin.clone()), 403);
    assert_eq!(ruf(&f, &fee, "GET", format!("/spieler/blogs/{}/{}", k.id, doras.id), None), 404);
    assert_eq!(ruf(&f, &fee, "POST", format!("/spieler/blogs/{}/{}", k.id, doras.id), hin), 404);
    assert_eq!(ruf(&e, &emil, "POST", format!("/spieler/blogs/{}", k.id), Some(json!({ "runde": 1, "boegen": {} }))), 404, "wer dazugehört, sagt nur die Spielleitung");

    // Emil verliert seinen Platz: sofort zu, und Neues liegt unter einem neuen Schlüssel.
    let da = ordner.lies(&k.id).unwrap();
    let mut ohne = da.clone();
    ohne.plaetze[1].bogen.clear();
    ohne.ablage[0].frei = false;
    ordner.speichere(Some(&da), &ohne, wer()).unwrap();
    let stuecke = |s: &Spieler| std::fs::read_dir(w.dienstdaten.join("boegen").join(s.kennung.als_str()).join("regeln")).unwrap().count();
    assert_eq!(stuecke(&dora), 2, "Regeln und ein Stück der Datei");
    ruhig(&[&sl, &d, &e]);
    assert_eq!(stuecke(&dora), 1, "Zurückgezogenes geht auch vom Server");
    melde_mitglieder(&mut bekannt, &sl).unwrap();
    assert_ne!(bekannt[k.id.als_str()].runde, runde);
    assert_eq!(ruf(&e, &emil, "GET", format!("/spieler/blogs/{}/{}", k.id, doras.id), None), 404);
    blogs_direkt(&e);
    assert!(blogs(&e).is_empty());
    schreibe("Zweiter");
    let mut wieder = ordner.lies(&k.id).unwrap();
    let ohne = wieder.clone();
    wieder.plaetze[1].bogen = emils.id.to_string();
    ordner.speichere(Some(&ohne), &wieder, wer()).unwrap();
    ruhig(&[&sl, &d, &e]);
    melde_mitglieder(&mut bekannt, &sl).unwrap();
    blogs_direkt(&d);
    blogs_direkt(&e);
    assert_eq!(blogs(&e)[0].1, ["Zweiter", "Moorgang"], "mit Platz ist alles wieder da");
}

/// Der Dienst sagt sofort Bescheid, und nur denen, die es angeht (0.6.10).
#[test]
fn der_dienst_weckt_die_betroffenen() {
    use crate::wecker::frage;
    let w = &starte();
    let (dora, emil) = (w.spieler("dora"), w.spieler("emil"));
    let (d, sl) = (als_spieler(w, &dora), als_leitung(w));
    let als = |s: &Spieler| format!("Sitzung {}", s.sitzung);
    let leitung = format!("Bearer {}", w.zugang.schluessel);
    let fern = w.fern();
    let doras = frage(&fern, "/spieler/warte/", &als(&dora), 0).unwrap().unwrap();
    let emils = frage(&fern, "/spieler/warte/", &als(&emil), 0).unwrap().unwrap();
    let stand = frage(&fern, "/admin/warte/", &leitung, 0).unwrap().unwrap();
    assert!(frage(&fern, "/spieler/warte/", "Sitzung falsch", 0).is_err());
    let (adresse, anmeldung) = (w.adresse.clone(), leitung.clone());
    let wartet = std::thread::spawn(move || {
        let r = frage(&Fern::neu(&adresse), "/admin/warte/", &anmeldung, stand).unwrap().unwrap();
        (r, Instant::now())
    });
    std::thread::sleep(Duration::from_millis(300));
    assert!(!wartet.is_finished(), "ohne Neues bleibt die Frage offen");
    lege_an(&d, "Flitzefuchs", dora.kennung.als_str());
    gleiche_ab_mit(&d).unwrap();
    let fertig = Instant::now();
    let (neu, wann) = wartet.join().unwrap();
    assert_ne!(neu, stand);
    assert!(wann.saturating_duration_since(fertig) < Duration::from_secs(1));
    gleiche_ab_mit(&sl).unwrap();
    assert_ne!(frage(&fern, "/spieler/warte/", &als(&dora), doras).unwrap().unwrap(), doras);
    // Emil ging das nichts an: Seine Frage wäre noch offen.
    let adresse = w.adresse.clone();
    let anmeldung = als(&emil);
    let offen = std::thread::spawn(move || frage(&Fern::neu(&adresse), "/spieler/warte/", &anmeldung, emils));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!offen.is_finished());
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

/// 0.6.13: Ein Charakter fällt, sein Stein kommt bei allen an, die Blume gibt
/// den Bogen frei, und nimmt er sie weg, verschwindet auch die Datei wieder.
#[test]
fn ein_grab_mit_blume_reist_zu_einem_mitspieler() {
    use kaiserreich_kern::regelwerk::{Eintrag, Entwurf, Regelordner};
    use kaiserreich_kern::spielerwelt::{Abschied, Akte, GEFALLEN, Weltordner, beigelegt};
    let w = &starte();
    let (gero, hilda) = (w.spieler("gero"), w.spieler("hilda"));
    let (g, h, sl) = (als_spieler(w, &gero), als_spieler(w, &hilda), als_leitung(w));
    let alva = lege_an(&g, "Flitzefuchs", gero.kennung.als_str());
    ruhig(&[&g, &h, &sl]);
    let wer = || Schreiber { wer: "spielleitung", geraet: "gleitung" };
    let regeln = Regelordner::neu(&sl.daten).unwrap();
    let r = Entwurf { eintraege: vec![Eintrag { id: "elf".into(), liste: "volk".into(), name: "Elf".into(), ..Default::default() }], ..Default::default() };
    regeln.uebernimm(&r, &regeln.pruefe(&r).unwrap().stand, wer()).unwrap();
    // Mit Bild und einer verdeckten Fähigkeit.
    let o = Bogenordner::neu(&sl.daten).unwrap();
    let da = o.lies(&alva.id).unwrap();
    let mut neu = da.clone();
    neu.bild = o.lege_bild(&alva.id, &[0xFF, 0xD8, 0xFF, 1, 2]).unwrap();
    neu.faehigkeiten.push(Faehigkeit { id: "f1".into(), name: "Schattenkunst".into(), verdeckt: true, ..Default::default() });
    o.speichere(Some(&da), &neu, wer()).unwrap();
    let welt = Weltordner::neu(&sl.daten).unwrap();
    welt.setze_stand(&regeln.lies().unwrap(), &alva.id, GEFALLEN, &Abschied::default(), &|_| false, wer()).unwrap();
    let w0 = welt.lies().unwrap();
    let mut w1 = w0.clone();
    w1.akten.push(Akte { spieler: "frueher000001".into(), stand: GEFALLEN.into(), name: "Ohnekonto".into(), ..Default::default() });
    welt.speichere_akten(&w0, &w1, wer()).unwrap();
    ruhig(&[&sl, &g, &h]);
    let sicht = |l: &Lage| beigelegt(&Regelordner::neu(&l.daten).unwrap().lies().unwrap());
    let grab = |l: &Lage| sicht(l).spieler.iter().find(|s| s.konto == gero.kennung.als_str()).unwrap().graeber[0].clone();
    let hat = |l: &Lage, name: &str| Weltordner::neu(&l.daten).unwrap().reisedatei(name).is_some();
    let bei_hilda = grab(&h);
    assert_eq!((bei_hilda.name.as_str(), bei_hilda.blume, bei_hilda.datei.as_str(), bei_hilda.fassung.as_str(), bei_hilda.bogen.as_str()), ("Flitzefuchs", false, "", "", ""));
    assert!(hat(&h, &bei_hilda.bild), "das Bild am Stein kommt an");
    assert!(!grab(&g).datei.is_empty() && hat(&g, &grab(&g).datei), "der eigene Bogen auch ohne Blume");
    // Er legt die Blume.
    let blume = |an: bool| {
        let o = Bogenordner::neu(&g.daten).unwrap();
        let da = o.lies(&alva.id).unwrap();
        o.speichere(Some(&da), &Bogen { blume: an, ..da.clone() }, Schreiber { wer: gero.kennung.als_str(), geraet: &g.geraet }).unwrap();
        ruhig(&[&g, &sl, &h]);
        ruhig(&[&g, &sl, &h]);
    };
    blume(true);
    let datei = grab(&h).datei;
    assert!(grab(&h).blume && hat(&h, &datei));
    let text = kaiserreich_kern::ablage::lies_text(&Weltordner::neu(&h.daten).unwrap().reisedatei(&datei).unwrap()).unwrap();
    assert!(text.contains("Flitzefuchs") && !text.contains("Schattenkunst"), "Verdecktes bleibt auch im festen Bogen bei der Spielleitung");
    // Die Seite „Spieler“ der Spielleitung nennt, was er tat, aber nichts von anderen.
    let taten = |l: &Lage, wer: &Spieler| crate::weltbefehle::aktionen(&Bogenordner::neu(&l.daten).unwrap(), wer.kennung.als_str());
    let arten: Vec<&str> = taten(&sl, &gero).iter().map(|a| a.art).collect();
    assert!(arten.contains(&"blume") && arten.contains(&"angelegt"), "{arten:?}");
    assert!(taten(&sl, &hilda).is_empty());
    blume(false);
    assert!(!grab(&h).blume && grab(&h).datei.is_empty() && !hat(&h, &datei), "weggenommen ist auch die Datei weg");
    assert!(!serde_json::to_string(&sicht(&h)).unwrap().contains("Ohnekonto"));
    let server = alles(&w.dienstdaten);
    for wort in ["flitzefuchs", "schattenkunst", "ohnekonto"] {
        assert!(!server.contains(wort), "„{wort}“ steht lesbar auf dem Server");
    }
}

/// 0.6.23: Beute reist mit dem Bogen, samt Bild. War der Spieler nicht da und
/// hat inzwischen Geld ausgegeben, stimmt danach beides.
#[test]
fn beute_kommt_ueber_den_server_genau_einmal_an() {
    use kaiserreich_kern::bogen::Gegenstand;
    use kaiserreich_kern::bruch::Bruch;
    use kaiserreich_kern::regelwerk::{Eintrag, Entwurf, Regelordner};
    use kaiserreich_kern::kampagne::{Ablage, Anteil, Dateiordner, Kampagne, Kampagnenordner, Nennung, Platz, Verteilung};
    let w = &starte();
    let (dora, emil) = (w.spieler("dora"), w.spieler("emil"));
    let (d, e, sl) = (als_spieler(w, &dora), als_spieler(w, &emil), als_leitung(w));
    let (doras, emils) = (lege_an(&d, "Flitzefuchs", dora.kennung.als_str()), lege_an(&e, "Grummelbart", emil.kennung.als_str()));
    let lies = |l: &Lage, b: &Bogen| Bogenordner::neu(&l.daten).unwrap().lies(&b.id).unwrap();
    let zahle = |zahl: i32| {
        let da = lies(&d, &doras);
        let mut neu = da.clone();
        neu.setze_muenzen("knopf", Bruch::ganz(zahl));
        Bogenordner::neu(&d.daten).unwrap().speichere(Some(&da), &neu, Schreiber { wer: dora.kennung.als_str(), geraet: &d.geraet }).unwrap();
    };
    zahle(10);
    ruhig(&[&d, &e, &sl]);
    let wer = Schreiber { wer: "spielleitung", geraet: "gleitung" };
    let r = Entwurf { eintraege: vec![Eintrag { id: "elf".into(), liste: "volk".into(), name: "Elf".into(), ..Default::default() }], ..Default::default() };
    let o = Regelordner::neu(&sl.daten).unwrap();
    o.uebernimm(&r, &o.pruefe(&r).unwrap().stand, wer).unwrap();
    let ordner = Kampagnenordner::neu(&sl.daten).unwrap();
    let platz = |id: &str, b: &Bogen| Platz { id: id.into(), bogen: b.id.to_string(), ..Default::default() };
    let k = Kampagne { stand: "laeuft".into(), plaetze: vec![platz("p1", &doras), platz("p2", &emils)], ..Kampagne::neu("Nebelmoor") };
    let datei = ordner.lege_ablage(&k.id, "Brief.txt", b"Ein Brief vom Moor").unwrap();
    let bild = ordner.lege_datei(&k.id, b"\xff\xd8\xffBild vom Stein").unwrap();
    // Ein leerer Ordner und einer nur für Dora, darin ein Brief.
    let k = Kampagne {
        dateiordner: vec![Dateiordner { id: "o1".into(), name: "Moorpost".into(), frei: true, fuer: vec![Nennung { id: doras.id.to_string(), ..Default::default() }], ..Default::default() }, Dateiordner { id: "o2".into(), name: "Leer".into(), ..Default::default() }],
        ablage: vec![Ablage { id: "a1".into(), im: "o1".into(), name: "Brief".into(), datei, groesse: 18, ..Default::default() }],
        ..k
    };
    let k = ordner.speichere(None, &k, wer).unwrap();
    ruhig(&[&sl, &d, &e]);
    let sieht = |l: &Lage| kaiserreich_kern::blogreise::sichten(&l.daten).unwrap().into_iter().map(|k| (k.dateiordner.len(), k.ablage.into_iter().map(|a| a.name).collect::<Vec<_>>())).collect::<Vec<_>>();
    assert_eq!((sieht(&d), sieht(&e)), (vec![(1, vec!["Brief".to_string()])], vec![(0, vec![])]));

    // Dora ist offline und gibt etwas aus, während die Spielleitung verteilt.
    zahle(4);
    let v = Verteilung {
        id: "moorbeute0001".into(),
        von: "Aus dem Moor".into(),
        anteile: vec![
            Anteil { bogen: doras.id.to_string(), dinge: vec![Gegenstand { id: "stein1".into(), name: "Leuchtstein".into(), anzahl: Bruch::ganz(1), bild: bild.clone(), ..Default::default() }], geld: [("knopf".to_string(), 7)].into(), ..Default::default() },
            Anteil { bogen: emils.id.to_string(), geld: [("knopf".to_string(), 7)].into(), ..Default::default() },
        ],
        ..Default::default()
    };
    let regeln = o.lies().unwrap();
    for _ in 0..2 {
        kaiserreich_kern::beute::verteile(&sl.daten, &regeln, &k.id, &v, wer).unwrap();
        ruhig(&[&sl, &e]);
    }
    ruhig(&[&sl, &d, &e]);
    for l in [&d, &sl] {
        let b = lies(l, &doras);
        assert_eq!((b.muenzen("knopf"), b.beute.len(), b.gegenstaende.len()), (Bruch::ganz(11), 1, 1));
    }
    assert!(Bogenordner::neu(&d.daten).unwrap().bildpfad(&doras.id, &bild).is_some(), "das Bild kommt mit");
    assert_eq!(lies(&e, &emils).muenzen("knopf"), Bruch::ganz(7));
    for l in [&d, &e] {
        assert!(!serde_json::to_string(&kaiserreich_kern::blogreise::sichten(&l.daten).unwrap()).unwrap().contains("moorbeute"), "wer was bekam, sieht nur die Spielleitung");
    }

    kaiserreich_kern::beute::nimm_zurueck(&sl.daten, &regeln, &k.id, &v.id, wer).unwrap();
    let mut ohne = ordner.lies(&k.id).unwrap();
    let da = ohne.clone();
    ohne.dateiordner[0].frei = false;
    ordner.speichere(Some(&da), &ohne, wer).unwrap();
    ruhig(&[&sl, &d, &e]);
    let b = lies(&d, &doras);
    assert_eq!((b.muenzen("knopf"), b.beute.len(), b.gegenstaende.len()), (Bruch::ganz(4), 0, 0));
    assert_eq!(sieht(&d), vec![(0, vec![])], "zurückgenommen ist beim nächsten Abgleich weg");
}
