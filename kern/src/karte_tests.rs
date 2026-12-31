//! Die Landkarte (0.6.20): was beim Spieler ankommt. Alles ist erfunden.

use std::collections::BTreeMap;

use super::*;
use crate::bogen::{Bogen, Vereinbar};
use crate::kampagne::{self, Kampagne, Platz, Sicht, Tor};
use crate::kennung::Kennung;
use crate::regelwerk::Regelwerk;

const KONTO: &str = "konto00000001";
const GAST: &str = "konto00000002";
const FIGUR: &str = "figur00000001";
/// Jeder dieser Texte steht nur dort, wo Spieler ihn nie sehen.
const GEHEIM: &str = "GEHEIM";

fn besitzer(id: &str, name: &str) -> Besitzer {
    Besitzer { id: id.into(), kennung: format!("kennung-{id}"), name: name.into(), farbe: "#336699".into(), wappen: format!("bild-{id}.png"), fraktion: format!("{GEHEIM}-fraktion"), ..Default::default() }
}

fn provinz(id: &str, bei: &str, offen: bool) -> Provinz {
    Provinz { id: id.into(), kennung: format!("{GEHEIM}-{id}"), name: if offen { format!("Provinz {id}") } else { format!("{GEHEIM} {id}") }, besitzer: bei.into(), umriss: vec!["0,0 100,0 100,100".into()], nachbarn: vec![GEHEIM.into()], landschaft: GEHEIM.into(), bedeutung: GEHEIM.into(), kaestchen: true, notiz: GEHEIM.into(), offen, ..Default::default() }
}

fn karte() -> Karte {
    Karte {
        id: "karte1".into(),
        name: "Seenland".into(),
        bild: "bild-grund.jpg".into(),
        breite_km: 4711,
        offen: true,
        ortszeichen: vec![Ortszeichen { id: "hafen".into(), bild: "bild-hafen.png".into(), ..Default::default() }, Ortszeichen { id: "festung".into(), bild: "bild-GEHEIM-festung.png".into(), ..Default::default() }],
        kartenbesitzer: vec![
            besitzer("fischer", "Fischer"),
            Besitzer { unbekannt: true, wappen: "bild-GEHEIM-wappen.png".into(), wappen_spieler: "bild-frage.png".into(), ..besitzer("GEHEIM-b", "GEHEIM Moorkönig") },
            Besitzer { wappen: "bild-GEHEIM-dritter.png".into(), ..besitzer("GEHEIM-c", "GEHEIM Dritter") },
        ],
        provinzen: vec![provinz("ufer", "fischer", true), provinz("moor", "GEHEIM-b", true), provinz("versteckt", "GEHEIM-c", false)],
        orte: vec![
            Ort { id: "o1".into(), kennung: GEHEIM.into(), name: "Steg".into(), art: "hafen".into(), provinz: GEHEIM.into(), stichpunkte: "Riecht nach Fisch".into(), artikel: "welt/steg".into(), x: 10, y: 20, offen: true, notiz: GEHEIM.into(), ..Default::default() },
            Ort { id: "o2".into(), name: "GEHEIM Turm".into(), art: "festung".into(), einwohner: 7, ..Default::default() },
        ],
        pins: vec![Pin { id: "p1".into(), kennung: GEHEIM.into(), name: "Alma".into(), bild: "bild-alma.jpg".into(), offen: true, notiz: GEHEIM.into(), ..Default::default() }, Pin { id: "GEHEIM-p".into(), name: "GEHEIM Bote".into(), bild: "bild-GEHEIM-bote.jpg".into(), ..Default::default() }],
        wege: vec![crate::reise::Weg { id: "GEHEIM-weg".into(), von: "o1".into(), nach: "o2".into(), km: 1234, art: "GEHEIM".into(), notiz: GEHEIM.into(), ..Default::default() }],
        reisearten: vec![crate::reise::Reiseart { id: "GEHEIM-r".into(), name: "GEHEIM Drache".into(), luft: 4321, ..Default::default() }],
        zuschlaege: vec![crate::reise::Zuschlag { id: "GEHEIM-z".into(), name: "GEHEIM Sturm".into(), wann: GEHEIM.into(), tage: 2, ..Default::default() }],
        wechsel: vec![Wechsel { id: "w1".into(), am: 815_815, tag: "GEHEIM 3. Mai".into(), provinz: "ufer".into(), von: "GEHEIM-c".into(), nach: "fischer".into(), ..Default::default() }],
        ..Default::default()
    }
}

