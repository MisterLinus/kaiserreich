//! Der gemeinsame Zähler der KI-Kosten über echtes HTTP: Er hält das Limit
//! genau ein, auch bei gleichzeitigen Anfragen, Wiederholungen, Neustart,
//! Monatswechsel und beschädigter Datei.

use kaiserreich_dienst::einstellungen::fingerabdruck;
use kaiserreich_dienst::ki::HOECHSTES_LIMIT as LIMIT;
use kaiserreich_dienst::konten::{Abgleich, Abgleichskonto, Einladung, Kontenbuch, abdruck};
use kaiserreich_dienst::server::laufe_mit_uhr;
use kaiserreich_dienst::{Einstellungen, archiv};
use serde_json::{Value, json};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const SCHLUESSEL: &str = "admin-schluessel-fuer-tests-0123456789";
const SPIELLEITUNG: &str = "Bearer admin-schluessel-fuer-tests-0123456789";
/// 2026-12-31T23:59:59Z
const SILVESTER: u64 = 1_798_761_599;
const TAG: u64 = 86_400;

struct Dienst {
    adresse: String,
    daten: PathBuf,
    uhr: Arc<AtomicU64>,
    ende: Option<tokio::sync::oneshot::Sender<()>>,
    faden: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Dienst {
    fn drop(&mut self) {
        drop(self.ende.take());
        let _ = self.faden.take().map(|f| f.join());
    }
}

/// Startet den Dienst auf den Daten unter `ort`; ein zweiter Start danach ist
/// ein Neustart.
fn starte(ort: &Path, zeit: u64) -> Dienst {
    let daten = ort.join("daten");
    let e = Einstellungen {
        adresse: "127.0.0.1:0".into(),
        daten: daten.clone(),
        zustand: ort.join("zustand.toml"),
        admin: fingerabdruck(SCHLUESSEL),
        briefkasten: None,
        mailprogramm: None,
        ab_version: None,
    };
    let uhr = Arc::new(AtomicU64::new(zeit));
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();
    let (bereit_tx, bereit_rx) = std::sync::mpsc::channel();
    let gestellt = uhr.clone();
    let faden = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        rt.block_on(async move {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            bereit_tx.send(l.local_addr().unwrap()).unwrap();
            laufe_mit_uhr(l, e, Arc::new(move || gestellt.load(Ordering::SeqCst)), async {
                let _ = rx.await;
            })
            .await;
        });
    });
    Dienst { adresse: format!("http://{}", bereit_rx.recv().unwrap()), daten, uhr, ende: Some(tx), faden: Some(faden) }
}

impl Dienst {
    fn roh(&self, methode: &str, pfad: &str, anmeldung: Option<&str>, inhalt: &[u8]) -> (u16, Vec<u8>) {
        let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
        let mut a = ureq::http::Request::builder().method(methode).uri(format!("{}{pfad}", self.adresse));
        if let Some(s) = anmeldung {
            a = a.header("Authorization", s);
        }
        let mut r = if methode == "GET" { agent.run(a.body(()).unwrap()) } else { agent.run(a.body(inhalt.to_vec()).unwrap()) }.unwrap();
        (r.status().as_u16(), r.body_mut().with_config().limit(u64::MAX).read_to_vec().unwrap())
    }

    fn frage(&self, methode: &str, pfad: &str, inhalt: Value) -> (u16, Value) {
        let (status, b) = self.roh(methode, pfad, Some(SPIELLEITUNG), inhalt.to_string().as_bytes());
        (status, serde_json::from_slice(&b).unwrap())
    }

    fn stand(&self) -> Value {
        let (status, s) = self.frage("GET", "/admin/ki/stand", Value::Null);
        assert_eq!(status, 200, "{s}");
        s
    }

    /// Verbraucht, reserviert und frei.
    fn summen(&self) -> (u64, u64, u64) {
        let s = self.stand();
        let zahl = |n: &str| s[n].as_u64().unwrap();
        (zahl("verbraucht"), zahl("reserviert"), zahl("frei"))
    }

    fn nummer(&self) -> u64 {
        self.stand()["nummer"].as_u64().unwrap()
    }

