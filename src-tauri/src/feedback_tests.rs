//! Abnahme 12g von Ende zu Ende: ein echter Dienst auf diesem PC, die App
//! der Spielleitung und zwei Spieler, jeweils mit eigenem Datenordner. Alle
//! Inhalte, Konten und Passwörter sind erfunden.

use super::*;
use crate::archivbefehle::tests::{Spieler, Welt, alles, jetzt, starte};
use kaiserreich_kern::feedback::ist_kennung;

const TEXT: &str = "Der Knopf am Brueckenzoll klemmt";

/// Ein großes Bild wie ein Bildschirmfoto, als PNG.
fn bildschirmfoto(breite: u32, hoehe: u32, ton: u8) -> Vec<u8> {
    let bild = image::RgbImage::from_fn(breite, hoehe, |x, y| image::Rgb([(x % 251) as u8, (y % 241) as u8, ton]));
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(bild).write_to(&mut png, image::ImageFormat::Png).unwrap();
    png.into_inner()
}

fn schicke(s: &Spieler, bilder: Vec<Vec<u8>>, bericht: Option<String>) -> String {
    lege_bereit(&s.daten, &s.kennung, &s.anmeldung.schluessel, "fehler", TEXT, "Übersicht", bericht, bilder, jetzt()).unwrap()
}

