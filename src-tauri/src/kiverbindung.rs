//! Claude am anderen Ende der Leitung (0.5.0, Schritt 2). Was gefragt und wie
//! geantwortet wird, steht im Kern (`kern/src/ki/claude.rs`); hier geht es
//! nur hinaus und wieder herein. Der Schlüssel steht allein im Kopf der
//! Anfrage und in keiner Meldung.

use std::io::{BufRead, BufReader};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use kaiserreich_kern::fehlerbericht::ohne_inhalt;
use kaiserreich_kern::ki::{Anbieter, Antwort, Auftrag, Kifehler, Schluessel, claude};
use serde_json::Value;
use ureq::http::Response;
use ureq::{Agent, Body};

use crate::verbindung::{Fristen, KURZ, MITLESEND};

/// Mehr liest die App von einer Antwort nicht.
const LAENGSTE_ANTWORT: u64 = 32 * 1024 * 1024;

/// So oft sieht ein wartender Auftrag nach, ob jemand abgebrochen hat.
const TAKT: Duration = Duration::from_millis(250);
/// Claude meldet sich beim Antworten etwa alle 30 Sekunden, auch wenn es noch
/// nachdenkt. Bleibt es länger still, ist die Verbindung tot.
const STILLE: Duration = Duration::from_secs(90);

#[derive(Clone)]
pub(crate) struct Claude {
    schluessel: Schluessel,
    basis: String,
    weg: fn(&str, Fristen) -> (Agent, Arc<AtomicBool>),
    stille: Duration,
}

impl Claude {
    pub(crate) fn neu(schluessel: Schluessel) -> Self {
        Self { schluessel, basis: format!("https://{}", claude::RECHNER), weg: |_, fristen| crate::verbindung::nur_zu_claude(fristen), stille: STILLE }
    }

    #[cfg(test)]
    fn probe(schluessel: Schluessel, tor: u16) -> Self {
        let weg = |basis: &str, fristen| crate::verbindung::nur_zu_probe(basis.rsplit(':').next().unwrap().parse().unwrap(), fristen);
        Self { schluessel, basis: format!("http://127.0.0.1:{tor}"), weg, stille: STILLE }
    }

    /// Stellt die Anfrage und wartet, bis die Antwort beginnt.
    ///
    /// Jede Anfrage bekommt ihren eigenen Weg. So steht fest, ob gerade diese
    /// schon verbunden war, als etwas schiefging.
    fn oeffne(&self, pfad: &str, inhalt: Option<Value>, fristen: Fristen) -> Result<Response<Body>, Kifehler> {
        let (agent, verbunden) = (self.weg)(&self.basis, fristen);
        let adresse = format!("{}{pfad}", self.basis);
        let ausweis = self.schluessel.ausweis();
        let ergebnis = match inhalt {
            None => agent.get(&adresse).header("authorization", ausweis.as_str()).header("anthropic-version", claude::FASSUNG).call(),
            Some(v) => agent
                .post(&adresse)
                .header("authorization", ausweis.as_str())
                .header("anthropic-version", claude::FASSUNG)
                .header("content-type", "application/json")
                .send(v.to_string()),
        };
        ergebnis.map_err(|_| if verbunden.load(Ordering::SeqCst) { Kifehler::Abgerissen } else { Kifehler::KeinInternet })
    }

    fn rufe(&self, pfad: &str, modell: &str, inhalt: Option<Value>) -> Result<String, Kifehler> {
        let mut antwort = nur_gelungene(self.oeffne(pfad, inhalt, KURZ)?, modell)?;
        lies_ganz(&mut antwort).ok_or(Kifehler::Abgerissen)
    }

