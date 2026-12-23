//! Der Vermittlungsdienst im Admin-Bereich (Schritt 12a): Zugang
//! einrichten, Server-Übersicht abfragen und die Daten des Dienstes
//! täglich als Rück-Sicherung auf diesen PC holen.
//!
//! Nur die Spielleitung erreicht diese Befehle (siehe `rollen`). Der
//! Admin-Schlüssel liegt im Datenordner und ist mit ihm verschlüsselt; zum
//! Server geht er nur verschlüsselt (HTTPS) als Anmeldung mit.

use std::io::Read;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::{
    Dienstzugang, Ruecksicherung, STANDARD_ADRESSE, pruefe_adresse,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::{Zustand, melde, sicherungsbasis, sperre};

/// Was der Dienst über sich meldet (`/admin/uebersicht`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Uebersicht {
    version: String,
    gestartet: u64,
    belegt: u64,
    speicher_gesamt: Option<u64>,
    speicher_frei: Option<u64>,
    dateien: usize,
    letzte_rueck_sicherung: Option<u64>,
    /// Ob der Dienst vorhandene Daten beim Zurückspielen beiseitelegen kann.
    /// Einer vor 0.4.9 sagt dazu nichts.
    #[serde(default)]
    kann_ersetzen: bool,
}

/// Alles, was die Server-Übersicht zeigt.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Dienststand {
    eingerichtet: bool,
    adresse: String,
    /// Was auf den Server gehört, damit er den Schlüssel erkennt.
    fingerabdruck: Option<String>,
    /// Gesetzt, wenn der Dienst geantwortet hat.
    uebersicht: Option<Uebersicht>,
    /// Warum er nicht geantwortet hat.
    problem: Option<String>,
    ruecksicherungen: Vec<Ruecksicherung>,
    /// Warum die letzte Rück-Sicherung nicht geklappt hat.
    ruecksicherung_problem: Option<String>,
    /// Wo die Stände liegen.
    ordner: Option<String>,
    /// Ob Spieler auf die Version der Spielleitung nachziehen müssen (Schritt 12b).
    pflicht: bool,
}

fn agent(lang: bool) -> ureq::Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        // Nur in Prüfungen: ein Dienst auf diesem PC, ohne HTTPS.
        .https_only(!cfg!(test))
        .http_status_as_error(true)
        .user_agent(format!("Kaiserreich/{}", kaiserreich_kern::APP_VERSION))
        .max_redirects(0)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(if lang { 15 * 60 } else { 20 })))
        .timeout_recv_body(Some(Duration::from_secs(if lang {
            6 * 60 * 60
        } else {
            30
        })))
        .build()
        .new_agent()
}

fn netzfehler(fehler: ureq::Error) -> Fehler {
    let grund = match &fehler {
        ureq::Error::StatusCode(401) => "Der Server erkennt den Schlüssel dieser App nicht. Steht sein Fingerabdruck auf dem Server?".to_string(),
        ureq::Error::StatusCode(409) => "Auf dem Server liegen schon Daten. Es wurde nichts geändert.".to_string(),
        ureq::Error::StatusCode(503) => "Der Server ist gerade beschäftigt. Es wurde nichts geändert; bitte versuche es gleich noch einmal.".to_string(),
        ureq::Error::StatusCode(code) => format!("Der Server antwortet mit dem Fehler {code}."),
        ureq::Error::Timeout(_) => "Die Verbindung ist zu langsam oder abgerissen.".to_string(),
        andere => format!("Der Server ist nicht erreichbar ({andere})."),
    };
    Fehler::Dienst { grund }
}

fn hole_uebersicht(zugang: &Dienstzugang) -> Result<Uebersicht, Fehler> {
    let mut antwort = agent(false)
        .get(format!("{}/admin/uebersicht", zugang.adresse))
        .header("Authorization", format!("Bearer {}", zugang.schluessel))
        .call()
        .map_err(netzfehler)?;
    let text = antwort
        .body_mut()
        .with_config()
        .limit(64 * 1024)
        .read_to_string()
        .map_err(netzfehler)?;
    serde_json::from_str(&text).map_err(|e| Fehler::Dienst {
        grund: format!("Die Antwort ist unlesbar ({e})."),
    })
}

