//! Prüfungen zu 0.4.2: Filterleiste, Zeichen auf Kacheln, Unter-Kategorien
//! verschieben und zusammenlegen. Alle Daten sind erfunden.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::filter::Merkmale;
use super::tests::{artikel, bereich_mit_welt, welt};
use super::unterkategorien::*;
use super::*;
use crate::artikel::Artikel;
use crate::artikel::kopf::{Feld, Wert};
use crate::datenordner::Arbeitsbereich;
use crate::sicht::Betrachter;

fn lege(ordner: &Path, name: &str, inhalt: &str) {
    let datei = ordner.join(name);
    fs::create_dir_all(datei.parent().unwrap()).unwrap();
    fs::write(datei, inhalt).unwrap();
}

fn frage(kategorie: &str, unter: Option<&str>, merkmale: Merkmale) -> Listenanfrage {
    Listenanfrage { kategorie: kategorie.into(), unter: unter.map(Into::into), merkmale, sortierung: Sortierung::Name, seite: 1, je_seite: 0 }
}

fn felder(paare: &[(&str, &str)]) -> Merkmale {
    Merkmale { felder: paare.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), ..Default::default() }
}

fn werte(l: &Liste, feld: &str) -> Vec<(String, usize)> {
    l.filter.felder.iter().find(|f| f.kennung == feld).map(|f| f.werte.iter().map(|w| (w.text.clone(), w.anzahl)).collect()).unwrap_or_default()
}

/// Zur Testwelt drei Figuren mit Status und Volk, eine davon mit Geheimem.
fn filterwelt() -> (tempfile::TempDir, Verzeichnis, Aufbau) {
    let (ort, mut v, aufbau) = welt();
    let a = ort.path();
    lege(a, "Völker/Sterbliche/Glutvolk.md", &artikel("glutvolk1", "Glutvolk", "voelker", "Sterbliche", "", "Ein Volk."));
    lege(a, "Lebewesen/Held/Emil.md", &artikel("emil00001", "Emil", "lebewesen", "Held", "felder:\n  status: tot\n  volk:\n  - eisvolk01\n  - eisvolk01\n", "Emil."));
    lege(a, "Lebewesen/Held/Fina.md", &artikel("fina00001", "Fina", "lebewesen", "Held", "bild: fina.png\nfelder:\n  status: lebendig\n  volk:\n  - glutvolk1\n", "Fina."));
    // Gustavs Volk ist geheim, Hugo ist es ganz.
    lege(a, "Lebewesen/Held/Gustav.md", &artikel("gustav001", "Gustav", "lebewesen", "Held", "felder:\n  status: lebendig\n  volk:\n  - wert: glutvolk1\n    sicht: spielleiter\n", "Gustav."));
    lege(a, "Lebewesen/Held/Hugo.md", &artikel("hugo00001", "Hugo", "lebewesen", "Held", "felder:\n  status: verschollen\n", "Hugo.").replace("sicht: alle\nstand", "sicht: spielleiter\nstand"));
    v.aktualisiere().unwrap();
    (ort, v, aufbau)
}

