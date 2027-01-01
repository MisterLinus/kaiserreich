//! Der gemeinsame Zähler gegen einen echten Dienst über HTTP. Dazwischen
//! sitzt eine Leitung, die Antworten verliert, bremst oder verfälscht. Jeder
//! Punkt, an dem etwas ausfallen kann (Tabelle in `ki/zaehler.rs`), kommt
//! hier einmal vor. Claude ist nachgestellt, alle Schlüssel sind erfunden.

use super::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Ein Zähler im Speicher, der wie der Dienst zusagt. Für Tests, in denen es
/// um etwas anderes geht, auch in der Testversion.
#[derive(Debug, Default)]
struct ImSpeicher(Mutex<BTreeMap<String, (Betrag, bool)>>);

impl ImSpeicher {
    fn stand(&self) -> Stand {
        let b = self.0.lock().unwrap();
        let summe = |laeuft: bool| b.values().filter(|e| e.1 == laeuft).map(|e| e.0).sum::<Betrag>();
        let (verbraucht, reserviert) = (summe(false), summe(true));
        Stand { nummer: 1, jetzt: Zeitpunkt::now(), limit: HOECHSTES_MONATSLIMIT_DER_APP, verbraucht, reserviert, frei: HOECHSTES_MONATSLIMIT_DER_APP - verbraucht - reserviert }
    }
}

impl Zaehler for ImSpeicher {
    fn kennung(&self) -> String {
        "im Speicher".into()
    }
    fn stand(&self, _: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
        Ok(self.stand())
    }
    fn reserviere(&self, id: &str, _: Zeitpunkt, hoechstens: Betrag, _: &AtomicBool) -> Result<Zusage, Zaehlerfehler> {
        self.0.lock().unwrap().insert(id.into(), (hoechstens, true));
        Ok(Zusage { zugesagt: true, grund: None, stand: self.stand() })
    }
    fn melde(&self, meldungen: &[Meldung], _: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
        for m in meldungen {
            self.0.lock().unwrap().insert(m.id.clone(), (m.kosten, m.zustand == kaiserreich_kern::ki::zaehler::Zustand::Laeuft));
        }
        Ok(self.stand())
    }
    fn setze_limit(&self, _: Betrag, _: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
        Ok(self.stand())
    }
}

pub(crate) fn im_speicher() -> Arc<dyn Zaehler> {
    Arc::new(ImSpeicher::default())
}

/// Die Testversion fragt keinen Server, auch wenn ihr jemand einen gäbe.
#[test]
fn die_testversion_hat_keinen_gemeinsamen_zaehler() {
    let tmp = tempfile::tempdir().unwrap();
    let ort = Kiplatz::der_testversion(kaiserreich_kern::testwelt::Testordner::neu(tmp.path())).mit_zaehler(im_speicher());
    assert!(ort.zaehler().is_none() && ort.kostenbuch().zaehler().is_none() && !ort.kostenbuch().ist_gemeinsam());
    assert!(zaehlerstand(&ort).is_err() && setze_limit(&ort, 1).is_err());
    assert!(melde_nach(&ort, true).is_none());
}

/// Auch mit einer echten Adresse kommt dort keine Verbindung zustande.
#[cfg(feature = "testversion")]
#[test]
fn die_testversion_erreicht_keinen_dienst() {
    let lauscher = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    lauscher.set_nonblocking(true).unwrap();
    let z = Dienstzaehler { adresse: format!("http://{}", lauscher.local_addr().unwrap()), schluessel: "x".into() };
    assert_eq!(z.stand(&AtomicBool::new(false)), Err(Zaehlerfehler::Unerreichbar));
    assert!(lauscher.accept().is_err(), "niemand hat angeklopft");
}

#[test]
fn der_schluessel_zum_server_zeigt_sich_nicht() {
    let z = Dienstzaehler::neu(&Dienstzugang::neu("https://kaiserreich.test").unwrap());
    let text = format!("{z:?} {}", z.kennung());
    assert!(!text.contains(&z.schluessel) && !text.contains("kaiserreich.test"), "{text}");
}