/// Hier steht, warum die letzte Rück-Sicherung nicht geklappt hat.
fn problemdatei(daten: &Datenordner) -> std::path::PathBuf {
    daten.wurzel.join(".app").join("ruecksicherung-problem.txt")
}

/// Der Datenordner, wenn die Spielleitung angemeldet ist.
pub(crate) fn als_spielleitung(zustand: &Zustand) -> Result<Datenordner, Fehler> {
    if !sperre(&zustand.betrachter).ist_spielleiter() || sperre(&zustand.spieler).is_some() {
        return Err(Fehler::NurSpielleitung);
    }
    zustand.datenordner()
}

fn basis(zustand: &Zustand, daten: &Datenordner) -> Result<std::path::PathBuf, Fehler> {
    let einstellung = daten
        .lies_einstellungen()
        .map(|e| e.sicherung)
        .unwrap_or_default();
    sicherungsbasis(zustand, &einstellung)
}

fn stand(zustand: &Zustand, mit_server: bool) -> Result<Dienststand, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let zugang = daten.dienstzugang()?;
    let basis = basis(zustand, &daten).ok();
    let (uebersicht, problem) = match (&zugang, mit_server) {
        (Some(z), true) => match hole_uebersicht(z) {
            Ok(u) => (Some(u), None),
            Err(f) => (None, Some(f.to_string())),
        },
        _ => (None, None),
    };
    Ok(Dienststand {
        eingerichtet: zugang.is_some(),
        adresse: zugang
            .as_ref()
            .map(|z| z.adresse.clone())
            .unwrap_or_else(|| STANDARD_ADRESSE.into()),
        fingerabdruck: zugang.as_ref().map(Dienstzugang::fingerabdruck),
        pflicht: zugang.as_ref().is_none_or(|z| !z.pflicht_aus),
        uebersicht,
        problem,
        ruecksicherungen: basis
            .as_ref()
            .map(|b| daten.ruecksicherungen(b))
            .unwrap_or_default(),
        ruecksicherung_problem: std::fs::read_to_string(problemdatei(&daten))
            .ok()
            .filter(|t| !t.trim().is_empty()),
        ordner: basis
            .and_then(|b| daten.ruecksicherungsfach(&b).ok())
            .map(|p| p.to_string_lossy().into_owned()),
    })
}

fn jetzt() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Holt einen Stand vom Dienst und legt ihn ab. Nur eine zur Zeit.
fn sichere_zurueck(zustand: &Zustand) -> Result<Ruecksicherung, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let zugang = daten.dienstzugang()?.ok_or(Fehler::DienstFehlt)?;
    let basis = basis(zustand, &daten)?;
    let _sperre = sperre(&zustand.ruecksicherungssperre);
    let ergebnis = (|| -> Result<Ruecksicherung, Fehler> {
        // Ab 12c: Die Teile des gemeinsamen Archivs kommen einzeln und nur
        // neue; der Rest des Dienstes als kleines Archiv.
        let fern = crate::fernkonten::Fern::neu(&zugang.adresse);
        let teile = crate::archivbefehle::sichere_teile(&fern, &daten, &zugang, &basis)?;
        let mut antwort = agent(true)
            .get(format!("{}/admin/sicherung/klein", zugang.adresse))
            .header("Authorization", format!("Bearer {}", zugang.schluessel))
            .call()
            .map_err(netzfehler)?;
        let mut quelle = antwort.body_mut().with_config().limit(u64::MAX).reader();
        let r = daten.speichere_ruecksicherung(&basis, &mut quelle, jetzt())?;
        daten.merke_sicherungsteile(&basis, &r.datei, &teile)?;
        Ok(r)
    })();
    let datei = problemdatei(&daten);
    match &ergebnis {
        Ok(_) => {
            let _ = std::fs::remove_file(&datei);
        }
        Err(f) => {
            let _ = std::fs::create_dir_all(datei.parent().unwrap_or(&daten.wurzel));
            let _ = std::fs::write(&datei, f.to_string());
        }
    }
    ergebnis
}

