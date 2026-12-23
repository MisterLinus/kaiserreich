//! Der HTTP-Teil des Dienstes. Er hört nur auf der eigenen Maschine;
//! Caddy davor nimmt die verschlüsselten Verbindungen von außen an und
//! reicht sie als schlichtes HTTP/1.1 weiter. Darum genügt hier ein kleiner
//! eigener Teil: eine Anfrage je Verbindung, Körper mit `Content-Length`
//! oder in Stücken (`chunked`), Antworten ebenso.

use crate::konten::{Bremse, Kontenbuch, Vorgaenge};
use crate::{Einstellungen, VERSION, archiv};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};

/// Was der Dienst über sich festhält, außerhalb der gesicherten Daten.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct Zustand {
    /// Wann die letzte Rück-Sicherung vollständig abgeholt wurde (Unix-Sekunden).
    #[serde(default)]
    pub letzte_rueck_sicherung: Option<u64>,
}

impl Zustand {
    fn lies(e: &Einstellungen) -> Self {
        std::fs::read_to_string(&e.zustand)
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }
    fn speichere(&self, e: &Einstellungen) -> std::io::Result<()> {
        if let Some(o) = e.zustand.parent() {
            std::fs::create_dir_all(o)?;
        }
        let tmp = e.zustand.with_extension("neu");
        std::fs::write(&tmp, toml::to_string(self).map_err(std::io::Error::other)?)?;
        std::fs::rename(tmp, &e.zustand)
    }
}

/// Die Antwort auf `GET /admin/uebersicht`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Uebersicht {
    pub version: String,
    /// Seit wann der Dienst läuft (Unix-Sekunden).
    pub gestartet: u64,
    /// Was die Daten des Dienstes belegen, in Byte.
    pub belegt: u64,
    /// Größe und freier Platz des Speichers, auf dem sie liegen.
    pub speicher_gesamt: Option<u64>,
    pub speicher_frei: Option<u64>,
    pub dateien: usize,
    pub letzte_rueck_sicherung: Option<u64>,
    /// Ob dieser Dienst vorhandene Daten beim Zurückspielen beiseitelegen
    /// kann (`PUT /admin/sicherung/ersetzen`, ab 0.4.9).
    #[serde(default)]
    pub kann_ersetzen: bool,
}

pub(crate) struct Lage {
    pub(crate) einstellungen: Einstellungen,
    gestartet: u64,
    /// Fehlversuche mit falschem Admin-Schlüssel hintereinander.
    fehlversuche: AtomicU32,
    pub(crate) buch: std::sync::Mutex<Kontenbuch>,
    /// Wahr, wenn `konten.json` beim Start nicht lesbar war. Dann bleibt
    /// sie unangetastet, und Kontenanfragen scheitern.
    pub(crate) buch_kaputt: std::sync::atomic::AtomicBool,
    pub(crate) vorgaenge: std::sync::Mutex<Vorgaenge>,
    pub(crate) bremse: std::sync::Mutex<Bremse>,
    /// Wer welche Teile des gemeinsamen Archivs laden darf (Schritt 12c).
    pub(crate) archiv: std::sync::Mutex<crate::spielerarchiv::Zugriff>,
    /// Hält Fächer und Feed der persönlichen Cloud beim Schreiben zusammen (Schritt 12e).
    pub(crate) cloud: std::sync::Mutex<()>,
    /// Schritt 12f: immer nur ein Schreiben am Bund der Geräte zugleich.
    pub(crate) geraete: std::sync::Mutex<()>,
    /// Schritt 12g: das Feedback der Spieler, bis die Spielleitung es abholt.
    pub(crate) feedback: std::sync::Mutex<()>,
    pub(crate) zaehler: std::sync::Mutex<()>,
    /// Ergebnisse von Kaiserle (0.4.6).
    pub(crate) raetsel: std::sync::Mutex<()>,
    /// Wer mit den Daten arbeitet, hält sie zum Lesen; wer sie austauscht,
    /// allein.
    betrieb: Arc<tokio::sync::RwLock<()>>,
    /// Wahr, solange eine Rück-Sicherung zurückgespielt wird.
    spielt_zurueck: AtomicBool,
    /// Wahr, sobald eine Rück-Sicherung geprüft bereitliegt: Wer dann noch
    /// etwas empfängt, bricht ab, damit das Einsetzen nicht warten muss.
    schluss: watch::Sender<bool>,
}

