//! Prüfungen zu 0.4.3: Doppelartikel finden und zusammenführen. Alle Daten
//! sind erfunden.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::tests::{artikel, bereich_mit_welt};
use super::zusammenfuehren::*;
use super::*;
use crate::artikel::Artikel;
use crate::artikel::kopf::Feld;
use crate::datenordner::Arbeitsbereich;
use crate::leseecke::{ADMIN, LeseEcke, Leseordner};
use crate::sicht::{Betrachter, Sicht};

const BLEIBT: &str = "berta0001";
const WEG: &str = "bertha001";

fn lege(ordner: &Path, name: &str, inhalt: &str) {
    let datei = ordner.join(name);
    fs::create_dir_all(datei.parent().unwrap()).unwrap();
    fs::write(datei, inhalt).unwrap();
}

/// Zur Testwelt ein Doppel zu Berta, auf das alles Mögliche zeigt.
/// `sicht` ist die Sicht des Doppels.
fn doppelwelt(sicht: &str) -> (tempfile::TempDir, Arbeitsbereich, Verzeichnis) {
    let (ort, b, mut v) = bereich_mit_welt();
    let a = b.artikel_ordner();
    let doppel = artikel(
        WEG,
        "Bertha",
        "lebewesen",
        "Held",
        "uebergeordnet: nordreich1\ntags: [Heilerin]\nnamen: [Die Alte]\nbild: figuren/bertha.png\nfelder:\n  status: tot\n  alter: \"77\"\n  volk:\n  - glutvolk1\n  mitgliedschaft:\n  - wert: eisvolk01\n    rolle: Botin\nbeziehungen:\n- art: elternteil\n  ziel: zora00001\n- art: ehe\n  ziel: berta0001\nabsaetze:\n  ab0001:\n    beitrag: true\n",
        "<!--^ab0001-->\n## Jugend\n\n<!--^ab0009-->\nBertha und [Berta](artikel:berta0001) lebten in [Eishafen](artikel:eishafen1).",
    )
    .replace("sicht: alle\nstand", &format!("sicht: {sicht}\nstand"));
    lege(&a, "Lebewesen/Held/Bertha.md", &doppel);
    lege(&a, "Völker/Sterbliche/Glutvolk.md", &artikel("glutvolk1", "Glutvolk", "voelker", "Sterbliche", "", "Ein Volk."));
    lege(
        &a,
        "Lebewesen/Held/Emil.md",
        &artikel(
            "emil00001",
            "Emil",
            "lebewesen",
            "Held",
            "uebergeordnet: bertha001\nfelder:\n  mentor: bertha001\n  freunde:\n  - bertha001\n  - kurt00001\nbeziehungen:\n- art: elternteil\n  ziel: bertha001\nkarten: [bertha001]\n",
            "Emil kennt [Bertha](artikel:bertha001) und [Berta](artikel:berta0001).",
        ),
    );
    lege(
        &a,
        "Welt/Orte/Baum.md",
        &artikel(
            "baum00001",
            "Baum",
            "welt",
            "Orte",
            "stammbaum:\n  rahmen: r\n  personen:\n  - {id: bertha001, x: 0, \"y\": 0}\n  - {id: emil00001, x: 1, \"y\": 1}\n  - {id: platz-1, name: Wer, x: 2, \"y\": 2}\n  linien:\n  - {von: bertha001, art: elternteil, nach: platz-1}\n  oberhaupt: bertha001\n",
            "",
        ),
    );
    lege(&a, "Welt/Orte/Zeitstrahl.md", &artikel("strahl001", "Zeitstrahl", "welt", "Orte", "historik:\n  zeilen:\n  - {id: z1, artikel: nordreich1, eintraege: [bertha001, berta0001]}\n  - {id: z2, artikel: bertha001}\n", ""));
    v.aktualisiere().unwrap();
    let ecke = LeseEcke {
        favoriten: vec![WEG.into(), BLEIBT.into()],
        spitznamen: BTreeMap::from([(WEG.to_string(), vec!["Berti".to_string()])]),
        ordner: vec![Leseordner { name: "Abend".into(), voruebergehend: false, darin: None, artikel: vec![WEG.into()], ..Leseordner::default() }],
        ..Default::default()
    };
    b.speichere_lese_ecke(ADMIN, ecke.clone()).unwrap();
    b.speichere_lese_ecke("spieler001", ecke).unwrap();
    let mut b = b;
    b.angaben.einstellungen.wiki.suchen = vec![GemerkteSuche {
        name: "S".into(),
        anfrage: serde_json::from_value(serde_json::json!({ "text": "", "felder": [["mentor", WEG]] })).unwrap_or_default(),
        alle_bereiche: false,
    }];
    b.speichere().unwrap();
    b.speichere_verlinkung(&verlinkung::Verlinkung { ausnahmen: vec![], umleitungen: vec![verlinkung::Umleitung { name: "Bertl".into(), ziel: WEG.into() }] }).unwrap();
    (ort, b, v)
}