#[test]
fn filterzahlen_stimmen_mit_einer_gegenzaehlung() {
    let (_ort, v, aufbau) = filterwelt();
    let w = Wiki::neu(&v, &aufbau, Path::new("M"));
    let alle = w.liste(&frage("lebewesen", None, Merkmale::default()));
    assert_eq!(werte(&alle, "status"), [("lebendig".into(), 3), ("tot".into(), 1), ("verschollen".into(), 1)]);
    assert_eq!(werte(&alle, "volk"), [("Eisvolk".into(), 2), ("Glutvolk".into(), 2)], "doppelte Werte zählen je Artikel einmal");
    assert_eq!((alle.filter.mit_bild, alle.filter.ohne_bild), (2, 6));
    assert_eq!((alle.filter.mit_datum, alle.filter.ohne_datum), (1, 7));
    assert_eq!(alle.filter.staende.iter().map(|s| (s.text.as_str(), s.anzahl)).collect::<Vec<_>>(), [("Altstand", 8)]);

    // In der Unter-Kategorie zählt nur sie.
    let held = w.liste(&frage("lebewesen", Some("Held"), Merkmale::default()));
    assert_eq!(werte(&held, "status"), [("lebendig".into(), 2), ("tot".into(), 1), ("verschollen".into(), 1)]);

    // Jede Zahl ist genau die Länge der Liste, die der Klick ergibt, auch
    // wenn schon ein anderer Filter gewählt ist.
    for start in [Merkmale::default(), felder(&[("status", "lebendig")]), felder(&[("volk", "glutvolk1")]), Merkmale { bild: Some(true), ..Default::default() }] {
        let l = w.liste(&frage("lebewesen", None, start.clone()));
        let zahl = |m: Merkmale| w.liste(&frage("lebewesen", None, m)).artikel;
        for f in &l.filter.felder {
            for wert in &f.werte {
                let mut m = start.clone();
                m.felder.insert(f.kennung.clone(), wert.wert.clone());
                assert_eq!(zahl(m), wert.anzahl, "{} = {} ab {start:?}", f.name, wert.text);
            }
        }
        assert_eq!(zahl(Merkmale { bild: Some(true), ..start.clone() }), l.filter.mit_bild);
        assert_eq!(zahl(Merkmale { bild: Some(false), ..start.clone() }), l.filter.ohne_bild);
        assert_eq!(zahl(Merkmale { datum: Some(true), ..start.clone() }), l.filter.mit_datum);
    }
    let beide = w.liste(&frage("lebewesen", None, felder(&[("status", "lebendig"), ("volk", "eisvolk01")])));
    assert_eq!(beide.kacheln.iter().map(|k| k.artikel.titel.as_str()).collect::<Vec<_>>(), ["Berta"]);
    // Die Suche mit denselben Merkmalen findet dasselbe (gemerkte Suche).
    let s = w.suche(&suche::Suchanfrage { kategorie: Some("lebewesen".into()), merkmale: felder(&[("status", "lebendig"), ("volk", "eisvolk01")]), ..Default::default() });
    assert_eq!(s.gesamt, 1);
}

#[test]
fn filter_verraten_spielern_nichts_geheimes() {
    let (_ort, v, aufbau) = filterwelt();
    let ben = Betrachter::Spieler { konto: Kennung::parse("benbenben").unwrap(), gruppen: vec![] };
    let sicht = v.fuer(&ben);
    let w = Wiki::neu(&sicht, &aufbau, Path::new("M"));
    let alle = w.liste(&frage("lebewesen", None, Merkmale::default()));
    assert_eq!(werte(&alle, "status"), [("lebendig".into(), 3), ("tot".into(), 1)], "Hugo und sein Status fehlen");
    assert_eq!(werte(&alle, "volk"), [("Eisvolk".into(), 2), ("Glutvolk".into(), 1)], "Gustavs geheimes Volk zählt nicht");
    // Auch wer den Wert errät, bekommt nichts heraus.
    assert_eq!(w.liste(&frage("lebewesen", None, felder(&[("status", "verschollen")]))).artikel, 0);
    let volk = w.liste(&frage("lebewesen", None, felder(&[("volk", "glutvolk1")])));
    assert_eq!(volk.kacheln.iter().map(|k| k.artikel.titel.as_str()).collect::<Vec<_>>(), ["Fina"]);
    let s = w.suche(&suche::Suchanfrage { merkmale: felder(&[("status", "verschollen")]), ..Default::default() });
    assert_eq!(s.gesamt, 0);
}

#[test]
fn zeichen_auf_kacheln_folgen_dem_status_und_der_wahl() {
    let (_ort, v, mut aufbau) = filterwelt();
    let zeichen = |aufbau: &Aufbau, id: &str| {
        let w = Wiki::neu(&v, aufbau, Path::new("M"));
        w.kurz(v.finde_str(id).unwrap()).zeichen.map(|z| (z.zeichen, z.text))
    };
    assert_eq!(zeichen(&aufbau, "hugo00001"), Some(("verschollen".into(), "verschollen".into())));
    assert_eq!(zeichen(&aufbau, "emil00001"), None, "„tot“ hat von Haus aus keines");
    let status = aufbau.kategorien[0].felder.iter_mut().find(|f| f.kennung == "status").unwrap();
    status.zeichen = BTreeMap::from([("Verschollen".into(), "keins".into()), ("tot".into(), "ausgeloescht".into())]);
    assert_eq!(zeichen(&aufbau, "hugo00001"), None);
    assert_eq!(zeichen(&aufbau, "emil00001"), Some(("ausgeloescht".into(), "tot".into())));
    let zurueck = Aufbau::aus_toml(&aufbau.zu_toml()).unwrap();
    assert_eq!(zurueck, aufbau, "die Wahl steht in aufbau.toml");
}