pub(crate) fn jetzt() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Startet den Dienst auf einem schon gebundenen Anschluss und läuft, bis
/// `ende` sich erfüllt.
pub async fn laufe(
    listener: TcpListener,
    einstellungen: Einstellungen,
    ende: impl std::future::Future<Output = ()>,
) {
    if let Err(f) = archiv::beim_start(&einstellungen.daten) {
        eprintln!("Ein unterbrochenes Zurückspielen ließ sich nicht abschließen: {f}");
    }
    let (buch, kaputt) = match Kontenbuch::lies(&einstellungen.daten) {
        Ok(b) => (b, false),
        Err(f) => {
            eprintln!("konten.json ist nicht lesbar, Konten ruhen: {f}");
            (Kontenbuch::default(), true)
        }
    };
    let archiv = crate::spielerarchiv::Zugriff::lies(&einstellungen.daten);
    let lage = Arc::new(Lage {
        einstellungen,
        gestartet: jetzt(),
        fehlversuche: AtomicU32::new(0),
        buch: std::sync::Mutex::new(buch),
        buch_kaputt: std::sync::atomic::AtomicBool::new(kaputt),
        vorgaenge: std::sync::Mutex::new(Vorgaenge::default()),
        bremse: std::sync::Mutex::new(Bremse::default()),
        archiv: std::sync::Mutex::new(archiv),
        cloud: std::sync::Mutex::new(()),
        geraete: std::sync::Mutex::new(()),
        feedback: std::sync::Mutex::new(()),
        zaehler: std::sync::Mutex::new(()),
        raetsel: std::sync::Mutex::new(()),
        betrieb: Arc::new(tokio::sync::RwLock::new(())),
        spielt_zurueck: AtomicBool::new(false),
        schluss: watch::Sender::new(false),
    });
    let fuers_aufraeumen = Arc::downgrade(&lage);
    tokio::spawn(async move {
        // Endet mit dem Dienst: Dann gibt es die Lage nicht mehr.
        while let Some(lage) = fuers_aufraeumen.upgrade() {
            let schein = lage.betrieb.clone().read_owned().await;
            let _ = tokio::task::spawn_blocking(move || {
                let _schein = schein;
                crate::aufraeumen::durchgang(&lage, jetzt());
                archiv::raeume_beiseitegelegtes(&lage.einstellungen.daten, jetzt());
            })
            .await;
            tokio::time::sleep(crate::aufraeumen::ABSTAND).await;
        }
    });
    let annehmen = async {
        loop {
            let Ok((strom, _)) = listener.accept().await else {
                continue;
            };
            let lage = lage.clone();
            tokio::spawn(async move {
                let _ = verbindung(&lage, strom).await;
            });
        }
    };
    erstes(annehmen, ende).await;
}

