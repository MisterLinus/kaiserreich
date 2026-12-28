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
