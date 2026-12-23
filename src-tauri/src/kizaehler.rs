//! Der gemeinsame Kostenzähler auf dem Server der Spielleitung (0.5.0,
//! Schritt 8): die Verbindung dorthin, das Nachmelden im Hintergrund und was
//! die Einstellungen davon zeigen.
//!
//! Was wann gefragt und gemeldet wird, steht im Kern (`ki/zaehler.rs`). Der
//! Server erfährt nur Kennung, Zeit, Beträge und Zustand eines Auftrags.
//!
//! Jede Anfrage läuft in einem eigenen Faden: Antwortet der Server langsam,
//! kommt ein Abbruch trotzdem gleich an. Kein Fenster wartet darauf.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::fehlerbericht::ohne_inhalt;
use kaiserreich_kern::ki::Kifehler;
use kaiserreich_kern::ki::kosten::{HOECHSTES_MONATSLIMIT_DER_APP, hinweis};
use kaiserreich_kern::ki::preise::{Betrag, in_dollar};
use kaiserreich_kern::ki::zaehler::{Meldung, Stand, Zaehler, Zaehlerfehler, Zeitpunkt, Zusage, serverkennung, uhr_stimmt};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::kibefehle::im_hintergrund;
use crate::kiplatz::{self, Fassung, Kiplatz, abgewiesen};
use crate::{Zustand, fernkonten, testversion};

/// So lange darf der Server für eine Antwort brauchen.
const FRIST: u64 = 15;
/// So oft sieht nach, wer auf ihn wartet, ob jemand abgebrochen hat.
const TAKT: Duration = Duration::from_millis(100);
/// Eine Antwort ist ein kurzer Stand. Mehr liest die App nicht.
const LAENGSTE_ANTWORT: u64 = 64 * 1024;

#[derive(Clone)]
pub(crate) struct Dienstzaehler {
    adresse: String,
    schluessel: String,
}

/// Der Schlüssel zum Server zeigt sich auch bei der Fehlersuche nicht.
impl std::fmt::Debug for Dienstzaehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Dienstzaehler(…)")
    }
}

impl Dienstzaehler {
    pub(crate) fn neu(zugang: &Dienstzugang) -> Self {
        Self { adresse: zugang.adresse.trim_end_matches('/').to_owned(), schluessel: zugang.schluessel.clone() }
    }

    fn frage<T: DeserializeOwned>(&self, methode: &'static str, pfad: &'static str, inhalt: Option<Value>, abbruch: &AtomicBool) -> Result<T, Zaehlerfehler> {
        if abbruch.load(Ordering::SeqCst) {
            return Err(Zaehlerfehler::Abgebrochen);
        }
        let (hin, her) = mpsc::channel();
        let selbst = self.clone();
        let faden = move || {
            let _ = hin.send(ohne_inhalt(|| selbst.rufe(methode, pfad, inhalt)));
        };
        std::thread::Builder::new().name("ki-zaehler".into()).spawn(faden).map_err(|_| Zaehlerfehler::Unerreichbar)?;
        let text = loop {
            match her.recv_timeout(TAKT) {
                Ok(antwort) => break antwort?,
                // Die Anfrage ist womöglich schon angekommen. Der Kern meldet
                // den Auftrag danach frei.
                Err(RecvTimeoutError::Timeout) if abbruch.load(Ordering::SeqCst) => return Err(Zaehlerfehler::Abgebrochen),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Err(Zaehlerfehler::Unerreichbar),
            }
        };
        serde_json::from_str(&text).map_err(|_| Zaehlerfehler::Gestoert("Seine Antwort ist unverständlich.".into()))
    }

