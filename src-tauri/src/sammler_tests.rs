//! Abnahme des Datensammlers (Schritt 13) von Ende zu Ende: ein echter
//! Dienst auf diesem PC, die Spielleitung und Spieler mit eigenem
//! Datenordner, ein Spieler an zwei Geräten. Alles erfunden.

use super::*;
use crate::archivbefehle::tests::{Welt, alles, starte};
use kaiserreich_kern::sammler::{Ereignis, Zaehlerdatei};

const TITEL: &str = "Brueckenzoll von Wehrstein";

fn zeit(tag: &str) -> kaiserreich_kern::nutzung::Zeitpunkt {
    format!("{tag}T12:00:00Z").parse().unwrap()
}

fn lese(d: &mut Zaehlerdatei, tag: &str, kennung: &str) {
    d.zaehle(zeit(tag), &Ereignis::Gelesen { bereich: "b".into(), kennung: kennung.into(), titel: TITEL.into(), typ: "welt".into(), unter: None, sekunden: 12, neu: true });
}

fn spielerweg(w: &Welt, sitzung: &str) -> Weg {
    Weg::Spieler { fern: w.fern(), sitzung: sitzung.to_string() }
}

fn spielleitungsweg(w: &Welt) -> Weg {
    Weg::Spielleitung { fern: w.fern(), anmeldung: format!("Bearer {}", w.zugang.schluessel) }
}

#[test]
fn zwei_geraete_eines_spielers_zaehlen_zusammen_und_die_spielleitung_sieht_alles() {
    let w = starte();
    let bena = w.spieler("bena");
    let konto = bena.kennung.als_str().to_string();
    let weg = spielerweg(&w, &bena.sitzung);
    let s = &bena.anmeldung.schluessel;

    // Der PC und der Stick desselben Kontos zählen je für sich.
    let mut pc = bena.daten.lies_zaehler(&konto);
    let mut stick = Zaehlerdatei { ich: "stick".into(), ..bena.daten.lies_zaehler(&konto) };
    assert_ne!(pc.ich, stick.ich);
    pc.zaehle(zeit("2027-01-04"), &Ereignis::Aktiv(200));
    lese(&mut pc, "2027-01-04", "zoll");
    stick.zaehle(zeit("2027-01-04"), &Ereignis::Aktiv(150));
    lese(&mut stick, "2027-01-04", "zoll");
    lese(&mut stick, "2027-01-05", "wehrstein");

    assert!(gleiche_datei_ab(&weg, s, &mut pc).unwrap());
    assert!(gleiche_datei_ab(&weg, s, &mut stick).unwrap());
    // Der PC holt beim nächsten Mal, was der Stick gezählt hat; ein weiterer
    // Abgleich ändert nichts mehr und zählt nichts doppelt.
    assert!(gleiche_datei_ab(&weg, s, &mut pc).unwrap());
    assert!(!gleiche_datei_ab(&weg, s, &mut pc).unwrap());
    assert!(!gleiche_datei_ab(&weg, s, &mut stick).unwrap());
    let werte = pc.stand.jahr("2027").werte("2027", 5);
    assert_eq!((werte.sekunden, werte.lesungen, werte.gelesene_artikel, werte.streak_tage), (350, 3, 2, 1));
    assert_eq!(pc.stand, stick.stand);

    // Auf dem Server liegt nichts Lesbares.
    let roh = alles(&w.dienstdaten.join("zaehler"));
    assert!(!roh.is_empty());
    for klar in ["brueckenzoll", "wehrstein", "zoll", "2027-01-04", "lesungen", "sekunden"] {
        assert!(!roh.contains(klar), "{klar} steht im Klartext auf dem Server");
    }

    // Die Spielleitung zählt selbst mit und öffnet die Stände aller Spieler.
    let sl_schluessel = Schluessel::neu();
    let mut sl = w.spielleitung.lies_zaehler("spielleitung");
    sl.zaehle(zeit("2027-01-04"), &Ereignis::Aktiv(400));
    gleiche_datei_ab(&spielleitungsweg(&w), &sl_schluessel, &mut sl).unwrap();
    let (liste, sammeln) = alle_staende(&w.spielleitung, &w.fern(), &w.zugang).unwrap();
    assert!(sammeln);
    assert_eq!(liste.len(), 1, "die Spielleitung steht nicht unter den Konten");
    let (k, name, stand) = &liste[0];
    assert_eq!((k.as_str(), name.as_str()), (konto.as_str(), "bena"));
    assert_eq!(stand.as_ref().unwrap().jahr("2027").werte("2027", 5).gelesene_artikel, 2);
    // Der eigene Stand der Spielleitung kommt wieder zurück.
    let mut zweites_geraet = Zaehlerdatei { ich: "laptop".into(), ..w.spielleitung.lies_zaehler("spielleitung") };
    zweites_geraet.stand = Default::default();
    gleiche_datei_ab(&spielleitungsweg(&w), &sl_schluessel, &mut zweites_geraet).unwrap();
    assert_eq!(zweites_geraet.stand.jahr("2027").werte("2027", 5).sekunden, 400);
}