    /// Sendet und setzt die Antwort zusammen, während sie ankommt. Gelesen
    /// wird in einem eigenen Faden: Hier bleibt Zeit, auf den Abbruch zu
    /// achten. Der Faden endet mit der nächsten Zeile, die keiner mehr will,
    /// spätestens mit der Gesamtfrist.
    fn rufe_mitlesend(&self, auftrag: &Auftrag, abbruch: &AtomicBool) -> Result<Antwort, Kifehler> {
        let (hin, her) = mpsc::channel();
        let (claude, modell, inhalt) = (self.clone(), auftrag.modell.clone(), claude::anfrage(auftrag));
        let lies = move || {
            ohne_inhalt(|| {
                if let Err(f) = claude.reiche_weiter(&modell, inhalt, &hin) {
                    let _ = hin.send(Err(f));
                }
            })
        };
        std::thread::Builder::new().name("ki-antwort".into()).spawn(lies).map_err(|_| Kifehler::Abgewiesen("Der Auftrag ließ sich auf diesem PC nicht starten.".into()))?;

        let mut mitleser = claude::Mitleser::default();
        // Bis die Antwort beginnt, gilt die Frist der Verbindung.
        let mut zuletzt: Option<Instant> = None;
        loop {
            if abbruch.load(Ordering::SeqCst) {
                return Err(Kifehler::Abgebrochen { unterwegs: true });
            }
            match her.recv_timeout(TAKT) {
                Ok(zeile) => {
                    mitleser.zeile(&zeile?)?;
                    zuletzt = Some(Instant::now());
                }
                Err(RecvTimeoutError::Timeout) if zuletzt.is_none_or(|z| z.elapsed() < self.stille) => {}
                // Zu Ende oder verstummt: Ob alles da ist, weiß der Mitleser.
                Err(_) => return mitleser.fertig(),
            }
        }
    }

    /// Der lesende Faden. Reißt die Antwort ab, hört er einfach auf.
    fn reiche_weiter(&self, modell: &str, inhalt: Value, hin: &Sender<Result<String, Kifehler>>) -> Result<(), Kifehler> {
        let antwort = self.oeffne("/v1/messages", Some(inhalt), MITLESEND)?;
        // Eine leere Zeile heißt: Es hat begonnen.
        let _ = hin.send(Ok(String::new()));
        let antwort = nur_gelungene(antwort, modell)?;
        let zeilen = BufReader::new(antwort.into_body().into_with_config().limit(LAENGSTE_ANTWORT).reader()).lines();
        for zeile in zeilen.map_while(Result::ok) {
            if hin.send(Ok(zeile)).is_err() {
                break;
            }
        }
        Ok(())
    }

    /// Beim Zählen und Prüfen kostet nichts, also reißt dort auch nichts ab,
    /// was zählen müsste.
    fn frage(&self, pfad: &str, modell: &str, inhalt: Option<Value>) -> Result<String, Kifehler> {
        self.rufe(pfad, modell, inhalt).map_err(|f| if f == Kifehler::Abgerissen { Kifehler::Ueberlastet { warten: None, nochmal: false } } else { f })
    }
}

fn lies_ganz(antwort: &mut Response<Body>) -> Option<String> {
    antwort.body_mut().with_config().limit(LAENGSTE_ANTWORT).read_to_string().ok()
}

/// Macht aus einer Fehlerantwort den passenden Grund.
fn nur_gelungene(mut antwort: Response<Body>, modell: &str) -> Result<Response<Body>, Kifehler> {
    if antwort.status().is_success() {
        return Ok(antwort);
    }
    let zeile = |name: &str| antwort.headers().get(name).and_then(|w| w.to_str().ok()).map(str::to_owned);
    let kopf = claude::Kopf {
        warten: zeile("retry-after").and_then(|w| w.parse().ok()).map(Duration::from_secs),
        nochmal: zeile("x-should-retry").and_then(|w| w.parse().ok()),
    };
    let text = lies_ganz(&mut antwort).unwrap_or_default();
    Err(claude::lies_fehler(antwort.status().as_u16(), kopf, modell, &text))
}

impl Anbieter for Claude {
    fn modelle(&self) -> Result<Vec<String>, Kifehler> {
        claude::lies_modelle(&self.frage("/v1/models?limit=1000", "", None)?)
    }

    fn zaehle(&self, auftrag: &Auftrag) -> Result<u64, Kifehler> {
        claude::lies_zaehlung(&self.frage("/v1/messages/count_tokens", &auftrag.modell, Some(claude::zaehlanfrage(auftrag)))?)
    }