/// Alle Artikel ohne die Zeiten des letzten Schreibens, mit ihrem Platz.
fn abbild(b: &Arbeitsbereich) -> BTreeMap<String, (String, Artikel)> {
    let mut v = Verzeichnis::neu(b.artikel_ordner());
    v.aktualisiere().unwrap();
    v.eintraege()
        .map(|e| {
            let mut a = v.lies(&e.kennung).unwrap();
            a.kopf.geaendert = a.kopf.erstellt;
            a.kopf.inhalt_geaendert = None;
            // Kennungen für Absätze vergibt jedes Speichern, das ist kein Inhalt.
            a.absaetze.iter_mut().for_each(|x| x.id = None);
            let pfad = v.datei(&e.kennung).unwrap().strip_prefix(b.artikel_ordner()).unwrap().to_string_lossy().replace('\\', "/");
            (e.kennung.to_string(), (pfad, a))
        })
        .collect()
}

#[test]
fn unter_kategorie_zieht_mit_allem_in_eine_andere_kategorie_und_zurueck() {
    let (_ort, b, v) = bereich_mit_welt();
    let mut aufbau = b.aufbau().unwrap();
    aufbau.kategorien[0].symbole.insert("NPC".into(), "lebewesen--npc".into());
    b.speichere_aufbau(&aufbau).unwrap();
    let vorher = abbild(&b);
    assert_eq!(verschiebe_unter(&b, &v, "lebewesen", "NPC", "welt", Some(1)).unwrap(), 2);
    let neu = b.aufbau().unwrap();
    assert_eq!(neu.kategorie("welt").unwrap().unter, ["Länder", "NPC", "Orte", "Karten"]);
    assert_eq!(neu.kategorie("lebewesen").unwrap().unter, ["Held", "Sonstiges"]);
    assert_eq!(neu.kategorie("welt").unwrap().symbole.get("NPC").map(String::as_str), Some("lebewesen--npc"));
    let nachher = abbild(&b);
    assert_eq!(nachher.len(), vorher.len(), "kein Artikel geht verloren");
    let (pfad, berta) = &nachher["berta0001"];
    assert_eq!(pfad, "Welt/NPC/Berta.md");
    assert_eq!((berta.kopf.typ.as_str(), berta.kopf.unter.as_deref()), ("welt", Some("NPC")));
    assert_eq!(berta.kopf.felder, vorher["berta0001"].1.kopf.felder, "kein Feld geht verloren");
    assert_eq!(berta.absaetze, vorher["berta0001"].1.absaetze);

    // Strg+Z: genau der alte Stand.
    let mut v = Verzeichnis::neu(b.artikel_ordner());
    v.aktualisiere().unwrap();
    assert_eq!(verschiebe_unter(&b, &v, "welt", "NPC", "lebewesen", Some(0)).unwrap(), 2);
    assert_eq!(b.aufbau().unwrap(), aufbau);
    assert_eq!(abbild(&b), vorher);
}

#[test]
fn gleichnamige_unter_kategorien_vermischen_sich_nicht() {
    let (_ort, b, v) = bereich_mit_welt();
    let mut aufbau = b.aufbau().unwrap();
    aufbau.kategorien.iter_mut().find(|k| k.kennung == "welt").unwrap().unter.push("npc".into());
    b.speichere_aufbau(&aufbau).unwrap();
    let vorher = abbild(&b);
    assert!(verschiebe_unter(&b, &v, "lebewesen", "NPC", "welt", None).is_err());
    assert!(verschiebe_unter(&b, &v, "lebewesen", "Gibtsnicht", "welt", None).is_err());
    assert_eq!(b.aufbau().unwrap(), aufbau);
    assert_eq!(abbild(&b), vorher);
}

