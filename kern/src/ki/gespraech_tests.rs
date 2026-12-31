//! Alles erfunden: eine Möwe, die sich über einen Hafen lustig macht.

use std::io::Write;

use super::*;
use crate::datenordner::Datenordner;
use crate::ki::Verbrauch;

const FIGUR: &str = r##"{"format":1,"name":"Kira","profil":"Eine Möwe, die alles gesehen hat.","sprueche":{"begruessung":["Na?"]},"wann":{"sturm":"Es geht um den großen Sturm","schaut_ins_wiki":""},"bilder":{"grundbild":"kira.png","sturm":"nass.png","fertig":"kira.png"}}"##;

fn packe(eintraege: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, inhalt) in eintraege {
        z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(inhalt).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn datei() -> Vec<u8> {
    packe(&[("figur.json", FIGUR.as_bytes()), ("kira.png", b"a"), ("nass.png", b"b"), ("blatt.md", "Sitzt am Steg.".as_bytes())])
}

fn ordner() -> (tempfile::TempDir, Kiordner) {
    let t = tempfile::tempdir().unwrap();
    let o = Kiordner::neu(&Datenordner::neu(t.path().join("Daten"))).unwrap();
    (t, o)
}

fn lege(o: &Kiordner) -> Gespraechsfigur {
    let g = lies_datei(&datei()).unwrap();
    let bilder = g.bilder.into_iter().map(|(n, b)| (n, ("png", b))).collect();
    setze(o, g.figur, &bilder).unwrap()
}

fn austausch(frage: &str) -> Austausch {
    Austausch { id: Kennung::neu(), wann: Timestamp::UNIX_EPOCH, frage: frage.into(), antwort: format!("Antwort auf {frage}"), lage: "fertig".into(), belegt: true, wiki: false, kosten: 5, urteil: String::new() }
}

fn antwort(text: &str) -> Antwort {
    Antwort { text: text.into(), ende: Ende::Fertig, modell: "m".into(), grund: None, verbrauch: Verbrauch::default() }
}

#[test]
fn die_figur_kommt_aus_einer_datei_und_ersetzt_die_alte() {
    let (_t, o) = ordner();
    assert_eq!(figur(&o).unwrap(), None, "mit der App kommt keine");
    let f = lege(&o);
    assert_eq!(figur(&o).unwrap().unwrap(), f);
    assert_eq!(f.bilder["grundbild"], f.bilder["fertig"], "ein Bild für zwei Lagen liegt nur einmal da");
    let zahl = || std::fs::read_dir(bilderordner(&o)).unwrap().count();
    assert_eq!(zahl(), 2);
    lege(&o);
    assert_eq!(zahl(), 2, "die alten Bilder sind weg");
    let f = aendere(&o, " Kiri ", "Neu.", "claude-haiku-5-5").unwrap();
    assert_eq!((f.name.as_str(), f.profil.as_str(), f.bilder.len()), ("Kiri", "Neu.", 3));
    assert!(aendere(&o, "Kiri", "Neu.", "erfunden").is_err() && aendere(&o, " ", "", "claude-haiku-5-5").is_err());
}

#[test]
fn was_nicht_passt_wird_abgewiesen() {
    for falsch in [
        b"kein Archiv".to_vec(),
        packe(&[("kira.png", b"a")]),
        packe(&[("figur.json", FIGUR.as_bytes()), ("kira.png", b"a")]),
        packe(&[("figur.json", FIGUR.as_bytes()), ("kira.png", b"a"), ("nass.png", b"b"), ("../boese.png", b"c")]),
        packe(&[("figur.json", FIGUR.replace("\"format\":1", "\"format\":2").as_bytes()), ("kira.png", b"a"), ("nass.png", b"b")]),
        packe(&[("figur.json", FIGUR.replace("grundbild", "anderes").as_bytes()), ("kira.png", b"a"), ("nass.png", b"b")]),
    ] {
        assert!(lies_datei(&falsch).is_err());
    }
}

/// O3: Das Profil gilt überall, das Blatt und das Gespräch nur in ihrer Kampagne.
#[test]
fn jede_kampagne_hat_ihr_eigenes_blatt_und_gespraech() {
    let (_t, o) = ordner();
    let f = lege(&o);
    let (a, b) = (Kennung::parse("hafenfest").unwrap(), Kennung::parse("leuchtturm").unwrap());
    setze_blatt(&o, &a, " Sitzt am Steg. ").unwrap();
    let da = merke(&o, &a, austausch("Wer ist da?")).unwrap();
    assert_eq!((da.text.as_str(), da.gespraech.len()), ("Sitzt am Steg.", 1));
    assert_eq!(blatt(&o, &b).unwrap(), Blatt::default());
    let id = da.gespraech[0].id.to_string();
    assert_eq!(beurteile(&o, &a, &id, "gut").unwrap().gespraech[0].urteil, "gut");
    assert!(beurteile(&o, &a, &id, "na ja").is_err() && beurteile(&o, &b, &id, "gut").is_err());
    let dort = plane(&f, &blatt(&o, &b).unwrap(), vec![], None, "Und hier?").unwrap().text;
    assert!(!dort.contains("Steg") && !dort.contains("Wer ist da?"));
    let hier = plane(&f, &blatt(&o, &a).unwrap(), vec![], None, "Und hier?").unwrap().text;
    assert!(hier.contains("Steg") && hier.contains("Antwort auf Wer ist da?"));
    assert_eq!(vergiss(&o, &a).unwrap(), Blatt { format: 1, text: "Sitzt am Steg.".into(), ..Default::default() });
    for i in 0..VERLAUF + 5 {
        merke(&o, &a, austausch(&i.to_string())).unwrap();
    }
    let voll = blatt(&o, &a).unwrap().gespraech;
    assert_eq!((voll.len(), voll[0].frage.as_str()), (VERLAUF, "5"));
}

/// O1: Nichts von ihr kommt ins Paket, ins Archiv oder in die Cloud eines Spielers.
#[test]
fn nichts_davon_geht_an_spieler() {
    use crate::cloud::Wer;
    use crate::spielerpaket::tests::{JETZT, auspacken, welt};
    let w = welt();
    let teile = || w.daten.plane_spielerarchiv(JETZT, &Default::default()).unwrap().teile.into_iter().map(|t| (t.id, t.pfad)).collect::<Vec<_>>();
    let cloud = || serde_json::to_string(&w.daten.cloudstand(&Wer::Spieler(w.konto.clone()), &Default::default()).unwrap()).unwrap();
    let vorher = (teile(), cloud());
    let o = Kiordner::neu(&w.daten).unwrap();
    let f = lege(&o);
    let k = Kennung::parse("hafenfest").unwrap();
    setze_blatt(&o, &k, "Quastenflosser").unwrap();
    merke(&o, &k, austausch("Quastenflosser?")).unwrap();
    let paket = w.daten.erstelle_spielerpaket(&w.konto, &w._tmp.path().join("Pakete"), true, JETZT).unwrap();
    for (name, inhalt) in auspacken(&w, &paket.datei) {
        let alles = format!("{name}\n{}", String::from_utf8_lossy(&inhalt));
        for verboten in ["Quastenflosser", "gespraech", "Kira", f.bilder["grundbild"].as_str()] {
            assert!(!alles.contains(verboten), "„{verboten}“ steht in {name}");
        }
    }
    assert_eq!((teile(), cloud()), vorher);
}

/// Die echte Figur liegt nicht im Repository. `KAISERREICH_GESPRAECHSFIGUR` zeigt auf ihre Datei.
#[test]
#[ignore]
fn die_echte_figurdatei_laesst_sich_einlesen() {
    let Ok(pfad) = std::env::var("KAISERREICH_GESPRAECHSFIGUR") else { return };
    let g = lies_datei(&std::fs::read(pfad).unwrap()).unwrap();
    println!("{} Bilder, {} Lagen mit Bild, {} Sprüche, Blatt {}", g.bilder.len(), g.figur.bilder.len(), g.figur.sprueche.values().flatten().count(), g.blatt.is_some());
}

#[test]
fn der_auftrag_traegt_unterlagen_nur_als_material() {
    let f = lies_datei(&datei()).unwrap().figur;
    let texte: BTreeMap<String, String> = [("Hafenfest/quests.yaml".to_string(), "GEHEIMTEXT".to_string()), ("Hafenfest/leer.md".into(), " ".into())].into();
    let a = plane(&f, &Blatt::default(), unterlagen(&texte), None, "Was läuft?").unwrap();
    assert_eq!((a.material.len(), a.material[0].titel.as_str(), a.modell.as_str(), a.merken), (1, "quests.yaml", "claude-sonnet-5-6", true));
    assert!(!a.anweisung.contains("Kira") && !a.anweisung.contains("GEHEIMTEXT") && !a.text.contains("GEHEIMTEXT"));
    assert!(a.text.contains("Ins Wiki siehst du diesmal nicht"), "nur auf ausdrücklichen Wunsch");
    let mit = plane(&f, &Blatt::default(), vec![], Some(unterlagen(&texte)), "Was läuft?").unwrap();
    assert!(mit.text.contains("ausdrücklich auch ins Wiki") && mit.material.len() == 1);
    // Claude wählt nur, wozu dasteht, wann es gilt.
    assert_eq!(a.form.unwrap().schema["properties"]["lage"]["enum"], json!(["fertig", "nichts_gefunden", "sturm"]));
    assert!(plane(&f, &Blatt::default(), vec![], None, "  ").is_err());
    assert!(plane(&f, &Blatt::default(), vec![], None, &"x".repeat(FRAGE + 1)).is_err());
}

/// O2: Je Lage das passende Gesicht.
#[test]
fn die_antwort_waehlt_das_gesicht() {
    let f = lies_datei(&datei()).unwrap().figur;
    let lies = |t: &str| werte_aus(&f, &antwort(t));
    assert_eq!(lies(r#"{"antwort":" Windig. ","lage":"sturm","belegt":true}"#).unwrap(), ("Windig.".into(), "sturm".into(), true));
    assert_eq!(lies(r#"{"antwort":"Keine Ahnung.","lage":"fertig","belegt":false}"#).unwrap().1, "nichts_gefunden");
    assert_eq!(lies(r#"{"antwort":"Ja.","lage":"erfunden","belegt":true}"#).unwrap().1, "fertig");
    assert!(lies(r#"{"antwort":" ","lage":"fertig","belegt":true}"#).is_err() && lies("Ja.").is_err());
    let zu_lang = Antwort { ende: Ende::Abgeschnitten, ..antwort("{}") };
    assert!(werte_aus(&f, &zu_lang).is_err());
}

#[test]
fn gesucht_wird_nach_den_namen_der_frage() {
    assert_eq!(suchwoerter("Schau bitte ins Wiki: Was weißt du über den Leuchtturm von Kap Möwe und die Möwe?"), ["Leuchtturm", "Möwe"]);
    assert!(suchwoerter("Und nun?").is_empty());
}
