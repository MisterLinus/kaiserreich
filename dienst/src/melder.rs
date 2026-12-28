//! Sagt den Apps Bescheid, sobald es für sie etwas Neues gibt (0.6.10).
//!
//! Eine App fragt `GET /spieler/warte/<Stand>` (oder `/admin/warte/<Stand>`)
//! und bekommt erst Antwort, wenn sich seitdem etwas getan hat, spätestens
//! nach [`HOECHSTENS`]. Die Antwort nennt nur den neuen Stand, keinen Inhalt
//! und keinen Grund: Was neu ist, holt die App danach auf dem gewöhnlichen
//! Weg. Ältere Apps fragen hier nie und merken nichts davon.

use crate::server::Antwort;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::Notify;

/// So lange bleibt eine Frage höchstens offen. Kürzer als die Geduld der
/// Router und Mobilfunknetze dazwischen.
pub const HOECHSTENS: Duration = Duration::from_secs(45);
/// So viele Fragen dürfen zugleich offen sein. Alle weiteren bekommen gleich
/// eine Absage, und ihre App sieht wie früher alle 30 Sekunden nach.
const OFFEN_HOECHSTENS: usize = 300;
/// Unter diesem Namen wartet die Spielleitung. Kein Konto heißt so.
pub const SPIELLEITUNG: &str = "*";

pub struct Melder {
    staende: Mutex<(u64, HashMap<String, u64>)>,
    klingel: Notify,
    offen: AtomicUsize,
}

impl Default for Melder {
    fn default() -> Self {
        // Beginnt bei der Uhrzeit: Nach einem Neustart passt kein alter Stand,
        // und jede App sieht einmal nach.
        let start = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as u64);
        Self { staende: Mutex::new((start, HashMap::new())), klingel: Notify::new(), offen: AtomicUsize::new(0) }
    }
}

struct Platz<'a>(&'a AtomicUsize);
impl Drop for Platz<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Melder {
    fn sperre(&self) -> std::sync::MutexGuard<'_, (u64, HashMap<String, u64>)> {
        self.staende.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Für diese Empfänger gibt es etwas Neues.
    pub fn melde<'a>(&self, wer: impl IntoIterator<Item = &'a str>) {
        {
            let mut s = self.sperre();
            for w in wer {
                s.0 += 1;
                let n = s.0;
                s.1.insert(w.to_string(), n);
            }
        }
        self.klingel.notify_waiters();
    }

    /// Der Stand eines Empfängers. Wer noch nie etwas bekam, hat den vom Start.
    pub fn stand(&self, wer: &str) -> u64 {
        let mut s = self.sperre();
        let jetzt = s.0;
        *s.1.entry(wer.to_string()).or_insert(jetzt)
    }

    /// Wartet, bis der Stand ein anderer ist als `ab`.
    pub async fn warte(&self, wer: &str, ab: u64, hoechstens: Duration) -> u64 {
        let ende = tokio::time::Instant::now() + hoechstens;
        loop {
            // Erst anmelden, dann nachsehen: So geht dazwischen nichts verloren.
            let mut klingeln = std::pin::pin!(self.klingel.notified());
            klingeln.as_mut().enable();
            let stand = self.stand(wer);
            if stand != ab || tokio::time::timeout_at(ende, klingeln).await.is_err() {
                return stand;
            }
        }
    }

    /// Die Antwort auf `…/warte/<Stand>`.
    pub(crate) async fn antworte(&self, wer: &str, methode: &str, ab: &str) -> Antwort {
        let (true, Ok(ab)) = (methode == "GET", ab.parse::<u64>()) else {
            return Antwort::fehler(404, "Gibt es nicht.");
        };
        let platz = Platz(&self.offen);
        if self.offen.fetch_add(1, Ordering::SeqCst) >= OFFEN_HOECHSTENS {
            return Antwort::fehler(429, "Gerade warten zu viele Apps.");
        }
        let stand = self.warte(wer, ab, HOECHSTENS).await;
        drop(platz);
        Antwort::json(200, &serde_json::json!({ "stand": stand }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn laufe(f: impl std::future::Future<Output = ()>) {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(f)
    }

    #[test]
    fn weckt_nur_die_betroffenen() {
        laufe(async {
            let m = Arc::new(Melder::default());
            let (a, b) = (m.stand("anna"), m.stand("bert"));
            let n = m.clone();
            let wartet = tokio::spawn(async move { n.warte("anna", a, Duration::from_secs(5)).await });
            tokio::time::sleep(Duration::from_millis(50)).await;
            m.melde(["bert"]);
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert!(!wartet.is_finished(), "Bert geht Anna nichts an");
            assert_ne!(m.warte("bert", b, Duration::from_secs(5)).await, b, "wer später fragt, erfährt es sofort");
            m.melde(["anna", SPIELLEITUNG]);
            assert_ne!(wartet.await.unwrap(), a);
        });
    }

    #[test]
    fn hoert_nach_der_frist_auf() {
        laufe(async {
            let m = Melder::default();
            let s = m.stand("anna");
            assert_eq!(m.warte("anna", s, Duration::from_millis(30)).await, s);
        });
    }
}
