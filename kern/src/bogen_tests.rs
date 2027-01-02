use super::*;
use serde_json::json;

fn s(wer: &str) -> Schreiber<'_> {
    Schreiber { wer, geraet: wer }
}

const T: i64 = 1_800_000_000_000;

fn ordner() -> (tempfile::TempDir, Bogenordner) {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path());
    let o = Bogenordner::neu(&daten).unwrap();
    (tmp, o)
}

fn aus(mut w: Value) -> Bogen {
    w["formatversion"] = BOGENFORMAT.into();
    if w.get("id").is_none() {
        w["id"] = "bogen00000001".into();
    }
    serde_json::from_value(w).unwrap()
}

/// So wie `speichere`, aber ohne Datei.
/// `wer` steht auch für das Gerät.
fn aendere(alt: &Bogen, wer: &str, jetzt: i64, f: impl FnOnce(&mut Bogen)) -> Bogen {
    let mut neu = alt.clone();
    f(&mut neu);
    vermerke(Some(alt), &mut neu, s(wer), jetzt);
    neu
}

fn stufe_null() -> Bogen {
    aus(json!({ "name": "Tilda Moor", "art": "charakter", "besitzer": "konto00000001", "wahl": [{ "id": "w1", "art": "volk", "vorlage": "mensch" }, { "id": "w2", "art": "klasse", "vorlage": "gaukler" }],
        "grundwerte": [{ "id": "koerperkraft", "punkte": 3 }, { "id": "charisma", "punkte": 5 }], "proben": [{ "id": "klettern", "punkte": 4 }] }))
}

/// Level 20, zwei Klassen, eigener Zauber, Pfad, Abweichungen, übernommene Werte.
fn stufe_zwanzig() -> Bogen {
    aus(json!({
        "name": "Hauke \"Der Lange\" Brandt", "art": "charakter", "besitzer": "spielleitung", "kampagnen": ["runde00000001"],
        "regeln": { "satz": "grundregeln", "fassung": "7.1" },
        "wahl": [{ "id": "w1", "art": "klasse", "vorlage": "moench" }, { "id": "w2", "art": "nebenklasse", "vorlage": "fischer" }, { "id": "w3", "art": "volk", "name": "Nebelläufer", "text": "Gibt es nicht mehr." }],
        "grundwerte": [{ "id": "koerperkraft", "punkte": 12 }],
        "aufstiege": (1..=20).map(|l| json!({ "id": format!("stufe-{l}"), "level": l, "klasse": "moench", "wuerfe": [{ "wofuer": "leben", "wuerfel": "1W6", "ergebnis": l % 6 + 1 }], "gewaehlt": ["bonus/a"] })).collect::<Vec<_>>(),
        "faehigkeiten": [{ "id": "f1", "art": "kampfkunst", "vorlage": "dash", "aktionsarten": ["schnell"], "begrenzungen": [{ "je": "kampf", "anzahl": 2 }, { "je": "runde", "anzahl": 1 }] },
            { "id": "f2", "art": "zauber", "name": "Eisnadel", "text": "Zeile 1\nZeile 2", "aktionsarten": ["haupt", "neben"], "begrenzungen": [{ "je": "tag", "anzahl": 1 }], "kosten": [{ "vorrat": "mana", "menge": 5 }] }],
        "gegenstaende": [{ "id": "g1", "art": "waffe", "vorlage": "axt", "anzahl": 1, "angelegt": true }, { "id": "g2", "art": "waffe", "vorlage": "machete", "anzahl": 1 },
            { "id": "g3", "name": "Ring", "anzahl": "1/2", "angelegt": true, "wirkung": [{ "id": "a", "ziel": "charisma", "art": "plus", "wert": 2, "grund": "Ring" }] }],
        "abweichungen": [{ "id": "a1", "ziel": "koerperkraft", "art": "plus", "wert": 2, "grund": "Vorgeschichte", "von": "konto00000001" }, { "id": "a2", "ziel": "leben", "art": "mal", "wert": "3/2", "grund": "Verwandlung", "zeitweilig": true, "ruht": true }],
        "uebernommen": [{ "id": "u1", "ziel": "glueck", "zahl": 6, "quelle": "Alter Bogen" }, { "id": "u2", "ziel": "attacke", "text": "15 (mit Axt)" }],
        "vorraete": [{ "id": "leben", "aktuell": 0 }, { "id": "mana" }, { "id": "sondermana", "aktuell": 7 }],
        "verbraucht": [{ "id": "f1@kampf", "faehigkeit": "f1", "anzahl": 1, "je": "kampf" }],
        "seiten": [{ "id": "s1", "art": "frei", "titel": "Schiff", "text": "Drei Masten" },
            { "id": "s2", "art": "pfad", "titel": "Pfad des Salzes", "stufen": [{ "id": "p1", "titel": "Erste", "geschafft": true, "faehigkeiten": [{ "id": "x", "name": "Salzhaut", "aktionsarten": ["reaktiv"] }] }, { "id": "p2", "titel": "Zweite", "anforderung": "Level 5" }] }],
        "formeln": [{ "id": "m1", "ziel": "glueck", "ausdruck": "(ch + ge) / 2", "grund": "Test" }],
        "kampagnenwerte": [{ "id": "k1", "kampagne": "runde00000001", "ziel": "ruf", "zahl": 4 }]
    }))
}

