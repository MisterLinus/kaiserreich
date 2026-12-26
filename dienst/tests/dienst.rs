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
    starte_ab(fuellen, None)
}

fn starte_ab(fuellen: impl FnOnce(&Path), ab: Option<&str>) -> Probe {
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
        ab_version: ab.map(String::from),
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
    let mut a = agent()
        .put(format!("{}/admin/sicherung", p.adresse))
        .header("Authorization", format!("Bearer {SCHLUESSEL}"));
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

/// Ab 0.6.0: Eine zu alte App der Spielleitung holt und schreibt nichts,
/// kann aber nachsehen und sichern.
#[test]
fn eine_zu_alte_app_der_spielleitung_wird_abgewiesen() {
    let p = starte_ab(fuelle, Some("0.6.0"));
    let rufe = |methode: &str, pfad: &str, kopf: (&str, &str)| {
        let bitte = ureq::http::Request::builder()
            .method(methode)
            .uri(format!("{}{pfad}", p.adresse))
            .header("Authorization", format!("Bearer {SCHLUESSEL}"))
            .header(kopf.0, kopf.1);
        let mut r = if methode == "GET" {
            agent().run(bitte.body(()).unwrap()).unwrap()
        } else {
            // Größer als alles, was unterwegs in einen Puffer passt.
            agent().run(bitte.body(vec![7u8; 6_000_000]).unwrap()).unwrap()
        };
        (r.status().as_u16(), r.body_mut().read_to_string().unwrap_or_default())
    };
    let alt = ("X-Kaiserreich-Version", "0.5.9");
    let vorher = archiv::dateien(&p.daten).unwrap();
    for (methode, pfad) in [
        ("GET", "/admin/geraete/stand"),
        ("GET", "/admin/konten"),
        ("GET", "/geraete/salz"),
        ("PUT", "/admin/geraete/bund"),
        ("PUT", "/admin/sicherung"),
    ] {
        for kopf in [alt, ("User-Agent", "Kaiserreich/0.5.10")] {
            let (status, text) = rufe(methode, pfad, kopf);
            assert_eq!(status, 426, "{methode} {pfad}");
            assert!(text.contains("veraltet") && text.contains("0.6.0"), "{text}");
        }
    }
    assert_eq!(archiv::dateien(&p.daten).unwrap(), vorher);
    for pfad in ["/admin/uebersicht", "/gesund"] {
        assert_eq!(rufe("GET", pfad, alt).0, 200, "{pfad}");
    }
    for neu in ["0.6.0-test.1", "0.6.0", "0.10.0"] {
        assert_eq!(rufe("GET", "/admin/geraete/stand", ("X-Kaiserreich-Version", neu)).0, 200);
    }
    // Ohne die Einstellung bleibt alles wie bisher.
    let p = starte(fuelle);
    assert_eq!(holen(&p, "/admin/geraete/stand", Some(SCHLUESSEL)).0, 200);
}