    /// `None` heißt zugesagt, sonst der Grund.
    fn reserviere(&self, id: &str, hoechstens: u64) -> Option<String> {
        let (status, a) = self.frage("POST", "/admin/ki/reservieren", json!({ "id": id, "wann": "2026-12-31T23:59:59Z", "hoechstens": hoechstens }));
        assert_eq!(status, 200, "{a}");
        assert_eq!(a["zugesagt"].as_bool().unwrap(), a["grund"].is_null());
        pruefe_felder(&a["stand"]);
        a["grund"].as_str().map(str::to_string)
    }

    fn melde_am(&self, wann: Value, id: &str, hoechstens: u64, kosten: Option<u64>, zustand: &str) {
        let e = json!({ "id": id, "wann": wann, "hoechstens": hoechstens, "kosten": kosten, "zustand": zustand });
        let (status, a) = self.frage("POST", "/admin/ki/melden", json!({ "eintraege": [e] }));
        assert_eq!(status, 200, "{a}");
        pruefe_felder(&a["stand"]);
    }

    fn melde(&self, id: &str, hoechstens: u64, kosten: Option<u64>, zustand: &str) {
        self.melde_am("2026-12-31T23:59:59.123456789Z".into(), id, hoechstens, kosten, zustand);
    }

    fn setze_limit(&self, limit: u64) -> u16 {
        self.frage("PUT", "/admin/ki/limit", json!({ "limit": limit })).0
    }

    fn datei(&self) -> PathBuf {
        self.daten.join("ki/kosten.json")
    }
}

/// Jeder Stand hat genau diese Felder.
fn pruefe_felder(stand: &Value) {
    let mut namen: Vec<_> = stand.as_object().unwrap().keys().collect();
    namen.sort();
    assert_eq!(namen, ["frei", "jetzt", "limit", "monat", "nummer", "reserviert", "verbraucht"]);
}

fn ort() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[test]
fn nur_die_spielleitung_kommt_heran() {
    let o = ort();
    // Ein Spieler mit gültiger Sitzung.
    let mut buch = Kontenbuch::default();
    let konto = Abgleichskonto {
        kennung: "bena".into(),
        name: "Bena".into(),
        anzeigename: "Bena".into(),
        gruppen: vec![],
        gesperrt: false,
        geloescht: false,
        generation: 1,
        einladung: Some(serde_json::from_value::<Einladung>(json!({ "beweis": abdruck("beweis"), "akte": "akte", "erstellt": SILVESTER, "ablauf": SILVESTER * 2, "benutzt": false })).unwrap()),
        resetfach: None,
    };
    buch.gleiche_ab(Abgleich { konten: vec![konto], pflicht: false, mindestversion: None, geloeschte: Default::default() }, SILVESTER).unwrap();
    let sitzung = buch.nimm_einladung_an("beweis", "akte", &"ab".repeat(32), "PC", SILVESTER).unwrap().sitzung;
    let als_spieler = format!("Sitzung {sitzung}");
    let als_admin = format!("Bearer {sitzung}");
    buch.speichere(&o.path().join("daten")).unwrap();
    let d = starte(o.path(), SILVESTER);
    assert_eq!(d.roh("GET", "/spieler/ich", Some(&als_spieler), b"").0, 200, "die Sitzung gilt");

    let anfragen = [
        ("GET", "stand", json!(null)),
        ("POST", "reservieren", json!({ "id": "a", "wann": "2026-12-31T23:59:59Z", "hoechstens": 1 })),
        ("POST", "melden", json!({ "eintraege": [] })),
        ("PUT", "limit", json!({ "limit": 1 })),
    ];
    for (methode, weg, inhalt) in &anfragen {
        let inhalt = inhalt.to_string();
        // PUT kennt der Dienst bei Spielern sonst gar nicht.
        let erwartet = if *methode == "PUT" { 405 } else { 404 };
        assert_eq!(d.roh(methode, &format!("/spieler/ki/{weg}"), Some(&als_spieler), inhalt.as_bytes()).0, erwartet, "{weg}");
    }
    // Mehrere falsche hintereinander bremst der Dienst, darum fragt dazwischen
    // die Spielleitung.
    for anmeldung in [None, Some("Bearer falsch"), Some(als_spieler.as_str()), Some(als_admin.as_str())] {
        for (methode, weg, inhalt) in &anfragen {
            assert_eq!(d.roh(methode, &format!("/admin/ki/{weg}"), anmeldung, inhalt.to_string().as_bytes()).0, 401, "{weg}");
            assert_eq!(d.nummer(), 0);
        }
    }
    assert!(!d.datei().exists());
}

