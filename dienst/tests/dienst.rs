//! Abnahme 12a am Dienst selbst: Er antwortet, lässt nur die Spielleitung
//! an die Verwaltung, meldet seinen Speicher und gibt eine Rück-Sicherung
//! heraus, die sich auf einen leeren Dienst vollständig zurückspielen lässt.

use kaiserreich_dienst::einstellungen::fingerabdruck;
use kaiserreich_dienst::server::{Uebersicht, laufe};
use kaiserreich_dienst::{Einstellungen, archiv};
use std::fs;
use std::path::Path;

const SCHLUESSEL: &str = "admin-schluessel-fuer-tests-0123456789";

struct Probe {
    adresse: String,
    _tmp: tempfile::TempDir,
    daten: std::path::PathBuf,
    _ende: tokio::sync::oneshot::Sender<()>,
}

fn starte(fuellen: impl FnOnce(&Path)) -> Probe {
    let tmp = tempfile::tempdir().unwrap();
    let daten = tmp.path().join("daten");
    fuellen(&daten);
    let e = Einstellungen {
        adresse: "127.0.0.1:0".into(),
        daten: daten.clone(),
        zustand: tmp.path().join("zustand.toml"),
        admin: fingerabdruck(SCHLUESSEL),
        briefkasten: None,
        mailprogramm: None,
    };
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();
    let (bereit_tx, bereit_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            bereit_tx.send(l.local_addr().unwrap()).unwrap();
            laufe(l, e, async {
                let _ = rx.await;
            })
            .await;
        });
    });
    let adresse = format!("http://{}", bereit_rx.recv().unwrap());
    Probe {
        adresse,
        _tmp: tmp,
        daten,
        _ende: tx,
    }
}

fn fuelle(d: &Path) {
    fs::create_dir_all(d.join("archiv/teile")).unwrap();
    fs::write(
        d.join("archiv/teile/0001.bin"),
        (0..2_000_000u32)
            .map(|i| (i % 251) as u8)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    fs::write(d.join("konten.toml"), "verschluesselt = true").unwrap();
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into()
}

fn holen(p: &Probe, pfad: &str, schluessel: Option<&str>) -> (u16, Vec<u8>) {
    let mut a = agent().get(format!("{}{pfad}", p.adresse));
    if let Some(s) = schluessel {
        a = a.header("Authorization", format!("Bearer {s}"));
    }
    let mut r = a.call().unwrap();
    let status = r.status().as_u16();
    (
        status,
        r.body_mut()
            .with_config()
            .limit(u64::MAX)
            .read_to_vec()
            .unwrap(),
    )
}

fn senden(p: &Probe, daten: &[u8], laenge: bool) -> (u16, String) {
    senden_an(p, "/admin/sicherung", SCHLUESSEL, daten, laenge)
}

fn ersetzen(p: &Probe, daten: &[u8]) -> (u16, String) {
    senden_an(p, "/admin/sicherung/ersetzen", SCHLUESSEL, daten, true)
}

fn senden_an(p: &Probe, weg: &str, schluessel: &str, daten: &[u8], laenge: bool) -> (u16, String) {
    let mut a = agent()
        .put(format!("{}{weg}", p.adresse))
        .header("Authorization", format!("Bearer {schluessel}"));
    if laenge {
        a = a.header("Content-Length", daten.len().to_string());
    }
    // Ohne Längenangabe schickt ureq einen Strom in Stücken.
    let mut r = if laenge {
        a.send(daten).unwrap()
    } else {
        a.send(ureq::SendBody::from_reader(&mut &daten[..]))
            .unwrap()
    };
    (r.status().as_u16(), r.body_mut().read_to_string().unwrap())
}

#[test]
fn der_dienst_meldet_sich_ohne_anmeldung() {
    let p = starte(|_| {});
    let (status, inhalt) = holen(&p, "/gesund", None);
    assert_eq!(status, 200);
    assert!(
        String::from_utf8(inhalt)
            .unwrap()
            .contains("\"dienst\":\"kaiserreich\"")
    );
    assert_eq!(holen(&p, "/sonstwas", None).0, 404);
}

#[test]
fn die_verwaltung_ist_nur_fuer_die_spielleitung() {
    let p = starte(fuelle);
    assert_eq!(holen(&p, "/admin/uebersicht", None).0, 401);
    assert_eq!(holen(&p, "/admin/uebersicht", Some("falsch")).0, 401);
    assert_eq!(
        holen(&p, "/admin/sicherung", Some(&fingerabdruck(SCHLUESSEL))).0,
        401,
        "der Fingerabdruck allein öffnet nichts"
    );
    let (status, inhalt) = holen(&p, "/admin/uebersicht", Some(SCHLUESSEL));
    assert_eq!(status, 200);
    let u: Uebersicht = serde_json::from_slice(&inhalt).unwrap();
    assert_eq!(u.belegt, 2_000_000 + "verschluesselt = true".len() as u64);
    assert_eq!(u.dateien, 2);
    assert_eq!(u.letzte_rueck_sicherung, None);
    #[cfg(unix)]
    assert!(u.speicher_gesamt.unwrap() >= u.speicher_frei.unwrap());
}

#[test]
fn eine_rueck_sicherung_laesst_sich_auf_einen_leeren_dienst_zurueckspielen() {
    let alt = starte(fuelle);
    let (status, archiv_daten) = holen(&alt, "/admin/sicherung", Some(SCHLUESSEL));
    assert_eq!(status, 200);
    assert!(archiv_daten.starts_with(archiv::KENNUNG));
    // Gilt erst als abgeholt, wenn das Archiv ganz draußen ist.
    std::thread::sleep(std::time::Duration::from_millis(200));
    let u: Uebersicht =
        serde_json::from_slice(&holen(&alt, "/admin/uebersicht", Some(SCHLUESSEL)).1).unwrap();
    assert!(u.letzte_rueck_sicherung.is_some());

    for laenge in [true, false] {
        let neu = starte(|_| {});
        let (status, antwort) = senden(&neu, &archiv_daten, laenge);
        assert_eq!(status, 200, "{antwort}");
        for (rel, pfad, _) in archiv::dateien(&alt.daten).unwrap() {
            assert_eq!(
                fs::read(pfad).unwrap(),
                fs::read(neu.daten.join(&rel)).unwrap(),
                "{rel}"
            );
        }
        assert_eq!(archiv::dateien(&neu.daten).unwrap().len(), 2);
        // Ein zweites Mal geht nicht: Er ist nicht mehr leer.
        assert_eq!(senden(&neu, &archiv_daten, laenge).0, 409);
    }
}

#[test]
fn ein_gefuellter_dienst_wird_nie_ueberschrieben_und_kaputtes_abgelehnt() {
    let p = starte(fuelle);
    let (_, archiv_daten) = holen(&p, "/admin/sicherung", Some(SCHLUESSEL));
    let vorher = fs::read(p.daten.join("konten.toml")).unwrap();
    assert_eq!(senden(&p, &archiv_daten, true).0, 409);
    assert_eq!(fs::read(p.daten.join("konten.toml")).unwrap(), vorher);

    let leer = starte(|_| {});
    let mut kaputt = archiv_daten.clone();
    let mitte = kaputt.len() / 2;
    kaputt[mitte] ^= 0xff;
    assert_eq!(senden(&leer, &kaputt, true).0, 400);
    assert_eq!(
        senden(&leer, &archiv_daten[..archiv_daten.len() - 5], true).0,
        400
    );
    assert!(
        archiv::ist_leer(&leer.daten),
        "nach einem Fehler bleibt der Dienst leer"
    );
}

fn beiseite(p: &Probe) -> Vec<std::path::PathBuf> {
    let mut l: Vec<_> = fs::read_dir(p.daten.parent().unwrap())
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("daten."))
        .collect();
    l.sort();
    l
}