#[test]
fn boegen_aller_art_sind_nach_dem_speichern_unveraendert() {
    let (_tmp, o) = ordner();
    for (i, vorlage) in [Bogen::neu("Leer"), stufe_null(), stufe_zwanzig()].into_iter().enumerate() {
        let vorlage = Bogen { id: Kennung::parse(&format!("bogen0000000{i}")).unwrap(), ..vorlage };
        let gespeichert = o.speichere(None, &vorlage, s("spielleitung")).unwrap();
        let gelesen = o.lies(&vorlage.id).unwrap();
        assert_eq!(gelesen, gespeichert);
        assert_eq!(Bogen { buch: BTreeMap::new(), ..gelesen.clone() }, vorlage);
        // Noch einmal speichern ändert kein Zeichen.
        let text = gelesen.als_text();
        assert_eq!(o.speichere(Some(&gelesen), &gelesen, s("konto00000001")).unwrap().als_text(), text);
        assert_eq!(gelesen.geaendert(), gelesen.buch["name"].am);
    }
    assert_eq!(o.alle().len(), 3);
    assert_eq!(o.lies(&Kennung::parse("bogen00000002").unwrap()).unwrap().vorraete.iter().map(|v| v.aktuell).collect::<Vec<_>>(), [Some(Bruch::NULL), None, Some(7.into())], "null Leben ist nicht dasselbe wie nichts gesagt");
}

#[test]
fn verschiedene_zeilen_bleiben_beide() {
    let start = aendere(&Bogen { id: Kennung::parse("bogen00000001").unwrap(), ..stufe_zwanzig() }, "spielleitung", T, |b| b.zustand = "x".into());
    let leitung = aendere(&start, "spielleitung", T + 10, |b| b.abweichungen.push(Abweichung { id: "a3".into(), ziel: "glueck".into(), art: "plus".into(), wert: 2.into(), grund: "Belohnung".into(), ..Default::default() }));
    let spieler = aendere(&start, "konto00000001", T + 20, |b| {
        b.gegenstaende.reverse();
        b.gegenstaende.remove(1);
        b.seiten[1].stufen[1].geschafft = true;
    });
    let v = vereine(&leitung, &spieler).unwrap();
    assert_eq!(v.abweichungen.len(), 3);
    assert_eq!(v.gegenstaende.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(), ["g3", "g1"]);
    assert!(v.seiten[1].stufen[1].geschafft && v.seiten[1].stufen[0].faehigkeiten.len() == 1);
    assert!(v.ersetzt.is_empty());
    assert_eq!(v, vereine(&spieler, &leitung).unwrap());
}