/// Die Absage kommt an, auch wenn der Dienst den Rest der Anfrage nicht liest.
/// Sonst hielte die App einen falschen Schlüssel für einen Ausfall.
#[test]
fn ein_falscher_schluessel_ist_kein_abbruch() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    let mut strom = std::net::TcpStream::connect(d.adresse.trim_start_matches("http://")).unwrap();
    let warte = || std::thread::sleep(std::time::Duration::from_millis(100));
    // Der Körper kommt erst, wenn die Absage schon unterwegs ist.
    strom.write_all(b"POST /admin/ki/melden HTTP/1.1\r\nAuthorization: Bearer falsch\r\nContent-Length: 4\r\n\r\n").unwrap();
    warte();
    strom.write_all(b"{}  ").unwrap();
    warte();
    let mut antwort = String::new();
    strom.read_to_string(&mut antwort).unwrap();
    assert!(antwort.starts_with("HTTP/1.1 401 "), "{antwort}");
}

#[test]
fn abfragen_und_absagen_legen_nichts_an() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    assert_eq!(
        d.stand(),
        json!({ "nummer": 0, "jetzt": "2026-12-31T23:59:59Z", "monat": "2026-12", "limit": LIMIT, "verbraucht": 0, "reserviert": 0, "frei": LIMIT })
    );
    assert_eq!(d.reserviere("a", LIMIT + 1).as_deref(), Some("monat"));
    assert_eq!(d.frage("POST", "/admin/ki/melden", json!({ "eintraege": [] })).0, 200);
    assert_eq!(d.setze_limit(LIMIT), 200, "das gilt schon ab Werk");
    assert_eq!(d.setze_limit(LIMIT + 1), 400);
    assert!(archiv::ist_leer(&d.daten));
}

#[test]
fn unsinn_wird_abgewiesen_und_ein_falscher_weg_ist_kein_fehlender_zaehler() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    let gross = "x".repeat(65);
    for (weg, inhalt) in [
        ("reservieren", json!({ "id": "a" })),
        ("reservieren", json!({ "id": "", "hoechstens": 1 })),
        ("reservieren", json!({ "id": "../a", "hoechstens": 1 })),
        ("reservieren", json!({ "id": gross, "hoechstens": 1 })),
        ("reservieren", json!({ "id": "a", "hoechstens": -1 })),
        ("reservieren", json!({ "id": "a", "hoechstens": 0.5 })),
        ("melden", json!({ "eintraege": [{ "id": "a", "hoechstens": 1, "zustand": "sonstwas" }] })),
        // Eine kaputte Meldung verwirft die ganze Anfrage, nichts zählt halb.
        ("melden", json!({ "eintraege": [{ "id": "a", "hoechstens": 1, "zustand": "laeuft" }, { "id": "", "hoechstens": 1, "zustand": "laeuft" }] })),
    ] {
        assert_eq!(d.frage("POST", &format!("/admin/ki/{weg}"), inhalt.clone()).0, 400, "{inhalt}");
    }
    assert_eq!(d.frage("GET", "/admin/ki/limit", Value::Null).0, 405);
    assert_eq!(d.frage("GET", "/admin/ki/sonstwas", Value::Null).0, 404);
    assert!(archiv::ist_leer(&d.daten));
}

#[test]
fn genau_das_limit_geht_und_ein_milliardstel_mehr_nicht() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    assert_eq!(d.reserviere("a", LIMIT - 5), None);
    assert_eq!(d.reserviere("b", 6).as_deref(), Some("monat"));
    assert_eq!(d.reserviere("b", u64::MAX).as_deref(), Some("monat"), "kein Überlauf");
    assert_eq!(d.reserviere("b", 5), None);
    assert_eq!(d.summen(), (0, LIMIT, 0));
    assert_eq!(d.reserviere("c", 1).as_deref(), Some("monat"));
    // Was billiger wird, macht genau so viel frei.
    d.melde("a", LIMIT - 5, Some(LIMIT - 7), "fertig");
    assert_eq!(d.summen(), (LIMIT - 7, 5, 2));
    assert_eq!(d.reserviere("c", 3).as_deref(), Some("monat"));
    assert_eq!(d.reserviere("c", 2), None);
}

