//! Prüft das Artikelformat als Ganzes: lesen, schreiben, filtern.

use std::collections::BTreeMap;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::artikel::{Absatz, AbsatzAngaben, Angabe, Artikel, Beziehung, Feld, Wert};
use kaiserreich_kern::kennung::{AbsatzId, Kennung};
use kaiserreich_kern::sicht::{Betrachter, Sicht};
use kaiserreich_kern::zeit::{Weltdatum, Zeitraum};

/// So sieht eine Datei aus, wie sie auch ein Mensch von Hand schreiben könnte.
const ABEL: &str = "---
kaiserreich: 1
id: kanka7038164
titel: Abel Vollach
typ: charakter
sicht: alle
stand: Altstand
tags: [Märtyrer, Orden der Vanatorita]
zeit:
  von: 1186
  bis: 34.7.1215
felder:
  geschlecht: Männlich
  alter: 29
  titel:
    - wert: Herr von Süßwäldchen
      zeit: { von: 1202, bis: 1211 }
    - wert: Gründer des Ordens
      zeit: { von: 1211 }
    - wert: Heimlicher Spion der Marquise
      sicht: spielleiter
    - wert: Träger des Siegels
      sicht: { spieler: [annaanna] }
absaetze:
  geheim1: { sicht: spielleiter }
  gruppe1: { sicht: { gruppen: [heldenrunde] } }
  krieg11: { zeit: { von: 1211-03-05 } }
herkunft:
  kanka: { entity: 7038164, id: 1792174, modul: characters }
erstellt: 2024-12-16T20:40:35Z
geaendert: 2024-12-16T21:02:58Z
eigene_notiz: Das kennt die App nicht, es bleibt trotzdem stehen.
---

<!--^leben01-->
## Frühes Leben

<!--^leben02-->
Abel Vollach wurde im Jahr **1186** geboren. Größe: außergewöhnlich.

<!--^krieg11-->
Im Krieg gründete er den Orden.

<!--^geheim1-->
In Wahrheit arbeitete er für die Marquise.

<!--^gruppe1-->
Die Heldenrunde fand sein Tagebuch.

Dieser Absatz wurde außerhalb der App ergänzt.
";

fn k(s: &str) -> Kennung {
    Kennung::parse(s).unwrap()
}

fn texte(a: &Artikel) -> Vec<&str> {
    a.absaetze.iter().map(|x| x.text.as_str()).collect()
}

