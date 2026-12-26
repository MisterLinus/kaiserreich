//! Der einzige Weg der App ins Netz (0.5.0, Schritt 1). Jede Verbindung zu
//! Server oder GitHub entsteht aus einem Agenten von hier.
//!
//! In der Testversion führt dieser Weg nirgendwohin: Statt der üblichen Teile
//! bekommt der Agent welche, die weder einen Namen nachschlagen noch eine
//! Verbindung öffnen können. Das entscheidet sich beim Bauen und lässt sich
//! in der fertigen App nicht umschalten.
//!
//! Zwei Ausnahmen gibt es: [`nur_zu_claude`] (seit Schritt 2) öffnet
//! verschlüsselte Verbindungen zu genau einem Rechner und zu keinem anderen.
//! Und solange die erfundene Probewelt offen ist, erreicht die Testversion
//! den Testserver (0.6.0). Mit einer Kopie der echten Welt führt auch dorthin
//! kein Weg. Umleitungen folgt keiner der beiden.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ureq::config::Config;
use ureq::http::Uri;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{ConnectionDetails, Connector, DefaultConnector, NextTimeout, Transport};
use ureq::{Agent, Error};

#[cfg(not(feature = "testversion"))]
pub(crate) fn agent(einstellung: Config) -> Agent {
    einstellung.new_agent()
}

#[cfg(feature = "testversion")]
pub(crate) fn agent(einstellung: Config) -> Agent {
    nur_zum_testserver(einstellung, crate::testversion::ist_probe)
}

/// Verbindet sich nur mit dem Testserver, und nur, solange `offen` es sagt.
#[cfg(any(test, feature = "testversion"))]
fn nur_zum_testserver(einstellung: Config, offen: fn() -> bool) -> Agent {
    let ziel = Ziel { art: "https", rechner: kaiserreich_kern::dienstzugang::TESTRECHNER.into(), tor: 443, offen: Some(offen) };
    let verbunden = Arc::new(AtomicBool::new(false));
    let hin = NurZu { ziel: ziel.clone(), dahinter: DefaultConnector::new(), verbunden: verbunden.clone() };
    Agent::with_parts(einstellung, hin, NurZu { ziel, dahinter: DefaultResolver::default(), verbunden })
}

/// Der eine Rechner, zu dem ein Weg führt.
#[derive(Debug, Clone)]
struct Ziel {
    art: &'static str,
    rechner: String,
    tor: u16,
    /// Steht der Weg gerade offen? Ohne Angabe immer.
    offen: Option<fn() -> bool>,
}

impl Ziel {
    fn pruefe(&self, uri: &Uri) -> Result<(), Error> {
        if self.offen.is_some_and(|offen| !offen()) {
            return Err(Error::Other("Zum Testserver geht es nur mit der Probewelt. Diese Welt bleibt auf diesem PC.".into()));
        }
        let tor = uri.port_u16().or(match uri.scheme_str() {
            Some("https") => Some(443),
            Some("http") => Some(80),
            _ => None,
        });
        if uri.scheme_str() == Some(self.art) && uri.host() == Some(self.rechner.as_str()) && tor == Some(self.tor) {
            return Ok(());
        }
        Err(Error::Other(format!("Von hier führt nur ein Weg zu {}.", self.rechner).into()))
    }
}

#[derive(Debug)]
struct NurZu<T> {
    ziel: Ziel,
    dahinter: T,
    /// Wird wahr, sobald eine Verbindung steht. Vorher kann nichts
    /// hinausgegangen sein.
    verbunden: Arc<AtomicBool>,
}

impl Resolver for NurZu<DefaultResolver> {
    fn resolve(&self, uri: &Uri, config: &Config, timeout: NextTimeout) -> Result<ResolvedSocketAddrs, Error> {
        self.ziel.pruefe(uri)?;
        self.dahinter.resolve(uri, config, timeout)
    }
}

impl Connector for NurZu<DefaultConnector> {
    type Out = Box<dyn Transport>;
    fn connect(&self, details: &ConnectionDetails, davor: Option<()>) -> Result<Option<Self::Out>, Error> {
        self.ziel.pruefe(details.uri)?;
        let da = self.dahinter.connect(details, davor)?;
        self.verbunden.store(true, Ordering::SeqCst);
        Ok(da)
    }
}

/// Wie lange jeder Abschnitt einer Anfrage dauern darf.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fristen {
    senden: Duration,
    /// Bis die Antwort beginnt.
    beginn: Duration,
    /// Für die Antwort selbst.
    lesen: Option<Duration>,
    /// Für alles zusammen.
    gesamt: Option<Duration>,
}

/// Für Antworten, die in einem Stück kommen.
pub(crate) const KURZ: Fristen = Fristen { senden: Duration::from_secs(60), beginn: Duration::from_secs(300), lesen: Some(Duration::from_secs(60)), gesamt: None };
/// Für Antworten, die nach und nach kommen. Auf Stille achtet, wer mitliest.
pub(crate) const MITLESEND: Fristen = Fristen { senden: Duration::from_secs(120), beginn: Duration::from_secs(300), lesen: None, gesamt: Some(Duration::from_secs(30 * 60)) };