#[test]
fn bei_derselben_zeile_gilt_die_neuere_und_die_aeltere_bleibt_aufgehoben() {
    let start = aendere(&stufe_null(), "a", T, |b| b.gegenstaende.push(Gegenstand { id: "g".into(), name: "Seil".into(), ..Default::default() }));
    let eins = aendere(&start, "a", T + 10, |b| b.gegenstaende[0].name = "Langes Seil".into());
    let zwei = aendere(&start, "b", T + 20, |b| b.gegenstaende[0].name = "Hanfseil".into());
    let v = vereine(&eins, &zwei).unwrap();
    assert_eq!(v.gegenstaende[0].name, "Hanfseil");
    assert_eq!((v.ersetzt.len(), v.ersetzt[0].wert["name"].as_str(), v.ersetzt[0].von.as_str()), (1, Some("Langes Seil"), "a"));
    // Nacheinander geändert ist kein Streit.
    let danach = aendere(&zwei, "a", T + 30, |b| b.gegenstaende[0].name = "Kurzes Seil".into());
    let v = vereine(&zwei, &danach).unwrap();
    assert_eq!((v.gegenstaende[0].name.as_str(), v.ersetzt.len()), ("Kurzes Seil", 0));
}

#[test]
fn geloescht_wird_nur_was_niemand_zugleich_aenderte() {
    let start = aendere(&stufe_zwanzig(), "a", T, |b| b.zustand = "x".into());
    let start = aendere(&start, "a", T + 1, |b| b.seiten[0].text = "Vier Masten".into());
    let weg = aendere(&start, "a", T + 10, |b| b.seiten.clear());
    // Gegen den Stand davor bleibt es gelöscht, egal wer zuerst genannt ist.
    assert!(vereine(&start, &weg).unwrap().seiten.is_empty() && vereine(&weg, &start).unwrap().seiten.is_empty());
    let geaendert = aendere(&start, "b", T + 5, |b| b.seiten[1].stufen[1].geschafft = true);
    let v = vereine(&weg, &geaendert).unwrap();
    assert_eq!((v.seiten.len(), v.seiten[0].titel.as_str(), v.seiten[0].stufen.len()), (1, "Pfad des Salzes", 1), "die geänderte Stufe bleibt, samt ihrer Seite");
    // Auch nach sehr vielen Änderungen weiß die Löschung, was sie löscht.
    let mut viele = start.clone();
    for i in 0..40 {
        viele = aendere(&viele, "a", T + 20 + i, |b| b.gegenstaende[0].anzahl = (i as i32).into());
    }
    let weg = aendere(&viele, "a", T + 100, |b| b.gegenstaende.retain(|g| g.id != "g1"));
    assert_eq!(vereine(&start, &weg).unwrap().gegenstaende.len(), 2);
}

#[test]
fn sortieren_und_hinzufuegen_vertragen_sich() {
    let start = aendere(&stufe_zwanzig(), "a", T, |b| b.zustand = "x".into());
    let sortiert = aendere(&start, "a", T + 10, |b| b.gegenstaende.reverse());
    let mehr = aendere(&start, "b", T + 20, |b| b.gegenstaende.insert(1, Gegenstand { id: "neu".into(), ..Default::default() }));
    let ids = vereine(&sortiert, &mehr).unwrap().gegenstaende.iter().map(|g| g.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids, ["g3", "g2", "g1", "neu"]);
}

#[test]
fn unbekanntes_bleibt_in_jeder_ebene_stehen() {
    let (_tmp, o) = ordner();
    let id = Kennung::parse("bogen00000001").unwrap();
    let mut roh = serde_json::to_value(stufe_zwanzig()).unwrap();
    roh["runen"] = json!([{ "id": "r1", "kraft": 3 }]);
    roh["farbe"] = json!({ "rand": "gold", "tief": { "er": [1, null, 2], "nichts": null } });
    roh["gegenstaende"][0]["gewicht"] = json!(1.25);
    roh["seiten"][1]["stufen"][0]["siegel"] = json!([{ "id": "z", "n": 1 }]);
    roh["regeln"]["spaeter"] = json!(true);
    std::fs::create_dir_all(o.pfad(&id).parent().unwrap()).unwrap();
    std::fs::write(o.pfad(&id), roh.to_string()).unwrap();
    let gelesen = o.lies(&id).unwrap();
    let mut neu = gelesen.clone();
    neu.name = "Anders".into();
    neu.gegenstaende.swap(0, 1);
    o.speichere(Some(&gelesen), &neu, s("a")).unwrap();
    let nachher: Value = serde_json::from_slice(&std::fs::read(o.pfad(&id)).unwrap()).unwrap();
    for feld in ["runen", "farbe", "regeln", "seiten"] {
        assert_eq!(nachher[feld], roh[feld], "{feld}");
    }
    assert_eq!((&nachher["gegenstaende"][1]["gewicht"], &nachher["name"]), (&json!(1.25), &json!("Anders")));
}

