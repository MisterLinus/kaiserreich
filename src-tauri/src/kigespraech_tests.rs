//! Alles erfunden: eine Möwe an einem Hafen.

use std::io::{Cursor, Write};
use std::sync::atomic::Ordering;

use kaiserreich_kern::bogen::Schreiber;
use kaiserreich_kern::kampagne::Kampagne;
use kaiserreich_kern::karte::{Karte, Provinz};
use kaiserreich_kern::ki::kosten::Limits;
use kaiserreich_kern::ki::probe::Nachgestellt;
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::ki::{Antwort, Ende, Verbrauch};

use super::*;
use crate::kiauftraege::tests::{Aufbau, MUEHLE, WORT, beide};
use crate::sperre;

const FIGUR: &str = r#"{"format":1,"name":"Kira","profil":"Eine Möwe, die alles gesehen hat.","wann":{"sturm":"Es geht um den Sturm"},"bilder":{"grundbild":"kira.png"}}"#;

fn antwort(text: &str) -> Antwort {
    Antwort { text: text.into(), ende: Ende::Fertig, modell: "claude-sonnet-5-6".into(), grund: None, verbrauch: Verbrauch::default() }
}

/// Zwei Kampagnen und die Figurdatei.
fn richte_ein(a: &Aufbau) -> (String, String, std::path::PathBuf) {
    let daten = a.zustand.datenordner().unwrap();
    let ordner = Kampagnenordner::neu(&daten).unwrap();
    let lege = |name: &str, kurz: &str| {
        let provinz = Provinz { id: "p1".into(), name: "Uferland".into(), umriss: vec!["12.5,34.75 9,0".into()], ..Default::default() };
        let k = Kampagne { kurz: kurz.into(), karten: vec![Karte { id: "k1".into(), name: "Seenland".into(), provinzen: vec![provinz], ..Default::default() }], ..Kampagne::neu(name) };
        ordner.speichere(None, &k, Schreiber { wer: "spielleitung", geraet: "gleitung" }).unwrap().id.to_string()
    };
    let (hier, dort) = (lege("Hafenfest", "Nebelhorngeheimnis"), lege("Leuchtturm", "Turmgeheimnis"));
    let mut bild = Cursor::new(Vec::new());
    image::DynamicImage::new_rgba8(4, 4).write_to(&mut bild, image::ImageFormat::Png).unwrap();
    let pfad = daten.wurzel.parent().unwrap().join("kira.zip");
    let mut z = zip::ZipWriter::new(std::fs::File::create(&pfad).unwrap());
    for (name, inhalt) in [("figur.json", FIGUR.as_bytes()), ("kira.png", bild.get_ref()), ("blatt.md", b"Sitzt am Steg.")] {
        z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(inhalt).unwrap();
    }
    z.finish().unwrap();
    (hier, dort, pfad)
}