/// Ein Agent, der nur Claude erreicht, und ob er schon verbunden war.
pub(crate) fn nur_zu_claude(fristen: Fristen) -> (Agent, Arc<AtomicBool>) {
    nur_zu(Ziel { art: "https", rechner: kaiserreich_kern::ki::claude::RECHNER.into(), tor: 443, offen: None }, fristen)
}

/// Für Proben: derselbe Weg, aber zu einem Server auf diesem PC.
#[cfg(test)]
pub(crate) fn nur_zu_probe(tor: u16, fristen: Fristen) -> (Agent, Arc<AtomicBool>) {
    nur_zu(Ziel { art: "http", rechner: "127.0.0.1".into(), tor, offen: None }, fristen)
}

fn nur_zu(ziel: Ziel, fristen: Fristen) -> (Agent, Arc<AtomicBool>) {
    let einstellung = Agent::config_builder()
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .https_only(ziel.art == "https")
        // Ein Umweg über einen fremden Vermittler wäre eine zweite Adresse.
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .user_agent(format!("Kaiserreich/{}", kaiserreich_kern::APP_VERSION))
        .timeout_resolve(Some(Duration::from_secs(10)))
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_send_body(Some(fristen.senden))
        .timeout_recv_response(Some(fristen.beginn))
        .timeout_recv_body(fristen.lesen)
        .timeout_global(fristen.gesamt)
        .build();
    let verbunden = Arc::new(AtomicBool::new(false));
    let hin = NurZu { ziel: ziel.clone(), dahinter: DefaultConnector::new(), verbunden: verbunden.clone() };
    let namen = NurZu { ziel, dahinter: DefaultResolver::default(), verbunden: verbunden.clone() };
    (Agent::with_parts(einstellung, hin, namen), verbunden)
}

#[cfg(test)]
mod tests {
    /// Fremde Adressen scheitern, bevor auch nur ein Name nachgeschlagen wird.
    #[test]
    fn der_weg_zu_claude_fuehrt_nirgendwo_anders_hin() {
        for fristen in [super::KURZ, super::MITLESEND] {
            let (agent, verbunden) = super::nur_zu_claude(fristen);
            for fremd in [
                "https://example.com/",
                "https://api.anthropic.com.example.com/",
                "https://api.anthropic.com@example.com/",
                "https://xapi.anthropic.com/",
                "https://console.anthropic.com/",
                "https://api.anthropic.com:8443/",
                "https://127.0.0.1/",
            ] {
                let grund = agent.get(fremd).call().unwrap_err().to_string();
                assert!(grund.contains("nur ein Weg"), "{fremd}: {grund}");
            }
            assert!(agent.get("http://api.anthropic.com/").call().is_err(), "unverschlüsselt geht gar nicht");
            assert!(!verbunden.load(std::sync::atomic::Ordering::SeqCst));
        }
    }

    #[test]
    fn zum_testserver_geht_es_nur_mit_der_probewelt_und_sonst_nirgendwohin() {
        let agent = |offen: fn() -> bool| super::nur_zum_testserver(ureq::Agent::config_builder().build(), offen);
        for adresse in ["https://test.kaiserreich-pen-and-paper.de/gesund", "https://kaiserreich-pen-and-paper.de/gesund", "https://api.github.com/"] {
            assert!(agent(|| false).get(adresse).call().unwrap_err().to_string().contains("nur mit der Probewelt"), "{adresse}");
        }
        for fremd in ["https://kaiserreich-pen-and-paper.de/", "https://api.github.com/", "http://test.kaiserreich-pen-and-paper.de/", "https://test.kaiserreich-pen-and-paper.de:8443/", "https://localhost/"] {
            assert!(agent(|| true).get(fremd).call().unwrap_err().to_string().contains("nur ein Weg"), "{fremd}");
        }
    }

    /// Eine neue Verbindung an diesem Weg vorbei wäre auch in der
    /// Testversion offen. Das fällt hier auf.
    #[test]
    fn niemand_verbindet_sich_an_dieser_stelle_vorbei() {
        let huelle = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut ordner = vec![huelle.join("src"), huelle.join("../kern/src")];
        let (mut funde, mut gelesen) = (Vec::new(), 0);
        while let Some(o) = ordner.pop() {
            for e in std::fs::read_dir(o).unwrap().flatten() {
                let (pfad, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
                if pfad.is_dir() {
                    ordner.push(pfad);
                } else if name.ends_with(".rs") && name != "verbindung.rs" && name != "tests.rs" && !name.ends_with("_tests.rs") {
                    gelesen += 1;
                    let text = std::fs::read_to_string(&pfad).unwrap();
                    let ohne_tests = text.split("#[cfg(test)]\nmod ").next().unwrap().split("#[cfg(test)]\r\nmod ").next().unwrap();
                    for wort in ["new_agent(", "new_with_defaults", "with_parts(", "ureq::get", "ureq::post", "ureq::run", "TcpStream", "UdpSocket", "ToSocketAddrs", "reqwest"] {
                        if ohne_tests.contains(wort) {
                            funde.push(format!("{name}: {wort}"));
                        }
                    }
                }
            }
        }
        assert!(gelesen > 60, "die Quelltexte wurden gefunden");
        assert!(funde.is_empty(), "{funde:?}");
    }
}
