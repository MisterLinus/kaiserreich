//! Die einzige Stelle, an der die App ins Internet geht: Sie fragt GitHub
//! nach der neuesten Version und lädt auf Wunsch deren .exe.
//!
//! Mitgeschickt wird nichts über den Nutzer oder seine Daten, nur der Name
//! der App und ihre Version. Verschlüsselung und Zertifikate kommen von
//! Windows selbst.

use std::io::{Read, Write};
use std::time::Duration;

use kaiserreich_kern::update::{ADRESSE_DATEIEN, ADRESSE_NEUESTE, GROESSE_MAX, Quelle};
use kaiserreich_kern::{APP_VERSION, Fehler};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// Woher Versionen kommen: die Adresse der Beschreibung und der Anfang, den
/// jede Datei-Adresse haben muss.
pub(crate) struct Adressen {
    pub neueste: String,
    pub dateien: String,
    /// Wahr nur in der Probefassung, die gegen einen Server auf diesem PC prüft.
    pub probe: bool,
}

pub(crate) fn adressen() -> Adressen {
    // Nur eine eigens dafür gebaute Probefassung lässt sich umlenken. Die
    // gewöhnliche App kennt ausschließlich die feste Adresse bei GitHub.
    #[cfg(feature = "probequelle")]
    if let Ok(basis) = std::env::var("KAISERREICH_UPDATE_PROBE") {
        let basis = basis.trim_end_matches('/').to_string();
        return Adressen { neueste: format!("{basis}/latest.json"), dateien: format!("{basis}/"), probe: true };
    }
    Adressen { neueste: ADRESSE_NEUESTE.to_string(), dateien: ADRESSE_DATEIEN.to_string(), probe: false }
}

pub(crate) struct Github {
    agent: ureq::Agent,
    neueste: String,
}

impl Github {
    pub(crate) fn neu(adressen: &Adressen) -> Self {
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
        let agent = ureq::Agent::config_builder()
            .tls_config(tls)
            .https_only(!adressen.probe)
            .user_agent(format!("Kaiserreich/{APP_VERSION}"))
            .max_redirects(5)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(20)))
            .timeout_recv_body(Some(Duration::from_secs(30 * 60)))
            .build()
            .new_agent();
        Self { agent, neueste: adressen.neueste.clone() }
    }
}

fn netz(fehler: ureq::Error) -> Fehler {
    let grund = match &fehler {
        ureq::Error::StatusCode(403 | 429) => "GitHub nimmt gerade keine weiteren Anfragen an. Bitte versuche es in einer Stunde noch einmal.".to_string(),
        ureq::Error::StatusCode(code) => format!("GitHub antwortet mit dem Fehler {code}."),
        ureq::Error::Timeout(_) => "Die Verbindung ist zu langsam oder abgerissen.".to_string(),
        andere => format!("Es gibt keine Verbindung ins Internet, oder sie wird blockiert ({andere})."),
    };
    Fehler::Netz { grund }
}

impl Quelle for Github {
    fn neueste(&self) -> Result<Option<String>, Fehler> {
        match self.agent.get(&self.neueste).header("Accept", "application/vnd.github+json").call() {
            Ok(mut antwort) => antwort.body_mut().with_config().limit(2 * 1024 * 1024).read_to_string().map(Some).map_err(netz),
            // Solange noch keine Version veröffentlicht ist, meldet GitHub „nicht gefunden“.
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(fehler) => Err(netz(fehler)),
        }
    }

    fn lade(&self, adresse: &str, ziel: &mut dyn Write, weiter: &mut dyn FnMut(u64) -> bool) -> Result<(), Fehler> {
        let mut antwort = self.agent.get(adresse).header("Accept", "application/octet-stream").call().map_err(netz)?;
        let mut quelle = antwort.body_mut().with_config().limit(GROESSE_MAX).reader();
        let mut puffer = vec![0u8; 64 * 1024];
        let mut fertig: u64 = 0;
        loop {
            let gelesen = quelle.read(&mut puffer).map_err(|e| Fehler::Netz { grund: format!("Die Verbindung ist beim Laden abgerissen ({e}).") })?;
            if gelesen == 0 {
                return Ok(());
            }
            ziel.write_all(&puffer[..gelesen]).map_err(|e| Fehler::Update { grund: format!("Die geladene Datei ließ sich nicht speichern ({e}).") })?;
            fertig += gelesen as u64;
            if !weiter(fertig) {
                return Err(Fehler::Abgebrochen);
            }
        }
    }
}


/// Probe des Update-Wegs (Schritt 14): Ein kleiner Server auf diesem PC spielt
/// GitHub, mit einer Antwort wie bei einem echten Release und dem vollen
/// Release-Text von 0.4.0. Geprüft wird alles außer dem Neustart: finden,
/// laden über HTTP, Größe, Prüfsumme, Dateiart und Tausch. Mit
/// `KAISERREICH_PROBE_EXE` läuft die Probe mit einer echten .exe.
#[cfg(test)]
mod tests {
    use super::*;
    use kaiserreich_kern::update;
    use sha2::{Digest, Sha256};
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::sync::atomic::AtomicBool;