/// Ein neu aufgesetzter Dienst bleibt leer, auch wenn sich schon jemand
/// vergeblich anmelden wollte.
#[test]
fn eine_abgelehnte_anmeldung_fuellt_einen_leeren_dienst_nicht() {
    let quelle = starte(fuelle_lesbar);
    let archiv_daten = holen(&quelle, "/admin/sicherung", Some(SCHLUESSEL)).1;
    let p = starte(|_| {});
    let mut r = agent()
        .post(format!("{}/spieler/anmelden", p.adresse))
        .header("Content-Type", "application/json")
        .send(r#"{"name":"bena","passwort":"Falsches Passwort","geraet":"PC","version":"0.4.9"}"#)
        .unwrap();
    assert_eq!(r.status().as_u16(), 401, "{:?}", r.body_mut().read_to_string());
    assert!(archiv::ist_leer(&p.daten));
    assert_eq!(senden(&p, &archiv_daten, true).0, 200);
}

fn fuelle_lesbar(d: &Path) {
    fuelle(d);
    fs::remove_file(d.join("konten.toml")).unwrap();
    fs::write(d.join("probe.txt"), "damals").unwrap();
    fs::write(d.join("konten.json"), r#"{"mindestversion":"0.4.7"}"#).unwrap();
}

#[test]
fn ersetzen_legt_vorhandenes_beiseite_und_aendert_bei_einem_fehler_nichts() {
    let quelle = starte(fuelle_lesbar);
    let archiv_daten = holen(&quelle, "/admin/sicherung", Some(SCHLUESSEL)).1;
    let p = starte(|d| {
        fs::create_dir_all(d).unwrap();
        fs::write(d.join("probe.txt"), "heute").unwrap();
    });
    let u: Uebersicht = serde_json::from_slice(&holen(&p, "/admin/uebersicht", Some(SCHLUESSEL)).1).unwrap();
    assert!(u.kann_ersetzen);
    let heute = |p: &Probe| {
        assert_eq!(fs::read_to_string(p.daten.join("probe.txt")).unwrap(), "heute");
        assert_eq!(archiv::dateien(&p.daten).unwrap().len(), 1);
        assert!(beiseite(p).is_empty(), "{:?}", beiseite(p));
    };

    assert_eq!(senden_an(&p, "/admin/sicherung/ersetzen", "falsch", b"", true).0, 401);
    // Der bisherige Weg ersetzt weiterhin nichts, so auch für eine ältere App.
    assert_eq!(senden(&p, &archiv_daten, true).0, 409);
    heute(&p);
    let mut kaputt = archiv_daten.clone();
    let mitte = kaputt.len() / 2;
    kaputt[mitte] ^= 0xff;
    let mut mehr = archiv_daten.clone();
    mehr.push(7);
    for falsch in [&kaputt[..], &mehr[..], &archiv_daten[..archiv_daten.len() - 5], b""] {
        assert_eq!(ersetzen(&p, falsch).0, 400);
        heute(&p);
    }
    // Mit unlesbaren Konten könnte sich danach niemand anmelden.
    let unlesbar = starte(|d| {
        fs::create_dir_all(d).unwrap();
        fs::write(d.join("konten.json"), "kein json [").unwrap();
    });
    let schlecht = holen(&unlesbar, "/admin/sicherung", Some(SCHLUESSEL)).1;
    assert_eq!(ersetzen(&p, &schlecht).0, 400);
    heute(&p);

    let (status, antwort) = ersetzen(&p, &archiv_daten);
    assert_eq!(status, 200, "{antwort}");
    assert_eq!(fs::read_to_string(p.daten.join("probe.txt")).unwrap(), "damals");
    assert_eq!(archiv::dateien(&p.daten).unwrap().len(), 3);
    let alt = beiseite(&p);
    assert_eq!(alt.len(), 1);
    assert!(antwort.contains(&*alt[0].file_name().unwrap().to_string_lossy()));
    assert_eq!(fs::read_to_string(alt[0].join("probe.txt")).unwrap(), "heute");
    // Danach arbeitet der Dienst ohne Neustart mit den Konten von damals weiter.
    let (status, konten) = holen(&p, "/admin/konten", Some(SCHLUESSEL));
    assert_eq!(status, 200);
    assert!(String::from_utf8(konten).unwrap().contains("0.4.7"));
    assert_eq!(holen(&p, "/admin/sicherung", Some(SCHLUESSEL)).1, archiv_daten);
}

/// Eine App vor 0.4.9 hielte für gelöscht, was einem zurückgespielten Stand
/// fehlt. Sie bekommt ihn erst nach dem Aktualisieren.
#[test]
fn eine_alte_app_bekommt_einen_zurueckgespielten_stand_nicht() {
    let quelle = starte(|d| {
        for o in ["cloud-spielleitung", "geraete"] {
            fs::create_dir_all(d.join(o)).unwrap();
        }
        fs::write(d.join("cloud-spielleitung/fach.json"), r#"{"version":5,"geaendert":7,"daten":"{}"}"#).unwrap();
        fs::write(d.join("geraete/stand.json"), r#"{"version":5,"teile":[]}"#).unwrap();
        fs::write(d.join("geraete/bund.txt"), "ab").unwrap();
    });
    let wege = ["/admin/cloud/eigene", "/admin/geraete/bund"];
    for weg in wege {
        assert_eq!(holen(&quelle, weg, Some(SCHLUESSEL)).0, 200, "ohne Zurückspielen wie bisher");
    }
    let archiv_daten = holen(&quelle, "/admin/sicherung", Some(SCHLUESSEL)).1;
    let p = starte(|_| {});
    assert_eq!(senden(&p, &archiv_daten, true).0, 200);
    for weg in wege {
        assert_eq!(holen(&p, weg, Some(SCHLUESSEL)).0, 426, "{weg}");
        let mut r = agent()
            .get(format!("{}{weg}", p.adresse))
            .header("Authorization", format!("Bearer {SCHLUESSEL}"))
            .header("X-Kaiserreich-Stamm", "1")
            .call()
            .unwrap();
        assert_eq!(r.status().as_u16(), 200);
        assert!(r.body_mut().read_to_string().unwrap().contains("\"stamm\""));
    }
}

/// Wer beim Zurückspielen noch langsam sendet, hält es nicht auf.
#[test]
fn eine_langsame_anfrage_haelt_das_zurueckspielen_nicht_auf() {
    use std::io::{Read, Write};
    let p = starte(fuelle_lesbar);
    let archiv_daten = holen(&p, "/admin/sicherung", Some(SCHLUESSEL)).1;
    let mut langsam = std::net::TcpStream::connect(p.adresse.trim_start_matches("http://")).unwrap();
    langsam
        .write_all(b"POST /geraete/kasten HTTP/1.1\r\nContent-Length: 1000\r\n\r\n{")
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(300));
    let anfang = std::time::Instant::now();
    assert_eq!(ersetzen(&p, &archiv_daten).0, 200);
    assert!(anfang.elapsed().as_secs() < 30, "{:?}", anfang.elapsed());
    let mut antwort = String::new();
    langsam.read_to_string(&mut antwort).unwrap();
    assert!(antwort.starts_with("HTTP/1.1 503"), "{antwort}");
    // Danach nimmt der Dienst wieder alles an.
    assert_eq!(ersetzen(&p, &archiv_daten).0, 200);
}
