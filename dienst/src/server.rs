//! Der HTTP-Teil des Dienstes. Er hört nur auf der eigenen Maschine;
//! Caddy davor nimmt die verschlüsselten Verbindungen von außen an und
//! reicht sie als schlichtes HTTP/1.1 weiter. Darum genügt hier ein kleiner
//! eigener Teil: eine Anfrage je Verbindung, Körper mit `Content-Length`
//! oder in Stücken (`chunked`), Antworten ebenso.

use crate::konten::{Bremse, Kontenbuch, Vorgaenge};
use crate::{Einstellungen, VERSION, archiv};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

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
    pub(crate) boegen: std::sync::Mutex<()>,
    /// Die Blogs der Kampagnen (0.6.10).
    pub(crate) blogs: std::sync::Mutex<()>,
    /// Sagt wartenden Apps Bescheid (0.6.10).
    pub(crate) melder: crate::melder::Melder,
    /// Schritt 12f: immer nur ein Schreiben am Bund der Geräte zugleich.
    pub(crate) geraete: std::sync::Mutex<()>,
    /// Schritt 12g: das Feedback der Spieler, bis die Spielleitung es abholt.
    pub(crate) feedback: std::sync::Mutex<()>,
    pub(crate) zaehler: std::sync::Mutex<()>,
    /// Ergebnisse von Kaiserle (0.4.6).
    pub(crate) raetsel: std::sync::Mutex<()>,
    /// Der Zähler der KI-Kosten (0.5.0): immer nur einer liest und schreibt.
    pub(crate) ki: Arc<std::sync::Mutex<()>>,
    /// Die Uhr dieses Zählers. Tests stellen sie.
    pub(crate) uhr: Uhr,
}

/// Liefert die Zeit in Unix-Sekunden.
pub type Uhr = Arc<dyn Fn() -> u64 + Send + Sync>;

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
    laufe_mit_uhr(listener, einstellungen, Arc::new(jetzt), ende).await;
}

/// Wie [`laufe`], aber der Zähler der KI-Kosten geht nach dieser Uhr. Nur für
/// Tests, etwa zum Monatswechsel.
pub async fn laufe_mit_uhr(
    listener: TcpListener,
    einstellungen: Einstellungen,
    uhr: Uhr,
    ende: impl std::future::Future<Output = ()>,
) {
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
        boegen: std::sync::Mutex::new(()),
        blogs: std::sync::Mutex::new(()),
        melder: crate::melder::Melder::default(),
        geraete: std::sync::Mutex::new(()),
        feedback: std::sync::Mutex::new(()),
        zaehler: std::sync::Mutex::new(()),
        raetsel: std::sync::Mutex::new(()),
        ki: Arc::default(),
        uhr,
    });
    let fuers_aufraeumen = Arc::downgrade(&lage);
    tokio::spawn(async move {
        // Endet mit dem Dienst: Dann gibt es die Lage nicht mehr.
        while let Some(lage) = fuers_aufraeumen.upgrade() {
            let _ = tokio::task::spawn_blocking(move || crate::aufraeumen::durchgang(&lage, jetzt())).await;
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
}

impl Anfrage {
    fn schluessel(&self) -> &str {
        self.kopf
            .get("authorization")
            .and_then(|w| w.strip_prefix("Bearer "))
            .unwrap_or("")
    }
}

async fn lies_kopf(
    leser: &mut BufReader<impl AsyncRead + Unpin>,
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
    }))
}

async fn verbindung(lage: &Lage, strom: TcpStream) -> std::io::Result<()> {
    let (lesen, mut schreiben) = strom.into_split();
    let mut leser = BufReader::new(lesen);
    let Ok(Ok(Some(anfrage))) =
        tokio::time::timeout(Duration::from_secs(20), lies_kopf(&mut leser)).await
    else {
        return Ok(());
    };
    let antwort = beantworte(lage, &anfrage, &mut leser).await;
    antwort.sende(&mut schreiben).await?;
    schreiben.shutdown().await?;
    // Eine Absage kommt oft, bevor der Körper gelesen ist. Wer dann sofort
    // schließt, bricht die Verbindung ab, und die Antwort kann verloren gehen.
    let mut rest = [0u8; 4096];
    let _ = tokio::time::timeout(Duration::from_secs(2), async {
        while leser.read(&mut rest).await.is_ok_and(|n| n > 0) {}
    })
    .await;
    Ok(())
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
        _ => "Internal Server Error",
    }
}