fn titel_im_feld(a: &Artikel) -> Vec<String> {
    match a.kopf.felder.get("titel") {
        Some(Feld::Angaben(liste)) => liste
            .iter()
            .map(|x| match &x.wert {
                Wert::Text(t) => t.clone(),
                anderes => panic!("{anderes:?}"),
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[test]
fn von_hand_geschriebene_datei_wird_verstanden() {
    let a = Artikel::lies(ABEL).unwrap();
    assert_eq!(a.kopf.id, k("kanka7038164"));
    assert_eq!(a.kopf.titel, "Abel Vollach");
    assert_eq!(a.kopf.sicht, Sicht::Alle);
    assert_eq!(a.kopf.tags, ["Märtyrer", "Orden der Vanatorita"]);
    let zeit = a.kopf.zeit.clone().unwrap();
    assert_eq!(zeit.von, Some(Weltdatum::jahr(1186)));
    assert_eq!(zeit.bis, Some(Weltdatum::tag(1215, 7, 34)));
    assert_eq!(a.kopf.felder["geschlecht"], Feld::Einfach(Wert::Text("Männlich".into())));
    assert_eq!(a.kopf.felder["alter"], Feld::Einfach(Wert::Ganzzahl(29)));
    assert_eq!(titel_im_feld(&a).len(), 4);
    assert_eq!(a.kopf.herkunft["kanka"]["entity"], 7038164);
    assert_eq!(a.kopf.weitere["eigene_notiz"], "Das kennt die App nicht, es bleibt trotzdem stehen.");
    assert_eq!(a.absaetze.len(), 6);
    assert_eq!(a.absaetze[5].id, None);
    assert_eq!(a.kopf.absaetze[&AbsatzId::parse("krieg11").unwrap()].zeit.as_ref().unwrap().von, Some(Weltdatum::tag(1211, 3, 5)));
}

#[test]
fn schreiben_und_wieder_lesen_ergibt_dasselbe() {
    let a = Artikel::lies(ABEL).unwrap();
    let geschrieben = a.schreibe().unwrap();
    let b = Artikel::lies(&geschrieben).unwrap();
    assert_eq!(a, b);
    assert_eq!(b.schreibe().unwrap(), geschrieben, "zweites Speichern ändert nichts mehr");
    assert!(geschrieben.starts_with("---\nkaiserreich: 1\nid: kanka7038164\ntitel: Abel Vollach\n"), "{geschrieben}");
    assert!(geschrieben.contains("eigene_notiz"));
    assert!(geschrieben.contains("Größe: außergewöhnlich"));
}

#[test]
fn windows_zeilenenden_und_bom() {
    let windows = format!("\u{feff}{}", ABEL.replace('\n', "\r\n"));
    assert_eq!(Artikel::lies(&windows).unwrap(), Artikel::lies(ABEL).unwrap());
}

#[test]
fn heikle_titel_und_texte_ueberstehen_den_kopfbereich() {
    let heikel = [
        "Größe: Maße & Gewicht",
        "\"In Anführungszeichen\"",
        "'einfach'",
        "- beginnt mit Strich",
        "# beginnt mit Raute",
        "1252",
        "ja",
        "no",
        "null",
        "~",
        "true",
        "12:30",
        "Zeile\nUmbruch",
        "  Leerzeichen außen  ",
        "Þórr Ødegård – Çelik Ñandú 龍 🐦‍⬛",
        "{geschweift} [eckig] *stern* &anker !ausruf %prozent @at `tick`",
        "Ende mit Doppelpunkt:",
        "",
        "---",
    ];
    for titel in heikel {
        let mut a = Artikel::neu(titel, "ort");
        a.kopf.tags = vec![titel.to_string(), "Öl".into()];
        a.kopf.stand = Some(titel.to_string());
        a.kopf.felder.insert(titel.to_string(), Feld::Einfach(Wert::Text(titel.to_string())));
        a.absaetze.push(Absatz::neu(format!("Text zu {titel}")));
        let geschrieben = a.schreibe().unwrap();
        let b = Artikel::lies(&geschrieben).unwrap_or_else(|e| panic!("{titel:?}: {e}\n{geschrieben}"));
        assert_eq!(a, b, "{titel:?}\n{geschrieben}");
    }
}

#[test]
fn alle_wertarten_in_feldern() {
    let mut a = Artikel::neu("Werte", "probe");
    let felder: BTreeMap<String, Feld> = [
        ("leer", Feld::Einfach(Wert::Leer)),
        ("wahr", Feld::Einfach(Wert::Wahr(true))),
        ("ganz", Feld::Einfach(Wert::Ganzzahl(-41))),
        ("komma", Feld::Einfach(Wert::Zahl(1.75))),
        ("text", Feld::Einfach(Wert::Text("Öl".into()))),
        ("liste", Feld::Einfach(Wert::Liste(vec!["ä".into(), "ö".into()]))),
        ("leere_liste", Feld::Angaben(vec![])),
        (
            "angaben",
            Feld::Angaben(vec![Angabe {
                wert: Wert::Ganzzahl(3),
                zeit: Some(Zeitraum::von_bis(Some(Weltdatum::monat(1230, 2)), None)),
                sicht: Some(Sicht::Auswahl { spieler: vec![k("annaanna")], gruppen: vec![k("heldenrunde")] }),
                rolle: Some("Hüterin".into()),
                ehemalig: false,
            }]),
        ),
    ]
    .into_iter()
    .map(|(name, feld)| (name.to_string(), feld))
    .collect();
    a.kopf.felder = felder;
    a.kopf.unter = Some("Spieler Charakter".into());
    a.kopf.beziehungen = vec![
        Beziehung { art: "eltern".into(), ziel: k("mutter01"), name: None, zeit: None, sicht: None },
        Beziehung { art: "eigenes".into(), ziel: k("freund01"), name: Some("Schwurbruder".into()), zeit: Some(Zeitraum::von_bis(Some(Weltdatum::jahr(1230)), None)), sicht: Some(Sicht::Spielleiter) },
    ];
    let b = Artikel::lies(&a.schreibe().unwrap()).unwrap();
    assert_eq!(a, b);
}

#[test]
fn fehlerhafte_dateien_werden_klar_gemeldet() {
    assert!(matches!(Artikel::lies("Nur Text ohne Kopf."), Err(Fehler::KeinKopf)));
    assert!(matches!(Artikel::lies("---\ntitel: Kein Ende"), Err(Fehler::KeinKopf)));
    assert!(matches!(Artikel::lies("---\n- nur\n- liste\n---\n"), Err(Fehler::KopfUnlesbar(_))));
    assert!(matches!(Artikel::lies("---\ntitel: [unfertig\n---\n"), Err(Fehler::KopfUnlesbar(_))));
    assert!(matches!(Artikel::lies("---\nkaiserreich: 1\ntitel: Ohne Kennung\n---\n"), Err(Fehler::KopfUnlesbar(_))));
    let zukunft = ABEL.replace("kaiserreich: 1", "kaiserreich: 7");
    assert!(matches!(Artikel::lies(&zukunft), Err(Fehler::FormatZuNeu { gefunden: 7, .. })));
    let falsche_id = ABEL.replace("id: kanka7038164", "id: Abel Vollach");
    assert!(matches!(Artikel::lies(&falsche_id), Err(Fehler::KopfUnlesbar(_))));
}

#[test]
fn fehlende_sicht_heisst_geheim() {
    let ohne = ABEL.replace("sicht: alle\n", "");
    let a = Artikel::lies(&ohne).unwrap();
    assert_eq!(a.kopf.sicht, Sicht::Spielleiter);
    assert!(a.fuer(&Betrachter::Zuschauer).is_none());
}

#[test]
fn spielleitung_sieht_alles() {
    let a = Artikel::lies(ABEL).unwrap();
    assert_eq!(a.fuer(&Betrachter::Spielleiter).unwrap(), a);
}

#[test]
fn zuschauer_sehen_nur_oeffentliches() {
    let a = Artikel::lies(ABEL).unwrap();
    let z = a.fuer(&Betrachter::Zuschauer).unwrap();
    assert_eq!(
        texte(&z),
        [
            "## Frühes Leben",
            "Abel Vollach wurde im Jahr **1186** geboren. Größe: außergewöhnlich.",
            "Im Krieg gründete er den Orden.",
            "Dieser Absatz wurde außerhalb der App ergänzt.",
        ]
    );
    assert_eq!(titel_im_feld(&z), ["Herr von Süßwäldchen", "Gründer des Ordens"]);
    let datei = z.schreibe().unwrap();
    for geheimes in ["Marquise", "Tagebuch", "Siegel", "annaanna", "heldenrunde", "spielleiter", "geheim1", "gruppe1", "eigene_notiz", "entity", "herkunft"] {
        assert!(!datei.contains(geheimes), "„{geheimes}“ darf nicht ausgeliefert werden:\n{datei}");
    }
    assert!(datei.contains("krieg11"), "Zeitangaben sichtbarer Absätze bleiben");
}

#[test]
fn spieler_sehen_ihre_freigaben_aber_nicht_die_der_anderen() {
    let a = Artikel::lies(ABEL).unwrap();
    let anna = Betrachter::Spieler { konto: k("annaanna"), gruppen: vec![] };
    let ben = Betrachter::Spieler { konto: k("benbenben"), gruppen: vec![k("heldenrunde")] };

    let fuer_anna = a.fuer(&anna).unwrap();
    assert!(titel_im_feld(&fuer_anna).contains(&"Träger des Siegels".to_string()));
    assert!(!texte(&fuer_anna).contains(&"Die Heldenrunde fand sein Tagebuch."));

    let fuer_ben = a.fuer(&ben).unwrap();
    assert!(!titel_im_feld(&fuer_ben).contains(&"Träger des Siegels".to_string()));
    assert!(texte(&fuer_ben).contains(&"Die Heldenrunde fand sein Tagebuch."));
    for sicht in [&fuer_anna, &fuer_ben] {
        assert!(!sicht.schreibe().unwrap().contains("Marquise"));
    }
}

#[test]
fn artikel_nur_fuer_bestimmte_spieler() {
    let mut a = Artikel::lies(ABEL).unwrap();
    a.kopf.sicht = Sicht::Auswahl { spieler: vec![k("annaanna"), k("carlcarl")], gruppen: vec![] };
    let anna = Betrachter::Spieler { konto: k("annaanna"), gruppen: vec![] };
    let ben = Betrachter::Spieler { konto: k("benbenben"), gruppen: vec![] };
    assert!(a.fuer(&ben).is_none());
    assert!(a.fuer(&Betrachter::Zuschauer).is_none());
    let datei = a.fuer(&anna).unwrap().schreibe().unwrap();
    assert!(!datei.contains("carlcarl"), "Anna erfährt nicht, wer sonst eingeweiht ist");
}

#[test]
fn die_welt_im_gewaehlten_jahr() {
    let a = Artikel::lies(ABEL).unwrap();
    assert!(!a.besteht_am(&Weltdatum::jahr(1185)));
    assert!(a.besteht_am(&Weltdatum::jahr(1200)));
    assert!(!a.besteht_am(&Weltdatum::jahr(1252)));

    let im_jahr_1205 = a.zum_zeitpunkt(&Weltdatum::jahr(1205));
    assert!(titel_im_feld(&im_jahr_1205).contains(&"Herr von Süßwäldchen".to_string()));
    assert!(!titel_im_feld(&im_jahr_1205).contains(&"Gründer des Ordens".to_string()));
    assert!(!texte(&im_jahr_1205).contains(&"Im Krieg gründete er den Orden."));

    let im_jahr_1213 = a.zum_zeitpunkt(&Weltdatum::jahr(1213));
    assert!(!titel_im_feld(&im_jahr_1213).contains(&"Herr von Süßwäldchen".to_string()));
    assert!(texte(&im_jahr_1213).contains(&"Im Krieg gründete er den Orden."));
}

#[test]
fn speichern_vergibt_fehlende_absatz_ids_und_raeumt_auf() {
    let tmp = tempfile::tempdir().unwrap();
    let pfad = tmp.path().join("artikel").join("charakter").join("Abel Vollach.md");
    let mut a = Artikel::lies(ABEL).unwrap();
    a.absaetze.retain(|x| x.text != "In Wahrheit arbeitete er für die Marquise.");
    a.kopf.absaetze.insert(AbsatzId::parse("leer01").unwrap(), AbsatzAngaben::default());
    let vorher = a.kopf.geaendert;
    a.speichere_datei(&pfad).unwrap();

    let b = Artikel::lies_datei(&pfad).unwrap();
    assert_eq!(a, b);
    assert!(b.absaetze.iter().all(|x| x.id.is_some()));
    assert!(!b.kopf.absaetze.contains_key(&AbsatzId::parse("geheim1").unwrap()), "Angaben zu gelöschten Absätzen verschwinden");
    assert!(!b.kopf.absaetze.contains_key(&AbsatzId::parse("leer01").unwrap()));
    assert!(b.kopf.geaendert > vorher);
    assert_eq!(b.kopf.id, k("kanka7038164"), "die Kennung bleibt für immer");
}
