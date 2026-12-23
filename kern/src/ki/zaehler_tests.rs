//! Der gemeinsame Zähler im Kern. Gegen einen echten Dienst über HTTP, mit
//! verlorenen Antworten und falschen Uhren, prüft `kizaehler_tests.rs` in der
//! Hülle.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use super::super::ablauf::{Ergebnis, Rahmen, fuehre_aus};
use super::super::kosten::{Limitgrund, Limits};
use super::super::preise::{CENT, DOLLAR};
use super::super::probe::Nachgestellt;
use super::super::{Anbieter, Auftrag, Kifehler, testfrage};
use super::*;

/// Sagt immer zu und schreibt mit, was der Reihe nach geschieht, auch bei
/// Claude.
#[derive(Default)]
struct Zeuge {
    verlauf: Mutex<Vec<String>>,
    gemeldet: Mutex<Vec<Meldung>>,
    /// Läuft, während eine Meldung unterwegs ist.
    nebenher: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    ordner: PathBuf,
}

impl fmt::Debug for Zeuge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Zeuge")
    }
}

impl Zeuge {
    /// Dazu, wie der letzte Eintrag gerade wirklich auf der Platte steht.
    fn merke(&self, was: &str) {
        let buch: serde_json::Value = std::fs::read(self.ordner.join("kosten.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let letzter = buch["eintraege"].as_array().and_then(|e| e.last()).cloned().unwrap_or_default();
        let text = |feld: &str| letzter[feld].as_str().unwrap_or("-").to_owned();
        self.verlauf.lock().unwrap().push(format!("{was}: {} {}", text("ausgang"), text("server")));
    }

    fn stand(&self) -> Stand {
        Stand { nummer: 5, jetzt: Timestamp::now(), limit: 70 * DOLLAR, verbraucht: 60 * DOLLAR, reserviert: 0, frei: 10 * DOLLAR }
    }
}

impl Zaehler for Zeuge {
    fn kennung(&self) -> String {
        "probe".into()
    }
    fn stand(&self, _: &AtomicBool) -> Antwort<Stand> {
        self.merke("stand");
        Ok(self.stand())
    }
    fn reserviere(&self, _: &str, _: Timestamp, _: Betrag, _: &AtomicBool) -> Antwort<Zusage> {
        self.merke("fragen");
        Ok(Zusage { zugesagt: true, grund: None, stand: self.stand() })
    }
    fn melde(&self, meldungen: &[Meldung], _: &AtomicBool) -> Antwort<Stand> {
        self.merke("melden");
        self.gemeldet.lock().unwrap().extend_from_slice(meldungen);
        if let Some(tu) = self.nebenher.lock().unwrap().take() {
            tu();
        }
        Ok(self.stand())
    }
    fn setze_limit(&self, _: Betrag, _: &AtomicBool) -> Antwort<Stand> {
        unreachable!()
    }
    fn anstossen(&self) {
        self.merke("anstossen");
    }
}

/// Claude, der mit in denselben Verlauf schreibt.
struct Claude<'a>(&'a Zeuge, Nachgestellt);

impl Anbieter for Claude<'_> {
    fn modelle(&self) -> Result<Vec<String>, Kifehler> {
        self.1.modelle()
    }
    fn zaehle(&self, auftrag: &Auftrag) -> Result<u64, Kifehler> {
        self.0.merke("zaehlen");
        self.1.zaehle(auftrag)
    }
    fn sende(&self, auftrag: &Auftrag, abbruch: &AtomicBool) -> Result<super::super::Antwort, Kifehler> {
        self.0.merke("senden");
        self.1.sende(auftrag, abbruch)
    }
}

fn aufbau(ordner: &Path) -> (Arc<Zeuge>, Kostenbuch) {
    let zeuge = Arc::new(Zeuge { ordner: ordner.to_path_buf(), ..Default::default() });
    let buch = Kostenbuch::der_app(ordner).mit_zaehler(Some(zeuge.clone()));
    (zeuge, buch)
}

