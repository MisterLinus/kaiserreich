//! Die Bögen in der App: wer darf, anlegen, speichern, Bild. Alles erfunden.

use super::*;
use kaiserreich_kern::bogen::Punkte;
use kaiserreich_kern::datenordner::{Datenordner, Datenort, Ortsart, Umgebung};
use kaiserreich_kern::krypto::Kosten;
use kaiserreich_kern::sicht::Betrachter;

fn starte() -> (tempfile::TempDir, Zustand) {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path().join("Daten"));
    let (anmeldung, _) = daten.richte_schutz_ein_mit("erfundenes Passwort", Kosten::PROBE, Kosten::PROBE).unwrap();
    daten.schliesse_auf(&anmeldung);
    let umgebung = Umgebung { merkdatei: Some(tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.anmeldung) = Some(anmeldung);
    (tmp, z)
}

fn png() -> Vec<u8> {
    let mut aus = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(40, 60).write_to(&mut aus, image::ImageFormat::Png).unwrap();
    aus.into_inner()
}

#[test]
fn anlegen_aendern_und_wegwerfen_auch_verschluesselt() {
    let (_tmp, z) = starte();
    let anmeldung = sperre(&z.anmeldung).clone().unwrap();
    z.datenordner().unwrap().setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
    let a = lege_an(&z, "charakter").unwrap().bogen;
    assert_eq!((a.art.as_str(), a.besitzer.as_str()), ("charakter", "spielleitung"));
    let neu = Bogen { name: "Tinka".into(), proben: vec![Punkte { id: "p1".into(), punkte: 2, ..Default::default() }], ..a.clone() };
    let b = speichere(&z, &a, &neu).unwrap().bogen;
    let mit = setze_bild(&z, b.id.als_str(), None, &png()).unwrap().bogen;
    assert!(bild(&z, mit.id.als_str(), &mit.bild).unwrap().unwrap().starts_with("data:image/jpeg;base64,"));
    assert_eq!(bild(&z, mit.id.als_str(), "bogen.json").unwrap(), None);
    let ordner = platz(&z).unwrap().ordner;
    for datei in std::fs::read_dir(ordner.pfad(&b.id).parent().unwrap()).unwrap().flatten() {
        assert!(kaiserreich_kern::krypto::ist_verschluesselt(&std::fs::read(datei.path()).unwrap()), "{:?} liegt offen da", datei.file_name());
    }
    assert_eq!(liste(&z).unwrap().iter().map(|k| k.name.as_str()).collect::<Vec<_>>(), ["Tinka"]);
    // Ein Fenster mit altem Stand überschreibt das Bild nicht.
    let c = speichere(&z, &b, &Bogen { name: "Tinka die Zweite".into(), ..b.clone() }).unwrap().bogen;
    assert_eq!((c.name.as_str(), &c.bild), ("Tinka die Zweite", &mit.bild));
    schreibend(&z, |o, _| o.ordner.wirf_weg(&b.id)).unwrap();
    assert!(speichere(&z, &c, &c).is_err(), "ein weggeworfener Bogen kommt so nicht wieder");
    assert!(liste(&z).unwrap().is_empty());
}

#[test]
fn ein_alter_bogen_kommt_als_neuer_eigener_herein() {
    let (_tmp, z) = starte();
    let da = lege_an(&z, "charakter").unwrap().bogen;
    // Kennung, Besitzer und Bild aus dem Fenster zählen nicht: Nichts Vorhandenes darf überschrieben werden.
    let fremd = Bogen { name: "Tinka von früher".into(), besitzer: "jemand anderes".into(), bild: "fremd.jpg".into(), kampagnen: vec!["x".into()], proben: vec![Punkte { id: "p1".into(), punkte: 3, ..Default::default() }], ..da.clone() };
    let neu = lege_alten_an(&z, fremd).unwrap().bogen;
    assert_ne!(neu.id, da.id);
    assert_eq!((neu.name.as_str(), neu.besitzer.as_str(), neu.bild.as_str(), neu.kampagnen.len(), neu.proben[0].punkte), ("Tinka von früher", "spielleitung", "", 0, 3));
    assert_eq!(platz(&z).unwrap().ordner.lies(&da.id).unwrap(), da, "der vorhandene bleibt, wie er war");
    assert_eq!(liste(&z).unwrap().len(), 2);
}