fn auftrag(wahl: &[(&str, Wahl)]) -> Auftrag {
    Auftrag { bleibt: BLEIBT.into(), weg: WEG.into(), wahl: wahl.iter().map(|(k, w)| (k.to_string(), *w)).collect() }
}

fn mit<T>(b: &Arbeitsbereich, v: &Verzeichnis, f: impl FnOnce(&Wiki) -> T) -> T {
    let (aufbau, medien) = (b.aufbau().unwrap(), b.medien_ordner());
    f(&Wiki::neu(v, &aufbau, &medien).mit_papierkorb(b.papierkorb()))
}

fn lies(v: &Verzeichnis, k: &str) -> Artikel {
    v.lies(&Kennung::parse(k).unwrap()).unwrap()
}

/// Alle Dateien des Bereichs außer dem Papierkorb, mit Inhalt.
fn abbild(b: &Arbeitsbereich) -> BTreeMap<String, String> {
    fn geh(ordner: &Path, wurzel: &Path, aus: &mut BTreeMap<String, String>) {
        for e in fs::read_dir(ordner).unwrap() {
            let p = e.unwrap().path();
            let name = p.strip_prefix(wurzel).unwrap().to_string_lossy().replace('\\', "/");
            if p.is_dir() {
                if name != "papierkorb" {
                    geh(&p, wurzel, aus);
                }
            } else {
                aus.insert(name, crate::ablage::lies_text(&p).unwrap());
            }
        }
    }
    let mut aus = BTreeMap::new();
    geh(&b.ordner, &b.ordner, &mut aus);
    aus
}

#[test]
fn moegliche_doppel_nach_namen() {
    let (_ort, b, mut v) = doppelwelt("alle");
    let a = b.artikel_ordner();
    for (id, titel, typ, mehr) in [
        ("otto00002", "Otto II", "lebewesen", ""),
        ("otto00003", "Otto III", "lebewesen", ""),
        ("eisvolk02", "Eis-Volk", "voelker", ""),
        ("hafen0001", "Hafenstadt", "welt", "namen: [Eishafen]\n"),
        ("zora00002", "Zora", "welt", ""),
    ] {
        lege(&a, &format!("X/{id}.md"), &artikel(id, titel, typ, "", mehr, ""));
    }
    v.aktualisiere().unwrap();
    let paare = |keine: &[String]| mit(&b, &v, |w| w.moegliche_doppel(keine)).into_iter().map(|p| (p.grund, p.a.titel, p.b.titel)).collect::<Vec<_>>();
    let alle = paare(&[]);
    assert!(alle.contains(&(Grund::AehnlicherName, "Berta".into(), "Bertha".into())), "{alle:?}");
    assert!(alle.contains(&(Grund::WeitererName, "Eishafen".into(), "Hafenstadt".into())), "{alle:?}");
    assert!(alle.contains(&(Grund::AehnlicherName, "Eis-Volk".into(), "Eisvolk".into())), "{alle:?}");
    assert!(alle.contains(&(Grund::GleicherName, "Zora".into(), "Zora".into())), "auch über Kategorien hinweg");
    assert!(!alle.iter().any(|(_, x, _)| x.starts_with("Otto")), "nur die Nummer ist anders");
    // Abgehakte Paare kommen nicht wieder.
    let ohne = paare(&[paarschluessel(WEG, BLEIBT)]);
    assert_eq!(ohne.len(), alle.len() - 1);
}