    fn rufe(&self, methode: &str, pfad: &str, inhalt: Option<Value>) -> Result<String, Zaehlerfehler> {
        // Nur Tests sprechen ohne HTTPS mit einem Dienst auf diesem PC.
        let https = !(cfg!(test) && self.adresse.starts_with("http://127.0.0.1:"));
        let agent = fernkonten::agent_mit(https, FRIST);
        let (adresse, ausweis) = (format!("{}{pfad}", self.adresse), format!("Bearer {}", self.schluessel));
        let anfrage = |r: ureq::RequestBuilder<ureq::typestate::WithBody>| r.header("Authorization", ausweis.as_str()).header("Content-Type", "application/json").send(inhalt.unwrap_or_default().to_string());
        let ergebnis = match methode {
            "GET" => agent.get(&adresse).header("Authorization", ausweis.as_str()).call(),
            "PUT" => anfrage(agent.put(&adresse)),
            _ => anfrage(agent.post(&adresse)),
        };
        let mut antwort = ergebnis.map_err(|_| Zaehlerfehler::Unerreichbar)?;
        let status = antwort.status().as_u16();
        let text = antwort.body_mut().with_config().limit(LAENGSTE_ANTWORT).read_to_string();
        match status {
            200 => text.map_err(|_| Zaehlerfehler::Unerreichbar),
            401 | 403 => Err(Zaehlerfehler::Schluessel),
            404 => Err(Zaehlerfehler::KenntNicht),
            _ => {
                let grund = text.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["fehler"].as_str().map(|g| g.chars().take(300).collect::<String>()));
                Err(Zaehlerfehler::Gestoert(grund.unwrap_or_else(|| format!("Er antwortet mit dem Fehler {status}."))))
            }
        }
    }
}

#[derive(serde::Deserialize)]
struct MitStand {
    stand: Stand,
}

impl Zaehler for Dienstzaehler {
    fn kennung(&self) -> String {
        serverkennung(&self.adresse, &self.schluessel)
    }

    fn stand(&self, abbruch: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
        self.frage("GET", "/admin/ki/stand", None, abbruch)
    }

    fn reserviere(&self, id: &str, wann: Zeitpunkt, hoechstens: Betrag, abbruch: &AtomicBool) -> Result<Zusage, Zaehlerfehler> {
        self.frage("POST", "/admin/ki/reservieren", Some(json!({ "id": id, "wann": wann, "hoechstens": hoechstens })), abbruch)
    }

    fn melde(&self, meldungen: &[Meldung], abbruch: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
        self.frage::<MitStand>("POST", "/admin/ki/melden", Some(json!({ "eintraege": meldungen })), abbruch).map(|m| m.stand)
    }

    fn setze_limit(&self, limit: Betrag, abbruch: &AtomicBool) -> Result<Stand, Zaehlerfehler> {
        self.frage::<MitStand>("PUT", "/admin/ki/limit", Some(json!({ "limit": limit })), abbruch).map(|m| m.stand)
    }

    fn anstossen(&self) {
        wecke();
    }
}

// ---------- Nachmelden ----------

const PAUSE: Duration = Duration::from_secs(60);
/// So viele Runden lang fragt niemand, wenn es nichts zu melden gibt. Danach
/// sieht die App nach, ob der Server von vorn begonnen hat.
const RUHIGE_RUNDEN: u32 = 10;

static GLOCKE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

fn wecke() {
    *GLOCKE.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
    GLOCKE.1.notify_all();
}

/// Wartet, bis jemand weckt oder die Zeit um ist.
fn warte(dauer: Duration) {
    let geweckt = GLOCKE.0.lock().unwrap_or_else(|e| e.into_inner());
    let (mut geweckt, _) = GLOCKE.1.wait_timeout_while(geweckt, dauer, |g| !*g).unwrap_or_else(|e| e.into_inner());
    *geweckt = false;
}

/// Eine Runde: Gibt es etwas zu melden, geht es hinaus. Auch bei
/// ausgeschalteter KI, das Geld ist ja ausgegeben. Scheitert es, kommt die
/// nächste Runde. Der Server zählt bis dahin den Höchstpreis.
fn melde_nach(ort: &Kiplatz, auf_jeden_fall: bool) -> Option<Stand> {
    let (buch, zaehler) = (ort.kostenbuch(), ort.zaehler()?);
    if buch.steht_etwas_aus().ok()? || auf_jeden_fall && buch.gibt_es() { buch.gleiche_ab(zaehler.as_ref(), &AtomicBool::new(false)).ok() } else { None }
}