fn voelkerwelt() -> (tempfile::TempDir, Arbeitsbereich, Verzeichnis) {
    let (ort, b, mut v) = bereich_mit_welt();
    let mut aufbau = b.aufbau().unwrap();
    let kat = aufbau.kategorien.iter_mut().find(|k| k.kennung == "voelker").unwrap();
    kat.unter = vec!["Sterbliche".into(), "Nicht-Spielbare".into(), "Sonstiges".into()];
    kat.symbole.insert("Nicht-Spielbare".into(), "voelker".into());
    b.speichere_aufbau(&aufbau).unwrap();
    let a = b.artikel_ordner();
    lege(&a, "Völker/Nicht-Spielbare/Nebelvolk.md", &artikel("nebel0001", "Nebelvolk", "voelker", "Nicht-Spielbare", "felder:\n  art: Geist\n", "Nebel."));
    // Gleicher Titel in beiden Ordnern: Keiner darf den anderen überschreiben.
    lege(&a, "Völker/Nicht-Spielbare/Eisvolk.md", &artikel("eisvolk02", "Eisvolk", "voelker", "Nicht-Spielbare", "", "Das andere."));
    lege(&a, "Völker/Sonstiges/Sternvolk.md", &artikel("stern0001", "Sternvolk", "voelker", "Sonstiges", "", "Sterne."));
    v.aktualisiere().unwrap();
    (ort, b, v)
}

fn auftrag() -> Zusammenlegung {
    Zusammenlegung { kategorie: "voelker".into(), bleibt: "Sterbliche".into(), weg: "Nicht-Spielbare".into(), feld: "Spielbar".into(), wert_bleibt: "Ja".into(), wert_weg: "Nein".into() }
}

#[test]
fn zusammenlegen_verliert_kein_volk_und_keine_einteilung() {
    let (_ort, b, v) = voelkerwelt();
    let (aufbau, vorher) = (b.aufbau().unwrap(), abbild(&b));
    let schau = zusammenlegen_vorschau(&b, &v, &auftrag()).unwrap();
    assert_eq!((schau.bleibt, schau.weg), (vec!["Eisvolk".to_string()], vec!["Eisvolk".to_string(), "Nebelvolk".into()]));
    assert!(schau.feld_neu && schau.schon_gesetzt.is_empty());
    assert_eq!((b.aufbau().unwrap(), abbild(&b)), (aufbau.clone(), vorher.clone()), "die Vorschau ändert nichts");

    let rueck = lege_zusammen(&b, &v, &auftrag()).unwrap();
    let nachher = abbild(&b);
    assert_eq!(nachher.len(), vorher.len());
    let ja_nein = |id: &str| match nachher[id].1.kopf.felder.get("spielbar") {
        Some(Feld::Einfach(Wert::Text(t))) => Some(t.clone()),
        _ => None,
    };
    assert_eq!([ja_nein("eisvolk01"), ja_nein("eisvolk02"), ja_nein("nebel0001"), ja_nein("stern0001")], [Some("Ja".into()), Some("Nein".into()), Some("Nein".into()), None]);
    for id in ["eisvolk01", "eisvolk02", "nebel0001"] {
        assert_eq!(nachher[id].1.kopf.unter.as_deref(), Some("Sterbliche"));
        assert_eq!(nachher[id].1.absaetze, vorher[id].1.absaetze);
    }
    let neu = b.aufbau().unwrap();
    let kat = neu.kategorie("voelker").unwrap();
    assert_eq!(kat.unter, ["Sterbliche", "Sonstiges"]);
    assert_eq!(kat.unter_heute("Nicht-Spielbare"), "Sterbliche", "spätere Importe finden den neuen Platz");
    assert_eq!(kat.felder.iter().find(|f| f.name == "Spielbar").unwrap().optionen, ["Ja", "Nein"]);

    // Der Rückweg reist durch die Oberfläche und stellt alles wieder her.
    let rueck: Zusammenrueckweg = serde_json::from_str(&serde_json::to_string(&rueck).unwrap()).unwrap();
    let mut v = Verzeichnis::neu(b.artikel_ordner());
    v.aktualisiere().unwrap();
    assert_eq!(nimm_zusammenlegung_zurueck(&b, &v, &rueck).unwrap(), 3);
    assert_eq!(b.aufbau().unwrap(), aufbau);
    let zurueck = abbild(&b);
    for (id, (_, a)) in &vorher {
        assert_eq!(&zurueck[id].1, a, "{id}");
    }
}