#[test]
fn alles_zeigt_auf_den_bleibenden_und_strg_z_stellt_alles_her() {
    let (_ort, b, mut v) = doppelwelt("alle");
    let vorher = abbild(&b);
    let schau = mit(&b, &v, |w| w.zusammenfuehren_vorschau(&b, &auftrag(&[]))).unwrap();
    assert_eq!(schau.hindernis, None);
    assert_eq!(schau.betroffen, 3, "Emil, Baum und Zeitstrahl");
    let zeile = |k: &str| schau.zeilen.iter().find(|z| z.schluessel == k).unwrap_or_else(|| panic!("{k}: {:?}", schau.zeilen));
    assert_eq!((zeile("feld:status").vorschlag, zeile("feld:status").weg.as_str()), (Wahl::Bleibt, "tot"));
    assert_eq!((zeile("feld:volk").vorschlag, zeile("feld:alter").vorschlag), (Wahl::Beide, Wahl::Weg));
    assert_eq!(zeile("oben").weg, "Nordreich");
    assert_eq!(abbild(&b), vorher, "die Vorschau ändert nichts");

    let rueck = mit(&b, &v, |w| w.fuehre_zusammen(&b, &auftrag(&[("oben", Wahl::Weg)]))).unwrap();
    v.aktualisiere().unwrap();

    // Nirgends steht mehr die alte Kennung, außer als „früher“ beim bleibenden.
    for (name, text) in abbild(&b) {
        let erlaubt = usize::from(name.ends_with("Berta.md"));
        assert_eq!(text.matches(WEG).count(), erlaubt, "{name}:\n{text}");
    }
    let berta = lies(&v, BLEIBT);
    assert_eq!(berta.kopf.namen, ["Bertha", "Die Alte"]);
    assert_eq!(berta.kopf.tags, ["Heilerin"]);
    assert_eq!(berta.kopf.uebergeordnet.as_ref().unwrap().als_str(), "nordreich1");
    assert!(berta.kopf.beziehungen.iter().any(|x| x.ziel.als_str() == "zora00001"));
    assert!(!berta.kopf.beziehungen.iter().any(|x| x.ziel.als_str() == BLEIBT || x.ziel.als_str() == WEG));
    let text = berta.schreibe().unwrap();
    // Nicht Übernommenes, das Bild und der ganze Text stehen im neuen Abschnitt.
    for t in ["## Aus dem Artikel „Bertha“", "- Status: tot", "figuren/bertha.png", "## Jugend", "Bertha und Berta lebten in [Eishafen](artikel:eishafen1).", "Eisvolk (Botin)", "Beziehung untereinander"] {
        let da = text.contains(t) || (t == "Eisvolk (Botin)" && matches!(&berta.kopf.felder["mitgliedschaft"], Feld::Angaben(l) if l.iter().any(|x| x.rolle.as_deref() == Some("Botin"))));
        assert!(da, "{t} fehlt:\n{text}");
    }
    // Und zwar nur für die Spielleitung.
    let spieler = berta.fuer(&Betrachter::Zuschauer).unwrap().schreibe().unwrap();
    assert!(!spieler.contains("Jugend") && !spieler.contains("Aus dem Artikel") && !spieler.contains("lebten in"), "{spieler}");

    let emil = lies(&v, "emil00001");
    assert_eq!(emil.kopf.uebergeordnet.as_ref().unwrap().als_str(), BLEIBT);
    assert_eq!(emil.absaetze[0].text, "Emil kennt [Bertha](artikel:berta0001) und [Berta](artikel:berta0001).");
    let baum = lies(&v, "baum00001").kopf.stammbaum.unwrap();
    assert_eq!((baum.personen[0].id.as_str(), baum.linien[0].von.as_str(), baum.oberhaupt.as_deref()), (BLEIBT, BLEIBT, Some(BLEIBT)));
    let strahl = lies(&v, "strahl001").kopf.historik.unwrap();
    assert_eq!(strahl.zeilen[0].eintraege.len(), 1, "steht nur einmal da");
    assert_eq!(strahl.zeilen[1].artikel.as_ref().unwrap().als_str(), BLEIBT, "auch der Balken selbst zieht um");
    let ecke = b.lese_ecke(ADMIN).unwrap();
    assert_eq!((ecke.favoriten, ecke.spitznamen[BLEIBT].clone()), (vec![BLEIBT.to_string()], vec!["Berti".to_string()]));

    // Die alte Kennung führt weiter hierher, auch für Spieler.
    assert_eq!(v.finde_str(WEG).unwrap().titel, "Berta");
    assert_eq!(v.fuer(&Betrachter::Zuschauer).finde_str(WEG).unwrap().titel, "Berta");

    nimm_zurueck(&b, &rueck).unwrap();
    assert_eq!(abbild(&b), vorher, "Zeichen für Zeichen wie vorher");
    v.aktualisiere().unwrap();
    assert_eq!(v.finde_str(WEG).unwrap().titel, "Bertha");
    assert!(b.papierkorb().eintraege().is_empty());
}