/// Läuft im Hintergrund, solange die App offen ist: Ist die Spielleitung
/// angemeldet und der letzte Stand mindestens einen Tag alt, holt sie einen
/// neuen. Damit gilt auch „beim Start, wenn älter als ein Tag“. Nach einem
/// Fehlschlag wartet sie eine Stunde bis zum nächsten Versuch.
pub(crate) fn starte_taegliche_ruecksicherung(app: AppHandle) {
    std::thread::spawn(move || {
        let mut fehlschlag: Option<Instant> = None;
        let mut schlagworte_versucht = false;
        loop {
            std::thread::sleep(Duration::from_secs(60));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(Ordering::Relaxed) {
                return;
            }
            if !schlagworte_versucht && als_spielleitung(&zustand).is_ok() {
                // `false`: Der Geräteabgleich war noch nicht durch, später wieder.
                // Nach einem Fehler genügt ein Versuch je Start der App.
                schlagworte_versucht = crate::wikibefehle::erneuere_schlagworte_einmal(&zustand).unwrap_or_else(|f| {
                    crate::berichtbefehle::halte_fest(&zustand, kaiserreich_kern::fehlerbericht::Quelle::Kern, "Die Schlagworte ließen sich nicht neu erzeugen.", &f.to_string());
                    true
                });
            }
            // Konten zum Server (Schritt 12b), unabhängig von der Rück-Sicherung.
            crate::fernbefehle::gleiche_ab_falls_noetig(&app);
            if fehlschlag.is_some_and(|z| z.elapsed() < Duration::from_secs(60 * 60)) {
                continue;
            }
            let Ok(daten) = als_spielleitung(&zustand) else {
                continue;
            };
            let Ok(Some(_)) = daten.dienstzugang() else {
                continue;
            };
            let Ok(b) = basis(&zustand, &daten) else {
                continue;
            };
            if !daten.ruecksicherung_faellig(&b, jetzt()) {
                continue;
            }
            fehlschlag = sichere_zurueck(&zustand).err().map(|_| Instant::now());
            if let Ok(s) = stand(&zustand, false) {
                melde(&app, "dienst", "app", s);
            }
        }
    });
}

/// Die Server-Übersicht; fragt den Dienst, wenn ein Zugang eingerichtet ist.
#[tauri::command]
pub(crate) async fn dienst_stand(app: AppHandle) -> Result<Dienststand, Fehler> {
    tauri::async_runtime::spawn_blocking(move || stand(&app.state::<Zustand>(), true))
        .await
        .map_err(|e| Fehler::Dienst {
            grund: e.to_string(),
        })?
}

/// Legt einen neuen Zugang mit frischem Schlüssel an. Ein alter wird nur
/// ersetzt, wenn `ersetzen` gesetzt ist; danach erkennt der Server die App
/// erst, wenn der neue Fingerabdruck dort steht.
#[tauri::command]
pub(crate) fn dienst_einrichten(
    zustand: State<'_, Zustand>,
    adresse: String,
    ersetzen: bool,
) -> Result<Dienststand, Fehler> {
    let daten = als_spielleitung(&zustand)?;
    match daten.dienstzugang()? {
        Some(mut z) if !ersetzen => {
            z.adresse = pruefe_adresse(&adresse)?;
            daten.speichere_dienstzugang(&z)?;
        }
        _ => daten.speichere_dienstzugang(&Dienstzugang::neu(&adresse)?)?,
    }
    stand(&zustand, false)
}

#[tauri::command]
pub(crate) fn dienst_entfernen(zustand: State<'_, Zustand>) -> Result<Dienststand, Fehler> {
    als_spielleitung(&zustand)?.entferne_dienstzugang()?;
    stand(&zustand, false)
}

