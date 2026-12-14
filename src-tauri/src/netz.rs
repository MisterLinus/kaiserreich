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