#[test]
fn ein_spieler_kann_fremde_staende_weder_lesen_noch_ueberschreiben() {
    let w = starte();
    let bena = w.spieler("bena");
    let cora = w.spieler("cora");
    let mut b = bena.daten.lies_zaehler(bena.kennung.als_str());
    lese(&mut b, "2027-02-01", "zoll");
    gleiche_datei_ab(&spielerweg(&w, &bena.sitzung), &bena.anmeldung.schluessel, &mut b).unwrap();

    // Cora bekommt über ihre Sitzung nur ihren eigenen (leeren) Stand.
    let (fremd, _) = hole(&spielerweg(&w, &cora.sitzung), &cora.anmeldung.schluessel, cora.kennung.als_str()).unwrap();
    assert!(fremd.is_none());
    // Schickt sie etwas, landet es unter ihrem Konto, nicht unter Benas.
    let mut c = cora.daten.lies_zaehler(cora.kennung.als_str());
    lese(&mut c, "2027-02-01", "wehrstein");
    gleiche_datei_ab(&spielerweg(&w, &cora.sitzung), &cora.anmeldung.schluessel, &mut c).unwrap();
    let (liste, _) = alle_staende(&w.spielleitung, &w.fern(), &w.zugang).unwrap();
    assert_eq!(liste.len(), 2);
    for (k, _, stand) in &liste {
        let gelesen = stand.as_ref().unwrap().jahr("2027").werte("2027", 5).meistgelesen;
        let erwartet = if k == bena.kennung.als_str() { "zoll" } else { "wehrstein" };
        assert_eq!(gelesen[0].kennung, erwartet);
    }
    // Ohne Sitzung gibt es nichts.
    assert!(hole(&spielerweg(&w, "falsch"), &cora.anmeldung.schluessel, cora.kennung.als_str()).is_err());
}

#[test]
fn der_schalter_der_spielleitung_haelt_die_zaehler_der_spieler_an() {
    let w = starte();
    let bena = w.spieler("bena");
    let weg = spielerweg(&w, &bena.sitzung);
    let mut b = bena.daten.lies_zaehler(bena.kennung.als_str());
    b.zaehle(zeit("2027-03-01"), &Ereignis::Aktiv(60));
    gleiche_datei_ab(&weg, &bena.anmeldung.schluessel, &mut b).unwrap();
    assert!(b.sammeln);

    let (s, t) = w.fern().rufe_roh("PUT", "/admin/zaehler/sammeln", format!("Bearer {}", w.zugang.schluessel), Some(json!({ "aus": true }))).unwrap();
    assert_eq!(s, 200, "{t}");
    gleiche_datei_ab(&weg, &bena.anmeldung.schluessel, &mut b).unwrap();
    assert!(!b.sammeln);
    b.zaehle(zeit("2027-03-01"), &Ereignis::Aktiv(60));
    assert_eq!(b.stand.jahr("2027").werte("2027", 5).sekunden, 60, "ausgeschaltet zählt nichts");
    // Was schon gezählt ist, bleibt erhalten und lesbar.
    let (liste, sammeln) = alle_staende(&w.spielleitung, &w.fern(), &w.zugang).unwrap();
    assert!(!sammeln);
    assert_eq!(liste[0].2.as_ref().unwrap().jahr("2027").werte("2027", 5).sekunden, 60);
}
