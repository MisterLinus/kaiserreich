//! Der gemeinsame Zähler der KI-Kosten (0.5.0): Alle Geräte der Spielleitung
//! teilen sich ein Limit im Monat.
//!
//! Vor jedem Auftrag reserviert die App hier den Höchstpreis, danach meldet
//! sie den wirklichen. Der Dienst sieht nur Kennung, Betrag, Monat und
//! Zustand, nie Inhalte. Beträge sind ganze Milliardstel Dollar.
//!
//! ```text
//! ki/kosten.json   Limit, laufende Nummer und je Kennung ein Eintrag
//! ```
//!
//! Nur für die Spielleitung: `GET /admin/ki/stand`, `POST
//! /admin/ki/reservieren`, `POST /admin/ki/melden`, `PUT /admin/ki/limit`.
//!
//! - Gelesen wird bei jeder Anfrage frisch von der Platte. Geantwortet wird
//!   erst, wenn die Änderung sicher darauf steht.
//! - Fehlt die Datei, ist der Zähler leer. Eine unlesbare oder neuere ist ein
//!   Fehler und wird nie überschrieben, sonst begänne das Limit von vorn.
//! - Eine Meldung wird nie abgelehnt: Das Geld ist dann schon ausgegeben.
//! - Es zählt der Monat der Reservierung in Weltzeit nach der Uhr des Dienstes.