impl Antwort {
    pub(crate) fn gelungen(&self) -> bool {
        matches!(self, Antwort::Voll { status: 200, .. })
    }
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
        return crate::wege::spieler(lage, anfrage, leser).await;
    }
    if pfad.starts_with("/geraete/") {
        if let Some(a) = zu_alt(lage, anfrage, leser).await {
            return a;
        }
        return crate::geraete::offen(lage, anfrage, leser).await;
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
    // Nachsehen und sichern geht mit jeder Version, sonst nichts.
    let nur_lesen = matches!(
        (methode, pfad),
        ("GET", "/admin/uebersicht" | "/admin/sicherung" | "/admin/sicherung/klein")
    );
    if !nur_lesen && let Some(a) = zu_alt(lage, anfrage, leser).await {
        return a;
    }
    if let Some(ab) = pfad.strip_prefix("/admin/warte/") {
        return lage.melder.antworte(crate::melder::SPIELLEITUNG, methode, ab).await;
    }
    let antwort = match (methode, pfad) {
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
                },
            )
        }
        ("GET", "/admin/sicherung") => sicherung(e.clone(), false),
        // Ohne die Teile des Archivs: Die holt die App einzeln und nur neue.
        ("GET", "/admin/sicherung/klein") => sicherung(e.clone(), true),
        ("PUT", "/admin/sicherung") => {
            let antwort = zurueckspielen(lage, anfrage, leser).await;
            // Die zurückgespielten Konten gelten ab sofort.
            if matches!(antwort, Antwort::Voll { status: 200, .. }) {
                match Kontenbuch::lies(&e.daten) {
                    Ok(b) => {
                        *crate::wege::buch(lage) = b;
                        lage.buch_kaputt.store(false, Ordering::SeqCst);
                    }
                    Err(_) => lage.buch_kaputt.store(true, Ordering::SeqCst),
                }
                *lage.archiv.lock().unwrap_or_else(|x| x.into_inner()) =
                    crate::spielerarchiv::Zugriff::lies(&e.daten);
            }
            antwort
        }
        (_, p) if p.starts_with("/admin/cloud/") => crate::cloud::admin(lage, anfrage, leser).await,
        (_, p) if p == "/admin/boegen" || p.starts_with("/admin/boegen/") => {
            crate::boegen::admin(lage, anfrage, leser).await
        }
        (_, p) if p == "/admin/blogs" || p.starts_with("/admin/blogs/") => {
            crate::blogs::admin(lage, anfrage, leser).await
        }
        (_, p) if p == "/admin/zaehler" || p.starts_with("/admin/zaehler/") => {
            crate::zaehler::admin(lage, anfrage, leser).await
        }
        (_, p) if p.starts_with("/admin/ki/") => crate::ki::admin(lage, anfrage, leser).await,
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
    };
    if methode != "GET" && antwort.gelungen() {
        lage.melder.melde(betroffen(pfad));
    }
    antwort
}

/// Wen eine gelungene Änderung der Spielleitung angeht (0.6.10): den Spieler,
/// für den sie ist, und ihre eigenen anderen PCs.
fn betroffen(pfad: &str) -> Vec<&str> {
    let konto = |anfang: &str| pfad.strip_prefix(anfang).and_then(|r| r.split('/').next()).filter(|k| !k.is_empty());
    if let Some(k) = konto("/admin/archiv/buende/") {
        return vec![k];
    }
    // Aufräumen ändert für niemanden etwas.
    if let Some(k) = konto("/admin/boegen/").filter(|_| !pfad.ends_with("/behalten")) {
        return vec![k, crate::melder::SPIELLEITUNG];
    }
    match pfad {
        "/admin/geraete/bund" | "/admin/cloud/eigene" => vec![crate::melder::SPIELLEITUNG],
        _ => Vec::new(),
    }
}