#[test]
fn zwanzig_zugleich_ueberschreiten_das_limit_nie() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    // Platz für genau sieben.
    let preis = LIMIT / 7;
    let start = std::sync::Barrier::new(20);
    let zusagen = std::thread::scope(|s| {
        let laeufe: Vec<_> = (0..20)
            .map(|i| {
                let (d, start) = (&d, &start);
                s.spawn(move || {
                    start.wait();
                    d.reserviere(&format!("auftrag{i}"), preis).is_none()
                })
            })
            .collect();
        laeufe.into_iter().map(|l| l.join().unwrap()).filter(|z| *z).count()
    });
    assert_eq!(zusagen, 7);
    assert_eq!(d.summen(), (0, 7 * preis, LIMIT - 7 * preis));
    assert_eq!(d.nummer(), 7);
}

#[test]
fn dieselbe_kennung_zugleich_zaehlt_einmal() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    std::thread::scope(|s| {
        for _ in 0..20 {
            s.spawn(|| assert_eq!(d.reserviere("a", LIMIT), None));
        }
    });
    assert_eq!((d.summen(), d.nummer()), ((0, LIMIT, 0), 1));
}

#[test]
fn wiederholen_zaehlt_einmal_und_ein_anderer_betrag_nicht() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    for _ in 0..3 {
        assert_eq!(d.reserviere("a", 100), None);
    }
    assert_eq!(d.reserviere("a", 99).as_deref(), Some("betrag"));
    assert_eq!(d.reserviere("a", 101).as_deref(), Some("betrag"));
    assert_eq!((d.summen(), d.nummer()), ((0, 100, LIMIT - 100), 1));
    for _ in 0..3 {
        d.melde("a", 100, Some(40), "fertig");
    }
    assert_eq!((d.summen(), d.nummer()), ((40, 0, LIMIT - 40), 2));
    assert_eq!(d.reserviere("a", 100).as_deref(), Some("abgeschlossen"));
    // Eine abgesagte Kennung ist nicht verbraucht.
    assert_eq!(d.reserviere("b", LIMIT).as_deref(), Some("monat"));
    assert_eq!(d.reserviere("b", 1), None);
}

#[test]
fn eine_freigabe_vor_der_reservierung_wird_gemerkt() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    d.melde("a", 100, None, "frei");
    assert_eq!(d.reserviere("a", 100).as_deref(), Some("abgeschlossen"));
    assert_eq!(d.summen(), (0, 0, LIMIT));
    // Und in der üblichen Reihenfolge.
    assert_eq!(d.reserviere("b", 100), None);
    d.melde("b", 100, None, "frei");
    assert_eq!(d.summen(), (0, 0, LIMIT));
    assert_eq!(d.reserviere("b", 100).as_deref(), Some("abgeschlossen"));
}

#[test]
fn eine_meldung_wird_nie_abgelehnt() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    // Über dem Höchstpreis.
    assert_eq!(d.reserviere("a", 100), None);
    d.melde("a", 100, Some(250), "fertig");
    assert_eq!(d.summen(), (250, 0, LIMIT - 250));
    // Unbekannt und zusammen über dem Limit.
    d.melde("b", LIMIT, Some(LIMIT), "fertig");
    assert_eq!(d.summen(), (LIMIT + 250, 0, 0));
    assert_eq!(d.reserviere("c", 1).as_deref(), Some("monat"));
    d.melde("d", 7, None, "laeuft");
    assert_eq!(d.summen(), (LIMIT + 250, 7, 0));
    // Auch absurde Beträge laufen nicht über.
    d.melde("e", u64::MAX, Some(u64::MAX), "fertig");
    assert_eq!(d.summen(), (u64::MAX, 7, 0));
    assert_eq!(d.reserviere("f", 0).as_deref(), Some("monat"));
}