#[test]
fn ein_neuerer_oder_kaputter_bogen_wird_nicht_angefasst() {
    let (_tmp, o) = ordner();
    let b = o.speichere(None, &stufe_null(), s("a")).unwrap();
    let mut neuer = serde_json::to_value(&b).unwrap();
    neuer["formatversion"] = 2.into();
    neuer["grundwerte"] = "ganz anders".into();
    let andere = o.speichere(None, &Bogen::neu("Zweiter"), s("a")).unwrap();
    for inhalt in [neuer.to_string(), "{ kaputt".into()] {
        std::fs::write(o.pfad(&b.id), &inhalt).unwrap();
        assert!(o.lies(&b.id).is_err());
        assert!(o.speichere(Some(&b), &b, s("a")).is_err());
        let soll = if inhalt.starts_with("{ k") { Vereint::Nein } else { Vereint::HierNeuer };
        assert_eq!(vereine_datei::<Bogen>(&o.daten, &o.pfad(&b.id), b.als_text().as_bytes()).unwrap(), soll);
        assert_eq!(std::fs::read_to_string(o.pfad(&b.id)).unwrap(), inhalt);
        assert_eq!(o.alle().iter().filter(|g| g.ergebnis.is_ok()).count(), 1, "der andere geht trotzdem auf");
    }
    assert_eq!(vereine_datei::<Bogen>(&o.daten, &o.pfad(&andere.id), neuer.to_string().as_bytes()).unwrap(), Vereint::DortNeuer);
    assert!(matches!(vereine(&b, &Bogen { formatversion: 2, ..b.clone() }), Err(Fehler::FormatZuNeu { gefunden: 2, bekannt: 1 })));
}

#[test]
fn zwei_fenster_verlieren_einander_nichts() {
    let (_tmp, o) = ordner();
    let start = o.speichere_um(None, &stufe_null(), s("a"), T).unwrap();
    let mut eins = start.clone();
    eins.name = "Eins".into();
    let mut zwei = start.clone();
    zwei.proben[0].punkte = 9;
    o.speichere_um(Some(&start), &eins, s("a"), T + 5).unwrap();
    let v = o.speichere_um(Some(&start), &zwei, s("a"), T + 3).unwrap();
    assert_eq!((v.name.as_str(), v.proben[0].punkte), ("Eins", 9));
    // Auch dieselbe Zeile: Die unterlegene bleibt aufgehoben.
    zwei.name = "Zwei".into();
    let v = o.speichere_um(Some(&start), &zwei, s("a"), T + 9).unwrap();
    assert_eq!((v.name.as_str(), v.ersetzt[0].wert.as_str()), ("Zwei", Some("Eins")));
}

#[test]
fn doppelte_ids_verlieren_keine_zeile() {
    let mut b = stufe_null();
    b.gegenstaende = ["Seil", "Fackel", "Topf"].map(|n| Gegenstand { id: "g/=#%".into(), name: n.into(), ..Default::default() }).to_vec();
    let (_tmp, o) = ordner();
    let v = o.speichere(None, &b, s("a")).unwrap();
    assert_eq!(v.gegenstaende.iter().map(|g| (g.id.as_str(), g.name.as_str())).collect::<Vec<_>>(), [("g/=#%", "Seil"), ("g/=#%-2", "Fackel"), ("g/=#%-3", "Topf")]);
    assert_eq!(vereine(&v, &v).unwrap(), v);
}