#[test]
fn eine_frage_liest_nur_ihre_kampagne_und_steht_im_kostenbuch() {
    for a in beide() {
        let (hier, dort, pfad) = richte_ein(&a);
        assert!(frage(&a.zustand, &a.t, &Nachgestellt::neu(), &hier, "gibtesnicht", "Was gibt es?", None).is_err(), "noch keine Figur");
        let s = lies_ein(&a.zustand, &a.t, &hier, &pfad).unwrap();
        let figur = s.figur.unwrap();
        assert_eq!((s.blatt.text.as_str(), figur.bilder.len(), s.auswahl.len()), ("Sitzt am Steg.", 1, 1));
        assert_eq!(s.auswahl[0].kampagnen, ["Hafenfest"]);
        let id = figur.id.to_string();
        assert_eq!(stand(&a.zustand, &a.t, &dort).unwrap().blatt.text, "", "das Blatt gilt nur hier");
        let welt = a.zustand.datenordner().unwrap();
        let vorher = std::fs::read_dir(welt.wurzel.join("kampagnen")).map(|d| d.count()).ok();

        let claude = Nachgestellt::mit_antworten(vec![antwort(r#"{"antwort":"Es stürmt.","lage":"sturm","belegt":true}"#)]);
        let (s, _) = frage(&a.zustand, &a.t, &claude, &hier, &id, " Was gibt es? ", None).unwrap();
        let da = &s.blatt.gespraech[0];
        assert_eq!((da.frage.as_str(), da.antwort.as_str(), da.lage.as_str(), da.wiki), ("Was gibt es?", "Es stürmt.", "sturm", false));
        assert_eq!((s.im_monat, a.t.kostenbuch().uebersicht_jetzt().unwrap().verbraucht), (da.kosten, da.kosten), "O4: zählt in die Monatsgrenze");
        let gesendet = format!("{:?}", claude.erhalten.lock().unwrap()[0]);
        assert!(gesendet.contains("Nebelhorngeheimnis") && gesendet.contains("Uferland") && gesendet.contains("Sitzt am Steg."));
        assert!(!gesendet.contains("Turmgeheimnis") && !gesendet.contains("34.75") && !gesendet.contains(WORT), "weder andere Kampagnen noch Umrisse noch das Wiki");
        assert_eq!(std::fs::read_dir(welt.wurzel.join("kampagnen")).map(|d| d.count()).ok(), vorher);
        assert!(!a.zustand.ki.laeuft_etwas(), "der Platz ist wieder frei");
    }
}

#[test]
fn ins_wiki_sieht_sie_nur_auf_wunsch() {
    for a in beide() {
        let (hier, _, pfad) = richte_ein(&a);
        let id = lies_ein(&a.zustand, &a.t, &hier, &pfad).unwrap().figur.unwrap().id.to_string();
        let claude = Nachgestellt::mit_antworten(vec![antwort(r#"{"antwort":"Seit 1190.","lage":"fertig","belegt":true}"#)]);
        let (s, _) = frage(&a.zustand, &a.t, &claude, &hier, &id, &format!("Schau ins Wiki: Was ist mit der Mühle {WORT}?"), Some(a.bereich.als_str())).unwrap();
        assert!(s.blatt.gespraech[0].wiki);
        let auftrag = &claude.erhalten.lock().unwrap()[0];
        assert!(auftrag.material.iter().any(|m| m.kennung == MUEHLE && m.absaetze[0].text.contains("1190")));
    }
}

#[test]
fn die_grenzen_gelten_auch_hier() {
    for a in beide() {
        let (hier, _, pfad) = richte_ein(&a);
        let id = lies_ein(&a.zustand, &a.t, &hier, &pfad).unwrap().figur.unwrap().id.to_string();
        a.t.kostenbuch().setze_limits(Limits { monat: 10, auftrag: 10 }).unwrap();
        let claude = Nachgestellt::neu();
        assert!(frage(&a.zustand, &a.t, &claude, &hier, &id, "Was gibt es?", None).is_err());
        assert_eq!(claude.gesendet.load(Ordering::SeqCst), 0, "nichts ging hinaus");
        assert!(stand(&a.zustand, &a.t, &hier).unwrap().blatt.gespraech.is_empty());
        let platz = a.zustand.ki.beginne_gespraech().unwrap();
        assert!(frage(&a.zustand, &a.t, &claude, &hier, &id, "Und jetzt?", None).unwrap_err().to_string().contains("letzte Frage"));
        drop(platz);
    }
}

/// O1: Für niemanden außer der Spielleitung, auch nicht in ihrer Spieleransicht.
#[test]
fn ausser_der_spielleitung_kommt_niemand_heran() {
    for a in beide() {
        let (hier, _, pfad) = richte_ein(&a);
        let id = lies_ein(&a.zustand, &a.t, &hier, &pfad).unwrap().figur.unwrap().id.to_string();
        *sperre(&a.zustand.betrachter) = Betrachter::Zuschauer;
        assert!(stand(&a.zustand, &a.t, &hier).is_err());
        assert!(lies_ein(&a.zustand, &a.t, &hier, &pfad).is_err());
        assert!(frage(&a.zustand, &a.t, &Nachgestellt::neu(), &hier, &id, "Was gibt es?", None).is_err());
        assert!(aendere(&a.zustand, &a.t, &hier, |o, k| gespraech::waehle(o, k, None)).is_err());
    }
}

/// F7: Erst wenn die betroffenen Kampagnen genannt sind, geht sie.
#[test]
fn geloescht_wird_erst_wenn_die_kampagnen_genannt_sind() {
    for a in beide() {
        let (hier, dort, pfad) = richte_ein(&a);
        let id = lies_ein(&a.zustand, &a.t, &hier, &pfad).unwrap().figur.unwrap().id;
        aendere(&a.zustand, &a.t, &dort, |o, k| gespraech::waehle(o, k, Some(&id))).unwrap();
        let weg = |genannt: &[&str]| loesche(&a.zustand, &a.t, &hier, id.als_str(), genannt.iter().map(|s| s.to_string()).collect());
        let grund = weg(&["Hafenfest"]).unwrap_err().to_string();
        assert!(grund.contains("Hafenfest, Leuchtturm"), "{grund}");
        assert!(weg(&[]).is_err());
        let s = weg(&["Leuchtturm", "Hafenfest"]).unwrap();
        assert!(s.figur.is_none() && s.auswahl.is_empty() && s.blatt.text.is_empty());
    }
}

/// Z1 bis Z3, TB13: Wer nur Gespieltes liest, bekommt beendete Abende und das
/// Tagebuch, keinen Abend doppelt und kein Wort aus der Planung.
#[test]
fn nur_gespieltes_geht_hinaus() {
    use kaiserreich_kern::bogen::{Bogen, Bogenordner, Bucheintrag, Buchfeld, Seite};
    use kaiserreich_kern::kampagne::{Ereignis, Platz, Quest, Sitzung, Werkzeug, Werkzeugzeile};
    for a in beide() {
        let (_, _, pfad) = richte_ein(&a);
        let daten = a.zustand.datenordner().unwrap();
        let schreiber = || Schreiber { wer: "spielleitung", geraet: "gleitung" };
        let boegen = Bogenordner::neu(&daten).unwrap();
        let b = boegen.speichere(None, &Bogen { besitzer: "konto00000001".into(), ..Bogen::neu("Alva") }, schreiber()).unwrap();
        let sitzung = |id: &str, nummer: i64, stand: &str| Sitzung {
            id: id.into(),
            nummer,
            stand: stand.into(),
            titel: format!("Titel{id}"),
            plan: format!("GEHEIM-Plan-{id}"),
            protokoll: format!("GEHEIM-Protokoll-{id}"),
            zusammenfassung: format!("Zusammenfassung-{id}"),
            ..Default::default()
        };
        let ereignis = |id: &str, s: &str| Ereignis { id: id.into(), sitzung: s.into(), text: format!("Ereignis-{id}"), ..Default::default() };
        let k = Kampagne {
            kurz: "GEHEIM-Kurz".into(),
            plaetze: vec![Platz { id: "p1".into(), bogen: b.id.to_string(), ..Default::default() }],
            sitzungen: vec![sitzung("s1", 1, "beendet"), sitzung("s2", 2, "beendet"), sitzung("s3", 3, "laeuft"), sitzung("s4", 4, "geplant")],
            ereignisse: vec![ereignis("e1", "s1"), ereignis("e2", "s2"), ereignis("e3", "s3"), ereignis("e4", "")],
            quests: vec![Quest { id: "q1".into(), titel: "GEHEIM-Quest".into(), ..Default::default() }],
            seiten: vec![Seite { id: "n1".into(), titel: "GEHEIM-Seite".into(), text: "GEHEIM-Notiz".into(), ..Default::default() }],
            karten: vec![Karte { id: "k1".into(), name: "GEHEIM-Karte".into(), ..Default::default() }],
            werkzeuge: vec![
                Werkzeug { id: "buch".into(), art: "buch".into(), aussehen: "tagebuch".into(), text: "GEHEIM-Werkzeug".into(), ..Default::default() },
                Werkzeug { id: "andere".into(), art: "tabelle".into(), zeilen: vec![Werkzeugzeile { id: "z".into(), name: "GEHEIM-Zeile".into(), ..Default::default() }], ..Default::default() },
            ],
            ..Kampagne::neu("Honigfest")
        };
        let hier = Kampagnenordner::neu(&daten).unwrap().speichere(None, &k, schreiber()).unwrap().id.to_string();
        let f = |id: &str, wert: &str| Buchfeld { id: id.into(), wert: wert.into(), ..Default::default() };
        let eintrag = Bucheintrag { id: "eintrag0001".into(), buch: format!("{hier}/buch"), register: "Tagebuch".into(), name: "Mein Abend".into(), felder: vec![f("Text", "Ich habe den Honig gekostet."), f("Sitzung", "s2")], ..Default::default() };
        let fremd = Bucheintrag { id: "eintrag0002".into(), buch: format!("{hier}/schlicht"), name: "GEHEIM-Heft".into(), ..Default::default() };
        boegen.speichere(Some(&b), &Bogen { bucheintraege: vec![eintrag, fremd], ..b.clone() }, schreiber()).unwrap();

        let id = lies_ein(&a.zustand, &a.t, &hier, &pfad).unwrap().figur.unwrap().id.to_string();
        let gespielt = aendere(&a.zustand, &a.t, &hier, |o, _| gespraech::aendere(o, &Kennung::parse(&id)?, None, None, None, Some(gespraech::GESPIELT))).unwrap();
        assert_eq!(gespielt.figur.unwrap().liest, gespraech::GESPIELT);
        let claude = Nachgestellt::mit_antworten(vec![antwort(r#"{"antwort":"Süß war er.","lage":"fertig","belegt":true}"#)]);
        let (s, _) = frage(&a.zustand, &a.t, &claude, &hier, &id, &format!("Wie war der Honig {WORT}?"), Some(a.bereich.als_str())).unwrap();
        assert!(!s.blatt.gespraech[0].wiki && s.blatt.gespraech[0].liest == gespraech::GESPIELT);
        let auftrag = &claude.erhalten.lock().unwrap()[0];
        let material = format!("{:?}", auftrag.material);
        for da in ["Zusammenfassung-s1", "Ereignis-e1", "Ereignis-e2", "Ich habe den Honig gekostet.", "Tagebuch von Alva"] {
            assert!(material.contains(da), "{da} fehlt");
        }
        for nicht in ["GEHEIM", "Zusammenfassung-s2", "s3", "s4", "Ereignis-e3", "Ereignis-e4", "1190"] {
            assert!(!format!("{auftrag:?}").contains(nicht), "{nicht} ging hinaus");
        }
    }
}