fn zauber(name: &str) -> Eintrag {
    serde_json::from_value(serde_json::json!({ "id": "zauber-x1", "liste": "zauber", "name": name, "element": "glut", "aktionsarten": ["haupt"], "begrenzungen": [{ "je": "tag", "anzahl": 1 }] })).unwrap()
}

#[test]
fn ein_geteilter_zauber_aendert_sich_an_einer_stelle() {
    let (_tmp, z) = starte();
    assert!(teile_zauber(&z, zauber("Glut")).is_err(), "das Element muss es geben");
    let glut = serde_json::from_value(serde_json::json!({ "id": "glut", "liste": "element", "name": "Glut" })).unwrap();
    let ordner = Regelordner::neu(&als_spielleitung(&z).unwrap()).unwrap();
    let entwurf = Entwurf { eintraege: vec![glut], ..Default::default() };
    ordner.uebernimm(&entwurf, &ordner.pruefe(&entwurf).unwrap().stand, Schreiber { wer: "a", geraet: "g" }).unwrap();
    teile_zauber(&z, zauber("Glutball")).unwrap();
    let nimm = |name: &str| {
        let a = lege_an(&z, "charakter").unwrap().bogen;
        let f = serde_json::from_value(serde_json::json!([{ "id": "f1", "art": "zauber", "vorlage": "zauber-x1" }])).unwrap();
        speichere(&z, &a, &Bogen { name: name.into(), faehigkeiten: f, ..a.clone() }).unwrap().bogen.id
    };
    let (a, b) = (nimm("Tinka"), nimm("Anton"));
    teile_zauber(&z, zauber("Glutkugel")).unwrap();
    for id in [a, b] {
        let offen = oeffne(&z, platz(&z).unwrap().ordner.lies(&id).unwrap()).unwrap();
        assert_eq!(offen.kampf.aktionen[0].name, "Glutkugel");
    }
    assert!(teile_zauber(&z, Eintrag { liste: "volk".into(), ..zauber("x") }).is_err());
    // Gleicher Name (0.6.19): abgelehnt, und der vorhandene bleibt, wie er war.
    let vorher = ordner.lies().unwrap().eintraege;
    assert!(teile_zauber(&z, Eintrag { id: "zauber-x2".into(), text: "anders".into(), ..zauber(" glutKUGEL ") }).is_err());
    assert!(teile_zauber(&z, Eintrag { id: "zauber-x2".into(), element: String::new(), ..zauber("Ohne") }).is_err());
    assert_eq!(ordner.lies().unwrap().eintraege, vorher);
    teile_zauber(&z, Eintrag { id: "zauber-x2".into(), ..zauber("Glutregen") }).unwrap();
    assert!(!ordner.lies().unwrap().eintrag("zauber-x2").unwrap().oeffentlich, "zuerst nicht öffentlich");
    assert!(teile_zauber(&z, Eintrag { id: "zauber-x2".into(), ..zauber("Glutkugel") }).is_err(), "auch beim Umbenennen");
}

#[test]
fn ein_gegenstand_bekommt_sein_eigenes_bild_auch_in_der_kopie() {
    let (_tmp, z) = starte();
    let a = lege_an(&z, "charakter").unwrap().bogen;
    let dinge = serde_json::from_value(serde_json::json!([{ "id": "g1", "name": "Laterne" }])).unwrap();
    let a = speichere(&z, &a, &Bogen { gegenstaende: dinge, ..a.clone() }).unwrap().bogen;
    let b = setze_bild(&z, a.id.als_str(), Some("g1"), &png()).unwrap().bogen;
    assert!(b.bild.is_empty() && bild(&z, b.id.als_str(), &b.gegenstaende[0].bild).unwrap().is_some());
    assert!(setze_bild(&z, a.id.als_str(), Some("weg"), &png()).is_err());
    let k = schreibend(&z, |o, s| o.ordner.kopiere(&a.id, "Zwei", s)).unwrap();
    assert!(bild(&z, k.id.als_str(), &k.gegenstaende[0].bild).unwrap().is_some());
}