fn welt() -> (Kampagne, BTreeMap<String, Bogen>) {
    let mut b = Bogen::neu("Hanne");
    b.id = Kennung::parse(FIGUR).unwrap();
    b.besitzer = KONTO.into();
    b.art = "charakter".into();
    let mut k = Kampagne::neu("Seenot");
    k.stand = "laeuft".into();
    k.eingeladen = vec![crate::kampagne::Nennung { id: GAST.into(), ..Default::default() }];
    k.plaetze = vec![Platz { id: "platz1".into(), bogen: FIGUR.into(), ..Default::default() }, Platz { id: "platz2".into(), ..Default::default() }];
    k.start.an = true;
    k.start.tore = vec![Tor { id: "t1".into(), art: "auftrag".into(), ..Default::default() }, Tor { id: "t2".into(), art: "karte".into(), titel: "Lagetisch".into(), bild: "bild-tisch.jpg".into(), ..Default::default() }];
    k.karten = vec![karte()];
    (k, [(FIGUR.to_string(), b)].into())
}

fn schick(k: &Kampagne, b: &BTreeMap<String, Bogen>, konto: &str, sieht: &dyn Fn(&str) -> bool) -> (Sicht, String) {
    // Durch dasselbe Paket wie auf dem Weg zum Server.
    let mut r = Regelwerk::leer("test");
    let s = kampagne::sicht(k, konto, b, &Regelwerk::leer("test"), sieht).unwrap();
    kampagne::lege_bei(&mut r, std::slice::from_ref(&s));
    let text = r.text();
    assert_eq!(kampagne::beigelegt(&r), [s.clone()], "was verschickt wird, kommt auch so an");
    (s, text)
}

#[test]
fn in_den_verschickten_daten_steht_nichts_verdecktes() {
    let (k, b) = welt();
    let (s, text) = schick(&k, &b, KONTO, &|_| true);
    for wort in [GEHEIM, "Moorkönig", "4711", "815815", "815_815", "kennung-", "breite_km", "wechsel", "notiz", "nachbarn", "fraktion\"", "unbekannt", "3. Mai"] {
        assert!(!text.contains(wort), "„{wort}“ steht in dem, was der Spieler bekommt");
    }
    assert!(s.dateien().iter().all(|d| !d.contains(GEHEIM)));
    let x = &s.karten[0];
    assert_eq!((x.provinzen.len(), x.orte.len(), x.pins.len(), x.ortszeichen.len()), (2, 1, 1, 1));
    // Der Unbekannte: nur Fragezeichen, sein Wappen dazu und die Farbe.
    assert_eq!(x.kartenbesitzer[1], Besitzersicht { id: "b2".into(), name: "?".into(), farbe: "#336699".into(), wappen: "bild-frage.png".into() });
    assert_eq!(x.provinzen[1].besitzer, "b2");
    // Wer keine sichtbare Provinz hält, fehlt ganz.
    assert_eq!(x.kartenbesitzer.len(), 2);
    for bild in ["bild-grund.jpg", "bild-fischer.png", "bild-frage.png", "bild-hafen.png", "bild-alma.jpg", "bild-tisch.jpg"] {
        assert!(s.dateien().contains(bild), "{bild} fehlt");
    }
    // Unbekannt ist nicht null.
    assert!(!text.contains("einwohner"));
}