/// Wartet, bis eines von beiden fertig ist (ohne die Makros von tokio).
async fn erstes(
    a: impl std::future::Future<Output = ()>,
    b: impl std::future::Future<Output = ()>,
) {
    let mut a = std::pin::pin!(a);
    let mut b = std::pin::pin!(b);
    std::future::poll_fn(|cx| {
        if a.as_mut().poll(cx).is_ready() || b.as_mut().poll(cx).is_ready() {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await
}

const KOPF_HOECHSTENS: usize = 16 * 1024;

pub(crate) struct Anfrage {
    pub(crate) methode: String,
    pub(crate) pfad: String,
    pub(crate) kopf: HashMap<String, String>,
    /// Siehe [`Lage::schluss`].
    schluss: watch::Receiver<bool>,
}

impl Anfrage {
    fn schluessel(&self) -> &str {
        self.kopf
            .get("authorization")
            .and_then(|w| w.strip_prefix("Bearer "))
            .unwrap_or("")
    }

    /// Trägt ein Stand die Kennung eines Zurückspielens, muss die App damit
    /// umgehen können. Eine vor 0.4.9 löschte sonst, was diesem Stand fehlt.
    pub(crate) fn pruefe_stamm(&self, stamm: Option<&str>) -> Result<(), Antwort> {
        if stamm.is_none() || self.kopf.contains_key("x-kaiserreich-stamm") {
            return Ok(());
        }
        Err(Antwort::json(
            426,
            &serde_json::json!({
                "fehler": "Der Server steht auf einem zurückgespielten Stand. Bitte erst die App aktualisieren.",
                "art": "veraltet",
                "mindestversion": "0.4.9",
            }),
        ))
    }

    fn hat_koerper(&self) -> bool {
        self.kopf.contains_key("content-length") || self.kopf.contains_key("transfer-encoding")
    }
}

async fn lies_kopf(
    leser: &mut BufReader<impl AsyncRead + Unpin>,
    schluss: watch::Receiver<bool>,
) -> std::io::Result<Option<Anfrage>> {
    let mut zeilen = Vec::new();
    let mut gesamt = 0;
    loop {
        let mut z = String::new();
        let n = leser.read_line(&mut z).await?;
        if n == 0 {
            return Ok(None);
        }
        gesamt += n;
        if gesamt > KOPF_HOECHSTENS {
            return Err(std::io::Error::other("Kopf zu groß"));
        }
        let z = z.trim_end_matches(['\r', '\n']).to_string();
        if z.is_empty() {
            break;
        }
        zeilen.push(z);
    }
    let mut it = zeilen.into_iter();
    let erste = it.next().unwrap_or_default();
    let mut teile = erste.split(' ');
    let methode = teile.next().unwrap_or("").to_string();
    let ziel = teile.next().unwrap_or("").to_string();
    let pfad = ziel.split('?').next().unwrap_or("").to_string();
    let kopf = it
        .filter_map(|z| {
            z.split_once(':')
                .map(|(k, w)| (k.trim().to_ascii_lowercase(), w.trim().to_string()))
        })
        .collect();
    Ok(Some(Anfrage {
        methode,
        pfad,
        kopf,
        schluss,
    }))
}

async fn verbindung(lage: &Lage, strom: TcpStream) -> std::io::Result<()> {
    let (lesen, mut schreiben) = strom.into_split();
    let mut leser = BufReader::new(lesen);
    let Ok(Ok(Some(anfrage))) =
        tokio::time::timeout(Duration::from_secs(20), lies_kopf(&mut leser, lage.schluss.subscribe())).await
    else {
        return Ok(());
    };
    let antwort = beantworte(lage, &anfrage, &mut leser).await;
    antwort.sende(&mut schreiben).await?;
    schreiben.shutdown().await
}

pub(crate) enum Antwort {
    /// Eine Seite für den Browser, mit eigenen Regeln für Stil und Skript.
    Seite { inhalt: String, regeln: String },
    Voll {
        status: u16,
        art: &'static str,
        inhalt: Vec<u8>,
    },
    Strom {
        rx: mpsc::Receiver<std::io::Result<Vec<u8>>>,
    },
}

fn text_zu(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        410 => "Gone",
        413 => "Payload Too Large",
        426 => "Upgrade Required",
        429 => "Too Many Requests",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Internal Server Error",
    }
}

impl Antwort {
    pub(crate) fn json(status: u16, wert: &impl Serialize) -> Self {
        Antwort::Voll {
            status,
            art: "application/json",
            inhalt: serde_json::to_vec(wert).unwrap_or_default(),
        }
    }
    pub(crate) fn fehler(status: u16, text: &str) -> Self {
        Self::json(status, &serde_json::json!({ "fehler": text }))
    }

    async fn sende(self, w: &mut (impl tokio::io::AsyncWrite + Unpin)) -> std::io::Result<()> {
        match self {
            Antwort::Seite { inhalt, regeln } => {
                let kopf = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nContent-Security-Policy: {regeln}\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                    inhalt.len()
                );
                w.write_all(kopf.as_bytes()).await?;
                w.write_all(inhalt.as_bytes()).await?;
            }
            Antwort::Voll {
                status,
                art,
                inhalt,
            } => {
                let kopf = format!(
                    "HTTP/1.1 {status} {}\r\nContent-Type: {art}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                    text_zu(status),
                    inhalt.len()
                );
                w.write_all(kopf.as_bytes()).await?;
                w.write_all(&inhalt).await?;
            }
            Antwort::Strom { mut rx } => {
                w.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nTransfer-Encoding: chunked\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n").await?;
                while let Some(teil) = rx.recv().await {
                    // Bricht das Schreiben ab, fehlt das letzte Stück: Der
                    // Empfänger merkt, dass das Archiv unvollständig ist.
                    let teil = teil?;
                    if teil.is_empty() {
                        continue;
                    }
                    w.write_all(format!("{:x}\r\n", teil.len()).as_bytes())
                        .await?;
                    w.write_all(&teil).await?;
                    w.write_all(b"\r\n").await?;
                }
                w.write_all(b"0\r\n\r\n").await?;
            }
        }
        w.flush().await
    }
}

async fn beantworte(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    let (methode, pfad) = (anfrage.methode.as_str(), anfrage.pfad.as_str());
    if pfad == "/gesund" && methode == "GET" {
        return Antwort::json(
            200,
            &serde_json::json!({ "dienst": "kaiserreich", "version": VERSION }),
        );
    }
    if (pfad == "/einladung" || pfad == "/einladung/") && methode == "GET" {
        return Antwort::Seite {
            inhalt: crate::seite::einladung(),
            regeln: crate::seite::regeln(),
        };
    }
    if pfad.starts_with("/spieler/") {
        return match betritt(lage, anfrage, leser).await {
            Ok(_schein) => crate::wege::spieler(lage, anfrage, leser).await,
            Err(a) => a,
        };
    }
    if pfad.starts_with("/geraete/") {
        return match betritt(lage, anfrage, leser).await {
            Ok(_schein) => crate::geraete::offen(lage, anfrage, leser).await,
            Err(a) => a,
        };
    }
    if !pfad.starts_with("/admin/") {
        return Antwort::fehler(404, "Gibt es nicht.");
    }
    if !lage.einstellungen.ist_admin(anfrage.schluessel()) {
        // Jeder Fehlversuch hintereinander bremst stärker, bis zu 30 Sekunden.
        let n = lage.fehlversuche.fetch_add(1, Ordering::SeqCst) + 1;
        if n > 3 {
            tokio::time::sleep(Duration::from_secs(u64::from(n.min(33) - 3))).await;
        }
        return Antwort::fehler(401, "Nur für die Spielleitung.");
    }
    lage.fehlversuche.store(0, Ordering::SeqCst);
    let e = &lage.einstellungen;
    let schein = match (methode, pfad) {
        ("GET", "/admin/uebersicht") | ("PUT", "/admin/sicherung" | "/admin/sicherung/ersetzen") => None,
        _ => match betritt(lage, anfrage, leser).await {
            Ok(s) => Some(s),
            Err(a) => return a,
        },
    };
    match (methode, pfad) {
        ("GET", "/admin/uebersicht") => {
            let daten = e.daten.clone();
            let liste =
                tokio::task::spawn_blocking(move || archiv::dateien(&daten).unwrap_or_default())
                    .await
                    .unwrap_or_default();
            let (gesamt, frei) = speicher(&e.daten);
            Antwort::json(
                200,
                &Uebersicht {
                    version: VERSION.into(),
                    gestartet: lage.gestartet,
                    belegt: liste.iter().map(|d| d.2).sum(),
                    speicher_gesamt: gesamt,
                    speicher_frei: frei,
                    dateien: liste.len(),
                    letzte_rueck_sicherung: Zustand::lies(e).letzte_rueck_sicherung,
                    kann_ersetzen: true,
                },
            )
        }
        ("GET", "/admin/sicherung") => sicherung(e.clone(), false, schein),
        // Ohne die Teile des Archivs: Die holt die App einzeln und nur neue.
        ("GET", "/admin/sicherung/klein") => sicherung(e.clone(), true, schein),
        ("PUT", "/admin/sicherung") => zurueckspielen(lage, anfrage, leser, false).await,
        // Eigener Weg: Ein Dienst, der ihn nicht kennt, antwortet mit 404 und
        // ändert nichts.
        ("PUT", "/admin/sicherung/ersetzen") => zurueckspielen(lage, anfrage, leser, true).await,
        (_, p) if p.starts_with("/admin/cloud/") => crate::cloud::admin(lage, anfrage, leser).await,
        (_, p) if p == "/admin/zaehler" || p.starts_with("/admin/zaehler/") => {
            crate::zaehler::admin(lage, anfrage, leser).await
        }
        (_, p) if p == "/admin/raetsel" || p.starts_with("/admin/raetsel/") => {
            crate::raetsel::admin(lage, anfrage, leser).await
        }
        (_, p) if p == "/admin/feedback" || p.starts_with("/admin/feedback/") => {
            crate::feedback::admin(lage, anfrage, leser).await
        }
        (_, p) if p.starts_with("/admin/geraete/") => {
            crate::geraete::admin(lage, anfrage, leser).await
        }
        (_, p) if p.starts_with("/admin/archiv/") => {
            crate::spielerarchiv::admin(lage, anfrage, leser).await
        }
        (_, p) if p.starts_with("/admin/konten") || p.starts_with("/admin/mail") => {
            crate::wege::admin(lage, anfrage, leser).await
        }
        _ => Antwort::fehler(404, "Gibt es nicht."),
    }
}

/// Streamt das Archiv, ohne Zwischendatei. Erst wenn es ganz geschrieben
/// ist, gilt die Rück-Sicherung als abgeholt.
/// Bis dahin tauscht niemand die Daten aus (`schein`).
fn sicherung(e: Einstellungen, ohne_teile: bool, schein: Option<Schein>) -> Antwort {
    let (tx, rx) = mpsc::channel::<std::io::Result<Vec<u8>>>(8);
    tokio::task::spawn_blocking(move || {
        let _schein = schein;
        let mut schreiber = std::io::BufWriter::with_capacity(256 * 1024, Kanal(tx.clone()));
        let teile = format!(
            "{}/{}/",
            crate::spielerarchiv::ORDNER,
            crate::spielerarchiv::TEILE
        );
        let ergebnis = archiv::schreibe_ohne(&e.daten, &mut schreiber, &|rel| {
            ohne_teile && rel.starts_with(&teile)
        })
        .and_then(|_| schreiber.flush());
        drop(schreiber);
        match ergebnis {
            Ok(_) => {
                let mut z = Zustand::lies(&e);
                z.letzte_rueck_sicherung = Some(jetzt());
                let _ = z.speichere(&e);
            }
            Err(f) => {
                let _ = tx.blocking_send(Err(f));
            }
        }
    });
    Antwort::Strom { rx }
}

/// Kommt so lange nichts mehr an, gilt die Verbindung als abgerissen.
const STILLE_HOECHSTENS: Duration = Duration::from_secs(120);

async fn nicht_ewig<T>(warten: impl std::future::Future<Output = std::io::Result<T>>) -> std::io::Result<T> {
    tokio::time::timeout(STILLE_HOECHSTENS, warten)
        .await
        .unwrap_or_else(|_| Err(std::io::Error::other("Es kommt nichts mehr an.")))
}

/// Liest den Körper einer Anfrage in eine Datei, mit `Content-Length` oder
/// in Stücken. Endet mit [`std::io::ErrorKind::ConnectionAborted`], sobald
/// eine Rück-Sicherung eingesetzt wird.
pub(crate) async fn koerper_nach(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
    ziel: &mut impl Write,
) -> std::io::Result<()> {
    let mut schluss = anfrage.schluss.clone();
    let mut schluss = std::pin::pin!(schluss.wait_for(|s| *s));
    let mut lesen = std::pin::pin!(koerper_ganz(anfrage, leser, ziel));
    std::future::poll_fn(|cx| {
        if let std::task::Poll::Ready(e) = lesen.as_mut().poll(cx) {
            return std::task::Poll::Ready(e);
        }
        schluss.as_mut().poll(cx).map(|_| {
            Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionAborted,
                "Der Server spielt gerade eine Rück-Sicherung zurück.",
            ))
        })
    })
    .await
}