/// Weist eine App der Spielleitung ab, die älter ist als erlaubt (0.6.0).
/// Sie würde Dateien, die sie nicht kennt, womöglich falsch zusammenführen.
/// Ihre eigenen Daten bleiben, wie sie sind.
async fn zu_alt(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Option<Antwort> {
    let ab = lage.einstellungen.ab_version.as_deref()?;
    // Nicht jede Anfrage nennt die Version eigens, den Namen der App jede.
    let kopf = |name: &str| anfrage.kopf.get(name).map(String::as_str);
    let version = kopf("x-kaiserreich-version")
        .or_else(|| kopf("user-agent")?.strip_prefix("Kaiserreich/"))
        .unwrap_or_default();
    if !crate::konten::ist_aelter(version, ab) {
        return None;
    }
    // Wer noch sendet, während die Antwort kommt, sieht nur einen Abbruch.
    if ["content-length", "transfer-encoding"].iter().any(|k| anfrage.kopf.contains_key(*k)) {
        let _ = koerper_nach(anfrage, leser, &mut std::io::sink()).await;
    }
    Some(crate::wege::absage(crate::konten::Absage::Veraltet(ab.into())))
}

/// Streamt das Archiv, ohne Zwischendatei. Erst wenn es ganz geschrieben
/// ist, gilt die Rück-Sicherung als abgeholt.
fn sicherung(e: Einstellungen, ohne_teile: bool) -> Antwort {
    let (tx, rx) = mpsc::channel::<std::io::Result<Vec<u8>>>(8);
    tokio::task::spawn_blocking(move || {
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

/// Liest den Körper einer Anfrage in eine Datei, mit `Content-Length` oder
/// in Stücken.
pub(crate) async fn koerper_nach(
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
            leser.read_line(&mut z).await?;
            let groesse = usize::from_str_radix(z.trim().split(';').next().unwrap_or(""), 16)
                .map_err(|_| std::io::Error::other("Stückgröße unlesbar"))?;
            if groesse == 0 {
                let mut rest = String::new();
                leser.read_line(&mut rest).await?;
                return Ok(());
            }
            let mut offen = groesse;
            while offen > 0 {
                let n = leser.read(&mut puffer[..offen.min(PUFFER)]).await?;
                if n == 0 {
                    return Err(std::io::Error::other("Verbindung mitten im Körper beendet"));
                }
                ziel.write_all(&puffer[..n])?;
                offen -= n;
            }
            let mut crlf = [0u8; 2];
            leser.read_exact(&mut crlf).await?;
        }
    }
    let laenge: u64 = anfrage
        .kopf
        .get("content-length")
        .and_then(|w| w.parse().ok())
        .ok_or_else(|| std::io::Error::other("Länge fehlt"))?;
    let mut offen = laenge;
    while offen > 0 {
        let n = leser
            .read(&mut puffer[..(offen.min(PUFFER as u64)) as usize])
            .await?;
        if n == 0 {
            return Err(std::io::Error::other("Verbindung mitten im Körper beendet"));
        }
        ziel.write_all(&puffer[..n])?;
        offen -= n as u64;
    }
    Ok(())
}

async fn zurueckspielen(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Antwort {
    let e = &lage.einstellungen;
    if !archiv::ist_leer(&e.daten) {
        // Den Körper trotzdem lesen, sonst bricht die Verbindung ab, bevor
        // die Antwort ankommt.
        let _ = koerper_nach(anfrage, leser, &mut std::io::sink()).await;
        return Antwort::fehler(
            409,
            "Der Dienst hat schon Daten. Zurückgespielt wird nur auf einen leeren Dienst.",
        );
    }
    // Erst ganz empfangen, dann prüfen und auspacken.
    let tmp = e.daten.with_extension("empfang");
    let ergebnis = async {
        if let Some(o) = tmp.parent() {
            std::fs::create_dir_all(o)?;
        }
        let mut datei = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        koerper_nach(anfrage, leser, &mut datei).await?;
        datei.flush()
    }
    .await;
    if let Err(f) = ergebnis {
        let _ = std::fs::remove_file(&tmp);
        return Antwort::fehler(400, &f.to_string());
    }
    let (daten, tmp2, ki) = (e.daten.clone(), tmp.clone(), lage.ki.clone());
    let ergebnis = tokio::task::spawn_blocking(move || {
        // Sonst schriebe eine gleichzeitige Anfrage ihren leeren Zähler über
        // den zurückgespielten.
        let _ki = ki.lock().unwrap_or_else(|x| x.into_inner());
        let mut f = std::io::BufReader::new(std::fs::File::open(&tmp2)?);
        let n = archiv::lies(&mut f, &daten)?;
        // Nichts darf hinter dem Fingerabdruck stehen.
        if f.read(&mut [0u8; 1])? != 0 {
            let _ = std::fs::remove_dir_all(&daten);
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Hinter dem Archiv steht noch etwas.",
            ));
        }
        Ok(n)
    })
    .await
    .unwrap_or_else(|f| Err(std::io::Error::other(f.to_string())));
    let _ = std::fs::remove_file(&tmp);
    match ergebnis {
        Ok(n) => Antwort::json(200, &serde_json::json!({ "dateien": n })),
        Err(f) if f.kind() == std::io::ErrorKind::AlreadyExists => {
            Antwort::fehler(409, &f.to_string())
        }
        Err(f) => Antwort::fehler(400, &f.to_string()),
    }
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