/// 0.6.14: Was jemand verdeckt entschied, geht weder mit der Kopie noch mit
/// dem Bogen an einen anderen.
#[test]
fn verdeckte_entscheidungen_wandern_nicht_mit() {
    use kaiserreich_kern::bogen::{Abgabe, Antrag, Blattnotiz, Ersetzt};
    let (_tmp, z) = starte();
    let a = lege_an(&z, "charakter").unwrap().bogen;
    let voll = Bogen {
        besitzer: "konto00000001".into(),
        abgaben: vec![Abgabe { id: "zaun".into(), text: "Mit Tor".into(), ..Default::default() }],
        antraege: vec![Antrag { id: "v1".into(), ..Default::default() }],
        blattnotizen: vec![Blattnotiz { id: "n1".into(), text: "Nur für mich".into(), ..Default::default() }],
        ersetzt: vec![Ersetzt { id: "x1".into(), ort: "blattnotizen/n1".into(), ..Default::default() }],
        ..a.clone()
    };
    let a = schreibend(&z, |p, s| p.ordner.speichere(Some(&a), &voll, s)).unwrap();
    let k = schreibend(&z, |p, s| p.ordner.kopiere(&a.id, "Zwei", s)).unwrap();
    assert!(k.abgaben.is_empty() && k.antraege.is_empty());
    let b = haenge_um(&z, a.id.als_str(), "spielleitung").unwrap().bogen;
    assert!(b.abgaben.is_empty() && b.antraege.is_empty() && b.blattnotizen.is_empty() && b.ersetzt.is_empty());
}