#[test]
fn ohne_wappen_fuer_die_spieler_reist_das_echte_trotzdem_nicht() {
    let (mut k, b) = welt();
    k.karten[0].kartenbesitzer[1].wappen_spieler.clear();
    let (s, text) = schick(&k, &b, KONTO, &|_| true);
    assert!(!text.contains(GEHEIM));
    assert_eq!(s.karten[0].kartenbesitzer[1].wappen, "");
}

#[test]
fn der_verweis_ins_wiki_reist_nur_mit_wenn_er_den_artikel_sieht() {
    let (k, b) = welt();
    assert_eq!(schick(&k, &b, KONTO, &|_| true).0.karten[0].orte[0].artikel, "welt/steg");
    let (s, text) = schick(&k, &b, KONTO, &|_| false);
    assert_eq!(s.karten[0].orte[0].artikel, "");
    assert!(!text.contains("welt/steg"));
}

#[test]
fn ohne_platz_oder_solange_sie_verdeckt_ist_gibt_es_keine_karte_und_keinen_zugang() {
    let (mut k, b) = welt();
    let (s, _) = schick(&k, &b, KONTO, &|_| true);
    // Eine ältere App bekommt ihre Zugänge wie bisher, den neuen kennt sie nicht.
    assert_eq!(s.start.tore.iter().map(|t| t.art.as_str()).collect::<Vec<_>>(), ["auftrag"]);
    assert_eq!(s.zugaenge.iter().map(|t| t.art.as_str()).collect::<Vec<_>>(), ["auftrag", "karte"]);
    let (gast, text) = schick(&k, &b, GAST, &|_| true);
    assert!(gast.karten.is_empty() && gast.zugaenge.is_empty() && !text.contains("Lagetisch") && !text.contains("Seenland"));
    k.karten[0].offen = false;
    let (zu, text) = schick(&k, &b, KONTO, &|_| true);
    assert!(zu.karten.is_empty() && zu.zugaenge.is_empty() && !text.contains("Lagetisch") && !text.contains("Seenland"));
}

#[test]
fn eine_kampagne_ohne_karte_sieht_aus_wie_vorher() {
    let (mut k, b) = welt();
    k.karten.clear();
    k.start.tore.pop();
    assert!(!k.text().contains("karten"));
    let text = schick(&k, &b, KONTO, &|_| true).1;
    assert!(!text.contains("karten") && !text.contains("zugaenge"));
}

#[test]
fn jedes_bild_der_karte_gehoert_zur_kampagne() {
    let (mut k, _) = welt();
    let da: BTreeSet<String> = k.dateien().into_iter().map(String::from).collect();
    assert_eq!(da.len(), 10);
    assert_eq!(k.dateien_mut().into_iter().map(|d| d.clone()).collect::<BTreeSet<_>>(), da);
}

#[test]
fn ein_ring_braucht_drei_punkte_auf_dem_bild() {
    let r = ring(&[(0.0, 0.0), (12.345, 100.0), (50.0, 1.5)]).unwrap();
    assert_eq!(r, "0,0 1235,10000 5000,150");
    assert_eq!(punkte(&r)[2], (50.0, 1.5));
    assert!(ring(&[(0.0, 0.0), (1.0, 1.0)]).is_none());
    assert!(ring(&[(0.0, 0.0), (1.0, 1.0), (101.0, 2.0)]).is_none());
    assert!(ring(&[(0.0, 0.0), (1.0, 1.0), (f64::NAN, 2.0)]).is_none());
}

/// Der Schalter für die Karte in klein (0.6.22) kommt bei den Spielern an.
#[test]
fn die_abgeschaltete_vorschau_reist_mit() {
    let (mut k, b) = welt();
    assert!(!k.text().contains("kartenvorschau") && !schick(&k, &b, KONTO, &|_| true).1.contains("kartenvorschau"));
    k.ohne_kartenvorschau = true;
    let s = schick(&k, &b, KONTO, &|_| true).0;
    assert!(s.ohne_kartenvorschau && s.karten.len() == 1);
}