/// Was die App einem Betrachter von allen Artikeln zeigt, ohne die
/// Zeitpunkte des Speicherns und die Kennungen der Absätze.
fn gesehen(b: &Arbeitsbereich, v: &Verzeichnis, wer: &Betrachter) -> BTreeMap<String, String> {
    fn ohne(w: &mut serde_json::Value) {
        match w {
            serde_json::Value::Object(m) => {
                m.retain(|k, _| k != "geaendert" && k != "id");
                m.values_mut().for_each(ohne);
            }
            serde_json::Value::Array(l) => l.iter_mut().for_each(ohne),
            _ => {}
        }
    }
    let sicht = v.fuer(wer);
    let (aufbau, medien) = (b.aufbau().unwrap(), b.medien_ordner());
    let w = Wiki::neu(&sicht, &aufbau, &medien);
    sicht
        .eintraege()
        .map(|e| {
            let mut wert = serde_json::to_value(w.ansicht(e.kennung.als_str(), &b.angaben.einstellungen.wiki).unwrap()).unwrap();
            ohne(&mut wert);
            (e.titel.clone(), wert.to_string())
        })
        .collect()
}

#[test]
fn ein_geheimes_doppel_bleibt_geheim() {
    let eingeweiht = Kennung::parse("spieler001").unwrap();
    for sicht in ["spielleiter", "{spieler: [spieler001]}"] {
        let (_ort, b, mut v) = doppelwelt(sicht);
        let fremder = Betrachter::Spieler { konto: Kennung::parse("spieler002").unwrap(), gruppen: vec![] };
        let vorher = (gesehen(&b, &v, &fremder), gesehen(&b, &v, &Betrachter::Zuschauer), abbild(&b));
        // Auch wer alles vom anderen übernimmt, macht nichts öffentlich.
        let alles = auftrag(&[("feld:status", Wahl::Weg), ("bild", Wahl::Weg), ("oben", Wahl::Weg), ("feld:mitgliedschaft", Wahl::Beide)]);
        let schau = mit(&b, &v, |w| w.zusammenfuehren_vorschau(&b, &alles)).unwrap();
        assert!(schau.zeilen.iter().find(|z| z.schluessel == "bild").unwrap().fest);
        assert!(schau.hinweise.iter().any(|h| h.contains("geheimer")));
        // Den offenen Status zu ersetzen wäre selbst eine Änderung; hier nicht.
        let ohne_status = auftrag(&[("bild", Wahl::Weg), ("oben", Wahl::Weg)]);
        let rueck = mit(&b, &v, |w| w.fuehre_zusammen(&b, &ohne_status)).unwrap();
        v.aktualisiere().unwrap();
        assert_eq!(gesehen(&b, &v, &fremder), vorher.0, "ein Spieler sieht genau dasselbe wie vorher ({sicht})");
        assert_eq!(gesehen(&b, &v, &Betrachter::Zuschauer), vorher.1);
        assert!(v.fuer(&fremder).finde_str(WEG).is_none(), "die alte Kennung verrät nichts");

        // Für die Spielleitung führt trotzdem alles zum bleibenden Artikel.
        for e in v.eintraege() {
            for ziel in e.verweise.iter().map(|x| &x.ziel).chain(&e.uebergeordnet).filter(|k| k.als_str() != "niemand01") {
                assert!(v.finde(ziel).is_some(), "{} zeigt ins Leere: {ziel}", e.titel);
            }
        }
        assert_eq!(lies(&v, "baum00001").kopf.stammbaum.unwrap().personen[0].id, BLEIBT);
        // Wer ihn sehen durfte, kommt über den alten Verweis weiter ans Ziel.
        let sieht = v.fuer(&Betrachter::Spieler { konto: eingeweiht.clone(), gruppen: vec![] }).finde_str(WEG).is_some();
        assert_eq!(sieht, sicht != "spielleiter");

        nimm_zurueck(&b, &rueck).unwrap();
        assert_eq!(abbild(&b), vorher.2);
    }
}