#[test]
fn ein_arbeitsbereich_und_die_boegen_kommen_sich_nicht_in_die_quere() {
    let tmp = tempfile::tempdir().unwrap();
    let daten = Datenordner::neu(tmp.path());
    assert!(daten.lege_arbeitsbereich_an("Charakterboegen", crate::datenordner::Art::Welt).is_err());
    assert!(ist_bogen("charakterboegen/bogen00000001/bogen.json"));
    for nein in ["charakterboegen/bogen.json", "charakterboegen/bogen00000001/bild.png", "Welt/charakterboegen/bogen00000001/bogen.json", "charakterboegen/../bogen.json"] {
        assert!(!ist_bogen(nein), "{nein}");
    }
}

// ----- Abläufe aus dem Gegenlesen -----

fn mit_seil() -> Bogen {
    aendere(&stufe_null(), "a", T, |b| b.gegenstaende.push(Gegenstand { id: "g".into(), name: "Seil".into(), ..Default::default() }))
}

#[test]
fn auch_mit_falschen_uhren_geht_keine_gleichzeitige_aenderung_verloren() {
    let start = mit_seil();
    // Beide Uhren stehen weit vor dem Stand der Zeile.
    let b1 = aendere(&start, "b", 5, |b| b.gegenstaende[0].text = "B".into());
    let b2 = aendere(&b1, "b", 6, |b| b.gegenstaende[0].text = "B2".into());
    let c = aendere(&start, "c", 7, |b| b.gegenstaende[0].text = "C".into());
    let v = vereine(&b2, &c).unwrap();
    assert_eq!((v.gegenstaende[0].text.as_str(), v.ersetzt.len()), ("B2", 1));
    assert_eq!(v.ersetzt[0].wert["text"], "C");
    let weg = aendere(&b1, "b", 6, |b| b.gegenstaende.clear());
    assert_eq!(vereine(&weg, &c).unwrap().gegenstaende[0].text, "C");
}

#[test]
fn viele_aenderungen_verdecken_keine_gleichzeitige() {
    let start = mit_seil();
    let b = aendere(&start, "b", T + 5, |b| b.gegenstaende[0].text = "geknotet".into());
    let mut a = start;
    for i in 1..60 {
        a = aendere(&a, "a", T + 10 + i, |b| b.gegenstaende[0].anzahl = (i as i32).into());
    }
    let v = vereine(&a, &b).unwrap();
    assert_eq!(v.ersetzt[0].wert["text"], "geknotet");
}

#[test]
fn eine_wiederbelebte_seite_behaelt_ihren_neuesten_titel() {
    let start = aendere(&stufe_zwanzig(), "a", T, |b| b.zustand = "x".into());
    let start = aendere(&start, "a", T, |b| b.seiten[1].titel = "alt".into());
    let weg = aendere(&start, "a", T + 30, |b| drop(b.seiten.remove(1)));
    let stufe = aendere(&start, "b", T + 10, |b| b.seiten[1].stufen[1].geschafft = true);
    let titel = aendere(&start, "c", T + 20, |b| b.seiten[1].titel = "neu".into());
    let v = vereine(&vereine(&weg, &stufe).unwrap(), &titel).unwrap();
    assert_eq!(v.seiten[1].titel, "neu");
    assert_eq!(v, vereine(&weg, &vereine(&stufe, &titel).unwrap()).unwrap());
}

#[test]
fn kampf_beenden_schlaegt_einen_aelteren_haken() {
    let start = aendere(&stufe_zwanzig(), "a", T, |b| b.zustand = "x".into());
    let haken = aendere(&start, "b", T + 10, |b| b.verbraucht[0].anzahl = 2);
    let ende = aendere(&start, "a", T + 60, |b| b.verbraucht.clear());
    assert!(vereine(&haken, &ende).unwrap().verbraucht.is_empty());
}

