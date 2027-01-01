//! Abnahme der Spiele von Ende zu Ende: ein echter Dienst auf diesem PC, zwei
//! Spieler, einer davon an zwei Geräten. Alles erfunden.

use super::*;
use crate::archivbefehle::tests::{alles, starte};
use crate::raetselbefehle::hole_ergebnisse;
use kaiserreich_kern::kaiserleliste::Ergebnisliste;
use kaiserreich_kern::raetsel::Raetselplan;
use kaiserreich_kern::spiele::{Gruppe, Hoeherrunde, Spieleplan, Spieltag, Stoff, Stueck};

/// Zwanzig erfundene Artikel, deren Länge von Karte zu Karte steigt.
fn fassung_mit(f: &Spielefassung, tage: &[&str]) -> Spielefassung {
    let karten: Vec<(String, i64)> = (0..20).map(|i| (format!("f{i}"), 100 * (i + 1))).collect();
    let mut f = f.clone();
    f.tage = tage.iter().map(|t| (t.to_string(), Spieltag { hoeher: Some(Hoeherrunde { thema: "laenge-orte".into(), karten: karten.clone() }), ..Default::default() })).collect();
    f
}

struct Person {
    weg: Weg,
    daten: Datenordner,
    konto: String,
    bereich: String,
    name: String,
}

impl Person {
    fn spiele(&self, f: &Spielefassung, tag: &str, zuege: &[bool]) {
        let mut a = self.daten.lies_spielestand(&self.konto);
        let s = a.bereiche.entry(self.bereich.clone()).or_default();
        for hoeher in zuege {
            let n = s.spiel(tag, Spielart::Hoeher).map_or(0, |x| x.schritte.len());
            s.entscheide(&f.tage[tag], tag, n, *hoeher).unwrap();
        }
        self.daten.schreibe_spielestand(&self.konto, &a).unwrap();
    }
    fn rekord(&self, monat: &str, punkte: u32) {
        let mut a = self.daten.lies_spielestand(&self.konto);
        let z = &mut a.bereiche.entry(self.bereich.clone()).or_default().zeit;
        z.offen.insert(monat.into(), punkte);
        self.daten.schreibe_spielestand(&self.konto, &a).unwrap();
    }
    fn gleiche_ab(&self, f: &Spielefassung, tag: &str) -> Mitspielende {
        gleiche_ab(&self.weg, &self.daten, &self.konto, &self.name, &self.bereich, f, tag).unwrap()
    }
    fn stand(&self) -> Bereichsstand {
        self.daten.lies_spielestand(&self.konto).bereiche.remove(&self.bereich).unwrap_or_default()
    }
}