    fn sende(&self, auftrag: &Auftrag, abbruch: &AtomicBool) -> Result<Antwort, Kifehler> {
        if abbruch.load(Ordering::SeqCst) {
            return Err(Kifehler::Abgebrochen { unterwegs: false });
        }
        if claude::mitlesend(auftrag) {
            return self.rufe_mitlesend(auftrag, abbruch);
        }
        claude::lies_antwort(&self.rufe("/v1/messages", &auftrag.modell, Some(claude::anfrage(auftrag)))?)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use kaiserreich_kern::ki::ablauf::{Rahmen, fuehre_aus};
    use kaiserreich_kern::ki::kosten::Kostenbuch;
    use kaiserreich_kern::ki::{Bild, Ende, Material, Materialart, TESTFRAGE, testfrage};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Mutex;

    /// Erfunden und erst hier zusammengesetzt.
    pub(crate) fn erfunden() -> String {
        format!("sk-ant-{}-{}WXYZ", "usr", "a1B2_-".repeat(12))
    }

    static NIE: AtomicBool = AtomicBool::new(false);

    type Post = Arc<Mutex<Vec<(String, String)>>>;

    /// Spielt Claude auf diesem PC nach. Liefert das Tor und die Post: Kopf
    /// und Inhalt jeder Anfrage. Eine leere Antwort legt einfach auf.
    fn spiele_claude(antworte: impl Fn(&str) -> String + Send + 'static) -> (u16, Post) {
        spiele(move |kopf, strom| strom.write_all(antworte(kopf).as_bytes()).unwrap())
    }

    /// Wie [`spiele_claude`], aber die Antwort kann in Stücken kommen.
    fn spiele(antworte: impl Fn(&str, &mut dyn Write) + Send + 'static) -> (u16, Post) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let tor = server.local_addr().unwrap().port();
        let post: Post = Default::default();
        let ablage = post.clone();
        std::thread::spawn(move || {
            for strom in server.incoming() {
                let mut strom = strom.unwrap();
                let mut leser = BufReader::new(strom.try_clone().unwrap());
                let (mut kopf, mut laenge) = (String::new(), 0usize);
                loop {
                    let mut zeile = String::new();
                    if leser.read_line(&mut zeile).unwrap() <= 2 {
                        break;
                    }
                    if let Some(l) = zeile.to_lowercase().strip_prefix("content-length:") {
                        laenge = l.trim().parse().unwrap();
                    }
                    kopf.push_str(&zeile);
                }
                let mut inhalt = vec![0; laenge];
                leser.read_exact(&mut inhalt).unwrap();
                ablage.lock().unwrap().push((kopf.clone(), String::from_utf8(inhalt).unwrap()));
                antworte(&kopf, &mut strom);
            }
        });
        (tor, post)
    }

    fn http(status: &str, kopf: &str, inhalt: &str) -> String {
        format!("HTTP/1.1 {status}\r\n{kopf}Content-Length: {}\r\nConnection: close\r\n\r\n{inhalt}", inhalt.len())
    }

    fn claude(tor: u16) -> Claude {
        Claude::probe(Schluessel::neu(&erfunden()).unwrap(), tor)
    }

    #[test]
    fn eine_testfrage_geht_hin_und_die_kosten_stimmen() {
        let (tor, post) = spiele_claude(|kopf| {
            if kopf.starts_with("GET /v1/models") {
                http("200 OK", "", r#"{"data":[{"id":"claude-sonnet-5-6"}],"has_more":false}"#)
            } else if kopf.contains("count_tokens") {
                http("200 OK", "", r#"{"input_tokens":30}"#)
            } else {
                http("200 OK", "", r#"{"model":"claude-sonnet-5-6","content":[{"type":"text","text":"Ein Jahr hat zwölf Monate."}],"stop_reason":"end_turn","usage":{"input_tokens":31,"output_tokens":14}}"#)
            }
        });
        let c = claude(tor);
        assert_eq!(c.modelle().unwrap(), ["claude-sonnet-5-6"]);
        let tmp = tempfile::tempdir().unwrap();
        let rahmen = Rahmen { zweck: "Testfrage", zugesagt: None, deckel: None, geduldig: false, abbruch: &NIE, warte: &|_| {} };
        let e = fuehre_aus(&c, &Kostenbuch::neu(tmp.path()), &testfrage("claude-sonnet-5-6").unwrap(), &rahmen).unwrap();
        assert_eq!((e.antwort.text.as_str(), e.kosten), ("Ein Jahr hat zwölf Monate.", 31 * 2000 + 14 * 10_000));

        let post = post.lock().unwrap();
        assert_eq!(post.len(), 3, "prüfen, zählen, senden");
        for (kopf, inhalt) in post.iter() {
            let klein = kopf.to_lowercase();
            assert!(klein.contains(&format!("authorization: bearer {}", erfunden().to_lowercase())) && klein.contains("anthropic-version: 2026-10-21"));
            assert!(kopf.contains(&erfunden()) && !klein.contains("x-api-key"), "nur ein Ausweis je Anfrage");
            assert!(!inhalt.contains("sk-ant"), "der Schlüssel steht nur im Kopf");
            if klein.starts_with("post") {
                let v: Value = serde_json::from_str(inhalt).unwrap();
                assert_eq!(v["messages"], serde_json::json!([{ "role": "user", "content": TESTFRAGE }]), "nichts als die feste Frage");
            }
        }
    }

    #[test]
    fn umleitungen_fuehren_nirgendwohin() {
        let fremd = TcpListener::bind("127.0.0.1:0").unwrap();
        fremd.set_nonblocking(true).unwrap();
        let ziel = format!("Location: http://{}/v1/messages\r\n", fremd.local_addr().unwrap());
        let (tor, _) = spiele_claude(move |_| http("307 Temporary Redirect", &ziel, ""));
        let c = claude(tor);
        assert!(matches!(c.modelle(), Err(Kifehler::Unklar(_))));
        assert!(matches!(c.sende(&testfrage("claude-sonnet-5-6").unwrap(), &NIE), Err(Kifehler::Unklar(_))));
        std::thread::sleep(Duration::from_millis(100));
        assert!(fremd.accept().is_err(), "dort hat niemand angeklopft");
    }

    #[test]
    fn fehler_kommen_mit_dem_richtigen_grund_an() {
        let a = testfrage("claude-sonnet-5-6").unwrap();
        // Hier hört niemand zu.
        let zu = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(claude(zu).sende(&a, &NIE), Err(Kifehler::KeinInternet));
        // Hier legt jemand mitten im Gespräch auf.
        let (tor, _) = spiele_claude(|_| String::new());
        assert_eq!(claude(tor).sende(&a, &NIE), Err(Kifehler::Abgerissen));
        assert!(matches!(claude(tor).zaehle(&a), Err(Kifehler::Ueberlastet { nochmal: false, .. })));
        // Und hier reißt die Antwort ab.
        let (tor, _) = spiele_claude(|_| "HTTP/1.1 200 OK\r\nContent-Length: 500\r\n\r\n{\"content\"".into());
        assert_eq!(claude(tor).sende(&a, &NIE), Err(Kifehler::Abgerissen));

        let (tor, _) = spiele_claude(|_| http("401 Unauthorized", "", r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#));
        let f = claude(tor).modelle().unwrap_err();
        assert_eq!(f, Kifehler::SchluesselUngueltig);
        assert!(!f.to_string().contains("sk-ant-"));
        let (tor, _) = spiele_claude(|_| http("529 Overloaded", "retry-after: 7\r\nx-should-retry: false\r\n", "{}"));
        assert_eq!(claude(tor).sende(&a, &NIE), Err(Kifehler::Ueberlastet { warten: Some(Duration::from_secs(7)), nochmal: false }));
    }

    /// Ein Auftrag mit Material, wie ihn der Lektor schickt.
    fn auftrag() -> Auftrag {
        let material = Material { art: Materialart::Artikel, kennung: "messodila0001".into(), titel: "Odila Varn".into(), geprueft: true, angaben: Vec::new(), absaetze: Vec::new() };
        Auftrag { text: "Prüfe den Artikel.".into(), material: vec![material], laengste_antwort: 8000, ..testfrage("claude-sonnet-5-6").unwrap() }
    }

    const ANFANG: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\nevent: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-sonnet-5-6\",\"content\":[],\"usage\":{\"input_tokens\":31,\"output_tokens\":1}}}\n\n";
    const SCHLUSS: &str = "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":14}}\n\nevent: message_stop\ndata: {\"type\":\"message_stop\"}\n\n";
    const PING: &str = "event: ping\ndata: {\"type\": \"ping\"}\n\n";

    fn stueck(text: &str) -> String {
        format!("event: content_block_delta\ndata: {}\n\n", serde_json::json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "text_delta", "text": text } }))
    }

    /// Schreibt, solange jemand zuhört.
    fn sage(strom: &mut dyn Write, text: &str) -> bool {
        strom.write_all(text.as_bytes()).is_ok()
    }

    #[test]
    fn eine_lange_antwort_wird_mitgelesen_und_abgerechnet() {
        let (tor, post) = spiele(|kopf, strom| {
            if kopf.contains("count_tokens") {
                sage(strom, &http("200 OK", "", r#"{"input_tokens":30}"#));
                return;
            }
            sage(strom, ANFANG);
            // Mitten im Umlaut geteilt und mit einer Pause, die länger ist
            // als ein Takt.
            let text = stueck("Zwölf Monate.");
            let (vorn, hinten) = text.as_bytes().split_at(text.find('ö').unwrap() + 1);
            strom.write_all(vorn).unwrap();
            std::thread::sleep(TAKT + Duration::from_millis(100));
            strom.write_all(hinten).unwrap();
            sage(strom, &format!("{PING}{SCHLUSS}"));
        });
        let tmp = tempfile::tempdir().unwrap();
        let rahmen = Rahmen { zweck: "profil:wiki-lektor", zugesagt: None, deckel: None, geduldig: true, abbruch: &NIE, warte: &|_| {} };
        let e = fuehre_aus(&claude(tor), &Kostenbuch::neu(tmp.path()), &auftrag(), &rahmen).unwrap();
        assert_eq!((e.antwort.text.as_str(), e.antwort.ende, e.kosten), ("Zwölf Monate.", Ende::Fertig, 31 * 2000 + 14 * 10_000));

        let post = post.lock().unwrap();
        let [gezaehlt, gesendet] = [0, 1].map(|i| serde_json::from_str::<Value>(&post[i].1).unwrap());
        assert_eq!((post.len(), gezaehlt.get("stream"), &gesendet["stream"]), (2, None, &Value::Bool(true)));
        assert_eq!(gezaehlt["messages"], gesendet["messages"]);
        assert!(post.iter().all(|(kopf, inhalt)| kopf.contains(&erfunden()) && !inhalt.contains("sk-ant")));
    }

    #[test]
    fn abbrechen_wirkt_unterwegs_sofort() {
        // Einmal, bevor die Antwort beginnt, einmal mitten darin, während
        // laufend etwas kommt.
        for mitten in [false, true] {
            let (tor, post) = spiele(move |_, strom| {
                if mitten {
                    sage(strom, ANFANG);
                }
                for _ in 0..200 {
                    std::thread::sleep(Duration::from_millis(50));
                    if mitten && !sage(strom, PING) {
                        return;
                    }
                }
            });
            let (abbruch, seit) = (AtomicBool::new(false), Instant::now());
            let e = std::thread::scope(|s| {
                s.spawn(|| {
                    while post.lock().unwrap().is_empty() {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    abbruch.store(true, Ordering::SeqCst);
                });
                claude(tor).sende(&auftrag(), &abbruch)
            });
            assert_eq!(e, Err(Kifehler::Abgebrochen { unterwegs: true }), "{mitten}");
            assert!(seit.elapsed() < Duration::from_secs(5), "{mitten}: {:?}", seit.elapsed());
        }
        // Vorher abgebrochen: Es geht gar nichts hinaus.
        let (tor, post) = spiele_claude(|_| String::new());
        assert_eq!(claude(tor).sende(&auftrag(), &AtomicBool::new(true)), Err(Kifehler::Abgebrochen { unterwegs: false }));
        assert!(post.lock().unwrap().is_empty());
    }

    #[test]
    fn stille_gilt_als_abgerissen_ein_ping_nicht() {
        let kurz = Duration::from_millis(1200);
        // Pings halten die Leitung über mehr als die Frist hinaus offen.
        let (tor, _) = spiele(|_, strom| {
            sage(strom, ANFANG);
            for _ in 0..6 {
                std::thread::sleep(Duration::from_millis(300));
                sage(strom, PING);
            }
            sage(strom, &format!("{}{SCHLUSS}", stueck("Da.")));
        });
        let c = Claude { stille: kurz, ..claude(tor) };
        assert_eq!(c.sende(&auftrag(), &NIE).unwrap().text, "Da.");

        for (rest, erwartet) in [("", Err(Kifehler::Abgerissen)), (SCHLUSS, Ok(Ende::Fertig))] {
            let (tor, _) = spiele(move |_, strom| {
                sage(strom, &format!("{ANFANG}{rest}"));
                std::thread::sleep(Duration::from_secs(10));
            });
            let (c, seit) = (Claude { stille: kurz, ..claude(tor) }, Instant::now());
            assert_eq!(c.sende(&auftrag(), &NIE).map(|a| a.ende), erwartet, "ist alles da, zählt es");
            assert!(seit.elapsed() < Duration::from_secs(8));
        }
    }

    #[test]
    fn mitgelesene_fehler_kommen_mit_dem_richtigen_grund_an() {
        let sende = |tor| claude(tor).sende(&auftrag(), &NIE);
        let zu = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(sende(zu), Err(Kifehler::KeinInternet));
        let ueberlastet = "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n";
        for (antwort, erwartet) in [
            // Legt auf, reißt ab, meldet nach dem 200 einen Fehler, antwortet mit etwas anderem.
            (String::new(), Kifehler::Abgerissen),
            (format!("{ANFANG}{}", stueck("Halb")), Kifehler::Abgerissen),
            (format!("{ANFANG}{ueberlastet}"), Kifehler::Abgerissen),
            (http("200 OK", "", "<html></html>"), Kifehler::Abgerissen),
            // Das hier kostet nichts.
            (http("401 Unauthorized", "", "{}"), Kifehler::SchluesselUngueltig),
            (http("413 Payload Too Large", "", "<html>"), Kifehler::ZuGross),
            (http("529 Overloaded", "retry-after: 7\r\nx-should-retry: false\r\n", "{}"), Kifehler::Ueberlastet { warten: Some(Duration::from_secs(7)), nochmal: false }),
        ] {
            let (tor, _) = spiele_claude(move |_| antwort.clone());
            assert_eq!(sende(tor), Err(erwartet));
        }
    }

    #[test]
    fn auch_beim_mitlesen_fuehren_umleitungen_nirgendwohin() {
        let fremd = TcpListener::bind("127.0.0.1:0").unwrap();
        fremd.set_nonblocking(true).unwrap();
        let ziel = format!("Location: http://{}/v1/messages\r\n", fremd.local_addr().unwrap());
        let (tor, _) = spiele_claude(move |_| http("307 Temporary Redirect", &ziel, ""));
        assert!(matches!(claude(tor).sende(&auftrag(), &NIE), Err(Kifehler::Unklar(_))));
        std::thread::sleep(Duration::from_millis(100));
        assert!(fremd.accept().is_err(), "dort hat niemand angeklopft");
    }

    #[test]
    fn bilder_gehen_nicht_stillschweigend_verloren() {
        let (tor, post) = spiele_claude(|kopf| if kopf.contains("count_tokens") { http("200 OK", "", r#"{"input_tokens":130}"#) } else { String::new() });
        let bild = Bild { name: "a.png".into(), art: "image/png", daten: b"foobar".to_vec(), breite: 1, hoehe: 1 };
        let a = Auftrag { bilder: vec![bild], ..auftrag() };
        assert_eq!(claude(tor).zaehle(&a), Ok(130));
        assert_eq!(claude(tor).sende(&a, &NIE), Err(Kifehler::Abgerissen));
        let post = post.lock().unwrap();
        assert_eq!(post.len(), 2);
        for (kopf, inhalt) in post.iter() {
            let v: Value = serde_json::from_str(inhalt).unwrap();
            let ergebnis = v["messages"][2]["content"][0]["content"].as_array().unwrap();
            assert_eq!(ergebnis.last().unwrap()["source"]["data"], "Zm9vYmFy", "beim Zählen und beim Senden: {kopf}");
        }
    }
}
