//! Abgeben, zurücknehmen, Vorlagen und Pakete in der App. Alles erfunden.

use super::*;
use kaiserreich_kern::datenordner::{Datenort, Ortsart, Umgebung};
use kaiserreich_kern::kampagne::{Kampagne, Person, Platzsicht, lege_bei};
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::unterschriften::{Antwortsicht, Blattsicht, Stimmsicht};

const K: &str = "kampagne00001";

/// Auch ein selbst gebauter Befehl kommt nur an den eigenen Bogen und nur an
/// Blätter, die ausliegen.
#[test]
fn ein_spieler_unterschreibt_nur_fuer_sich_und_nur_was_ausliegt() {
    let w = crate::archivbefehle::tests::starte();
    let s = w.spieler("bena");
    let umgebung = Umgebung { merkdatei: Some(w._tmp.path().join("Konto/datenort.toml")), ..Default::default() };
    let z = Zustand::neu(umgebung, Some(Datenort { pfad: s.daten.wurzel.clone(), art: Ortsart::Gewaehlt }), false);
    *sperre(&z.spieler) = Some(s.anmeldung.clone());
    *sperre(&z.betrachter) = Betrachter::Spieler { konto: s.kennung.clone(), gruppen: vec![] };
    let ordner = Bogenordner::neu(&s.daten).unwrap();
    let neu = |besitzer: &str| ordner.speichere(None, &Bogen { besitzer: besitzer.into(), ..Bogen::neu("Tinka") }, Wer { wer: besitzer, geraet: "g" }).unwrap().id;
    let (meiner, fremder) = (neu(s.kennung.als_str()), neu("konto-anderes"));
    let regeln = |mein: bool, sitzt: &Kennung, offen: bool, vorlagen: bool, antworten: Vec<Antwortsicht>| {
        let o = Regelordner::neu(&s.daten).unwrap();
        let mut r = o.lies().unwrap();
        let stimme = |g: i64| Some(Stimmsicht { fraktion: "rosen".into(), gezaehlt: g, ..Default::default() });
        // Die Uhr dieses Geräts ging beim letzten Mal weit vor.
        let blatt = |id: &str, aufgedeckt: bool, mein| Blattsicht { id: id.into(), fassung: 3, aufgedeckt, mein, ..Default::default() };
        let blaetter = vec![blatt("zaun", offen, stimme(9_000_000_000_000)), blatt("fremd", false, None)];
        let person = Person { bogen: sitzt.to_string(), ..Default::default() };
        lege_bei(&mut r, &[Sicht { id: K.into(), plaetze: vec![Platzsicht { mein, person: Some(person), ..Default::default() }], blaetter, antraege: vorlagen, antraege_offen: vorlagen, antworten, ..Default::default() }]);
        ablage::schreibe_atomar(&o.pfad(), &serde_json::to_vec(&r).unwrap()).unwrap();
    };
    let ab = |blatt: &str, stand: &str, text: &str| mit_meinem_bogen(&z, K, |k, b| gib_ab(k, b, blatt, stand, text));
    let da = || ordner.lies(&meiner).unwrap();

    regeln(false, &meiner, false, false, vec![]);
    assert!(ab("zaun", u::UNTERSCHRIEBEN, "").is_err(), "ohne Platz");
    regeln(true, &fremder, false, false, vec![]);
    assert!(ab("zaun", u::UNTERSCHRIEBEN, "").is_err(), "ein fremder Bogen");
    assert!(ordner.lies(&fremder).unwrap().abgaben.is_empty());

    regeln(true, &meiner, false, false, vec![]);
    ab("zaun", u::UNTERSCHRIEBEN, "wird nicht aufgehoben").unwrap();
    let a = da().abgaben[0].clone();
    assert_eq!((a.stand.as_str(), a.text.as_str(), a.fassung, a.am), (u::UNTERSCHRIEBEN, "", 3, 9_000_000_000_001));
    for (blatt, stand, text) in [("gibtesnicht", u::UNTERSCHRIEBEN, ""), ("fremd", u::UNTERSCHRIEBEN, ""), ("zaun", u::GESTRICHEN, ""), ("zaun", "quatsch", ""), ("zaun", u::BEDINGUNG, "  "), ("zaun", u::BEDINGUNG, &"a".repeat(u::LAENGSTER_TEXT + 1))] {
        assert!(ab(blatt, stand, text).is_err(), "{blatt} {stand}");
    }
    ab("zaun", u::BEDINGUNG, " Mit Tor ").unwrap();
    assert_eq!((da().abgaben.len(), da().abgaben[0].text.as_str(), da().abgaben[0].am), (1, "Mit Tor", 9_000_000_000_002));
    ab("zaun", "", "").unwrap();
    regeln(true, &meiner, true, false, vec![]);
    assert!(ab("zaun", "", "").is_err(), "offen lässt sich nichts zurücknehmen");
    assert!(ab("zaun", u::GESTRICHEN, "").is_err(), "streichen setzt eine Unterschrift voraus");
    ab("zaun", u::UNTERSCHRIEBEN, "").unwrap();
    ab("zaun", u::GESTRICHEN, "").unwrap();

    // Eigene Vorlagen
    let bringe = |id: &str, name: &str| mit_meinem_bogen(&z, K, |k, b| bringe_ein(k, b, id, name, "Text"));
    assert!(bringe("", "Hecke").is_err(), "noch nicht offen");
    regeln(true, &meiner, true, true, vec![]);
    assert!(bringe("", " ").is_err());
    bringe("", "Hecke").unwrap();
    let v = da().antraege[0].clone();
    bringe(&v.id, "Hohe Hecke").unwrap();
    assert_eq!((da().antraege.len(), da().antraege[0].name.as_str()), (1, "Hohe Hecke"));
    regeln(true, &meiner, true, true, vec![Antwortsicht { id: v.id.clone(), stand: "zurueck".into(), text: "Zu hoch.".into() }]);
    bringe(&v.id, "Niedrige Hecke").unwrap();
    assert_eq!(da().antraege.len(), 2, "nach einer Antwort ist es eine neue");
    let e = eigene(&z, K).unwrap();
    assert_eq!((e.abgaben.len(), e.antraege.len()), (1, 2));
    assert!(matches!(paket_schau(&z, Path::new("x")), Err(Fehler::NurSpielleitung)));
    assert!(matches!(paket_einlesen(&z, Path::new("x")), Err(Fehler::NurSpielleitung)));
}