/// Der Stand davor liegt im Papierkorb der Spielleitung, lässt sich als
/// eigener Charakter zurückholen und gehört nie dem Spieler.
#[test]
fn auf_null_mit_stiller_kopie() {
    use kaiserreich_kern::papierkorb::Papierkorb;
    let (_tmp, z) = starte();
    let a = lege_an(&z, "charakter").unwrap().bogen;
    let voll = Bogen { name: "Tinka".into(), besitzer: "konto-bena".into(), kampagnen: vec!["k/p1".into()], proben: vec![Punkte { id: "p1".into(), punkte: 2, ..Default::default() }], ..a.clone() };
    let voll = schreibend(&z, |p, s| p.ordner.speichere(Some(&a), &voll, s)).unwrap();
    let voll = setze_bild(&z, voll.id.als_str(), None, &png()).unwrap().bogen;
    let neu = setze_auf_null(&z, voll.id.als_str(), "30.12.2026").unwrap().bogen;
    assert_eq!((&neu.id, neu.name.as_str(), neu.besitzer.as_str(), &neu.kampagnen, &neu.bild), (&voll.id, "Tinka", "konto-bena", &voll.kampagnen, &voll.bild));
    assert!(neu.proben.is_empty());
    assert_eq!(liste(&z).unwrap().len(), 1, "die Kopie steht nicht bei den Charakteren");
    let korb = Papierkorb::neu(z.datenordner().unwrap().wurzel);
    let da = korb.eintraege();
    assert_eq!(da.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Tinka (vor „Auf Null“, 30.12.2026)"]);
    korb.stelle_wieder_her(&da[0].id).unwrap();
    let alle: Vec<Bogen> = platz(&z).unwrap().ordner.alle().into_iter().map(|g| g.ergebnis.unwrap()).collect();
    let kopie = alle.iter().find(|b| b.id != voll.id).unwrap();
    assert_eq!((kopie.besitzer.as_str(), kopie.kampagnen.len(), &kopie.proben), ("spielleitung", 0, &voll.proben));
    assert!(bild(&z, kopie.id.als_str(), &kopie.bild).unwrap().is_some());
}

#[test]
fn ein_unlesbarer_bogen_haelt_die_anderen_nicht_auf() {
    let (_tmp, z) = starte();
    let a = lege_an(&z, "charakter").unwrap().bogen;
    lege_an(&z, "baukasten").unwrap();
    std::fs::write(platz(&z).unwrap().ordner.pfad(&a.id), "{").unwrap();
    let l = liste(&z).unwrap();
    assert_eq!((l.len(), l.iter().filter(|k| k.problem.is_some()).count()), (2, 1));
}

#[test]
fn spieler_und_abgemeldete_kommen_nicht_heran() {
    let (_tmp, z) = starte();
    let a = lege_an(&z, "charakter").unwrap().bogen;
    let zu = |z: &Zustand| {
        assert!(matches!(liste(z), Err(Fehler::NurSpielleitung)));
        assert!(matches!(lege_an(z, "charakter"), Err(Fehler::NurSpielleitung)));
        assert!(matches!(speichere(z, &a, &a), Err(Fehler::NurSpielleitung)));
        assert!(matches!(setze_bild(z, a.id.als_str(), None, &png()), Err(Fehler::NurSpielleitung)));
        assert!(matches!(vorschau(z, &a, 1), Err(Fehler::NurSpielleitung)));
        assert!(matches!(teile_zauber(z, zauber("Glut")), Err(Fehler::NurSpielleitung)));
        assert!(matches!(bild(z, a.id.als_str(), "x"), Err(Fehler::NurSpielleitung)));
    };
    *sperre(&z.betrachter) = Betrachter::Spieler { konto: Kennung::neu(), gruppen: vec![] };
    zu(&z);
    for nur in ["bogen_verlauf", "bogen_umhaengen", "bogen_zauber_teilen", "bogen_auf_null"] {
        assert!(!crate::rollen::FUER_SPIELER.contains(&nur), "{nur}");
    }
}

/// Ein Spieler in seinem eigenen Datenordner sieht nur seine Bögen, und an
/// einem fremden, der dort läge, scheitert jeder Befehl.
#[test]
fn ein_spieler_kommt_nur_an_seine_boegen() {
    let w = crate::archivbefehle::tests::starte();
    let s = w.spieler("bena");
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: s.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.spieler) = Some(s.anmeldung.clone());
    *sperre(&z.betrachter) = Betrachter::Spieler { konto: s.kennung.clone(), gruppen: vec![] };
    let meiner = lege_an(&z, "charakter").unwrap().bogen;
    assert_eq!(meiner.besitzer, s.kennung.als_str());
    let fremder = Bogen { besitzer: "konto-anderes".into(), name: "Fremd".into(), ..Bogen::neu("") };
    let ordner = Bogenordner::neu(&s.daten).unwrap();
    let fremder = ordner.speichere(None, &fremder, Schreiber { wer: "konto-anderes", geraet: "g" }).unwrap();
    let f = fremder.id.als_str();
    assert_eq!(liste(&z).unwrap().iter().map(|k| k.id.clone()).collect::<Vec<_>>(), [meiner.id.to_string()]);
    assert!(platz(&z).unwrap().lies(&fremder.id).is_err());
    assert!(speichere(&z, &fremder, &fremder).is_err());
    assert!(setze_bild(&z, f, None, &png()).is_err());
    assert!(bild(&z, f, "x").is_err());
    assert!(wirf_weg(&z, &fremder.id).is_err());
    assert!(ordner.pfad(&fremder.id).is_file());
    // Verschenken kann er seinen nicht, und Umhängen und Teilen nur die Spielleitung.
    let b = speichere(&z, &meiner, &Bogen { besitzer: "spielleitung".into(), name: "Tinka".into(), ..meiner.clone() }).unwrap().bogen;
    assert_eq!((b.besitzer.as_str(), b.name.as_str()), (s.kennung.als_str(), "Tinka"));
    assert!(matches!(haenge_um(&z, b.id.als_str(), "spielleitung"), Err(Fehler::NurSpielleitung)));
    assert!(matches!(teile_zauber(&z, zauber("Glut")), Err(Fehler::NurSpielleitung)));
    assert!(matches!(setze_auf_null(&z, b.id.als_str(), ""), Err(Fehler::NurSpielleitung)));
    assert!(ordner.verlauf(&b.id).is_empty(), "bei einem Spieler entsteht kein Verlauf");
    wirf_weg(&z, &b.id).unwrap();
    assert!(liste(&z).unwrap().is_empty());
}

