use super::*;
use crate::regelwerk::tests::garten;

const KAMPAGNE: &str = "
kampagne:
  kennung: honigfest
  name: Das Honigfest
  kurzbeschreibung: Ein Fest am Fluss.
  stand: läuft
  status: bestaetigt
plaetze: { anzahl: 3, status: bestaetigt, hinweise: ['Einer kennt den Imker.'] }
erlaubte_voelker: { alle: false, auswahl: [Wurzelvolk, Steinvolk], status: bestaetigt }
fraktionen_anzeigen: true
kampagnenseite:
  - { art: text, titel: Willkommen, datei: texte_spieler/willkommen.md, status: bestaetigt }
  - { art: text, titel: Falsch, datei: texte_spielleitung/plan.md, status: bestaetigt }
  - { art: text, titel: Ausbruch, datei: ../aussen.md, status: bestaetigt }
  - { art: wikiartikel, titel: Imkerei, kennung: unbekannt, status: vorschlag }
";
const FRAKTIONEN: &str = "
fraktionen:
  - kennung: imker
    name: Imker
    sichtbar: alle
    status: bestaetigt
    beschreibung: { text: Sie hüten die Bienen., sichtbar: niemand }
    ziele:
      - { kennung: ernte, art: haupt, text: Honig ernten, stand: offen, sichtbar: alle, status: bestaetigt }
    sympathien:
      - { zu: fischer, wert: -2, grund: Alter Streit, sichtbar: niemand, status: vorschlag }
      - { zu: niemand-da, wert: 1, status: bestaetigt }
  - { kennung: fischer, name: Fischer, sichtbar: geheimnisvoll, status: bestaetigt }
";
const QUESTS: &str = "
quests:
  - kennung: biene
    titel: Die verlorene Königin
    art: neben
    beschreibung: Sucht sie.
    belohnung: { text: Ein Glas Honig, sichtbar: niemand }
    sichtbar: alle
    status: bestaetigt
    schritte:
      - { text: Den Garten absuchen }
      - { text: Der Dieb ist der Fischer, sichtbar: niemand }
";