#[test]
fn zusammenlegen_achtet_vorhandene_werte_und_lehnt_unsinn_ab() {
    let (_ort, b, v) = voelkerwelt();
    let mut gleich = auftrag();
    gleich.wert_weg = "ja".into();
    assert!(lege_zusammen(&b, &v, &gleich).is_err(), "gleiche Werte verlören die Einteilung");
    let mut selbst = auftrag();
    selbst.weg = "Sterbliche".into();
    assert!(lege_zusammen(&b, &v, &selbst).is_err());

    let mut aufbau = b.aufbau().unwrap();
    let kat = aufbau.kategorien.iter_mut().find(|k| k.kennung == "voelker").unwrap();
    kat.felder.push(crate::aufbau::Felddef { kennung: "spielbar".into(), name: "Spielbar".into(), art: crate::aufbau::Feldart::Auswahl, optionen: vec!["Vielleicht".into()], ..Default::default() });
    b.speichere_aufbau(&aufbau).unwrap();
    lege(&b.artikel_ordner(), "Völker/Nicht-Spielbare/Nebelvolk.md", &artikel("nebel0001", "Nebelvolk", "voelker", "Nicht-Spielbare", "felder:\n  spielbar: Vielleicht\n", "Nebel und mehr."));
    let mut v = Verzeichnis::neu(b.artikel_ordner());
    v.aktualisiere().unwrap();
    let vorher = abbild(&b);
    assert_eq!(zusammenlegen_vorschau(&b, &v, &auftrag()).unwrap().schon_gesetzt, ["Nebelvolk"]);
    let rueck = lege_zusammen(&b, &v, &auftrag()).unwrap();
    assert_eq!(abbild(&b)["nebel0001"].1.kopf.felder["spielbar"], Feld::Einfach(Wert::Text("Vielleicht".into())));
    v.aktualisiere().unwrap();
    nimm_zusammenlegung_zurueck(&b, &v, &rueck).unwrap();
    assert_eq!(b.aufbau().unwrap(), aufbau);
    assert_eq!(abbild(&b)["nebel0001"], vorher["nebel0001"]);
}

// ---------- 0.4.3: Suchen, Listen und Zufallsplätze ziehen mit ----------

mod mitziehen {
    use super::super::bezuege::{Umzug, nimm_zurueck, ziehe_mit};
    use super::super::listen::{Abfrage, Gespeicherte};
    use super::*;

    fn frisch(b: &Arbeitsbereich) -> Verzeichnis {
        let mut v = Verzeichnis::neu(&b.ordner.join("artikel"));
        v.aktualisiere().unwrap();
        v
    }

    fn neu_gelesen(b: &Arbeitsbereich) -> Arbeitsbereich {
        Arbeitsbereich::lies(&b.ordner).unwrap()
    }

    fn suche(kategorie: &str, unter: Option<&str>) -> GemerkteSuche {
        let anfrage = suche::Suchanfrage { kategorie: Some(kategorie.into()), unter: unter.map(Into::into), ..Default::default() };
        GemerkteSuche { name: format!("{kategorie} {unter:?}"), anfrage, alle_bereiche: false }
    }

    fn abfrage(kategorie: &str, unter: &str) -> Abfrage {
        Abfrage { kategorie: Some(kategorie.into()), unter: Some(unter.into()), ..Default::default() }
    }

    /// Ein Wiki mit Suchen, Zufallsplätzen und Listen auf Held und NPC.
    fn vorbereitet() -> (tempfile::TempDir, Arbeitsbereich) {
        let (ort, mut b, _) = bereich_mit_welt();
        let w = &mut b.angaben.einstellungen.wiki;
        w.suchen = vec![suche("lebewesen", Some("Held")), suche("lebewesen", None), suche("voelker", Some("Held"))];
        w.zufall = vec![Zufallsquelle { kategorie: "lebewesen".into(), unter: Some("Held".into()), frage: Some("Wer?".into()) }];
        b.speichere().unwrap();
        b.speichere_listen(&[Gespeicherte { name: "Helden".into(), abfrage: abfrage("lebewesen", "Held") }]).unwrap();
        let block = abfrage("lebewesen", "Held").als_block().unwrap();
        lege(&b.ordner, "artikel/Lebewesen/Held/Listig.md", &artikel("listig001", "Listig", "lebewesen", "Held", "", &format!("Davor.\n\n{block}\n\nDanach.")));
        let b = neu_gelesen(&b);
        (ort, b)
    }