#[test]
fn der_hoehere_endpreis_bleibt() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    let verbraucht = || d.summen().0;
    assert_eq!(d.reserviere("a", 100), None);
    d.melde("a", 100, Some(40), "fertig");
    d.melde("a", 100, Some(30), "fertig");
    d.melde("a", 100, None, "frei");
    d.melde("a", 100, None, "laeuft");
    assert_eq!(d.summen(), (40, 0, LIMIT - 40), "ein abgeschlossener läuft nie wieder");
    d.melde("a", 100, Some(50), "fertig");
    assert_eq!(verbraucht(), 50);
    d.melde("a", 100, None, "abgebrochen");
    assert_eq!(verbraucht(), 100, "abgebrochen zählt den Höchstpreis");
    d.melde("a", 100, Some(50), "fertig");
    assert_eq!(verbraucht(), 100);
    // Doch bezahlt, was als frei galt.
    d.melde("b", 100, None, "frei");
    d.melde("b", 100, Some(3), "fertig");
    assert_eq!(verbraucht(), 103);
    // Fertig ohne Preis: vorsichtshalber der Höchstpreis.
    d.melde("c", 10, None, "fertig");
    assert_eq!(verbraucht(), 113);
    // Mehrere auf einmal, dieselbe Kennung zweimal darin.
    let e = |id: &str, kosten: u64| json!({ "id": id, "wann": "2026-12-31T20:00:00Z", "hoechstens": 20, "kosten": kosten, "zustand": "fertig" });
    let vorher = d.nummer();
    assert_eq!(d.frage("POST", "/admin/ki/melden", json!({ "eintraege": [e("x", 5), e("y", 6), e("x", 4)] })).0, 200);
    assert_eq!((verbraucht(), d.nummer()), (124, vorher + 1));
}

#[test]
fn es_zaehlt_der_monat_der_reservierung() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    assert_eq!(d.reserviere("alt", LIMIT - 1), None);
    assert_eq!(d.reserviere("zuviel", 2).as_deref(), Some("monat"));
    // Eine Sekunde später: neuer Monat, neues Jahr.
    d.uhr.store(SILVESTER + 1, Ordering::SeqCst);
    let s = d.stand();
    assert_eq!((s["monat"].as_str(), s["jetzt"].as_str()), (Some("2027-01"), Some("2027-01-01T00:00:00Z")));
    assert_eq!(d.summen(), (0, 0, LIMIT));
    // Die Wiederholung über den Wechsel hinweg gehört noch zum alten Monat.
    assert_eq!(d.reserviere("alt", LIMIT - 1), None);
    d.melde("alt", LIMIT - 1, Some(77), "fertig");
    assert_eq!(d.summen(), (0, 0, LIMIT));
    // `wann` der App steht noch auf Dezember, die Uhr des Dienstes gilt.
    assert_eq!(d.reserviere("neu", 5), None);
    assert_eq!(d.summen(), (0, 5, LIMIT - 5));

    // Nachgemeldetes: Es gilt `wann`, auch mit Zeitzone.
    d.melde_am("2026-12-31T23:59:59Z".into(), "n1", 10, Some(10), "fertig");
    d.melde_am("2027-01-01T00:30:00+01:00".into(), "n2", 10, Some(20), "fertig");
    assert_eq!(d.summen().0, 0);
    d.melde_am("2027-01-01T00:00:00Z".into(), "n3", 10, Some(30), "fertig");
    // Unlesbar, fehlend oder in der Zukunft: Es zählt der laufende Monat.
    d.melde_am("gestern".into(), "n4", 10, Some(100), "fertig");
    d.melde_am(Value::Null, "n5", 10, Some(200), "fertig");
    d.melde_am("2027-02-01T00:00:00Z".into(), "n6", 10, Some(400), "fertig");
    assert_eq!(d.summen(), (730, 5, LIMIT - 735));
    d.uhr.store(SILVESTER, Ordering::SeqCst);
    assert_eq!(d.summen(), (107, 0, LIMIT - 107));

    // Ein gewöhnlicher Monatswechsel, im Februar eines Schaltjahrs.
    let ende_februar = 1_835_481_600 - 1;
    d.uhr.store(ende_februar, Ordering::SeqCst);
    assert_eq!(d.stand()["jetzt"].as_str(), Some("2028-02-29T23:59:59Z"));
    assert_eq!(d.reserviere("februar", LIMIT), None);
    d.uhr.store(ende_februar + 1, Ordering::SeqCst);
    assert_eq!(d.reserviere("maerz", LIMIT), None);
}