use crate::raetsel::tageszahl;
use crate::server::{Anfrage, Antwort, Lage};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "ki";
const DATEI: &str = "kosten.json";
const FORMAT: u32 = 1;
const DOLLAR: u64 = 1_000_000_000;
/// Höher lässt sich das Limit nicht stellen. Es gilt auch ab Werk.
pub const HOECHSTES_LIMIT: u64 = 70 * DOLLAR;
/// So viele Monate bleiben Einträge neben dem laufenden stehen.
const MONATE: i64 = 13;
/// So groß darf eine Anfrage sein. Eine Nachmeldung nennt höchstens die
/// Aufträge eines Monats.
const HOECHSTENS: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Zustand {
    Laeuft,
    Fertig,
    /// Ausgang ungewiss: Es zählt der Höchstpreis.
    Abgebrochen,
    /// Sicher nicht ausgeführt: 0 $.
    Frei,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Eintrag {
    /// `JJJJ-MM`, steht mit dem Anlegen fest.
    monat: String,
    hoechstens: u64,
    /// Was zählt: solange er läuft, der Höchstpreis.
    kosten: u64,
    zustand: Zustand,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Buch {
    format: u32,
    /// Steigt mit jeder Änderung. Ist sie kleiner als zuletzt gesehen, wurde
    /// der Dienst zurückgesetzt, und die App meldet nach.
    nummer: u64,
    limit: u64,
    eintraege: BTreeMap<String, Eintrag>,
}

impl Default for Buch {
    fn default() -> Self {
        Self { format: FORMAT, nummer: 0, limit: HOECHSTES_LIMIT, eintraege: BTreeMap::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Stand {
    nummer: u64,
    jetzt: String,
    monat: String,
    limit: u64,
    verbraucht: u64,
    reserviert: u64,
    frei: u64,
}

/// `wann` schickt die App mit, es zählt aber die Uhr des Dienstes.
#[derive(Debug, Deserialize)]
struct Anmeldung {
    id: String,
    hoechstens: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Grund {
    Monat,
    Betrag,
    Abgeschlossen,
}

#[derive(Debug, Deserialize)]
struct Meldung {
    id: String,
    #[serde(default)]
    wann: Option<String>,
    hoechstens: u64,
    #[serde(default)]
    kosten: Option<u64>,
    zustand: Zustand,
}

#[derive(Debug, Deserialize)]
struct Meldungen {
    eintraege: Vec<Meldung>,
}

#[derive(Debug, Deserialize)]
struct NeuesLimit {
    limit: u64,
}

// ---------- Zeit ----------

/// Jahr, Monat und Tag zu einer Zeit in Unix-Sekunden, in Weltzeit.
fn datum(sek: i64) -> (i64, i64, i64) {
    // Das Jahr beginnt hier im März, wie bei `tageszahl`.
    let z = sek.div_euclid(86_400) + 719_468;
    let aera = z.div_euclid(146_097);
    let im_zyklus = z.rem_euclid(146_097);
    let jahr = (im_zyklus - im_zyklus / 1_460 + im_zyklus / 36_524 - im_zyklus / 146_096) / 365;
    let im_jahr = im_zyklus - (365 * jahr + jahr / 4 - jahr / 100);
    let m = (5 * im_jahr + 2) / 153;
    let monat = if m < 10 { m + 3 } else { m - 9 };
    (aera * 400 + jahr + i64::from(monat <= 2), monat, im_jahr - (153 * m + 2) / 5 + 1)
}

fn monat(sek: i64) -> String {
    let (j, m, _) = datum(sek);
    format!("{j:04}-{m:02}")
}

fn zeitstempel(sek: i64) -> String {
    let (j, m, t) = datum(sek);
    let s = sek.rem_euclid(86_400);
    format!("{j:04}-{m:02}-{t:02}T{:02}:{:02}:{:02}Z", s / 3_600, s / 60 % 60, s % 60)
}

/// Unix-Sekunden zu einem Zeitstempel wie `2026-12-31T23:59:59.5Z`.
fn sekunden(text: &str) -> Option<i64> {
    let zahl = |t: Option<&str>, hoechstens: i64| {
        t.filter(|t| t.len() == 2 && t.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|t| t.parse::<i64>().ok())
            .filter(|n| *n <= hoechstens)
    };
    let tag = tageszahl(text.get(..10)?)?;
    let zeit = text.get(10..)?.strip_prefix(['T', 't', ' '])?;
    if zeit.get(2..3)? != ":" || zeit.get(5..6)? != ":" {
        return None;
    }
    let (h, m, s) = (zahl(zeit.get(..2), 23)?, zahl(zeit.get(3..5), 59)?, zahl(zeit.get(6..8), 60)?);
    let zone = zeit.get(8..)?.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let versatz = match zone {
        "Z" | "z" => 0,
        _ => {
            let v = zahl(zone.get(1..3), 23)? * 3_600 + zahl(zone.get(4..6), 59)? * 60;
            match (zone.len(), zone.get(..1)?, zone.get(3..4)?) {
                (6, "+", ":") => v,
                (6, "-", ":") => -v,
                _ => return None,
            }
        }
    };
    Some(tag * 86_400 + h * 3_600 + m * 60 + s - versatz)
}

/// Eine fortlaufende Zahl je Monat, `None` bei einem unmöglichen.
fn monatszahl(monat: &str) -> Option<i64> {
    let tag = tageszahl(&format!("{monat}-01"))?;
    let (j, m, _) = datum(tag * 86_400);
    Some(j * 12 + m)
}

// ---------- Regeln ----------

/// Unsinn als Kennung legt nichts an. Echte sind kurz.
fn ist_kennung(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl Buch {
    fn stand(&self, jetzt: i64) -> Stand {
        let monat = monat(jetzt);
        let summe = |laeuft: bool| {
            self.eintraege
                .values()
                .filter(|e| e.monat == monat && (e.zustand == Zustand::Laeuft) == laeuft)
                .fold(0u64, |s, e| s.saturating_add(e.kosten))
        };
        let (verbraucht, reserviert) = (summe(false), summe(true));
        Stand {
            nummer: self.nummer,
            jetzt: zeitstempel(jetzt),
            monat,
            limit: self.limit,
            verbraucht,
            reserviert,
            frei: self.limit.saturating_sub(verbraucht.saturating_add(reserviert)),
        }
    }

    /// `None` heißt zugesagt.
    fn reserviere(&mut self, id: &str, hoechstens: u64, jetzt: i64) -> Option<Grund> {
        if let Some(e) = self.eintraege.get(id) {
            return match e.zustand {
                Zustand::Laeuft if e.hoechstens == hoechstens => None,
                Zustand::Laeuft => Some(Grund::Betrag),
                _ => Some(Grund::Abgeschlossen),
            };
        }
        let s = self.stand(jetzt);
        // `checked_add`: Ein Überlauf passt nie unter das Limit.
        let danach = s.verbraucht.checked_add(s.reserviert).and_then(|b| b.checked_add(hoechstens));
        if danach.is_none_or(|d| d > self.limit) {
            return Some(Grund::Monat);
        }
        // Aufgeräumt wird nur hier: Die App reserviert nur, wenn die Uhren
        // zusammenpassen. Eine falsche Uhr löscht so nichts.
        if let Some(heute) = monatszahl(&s.monat) {
            self.eintraege.retain(|_, e| monatszahl(&e.monat).is_none_or(|m| m >= heute - MONATE));
        }
        self.eintraege.insert(id.into(), Eintrag { monat: s.monat, hoechstens, kosten: hoechstens, zustand: Zustand::Laeuft });
        None
    }

    fn melde(&mut self, m: Meldung, jetzt: i64) {
        // Bei einer unbekannten Kennung zählt `wann`, aber nie ein Monat, der
        // noch nicht begonnen hat: Dort sähe die Ausgabe niemand.
        let e = self.eintraege.entry(m.id).or_insert_with(|| {
            let hier = monat(jetzt);
            let gemeldet = m.wann.as_deref().and_then(sekunden).map(monat);
            Eintrag { monat: gemeldet.map_or(hier.clone(), |g| g.min(hier)), hoechstens: m.hoechstens, kosten: m.hoechstens, zustand: Zustand::Laeuft }
        });
        let offen = e.zustand == Zustand::Laeuft;
        let hoechstpreis = e.hoechstens.max(m.hoechstens);
        let kosten = match m.zustand {
            Zustand::Laeuft => {
                if offen {
                    (e.hoechstens, e.kosten) = (hoechstpreis, hoechstpreis);
                }
                return;
            }
            Zustand::Fertig => m.kosten.unwrap_or(hoechstpreis),
            Zustand::Abgebrochen => hoechstpreis.max(m.kosten.unwrap_or(0)),
            Zustand::Frei => 0,
        };
        // Zwei verschiedene Endpreise: Der höhere bleibt.
        if offen || kosten > e.kosten {
            (e.kosten, e.zustand) = (kosten, m.zustand);
        }
    }
}

// ---------- Ablage ----------

fn datei(daten: &Path) -> PathBuf {
    daten.join(ORDNER).join(DATEI)
}

fn lies(daten: &Path) -> Result<Buch, String> {
    #[derive(Deserialize)]
    struct Fassung {
        format: u32,
    }
    let inhalt = match fs::read(datei(daten)) {
        Ok(b) => b,
        Err(f) if f.kind() == io::ErrorKind::NotFound => return Ok(Buch::default()),
        Err(f) => return Err(f.to_string()),
    };
    // Die Fassung zuerst: Eine neuere darf auch sonst anders aussehen.
    let f: Fassung = serde_json::from_slice(&inhalt).map_err(|f| f.to_string())?;
    if f.format != FORMAT {
        return Err(format!("Format {} ist hier unbekannt.", f.format));
    }
    let mut buch: Buch = serde_json::from_slice(&inhalt).map_err(|f| f.to_string())?;
    if let Some(e) = buch.eintraege.values().find(|e| monatszahl(&e.monat).is_none()) {
        return Err(format!("Der Monat „{}“ ist unmöglich.", e.monat));
    }
    buch.limit = buch.limit.min(HOECHSTES_LIMIT);
    Ok(buch)
}

/// Sichert auch den Ordner auf die Platte. Sonst könnte nach einem
/// Stromausfall die umbenannte Datei fehlen. Windows kann das nicht, dort
/// läuft der Dienst nur in Tests.
fn sichere_ordner(ordner: &Path) -> io::Result<()> {
    #[cfg(unix)]
    fs::File::open(ordner)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = ordner;
    Ok(())
}

/// Alle Ordner, in denen beim ersten Eintrag etwas Neues entsteht.
fn sichere_ordner_alle(daten: &Path) -> io::Result<()> {
    sichere_ordner(&daten.join(ORDNER))?;
    sichere_ordner(daten)?;
    daten.parent().map_or(Ok(()), sichere_ordner)
}

fn schreibe(daten: &Path, buch: &Buch) -> io::Result<()> {
    // Neben dem Datenordner: Ein Rest gerät so in keine Rück-Sicherung und
    // macht einen leeren Dienst nicht voll.
    let tmp = daten.with_extension("ki-neu");
    if let Some(o) = tmp.parent() {
        fs::create_dir_all(o)?;
    }
    let ergebnis = (|| {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&serde_json::to_vec_pretty(buch).map_err(io::Error::other)?)?;
        f.sync_all()?;
        drop(f);
        fs::create_dir_all(daten.join(ORDNER))?;
        fs::rename(&tmp, datei(daten))
    })();
    if let Err(f) = ergebnis {
        let _ = fs::remove_file(&tmp);
        // Geht nur, wenn er leer ist.
        let _ = fs::remove_dir(daten.join(ORDNER));
        return Err(f);
    }
    sichere_ordner_alle(daten)
}

/// Für eine Wiederholung: Was schon dasteht, muss auch dann sicher auf der
/// Platte sein, wenn genau das beim ersten Mal gescheitert ist.
fn sichere_vorhandenes(daten: &Path) -> io::Result<()> {
    match fs::OpenOptions::new().write(true).open(datei(daten)) {
        Ok(f) => {
            f.sync_all()?;
            sichere_ordner_alle(daten)
        }
        Err(f) if f.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(f) => Err(f),
    }
}

/// Liest, ändert und schreibt. Ohne Änderung bleibt die Datei, wie sie ist.
fn aendere<T>(daten: &Path, jetzt: i64, tu: impl FnOnce(&mut Buch) -> T) -> Result<(T, Stand), Antwort> {
    let alt = lies(daten).map_err(unlesbar)?;
    let mut buch = alt.clone();
    let ergebnis = tu(&mut buch);
    if buch == alt {
        sichere_vorhandenes(daten)
    } else {
        buch.nummer += 1;
        schreibe(daten, &buch)
    }
    .map_err(|f| Antwort::fehler(500, &format!("Der KI-Zähler ließ sich nicht speichern: {f}")))?;
    let stand = buch.stand(jetzt);
    Ok((ergebnis, stand))
}

fn unlesbar(grund: String) -> Antwort {
    Antwort::fehler(500, &format!("Der KI-Zähler auf dem Server ist unlesbar und bleibt unangetastet: {grund}"))
}

// ---------- Wege ----------

async fn json<T: DeserializeOwned>(anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin>) -> Result<T, Antwort> {
    let b = crate::spielerarchiv::koerper(anfrage, leser, HOECHSTENS).await?;
    serde_json::from_slice(&b).map_err(|f| Antwort::fehler(400, &format!("Unlesbar: {f}")))
}

/// Führt `tu` allein am Zähler aus, mit Datenordner und Uhrzeit. Die Zeit gilt
/// ab dem Moment, in dem die Sperre da ist.
async fn allein(lage: &Lage, tu: impl FnOnce(&Path, i64) -> Result<Antwort, Antwort> + Send + 'static) -> Result<Antwort, Antwort> {
    let (daten, sperre, uhr) = (lage.einstellungen.daten.clone(), lage.ki.clone(), lage.uhr.clone());
    tokio::task::spawn_blocking(move || {
        let _s = sperre.lock().unwrap_or_else(|e| e.into_inner());
        tu(&daten, uhr() as i64)
    })
    .await
    .unwrap_or_else(|f| Err(Antwort::fehler(500, &f.to_string())))
}

pub(crate) async fn admin(lage: &Lage, anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin + Send>) -> Antwort {
    weg(lage, anfrage, leser).await.unwrap_or_else(|a| a)
}

async fn weg(lage: &Lage, anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin + Send>) -> Result<Antwort, Antwort> {
    match (anfrage.methode.as_str(), anfrage.pfad.as_str()) {
        ("GET", "/admin/ki/stand") => {
            allein(lage, |daten, jetzt| Ok(Antwort::json(200, &lies(daten).map_err(unlesbar)?.stand(jetzt)))).await
        }
        ("POST", "/admin/ki/reservieren") => {
            let a: Anmeldung = json(anfrage, leser).await?;
            pruefe_kennung(&a.id)?;
            allein(lage, move |daten, jetzt| {
                let (grund, stand) = aendere(daten, jetzt, |b| b.reserviere(&a.id, a.hoechstens, jetzt))?;
                Ok(Antwort::json(200, &serde_json::json!({ "zugesagt": grund.is_none(), "grund": grund, "stand": stand })))
            })
            .await
        }
        ("POST", "/admin/ki/melden") => {
            let m: Meldungen = json(anfrage, leser).await?;
            for e in &m.eintraege {
                pruefe_kennung(&e.id)?;
            }
            allein(lage, move |daten, jetzt| {
                let ((), stand) = aendere(daten, jetzt, |b| m.eintraege.into_iter().for_each(|e| b.melde(e, jetzt)))?;
                Ok(Antwort::json(200, &serde_json::json!({ "stand": stand })))
            })
            .await
        }
        ("PUT", "/admin/ki/limit") => {
            let l: NeuesLimit = json(anfrage, leser).await?;
            if l.limit > HOECHSTES_LIMIT {
                return Err(Antwort::fehler(400, &format!("Mehr als {} $ im Monat geht nicht.", HOECHSTES_LIMIT / DOLLAR)));
            }
            allein(lage, move |daten, jetzt| {
                let ((), stand) = aendere(daten, jetzt, |b| b.limit = l.limit)?;
                Ok(Antwort::json(200, &serde_json::json!({ "stand": stand })))
            })
            .await
        }
        // Kein 404: Daran erkennt die App einen Dienst ohne Zähler.
        (_, "/admin/ki/stand" | "/admin/ki/reservieren" | "/admin/ki/melden" | "/admin/ki/limit") => Err(Antwort::fehler(405, "So geht das hier nicht.")),
        _ => Err(Antwort::fehler(404, "Gibt es nicht.")),
    }
}

fn pruefe_kennung(id: &str) -> Result<(), Antwort> {
    if ist_kennung(id) { Ok(()) } else { Err(Antwort::fehler(400, "Unbekannte Kennung.")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn die_zeit_stimmt_in_weltzeit() {
        for (text, sek) in [
            ("1970-01-01T00:00:00Z", 0),
            ("2000-02-29T12:00:00Z", 951_825_600),
            ("2026-12-31T23:59:59Z", 1_798_761_599),
            ("2027-01-01T00:00:00Z", 1_798_761_600),
            ("2028-03-01T00:00:00Z", 1_835_481_600),
        ] {
            assert_eq!(sekunden(text), Some(sek), "{text}");
            assert_eq!(zeitstempel(sek), text);
        }
        // Jeder Tag aus 200 Jahren, hin und zurück.
        for tag in 0..73_000 {
            assert_eq!(sekunden(&zeitstempel(tag * 86_400 + 3_661)), Some(tag * 86_400 + 3_661));
        }
        assert_eq!(sekunden("2026-12-31T23:59:59.123456789Z"), Some(1_798_761_599));
        assert_eq!(sekunden("2027-01-01T00:59:59+01:00"), Some(1_798_761_599));
        assert_eq!(sekunden("2026-12-31T23:00:00-01:00"), Some(1_798_761_600));
        for kaputt in ["", "gestern", "2026-13-01T00:00:00Z", "2026-12-31", "2026-12-31T24:00:00Z", "2026-12-31T23:59:59", "2026-12-31T23:59:59+1", "2026-12-31Täää"] {
            assert_eq!(sekunden(kaputt), None, "{kaputt}");
        }
        assert_eq!(monatszahl("2027-01").unwrap() - monatszahl("2026-12").unwrap(), 1);
        assert_eq!((monatszahl("2026-13"), monatszahl("kaputt")), (None, None));
    }

    /// Bricht das Speichern ab, bleibt vom Zähler nichts liegen.
    #[test]
    fn ein_gescheitertes_speichern_laesst_den_alten_stand() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = tmp.path().join("daten");
        let rest = daten.with_extension("ki-neu");
        fs::create_dir_all(&rest).unwrap();
        assert!(matches!(aendere(&daten, 0, |b| b.limit = 1), Err(Antwort::Voll { status: 500, .. })));
        assert!(!daten.exists());
        fs::remove_dir(&rest).unwrap();
        assert!(aendere(&daten, 0, |b| b.limit = 1).is_ok());
        assert!(!rest.exists());

        fs::create_dir_all(&rest).unwrap();
        let vorher = fs::read(datei(&daten)).unwrap();
        assert!(aendere(&daten, 0, |b| b.reserviere("a", 1, 0)).is_err());
        assert_eq!(fs::read(datei(&daten)).unwrap(), vorher);
    }
}