    /// Startet den Ersatz für GitHub. `antworten` bekommt die eigene Adresse
    /// und liefert Beschreibung und Datei. Er beantwortet zwei Anfragen.
    fn spiele_github(antworten: impl FnOnce(&str) -> (String, Vec<u8>)) -> Adressen {
        let lauscher = TcpListener::bind("127.0.0.1:0").unwrap();
        let basis = format!("http://{}", lauscher.local_addr().unwrap());
        let (beschreibung, datei) = antworten(&basis);
        std::thread::spawn(move || {
            for strom in lauscher.incoming().take(2) {
                let mut strom = strom.unwrap();
                let mut leser = BufReader::new(strom.try_clone().unwrap());
                let mut zeile = String::new();
                leser.read_line(&mut zeile).unwrap();
                loop {
                    let mut kopf = String::new();
                    if leser.read_line(&mut kopf).unwrap() <= 2 {
                        break;
                    }
                }
                let inhalt: &[u8] = if zeile.contains("/latest.json") { beschreibung.as_bytes() } else { &datei };
                write!(strom, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", inhalt.len()).unwrap();
                strom.write_all(inhalt).unwrap();
            }
        });
        Adressen { neueste: format!("{basis}/latest.json"), dateien: format!("{basis}/"), probe: true }
    }

    /// Die Antwort von GitHub zu einem Release mit genau einer .exe.
    fn release(basis: &str, version: &str, echt: &[u8], notizen: &str) -> String {
        let summe: String = Sha256::digest(echt).iter().map(|b| format!("{b:02x}")).collect();
        serde_json::json!({
            "tag_name": format!("v{version}"),
            "name": format!("Version {version}"),
            "body": notizen.replace('\n', "\r\n"),
            "html_url": format!("https://github.com/MisterLinus/kaiserreich/releases/tag/v{version}"),
            "published_at": "2026-12-21T18:00:00Z",
            "draft": false,
            "prerelease": false,
            "assets": [{
                "name": "Kaiserreich.exe",
                "size": echt.len(),
                "browser_download_url": format!("{basis}/download/Kaiserreich.exe"),
                "digest": format!("sha256:{summe}"),
            }],
        })
        .to_string()
    }

    #[test]
    fn der_update_weg_laeuft_von_der_suche_bis_zum_tausch() {
        let neu = match std::env::var("KAISERREICH_PROBE_EXE") {
            Ok(pfad) => std::fs::read(pfad).expect("Probe-.exe lesbar"),
            Err(_) => [b"MZ".as_slice(), &[7u8; 300_000]].concat(),
        };
        let notizen = include_str!("../../docs/patchnotes/0.4.0.md");
        let datei = neu.clone();
        let adressen = spiele_github(|basis| (release(basis, "0.4.0", &datei, notizen), datei.clone()));
        let quelle = Github::neu(&adressen);

        let angebot = update::suche(&quelle, "0.3.1", &adressen.dateien).unwrap().expect("0.3.1 findet 0.4.0");
        assert_eq!(angebot.version, "0.4.0");
        assert_eq!(angebot.groesse, neu.len() as u64);
        assert!(angebot.notizen.trim_end().ends_with("weiter."), "der ganze Release-Text kommt an");

        let ordner = tempfile::tempdir().unwrap();
        let exe = ordner.path().join("Kaiserreich.exe");
        std::fs::write(&exe, b"MZ alte Fassung").unwrap();
        let geladen = update::lade(&quelle, &angebot, &exe, &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        update::tausche(&exe, &geladen).unwrap();
        assert!(std::fs::read(&exe).unwrap() == neu, "die neue Fassung liegt an ihrem Platz");
        assert_eq!(std::fs::read(update::altplatz(&exe)).unwrap(), b"MZ alte Fassung");
        assert!(update::raeume_auf(&exe), "beim nächsten Start verschwindet die alte");
    }

    #[test]
    fn eine_kaputte_datei_wird_abgelehnt() {
        let echt = [b"MZ".as_slice(), &[1u8; 50_000]].concat();
        let mut kaputt = echt.clone();
        kaputt[1000] ^= 0xff;
        let adressen = spiele_github(|basis| (release(basis, "0.4.0", &echt, "## Neu\n- Probe"), kaputt));
        let quelle = Github::neu(&adressen);
        let angebot = update::suche(&quelle, "0.3.1", &adressen.dateien).unwrap().unwrap();
        let ordner = tempfile::tempdir().unwrap();
        let exe = ordner.path().join("Kaiserreich.exe");
        std::fs::write(&exe, b"MZ alt").unwrap();
        let fehler = update::lade(&quelle, &angebot, &exe, &AtomicBool::new(false), &mut |_, _| {}).unwrap_err();
        assert!(fehler.to_string().contains("Prüfsumme"), "{fehler}");
        assert_eq!(std::fs::read(&exe).unwrap(), b"MZ alt", "die alte Fassung bleibt");
        assert!(!update::ladeplatz(&exe).exists(), "nichts Halbes bleibt liegen");
    }
}