#[test]
fn ergebnisse_rekorde_und_ranglisten_ueber_den_dienst() {
    let w = starte();
    let heute = heute();
    let gestern = tag_plus(&heute, -1);
    let id = w.bereich.angaben.id.als_str().to_string();
    w.spielleitung.bereite_raetsel(&heute).unwrap();
    let echt = w.spielleitung.bereitgelegte_spiele(&w.bereich).unwrap();
    let f = fassung_mit(&echt, &[&gestern, &heute]);
    let person = |name: &str| {
        let s = w.spieler(name);
        Person { weg: Weg::Spieler { fern: w.fern(), sitzung: s.sitzung.clone() }, daten: s.daten, konto: s.kennung.als_str().into(), bereich: id.clone(), name: name.into() }
    };
    let (bena, cora) = (person("bena"), person("cora"));
    let anmeldung = format!("Bearer {}", w.zugang.schluessel);
    let sl = Person { weg: Weg::Spielleitung { fern: w.fern(), anmeldung: anmeldung.clone() }, daten: w.spielleitung.clone(), konto: "spielleitung".into(), bereich: id.clone(), name: "Spielleitung".into() };

    bena.spiele(&f, &heute, &[true, true, false]);
    assert_eq!(bena.gleiche_ab(&f, &heute), BTreeMap::from([(Spielart::Hoeher, vec![])]));
    sl.spiele(&f, &heute, &[false]);
    assert_eq!(sl.gleiche_ab(&f, &heute)[&Spielart::Hoeher], [Mitspieler { konto: bena.konto.clone(), name: "bena".into(), punkte: 2, geloest: false }]);

    // Cora ist mittendrin: Sie erfährt nichts, und ihr Laptop spielt dort weiter.
    cora.spiele(&f, &heute, &[true, true, true]);
    assert!(cora.gleiche_ab(&f, &heute).is_empty());
    let tmp = tempfile::tempdir().unwrap();
    let sitzung = match &cora.weg {
        Weg::Spieler { sitzung, .. } => sitzung.clone(),
        _ => unreachable!(),
    };
    let laptop = Person { weg: Weg::Spieler { fern: w.fern(), sitzung }, daten: Datenordner::neu(tmp.path().join("laptop")), konto: cora.konto.clone(), bereich: id.clone(), name: "cora".into() };
    assert!(laptop.gleiche_ab(&f, &heute).is_empty());
    assert_eq!(laptop.stand().spiel(&heute, Spielart::Hoeher).unwrap().schritte.len(), 3);
    laptop.spiele(&f, &heute, &[true, false]);
    let alle = &laptop.gleiche_ab(&f, &heute)[&Spielart::Hoeher];
    assert_eq!(alle.iter().map(|m| (m.name.as_str(), m.punkte)).collect::<Vec<_>>(), [("bena", 2), ("Spielleitung", 0)]);
    cora.gleiche_ab(&f, &heute);
    assert_eq!(cora.stand().spiel(&heute, Spielart::Hoeher).unwrap().punkte, 4);

    // Gestern offline gespielt: Es zählt für gestern. Ein zweiter Rekord nimmt den Tag davor.
    bena.spiele(&f, &gestern, &[true; 19]);
    sl.spiele(&f, &gestern, &[true, false]);
    sl.gleiche_ab(&f, &heute);
    bena.rekord(&heute[..7], 7);
    bena.gleiche_ab(&f, &heute);
    assert_eq!(bena.stand().zeit.gemeldet.get(&heute), Some(&7));
    bena.rekord(&gestern[..7], 9);
    bena.gleiche_ab(&f, &heute);
    assert_eq!(bena.stand().zeit.gemeldet.get(&gestern), Some(&9));
    bena.gleiche_ab(&f, &heute);
    let s = bena.stand();
    assert!(s.tage.values().flat_map(|t| t.values()).all(|e| e.gesendet) && s.zeit.offen.is_empty());

    // Die Spielleitung holt nur, was vorbei ist, und beim zweiten Mal nichts doppelt.
    let hole = |da: &Ergebnisliste| hole_ergebnisse(&w.spielleitung, &w.fern(), &anmeldung, da, &heute).unwrap().unwrap();
    let da = hole(&hole(&Ergebnisliste::default()));
    let mut zeilen: Vec<_> = da.zeilen.iter().map(|z| (z.art.as_str(), z.zuege, z.geloest)).collect();
    zeilen.sort();
    assert!(da.zeilen.iter().all(|z| z.tag == gestern));
    assert_eq!(zeilen, [("hoeher", 1, false), ("hoeher", 19, true), ("zeitstrahl", 9, true)]);
    w.spielleitung.speichere_kaiserle_ergebnisse(&da).unwrap();
    w.spielleitung.bereite_raetsel(&heute).unwrap();
    let r = w.spielleitung.bereitgelegte_spiele(&w.bereich).unwrap().ranglisten.unwrap();
    assert_eq!(r.bis, gestern);
    let t = rangliste::tafel(&r, Liste::Hoeher, "spielleitung", &heute);
    assert_eq!(t.gesamt.iter().map(|p| (p.platz, p.wertung.punkte, p.ich)).collect::<Vec<_>>(), [(1, 19, false), (2, 1, true)]);
    assert_eq!(rangliste::tafel(&r, Liste::Zeitstrahl, "", &heute).gesamt[0].wertung.punkte, 9);

    // Auf dem Server steht nichts davon lesbar.
    let roh = alles(&w.dienstdaten.join("raetsel"));
    for klar in ["schritte", "punkte", "bena\"", "laenge", "\"f1\""] {
        assert!(!roh.contains(klar), "{klar} steht im Klartext auf dem Server");
    }
}