#[test]
fn zeilen_ohne_kennung_bekommen_eine() {
    let (_tmp, o) = ordner();
    let mut b = stufe_null();
    b.gegenstaende = vec![Gegenstand { name: "Fackel".into(), wirkung: vec![Abweichung::default()], ..Default::default() }];
    b.seiten = vec![Seite { stufen: vec![Stufe { faehigkeiten: vec![Faehigkeit::default()], ..Default::default() }], ..Default::default() }];
    let v = o.speichere(None, &b, s("a")).unwrap();
    assert!(!v.gegenstaende[0].id.is_empty() && !v.gegenstaende[0].wirkung[0].id.is_empty());
    assert!(!v.seiten[0].stufen[0].faehigkeiten[0].id.is_empty());
}

#[test]
fn erledigtes_bleibt_erledigt() {
    let start = mit_seil();
    let eins = aendere(&start, "a", T + 10, |b| b.gegenstaende[0].name = "A".into());
    let zwei = aendere(&start, "b", T + 20, |b| b.gegenstaende[0].name = "B".into());
    let v = vereine(&eins, &zwei).unwrap();
    let erledigt = aendere(&v, "a", T + 30, |b| b.ersetzt[0].erledigt = T + 30);
    let nachher = vereine(&v, &erledigt).unwrap();
    assert_eq!((nachher.ersetzt.len(), nachher.ersetzt[0].erledigt, &nachher.ersetzt[0].wert), (1, T + 30, &Value::Null));
    assert_eq!(vereine(&nachher, &zwei).unwrap(), nachher);
}

/// Ein kleiner Zufall, bei jedem Lauf derselbe.
struct Zufall(u64);
impl Zufall {
    fn bis(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % n
    }
}

fn wuerfle(b: &mut Bogen, z: &mut Zufall, marke: i64) {
    match z.bis(9) {
        0 => b.name = format!("N{marke}"),
        1 => b.gegenstaende.insert(z.bis(b.gegenstaende.len() + 1), Gegenstand { id: format!("n{marke}"), name: "neu".into(), ..Default::default() }),
        2 if !b.gegenstaende.is_empty() => drop(b.gegenstaende.remove(z.bis(b.gegenstaende.len()))),
        3 if !b.gegenstaende.is_empty() => {
            let i = z.bis(b.gegenstaende.len());
            b.gegenstaende[i].text = format!("t{marke}");
        }
        4 if b.gegenstaende.len() > 1 => {
            let n = b.gegenstaende.len();
            b.gegenstaende.swap(z.bis(n), z.bis(n));
        }
        5 => b.seiten.push(Seite { id: format!("s{marke}"), stufen: vec![Stufe { id: "p".into(), ..Default::default() }], ..Default::default() }),
        6 if !b.seiten.is_empty() => {
            let i = z.bis(b.seiten.len());
            b.seiten[i].stufen.push(Stufe { id: format!("p{marke}"), geschafft: true, ..Default::default() });
        }
        7 if !b.seiten.is_empty() => drop(b.seiten.remove(z.bis(b.seiten.len()))),
        _ => b.regeln.fassung = format!("f{marke}"),
    }
}