fn schreibe(o: &Path, rel: &str, text: &str) {
    let p = o.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn lieferung(o: &Path) {
    schreibe(o, "../aussen.md", "AUSSEN");
    for (n, t) in [("kampagne.yaml", KAMPAGNE), ("fraktionen.yaml", FRAKTIONEN), ("quests.yaml", QUESTS), ("texte_spieler/willkommen.md", "\u{feff}Willkommen!\r\nAm Fluss.\n"), ("texte_spielleitung/plan.md", "Der Fischer war es."), ("sonderwuensche.md", "Ein Bienenzähler.")] {
        schreibe(o, n, t);
    }
}

fn artikel(_: &str, titel: &str) -> Option<String> {
    (titel == "Imkerei").then(|| "welt/imkerei".into())
}

fn ohne_dateien(_: &str, _: &Path) -> Ergebnis<String> {
    Ok("bild-neu000000001.png".into())
}

#[test]
fn eine_lieferung_kommt_vollstaendig_an_und_die_zweite_nur_mit_neuem() {
    let tmp = tempfile::tempdir().unwrap();
    let o = tmp.path().join("Rueckgabe");
    std::fs::create_dir_all(&o).unwrap();
    lieferung(&o);
    let r = garten();
    let um = Umfeld { regeln: &r, artikel: &artikel };
    let l = lies(&o, &um).unwrap();
    let k = Kampagne::neu("Leer");
    let v = l.vorschau(&k);
    assert!(v.geht, "{:?}", v.maengel);
    // Vorgehakt ist nur, was die Spielleitung bestätigt hat.
    assert!(v.zeilen.iter().all(|z| z.an == (z.status == "bestaetigt")));
    assert!(v.zeilen.iter().any(|z| z.id == "sympathie-imker-fischer" && !z.an));
    for m in ["Steinvolk", "plan.md", "../aussen.md", "niemand-da"] {
        assert!(v.maengel.iter().any(|x| x.contains(m)), "{m}: {:?}", v.maengel);
    }
    assert_eq!(v.zettel.len(), 1);
    let alle: Vec<String> = v.zeilen.iter().map(|z| z.id.clone()).collect();
    let k = l.uebernimm(&k, &alle, &ohne_dateien).unwrap();
    assert_eq!((k.name.as_str(), k.kennung.as_str(), k.stand.as_str(), k.plaetze.len()), ("Das Honigfest", "honigfest", "vorbereitung", 3));
    assert!(k.nur_voelker && k.voelker.len() == 1 && k.voelker[0].id == "v1");
    assert_eq!(k.bloecke.iter().map(|b| (b.art.as_str(), b.text.as_str(), b.ziel.as_str())).collect::<Vec<_>>(), [("text", "Willkommen!\nAm Fluss.", ""), ("artikel", "", "welt/imkerei")]);
    let imker = &k.fraktionen[0];
    assert_eq!((imker.sicht.as_str(), imker.text_sicht.as_str(), k.fraktionen[1].sicht.as_str()), ("alle", "", ""), "Unbekanntes gilt als geheim");
    assert_eq!((imker.sympathien[0].id.as_str(), imker.sympathien[0].wert), (k.fraktionen[1].id.as_str(), -2));
    assert_eq!((k.quests[0].schritte.len(), k.quests[0].schritte[1].geheim, k.quests[0].belohnung_frei), (2, true, false));
    assert!(k.seiten.iter().any(|s| s.titel == "plan" && s.text == "Der Fischer war es."));
    assert!(!serde_json::to_string(&k).unwrap().contains("AUSSEN"));

    // Dieselbe noch einmal: nichts zu tun.
    assert!(lies(&o, &um).unwrap().vorschau(&k).zeilen.is_empty());
    // Eine zweite Lieferung erkennt an der Kennung wieder, auch umbenannt.
    schreibe(&o, "fraktionen.yaml", &FRAKTIONEN.replace("name: Imker", "name: Imkerbund").replace("Honig ernten, stand: offen", "Honig ernten, stand: erreicht"));
    let l = lies(&o, &um).unwrap();
    let v = l.vorschau(&k);
    assert_eq!(v.zeilen.iter().map(|z| (z.id.as_str(), z.neu)).collect::<Vec<_>>(), [("fraktion-imker", false), ("ziel-ernte", false)]);
    let nur: Vec<String> = vec!["ziel-ernte".into()];
    let z = l.uebernimm(&k, &nur, &ohne_dateien).unwrap();
    assert_eq!((z.fraktionen.len(), z.fraktionen[0].name.as_str(), z.fraktionen[0].ziele[0].stand.as_str()), (2, "Imker", "erreicht"));
}

#[test]
fn eine_fehlerhafte_lieferung_aendert_nichts() {
    let tmp = tempfile::tempdir().unwrap();
    let o = tmp.path().join("Rueckgabe");
    std::fs::create_dir_all(&o).unwrap();
    let r = garten();
    let um = Umfeld { regeln: &r, artikel: &artikel };
    assert!(lies(&o, &um).is_err(), "ein beliebiger Ordner ist keine Lieferung");
    for kaputt in ["fraktionen:\n  - kennung: [offen\n   x: 1", "fraktionen:\n  - { kennung: a, name: A }\n  - { kennung: a, name: B }"] {
        lieferung(&o);
        schreibe(&o, "fraktionen.yaml", kaputt);
        let l = lies(&o, &um).unwrap();
        let v = l.vorschau(&Kampagne::neu("Leer"));
        assert!(!v.geht && !v.maengel.is_empty());
        let alle: Vec<String> = v.zeilen.iter().map(|z| z.id.clone()).collect();
        assert!(l.uebernimm(&Kampagne::neu("Leer"), &alle, &ohne_dateien).is_err());
    }
}

/// 0.6.14: Ein Feld, das die App nicht kennt, und eine Datei, die niemand las,
/// verschwinden nicht still.
#[test]
fn was_die_app_nicht_kennt_steht_unter_nicht_uebernommen() {
    let tmp = tempfile::tempdir().unwrap();
    let o = tmp.path().join("Rueckgabe");
    std::fs::create_dir_all(&o).unwrap();
    lieferung(&o);
    let r = garten();
    let lies_neu = || lies(&o, &Umfeld { regeln: &r, artikel: &artikel }).unwrap().vorschau(&Kampagne::neu(""));
    let nur: Vec<_> = lies_neu().uebrig.into_iter().map(|u| (u.datei, u.feld, u.stellen)).collect();
    // „stand“ stellt die Spielleitung selbst um: Auch das wird gesagt.
    assert_eq!(nur, [("kampagne.yaml".to_string(), "kampagne.stand".to_string(), vec!["läuft".to_string()])]);

    schreibe(&o, "kampagne.yaml", &KAMPAGNE.replace("hinweise: ['Einer kennt den Imker.'] }", "hinweise: [], liste: [{ kennung: platz-a, level_grenze: 5, leer: '' }] }\nneues_feld: true\nfreigaben: { Ding: false }"));
    schreibe(&o, "fraktionen.yaml", &FRAKTIONEN.replace("    name: Imker\n", "    name: Imker\n    vertretung: Hanne\n").replace("name: Fischer,", "name: Fischer, vertretung: Ole,").replace("art: haupt,", "art: haupt, tief: { innen: [7] },"));
    schreibe(&o, "quests.yaml", &QUESTS.replace("beschreibung: Sucht sie.", "beschreibung: { text: Sucht sie. }"));
    schreibe(&o, "texte_spieler/brief.md", "Niemand nennt mich.");
    schreibe(&o, "bilder/rest.png", "x");
    schreibe(&o, "desktop.ini", "x");
    let u = lies_neu().uebrig;
    let hat = |datei: &str, feld: &str| u.iter().find(|u| u.datei == datei && u.feld == feld).map(|u| u.stellen.join(" | "));
    assert_eq!(hat("kampagne.yaml", "plaetze.liste.level_grenze").as_deref(), Some("platz-a: 5"));
    assert_eq!(hat("kampagne.yaml", "plaetze.liste.kennung").as_deref(), Some("platz-a: platz-a"));
    assert_eq!(hat("kampagne.yaml", "neues_feld").as_deref(), Some("true"));
    assert_eq!(hat("fraktionen.yaml", "fraktionen.vertretung").as_deref(), Some("imker: Hanne | fischer: Ole"));
    assert_eq!(hat("fraktionen.yaml", "fraktionen.ziele.tief.innen").as_deref(), Some("imker › ernte: 7"));
    assert_eq!(hat("quests.yaml", "quests.beschreibung.text").as_deref(), Some("biene: Sucht sie."), "bekannt, aber anders gebaut");
    assert_eq!((hat("texte_spieler/brief.md", ""), hat("bilder/rest.png", "")), (Some(String::new()), Some(String::new())));
    assert_eq!(u.len(), 9, "{u:#?}");
}

const MACHTAPPARAT: &str = "
stand_vom: 2. Taumond 40
kontrahenten:
  - fraktion: imker
    kurzlage: Die Imker sammeln Verbündete.
    wissen:
      - { text: Der Fischer war nachts am Stock., stufe: hat_beweise, seit: '40', woher: Spuren, status: bestaetigt }
      - { text: Jemand zahlt ihn., stufe: ahnt, status: bestaetigt }
    ressourcen:
      - { name: Helfer, stufe: 3, zahl: 12, notiz: Alle aus dem Dorf, status: bestaetigt }
      - { name: Honig, stufe: 9, status: vorschlag }
    plaene:
      - kennung: imker-rache
        titel: Die Vergeltung
        stand: laeuft
        beginn: 4. Taumond 40
        ziel: Den Dieb stellen
        schritte:
          - { text: Hinfahren, dauer_tage: 2, wer: Hanne, erledigt: false }
          - { text: Zuschlagen, dauer_tage: 1, termin: 9. Taumond 40 }
          - { text: Hinfahren, dauer_tage: 3 }
        folge: Der See ist frei.
        status: bestaetigt
";
const REISEN: &str = "
zeitrahmen: { start: 1. Taumond 40, heute: 3. Taumond 40, status: bestaetigt }
termine:
  - { datum: 20. Taumond 40, titel: Das Fest, status: bestaetigt }
wege:
  - { kennung: weg-see, km: 12 }
  - { kennung: weg-steg, von: steg, nach: wiese, km: 120, art: strasse, besonderheit: Matschig, status: bestaetigt }
tempo:
  - { kennung: biene, name: Biene, strasse: 0, luft: 40, status: bestaetigt }
zuschlaege:
  - { name: Rast, wann: Bei Regen, wirkung: 2 Tage zusätzlich, status: bestaetigt }
";
const OHNE: &str = "
figuren:
  - { kennung: wanderer, name: Der Wanderer, volk: Steinvolk, rolle: Bote, sichtbar: niemand, status: bestaetigt }
";

/// Kriterium 4: Alles kommt an, zweimal entsteht nichts doppelt, und was hier
/// weiterlief, setzt eine alte Lieferung nicht von selbst zurück.
#[test]
fn der_machtapparat_kommt_vollzaehlig_und_nur_einmal() {
    let tmp = tempfile::tempdir().unwrap();
    let o = tmp.path().join("Rueckgabe");
    std::fs::create_dir_all(&o).unwrap();
    let mit = FRAKTIONEN.replace("    ziele:\n", "    vertreter:\n      - { kennung: hanne, name: Hanne, rolle: Älteste, bild: bilder/hanne.png, notiz: Lügt., name_sichtbar: niemand, bild_sichtbar: alle }\n      - { kennung: ole, name: Ole }\n    ziele:\n");
    for (n, t) in [("fraktionen.yaml", mit.as_str()), ("machtapparat.yaml", MACHTAPPARAT), ("reisen.yaml", REISEN), ("figuren_ohne_fraktion.yaml", OHNE), ("bilder/hanne.png", "Bild")] {
        schreibe(&o, n, t);
    }
    let r = garten();
    let um = Umfeld { regeln: &r, artikel: &artikel };
    let l = lies(&o, &um).unwrap();
    let leer = Kampagne::neu("Honigfest");
    let v = l.vorschau(&leer);
    assert!(v.geht && v.zeilen.iter().filter(|z| z.gruppe == "Machtapparat").all(|z| z.an == (z.id != "ressourcen-imker")), "{:?}", v.zeilen);
    assert!(v.uebrig.iter().all(|u| u.datei == "reisen.yaml" && u.feld == "zeitrahmen.start"), "{:?}", v.uebrig);
    assert!(v.maengel.iter().any(|m| m.contains("weg-see")), "{:?}", v.maengel);
    let alle: Vec<String> = v.zeilen.iter().map(|z| z.id.clone()).collect();
    let k = l.uebernimm(&leer, &alle, &ohne_dateien).unwrap();
    let x = &k.karten[0];
    assert_eq!((x.wege.len(), x.wege[0].von.as_str(), x.wege[0].km, x.wege[0].notiz.as_str()), (1, "steg", 120, "Matschig"));
    assert_eq!((x.reisearten.len(), x.reisearten[0].luft, x.reisearten[0].see), (1, 40, 0));
    assert_eq!((x.zuschlaege.len(), x.zuschlaege[0].tage, x.zuschlaege[0].wann.as_str()), (1, 2, "Bei Regen"));
    let f = &k.fraktionen[0];
    assert_eq!((k.heute.as_str(), k.termine.len(), f.kurzlage.as_str()), ("3. Taumond 40", 1, "Die Imker sammeln Verbündete."));
    assert_eq!(f.wissen.iter().map(|w| w.stufe.as_str()).collect::<Vec<_>>(), ["beweise", "ahnt"]);
    assert_eq!((f.ressourcen.len(), f.ressourcen[0].stufe, f.ressourcen[0].zahl), (2, 3, Some(12)));
    let p = &f.plaene[0];
    assert_eq!((p.stand.as_str(), p.schritte.iter().map(|s| (s.text.as_str(), s.dauer)).collect::<Vec<_>>()), ("laeuft", vec![("Hinfahren", 2), ("Zuschlagen", 1), ("Hinfahren", 3)]));
    assert_eq!(f.vertretung.iter().map(|x| (x.name.as_str(), x.name_sicht.as_str(), x.bild_sicht.as_str(), x.bild.is_empty())).collect::<Vec<_>>(), [("Hanne", "", "alle", false), ("Ole", "", "", true)]);
    assert_eq!((k.figuren.len(), k.figuren[0].name_sicht.as_str()), (1, ""));
    // Zum zweiten Mal: Nur das Bild ließe sich ersetzen.
    let nochmal = l.vorschau(&k);
    assert_eq!(nochmal.zeilen.iter().map(|z| (z.id.as_str(), z.an)).collect::<Vec<_>>(), [("figurbild-imker-hanne", false)]);
    // In der App lief es weiter: verschoben, abgehakt, ein anderer Tag, ein eigener Plan.
    let mut weiter = k.clone();
    weiter.heute = "8. Taumond 40".into();
    weiter.fraktionen[0].plaene[0].beginn = "7. Taumond 40".into();
    weiter.fraktionen[0].plaene[0].schritte[0].fertig = true;
    weiter.fraktionen[0].plaene.push(crate::machtapparat::Plan { id: "eigen".into(), titel: "Eigener".into(), ..Default::default() });
    let v = l.vorschau(&weiter);
    assert_eq!(v.zeilen.iter().map(|z| (z.id.as_str(), z.an)).collect::<Vec<_>>(), [("figurbild-imker-hanne", false), ("heute", false), ("plan-imker-rache", false)]);
    let danach = l.uebernimm(&weiter, &["plan-imker-rache".into()], &ohne_dateien).unwrap();
    assert_eq!((danach.fraktionen[0].plaene.len(), danach.fraktionen[0].plaene[0].schritte.len(), danach.fraktionen[0].plaene[0].schritte[0].fertig), (2, 3, true));
    // Was die App für ein Projekt schreibt, liest sie unverändert zurück.
    let zurueck = tmp.path().join("zurueck");
    for (n, t) in crate::kampagnentexte::texte(std::slice::from_ref(&danach), &Default::default(), &r) {
        schreibe(&zurueck, n.split_once('/').unwrap().1, &t);
    }
    let v = lies(&zurueck, &um).unwrap().vorschau(&danach);
    assert!(v.geht && v.zeilen.iter().all(|z| z.id == "kennung"), "{:?} {:?}", v.zeilen, v.maengel);
}

const KARTE: &str = "
karte: { name: Bienenland, bild: bilder/land.png, breite_km: 300, ortszeichen: { hafen: bilder/hafen.png }, status: vorschlag }
besitzer:
  - { kennung: imker-hof, name: Imkerhof, farbe: '#AA8800', wappen: bilder/hof.png, fraktion: imker, status: bestaetigt }
  - { kennung: wespen, name: Wespen, farbe: rot, name_spieler: '?', wappen_spieler: bilder/frage.png, status: bestaetigt }
provinzen:
  - { kennung: wiese, name: Wiese, besitzer: imker-hof, nachbarn: [wald], landschaft: flach, bedeutung: Honig, umriss: [[[0, 0], [50, 0], [50.5, 40]]], sichtbar: alle, notiz_spielleitung: Dünger, status: bestaetigt }
  - { kennung: wald, name: Wald, besitzer: niemand-da, umriss: [[[0, 0], [150, 0], [50, 40]]], status: bestaetigt }
orte:
  - { kennung: steg, name: Steg, art: hafen, provinz: wiese, einwohner: 0, stichpunkte: [Ein Brett, Viel Wasser], wikiartikel: Imkerei, x: 12.5, y: 40, sichtbar: alle, status: bestaetigt }
  - { kennung: nirgends, name: Nirgends, status: bestaetigt }
pins:
  - { charakter: Hanne, ort: steg, bild: bilder/hanne.png, status: bestaetigt }
  - { charakter: Otto, ort: steg, status: bestaetigt }
";

#[test]
fn eine_karte_kommt_an_ihre_stellen_und_nur_einmal() {
    let tmp = tempfile::tempdir().unwrap();
    let o = tmp.path().join("Rueckgabe");
    std::fs::create_dir_all(&o).unwrap();
    for (n, t) in [("fraktionen.yaml", FRAKTIONEN), ("karte.yaml", KARTE), ("bilder/land.png", "x"), ("bilder/hafen.png", "x"), ("bilder/hof.png", "x"), ("bilder/frage.png", "x"), ("bilder/hanne.png", "x")] {
        schreibe(&o, n, t);
    }
    let r = garten();
    let um = Umfeld { regeln: &r, artikel: &|kennung, _| (kennung == "Imkerei" || kennung == "imkerei").then(|| "welt/imkerei".into()) };
    let mut leer = Kampagne::neu("Leer");
    leer.heute = "3. Mai".into();
    let l = lies(&o, &um).unwrap();
    let v = l.vorschau(&leer);
    assert!(v.geht, "{:?}", v.maengel);
    for m in ["niemand-da", "keine Farbe", "keine Fläche", "Nirgends"] {
        assert!(v.maengel.iter().any(|x| x.contains(m)), "{m}: {:?}", v.maengel);
    }
    assert!(v.uebrig.is_empty(), "{:?}", v.uebrig);
    let alle: Vec<String> = v.zeilen.iter().map(|z| z.id.clone()).collect();
    let k = l.uebernimm(&leer, &alle, &ohne_dateien).unwrap();
    let x = &k.karten[0];
    assert_eq!((k.karten.len(), x.name.as_str(), x.breite_km, x.offen, x.bild.is_empty(), x.ortszeichen.len()), (1, "Bienenland", 300, false, false, 1));
    assert_eq!((x.kartenbesitzer.len(), x.provinzen.len(), x.orte.len(), x.pins.len(), x.wechsel.len()), (2, 2, 1, 2, 0));
    assert_eq!((x.kartenbesitzer[0].farbe.as_str(), x.kartenbesitzer[0].fraktion.as_str(), x.kartenbesitzer[0].unbekannt, x.kartenbesitzer[1].unbekannt), ("#aa8800", k.fraktionen[0].id.as_str(), false, true));
    let wiese = &x.provinzen[0];
    assert_eq!((wiese.besitzer.as_str(), wiese.umriss[0].as_str(), wiese.offen, wiese.notiz.as_str()), (x.kartenbesitzer[0].id.as_str(), "0,0 5000,0 5050,4000", true, "Dünger"));
    assert!(!x.provinzen[1].offen, "ohne Angabe bleibt alles verdeckt");
    let steg = &x.orte[0];
    assert_eq!((steg.x, steg.y, steg.einwohner, steg.artikel.as_str(), steg.stichpunkte.as_str(), steg.offen), (1250, 4000, 0, "welt/imkerei", "Ein Brett\nViel Wasser", true));
    // Zwei Figuren am selben Ort stehen nebeneinander und verdeckt.
    assert!((x.pins[0].x, x.pins[0].y) != (x.pins[1].x, x.pins[1].y) && !x.pins[0].offen);

    // Ist die Zeile eines unbekannten Besitzers nicht angehakt, bleibt er trotzdem unbekannt.
    for nur in ["provinz-", "wappen-besitzer-"] {
        let k = l.uebernimm(&leer, &alle.iter().filter(|z| z.starts_with(nur)).cloned().collect::<Vec<_>>(), &ohne_dateien).unwrap();
        for b in &k.karten[0].kartenbesitzer {
            assert_eq!(b.unbekannt, b.name == x.kartenbesitzer[1].name, "{nur}: {}", b.name);
        }
    }

    // Dieselbe noch einmal: nur Bilder, von denen die App nicht weiß, ob es dieselben sind. Doppelt ist nichts.
    let v = l.vorschau(&k);
    assert!(v.zeilen.iter().all(|z| !z.an && (z.id.contains("bild") || z.id.contains("wappen") || z.id.contains("zeichen"))), "{:?}", v.zeilen);
    let nochmal = l.uebernimm(&k, &alle, &ohne_dateien).unwrap();
    assert_eq!(nochmal.karten, k.karten);

    // Im Spiel ändert sich etwas. Die Vorschau zeigt es und hakt nichts an.
    let mut gespielt = k.clone();
    gespielt.karten[0].provinzen[0].besitzer = k.karten[0].kartenbesitzer[1].id.clone();
    gespielt.karten[0].pins[0].x = 9000;
    let v = l.vorschau(&gespielt);
    let z = v.zeilen.iter().find(|z| z.id == "provinz-wiese").unwrap();
    assert!(!z.an && z.vorher.contains("Besitzer: Wespen") && z.nachher.contains("Besitzer: Imkerhof"), "{z:?}");
    assert!(v.zeilen.iter().any(|z| z.id == "pin-hanne" && !z.an && z.vorher.contains("90 %")));
    let zurueck = l.uebernimm(&gespielt, &["provinz-wiese".into()], &ohne_dateien).unwrap();
    assert_eq!((zurueck.karten[0].wechsel.len(), zurueck.karten[0].wechsel[0].tag.as_str()), (1, "3. Mai"), "auch das Einlesen notiert den Wechsel");

    // Was in den Kampagnen-Texten steht, liest die App wieder ein und findet nichts Neues.
    let texte = crate::kampagnentexte::texte(std::slice::from_ref(&zurueck), &Default::default(), &r);
    let (_, text) = texte.iter().find(|(p, _)| p.ends_with("/karte.yaml")).unwrap();
    assert!(text.contains("besitzerwechsel") && text.contains("3. Mai") && text.contains("Wespen"), "{text}");
    schreibe(&o, "karte.yaml", text);
    let v = lies(&o, &um).unwrap().vorschau(&zurueck);
    assert!(v.zeilen.iter().all(|z| z.gruppe != "Karte"), "{:?}", v.zeilen);
    assert!(v.uebrig.iter().all(|u| u.feld.is_empty()), "{:?}", v.uebrig);
}

/// Nur von Hand: liest eine eigene Lieferung von der Platte in eine leere
/// Kampagne und nennt nur Zahlen. Geschrieben wird nichts.
#[test]
#[ignore = "braucht eine eigene Lieferung"]
fn eigene_lieferung() {
    let ordner = std::path::PathBuf::from(std::env::var("KAISERREICH_LIEFERUNG").unwrap());
    let r = garten();
    let um = Umfeld { regeln: &r, artikel: &|_, _| None };
    let l = lies(&ordner, &um).unwrap();
    let leer = Kampagne::neu("Probe");
    let v = l.vorschau(&leer);
    let alle: Vec<String> = v.zeilen.iter().map(|z| z.id.clone()).collect();
    let k = l.uebernimm(&leer, &alle, &ohne_dateien).unwrap();
    let f = &k.fraktionen;
    let plaene: Vec<_> = f.iter().flat_map(|f| &f.plaene).collect();
    println!("Fraktionen {}, mit Lage {}, Wissen {}, Ressourcen {}, davon mit Zahl {}", f.len(), f.iter().filter(|f| !f.kurzlage.is_empty()).count(), f.iter().map(|f| f.wissen.len()).sum::<usize>(), f.iter().map(|f| f.ressourcen.len()).sum::<usize>(), f.iter().flat_map(|f| &f.ressourcen).filter(|r| r.zahl.is_some()).count());
    println!("Beweise {}, Pläne {}, laufend {}, Schritte {}, Vertreter {}, mit Bild {}, ohne Fraktion {}, Termine {}, Tag gesetzt {}", f.iter().flat_map(|f| &f.wissen).filter(|w| w.stufe == "beweise").count(), plaene.len(), plaene.iter().filter(|p| p.stand == "laeuft").count(), plaene.iter().map(|p| p.schritte.len()).sum::<usize>(), f.iter().map(|f| f.vertretung.len()).sum::<usize>(), f.iter().flat_map(|f| &f.vertretung).filter(|v| !v.bild.is_empty()).count(), k.figuren.len(), k.termine.len(), !k.heute.is_empty());
    println!("Aufgedeckte Figuren {}, Mängel {:#?}", f.iter().flat_map(|f| &f.vertretung).chain(&k.figuren).filter(|v| !(v.name_sicht.is_empty() && v.bild_sicht.is_empty() && v.rolle_sicht.is_empty())).count(), v.maengel);
    for x in &k.karten {
        println!("Karte: Bild {}, Provinzen {}, mit Besitzer {}, mit Umriss {}, Orte {}, Figuren {}, Besitzer {}, Zeichen {}, mit Wappen {}, offen {}", !x.bild.is_empty(), x.provinzen.len(), x.provinzen.iter().filter(|p| !p.besitzer.is_empty()).count(), x.provinzen.iter().filter(|p| !p.umriss.is_empty()).count(), x.orte.len(), x.pins.len(), x.kartenbesitzer.len(), x.ortszeichen.len(), x.kartenbesitzer.iter().filter(|b| !b.wappen.is_empty()).count(), x.provinzen.iter().filter(|p| p.offen).count());
        if let Ok(ziel) = std::env::var("KAISERREICH_LIEFERUNG_ZIEL") {
            std::fs::write(ziel, serde_json::to_string(x).unwrap()).unwrap();
        }
    }
    println!("Nicht übernommen: {:?}", v.uebrig.iter().map(|u| format!("{} {}", u.datei, u.feld)).collect::<Vec<_>>());
    let nochmal = l.vorschau(&k);
    println!("Zweites Mal: {} Posten, davon ohne Dateien {}", nochmal.zeilen.len(), nochmal.zeilen.iter().filter(|z| !z.id.contains("bild") && !z.id.contains("wappen")).count());
}