/// „Jetzt sichern“ in der Server-Übersicht.
#[tauri::command]
pub(crate) async fn dienst_ruecksichern(app: AppHandle) -> Result<Dienststand, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        sichere_zurueck(&zustand)?;
        stand(&zustand, true)
    })
    .await
    .map_err(|e| Fehler::Dienst {
        grund: e.to_string(),
    })?
}

/// Schickt einen Stand an den Dienst. Liegen dort schon Daten, geht das nur
/// mit `ersetzen` und nur bei einem Dienst, der sie beiseitelegen kann. Sonst
/// endet es, bevor etwas gesendet ist.
fn sende_zurueck(daten: &Datenordner, zugang: &Dienstzugang, basis: &std::path::Path, datei: &str, ersetzen: bool) -> Result<(), Fehler> {
    let u = hole_uebersicht(zugang)?;
    if u.dateien > 0 {
        let grund = if !u.kann_ersetzen {
            format!(
                "Auf dem Server liegen schon Daten, und seine Version ({}) kann sie noch nicht beiseitelegen. Bitte erst den Dienst aktualisieren. Es wurde nichts geändert.",
                u.version
            )
        } else if !ersetzen {
            "Auf dem Server liegen schon Daten. Sie kommen nur nach deiner Bestätigung beiseite. Es wurde nichts geändert.".into()
        } else {
            String::new()
        };
        if !grund.is_empty() {
            return Err(Fehler::Dienst { grund });
        }
    }
    let weg = if ersetzen && u.kann_ersetzen { "/admin/sicherung/ersetzen" } else { "/admin/sicherung" };
    let (mut leser, mut schreiber) = std::io::pipe().map_err(|e| Fehler::Dienst {
        grund: e.to_string(),
    })?;
    let (d, b, f) = (daten.clone(), basis.to_path_buf(), datei.to_string());
    let entschluesseln =
        std::thread::spawn(move || d.schreibe_ruecksicherung_nach(&b, &f, &mut schreiber));
    let gesendet = agent(true)
        .put(format!("{}{weg}", zugang.adresse))
        .header("Authorization", format!("Bearer {}", zugang.schluessel))
        .send(ureq::SendBody::from_reader(&mut leser as &mut dyn Read));
    drop(leser);
    let gelesen = entschluesseln.join().map_err(|_| Fehler::Dienst {
        grund: "Das Entschlüsseln ist abgebrochen.".into(),
    })?;
    // Lehnt der Server ab, bricht auch das Lesen hier ab: Dann zählt sein Grund.
    match gesendet {
        Err(f @ ureq::Error::StatusCode(401 | 404 | 409 | 503)) => Err(netzfehler(f)),
        g => {
            gelesen?;
            g.map(|_| ()).map_err(netzfehler)
        }
    }
}