#[cfg(not(feature = "testversion"))]
mod mit_dienst {
    use super::*;
    use kaiserreich_dienst::einstellungen::fingerabdruck;
    use kaiserreich_dienst::{Einstellungen, server};
    use kaiserreich_kern::datenordner::Umgebung;
    use kaiserreich_kern::ki::ablauf::{Ergebnis, Rahmen, fuehre_aus};
    use kaiserreich_kern::ki::kosten::{Ausgang, Kostenbuch, Limitgrund};
    use kaiserreich_kern::ki::preise::{self, CENT, DOLLAR};
    use kaiserreich_kern::ki::probe::Nachgestellt;
    use kaiserreich_kern::ki::zaehler::Serverstand;
    use kaiserreich_kern::ki::{Anbieter, Antwort, Auftrag, material, testfrage};
    use std::cell::Cell;
    use std::collections::VecDeque;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicI64, AtomicU32};
    use std::time::Instant;

    const SCHLUESSEL: &str = "erfundener-schluessel-zum-server";
    const MODELL: &str = "claude-sonnet-5-6";
    const RESERVIEREN: &str = "/admin/ki/reservieren";
    const MELDEN: &str = "/admin/ki/melden";
    const STAND: &str = "/admin/ki/stand";

    thread_local! {
        /// Um so viele Sekunden geht die Uhr dieses PCs anders.
        static VERSATZ: Cell<i64> = const { Cell::new(0) };
    }

    fn uhr() -> Zeitpunkt {
        Zeitpunkt::from_second(crate::geraet::jetzt() as i64 + VERSATZ.get()).unwrap()
    }

    // ---------- Server und Leitung ----------

    /// Was der Leitung bei der nächsten Anfrage an diesen Weg passiert.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Stoerung {
        /// Die Anfrage kommt nie an.
        AnfrageVerloren,
        /// Sie kommt an und wirkt, aber die Antwort geht verloren.
        AntwortVerloren,
        /// Sie kommt erst an, wenn der Test [`Dienst::liefere_nach`] ruft.
        Verspaetet,
        Status(u16),
        Langsam(u64),
        /// Sie kommt an und wirkt, aber die Antwort wartet, bis der Test
        /// `losgelassen` setzt.
        Angehalten,
        /// 200, aber nicht vom Zähler.
        Unsinn,
    }

    #[derive(Default)]
    struct Leitung {
        stoerungen: Mutex<VecDeque<(&'static str, Stoerung)>>,
        /// Jeder Weg, der gefragt wurde, mit Inhalt.
        verlauf: Mutex<Vec<(String, String)>>,
        verspaetet: Mutex<Vec<Vec<u8>>>,
        /// Zu [`Stoerung::Angehalten`]: Eine Antwort wartet gerade.
        angehalten: AtomicBool,
        losgelassen: AtomicBool,
        /// Niemand ließ los, die Antwort ging nach sehr langer Zeit von selbst.
        von_selbst: AtomicBool,
    }

    struct Dienst {
        tmp: tempfile::TempDir,
        /// Um so viele Sekunden geht seine Uhr anders.
        versatz: Arc<AtomicI64>,
        dahinter: SocketAddr,
        davor: SocketAddr,
        leitung: Arc<Leitung>,
        _ende: tokio::sync::oneshot::Sender<()>,
    }

    fn lies_anfrage(s: &mut TcpStream) -> Option<(String, Vec<u8>)> {
        let (mut alles, mut stueck) = (Vec::new(), [0u8; 4096]);
        loop {
            if let Some(kopf) = alles.windows(4).position(|w| w == b"\r\n\r\n") {
                let text = String::from_utf8_lossy(&alles[..kopf]).to_lowercase();
                let laenge: usize = text.lines().find_map(|z| z.strip_prefix("content-length:")).map_or(0, |l| l.trim().parse().unwrap());
                if alles.len() >= kopf + 4 + laenge {
                    return Some((text.split(' ').nth(1)?.to_owned(), alles));
                }
            }
            match s.read(&mut stueck).ok()? {
                0 => return None,
                n => alles.extend_from_slice(&stueck[..n]),
            }
        }
    }

    fn leite_weiter(anfrage: &[u8], ziel: SocketAddr) -> Vec<u8> {
        let mut s = TcpStream::connect(ziel).unwrap();
        s.write_all(anfrage).unwrap();
        // Der Dienst schließt nach jeder Antwort.
        let mut antwort = Vec::new();
        let _ = s.read_to_end(&mut antwort);
        antwort
    }

    fn antwort(status: u16, inhalt: &str) -> Vec<u8> {
        format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{inhalt}", inhalt.len()).into_bytes()
    }

    impl Leitung {
        fn bediene(&self, mut s: TcpStream, ziel: SocketAddr) {
            let Some((pfad, anfrage)) = lies_anfrage(&mut s) else { return };
            let rumpf = anfrage.windows(4).position(|w| w == b"\r\n\r\n").map_or(String::new(), |i| String::from_utf8_lossy(&anfrage[i + 4..]).into_owned());
            self.verlauf.lock().unwrap().push((pfad.clone(), rumpf));
            let stoerung = {
                let mut alle = self.stoerungen.lock().unwrap();
                let stelle = alle.iter().position(|(p, _)| *p == pfad);
                stelle.and_then(|i| alle.remove(i)).map(|s| s.1)
            };
            let aus = match stoerung {
                None => leite_weiter(&anfrage, ziel),
                Some(Stoerung::AnfrageVerloren) => return,
                Some(Stoerung::AntwortVerloren) => {
                    leite_weiter(&anfrage, ziel);
                    return;
                }
                Some(Stoerung::Verspaetet) => return self.verspaetet.lock().unwrap().push(anfrage),
                Some(Stoerung::Status(n)) => antwort(n, "{}"),
                Some(Stoerung::Langsam(ms)) => {
                    let da = leite_weiter(&anfrage, ziel);
                    std::thread::sleep(Duration::from_millis(ms));
                    da
                }
                Some(Stoerung::Angehalten) => {
                    let da = leite_weiter(&anfrage, ziel);
                    self.losgelassen.store(false, Ordering::SeqCst);
                    self.angehalten.store(true, Ordering::SeqCst);
                    let beginn = Instant::now();
                    while !self.losgelassen.load(Ordering::SeqCst) {
                        if beginn.elapsed() > Duration::from_secs(120) {
                            self.von_selbst.store(true, Ordering::SeqCst);
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    da
                }
                Some(Stoerung::Unsinn) => antwort(200, "<html>Anmeldung im Hotel-WLAN</html>"),
            };
            let _ = s.write_all(&aus);
        }
    }

    impl Dienst {
        fn neu() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let e = Einstellungen {
                adresse: "127.0.0.1:0".into(),
                daten: tmp.path().join("dienst/daten"),
                zustand: tmp.path().join("dienst/zustand.toml"),
                admin: fingerabdruck(SCHLUESSEL),
                briefkasten: Some(tmp.path().join("briefkasten")),
                mailprogramm: None,
                ab_version: None,
            };
            let versatz = Arc::new(AtomicI64::new(0));
            let seine = versatz.clone();
            let (ende, rx) = tokio::sync::oneshot::channel::<()>();
            let (sag, bereit) = mpsc::channel();
            std::thread::spawn(move || {
                tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap().block_on(async move {
                    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                    sag.send(l.local_addr().unwrap()).unwrap();
                    let uhr = Arc::new(move || (crate::geraet::jetzt() as i64 + seine.load(Ordering::SeqCst)) as u64);
                    server::laufe_mit_uhr(l, e, uhr, async {
                        let _ = rx.await;
                    })
                    .await;
                });
            });
            let dahinter = bereit.recv().unwrap();
            let lauscher = TcpListener::bind("127.0.0.1:0").unwrap();
            let davor = lauscher.local_addr().unwrap();
            let leitung = Arc::new(Leitung::default());
            let l = leitung.clone();
            std::thread::spawn(move || {
                for s in lauscher.incoming().flatten() {
                    let l = l.clone();
                    std::thread::spawn(move || l.bediene(s, dahinter));
                }
            });
            Self { tmp, versatz, dahinter, davor, leitung, _ende: ende }
        }

        fn stoere(&self, pfad: &'static str, wie: &[Stoerung]) {
            self.leitung.stoerungen.lock().unwrap().extend(wie.iter().map(|s| (pfad, *s)));
        }

        /// Was sich verspätet hat, kommt jetzt an.
        fn liefere_nach(&self) {
            for anfrage in std::mem::take(&mut *self.leitung.verspaetet.lock().unwrap()) {
                leite_weiter(&anfrage, self.dahinter);
            }
        }

        fn gefragt(&self, pfad: &str) -> Vec<String> {
            self.leitung.verlauf.lock().unwrap().iter().filter(|(p, _)| p == pfad).map(|(_, i)| i.clone()).collect()
        }

        fn datei(&self) -> PathBuf {
            self.tmp.path().join("dienst/daten/ki/kosten.json")
        }

        /// Das Buch des Servers, wie es auf seiner Platte steht: Kennung,
        /// Monat, Zustand und was zählt.
        fn buch(&self) -> BTreeMap<String, (String, String, Betrag)> {
            let Ok(inhalt) = std::fs::read(self.datei()) else { return BTreeMap::new() };
            let v: Value = serde_json::from_slice(&inhalt).unwrap();
            v["eintraege"].as_object().unwrap().iter().map(|(id, e)| (id.clone(), (e["monat"].as_str().unwrap().into(), e["zustand"].as_str().unwrap().into(), e["kosten"].as_u64().unwrap()))).collect()
        }

        fn summe(&self) -> Betrag {
            self.buch().values().map(|e| e.2).sum()
        }

        fn zustaende(&self) -> Vec<(String, Betrag)> {
            self.buch().into_values().map(|(_, z, k)| (z, k)).collect()
        }

        /// Ein PC mit eigenem Windows-Konto. Derselbe Name ist derselbe PC.
        fn pc(&self, name: &str) -> Pc {
            self.pc_an(name, format!("http://{}", self.davor), SCHLUESSEL)
        }

        fn pc_an(&self, name: &str, adresse: String, schluessel: &str) -> Pc {
            let umgebung = Umgebung { merkdatei: Some(self.tmp.path().join(name).join("Kaiserreich/datenort.toml")), ..Default::default() };
            let zaehler = Arc::new(Dienstzaehler { adresse, schluessel: schluessel.into() });
            Pc { ort: Kiplatz::der_app(&umgebung, &self.tmp.path().join("Daten")).unwrap().mit_zaehler(zaehler) }
        }
    }

    #[derive(Clone)]
    struct Pc {
        ort: Kiplatz,
    }

    static NIE: AtomicBool = AtomicBool::new(false);

    impl Pc {
        fn buch(&self) -> Kostenbuch {
            self.ort.kostenbuch().mit_uhr(uhr)
        }

        fn sende(&self, claude: &dyn Anbieter) -> Result<Ergebnis, Kifehler> {
            self.sende_mit(claude, &NIE)
        }

        fn sende_mit(&self, claude: &dyn Anbieter, abbruch: &AtomicBool) -> Result<Ergebnis, Kifehler> {
            let rahmen = Rahmen { zweck: "Test", zugesagt: Some(CENT), deckel: None, geduldig: true, abbruch, warte: &|_| std::thread::sleep(Duration::from_millis(2)) };
            fuehre_aus(claude, &self.buch(), &testfrage(MODELL).unwrap(), &rahmen)
        }

        fn melde(&self) -> Stand {
            self.buch().gleiche_ab(self.ort.zaehler().unwrap().as_ref(), &NIE).unwrap()
        }

        /// Was hier zählt, über alle Monate, der älteste zuerst.
        fn hier(&self) -> Vec<(Ausgang, Betrag, Option<Serverstand>)> {
            let v: Value = serde_json::from_slice(&std::fs::read(self.ordner().join("kosten.json")).unwrap()).unwrap();
            serde_json::from_value::<Vec<kaiserreich_kern::ki::kosten::Eintrag>>(v["eintraege"].clone()).unwrap().into_iter().map(|e| (e.ausgang, e.kosten, e.server)).collect()
        }

        fn ordner(&self) -> PathBuf {
            self.ort.wurzel.join("KI-Kosten")
        }

        /// Die App endet mitten in dem, was gerade läuft, und startet neu.
        fn neustart(&self) {
            self.buch().raeume_auf().unwrap();
        }
    }

    /// Claude, dem beim Zählen und beim Senden etwas dazwischenkommt.
    struct Dabei<'a> {
        beim_zaehlen: &'a (dyn Fn() + Sync),
        beim_senden: &'a (dyn Fn() + Sync),
        claude: Nachgestellt,
    }

    impl<'a> Dabei<'a> {
        fn zaehlen(tu: &'a (dyn Fn() + Sync)) -> Self {
            Self { beim_zaehlen: tu, beim_senden: &|| {}, claude: Nachgestellt::neu() }
        }
        fn senden(tu: &'a (dyn Fn() + Sync)) -> Self {
            Self { beim_zaehlen: &|| {}, beim_senden: tu, claude: Nachgestellt::neu() }
        }
    }

    impl Anbieter for Dabei<'_> {
        fn modelle(&self) -> Result<Vec<String>, Kifehler> {
            self.claude.modelle()
        }
        fn zaehle(&self, a: &Auftrag) -> Result<u64, Kifehler> {
            (self.beim_zaehlen)();
            self.claude.zaehle(a)
        }
        fn sende(&self, a: &Auftrag, abbruch: &AtomicBool) -> Result<Antwort, Kifehler> {
            (self.beim_senden)();
            self.claude.sende(a, abbruch)
        }
    }

    fn unberuehrt(c: &Nachgestellt) -> bool {
        c.gezaehlt.lock().unwrap().is_empty() && nicht_gesendet(c)
    }

    fn nicht_gesendet(c: &Nachgestellt) -> bool {
        c.gesendet.load(Ordering::SeqCst) == 0
    }

    fn zaehler_sagt(f: &Kifehler) -> &Zaehlerfehler {
        let Kifehler::Zaehler(z) = f else { panic!("{f:?}") };
        z
    }

    // ---------- Der gewöhnliche Weg ----------

    #[test]
    fn der_server_zaehlt_erst_den_hoechstpreis_dann_den_wirklichen() {
        let d = Dienst::neu();
        let (a, b) = (d.pc("a"), d.pc("b"));
        let claude = Dabei { beim_zaehlen: &|| assert!(!d.gefragt(STAND).is_empty() && d.buch().is_empty(), "gefragt wird vor dem Zählen"), beim_senden: &|| assert_eq!(d.zustaende()[0].0, "laeuft"), claude: Nachgestellt::neu() };
        let e = a.sende(&claude).unwrap();
        assert_eq!(d.zustaende(), [("laeuft".into(), e.hoechstens)], "noch nicht gemeldet, also der Höchstpreis");
        let frage: Value = serde_json::from_str(&d.gefragt(RESERVIEREN)[0]).unwrap();
        assert_eq!(frage["hoechstens"].as_u64(), Some(e.hoechstens), "der zugeschnittene Preis");
        let mut felder: Vec<_> = frage.as_object().unwrap().keys().cloned().collect();
        felder.sort();
        assert_eq!(felder, ["hoechstens", "id", "wann"], "sonst nichts");
        assert!(melde_nach(&a.ort, false).is_some());
        assert_eq!(d.zustaende(), [("fertig".into(), e.kosten)]);
        assert_eq!(a.hier(), [(Ausgang::Fertig, e.kosten, Some(Serverstand::Gemeldet))]);
        assert!(melde_nach(&a.ort, false).is_none(), "es steht nichts mehr aus");

        // Der andere PC sieht es, und die Anzeige trennt beide.
        let f = b.sende(&Nachgestellt::neu()).unwrap();
        let z = zaehlerstand(&b.ort).unwrap();
        let stand = z.stand.unwrap();
        assert_eq!((z.hier, z.anderswo, stand.verbraucht, stand.reserviert), (f.kosten, e.kosten, e.kosten + f.kosten, 0));
        assert_eq!((stand.frei, z.problem, z.hinweis), (70 * DOLLAR - e.kosten - f.kosten, None, None));
    }

    /// Zählt Claude mehr als gedacht, wird die Antwort kürzer. Der Server
    /// bekommt den Preis danach.
    #[test]
    fn der_server_bekommt_den_preis_nach_dem_zuschnitt() {
        let d = Dienst::neu();
        let a = d.pc("a");
        let auftrag = testfrage(MODELL).unwrap();
        let ganz = preise::hoechstpreis(MODELL, Nachgestellt::neu().zaehle(&auftrag).unwrap(), auftrag.laengste_antwort).unwrap();
        let rahmen = Rahmen { zweck: "Test", zugesagt: Some(ganz * 9 / 10), deckel: None, geduldig: false, abbruch: &NIE, warte: &|_| {} };
        let e = fuehre_aus(&Nachgestellt::neu(), &a.buch(), &auftrag, &rahmen).unwrap();
        assert!(e.hoechstens < ganz && e.laengste_antwort < auftrag.laengste_antwort);
        assert_eq!(d.zustaende(), [("laeuft".into(), e.hoechstens)]);
    }

    /// Zählt Claude mehr als geschätzt, lernt die App daraus, auch wenn der
    /// Auftrag nicht startet. Beim Server steht nie mehr als angezeigt.
    #[test]
    fn gelernt_wird_auch_ohne_start_und_der_server_erfaehrt_nie_mehr_als_angezeigt() {
        let d = Dienst::neu();
        let a = d.pc("a");
        let auftrag = Auftrag { text: "Nur für das Lernen mit Server.".into(), ..testfrage(MODELL).unwrap() };
        let verhaeltnis = || material::verhaeltnis(&a.buch(), MODELL);
        let angezeigt = || preise::hoechstpreis(MODELL, material::schaetze(&auftrag, verhaeltnis()), auftrag.laengste_antwort).unwrap();
        let sende = |zugesagt| {
            let rahmen = Rahmen { zweck: "Test", zugesagt: Some(zugesagt), deckel: None, geduldig: false, abbruch: &NIE, warte: &|_| {} };
            fuehre_aus(&Nachgestellt::neu().zaehlt_prozent_mehr(60), &a.buch(), &auftrag, &rahmen)
        };
        let vorher = angezeigt();
        assert!(matches!(sende(vorher / 2), Err(Kifehler::TeurerAlsZugesagt { .. })));
        assert!(d.gefragt(RESERVIEREN).is_empty() && d.buch().is_empty(), "der Server erfährt davon nichts");
        assert!(verhaeltnis() > material::Verhaeltnis::EINS && angezeigt() > vorher);

        // Zum alten Preis nur gekürzt, zum neuen in voller Länge.
        for (zugesagt, ganz) in [(vorher, false), (angezeigt(), true)] {
            let e = sende(zugesagt).unwrap();
            assert_eq!(e.laengste_antwort == auftrag.laengste_antwort, ganz);
            let frage: Value = serde_json::from_str(d.gefragt(RESERVIEREN).last().unwrap()).unwrap();
            assert!(frage["hoechstens"].as_u64() == Some(e.hoechstens) && e.kosten <= e.hoechstens && e.hoechstens <= zugesagt);
        }
    }

    // ---------- Verlorene Antworten ----------

    #[test]
    fn eine_verlorene_zusage_wird_mit_derselben_kennung_noch_einmal_gefragt() {
        for wie in [Stoerung::AntwortVerloren, Stoerung::AnfrageVerloren, Stoerung::Unsinn, Stoerung::Status(500), Stoerung::Status(502)] {
            let d = Dienst::neu();
            let a = d.pc("a");
            d.stoere(RESERVIEREN, &[wie, wie]);
            let e = a.sende(&Nachgestellt::neu()).unwrap();
            let ids: Vec<Value> = d.gefragt(RESERVIEREN).iter().map(|i| serde_json::from_str::<Value>(i).unwrap()["id"].clone()).collect();
            assert!(ids.len() == 3 && ids.iter().all(|i| *i == ids[0]), "{wie:?}: {ids:?}");
            assert_eq!(d.zustaende(), [("laeuft".into(), e.hoechstens)], "{wie:?}: nur einmal gezählt");
        }
    }

    #[test]
    fn nach_der_dritten_verlorenen_zusage_wird_nichts_gesendet() {
        for wie in [Stoerung::AntwortVerloren, Stoerung::AnfrageVerloren, Stoerung::Status(500)] {
            let d = Dienst::neu();
            let (a, claude) = (d.pc("a"), Nachgestellt::neu());
            d.stoere(RESERVIEREN, &[wie; 3]);
            let f = a.sende(&claude).unwrap_err();
            assert!(zaehler_sagt(&f) == &Zaehlerfehler::Unerreichbar || wie == Stoerung::Status(500) && matches!(zaehler_sagt(&f), Zaehlerfehler::Gestoert(_)), "{f:?}");
            assert_eq!(d.gefragt(RESERVIEREN).len(), 3);
            assert!(nicht_gesendet(&claude));
            assert_eq!(a.hier(), [(Ausgang::Gescheitert, 0, Some(Serverstand::Gefragt))]);
            // Hatte der Server doch zugesagt, zählt er den Höchstpreis, bis er
            // von der Freigabe erfährt.
            assert_eq!(d.summe() > 0, wie == Stoerung::AntwortVerloren);
            a.melde();
            assert_eq!(d.zustaende(), [("frei".into(), 0)], "{wie:?}");
        }
    }

    /// Die Anfrage hing irgendwo fest und kommt erst an, wenn der Auftrag
    /// hier längst aufgegeben ist.
    #[test]
    fn eine_verspaetete_anfrage_belegt_nichts_mehr() {
        let d = Dienst::neu();
        let a = d.pc("a");
        d.stoere(RESERVIEREN, &[Stoerung::Verspaetet; 3]);
        a.sende(&Nachgestellt::neu()).unwrap_err();
        a.melde();
        d.liefere_nach();
        assert_eq!(d.zustaende(), [("frei".into(), 0)]);
        // Umgekehrt: erst die Anfrage, dann die Freigabe.
        d.stoere(RESERVIEREN, &[Stoerung::Verspaetet; 3]);
        a.sende(&Nachgestellt::neu()).unwrap_err();
        d.liefere_nach();
        assert!(d.summe() > 0);
        a.melde();
        assert_eq!(d.summe(), 0);
    }

    #[test]
    fn eine_verlorene_meldung_wird_wiederholt() {
        for wie in [Stoerung::AntwortVerloren, Stoerung::AnfrageVerloren, Stoerung::Status(500), Stoerung::Status(401), Stoerung::Status(404), Stoerung::Unsinn] {
            let d = Dienst::neu();
            let a = d.pc("a");
            let e = a.sende(&Nachgestellt::neu()).unwrap();
            for _ in 0..3 {
                d.stoere(MELDEN, &[wie]);
                assert!(melde_nach(&a.ort, false).is_none(), "{wie:?}");
                assert!(d.summe() >= e.kosten, "{wie:?}: nie weniger als ausgegeben");
                assert_eq!(a.hier()[0].2, Some(Serverstand::Zugesagt), "{wie:?}: es bleibt offen");
            }
            assert!(melde_nach(&a.ort, false).is_some());
            assert_eq!(d.zustaende(), [("fertig".into(), e.kosten)], "{wie:?}: mehrfach gemeldet, einmal gezählt");
        }
    }

    // ---------- Absagen ----------

    #[test]
    fn reicht_das_gemeinsame_limit_nicht_geht_kein_text_hinaus() {
        let d = Dienst::neu();
        let (a, b, claude) = (d.pc("a"), d.pc("b"), Nachgestellt::neu());
        setze_limit(&b.ort, CENT - 1).unwrap();
        let f = a.sende(&claude).unwrap_err();
        assert_eq!(f, Kifehler::LimitDerApp(Limitgrund::Gemeinsam { hoechstens: CENT, frei: CENT - 1 }));
        assert!(f.to_string().contains("gemeinsamen Monatslimit aller PCs"), "{f}");
        assert!(unberuehrt(&claude) && d.gefragt(RESERVIEREN).is_empty());

        // Auch ganz ohne zugesagten Preis: Ist nichts frei, wird nicht gezählt.
        setze_limit(&b.ort, 0).unwrap();
        let rahmen = Rahmen { zweck: "Test", zugesagt: None, deckel: None, geduldig: false, abbruch: &NIE, warte: &|_| {} };
        assert!(matches!(fuehre_aus(&claude, &a.buch(), &testfrage(MODELL).unwrap(), &rahmen), Err(Kifehler::LimitDerApp(Limitgrund::Gemeinsam { .. }))));
        assert!(unberuehrt(&claude));
        assert!(setze_limit(&a.ort, 70 * DOLLAR + 1).is_err());
        assert_eq!(setze_limit(&a.ort, 70 * DOLLAR).unwrap().stand.unwrap().limit, 70 * DOLLAR);
    }

    /// Zwischen dem Blick auf den Stand und der Frage nimmt der andere PC den
    /// Rest: Dann sagt der Server ab, und es wird nicht gesendet.
    #[test]
    fn nimmt_ein_anderer_pc_den_rest_sagt_der_server_ab() {
        let d = Dienst::neu();
        let (a, b) = (d.pc("a"), d.pc("b"));
        let dazwischen = || {
            setze_limit(&b.ort, CENT / 10).unwrap();
        };
        let claude = Dabei::zaehlen(&dazwischen);
        assert!(matches!(a.sende(&claude), Err(Kifehler::LimitDerApp(Limitgrund::Gemeinsam { .. }))));
        assert!(nicht_gesendet(&claude.claude));
        assert_eq!(a.hier()[0].1, 0);
        assert!(d.buch().is_empty());
        a.melde();
        assert_eq!(d.summe(), 0);
    }

    // ---------- Server weg, alt, gestört ----------

    #[test]
    fn jeder_ausfall_hat_seinen_satz_und_haelt_den_auftrag_auf() {
        let faelle: [(Stoerung, &str); 5] = [
            (Stoerung::Status(401), "nimmt den Schlüssel dieser Welt nicht an"),
            (Stoerung::Status(404), "Der Server kennt den gemeinsamen Zähler noch nicht. Er muss zuerst erneuert werden."),
            (Stoerung::Status(500), "gestört"),
            (Stoerung::AnfrageVerloren, "nicht erreichbar"),
            (Stoerung::Unsinn, "unverständlich"),
        ];
        for (wie, satz) in faelle {
            let d = Dienst::neu();
            let a = d.pc("a");
            // Schon beim Stand: Nicht einmal gezählt wird.
            let claude = Nachgestellt::neu();
            d.stoere(STAND, &[wie]);
            let f = a.sende(&claude).unwrap_err();
            assert!(f.to_string().contains(satz), "{f}");
            assert!(unberuehrt(&claude) && d.buch().is_empty() && a.buch().uebersicht_jetzt().unwrap().eintraege.is_empty());
            // Die Einstellungen sagen dasselbe und bleiben benutzbar.
            d.stoere(STAND, &[wie]);
            let z = zaehlerstand(&a.ort).unwrap();
            assert!(z.stand.is_none() && z.problem.is_some_and(|p| p.contains(satz)));
            // Erst bei der Frage nach der Zusage: gezählt, aber nicht gesendet.
            d.stoere(RESERVIEREN, &[wie; 3]);
            let f = a.sende(&claude).unwrap_err();
            assert!(f.to_string().contains(satz), "{f}");
            assert!(nicht_gesendet(&claude));
            assert_eq!(a.hier()[0].1, 0);
            // An 401 und 404 ändert Wiederholen nichts.
            assert_eq!(d.gefragt(RESERVIEREN).len(), if matches!(wie, Stoerung::Status(401 | 404)) { 1 } else { 3 });
            // Danach geht es ohne Weiteres wieder.
            d.leitung.stoerungen.lock().unwrap().clear();
            a.sende(&claude).unwrap();
        }
    }

    #[test]
    fn ein_echter_dienst_lehnt_falsche_schluessel_und_kaputte_buecher_ab() {
        let d = Dienst::neu();
        let claude = Nachgestellt::neu();
        let fremd = d.pc_an("a", format!("http://{}", d.dahinter), "falsch");
        assert_eq!(zaehler_sagt(&fremd.sende(&claude).unwrap_err()), &Zaehlerfehler::Schluessel);
        // Unter dieser Adresse antwortet niemand.
        let leer = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        assert_eq!(zaehler_sagt(&d.pc_an("b", format!("http://{leer}"), SCHLUESSEL).sende(&claude).unwrap_err()), &Zaehlerfehler::Unerreichbar);
        // Ein unlesbares Buch auf dem Server ist kein leeres.
        std::fs::create_dir_all(d.datei().parent().unwrap()).unwrap();
        std::fs::write(d.datei(), "{ kaputt").unwrap();
        let f = d.pc("c").sende(&claude).unwrap_err();
        assert!(matches!(zaehler_sagt(&f), Zaehlerfehler::Gestoert(g) if g.contains("unlesbar")), "{f}");
        assert!(unberuehrt(&claude));
        // Ohne HTTPS geht außerhalb der Tests gar nichts hinaus.
        assert_eq!(zaehler_sagt(&d.pc_an("d", format!("http://localhost:{}", d.davor.port()), SCHLUESSEL).sende(&claude).unwrap_err()), &Zaehlerfehler::Unerreichbar);
    }

    // ---------- Uhr und Monat ----------

    #[test]
    fn eine_falsche_uhr_haelt_den_auftrag_auf() {
        let d = Dienst::neu();
        let a = d.pc("a");
        for (versatz, geht) in [(3500, true), (-3500, true), (3700, false), (-3700, false), (400 * 86_400, false), (-400 * 86_400, false)] {
            VERSATZ.set(versatz);
            let claude = Nachgestellt::neu();
            let e = a.sende(&claude);
            if geht {
                e.unwrap();
            } else {
                let f = e.unwrap_err();
                assert_eq!(zaehler_sagt(&f), &Zaehlerfehler::Uhr);
                assert!(f.to_string().contains("mehr als eine Stunde"), "{f}");
                assert!(unberuehrt(&claude), "{versatz}");
            }
        }
        VERSATZ.set(0);
        // Melden geht trotzdem: Das Geld ist ausgegeben.
        d.versatz.store(7200, Ordering::SeqCst);
        a.melde();
        assert!(d.zustaende().iter().all(|(z, _)| z == "fertig"));
        assert!(zaehlerstand(&a.ort).unwrap().problem.unwrap().contains("Uhr"));
        d.versatz.store(0, Ordering::SeqCst);

        // Verstellt sie jemand mitten im Auftrag, gilt die Zusage nicht.
        let verstelle = || d.versatz.store(7200, Ordering::SeqCst);
        let claude = Dabei::zaehlen(&verstelle);
        assert_eq!(zaehler_sagt(&a.sende(&claude).unwrap_err()), &Zaehlerfehler::Uhr);
        assert!(nicht_gesendet(&claude.claude));
        a.melde();
        assert_eq!(d.zustaende().iter().filter(|(z, k)| z == "frei" && *k == 0).count(), 1);
    }

    /// Stellt beide Uhren auf so viele Sekunden vor dem Beginn eines Jahres.
    fn kurz_vor_neujahr(d: &Dienst, sekunden: i64) {
        let neujahr = "2027-01-01T00:00:00Z".parse::<Zeitpunkt>().unwrap().as_second();
        let versatz = neujahr - sekunden - crate::geraet::jetzt() as i64;
        VERSATZ.set(versatz);
        d.versatz.store(versatz, Ordering::SeqCst);
    }

    #[test]
    fn der_monat_der_zusage_zaehlt_auch_wenn_der_auftrag_im_naechsten_endet() {
        let d = Dienst::neu();
        let a = d.pc("a");
        kurz_vor_neujahr(&d, 1800);
        let monate = || d.buch().into_values().map(|(m, z, k)| (m, z, k)).collect::<Vec<_>>();
        let weiter = || d.versatz.store(d.versatz.load(Ordering::SeqCst) + 3000, Ordering::SeqCst);
        let e = a.sende(&Dabei::senden(&weiter)).unwrap();
        VERSATZ.set(VERSATZ.get() + 3000);
        a.neustart();
        let stand = a.melde();
        assert_eq!(monate(), [("2026-12".into(), "fertig".into(), e.kosten)]);
        assert_eq!((stand.verbraucht, stand.frei), (0, 70 * DOLLAR), "der Januar beginnt leer");
        let z = zaehlerstand(&a.ort).unwrap();
        assert_eq!((z.hier, z.anderswo), (0, 0));
        // Im neuen Monat geht es weiter.
        let f = a.sende(&Nachgestellt::neu()).unwrap();
        assert_eq!(a.melde().verbraucht, f.kosten);
        VERSATZ.set(0);
    }

    /// Ging die erste Zusage noch im alten Monat verloren, stünde der Auftrag
    /// beim Server dort und fehlte im neuen.
    #[test]
    fn eine_zusage_ueber_den_monatswechsel_hinweg_gilt_nicht() {
        let d = Dienst::neu();
        let a = d.pc("a");
        kurz_vor_neujahr(&d, 1800);
        d.stoere(RESERVIEREN, &[Stoerung::AntwortVerloren]);
        let gewartet = Cell::new(false);
        let warte = |_: Duration| {
            if !gewartet.replace(true) {
                VERSATZ.set(VERSATZ.get() + 1900);
                d.versatz.store(VERSATZ.get(), Ordering::SeqCst);
            }
        };
        let claude = Nachgestellt::neu();
        let rahmen = Rahmen { zweck: "Test", zugesagt: Some(CENT), deckel: None, geduldig: false, abbruch: &NIE, warte: &warte };
        let f = fuehre_aus(&claude, &a.buch(), &testfrage(MODELL).unwrap(), &rahmen).unwrap_err();
        assert_eq!(zaehler_sagt(&f), &Zaehlerfehler::Abgelehnt);
        assert!(nicht_gesendet(&claude));
        a.melde();
        assert_eq!(d.summe(), 0);
        a.sende(&claude).unwrap();
        VERSATZ.set(0);
    }

    // ---------- Der Server beginnt von vorn ----------

    #[test]
    fn nach_einer_rueck_sicherung_meldet_die_app_alles_neu() {
        let d = Dienst::neu();
        let (a, b) = (d.pc("a"), d.pc("b"));
        let ausgegeben: Betrag = (0..3).map(|_| a.sende(&Nachgestellt::neu()).unwrap().kosten).sum();
        a.melde();
        // Leer, wie nach einer neuen Einrichtung. Die Nummer ist kleiner.
        std::fs::remove_file(d.datei()).unwrap();
        assert_eq!(a.melde().verbraucht, ausgegeben);

        // Diesmal ist die Nummer schon höher, weil der andere PC viel tat. Die
        // App merkt es daran, dass weniger gezählt ist, als sie gemeldet hat.
        std::fs::remove_file(d.datei()).unwrap();
        for n in 0..20 {
            setze_limit(&b.ort, 60 * DOLLAR + n).unwrap();
        }
        assert_eq!(a.melde().verbraucht, ausgegeben);

        // Und wenn der andere auch viel ausgab, beim nächsten Start.
        std::fs::remove_file(d.datei()).unwrap();
        let bei_b: Betrag = (0..5).map(|_| b.sende(&Nachgestellt::neu()).unwrap().kosten).sum();
        b.melde();
        for n in 0..20 {
            setze_limit(&b.ort, 60 * DOLLAR + n).unwrap();
        }
        a.neustart();
        assert!(a.buch().steht_etwas_aus().unwrap());
        assert_eq!(a.melde().verbraucht, ausgegeben + bei_b);
    }

    /// Der nächste Auftrag prüft gegen den ganzen Stand, nicht gegen einen
    /// leeren Server.
    #[test]
    fn vor_dem_naechsten_auftrag_ist_alles_nachgemeldet() {
        let d = Dienst::neu();
        let a = d.pc("a");
        let e = a.sende(&Nachgestellt::neu()).unwrap();
        a.melde();
        std::fs::remove_file(d.datei()).unwrap();
        setze_limit(&d.pc("b").ort, e.kosten + CENT - 1).unwrap();
        let claude = Nachgestellt::neu();
        assert!(matches!(a.sende(&claude), Err(Kifehler::LimitDerApp(Limitgrund::Gemeinsam { frei, .. })) if frei == CENT - 1));
        assert!(unberuehrt(&claude));
    }

    #[test]
    fn beginnt_der_server_mitten_im_auftrag_von_vorn_wird_nicht_gesendet() {
        let d = Dienst::neu();
        let a = d.pc("a");
        let e = a.sende(&Nachgestellt::neu()).unwrap();
        a.melde();
        let leere = || std::fs::remove_file(d.datei()).unwrap();
        let claude = Dabei::zaehlen(&leere);
        assert_eq!(zaehler_sagt(&a.sende(&claude).unwrap_err()), &Zaehlerfehler::Zurueckgesetzt);
        assert!(nicht_gesendet(&claude.claude));
        // Der nächste Versuch meldet erst nach.
        let f = a.sende(&Nachgestellt::neu()).unwrap();
        assert_eq!(a.melde().verbraucht, e.kosten + f.kosten);

        // Während einer unterwegs ist: Er zählt weiter seinen Höchstpreis.
        let waehrend = || {
            leere();
            a.melde();
            let laeuft: Vec<_> = d.zustaende().into_iter().filter(|(z, _)| z == "laeuft").collect();
            assert!(laeuft.len() == 1 && laeuft[0].1 > 0, "{laeuft:?}");
        };
        let g = a.sende(&Dabei::senden(&waehrend)).unwrap();
        assert_eq!(a.melde().verbraucht, e.kosten + f.kosten + g.kosten);
    }

    /// Ein anderer Server weiß noch nichts, auch wenn seine Nummer höher ist.
    #[test]
    fn ein_neuer_server_erfaehrt_alles_aus_diesem_monat() {
        let (alt, neu) = (Dienst::neu(), Dienst::neu());
        let a = alt.pc("a");
        let e = a.sende(&Nachgestellt::neu()).unwrap();
        a.melde();
        for n in 0..9 {
            setze_limit(&neu.pc("b").ort, 60 * DOLLAR + n).unwrap();
        }
        let umgezogen = alt.pc_an("a", format!("http://{}", neu.davor), SCHLUESSEL);
        assert_eq!(umgezogen.melde().verbraucht, e.kosten);
        assert_eq!(neu.zustaende(), [("fertig".into(), e.kosten)]);
    }

    // ---------- Absturz ----------

    #[test]
    fn nach_jedem_absturz_zaehlen_beide_dasselbe() {
        // Bis wohin der Auftrag kam, und was er danach zählt.
        for (schritt, zaehlt) in [("nur hier gefragt", 0), ("Server hat zugesagt", 0), ("Zusage auf der Platte", CENT), ("fertig, nicht gemeldet", 7)] {
            let d = Dienst::neu();
            let a = d.pc("a");
            let zaehler = a.ort.zaehler().unwrap().clone();
            let mut platz = a.buch().reserviere(uhr(), "x", MODELL, CENT, None).unwrap();
            let id = a.buch().uebersicht_jetzt().unwrap().eintraege[0].id.clone();
            if schritt != "nur hier gefragt" {
                let z = zaehler.reserviere(&id, uhr(), CENT, &NIE).unwrap();
                if schritt != "Server hat zugesagt" {
                    platz.sage_zu(z.stand.jetzt).unwrap();
                }
            }
            if zaehlt == 7 {
                platz.fertig(7).unwrap();
            }
            std::mem::forget(platz);
            assert!(schritt == "nur hier gefragt" || d.summe() >= zaehlt);
            a.neustart();
            assert!(a.buch().steht_etwas_aus().unwrap(), "{schritt}");
            a.melde();
            assert_eq!((d.summe(), a.hier()[0].1, a.hier()[0].2), (zaehlt, zaehlt, Some(Serverstand::Gemeldet)), "{schritt}");
            // Der Platz ist wieder frei.
            assert_eq!(a.buch().uebersicht_jetzt().unwrap().reserviert, 0);
        }
    }

    /// Stürzt der Faden eines Auftrags ab, läuft die App weiter.
    #[test]
    fn stuerzt_nur_der_auftrag_ab_zaehlt_der_hoechstpreis() {
        let d = Dienst::neu();
        let a = d.pc("a");
        let platzt = || std::panic::panic_any("Probe");
        let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.sende(&Dabei::senden(&platzt))));
        assert!(e.is_err());
        let hoechstens = d.summe();
        a.melde();
        assert!(hoechstens > 0);
        assert_eq!(d.zustaende(), [("abgebrochen".into(), hoechstens)]);
        assert_eq!(a.hier(), [(Ausgang::Abgebrochen, hoechstens, Some(Serverstand::Gemeldet))]);
    }

    #[test]
    fn ein_abgerissener_auftrag_zaehlt_den_hoechstpreis() {
        for (fehler, frei) in [(Kifehler::Abgerissen, false), (Kifehler::Abgebrochen { unterwegs: true }, false), (Kifehler::KeinInternet, true), (Kifehler::LimitBeiAnthropic, true)] {
            let d = Dienst::neu();
            let a = d.pc("a");
            assert_eq!(a.sende(&Nachgestellt::mit_fehlern(vec![fehler.clone()])).unwrap_err(), fehler);
            let hoechstens = d.summe();
            a.melde();
            assert_eq!(d.zustaende(), [if frei { ("frei".into(), 0) } else { ("abgebrochen".into(), hoechstens) }], "{fehler:?}");
        }
    }

    // ---------- Abbrechen ----------

    #[test]
    fn abbrechen_geht_an_jeder_stelle() {
        /// Bricht ab, sobald der Server fertig ist und nur seine Antwort noch fehlt.
        fn brich_ab_beim_warten(d: &Dienst, abbruch: &AtomicBool) {
            while !d.leitung.angehalten.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            abbruch.store(true, Ordering::SeqCst);
        }
        // Vorher und während die App auf den Stand wartet: Es steht nirgends etwas.
        let d = Dienst::neu();
        let (a, claude, ja) = (d.pc("a"), Nachgestellt::neu(), AtomicBool::new(true));
        let nein = Kifehler::Abgebrochen { unterwegs: false };
        assert_eq!(a.sende_mit(&claude, &ja).unwrap_err(), nein);
        assert!(d.leitung.verlauf.lock().unwrap().is_empty());
        for (pfad, gezaehlt) in [(STAND, false), (RESERVIEREN, true)] {
            let d = Dienst::neu();
            let (a, claude, ja) = (d.pc("a"), Nachgestellt::neu(), AtomicBool::new(false));
            d.stoere(pfad, &[Stoerung::Angehalten]);
            std::thread::scope(|s| {
                s.spawn(|| brich_ab_beim_warten(&d, &ja));
                assert_eq!(a.sende_mit(&claude, &ja).unwrap_err(), nein, "{pfad}");
            });
            // Die Reihenfolge zählt, nicht die Uhr: Die Antwort hängt noch fest.
            assert!(!d.leitung.von_selbst.load(Ordering::SeqCst), "{pfad}: der Abbruch wartet nicht auf den Server");
            d.leitung.losgelassen.store(true, Ordering::SeqCst);
            assert_eq!(claude.gezaehlt.lock().unwrap().len(), usize::from(gezaehlt));
            assert!(nicht_gesendet(&claude));
            a.melde();
            assert_eq!(d.summe(), 0, "{pfad}");
            assert_eq!(d.buch().len(), usize::from(gezaehlt), "{pfad}");
        }
        // Beim Zählen, und zwischen Zusage und Senden.
        let d = Dienst::neu();
        let (a, ja) = (d.pc("a"), AtomicBool::new(false));
        let brich = || ja.store(true, Ordering::SeqCst);
        let claude = Dabei::zaehlen(&brich);
        assert_eq!(a.sende_mit(&claude, &ja).unwrap_err(), nein);
        assert!(nicht_gesendet(&claude.claude) && d.buch().is_empty());
        // Unterwegs: Claude hat ihn schon, es zählt der Höchstpreis.
        ja.store(false, Ordering::SeqCst);
        let claude = Dabei::senden(&brich);
        assert_eq!(a.sende_mit(&claude, &ja).unwrap_err(), Kifehler::Abgebrochen { unterwegs: true });
        let hoechstens = d.summe();
        a.melde();
        assert_eq!((d.zustaende(), hoechstens > 0), (vec![("abgebrochen".into(), hoechstens)], true));
    }

    /// Sagt zu und bricht im selben Augenblick ab.
    #[derive(Debug)]
    struct BrichtAb(Arc<dyn Zaehler>, Arc<AtomicBool>);

    impl Zaehler for BrichtAb {
        fn kennung(&self) -> String {
            self.0.kennung()
        }
        fn stand(&self, a: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
            self.0.stand(a)
        }
        fn reserviere(&self, id: &str, wann: Zeitpunkt, hoechstens: Betrag, a: &AtomicBool) -> Result<Zusage, Zaehlerfehler> {
            let zusage = self.0.reserviere(id, wann, hoechstens, a);
            self.1.store(true, Ordering::SeqCst);
            zusage
        }
        fn melde(&self, m: &[Meldung], a: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
            self.0.melde(m, a)
        }
        fn setze_limit(&self, limit: Betrag, a: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
            self.0.setze_limit(limit, a)
        }
    }

    #[test]
    fn abbrechen_nach_der_zusage_gibt_sie_zurueck() {
        let d = Dienst::neu();
        let (pc, ja, claude) = (d.pc("a"), Arc::new(AtomicBool::new(false)), Nachgestellt::neu());
        let a = Pc { ort: pc.ort.clone().mit_zaehler(Arc::new(BrichtAb(pc.ort.zaehler().unwrap().clone(), ja.clone()))) };
        assert_eq!(a.sende_mit(&claude, &ja).unwrap_err(), Kifehler::Abgebrochen { unterwegs: false });
        assert!(nicht_gesendet(&claude) && d.summe() > 0);
        assert_eq!(a.hier(), [(Ausgang::Gescheitert, 0, Some(Serverstand::Zugesagt))]);
        a.melde();
        assert_eq!(d.zustaende(), [("frei".into(), 0)]);
    }

    // ---------- Gleichzeitig ----------

    #[test]
    fn zwei_pcs_zugleich_kommen_nie_ueber_das_gemeinsame_limit() {
        let d = Dienst::neu();
        let limit = 3 * CENT;
        setze_limit(&d.pc("a").ort, limit).unwrap();
        let (durch, abgelehnt) = (AtomicU32::new(0), AtomicU32::new(0));
        // Jede Antwort verbraucht, was sie höchstens darf.
        std::thread::scope(|s| {
            for name in ["a", "a", "b", "b"] {
                let (d, durch, abgelehnt) = (&d, &durch, &abgelehnt);
                s.spawn(move || {
                    let pc = d.pc(name);
                    for _ in 0..4 {
                        let claude = Nachgestellt::neu().zaehlt_mehr(0);
                        match pc.sende(&claude) {
                            Ok(_) => durch.fetch_add(1, Ordering::SeqCst),
                            Err(Kifehler::LimitDerApp(Limitgrund::Gemeinsam { .. })) => abgelehnt.fetch_add(1, Ordering::SeqCst),
                            Err(f) => panic!("{f:?}"),
                        };
                        assert!(d.summe() <= limit, "{}", d.summe());
                    }
                });
            }
        });
        let (a, b) = (d.pc("a"), d.pc("b"));
        a.melde();
        let stand = b.melde();
        let hier: Betrag = [&a, &b].iter().flat_map(|p| p.hier()).map(|e| e.1).sum();
        assert_eq!((stand.verbraucht, stand.reserviert), (hier, 0));
        assert!(hier <= limit && durch.load(Ordering::SeqCst) >= 3 && abgelehnt.load(Ordering::SeqCst) >= 1, "{durch:?} {abgelehnt:?}");
    }

    /// Beide Male derselbe Ordner. Dass eine zweite App als eigener Prozess
    /// nichts durcheinanderbringt, prüft der Kern (`zaehler_tests.rs`).
    #[test]
    fn zweimal_gestartet_meldet_nichts_doppelt() {
        let d = Dienst::neu();
        let (erste, zweite) = (d.pc("a"), d.pc("a"));
        let nebenher = || {
            zweite.melde();
            assert_eq!(d.zustaende()[0].0, "laeuft");
        };
        let e = erste.sende(&Dabei::senden(&nebenher)).unwrap();
        std::thread::scope(|s| {
            s.spawn(|| erste.melde());
            s.spawn(|| zweite.melde());
        });
        assert_eq!(d.zustaende(), [("fertig".into(), e.kosten)]);
        assert_eq!(zweite.hier(), [(Ausgang::Fertig, e.kosten, Some(Serverstand::Gemeldet))]);
    }

    /// Ein Auftrag kann viele Minuten dauern. Dabei meldet der Hintergrund
    /// Runde um Runde, und niemand hält ihn für zu Ende.
    #[test]
    fn ein_langer_auftrag_uebersteht_viele_runden() {
        let d = Dienst::neu();
        let a = d.pc("a");
        let e = a.sende(&Nachgestellt::neu()).unwrap();
        let runden = || {
            for _ in 0..5 {
                melde_nach(&a.ort, true).unwrap();
                let laeuft: Vec<_> = d.zustaende().into_iter().filter(|(z, _)| z == "laeuft").collect();
                assert!(laeuft.len() == 1 && laeuft[0].1 > 0);
            }
            // Dazwischen läuft auch ein kürzerer durch und wird gemeldet.
            a.sende(&Nachgestellt::neu()).unwrap();
            a.melde();
            assert_eq!(d.zustaende().iter().filter(|(z, _)| z == "laeuft").count(), 1);
        };
        let f = a.sende(&Dabei::senden(&runden)).unwrap();
        a.melde();
        assert!(d.zustaende().iter().all(|(z, _)| z == "fertig"));
        assert_eq!(d.summe(), 2 * e.kosten + f.kosten);
    }

    /// Solange der Server trödelt, bleibt das Buch für alle anderen frei.
    #[test]
    fn ein_langsamer_server_haelt_die_app_nicht_auf() {
        let d = Dienst::neu();
        let a = d.pc("a");
        a.sende(&Nachgestellt::neu()).unwrap();
        a.melde();
        d.stoere(STAND, &[Stoerung::Langsam(2000)]);
        std::thread::scope(|s| {
            let anzeige = s.spawn(|| (Instant::now(), zaehlerstand(&a.ort).unwrap()).0.elapsed());
            while d.gefragt(STAND).len() < 2 {
                std::thread::sleep(Duration::from_millis(5));
            }
            let beginn = Instant::now();
            for _ in 0..5 {
                a.buch().uebersicht_jetzt().unwrap();
                a.buch().nach_akten().unwrap();
            }
            assert!(beginn.elapsed() < Duration::from_millis(1000), "{:?}", beginn.elapsed());
            assert!(!anzeige.is_finished());
            assert!(anzeige.join().unwrap() >= Duration::from_millis(1900));
        });
    }

    // ---------- Alles durcheinander ----------

    /// Viele Aufträge von zwei PCs, bei denen zufällig etwas ausfällt. Zu
    /// jedem Zeitpunkt zählt der Server mindestens, was Claude bis dahin
    /// berechnet haben kann, und am Ende genau das, was in den Büchern steht.
    #[test]
    fn der_server_zaehlt_nie_weniger_als_claude_berechnet_haben_kann() {
        /// Schreibt mit, was jeder gesendete Auftrag kosten kann.
        struct Kasse<'a>(Nachgestellt, &'a Mutex<Betrag>, &'a Dienst);
        impl Anbieter for Kasse<'_> {
            fn modelle(&self) -> Result<Vec<String>, Kifehler> {
                self.0.modelle()
            }
            fn zaehle(&self, a: &Auftrag) -> Result<u64, Kifehler> {
                self.0.zaehle(a)
            }
            fn sende(&self, a: &Auftrag, abbruch: &AtomicBool) -> Result<Antwort, Kifehler> {
                let hoechstens = preise::hoechstpreis(&a.modell, self.0.zaehle(a)?, a.laengste_antwort).unwrap();
                assert!(self.2.summe() >= *self.1.lock().unwrap() + hoechstens, "vor dem Senden zählt er ihn schon mit");
                let antwort = self.0.sende(a, abbruch);
                *self.1.lock().unwrap() += match &antwort {
                    Ok(a) => preise::kosten(&a.modell, &a.verbrauch).unwrap(),
                    Err(Kifehler::Abgerissen) => hoechstens,
                    Err(_) => 0,
                };
                antwort
            }
        }
        let d = Dienst::neu();
        let pcs = [d.pc("a"), d.pc("b")];
        let berechnet = Mutex::new(0);
        let mut zufall = 20_261_223u64;
        let mut wuerfle = |n: u64| {
            zufall = zufall.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (zufall >> 33) % n
        };
        let mut gesendet = 0;
        for _ in 0..120 {
            d.leitung.stoerungen.lock().unwrap().clear();
            for _ in 0..wuerfle(4) {
                let pfad = [STAND, RESERVIEREN, MELDEN][wuerfle(3) as usize];
                let wie = [Stoerung::AnfrageVerloren, Stoerung::AntwortVerloren, Stoerung::Verspaetet, Stoerung::Status(500), Stoerung::Status(401), Stoerung::Unsinn][wuerfle(6) as usize];
                d.stoere(pfad, &[wie]);
            }
            let pc = &pcs[wuerfle(2) as usize];
            let fehler = match wuerfle(5) {
                0 => vec![Kifehler::Abgerissen],
                1 => vec![Kifehler::KeinInternet],
                _ => Vec::new(),
            };
            let claude = Kasse(Nachgestellt::mit_fehlern(fehler), &berechnet, &d);
            let _ = pc.sende(&claude);
            gesendet += claude.0.gesendet.load(Ordering::SeqCst);
            let reicht = |wann: &str| assert!(d.summe() >= *berechnet.lock().unwrap(), "{wann}");
            reicht("nach dem Auftrag");
            if wuerfle(3) == 0 {
                d.liefere_nach();
                reicht("nach einer verspäteten Anfrage");
            }
            if wuerfle(2) == 0 {
                melde_nach(&pc.ort, false);
                reicht("nach dem Melden");
            }
            if wuerfle(4) == 0 {
                pc.neustart();
                reicht("nach einem Neustart");
            }
        }
        d.leitung.stoerungen.lock().unwrap().clear();
        d.liefere_nach();
        for pc in &pcs {
            pc.melde();
        }
        let hier: Betrag = pcs.iter().flat_map(Pc::hier).map(|e| e.1).sum();
        assert_eq!((d.summe(), hier), (*berechnet.lock().unwrap(), hier));
        assert_eq!(d.summe(), hier);
        assert!((20..120).contains(&gesendet), "beides kam vor: gesendet und aufgehalten ({gesendet})");
    }

    #[test]
    fn am_ablageort_steht_nichts_ueber_den_server() {
        let d = Dienst::neu();
        let a = d.pc("a");
        a.sende(&Nachgestellt::neu()).unwrap();
        a.melde();
        fn alles(o: &Path, aus: &mut String) {
            for e in std::fs::read_dir(o).unwrap().flatten() {
                if e.path().is_dir() { alles(&e.path(), aus) } else { *aus += &String::from_utf8_lossy(&std::fs::read(e.path()).unwrap_or_default()) }
            }
        }
        let mut text = String::new();
        alles(&a.ort.wurzel, &mut text);
        assert!(text.contains("gemeldet") && text.contains("nummer"));
        assert!(!text.contains(SCHLUESSEL) && !text.contains("127.0.0.1"), "{text}");
        assert!(!a.ordner().read_dir().unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("laeuft-")));
    }
}