// ---------- Angriffe: was ein Spieler mit selbst gebauten Daten versuchen kann ----------

#[test]
fn c01_selbstgebaute_befehle_eines_spielers() {
    let w = crate::archivbefehle::tests::starte();
    let s = w.spieler("bena");
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung.clone(), Some(Datenort { pfad: s.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    let als = |z: &Zustand| {
        *sperre(&z.spieler) = Some(s.anmeldung.clone());
        *sperre(&z.betrachter) = Betrachter::Spieler { konto: s.kennung.clone(), gruppen: vec![] };
    };
    als(&z);
    let ordner = Bogenordner::neu(&s.daten).unwrap();
    let fremder = ordner.speichere(None, &Bogen { besitzer: "konto-anderes".into(), name: "Fremd".into(), ..Bogen::neu("") }, Schreiber { wer: "konto-anderes", geraet: "g" }).unwrap();
    let roh = std::fs::read(ordner.pfad(&fremder.id)).unwrap();
    // Behauptet, der fremde gehöre ihm.
    let gelogen = Bogen { besitzer: s.kennung.to_string(), name: "Meins".into(), ..fremder.clone() };
    assert!(speichere(&z, &gelogen, &gelogen).is_err());
    let meiner = lege_an(&z, "charakter").unwrap().bogen;
    // Verschiedene Kennungen in gelesen und neu.
    assert!(speichere(&z, &meiner, &gelogen).is_err() && speichere(&z, &gelogen, &meiner).is_err());
    assert_eq!(std::fs::read(ordner.pfad(&fremder.id)).unwrap(), roh, "unberührt");
    // Pfadtricks bei Bildern und Kennungen.
    for name in ["../bogen.json", "bild-../../x.jpg", "bild-abc.jpg", "bogen.json", ""] {
        assert!(bild(&z, meiner.id.als_str(), name).unwrap().is_none(), "{name}");
    }
    for id in ["..", "../../konten", "", "A", "regeln/../x"] {
        assert!(bild(&z, id, "x").is_err() && setze_bild(&z, id, None, &png()).is_err());
    }
    // Die Vorschau mit fremder Kennung rechnet nur mit dem, was er selbst schickt.
    let v = serde_json::to_string(&vorschau(&z, &Bogen { id: fremder.id.clone(), ..Bogen::neu("Leer") }, 2).unwrap()).unwrap();
    assert!(!v.contains("Fremd"));
    // Gelogener Besitzer im eigenen: was danach da ist, meldet der Test.
    let g = speichere(&z, &Bogen { besitzer: "zzz".into(), ..meiner.clone() }, &Bogen { name: "Neu".into(), ..meiner.clone() }).unwrap().bogen;
    assert_eq!(g.besitzer, s.kennung.to_string(), "der Besitzer kommt nie aus dem Fenster");
    // Angemeldet als Spieler, aber im Datenordner der Spielleitung.
    let z2 = Zustand::neu(umgebung, Some(Datenort { pfad: w.spielleitung.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    als(&z2);
    assert!(matches!(liste(&z2), Err(Fehler::NurSpielleitung)) && matches!(regeln(&z2), Err(Fehler::NurSpielleitung)));
}
