//! Claude am anderen Ende der Leitung (0.5.0, Schritt 2). Was gefragt und wie
//! geantwortet wird, steht im Kern (`kern/src/ki/claude.rs`); hier geht es
//! nur hinaus und wieder herein. Der Schlüssel steht allein im Kopf der
//! Anfrage und in keiner Meldung.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use kaiserreich_kern::ki::{Anbieter, Antwort, Auftrag, Kifehler, Schluessel, claude};
use serde_json::Value;
use ureq::Agent;

/// Mehr liest die App von einer Antwort nicht.
const LAENGSTE_ANTWORT: u64 = 32 * 1024 * 1024;

pub(crate) struct Claude {
    schluessel: Schluessel,
    basis: String,
    weg: fn(&str) -> (Agent, Arc<AtomicBool>),
}

impl Claude {
    pub(crate) fn neu(schluessel: Schluessel) -> Self {
        Self { schluessel, basis: format!("https://{}", claude::RECHNER), weg: |_| crate::verbindung::nur_zu_claude() }
    }

    #[cfg(test)]
    fn probe(schluessel: Schluessel, tor: u16) -> Self {
        Self { schluessel, basis: format!("http://127.0.0.1:{tor}"), weg: |basis| crate::verbindung::nur_zu_probe(basis.rsplit(':').next().unwrap().parse().unwrap()) }
    }

    /// Jede Anfrage bekommt ihren eigenen Weg. So steht fest, ob gerade diese
    /// schon verbunden war, als etwas schiefging.
    fn rufe(&self, pfad: &str, modell: &str, inhalt: Option<Value>) -> Result<String, Kifehler> {
        let (agent, verbunden) = (self.weg)(&self.basis);
        let adresse = format!("{}{pfad}", self.basis);
        let schief = |_: ureq::Error| if verbunden.load(Ordering::SeqCst) { Kifehler::Abgerissen } else { Kifehler::KeinInternet };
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
        let mut antwort = ergebnis.map_err(schief)?;
        let status = antwort.status().as_u16();
        let zeile = |name: &str| antwort.headers().get(name).and_then(|w| w.to_str().ok()).map(str::to_owned);
        let kopf = claude::Kopf {
            warten: zeile("retry-after").and_then(|w| w.parse().ok()).map(Duration::from_secs),
            nochmal: zeile("x-should-retry").and_then(|w| w.parse().ok()),
        };
        let text = antwort.body_mut().with_config().limit(LAENGSTE_ANTWORT).read_to_string();
        if (200..300).contains(&status) {
            return text.map_err(schief);
        }
        Err(claude::lies_fehler(status, kopf, modell, &text.unwrap_or_default()))
    }

    /// Beim Zählen und Prüfen kostet nichts, also reißt dort auch nichts ab,
    /// was zählen müsste.
    fn frage(&self, pfad: &str, modell: &str, inhalt: Option<Value>) -> Result<String, Kifehler> {
        self.rufe(pfad, modell, inhalt).map_err(|f| if f == Kifehler::Abgerissen { Kifehler::Ueberlastet { warten: None, nochmal: false } } else { f })
    }
}

impl Anbieter for Claude {
    fn modelle(&self) -> Result<Vec<String>, Kifehler> {
        claude::lies_modelle(&self.frage("/v1/models?limit=1000", "", None)?)
    }

    fn zaehle(&self, auftrag: &Auftrag) -> Result<u64, Kifehler> {
        claude::lies_zaehlung(&self.frage("/v1/messages/count_tokens", &auftrag.modell, Some(claude::zaehlanfrage(auftrag)))?)
    }

    fn sende(&self, auftrag: &Auftrag) -> Result<Antwort, Kifehler> {
        claude::lies_antwort(&self.rufe("/v1/messages", &auftrag.modell, Some(claude::anfrage(auftrag)))?)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use kaiserreich_kern::ki::ablauf::fuehre_aus;
    use kaiserreich_kern::ki::kosten::Kostenbuch;
    use kaiserreich_kern::ki::{TESTFRAGE, testfrage};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::Mutex;

    /// Erfunden und erst hier zusammengesetzt.
    pub(crate) fn erfunden() -> String {
        format!("sk-ant-{}-{}WXYZ", "usr", "a1B2_-".repeat(12))
    }

    type Post = Arc<Mutex<Vec<(String, String)>>>;

    /// Spielt Claude auf diesem PC nach. Liefert das Tor und die Post: Kopf
    /// und Inhalt jeder Anfrage. Eine leere Antwort legt einfach auf.
    fn spiele_claude(antworte: impl Fn(&str) -> String + Send + 'static) -> (u16, Post) {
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
                let antwort = antworte(&kopf);
                ablage.lock().unwrap().push((kopf, String::from_utf8(inhalt).unwrap()));
                strom.write_all(antwort.as_bytes()).unwrap();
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
                http("200 OK", "", r#"{"content":[{"type":"text","text":"Ein Jahr hat zwölf Monate."}],"stop_reason":"end_turn","usage":{"input_tokens":31,"output_tokens":14}}"#)
            }
        });
        let c = claude(tor);
        assert_eq!(c.modelle().unwrap(), ["claude-sonnet-5-6"]);
        let tmp = tempfile::tempdir().unwrap();
        let e = fuehre_aus(&c, &Kostenbuch::neu(tmp.path()), "Testfrage", &testfrage("claude-sonnet-5-6").unwrap(), &|_| {}).unwrap();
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
        assert!(matches!(c.sende(&testfrage("claude-sonnet-5-6").unwrap()), Err(Kifehler::Unklar(_))));
        std::thread::sleep(Duration::from_millis(100));
        assert!(fremd.accept().is_err(), "dort hat niemand angeklopft");
    }

    #[test]
    fn fehler_kommen_mit_dem_richtigen_grund_an() {
        let a = testfrage("claude-sonnet-5-6").unwrap();
        // Hier hört niemand zu.
        let zu = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(claude(zu).sende(&a), Err(Kifehler::KeinInternet));
        // Hier legt jemand mitten im Gespräch auf.
        let (tor, _) = spiele_claude(|_| String::new());
        assert_eq!(claude(tor).sende(&a), Err(Kifehler::Abgerissen));
        assert!(matches!(claude(tor).zaehle(&a), Err(Kifehler::Ueberlastet { nochmal: false, .. })));
        // Und hier reißt die Antwort ab.
        let (tor, _) = spiele_claude(|_| "HTTP/1.1 200 OK\r\nContent-Length: 500\r\n\r\n{\"content\"".into());
        assert_eq!(claude(tor).sende(&a), Err(Kifehler::Abgerissen));

        let (tor, _) = spiele_claude(|_| http("401 Unauthorized", "", r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#));
        let f = claude(tor).modelle().unwrap_err();
        assert_eq!(f, Kifehler::SchluesselUngueltig);
        assert!(!f.to_string().contains("sk-ant-"));
        let (tor, _) = spiele_claude(|_| http("529 Overloaded", "retry-after: 7\r\nx-should-retry: false\r\n", "{}"));
        assert_eq!(claude(tor).sende(&a), Err(Kifehler::Ueberlastet { warten: Some(Duration::from_secs(7)), nochmal: false }));
    }
}