fn starte(anbieter: &dyn Anbieter, buch: &Kostenbuch) -> Result<Ergebnis, Kifehler> {
    let nein = AtomicBool::new(false);
    let rahmen = Rahmen { zweck: "Test", zugesagt: Some(CENT), deckel: None, geduldig: false, abbruch: &nein, warte: &|_| {} };
    fuehre_aus(anbieter, buch, &testfrage("claude-sonnet-5-6").unwrap(), &rahmen)
}

static NIE: AtomicBool = AtomicBool::new(false);

#[test]
fn erst_der_server_dann_claude_und_jeder_schritt_vorher_auf_der_platte() {
    let tmp = tempfile::tempdir().unwrap();
    let (zeuge, buch) = aufbau(tmp.path());
    let e = starte(&Claude(&zeuge, Nachgestellt::neu()), &buch).unwrap();
    assert_eq!(*zeuge.verlauf.lock().unwrap(), ["stand: - -", "zaehlen: - -", "fragen: laeuft gefragt", "senden: laeuft zugesagt", "anstossen: fertig zugesagt"]);
    assert!(buch.steht_etwas_aus().unwrap());
    buch.gleiche_ab(&*zeuge, &NIE).unwrap();
    assert!(!buch.steht_etwas_aus().unwrap());
    let m = zeuge.gemeldet.lock().unwrap().clone();
    assert_eq!((m.len(), m[0].kosten, m[0].hoechstens, m[0].zustand), (1, e.kosten, e.hoechstens, Zustand::Fertig));
}

/// Ein gemeinsames Buch ohne Zähler sendet nichts, und die Testversion
/// bekommt nie einen.
#[test]
fn ohne_zaehler_geht_nichts_hinaus_und_die_testversion_fragt_keinen() {
    let tmp = tempfile::tempdir().unwrap();
    let anbieter = Nachgestellt::neu();
    let app = Kostenbuch::der_app(&tmp.path().join("app"));
    assert_eq!(starte(&anbieter, &app).unwrap_err(), Kifehler::Zaehler(Zaehlerfehler::Fehlt));
    assert!(anbieter.gezaehlt.lock().unwrap().is_empty() && app.uebersicht_jetzt().unwrap().eintraege.is_empty());

    let ordner = tmp.path().join("test");
    let zeuge = Arc::new(Zeuge { ordner: ordner.clone(), ..Default::default() });
    let test = Kostenbuch::neu(&ordner).mit_zaehler(Some(zeuge.clone()));
    starte(&anbieter, &test).unwrap();
    assert!(zeuge.verlauf.lock().unwrap().is_empty() && test.zaehler().is_none());
    let text = std::fs::read_to_string(ordner.join("kosten.json")).unwrap();
    assert!(!text.contains("server") && !ordner.join(DATEI).exists(), "{text}");
}

#[test]
fn ein_buch_von_frueher_bleibt_lesbar_und_wird_nicht_gemeldet() {
    let tmp = tempfile::tempdir().unwrap();
    let alt = r#"{"eintraege":[{"id":"alt","wann":"2026-12-22T12:00:00Z","zweck":"Testfrage","modell":"claude-sonnet-5-6","ausgang":"fertig","hoechstens":900,"kosten":7}]}"#;
    std::fs::write(tmp.path().join("kosten.json"), alt).unwrap();
    let (zeuge, buch) = aufbau(tmp.path());
    let u = buch.uebersicht("2026-12-23T12:00:00Z".parse().unwrap()).unwrap();
    assert_eq!((u.verbraucht, u.eintraege[0].server), (7, None));
    buch.gleiche_ab(&*zeuge, &NIE).unwrap();
    assert!(!buch.steht_etwas_aus().unwrap());
    assert!(zeuge.gemeldet.lock().unwrap().is_empty());
}