fn auf_dem_server(w: &Welt) -> usize {
    std::fs::read_dir(w.dienstdaten.join("feedback"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|k| std::fs::read_dir(k.path()).map(|e| e.count()).unwrap_or(0))
        .sum()
}

#[test]
fn ein_feedback_mit_zwei_bildschirmfotos_kommt_verschlossen_bei_der_spielleitung_an() {
    let w = starte();
    let bena = w.spieler("bena");
    let (b1, _) = verkleinere(&bildschirmfoto(2560, 1440, 10)).unwrap();
    let (b2, vorschau) = verkleinere(&bildschirmfoto(800, 600, 200)).unwrap();
    assert!(vorschau.len() < b2.len());
    let id = schicke(&bena, vec![b1.clone(), b2.clone()], Some("Bericht: Fehler beim Laden".into()));
    assert!(ist_kennung(&id));
    assert_eq!(sende_ausgang_mit(&bena.daten, &w.fern(), &bena.sitzung).unwrap(), 1);
    assert_eq!(bena.daten.feedback_wartend(), 0);

    // Auf dem Server liegt nichts Lesbares: weder Text noch Bild noch Bericht.
    assert_eq!(auf_dem_server(&w), 1);
    let roh = alles(&w.dienstdaten.join("feedback"));
    assert!(!roh.contains("brueckenzoll") && !roh.contains("bericht:") && !roh.contains("übersicht"));
    // Kein Bild im Klartext, auch nicht als Hex: Die ersten 32 Bytes jedes Bildes fehlen.
    for b in [&b1, &b2] {
        let anfang: String = b[..32].iter().map(|x| format!("{x:02x}")).collect();
        assert!(!roh.contains(&anfang));
        assert!(!roh.contains(&String::from_utf8_lossy(&b[..32]).to_lowercase()));
    }

    let neu = hole_mit(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap();
    assert_eq!(neu.len(), 1);
    let e = &neu[0];
    assert_eq!((e.id.as_str(), e.name.as_str(), e.art.as_str(), e.text.as_str(), e.seite.as_str()), (id.as_str(), "bena", "fehler", TEXT, "Übersicht"));
    assert_eq!(e.version, kaiserreich_kern::APP_VERSION);
    assert_eq!(e.bericht.as_deref(), Some("Bericht: Fehler beim Laden"));
    assert_eq!((e.bilder, e.status), (2, Status::Neu));
    assert_eq!(w.spielleitung.feedback_bild(&id, 1).unwrap(), b1);
    assert_eq!(w.spielleitung.feedback_bild(&id, 2).unwrap(), b2);
    let gross = image::load_from_memory(&b1).unwrap();
    assert!(gross.width() <= 1920 && gross.height() <= 1920, "verkleinert");

    // Abgeholt ist es beim Server weg, und ein zweites Abholen bringt nichts Neues.
    assert_eq!(auf_dem_server(&w), 0);
    assert!(hole_mit(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap().is_empty());
    assert_eq!(w.spielleitung.feedback_eingaenge().len(), 1);
}

#[test]
fn offline_geschriebenes_kommt_nach_und_nur_einmal() {
    let w = starte();
    let bena = w.spieler("bena");
    let id = schicke(&bena, vec![], None);
    let weg = Fern::probe("http://127.0.0.1:9", kaiserreich_kern::APP_VERSION);
    assert!(sende_ausgang_mit(&bena.daten, &weg, &bena.sitzung).is_err());
    assert_eq!(bena.daten.feedback_wartend(), 1, "ohne Netz wartet es");
    assert_eq!(auf_dem_server(&w), 0);

    // Die Verbindung riss nach dem Senden ab: Die App schickt es noch einmal.
    let verschlossen = bena.daten.feedback_ausgang()[0].1.clone();
    assert_eq!(sende_ausgang_mit(&bena.daten, &w.fern(), &bena.sitzung).unwrap(), 1);
    bena.daten.lege_feedback_bereit(&id, &verschlossen).unwrap();
    assert_eq!(sende_ausgang_mit(&bena.daten, &w.fern(), &bena.sitzung).unwrap(), 1);
    assert_eq!(auf_dem_server(&w), 1, "dasselbe Feedback bleibt eines");
    assert_eq!(hole_mit(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap().len(), 1);
}

/// 0.4.9: Kennt dieser PC das Konto nur nicht, bleibt das Feedback beim Server.
#[test]
fn feedback_eines_unbekannten_kontos_bleibt_beim_server() {
    let w = starte();
    let vorher = std::fs::read(w.spielleitung.wurzel.join("konten.toml")).ok();
    let bena = w.spieler("bena");
    schicke(&bena, vec![], None);
    sende_ausgang_mit(&bena.daten, &w.fern(), &bena.sitzung).unwrap();
    let hole = || hole_mit(&w.spielleitung, &w.fern(), &w.zugang, &Wache::default()).unwrap();
    // Wie nach dem Zurückspielen einer Sicherung von vor Benas Konto.
    let datei = w.spielleitung.wurzel.join("konten.toml");
    let mit_bena = std::fs::read(&datei).unwrap();
    match vorher {
        Some(v) => std::fs::write(&datei, v).unwrap(),
        None => std::fs::remove_file(&datei).unwrap(),
    }
    assert!(hole().is_empty());
    assert_eq!(auf_dem_server(&w), 1);
    // Ist das Konto wieder da, kommt es an.
    std::fs::write(&datei, mit_bena).unwrap();
    assert_eq!(hole()[0].text, TEXT);
    assert_eq!(auf_dem_server(&w), 0);
    // Von einem gelöschten Konto bleibt nur ein Vermerk.
    schicke(&bena, vec![], None);
    sende_ausgang_mit(&bena.daten, &w.fern(), &bena.sitzung).unwrap();
    w.spielleitung.loesche_konto(&bena.kennung, jetzt()).unwrap();
    w.spielleitung.loesche_konto_endgueltig(&bena.kennung).unwrap();
    assert!(hole()[0].text.contains("ließ sich nicht öffnen"));
    assert_eq!(auf_dem_server(&w), 0);
}

#[test]
fn kein_spieler_sieht_feedback() {
    let w = starte();
    let bena = w.spieler("bena");
    let cora = w.spieler("cora");
    schicke(&bena, vec![], None);
    sende_ausgang_mit(&bena.daten, &w.fern(), &bena.sitzung).unwrap();

    let f = w.fern();
    let (s, _) = f.rufe_roh("GET", "/spieler/feedback", format!("Sitzung {}", cora.sitzung), None).unwrap();
    assert_eq!(s, 404, "Spieler können Feedback nur abgeben");
    for weg in ["/admin/feedback", "/admin/feedback/bena/0123456789abcdef0123456789abcdef"] {
        let (s, _) = f.rufe_roh("GET", weg, format!("Sitzung {}", cora.sitzung), None).unwrap();
        assert_eq!(s, 401, "{weg}");
        let (s, _) = f.rufe_roh("GET", weg, format!("Bearer {}", bena.sitzung), None).unwrap();
        assert_eq!(s, 401, "{weg}");
    }
    let (s, _) = f.rufe_roh("POST", "/spieler/feedback", "Sitzung falsch".into(), Some(serde_json::json!({ "id": "0123456789abcdef0123456789abcdef", "daten": "abcd" }))).unwrap();
    assert_ne!(s, 200, "ohne Sitzung nimmt der Server nichts an");

    // Coras App kann Benas Feedback nicht öffnen, selbst wenn sie es hätte.
    let (id, verschlossen) = {
        schicke(&bena, vec![], None);
        bena.daten.feedback_ausgang()[0].clone()
    };
    assert!(cora.daten.oeffne_feedback(&bena.kennung, &id, &verschlossen).is_err());
    // Die Spielleitung kann es.
    assert!(w.spielleitung.oeffne_feedback(&bena.kennung, &id, &verschlossen).is_ok());
}

#[test]
fn leeres_und_zu_viel_wird_nicht_verschickt() {
    let w = starte();
    let bena = w.spieler("bena");
    let leer = lege_bereit(&bena.daten, &bena.kennung, &bena.anmeldung.schluessel, "wunsch", "  ", "", None, vec![], jetzt());
    assert!(leer.is_err());
    let sechs = vec![vec![1u8]; 6];
    assert!(lege_bereit(&bena.daten, &bena.kennung, &bena.anmeldung.schluessel, "wunsch", "x", "", None, sechs, jetzt()).is_err());
    assert!(verkleinere(b"kein bild").is_err());
    assert_eq!(bena.daten.feedback_wartend(), 0);
}

/// 0.6.29: Derselbe Ausschnitt, den die Seiten im quadratischen Rahmen zeigen.
#[test]
fn das_quadrat_folgt_der_bildmitte() {
    // Links rot, rechts blau.
    let bild = image::RgbImage::from_fn(200, 100, |x, _| image::Rgb(if x < 100 { [200, 0, 0] } else { [0, 0, 200] }));
    let mut png = std::io::Cursor::new(vec![]);
    bild.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let farbe = |x: f32, zoom: Option<f32>| {
        let b = image::load_from_memory(&quadrat(png.get_ref(), Some(kaiserreich_kern::wiki::Bildmitte { x, y: 50.0, zoom })).unwrap()).unwrap().to_rgb8();
        assert_eq!(b.width(), b.height());
        let p = b.get_pixel(b.width() / 2, b.height() / 2);
        (b.width(), p[0] > p[2])
    };
    assert_eq!(farbe(0.0, None), (100, true));
    assert_eq!(farbe(100.0, None), (100, false));
    assert_eq!(farbe(100.0, Some(2.0)), (50, false));
}