#[test]
fn alte_monate_verschwinden_nach_dreizehn_monaten() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    assert_eq!(d.reserviere("dezember", 1), None);
    let da = |id: &str| fs::read_to_string(d.datei()).unwrap().contains(&format!("\"{id}\""));
    // Januar 2028, dreizehn Monate später.
    d.uhr.store(SILVESTER + 380 * TAG, Ordering::SeqCst);
    assert_eq!(d.stand()["monat"].as_str(), Some("2028-01"));
    assert_eq!(d.reserviere("januar", 1), None);
    assert!(da("dezember"));
    // Eine Meldung bei falscher Uhr räumt nichts weg, erst die Reservierung.
    d.uhr.store(SILVESTER + 410 * TAG, Ordering::SeqCst);
    assert_eq!(d.stand()["monat"].as_str(), Some("2028-02"));
    d.melde("januar", 1, Some(1), "fertig");
    assert!(da("dezember"));
    assert_eq!(d.reserviere("februar", 1), None);
    assert!(!da("dezember") && da("januar") && da("februar"));
}

#[test]
fn ein_neustart_vergisst_nichts() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    assert_eq!(d.setze_limit(1_000), 200);
    assert_eq!(d.reserviere("a", 600), None);
    assert_eq!(d.reserviere("b", 300), None);
    d.melde("b", 300, Some(100), "fertig");
    let vorher = d.stand();
    drop(d);
    let d = starte(o.path(), SILVESTER);
    assert_eq!(d.stand(), vorher);
    assert_eq!(d.reserviere("a", 600), None, "die Zusage gilt weiter");
    assert_eq!(d.reserviere("c", 301).as_deref(), Some("monat"));
    assert_eq!(d.reserviere("c", 300), None);
    assert_eq!(d.nummer(), 5);
}

#[test]
fn eine_beschaedigte_oder_neuere_datei_bleibt_und_ist_nie_leer() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    assert_eq!(d.reserviere("a", 5), None);
    let gut = fs::read_to_string(d.datei()).unwrap();
    for kaputt in [
        String::new(),
        "{}".into(),
        gut[..gut.len() / 2].to_string(),
        gut.replace("\"format\": 1", "\"format\": 2"),
        gut.replace("\"format\": 1", "\"format\": 1, \"neues\": true"),
        gut.replace("2026-12", "2026-13"),
        gut.replace("\"hoechstens\": 5", "\"hoechstens\": -5"),
    ] {
        assert_ne!(kaputt, gut);
        fs::write(d.datei(), &kaputt).unwrap();
        for (methode, weg, inhalt) in [
            ("GET", "stand", Value::Null),
            ("POST", "reservieren", json!({ "id": "b", "wann": "2026-12-31T23:59:59Z", "hoechstens": 1 })),
            ("POST", "melden", json!({ "eintraege": [{ "id": "a", "wann": "2026-12-31T23:59:59Z", "hoechstens": 5, "kosten": 1, "zustand": "fertig" }] })),
            ("PUT", "limit", json!({ "limit": 1 })),
        ] {
            let (status, a) = d.frage(methode, &format!("/admin/ki/{weg}"), inhalt);
            assert_eq!(status, 500, "{weg}: {a}");
            assert!(a["fehler"].as_str().unwrap().contains("unlesbar"));
        }
        assert_eq!(fs::read_to_string(d.datei()).unwrap(), kaputt, "nichts wird überschrieben");
    }
    // Was da ist, aber sich nicht als Datei lesen lässt, ist auch nicht leer.
    fs::remove_file(d.datei()).unwrap();
    fs::create_dir(d.datei()).unwrap();
    assert_eq!(d.frage("GET", "/admin/ki/stand", Value::Null).0, 500);
    fs::remove_dir(d.datei()).unwrap();
    fs::write(d.datei(), &gut).unwrap();
    assert_eq!(d.summen(), (0, 5, LIMIT - 5));
}