/// Ein eigener Faden, damit keine lange Übertragung das Melden aufhält.
pub(crate) fn starte_nachmelden(app: AppHandle) {
    if testversion::AN {
        return;
    }
    let faden = move || {
        let mut ruhig = 0;
        warte(Duration::from_secs(5));
        loop {
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(Ordering::Relaxed) {
                return;
            }
            // Ein Absturz hier darf das Melden nicht für immer beenden.
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                ohne_inhalt(|| {
                    if let Ok(ort) = kiplatz::zugang(&zustand, Fassung::App) {
                        ruhig = if melde_nach(&ort, ruhig >= RUHIGE_RUNDEN).is_some() { 0 } else { ruhig + 1 };
                    }
                });
            }));
            warte(PAUSE);
        }
    };
    let _ = std::thread::Builder::new().name("ki-nachmelden".into()).spawn(faden);
}

// ---------- Anzeige ----------

/// Was alle PCs zusammen ausgegeben haben.
#[derive(Debug, Serialize)]
pub(crate) struct Zaehlerstand {
    /// Fehlt, wenn der Server nicht geantwortet hat.
    stand: Option<Stand>,
    /// Vom Verbrauchten, ohne das Reservierte.
    hier: Betrag,
    anderswo: Betrag,
    /// Die höchste erreichte Hinweisstufe des gemeinsamen Limits.
    hinweis: Option<Betrag>,
    /// Warum gerade kein Auftrag startet.
    problem: Option<String>,
}

fn zaehlerstand(ort: &Kiplatz) -> Result<Zaehlerstand, Fehler> {
    let zaehler = ort.zaehler().ok_or_else(|| abgewiesen("Hier gibt es keinen gemeinsamen Zähler."))?;
    let buch = ort.kostenbuch();
    let stand = match buch.gleiche_ab(zaehler.as_ref(), &AtomicBool::new(false)) {
        Ok(stand) => stand,
        Err(f) => return Ok(Zaehlerstand { stand: None, hier: 0, anderswo: 0, hinweis: None, problem: Some(Kifehler::from(f).to_string()) }),
    };
    let hier = buch.davon_hier(&stand).map_err(Kifehler::from)?.min(stand.verbraucht);
    let problem = (!uhr_stimmt(&stand, buch.jetzt())).then(|| Zaehlerfehler::Uhr.to_string());
    Ok(Zaehlerstand { hier, anderswo: stand.verbraucht - hier, hinweis: hinweis(stand.limit, stand.verbraucht), problem, stand: Some(stand) })
}

fn setze_limit(ort: &Kiplatz, limit: Betrag) -> Result<Zaehlerstand, Fehler> {
    let zaehler = ort.zaehler().ok_or_else(|| abgewiesen("Hier gibt es keinen gemeinsamen Zähler."))?;
    if limit > HOECHSTES_MONATSLIMIT_DER_APP {
        return Err(abgewiesen(format!("Mehr als {} im Monat geht nicht.", in_dollar(HOECHSTES_MONATSLIMIT_DER_APP))));
    }
    zaehler.setze_limit(limit, &AtomicBool::new(false)).map_err(Kifehler::from)?;
    zaehlerstand(ort)
}

/// Fragt den Server und meldet dabei nach, was noch aussteht. Dauert, wenn er
/// langsam ist, und hält dann nichts auf.
#[tauri::command]
pub(crate) async fn ki_zaehler(app: AppHandle) -> Result<Zaehlerstand, Fehler> {
    im_hintergrund(app, zaehlerstand).await
}

/// Das Monatslimit für alle PCs zusammen.
#[tauri::command]
pub(crate) async fn ki_gemeinsames_limit(app: AppHandle, limit: Betrag) -> Result<Zaehlerstand, Fehler> {
    im_hintergrund(app, move |ort| setze_limit(ort, limit)).await
}

#[cfg(test)]
#[path = "kizaehler_tests.rs"]
pub(crate) mod tests;