/// B2: Drei Geräte ändern durcheinander und gleichen in beliebiger Folge ab.
#[test]
fn zufaellige_aenderungen_auf_drei_geraeten_verlieren_nichts() {
    // Mit 600 Läufen geprüft, für jeden Tag reichen 40.
    for saat in 0..40u64 {
        let mut z = Zufall(saat * 7919 + 1);
        let start = aendere(&stufe_zwanzig(), "a", T, |b| b.zustand = "x".into());
        let mut geraete = vec![start.clone(), start.clone(), start];
        for schritt in 1..=30i64 {
            let i = z.bis(3);
            if z.bis(3) > 0 {
                let vorher = geraete[i].clone();
                // Die Uhren gehen verschieden.
                geraete[i] = aendere(&vorher, ["a", "b", "c"][i], T + schritt * 10 + [0, 35, -35][i], |b| wuerfle(b, &mut z, schritt));
                let neu = serde_json::to_value(&geraete[i]).unwrap();
                assert_eq!(setze_zusammen(&zerlege(&geraete[i]))["gegenstaende"], neu.get("gegenstaende").cloned().unwrap_or_default(), "{saat}");
            } else {
                let j = (i + 1 + z.bis(2)) % 3;
                let (a, b) = (&geraete[i], &geraete[j]);
                let v = vereine(a, b).unwrap();
                assert_eq!(v, vereine(b, a).unwrap(), "{saat}/{schritt}: gleich herum wie andersherum");
                assert_eq!(v, vereine(&v, b).unwrap(), "{saat}/{schritt}: noch einmal ändert nichts");
                assert_eq!(v, vereine(a, &v).unwrap(), "{saat}/{schritt}: noch einmal ändert nichts");
                assert_eq!(v, Bogen::lies(v.als_text().as_bytes(), Path::new("x")).unwrap());
                // Was auf beiden lebt, lebt weiter. Was wich, liegt bei den ersetzten.
                let (sa, sb, sv) = (zerlege(a), zerlege(b), zerlege(&v));
                for ort in sa.keys().filter(|o| sb.contains_key(*o) && !o.ends_with("/#")) {
                    assert!(sv.contains_key(ort), "{saat}/{schritt}: {ort}");
                }
                (geraete[i], geraete[j]) = (v.clone(), v);
            }
        }
        for (i, j) in [(0, 1), (1, 2), (0, 1), (0, 2)] {
            let v = vereine(&geraete[i], &geraete[j]).unwrap();
            (geraete[i], geraete[j]) = (v.clone(), v);
        }
        assert!(geraete[0] == geraete[1] && geraete[1] == geraete[2], "{saat}: am Ende haben alle dasselbe");
    }
}

/// 0.6.28: Löscht einer einen Eintrag, während ein anderer nur eine Angabe
/// daran ändert, bleibt der Eintrag ganz, mit Tag und Text.
#[test]
fn ein_bucheintrag_bleibt_ganz_wenn_einer_loescht_und_einer_aendert() {
    let f = |id: &str, wert: &str| Buchfeld { id: id.into(), wert: wert.into(), ..Default::default() };
    let mut alt = Bogen::neu("Alva");
    alt.bucheintraege = vec![Bucheintrag { id: "e1".into(), buch: "k/w".into(), name: "Am Zaun".into(), felder: vec![f("Datum", "3. Honigmond 12"), f("Text", "Lang")], ..Default::default() }];
    vermerke(None, &mut alt, Schreiber { wer: "a", geraet: "a" }, 1);
    let mut weg = Bogen { bucheintraege: vec![], ..alt.clone() };
    vermerke(Some(&alt), &mut weg, Schreiber { wer: "a", geraet: "a" }, 2);
    for (was, mach) in [("Titel", (|b: &mut Bogen| b.bucheintraege[0].name = "Am Bach".into()) as fn(&mut Bogen)), ("Text", |b| b.bucheintraege[0].felder[1].wert = "Länger".into())] {
        let mut anders = alt.clone();
        mach(&mut anders);
        vermerke(Some(&alt), &mut anders, Schreiber { wer: "b", geraet: "b" }, 3);
        let eins = vereine(&weg, &anders).unwrap();
        assert_eq!(eins.bucheintraege, anders.bucheintraege, "{was}");
        assert_eq!(eins, vereine(&anders, &weg).unwrap(), "{was}: die Reihenfolge ist gleich");
        assert_eq!(vereine(&eins, &weg).unwrap().bucheintraege, anders.bucheintraege, "{was}: es bleibt dabei");
        assert_eq!(vereine(&eins, &anders).unwrap(), eins, "{was}");
        // Danach lässt er sich weiterhin löschen.
        let mut wieder = Bogen { bucheintraege: vec![], ..eins.clone() };
        vermerke(Some(&eins), &mut wieder, Schreiber { wer: "a", geraet: "a" }, 4);
        assert!(vereine(&wieder, &anders).unwrap().bucheintraege.is_empty(), "{was}");
    }
    assert_eq!(buchstelle(&als_buchstelle("a/b", Some("T=x"))), Some(("a/b".into(), Some("T=x".into()))));
    assert_eq!(buchstelle("bucheintraege/=e1/versuche/=v"), None);
}