#[test]
fn die_plaetze_im_dienst_sind_wie_die_von_kaiserle() {
    // Der Dienst nimmt nur kleine Buchstaben, Ziffern und Striche.
    for art in SPIELARTEN {
        let fach = stand::fach("01kabcdefgh", art);
        assert!(fach.len() <= 80 && fach.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'), "{fach}");
    }
}

#[test]
fn der_plan_entsteht_neben_kaiserle_und_laesst_dessen_datei_in_ruhe() {
    let stoff: Stoff = (0..30)
        .map(|i| (format!("f{i}"), Stueck { titel: format!("Figur {i}"), typ: "lebewesen".into(), gruppe: Some(Gruppe::Charaktere), woerter: 50 + i * i, bild: true, ..Default::default() }))
        .collect();
    let mut p = Spieleplan::default();
    p.pflege(&stoff, &Raetselplan::default(), "2027-01-01");
    let w = starte();
    let datei = |n: &str| w.bereich.ordner.join(n);
    w.spielleitung.bereite_raetsel(&heute()).unwrap();
    let vorher = std::fs::read(datei(kaiserreich_kern::raetsel::PLANDATEI)).unwrap();
    assert!(datei(spiele::PLANDATEI).is_file());
    w.spielleitung.bereite_spiele_fuer(&w.bereich, &stoff, None, &heute()).unwrap();
    assert_eq!(std::fs::read(datei(kaiserreich_kern::raetsel::PLANDATEI)).unwrap(), vorher);
    // Eine beschädigte Datei wird nie überschrieben.
    std::fs::write(datei(spiele::PLANDATEI), b"kaputt").unwrap();
    assert!(w.spielleitung.bereite_spiele_fuer(&w.bereich, &stoff, None, &heute()).is_err());
    assert_eq!(std::fs::read(datei(spiele::PLANDATEI)).unwrap(), b"kaputt");
}

#[test]
fn bilder_kommen_ohne_herkunft_und_schwer_nur_als_viertel() {
    let mut bild = image::RgbImage::from_pixel(400, 200, image::Rgb([200, 0, 0]));
    for (x, _, p) in bild.enumerate_pixels_mut() {
        if x >= 200 {
            *p = image::Rgb([0, 0, 200]);
        }
    }
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::from(bild).write_to(&mut png, image::ImageFormat::Png).unwrap();
    let mut png = png.into_inner();
    png.extend(b"Name der Figur");
    let auf = |v: Option<(f64, f64)>, b| {
        let roh = neutral(&png, b, v).unwrap();
        assert!(!roh.windows(4).any(|w| w == b"Name"));
        image::load_from_memory(&roh).unwrap().to_rgb8()
    };
    assert_eq!(auf(None, 900).dimensions(), (400, 200));
    assert_eq!(auf(None, 100).dimensions(), (100, 50));
    assert_eq!(auf(Some((0.5, 0.5)), 900).dimensions(), (200, 100));
    let rechts = auf(Some((1.0, 1.0)), 900);
    assert!(rechts.dimensions() == (200, 100) && rechts.pixels().all(|p| p.0[2] > 150));
    assert!(auf(Some((0.0, 0.0)), 900).pixels().all(|p| p.0[0] > 150));
    assert!(neutral(b"kein Bild", 900, None).is_none());
}

#[test]
fn das_schwere_viertel_ist_frei_ausgelost_und_bei_allen_gleich() {
    let tage: Vec<String> = (0..400).map(|n| tag_plus("2027-01-01", n)).collect();
    let stellen: Vec<(f64, f64)> = tage.iter().map(|t| viertelstelle(t, "figur00001")).collect();
    assert_eq!(stellen, tage.iter().map(|t| viertelstelle(t, "figur00001")).collect::<Vec<_>>());
    assert!(stellen.iter().all(|(x, y)| (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y)));
    // Jede Ecke des Bildes kommt etwa gleich oft vor.
    for (links, oben) in [(true, true), (true, false), (false, true), (false, false)] {
        let n = stellen.iter().filter(|(x, y)| (*x < 0.5) == links && (*y < 0.5) == oben).count();
        assert!((60..=140).contains(&n), "{n}");
    }
    assert_ne!(viertelstelle("2027-01-01", "figur00001"), viertelstelle("2027-01-01", "figur00002"));
}

#[test]
fn namen_vom_anfang_zuerst() {
    let namen = [("a", "Der alte Bert"), ("b", "Berta"), ("c", "Robert"), ("d", "Anna")];
    let v: Vec<_> = vorschlaege(namen.into_iter(), "bert").into_iter().map(|v| v.kennung).collect();
    assert_eq!(v, ["b", "a", "c"]);
    assert!(vorschlaege(namen.into_iter(), " ").is_empty());
}