#[test]
fn ein_gesenktes_limit_haelt_nur_neues_auf() {
    let o = ort();
    let d = starte(o.path(), SILVESTER);
    assert_eq!(d.reserviere("a", 500), None);
    d.melde("a", 500, Some(400), "fertig");
    assert_eq!(d.reserviere("b", 100), None);
    let (status, a) = d.frage("PUT", "/admin/ki/limit", json!({ "limit": 300 }));
    assert_eq!((status, &a["stand"]), (200, &d.stand()));
    assert_eq!(d.summen(), (400, 100, 0));
    assert_eq!(d.reserviere("c", 1).as_deref(), Some("monat"));
    // Laufendes endet normal, auch mit einer Wiederholung davor.
    assert_eq!(d.reserviere("b", 100), None);
    d.melde("b", 100, Some(60), "fertig");
    assert_eq!(d.summen(), (460, 0, 0));
    assert_eq!(d.setze_limit(0), 200);
    assert_eq!(d.setze_limit(461), 200);
    assert_eq!(d.reserviere("c", 1), None);
    assert_eq!(d.setze_limit(LIMIT + 1), 400);
    assert_eq!(d.stand()["limit"].as_u64(), Some(461));
}

#[test]
fn der_zaehler_kommt_mit_der_rueck_sicherung_zurueck() {
    let (o, o2) = (ort(), ort());
    let alt = starte(o.path(), SILVESTER);
    assert_eq!(alt.reserviere("a", 500), None);
    alt.melde("a", 500, Some(400), "fertig");
    assert_eq!(alt.reserviere("b", 7), None);
    // Beide Fassungen der Rück-Sicherung nehmen ihn mit, und nur ihn.
    let (_, ganz) = alt.roh("GET", "/admin/sicherung", Some(SPIELLEITUNG), b"");
    let (_, klein) = alt.roh("GET", "/admin/sicherung/klein", Some(SPIELLEITUNG), b"");
    assert_eq!(ganz, klein);
    assert_eq!(archiv::dateien(&alt.daten).unwrap().iter().map(|d| d.0.as_str()).collect::<Vec<_>>(), ["ki/kosten.json"]);

    let neu = starte(o2.path(), SILVESTER);
    // Abfragen hindern das Zurückspielen nicht, eine Absage auch nicht.
    assert_eq!(neu.nummer(), 0);
    assert_eq!(neu.reserviere("x", LIMIT + 1).as_deref(), Some("monat"));
    let (status, a) = neu.roh("PUT", "/admin/sicherung", Some(SPIELLEITUNG), &klein);
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&a));
    assert_eq!(neu.stand(), alt.stand(), "der Stand gilt sofort");
    assert_eq!(neu.reserviere("b", 7), None);
    assert_eq!(neu.reserviere("a", 500).as_deref(), Some("abgeschlossen"));
    // Ein gefüllter Zähler wird nie überschrieben.
    assert_eq!(alt.roh("PUT", "/admin/sicherung", Some(SPIELLEITUNG), &klein).0, 409);
}

/// Wer beim Zurückspielen reserviert, überschreibt den zurückgespielten Stand
/// nie mit einem leeren: Entweder kommt beides zusammen oder das
/// Zurückspielen wird abgelehnt.
#[test]
fn reservieren_beim_zurueckspielen_verliert_nichts() {
    let o = ort();
    let alt = starte(o.path(), SILVESTER);
    alt.melde("a", 500, Some(400), "fertig");
    let (_, sicherung) = alt.roh("GET", "/admin/sicherung", Some(SPIELLEITUNG), b"");
    for runde in 0..10 {
        let o2 = ort();
        let neu = starte(o2.path(), SILVESTER);
        let status = std::thread::scope(|s| {
            let r = s.spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(runde / 2));
                assert_eq!(neu.reserviere("b", 7), None);
            });
            let status = neu.roh("PUT", "/admin/sicherung", Some(SPIELLEITUNG), &sicherung).0;
            r.join().unwrap();
            status
        });
        match status {
            200 => assert_eq!(neu.summen(), (400, 7, LIMIT - 407)),
            409 => assert_eq!(neu.summen(), (0, 7, LIMIT - 7)),
            s => panic!("{s}"),
        }
    }
}