    #[test]
    fn umbenannt_und_zurueck() {
        let (_ort, b) = vorbereitet();
        // Nur die Texte: Beim ersten Speichern bekommen Absätze ihre Kennung.
        let texte = |b: &Arbeitsbereich| -> Vec<String> { frisch(b).lies(&Kennung::parse("listig001").unwrap()).unwrap().absaetze.into_iter().map(|a| a.text).collect() };
        let vorher = (b.angaben.einstellungen.wiki.clone(), b.listen().unwrap(), texte(&b));
        let g = ziehe_mit(&b, &frisch(&b), &[Umzug::neu("lebewesen", "Held", "welt", "Recken")]).unwrap();
        assert_eq!((g.suchen.len(), g.zufall.len(), g.listen.len(), g.absaetze.len()), (1, 1, 1, 1));
        let b = neu_gelesen(&b);
        let w = &b.angaben.einstellungen.wiki;
        assert_eq!((w.suchen[0].anfrage.kategorie.as_deref(), w.suchen[0].anfrage.unter.as_deref()), (Some("welt"), Some("Recken")));
        assert_eq!(w.suchen[1..], vorher.0.suchen[1..], "andere bleiben");
        assert_eq!((w.zufall[0].unter.as_deref(), w.zufall[0].frage.as_deref()), (Some("Recken"), Some("Wer?")));
        assert_eq!(b.listen().unwrap()[0].abfrage, abfrage("welt", "Recken"));
        let text = texte(&b);
        assert_eq!(Abfrage::lies(&text[1]).unwrap(), abfrage("welt", "Recken"));
        assert_eq!((&text[0], &text[2]), (&vorher.2[0], &vorher.2[2]));

        nimm_zurueck(&b, &frisch(&b), &g).unwrap();
        let b = neu_gelesen(&b);
        assert_eq!((b.angaben.einstellungen.wiki.clone(), b.listen().unwrap(), texte(&b)), vorher);
    }

    /// Nach dem Zusammenlegen zeigt jede Suche dieselben Artikel wie vorher.
    #[test]
    fn beim_zusammenlegen_haelt_das_feld_die_suche_genau() {
        let (_ort, b) = vorbereitet();
        let (von, bis) = ("Held", "Schurke");
        let mut aufbau = b.aufbau().unwrap();
        let kat = aufbau.kategorien.iter_mut().find(|k| k.kennung == "lebewesen").unwrap();
        for u in [von, bis] {
            if !kat.unter.iter().any(|x| x == u) {
                kat.unter.push(u.into());
            }
        }
        b.speichere_aufbau(&aufbau).unwrap();
        lege(&b.ordner, "artikel/Lebewesen/Schurke/Schuft.md", &artikel("schuft001", "Schuft", "lebewesen", "Schurke", "", "Ein Schuft."));
        let mut mit = b.clone();
        mit.angaben.einstellungen.wiki.suchen = vec![suche("lebewesen", Some(von)), suche("lebewesen", Some(bis))];
        mit.speichere().unwrap();
        let b = neu_gelesen(&b);
        let titel = |b: &Arbeitsbereich| -> Vec<Vec<String>> {
            let (v, aufbau) = (frisch(b), b.aufbau().unwrap());
            let w = Wiki::neu(&v, &aufbau, Path::new("M"));
            b.angaben.einstellungen.wiki.suchen.iter().map(|s| {
                let mut t: Vec<String> = w.suche(&suche::Suchanfrage { anzahl: 500, ..s.anfrage.clone() }).treffer.into_iter().map(|t| t.artikel.titel).collect();
                t.sort();
                t
            }).collect()
        };
        let vorher = titel(&b);
        assert!(vorher.iter().all(|t| !t.is_empty()) && vorher[0] != vorher[1], "{vorher:?}");
        let z = Zusammenlegung { kategorie: "lebewesen".into(), bleibt: bis.into(), weg: von.into(), feld: "Seite".into(), wert_bleibt: "böse".into(), wert_weg: "gut".into() };
        let r = lege_zusammen(&b, &frisch(&b), &z).unwrap();
        ziehe_mit(&b, &frisch(&b), &Umzug::zusammenlegung(&r, "böse", "gut")).unwrap();
        let b = neu_gelesen(&b);
        assert_eq!(titel(&b), vorher);
        assert_eq!(b.angaben.einstellungen.wiki.zufall[0].unter.as_deref(), Some(bis));
    }
}