/// Wie [`koerper_nach`], liest aber in jedem Fall zu Ende.
async fn koerper_ganz(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
    ziel: &mut impl Write,
) -> std::io::Result<()> {
    const PUFFER: usize = 256 * 1024;
    let mut puffer = vec![0u8; PUFFER];
    if anfrage
        .kopf
        .get("transfer-encoding")
        .is_some_and(|w| w.eq_ignore_ascii_case("chunked"))
    {
        loop {
            let mut z = String::new();
            nicht_ewig(leser.read_line(&mut z)).await?;
            let groesse = usize::from_str_radix(z.trim().split(';').next().unwrap_or(""), 16)
                .map_err(|_| std::io::Error::other("Stückgröße unlesbar"))?;
            if groesse == 0 {
                let mut rest = String::new();
                nicht_ewig(leser.read_line(&mut rest)).await?;
                return Ok(());
            }
            let mut offen = groesse;
            while offen > 0 {
                let n = nicht_ewig(leser.read(&mut puffer[..offen.min(PUFFER)])).await?;
                if n == 0 {
                    return Err(std::io::Error::other("Verbindung mitten im Körper beendet"));
                }
                ziel.write_all(&puffer[..n])?;
                offen -= n;
            }
            let mut crlf = [0u8; 2];
            nicht_ewig(leser.read_exact(&mut crlf)).await?;
        }
    }
    let laenge: u64 = anfrage
        .kopf
        .get("content-length")
        .and_then(|w| w.parse().ok())
        .ok_or_else(|| std::io::Error::other("Länge fehlt"))?;
    let mut offen = laenge;
    while offen > 0 {
        let n = nicht_ewig(leser.read(&mut puffer[..(offen.min(PUFFER as u64)) as usize])).await?;
        if n == 0 {
            return Err(std::io::Error::other("Verbindung mitten im Körper beendet"));
        }
        ziel.write_all(&puffer[..n])?;
        offen -= n as u64;
    }
    Ok(())
}