/// Die Zusage kam, ließ sich aber nicht festhalten: Es wird nichts gesendet
/// und nichts gezählt, und der Platz ist wieder frei.
#[test]
fn eine_zusage_die_nicht_auf_die_platte_kommt_gilt_nicht() {
    let tmp = tempfile::tempdir().unwrap();
    let (zeuge, buch) = aufbau(tmp.path());
    let anbieter = Claude(&zeuge, Nachgestellt::neu());
    // Der Stand und die Reservierung gelingen noch.
    crate::ablage::scheitere_nach(Some(2));
    let e = starte(&anbieter, &buch).unwrap_err();
    crate::ablage::scheitere_nach(None);
    assert!(matches!(e, Kifehler::Kostenbuch(_)), "{e:?}");
    assert_eq!(anbieter.1.gesendet.load(Ordering::SeqCst), 0);
    let u = buch.uebersicht_jetzt().unwrap();
    assert_eq!((u.verbraucht, u.reserviert, u.eintraege[0].ausgang), (0, 0, Ausgang::Gescheitert));
    buch.gleiche_ab(&*zeuge, &NIE).unwrap();
    assert_eq!(zeuge.gemeldet.lock().unwrap()[0].zustand, Zustand::Frei);
}

/// Endet ein Auftrag, während noch gemeldet wird, dass er läuft, geht sein
/// Ende nicht verloren.
#[test]
fn was_sich_beim_melden_aendert_bleibt_offen() {
    let tmp = tempfile::tempdir().unwrap();
    let (zeuge, buch) = aufbau(tmp.path());
    let mut platz = buch.reserviere(Timestamp::now(), "x", "claude-sonnet-5-6", CENT, None).unwrap();
    buch.gleiche_ab(&*zeuge, &NIE).unwrap();
    assert!(zeuge.gemeldet.lock().unwrap().is_empty(), "nur gefragt, das geht den Server nichts an");
    platz.sage_zu(Timestamp::now()).unwrap();
    vergiss_abgleich(&buch);
    *zeuge.nebenher.lock().unwrap() = Some(Box::new(move || platz.fertig(3).unwrap()));
    buch.gleiche_ab(&*zeuge, &NIE).unwrap();
    assert!(buch.steht_etwas_aus().unwrap());
    buch.gleiche_ab(&*zeuge, &NIE).unwrap();
    assert!(!buch.steht_etwas_aus().unwrap());
    let m: Vec<_> = zeuge.gemeldet.lock().unwrap().iter().map(|m| (m.zustand, m.kosten)).collect();
    assert_eq!(m, [(Zustand::Laeuft, CENT), (Zustand::Fertig, 3)]);
}

#[test]
fn ein_kaputter_merkzettel_meldet_lieber_alles_neu() {
    let tmp = tempfile::tempdir().unwrap();
    let (zeuge, buch) = aufbau(tmp.path());
    starte(&Nachgestellt::neu(), &buch).unwrap();
    buch.gleiche_ab(&*zeuge, &NIE).unwrap();
    buch.gleiche_ab(&*zeuge, &NIE).unwrap();
    assert_eq!(zeuge.gemeldet.lock().unwrap().len(), 1);
    for kaputt in ["", "{", r#"{"format":2,"server":"probe","nummer":5}"#] {
        zeuge.gemeldet.lock().unwrap().clear();
        std::fs::write(tmp.path().join(DATEI), kaputt).unwrap();
        buch.gleiche_ab(&*zeuge, &NIE).unwrap();
        assert_eq!(zeuge.gemeldet.lock().unwrap().len(), 1, "{kaputt}");
    }
}

// ---------- Eine zweite App ----------

const HELFER: &str = "KAISERREICH_PROBE_ZWEITE_APP";