/// Spielt einen Stand auf den Dienst zurück, etwa nach einem Neuaufsetzen des
/// Servers. `ersetzen`: Die Spielleitung hat bestätigt, dass vorhandene Daten
/// dort beiseitekommen.
#[tauri::command]
pub(crate) async fn dienst_zurueckspielen(
    app: AppHandle,
    datei: String,
    ersetzen: bool,
) -> Result<Dienststand, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let daten = als_spielleitung(&zustand)?;
        let zugang = daten.dienstzugang()?.ok_or(Fehler::DienstFehlt)?;
        let basis = basis(&zustand, &daten)?;
        {
            let _sperre = sperre(&zustand.ruecksicherungssperre);
            sende_zurueck(&daten, &zugang, &basis, &datei, ersetzen)?;
        }
        // Dort gelten wieder die Konten von damals: gleich neu abgleichen.
        zustand.abgleich_noetig.store(true, Ordering::SeqCst);
        stand(&zustand, true)
    })
    .await
    .map_err(|e| Fehler::Dienst {
        grund: e.to_string(),
    })?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archivbefehle::tests::{Welt, starte};
    use std::io::Write;

    fn mit_stand() -> (Welt, Dienstzugang, std::path::PathBuf, String) {
        let w = starte();
        std::fs::create_dir_all(w.dienstdaten.join("probe")).unwrap();
        std::fs::write(w.dienstdaten.join("probe/x"), "damals").unwrap();
        let zugang = Dienstzugang { adresse: w.adresse.clone(), ..w.zugang.clone() };
        let basis = w._tmp.path().join("Sicherungen");
        let mut antwort = agent(true)
            .get(format!("{}/admin/sicherung/klein", zugang.adresse))
            .header("Authorization", format!("Bearer {}", zugang.schluessel))
            .call()
            .unwrap();
        let r = w.spielleitung.speichere_ruecksicherung(&basis, &mut antwort.body_mut().as_reader(), jetzt()).unwrap();
        (w, zugang, basis, r.datei)
    }

    #[test]
    fn zurueckspielen_auf_einen_leeren_und_nach_bestaetigung_auf_einen_gefuellten_dienst() {
        let (w, zugang, basis, datei) = mit_stand();
        let x = w.dienstdaten.join("probe/x");
        std::fs::write(&x, "heute").unwrap();
        let f = sende_zurueck(&w.spielleitung, &zugang, &basis, &datei, false).unwrap_err();
        assert!(f.to_string().contains("nichts geändert"), "{f}");
        assert_eq!(std::fs::read_to_string(&x).unwrap(), "heute");
        sende_zurueck(&w.spielleitung, &zugang, &basis, &datei, true).unwrap();
        assert_eq!(std::fs::read_to_string(&x).unwrap(), "damals");
        let beiseite = std::fs::read_dir(w.dienstdaten.parent().unwrap())
            .unwrap()
            .flatten()
            .find(|e| e.file_name().to_string_lossy().starts_with("daten.beiseite-"))
            .unwrap();
        assert_eq!(std::fs::read_to_string(beiseite.path().join("probe/x")).unwrap(), "heute");

        // Mit einem fremden Schlüssel geht beides nicht.
        let fremd = Dienstzugang { schluessel: "x".repeat(40), ..zugang.clone() };
        assert!(sende_zurueck(&w.spielleitung, &fremd, &basis, &datei, true).is_err());

        std::fs::remove_dir_all(&w.dienstdaten).unwrap();
        sende_zurueck(&w.spielleitung, &zugang, &basis, &datei, false).unwrap();
        assert_eq!(std::fs::read_to_string(&x).unwrap(), "damals");
    }

    /// Ein Dienst vor 0.4.9: Er nennt `kann_ersetzen` nicht. Die App sagt, was
    /// zu tun ist, und schickt nichts.
    #[test]
    fn ein_alter_dienst_mit_daten_bekommt_nichts_geschickt() {
        let (w, zugang, basis, datei) = mit_stand();
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let alt = Dienstzugang { adresse: format!("http://{}", l.local_addr().unwrap()), ..zugang };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let mut s = s.unwrap();
                let mut puffer = [0u8; 4096];
                let n = s.read(&mut puffer).unwrap();
                tx.send(String::from_utf8_lossy(&puffer[..n]).lines().next().unwrap_or("").to_string()).unwrap();
                let k = r#"{"version":"0.4.8","gestartet":1,"belegt":5,"speicher_gesamt":null,"speicher_frei":null,"dateien":1,"letzte_rueck_sicherung":null}"#;
                write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{k}", k.len()).unwrap();
            }
        });
        for ersetzen in [false, true] {
            let f = sende_zurueck(&w.spielleitung, &alt, &basis, &datei, ersetzen).unwrap_err().to_string();
            assert!(f.contains("0.4.8") && f.contains("aktualisieren"), "{f}");
        }
        let anfragen: Vec<String> = rx.try_iter().collect();
        assert_eq!(anfragen.len(), 2);
        assert!(anfragen.iter().all(|a| a.starts_with("GET /admin/uebersicht")), "{anfragen:?}");
    }
}
