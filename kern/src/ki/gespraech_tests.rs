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

fn lege(o: &Kiordner) -> (Kennung, Gespraechsfigur) {
    lege_aus(o, &datei())
}

fn lege_aus(o: &Kiordner, inhalt: &[u8]) -> (Kennung, Gespraechsfigur) {
    let g = lies_datei(inhalt).unwrap();
    let bilder = g.bilder.into_iter().map(|(n, b)| (n, ("png", b))).collect();
    setze(o, g.figur, &bilder).unwrap()
}

fn austausch(frage: &str) -> Austausch {
    Austausch { id: Kennung::neu(), wann: Timestamp::UNIX_EPOCH, frage: frage.into(), antwort: format!("Antwort auf {frage}"), lage: "fertig".into(), belegt: true, wiki: false, kosten: 5, urteil: String::new(), liest: String::new() }
}

fn antwort(text: &str) -> Antwort {
    Antwort { text: text.into(), ende: Ende::Fertig, modell: "m".into(), grund: None, verbrauch: Verbrauch::default() }
}

#[test]
fn die_figur_kommt_aus_einer_datei_und_ersetzt_die_alte() {
    let (_t, o) = ordner();
    assert!(figuren(&o).unwrap().alle.is_empty(), "mit der App kommt keine");
    let (id, f) = lege(&o);
    assert_eq!(figur(&o, &id).unwrap().unwrap(), f);
    assert_eq!(f.bilder["grundbild"], f.bilder["fertig"], "ein Bild für zwei Lagen liegt nur einmal da");
    let zahl = || std::fs::read_dir(bilderordner(&o)).unwrap().count();
    assert_eq!(zahl(), 2);
    assert_eq!(lege(&o).0, id, "derselbe Name ist dieselbe Figur");
    assert_eq!((zahl(), figuren(&o).unwrap().alle.len()), (2, 1), "die alten Bilder sind weg");
    let f = aendere(&o, &id, Some(" Kiri "), Some("Neu."), Some("claude-haiku-5-5"), None).unwrap();
    assert_eq!((f.name.as_str(), f.profil.as_str(), f.bilder.len()), ("Kiri", "Neu.", 3));
    assert!(aendere(&o, &id, None, None, Some("erfunden"), None).is_err() && aendere(&o, &id, Some(" "), None, None, None).is_err());
    assert!(aendere(&o, &id, None, None, None, Some("halb")).is_err());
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
    let (figur, f) = lege(&o);
    let (a, b) = (Kennung::parse("hafenfest").unwrap(), Kennung::parse("leuchtturm").unwrap());
    setze_blatt(&o, &figur, &a, " Sitzt am Steg. ").unwrap();
    let da = merke(&o, &figur, &a, austausch("Wer ist da?")).unwrap();
    assert_eq!((da.text.as_str(), da.gespraech.len()), ("Sitzt am Steg.", 1));
    assert_eq!(blatt(&o, &figur, &b).unwrap(), Blatt::default());
    let id = da.gespraech[0].id.to_string();
    assert_eq!(beurteile(&o, &figur, &a, &id, "gut").unwrap().gespraech[0].urteil, "gut");
    assert!(beurteile(&o, &figur, &a, &id, "na ja").is_err() && beurteile(&o, &figur, &b, &id, "gut").is_err());
    let dort = plane(&f, &blatt(&o, &figur, &b).unwrap(), vec![], None, "Und hier?").unwrap().text;
    assert!(!dort.contains("Steg") && !dort.contains("Wer ist da?"));
    let hier = plane(&f, &blatt(&o, &figur, &a).unwrap(), vec![], None, "Und hier?").unwrap().text;
    assert!(hier.contains("Steg") && hier.contains("Antwort auf Wer ist da?"));
    assert_eq!(vergiss(&o, &figur, &a).unwrap(), Blatt { format: 1, text: "Sitzt am Steg.".into(), ..Default::default() });
    for i in 0..VERLAUF + 5 {
        merke(&o, &figur, &a, austausch(&i.to_string())).unwrap();
    }
    let voll = blatt(&o, &figur, &a).unwrap().gespraech;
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
    let (id, f) = lege(&o);
    let k = Kennung::parse("hafenfest").unwrap();
    waehle(&o, &k, Some(&id)).unwrap();
    setze_blatt(&o, &id, &k, "Quastenflosser").unwrap();
    merke(&o, &id, &k, austausch("Quastenflosser?")).unwrap();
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

/// Z1, Z4, Z5: Wer nur Gespieltes liest, erzählt, kennt kein Wiki und nichts von früher, als er alles las.
#[test]
fn wer_nur_gespieltes_liest_weiss_sonst_nichts() {
    let text = FIGUR.replace("\"format\":1", "\"format\":2").replace("\"name\"", "\"liest\":\"gespielt\",\"name\"");
    let roh = |t: &str| packe(&[("figur.json", t.as_bytes()), ("kira.png", b"a"), ("nass.png", b"b")]);
    assert!(lies_datei(&roh(&text.replace("\"format\":2", "\"format\":1"))).is_err(), "eine ältere App soll sie nicht für offen halten");
    let (_t, o) = ordner();
    let (id, f) = lege_aus(&o, &roh(&text));
    let b = Blatt { gespraech: vec![austausch("Altgeheimnis"), Austausch { liest: GESPIELT.into(), ..austausch("Neulich") }], gemerkt: vec![austausch("Altgemerkt")], ..Default::default() };
    let wiki = unterlagen(&[("w.md".to_string(), "WIKITEXT".to_string())].into());
    let a = plane(&f, &b, erlebtes(&[Erlebtes { titel: "Die Flut".into(), text: "Der Steg brach.".into(), ..Default::default() }]), Some(wiki), "Wie war das?").unwrap();
    let alles = format!("{a:?}");
    assert!(alles.contains("Der Steg brach.") && alles.contains("Neulich") && alles.contains("Ich-Form"));
    assert!(!["Altgeheimnis", "Altgemerkt", "WIKITEXT", "Wiki", "Unterlage der"].iter().any(|t| alles.contains(t)), "{alles}");
    // Dieselbe Figur aus einer Datei, die nichts dazu sagt, liest nicht plötzlich alles.
    let (wieder, f) = lege(&o);
    assert_eq!((wieder, f.liest.as_str()), (id.clone(), GESPIELT));
    assert!(lies::<Gespraechsfigur>(&figurdatei(&o, &id)).is_err(), "eine ältere App liest sie nicht und zeigt ihr darum auch nicht alles");
    assert_eq!(aendere(&o, &id, None, None, None, Some("")).unwrap().liest, "");
    assert!(lies::<Gespraechsfigur>(&figurdatei(&o, &id)).is_ok());
}

/// Z6: Gemerktes geht auch nach zweihundert Fragen mit, und höchstens dreißig.
#[test]
fn gemerktes_bleibt() {
    let (_t, o) = ordner();
    let (id, f) = lege(&o);
    let k = Kennung::parse("hafenfest").unwrap();
    let erste = merke(&o, &id, &k, austausch("Erste")).unwrap().gespraech[0].id.to_string();
    behalte(&o, &id, &k, &erste, true).unwrap();
    assert_eq!(behalte(&o, &id, &k, &erste, true).unwrap().gemerkt.len(), 1);
    for i in 0..VERLAUF {
        merke(&o, &id, &k, austausch(&i.to_string())).unwrap();
    }
    let b = vergiss(&o, &id, &k).unwrap();
    assert!(plane(&f, &b, vec![], None, "Und?").unwrap().text.contains("Antwort auf Erste"));
    assert!(behalte(&o, &id, &k, "fehlt", true).is_err());
    for i in 1..GEMERKT {
        let a = merke(&o, &id, &k, austausch(&i.to_string())).unwrap().gespraech.pop().unwrap();
        behalte(&o, &id, &k, a.id.als_str(), true).unwrap();
    }
    let zu_viel = merke(&o, &id, &k, austausch("x")).unwrap().gespraech.pop().unwrap();
    assert!(behalte(&o, &id, &k, zu_viel.id.als_str(), true).is_err());
    assert_eq!(behalte(&o, &id, &k, &erste, false).unwrap().gemerkt.len(), GEMERKT - 1);
}

#[test]
fn aelteres_geht_nur_mit_tag_und_ueberschrift_mit() {
    let abend = |titel: &str, n: usize| Erlebtes { titel: titel.into(), tag: "3. Honigmond".into(), text: "ä".repeat(n), ..Default::default() };
    let m = erlebtes(&[abend("Uralt", 5), abend("Alt", GANZ), abend("Neu", 10)]);
    assert_eq!(m.iter().map(|m| (m.titel.as_str(), m.absaetze[0].text.starts_with('ä'))).collect::<Vec<_>>(), [("Uralt", false), ("Alt", false), ("Neu", true)]);
    assert_eq!(m[0].angaben, ["3. Honigmond"]);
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

/// So sehen die Dateien der KI-Profile aus: kein `bilder`, und `profil` ist eine Kennung.
const PROFILFIGUR: &str = r##"{"format":1,"profil":"wiki-lektor","name":"Tinka","persoenlichkeit":"Ein Dachs, der alles sortiert.","sprachstil":"Kurz und trocken.","tonfall":"herzlich","farbe":"#336699","sprueche":{"begruessung":["Ah."],"gestartet":["Ich grabe."],"widerspruch":["Oha."]}}"##;

fn profildatei() -> Vec<u8> {
    packe(&[("figur.json", PROFILFIGUR.as_bytes()), ("grundbild.png", b"a"), ("gestartet.png", b"b"), ("widerspruch.png", b"c"), ("hintergrund.jpg", b"d")])
}

/// F2, F3: Die Datei eines KI-Profils geht unverändert, und die Figur redet, wie es dort steht.
#[test]
fn die_datei_eines_profils_wird_uebersetzt() {
    let (_t, o) = ordner();
    let (_, f) = lege_aus(&o, &profildatei());
    assert_eq!((f.name.as_str(), f.farbe.as_deref()), ("Tinka", Some("#336699")));
    assert_eq!(f.sprueche["begruessung"], ["Ah."]);
    assert_eq!(f.bilder.keys().collect::<Vec<_>>(), ["gestartet", "grundbild", "widerspruch"]);
    let a = plane(&f, &Blatt::default(), vec![], None, "Was läuft?").unwrap();
    assert!(["Ein Dachs, der alles sortiert.", "So sprichst du: Kurz und trocken.", "Tonfall ist herzlich"].iter().all(|t| a.text.contains(t)));
    assert!(!a.text.contains("wiki-lektor"));
    // Ohne Grundbild gilt ein anderes, ganz ohne Bild geht es nicht.
    let ohne = lies_datei(&packe(&[("figur.json", PROFILFIGUR.as_bytes()), ("gestartet.png", b"b")])).unwrap();
    assert_eq!(ohne.figur.bilder["grundbild"], "gestartet");
    assert!(lies_datei(&packe(&[("figur.json", PROFILFIGUR.as_bytes())])).is_err());
}

/// F1, F5, F6, F7.
#[test]
fn jede_kampagne_waehlt_ihre_figur() {
    let (_t, o) = ordner();
    let ((kira, _), (tinka, _)) = (lege(&o), lege_aus(&o, &profildatei()));
    let (a, b) = (Kennung::parse("hafenfest").unwrap(), Kennung::parse("leuchtturm").unwrap());
    assert_eq!((gewaehlt(&o, &a).unwrap(), gewaehlt(&o, &b).unwrap()), (None, None));
    waehle(&o, &a, Some(&kira)).unwrap();
    waehle(&o, &b, Some(&tinka)).unwrap();
    assert_eq!((gewaehlt(&o, &a).unwrap().unwrap(), gewaehlt(&o, &b).unwrap().unwrap()), (kira.clone(), tinka.clone()));
    setze_blatt(&o, &kira, &a, "Sitzt am Steg.").unwrap();
    merke(&o, &kira, &a, austausch("Wer ist da?")).unwrap();
    let vorher = blatt(&o, &kira, &a).unwrap();
    waehle(&o, &a, Some(&tinka)).unwrap();
    merke(&o, &tinka, &a, austausch("Und du?")).unwrap();
    assert_eq!(blatt(&o, &tinka, &a).unwrap().gespraech.len(), 1);
    assert_eq!((blatt(&o, &tinka, &b).unwrap(), blatt(&o, &kira, &b).unwrap()), (Blatt::default(), Blatt::default()));
    waehle(&o, &a, None).unwrap();
    assert_eq!(gewaehlt(&o, &a).unwrap(), None);
    waehle(&o, &a, Some(&kira)).unwrap();
    assert_eq!(blatt(&o, &kira, &a).unwrap(), vorher, "zurückgewechselt ist alles wieder da");

    assert!(verwendet(&o, &tinka, &a).unwrap() && verwendet(&o, &tinka, &b).unwrap() && !verwendet(&o, &kira, &b).unwrap());
    loesche(&o, &tinka).unwrap();
    assert_eq!((gewaehlt(&o, &b).unwrap(), figur(&o, &tinka).unwrap(), blatt(&o, &tinka, &a).unwrap()), (None, None, Blatt::default()));
    assert!(loesche(&o, &tinka).is_err() && waehle(&o, &a, Some(&tinka)).is_err() && merke(&o, &tinka, &a, austausch("Hallo?")).is_err());
    assert_eq!((gewaehlt(&o, &a).unwrap(), blatt(&o, &kira, &a).unwrap()), (Some(kira), vorher));
    assert_eq!(std::fs::read_dir(bilderordner(&o)).unwrap().count(), 2, "nur ihre eigenen Bilder sind weg");
}

/// F4: Was 0.6.24 abgelegt hat, steht nach dem Update unverändert da.
#[test]
fn die_figur_aus_0_6_24_bleibt_wo_sie_war() {
    let (_t, o) = ordner();
    let (a, b) = (Kennung::parse("hafenfest").unwrap(), Kennung::parse("leuchtturm").unwrap());
    let alt = Gespraechsfigur { format: 1, name: "Kira".into(), profil: "Möwe".into(), modell: "claude-haiku-5-5".into(), ..Default::default() };
    let dort = Blatt { format: 1, text: "Sitzt am Steg.".into(), gespraech: vec![austausch("Wer ist da?")], ..Default::default() };
    o.schreibe(&wurzel(&o).join("figur.json"), &alt).unwrap();
    o.schreibe(&wurzel(&o).join("blaetter").join("hafenfest.json"), &dort).unwrap();
    let id = gewaehlt(&o, &a).unwrap().unwrap();
    assert_eq!((figur(&o, &id).unwrap().unwrap(), blatt(&o, &id, &a).unwrap()), (alt, dort.clone()));
    assert_eq!(gewaehlt(&o, &b).unwrap(), None, "andere Kampagnen beginnen ohne Figur");
    let (neue, _) = lege_aus(&o, &profildatei());
    waehle(&o, &a, Some(&neue)).unwrap();
    setze_blatt(&o, &neue, &a, "Gräbt.").unwrap();
    waehle(&o, &a, Some(&id)).unwrap();
    assert_eq!(blatt(&o, &id, &a).unwrap(), dort);
    // Auch nach dem Vergessen bleibt sie in ihrer Kampagne.
    vergiss(&o, &id, &a).unwrap();
    assert_eq!(lege(&o).0, id, "ihre neue Datei ersetzt sie an ihrer Stelle");
    assert!(wurzel(&o).join("figur.json").exists());
    loesche(&o, &id).unwrap();
    assert!(!wurzel(&o).join("blaetter").join("hafenfest.json").exists() && blatt(&o, &neue, &a).unwrap().text == "Gräbt.");
}

#[test]
fn eine_kaputte_figur_stoert_die_anderen_nicht() {
    let (_t, o) = ordner();
    lege(&o);
    std::fs::write(wurzel(&o).join("figur.json"), "{").unwrap();
    let f = figuren(&o).unwrap();
    assert_eq!((f.alle.len(), f.unlesbar), (1, 1));
}