#[test]
fn ein_paket_wird_gezeigt_gesichert_und_eingelesen() {
    let (tmp, z) = crate::sitzungsbefehle::tests::starte();
    let k = schreibend(&z, |o, _, s| o.speichere(None, &Kampagne { kennung: "honig".into(), ..Kampagne::neu("Honigfest") }, s)).unwrap();
    let o = Kampagnenordner::neu(&z.datenordner().unwrap()).unwrap();
    let pfad = tmp.path().join("Honigfest.kampagne");
    ablage::schreibe_atomar(&pfad, &kampagnenpaket::packe(&o, &k.id, "0").unwrap()).unwrap();
    let schau = paket_schau(&z, &pfad).unwrap();
    assert_eq!((schau.name.as_str(), schau.schon_da.as_str()), ("Honigfest", "Honigfest"));
    assert_eq!(o.alle().len(), 1, "Ansehen legt nichts an");
    let neu = paket_einlesen(&z, &pfad).unwrap();
    assert_ne!(neu, k.id.to_string());
    assert_eq!(o.lies(&k.id).unwrap(), k);
    assert_eq!(o.alle().len(), 2);
    std::fs::write(&pfad, b"kaputt").unwrap();
    assert!(paket_einlesen(&z, &pfad).is_err());
    assert_eq!(o.alle().len(), 2);
}