/// Gilt, solange eine Rück-Sicherung zurückgespielt wird.
struct Zurueckspielen<'a>(&'a Lage);

impl Drop for Zurueckspielen<'_> {
    fn drop(&mut self) {
        self.0.schluss.send_replace(false);
        self.0.spielt_zurueck.store(false, Ordering::SeqCst);
    }
}

/// Nimmt höchstens so viel an, wie eine gewöhnliche Anfrage groß ist.
struct Hoechstens(usize);

impl Write for Hoechstens {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0 = self.0.checked_sub(b.len()).ok_or_else(|| std::io::Error::other("zu groß"))?;
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

type Schein = tokio::sync::OwnedRwLockReadGuard<()>;

/// Jede Anfrage, die mit den Daten arbeitet, holt sich vorher einen Schein.
/// Solange einer aussteht, werden die Daten nicht ausgetauscht. Läuft gerade
/// ein Zurückspielen, gibt es keinen: Was jetzt käme, ginge dabei verloren.
async fn betritt(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Result<Schein, Antwort> {
    if !lage.spielt_zurueck.load(Ordering::SeqCst) {
        return Ok(lage.betrieb.clone().read_owned().await);
    }
    if anfrage.hat_koerper() {
        // Sonst bricht die Verbindung ab, bevor die Antwort ankommt.
        let _ = koerper_ganz(anfrage, leser, &mut Hoechstens(1024 * 1024)).await;
    }
    Err(Antwort::fehler(503, "Der Server spielt gerade eine Rück-Sicherung zurück. Bitte versuche es gleich noch einmal."))
}

/// So lange wartet das Einsetzen auf Anfragen, die noch laufen.
const WARTEN_HOECHSTENS: Duration = Duration::from_secs(60);

/// Spielt eine Rück-Sicherung zurück. Ohne `ersetzen` nur auf einen leeren
/// Dienst; mit `ersetzen` kommen vorhandene Daten beiseite. Bis das Archiv
/// ganz angekommen und geprüft ist, ändert sich nichts.
async fn zurueckspielen(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
    ersetzen: bool,
) -> Antwort {
    let e = &lage.einstellungen;
    if !ersetzen && !archiv::ist_leer(&e.daten) {
        // Den Körper trotzdem lesen, sonst bricht die Verbindung ab, bevor
        // die Antwort ankommt.
        let _ = koerper_ganz(anfrage, leser, &mut std::io::sink()).await;
        return Antwort::fehler(
            409,
            "Der Dienst hat schon Daten. Zurückgespielt wird nur auf einen leeren Dienst.",
        );
    }
    if lage.spielt_zurueck.swap(true, Ordering::SeqCst) {
        let _ = koerper_ganz(anfrage, leser, &mut std::io::sink()).await;
        return Antwort::fehler(503, "Es wird schon eine Rück-Sicherung zurückgespielt.");
    }
    let _laeuft = Zurueckspielen(lage);
    // Erst ganz empfangen, dann prüfen und auspacken.
    let tmp = archiv::empfangsort(&e.daten);
    let ergebnis = async {
        if let Some(o) = tmp.parent() {
            std::fs::create_dir_all(o)?;
        }
        let mut datei = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        koerper_ganz(anfrage, leser, &mut datei).await?;
        datei.flush()
    }
    .await;
    if let Err(f) = ergebnis {
        let _ = std::fs::remove_file(&tmp);
        return Antwort::fehler(400, &f.to_string());
    }
    let (daten, tmp2) = (e.daten.clone(), tmp.clone());
    let vorbereitet = tokio::task::spawn_blocking(move || {
        let f = std::io::BufReader::new(std::fs::File::open(&tmp2)?);
        let (neu, n) = archiv::bereite_vor(f, &daten)?;
        // Mit unlesbaren Konten könnte sich danach niemand mehr anmelden.
        if let Err(f) = Kontenbuch::lies(&neu) {
            archiv::verwirf(&daten);
            return Err(std::io::Error::other(format!("Die Konten in der Rück-Sicherung sind unlesbar: {f}")));
        }
        Ok(n)
    })
    .await
    .unwrap_or_else(|f| Err(std::io::Error::other(f.to_string())));
    let _ = std::fs::remove_file(&tmp);
    let n = match vorbereitet {
        Ok(n) => n,
        Err(f) => return Antwort::fehler(400, &f.to_string()),
    };
    // Neue Anfragen kommen nicht mehr herein; die letzten laufen aus. Wer noch
    // sendet, bricht ab und versucht es später wieder.
    lage.schluss.send_replace(true);
    let Ok(_allein) = tokio::time::timeout(WARTEN_HOECHSTENS, lage.betrieb.write()).await else {
        archiv::verwirf(&e.daten);
        return Antwort::fehler(503, "Der Server ist noch mit anderen Anfragen beschäftigt. Es wurde nichts geändert.");
    };
    let neu = archiv::auspackort(&e.daten);
    let stamm = format!("{}-{}", jetzt(), crate::konten::zufall_hex::<8>());
    if let Err(f) = crate::cloud::nach_ruecksicherung(&e.daten, &neu, &stamm)
        .and_then(|()| crate::geraete::nach_ruecksicherung(&e.daten, &neu, &stamm))
    {
        archiv::verwirf(&e.daten);
        return Antwort::fehler(500, &format!("Es wurde nichts geändert: {f}"));
    }
    let beiseite = match archiv::setze_ein(&e.daten, ersetzen, jetzt()) {
        Ok(b) => b,
        Err(f) if f.kind() == std::io::ErrorKind::AlreadyExists => return Antwort::fehler(409, &f.to_string()),
        Err(f) => return Antwort::fehler(500, &f.to_string()),
    };
    // Ab sofort gilt das Zurückgespielte. Offene Vorgänge gehörten zu den
    // Konten von vorher.
    match Kontenbuch::lies(&e.daten) {
        Ok(b) => {
            *crate::wege::buch(lage) = b;
            lage.buch_kaputt.store(false, Ordering::SeqCst);
        }
        Err(_) => lage.buch_kaputt.store(true, Ordering::SeqCst),
    }
    *lage.vorgaenge.lock().unwrap_or_else(|x| x.into_inner()) = Vorgaenge::default();
    *lage.archiv.lock().unwrap_or_else(|x| x.into_inner()) = crate::spielerarchiv::Zugriff::lies(&e.daten);
    Antwort::json(200, &serde_json::json!({ "dateien": n, "beiseite": beiseite }))
}

/// Größe und freier Platz des Dateisystems.
#[cfg(unix)]
fn speicher(pfad: &std::path::Path) -> (Option<u64>, Option<u64>) {
    use std::os::unix::ffi::OsStrExt;
    let mut ort = pfad.to_path_buf();
    while !ort.exists() {
        if !ort.pop() {
            return (None, None);
        }
    }
    let Ok(c) = std::ffi::CString::new(ort.as_os_str().as_bytes()) else {
        return (None, None);
    };
    // SAFETY: c ist ein gültiger, nullterminierter Pfad; s gehört uns.
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return (None, None);
    }
    let block = s.f_frsize as u64;
    (
        Some(s.f_blocks as u64 * block),
        Some(s.f_bavail as u64 * block),
    )
}

#[cfg(not(unix))]
fn speicher(_: &std::path::Path) -> (Option<u64>, Option<u64>) {
    (None, None)
}

/// Schreibt in den Kanal zur Antwort; endet die Verbindung, bricht es ab.
struct Kanal(mpsc::Sender<std::io::Result<Vec<u8>>>);

impl Write for Kanal {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .blocking_send(Ok(buf.to_vec()))
            .map_err(|_| std::io::Error::other("Die Verbindung ist abgebrochen."))?;
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
