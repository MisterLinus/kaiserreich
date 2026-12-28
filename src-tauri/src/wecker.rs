//! Live (0.6.10): Der Dienst sagt Bescheid, sobald es etwas Neues gibt.
//!
//! Ein Faden hält dafür eine Frage beim Dienst offen (`…/warte/<Stand>`,
//! siehe `dienst/src/melder.rs`). Kommt die Antwort, laufen sofort die
//! gewöhnlichen Abgleiche. Sie entscheiden weiter allein, was geholt und
//! vereint wird. Kennt der Dienst den Weg nicht oder fehlt das Netz, bleibt
//! alles wie bisher: nachgesehen wird alle 30 Sekunden.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::fernkonten::Fern;
use crate::{Zustand, melde, sperre};

/// Der Dienst ist zu alt dafür. Dann genügt ein seltener Versuch.
const OHNE_LIVE: Duration = Duration::from_secs(600);
/// Nach einem Fehlschlag; verdoppelt sich bis zu einer Minute.
const NACH_FEHLER: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(crate) struct Wecker {
    verbunden: AtomicBool,
    /// Zählt jeden Bescheid und jede neue Anmeldung.
    ruf: Mutex<u64>,
    klingel: Condvar,
}

impl Wecker {
    /// Ob Änderungen gerade sofort ankommen.
    pub(crate) fn ist_live(&self) -> bool {
        self.verbunden.load(Ordering::SeqCst)
    }
    fn klingle(&self) {
        *sperre(&self.ruf) += 1;
        self.klingel.notify_all();
    }
    /// Schläft so lange, aber nur bis zum nächsten Bescheid.
    pub(crate) fn schlafe(&self, gesehen: &mut u64, dauer: Duration) {
        let ende = Instant::now() + dauer;
        let mut ruf = sperre(&self.ruf);
        while *ruf == *gesehen {
            let Some(rest) = ende.checked_duration_since(Instant::now()).filter(|r| !r.is_zero()) else { break };
            ruf = self.klingel.wait_timeout(ruf, rest).unwrap_or_else(|e| e.into_inner()).0;
        }
        *gesehen = *ruf;
    }
}

/// Wo gerade gefragt wird: Adresse, Weg und Anmeldung.
type Wo = (String, &'static str, String);

fn wo(zustand: &Zustand) -> Option<Wo> {
    let daten = zustand.datenordner().ok()?;
    if sperre(&zustand.spieler).is_some() {
        return Some((daten.spielerzugang()?.adresse, "/spieler/warte/", format!("Sitzung {}", crate::geraet::sitzung(zustand, &daten)?)));
    }
    sperre(&zustand.anmeldung).as_ref()?;
    let z = daten.dienstzugang().ok()??;
    Some((z.adresse.clone(), "/admin/warte/", format!("Bearer {}", z.schluessel)))
}

/// Eine Frage. `None`, wenn der Dienst den Weg nicht kennt.
pub(crate) fn frage(fern: &Fern, weg: &str, anmeldung: &str, stand: u64) -> Result<Option<u64>, Fehler> {
    match fern.rufe_roh("GET", &format!("{weg}{stand}"), anmeldung.into(), None)? {
        (200, text) => serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|w| w["stand"].as_u64())
            .map(Some)
            .ok_or_else(|| Fehler::Dienst { grund: "Die Antwort ist unlesbar.".into() }),
        (404 | 405, _) => Ok(None),
        (status, text) => Err(crate::fernkonten::absage(status, &text)),
    }
}

fn setze(app: &AppHandle, zustand: &Zustand, an: bool) {
    if zustand.wecker.verbunden.swap(an, Ordering::SeqCst) != an {
        melde(app, "live_verbunden", "app", an);
    }
}

/// Lässt alle Abgleiche gleich nachsehen.
fn wecke(zustand: &Zustand) {
    crate::bogenreisen::sofort(zustand);
    crate::geraetebefehle::sieh_nach(zustand);
    zustand.wecker.klingle();
}

pub(crate) fn starte(app: AppHandle) {
    std::thread::spawn(move || {
        let (mut stand, mut zuvor, mut pause): (u64, Option<Wo>, Duration) = (0, None, NACH_FEHLER);
        let mut fern: Option<Fern> = None;
        loop {
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(Ordering::Relaxed) {
                return;
            }
            let Some(jetzt) = wo(&zustand) else {
                (stand, zuvor, fern) = (0, None, None);
                setze(&app, &zustand, false);
                std::thread::sleep(Duration::from_secs(1));
                continue;
            };
            if zuvor.as_ref() != Some(&jetzt) {
                (stand, pause) = (0, NACH_FEHLER);
                fern = Some(Fern::neu_mit_geduld(&jetzt.0));
                zuvor = Some(jetzt.clone());
            }
            let ergebnis = frage(fern.as_ref().expect("eben gesetzt"), jetzt.1, &jetzt.2, stand);
            // Hat sich inzwischen jemand anderes angemeldet, gilt die Antwort nicht mehr.
            if wo(&zustand).as_ref() != Some(&jetzt) {
                continue;
            }
            let warten = match ergebnis {
                Ok(Some(neu)) => {
                    setze(&app, &zustand, true);
                    pause = NACH_FEHLER;
                    if neu != stand {
                        stand = neu;
                        wecke(&zustand);
                    }
                    Duration::from_millis(100)
                }
                Ok(None) => {
                    setze(&app, &zustand, false);
                    OHNE_LIVE
                }
                Err(_) => {
                    setze(&app, &zustand, false);
                    let p = pause;
                    pause = (pause * 2).min(Duration::from_secs(60));
                    p
                }
            };
            // In kleinen Schritten: Eine neue Anmeldung wartet nicht mit.
            let ende = Instant::now() + warten;
            while Instant::now() < ende && !zustand.endet.load(Ordering::Relaxed) && wo(&zustand).as_ref() == Some(&jetzt) {
                std::thread::sleep(Duration::from_millis(500).min(warten));
            }
        }
    });
}

/// Ob die App gerade live verbunden ist.
#[tauri::command]
pub(crate) fn live_verbunden(zustand: tauri::State<'_, Zustand>) -> bool {
    zustand.wecker.ist_live()
}