/// Kein eigener Test: Als eigener Prozess gestartet, ist es eine zweite App
/// mit laufenden Aufträgen am selben Buch.
#[test]
fn helfer_zweite_app() {
    let Ok(angaben) = std::env::var(HELFER) else { return };
    let (was, ordner) = angaben.split_once('|').unwrap();
    let buch = if was == "test" { Kostenbuch::neu(Path::new(ordner)) } else { Kostenbuch::der_app(Path::new(ordner)) };
    let mut platz = buch.reserviere(Timestamp::now(), "zweite App", "claude-sonnet-5-6", CENT, None).unwrap();
    if was == "zugesagt" {
        platz.sage_zu(Timestamp::now()).unwrap();
    }
    println!("\nbereit");
    std::io::stdout().flush().unwrap();
    // Bis der Test sie beendet, höchstens eine Minute.
    std::thread::sleep(Duration::from_secs(60));
}

fn zweite_app(was: &str, ordner: &Path) -> Child {
    let mut kind = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "ki::zaehler::tests::helfer_zweite_app", "--nocapture", "--test-threads=1"])
        .env(HELFER, format!("{was}|{}", ordner.display()))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let zeilen = BufReader::new(kind.stdout.take().unwrap()).lines();
    assert!(zeilen.map_while(Result::ok).any(|z| z == "bereit"), "die zweite App startet nicht");
    kind
}

#[test]
fn zwei_apps_teilen_sich_buch_und_plaetze() {
    for (was, danach) in [("gefragt", (Ausgang::Gescheitert, 0)), ("zugesagt", (Ausgang::Abgebrochen, CENT)), ("test", (Ausgang::Abgebrochen, CENT))] {
        let tmp = tempfile::tempdir().unwrap();
        let buch = if was == "test" { Kostenbuch::neu(tmp.path()) } else { Kostenbuch::der_app(tmp.path()) };
        let mut kind = zweite_app(was, tmp.path());
        // Diese App startet: Der Auftrag der anderen läuft weiter.
        buch.raeume_auf().unwrap();
        let u = buch.uebersicht_jetzt().unwrap();
        assert_eq!((u.eintraege.len(), u.reserviert, u.eintraege[0].ausgang), (1, CENT, Ausgang::Laeuft), "{was}");
        // Zwei zugleich, über beide Apps zusammen.
        let meiner = buch.reserviere(Timestamp::now(), "x", "claude-sonnet-5-6", CENT, None).unwrap();
        assert!(matches!(buch.reserviere(Timestamp::now(), "x", "claude-sonnet-5-6", CENT, None), Err(Buchfehler::Limit(Limitgrund::Gleichzeitig))), "{was}");
        // Die andere stürzt ab. Das fällt auch ohne Neustart auf.
        kind.kill().unwrap();
        kind.wait().unwrap();
        let u = buch.uebersicht_jetzt().unwrap();
        assert_eq!((u.eintraege[1].ausgang, u.eintraege[1].kosten, u.reserviert), (danach.0, danach.1, CENT), "{was}");
        drop(buch.reserviere(Timestamp::now(), "x", "claude-sonnet-5-6", CENT, None).unwrap());
        drop(meiner);
        buch.raeume_auf().unwrap();
        let reste = std::fs::read_dir(tmp.path()).unwrap().flatten().filter(|d| d.file_name().to_string_lossy().starts_with("laeuft-")).count();
        assert_eq!(reste, 0, "{was}: gesperrte Dateien bleiben nicht liegen");
    }
}

#[test]
fn das_buch_auf_dem_pc_bleibt_die_zweite_schranke() {
    let tmp = tempfile::tempdir().unwrap();
    let (zeuge, buch) = aufbau(tmp.path());
    buch.setze_limits(Limits { monat: 1, auftrag: DOLLAR }).unwrap();
    let anbieter = Claude(&zeuge, Nachgestellt::neu());
    assert!(matches!(starte(&anbieter, &buch), Err(Kifehler::LimitDerApp(Limitgrund::Monat { .. }))));
    assert!(zeuge.verlauf.lock().unwrap().is_empty(), "dann braucht es auch den Server nicht");
}