#[test]
fn zurueck_nur_ohne_spaetere_aenderungen() {
    let (_ort, b, mut v) = doppelwelt("alle");
    let rueck = mit(&b, &v, |w| w.fuehre_zusammen(&b, &auftrag(&[]))).unwrap();
    v.aktualisiere().unwrap();
    let datei = v.datei(&Kennung::parse("emil00001").unwrap()).unwrap();
    let mut emil = Artikel::lies_datei(&datei).unwrap();
    emil.kopf.titel = "Emil der Neue".into();
    emil.speichere_datei(&datei).unwrap();
    let stand = abbild(&b);
    let fehler = nimm_zurueck(&b, &rueck).unwrap_err().to_string();
    assert!(fehler.contains("Emil"), "{fehler}");
    assert_eq!(abbild(&b), stand, "nichts wurde halb zurückgenommen");

    // Aus dem Papierkorb geholt, gilt wieder der echte Artikel.
    let id = b.papierkorb().eintraege()[0].id.clone();
    b.papierkorb().stelle_wieder_her(&id).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(v.finde_str(WEG).unwrap().titel, "Bertha");
}

#[test]
fn was_nicht_zusammenpasst_wird_abgelehnt() {
    let (_ort, b, mut v) = doppelwelt("alle");
    lege(&b.artikel_ordner(), "Welt/Orte/Baum2.md", &artikel("baum00002", "Baum", "welt", "Orte", "stammbaum:\n  rahmen: r\n", ""));
    v.aktualisiere().unwrap();
    let vorher = abbild(&b);
    for (x, y) in [("baum00001", "baum00002"), ("kalender1", "zora00001"), (BLEIBT, BLEIBT)] {
        let a = Auftrag { bleibt: x.into(), weg: y.into(), wahl: BTreeMap::new() };
        assert!(mit(&b, &v, |w| w.fuehre_zusammen(&b, &a)).is_err(), "{x} und {y}");
    }
    assert_eq!(abbild(&b), vorher);
}

#[test]
fn ring_von_oberartikeln_entsteht_nicht() {
    let (_ort, b, mut v) = doppelwelt("alle");
    // Bertha hängt unter Kurt, und Kurt unter Berta.
    let datei = v.datei(&Kennung::parse(WEG).unwrap()).unwrap();
    let mut a = Artikel::lies_datei(&datei).unwrap();
    a.kopf.uebergeordnet = Some(Kennung::parse("kurt00001").unwrap());
    a.speichere_datei(&datei).unwrap();
    v.aktualisiere().unwrap();
    mit(&b, &v, |w| w.fuehre_zusammen(&b, &auftrag(&[("oben", Wahl::Weg)]))).unwrap();
    v.aktualisiere().unwrap();
    assert_eq!(lies(&v, BLEIBT).kopf.uebergeordnet.unwrap().als_str(), "eishafen1");
    assert_eq!(lies(&v, BLEIBT).kopf.sicht, Sicht::Alle);
}

/// 0.4.7: „Nicht als Rätsel verwenden“ gilt nach dem Zusammenführen für den
/// bleibenden Artikel, und Strg+Z stellt beide Haken wieder her.
#[test]
fn der_raetselhaken_zieht_mit_um() {
    for vorher_schon in [false, true] {
        let (_ort, b, v) = doppelwelt("alle");
        let mut plan = b.raetselplan().unwrap();
        plan.ausgeschlossen.insert(WEG.to_string());
        if vorher_schon {
            plan.ausgeschlossen.insert(BLEIBT.to_string());
        }
        b.speichere_raetselplan(&plan).unwrap();
        let rueck = mit(&b, &v, |w| w.fuehre_zusammen(&b, &auftrag(&[]))).unwrap();
        assert_eq!(b.raetselplan().unwrap().ausgeschlossen.into_iter().collect::<Vec<_>>(), [BLEIBT]);
        nimm_zurueck(&b, &rueck).unwrap();
        assert_eq!(b.raetselplan().unwrap().ausgeschlossen, plan.ausgeschlossen);
    }
}
