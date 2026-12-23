//! Der gemeinsame Zähler aus Sicht der App (0.5.0, Schritt 8): Alle Geräte
//! der Spielleitung teilen sich ein Limit im Monat, geführt auf dem Server.
//!
//! Das Kostenbuch auf dem PC bleibt daneben die zweite Schranke. Beide kennen
//! einen Auftrag unter derselben Kennung. Wie die Anfragen hinausgehen, weiß
//! die Hülle ([`Zaehler`]); was wann gefragt und gemeldet wird, steht hier und
//! in `ablauf.rs`.
//!
//! ## Der Weg eines Auftrags
//!
//! Es gilt immer: Der Server zählt nie weniger, als Claude berechnet haben
//! kann. Und kein Text aus der Welt geht hinaus, auch nicht zum Zählen, bevor
//! der Server geantwortet hat.
//!
//! ```text
//!    Schritt                        im Buch hier          auf dem Server
//! 1  abgleichen (Stand, Uhr, frei)  -                     -
//! 2  bei Claude zählen              -                     -
//! 3  Höchstpreis hier festhalten    läuft, gefragt        -
//! 4  Server fragen                  läuft, gefragt        läuft, Höchstpreis
//! 5  Zusage auf die Platte          läuft, zugesagt       läuft, Höchstpreis
//! 6  senden                         läuft, zugesagt       läuft, Höchstpreis
//! 7  abrechnen                      fertig, Preis         läuft, Höchstpreis
//! 8  melden                         fertig, gemeldet      fertig, Preis
//! ```
//!
//! Was geschieht, wenn es dazwischen endet:
//!
//! - Vor 3 (Absturz, Abbruch, Server weg, falsche Uhr, zu wenig frei): Es
//!   steht nirgends etwas.
//! - Zwischen 3 und 5 (Absturz, Abbruch, Absage, keine Antwort auch beim
//!   dritten Mal, Zusage nicht speicherbar): Gesendet wurde sicher nichts.
//!   Hier zählt 0 $, gemeldet wird „frei“. Kommt die Anfrage danach doch noch
//!   beim Server an, lehnt er sie ab, weil die Kennung schon zu Ende ist.
//! - Nach 5, vor 6 abgebrochen: 0 $, gemeldet wird „frei“.
//! - Nach 5 abgestürzt, bei 6 abgerissen oder abgebrochen, Ende nicht
//!   speicherbar: Hier wie dort zählt der Höchstpreis („abgebrochen“).
//! - Bei 8 keine Antwort: Der Eintrag bleibt offen und wird wieder gemeldet,
//!   beim Start, vor jedem Auftrag und im Minutentakt. Zweimal dasselbe zu
//!   melden schadet nicht. Bis dahin zählt der Server den Höchstpreis.
//! - Der Server fing von vorn an (Rück-Sicherung): Alles aus seinem laufenden
//!   Monat wird neu gemeldet. Woran die App das merkt, steht bei
//!   [`Kostenbuch::gleiche_ab`].

use std::collections::BTreeSet;
use std::fmt;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::kosten::{Ausgang, Buchfehler, Eintrag, Kostenbuch, monat};
use super::preise::Betrag;

/// Für die Hülle: Sie braucht `jiff` sonst nirgends.
pub use jiff::Timestamp as Zeitpunkt;

/// Gehen die Uhren weiter auseinander, startet kein Auftrag: Sonst zählten
/// Buch und Server im falschen Monat.
const UHREN: SignedDuration = SignedDuration::from_hours(1);
const DATEI: &str = "zaehler.json";
const FORMAT: u32 = 1;

/// Der Stand auf dem Server, in seinem laufenden Monat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stand {
    /// Steigt mit jeder Änderung.
    pub nummer: u64,
    pub jetzt: Timestamp,
    pub limit: Betrag,
    pub verbraucht: Betrag,
    pub reserviert: Betrag,
    pub frei: Betrag,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Absage {
    /// Das gemeinsame Limit reicht nicht.
    Monat,
    /// Diese Kennung läuft schon, aber mit einem anderen Betrag.
    Betrag,
    /// Diese Kennung ist schon zu Ende.
    Abgeschlossen,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Zusage {
    pub zugesagt: bool,
    #[serde(default)]
    pub grund: Option<Absage>,
    pub stand: Stand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Zustand {
    Laeuft,
    Fertig,
    Abgebrochen,
    Frei,
}

/// Was der Server über einen Auftrag erfährt. Nie Zweck, Modell oder Akte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Meldung {
    pub id: String,
    pub wann: Timestamp,
    pub hoechstens: Betrag,
    pub kosten: Betrag,
    pub zustand: Zustand,
}

/// Warum der Server nicht mitzählt. Jeder dieser Fälle hält den Auftrag auf.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Zaehlerfehler {
    #[error("Dein Server ist nicht erreichbar. Er zählt die Kosten aller deiner PCs zusammen, ohne ihn startet kein Auftrag. Prüfe deine Internetverbindung und versuche es noch einmal.")]
    Unerreichbar,
    #[error("Der Server kennt den gemeinsamen Zähler noch nicht. Er muss zuerst erneuert werden.")]
    KenntNicht,
    #[error("Dein Server nimmt den Schlüssel dieser Welt nicht an. Prüfe in den Einstellungen die Angaben zum Server.")]
    Schluessel,
    #[error("Der gemeinsame Zähler auf deinem Server ist gestört, deshalb startet kein Auftrag: {0}")]
    Gestoert(String),
    #[error("Die Uhr dieses PCs und die deines Servers gehen mehr als eine Stunde auseinander. Stelle die Uhr richtig, sonst zählten die Kosten im falschen Monat.")]
    Uhr,
    #[error("Dein Server hat diesen Auftrag nicht angenommen. Starte ihn noch einmal.")]
    Abgelehnt,
    #[error("Der gemeinsame Zähler auf deinem Server hat gerade von vorn begonnen. Starte den Auftrag noch einmal, dann meldet die App ihm zuerst alles nach.")]
    Zurueckgesetzt,
    /// Ein Fehler der App: Ohne Zähler darf ein gemeinsames Buch nicht senden.
    #[error("Der gemeinsame Zähler ist nicht angeschlossen, deshalb startet kein Auftrag.")]
    Fehlt,
    /// Jemand hat abgebrochen, während die App auf den Server wartete.
    #[error("Abgebrochen.")]
    Abgebrochen,
}

impl Zaehlerfehler {
    /// Ob dieselbe Frage gleich noch einmal gelingen könnte.
    pub(super) fn voruebergehend(&self) -> bool {
        matches!(self, Zaehlerfehler::Unerreichbar | Zaehlerfehler::Gestoert(_))
    }
}

type Antwort<T> = Result<T, Zaehlerfehler>;

/// Die Verbindung zum Zähler auf dem Server. Wird `abbruch` wahr, endet das
/// Warten mit [`Zaehlerfehler::Abgebrochen`].
pub trait Zaehler: fmt::Debug + Send + Sync {
    /// Unterscheidet Server voneinander, ohne ihre Adresse zu nennen.
    fn kennung(&self) -> String;
    fn stand(&self, abbruch: &AtomicBool) -> Antwort<Stand>;
    fn reserviere(&self, id: &str, wann: Timestamp, hoechstens: Betrag, abbruch: &AtomicBool) -> Antwort<Zusage>;
    fn melde(&self, meldungen: &[Meldung], abbruch: &AtomicBool) -> Antwort<Stand>;
    fn setze_limit(&self, limit: Betrag, abbruch: &AtomicBool) -> Antwort<Stand>;
    /// Im Buch steht etwas Neues zum Melden. Hält niemanden auf.
    fn anstossen(&self) {}
}

/// Für [`Zaehler::kennung`].
pub fn serverkennung(adresse: &str, schluessel: &str) -> String {
    Sha256::digest(format!("{adresse}\n{schluessel}")).iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Woran ein Abgleich scheitert.
#[derive(Debug)]
pub enum Abgleichfehler {
    Zaehler(Zaehlerfehler),
    Buch(Buchfehler),
}

impl From<Zaehlerfehler> for Abgleichfehler {
    fn from(f: Zaehlerfehler) -> Self {
        Self::Zaehler(f)
    }
}

impl From<Buchfehler> for Abgleichfehler {
    fn from(f: Buchfehler) -> Self {
        Self::Buch(f)
    }
}

/// Was die App zuletzt vom Server gesehen hat.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Gesehen {
    format: u32,
    server: String,
    nummer: u64,
}

/// Bücher, die seit dem Start der App schon ganz gemeldet sind.
static GANZ_GEMELDET: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// Der nächste Abgleich meldet wieder alles.
pub(super) fn vergiss_abgleich(buch: &Kostenbuch) {
    GANZ_GEMELDET.lock().unwrap_or_else(|e| e.into_inner()).remove(buch.ordner());
}

/// Ob die Uhr dieses PCs zu der des Servers passt.
pub fn uhr_stimmt(stand: &Stand, hier: Timestamp) -> bool {
    hier.duration_since(stand.jetzt).abs() <= UHREN
}

/// Was der Server über diesen Eintrag wissen soll. `None`: Er weiß noch
/// nichts davon und muss es auch nicht.
fn meldung(e: &Eintrag) -> Option<Meldung> {
    let zustand = match (e.server?, e.ausgang) {
        (Serverstand::Gefragt, Ausgang::Laeuft) => return None,
        (_, Ausgang::Laeuft) => Zustand::Laeuft,
        (_, Ausgang::Fertig) => Zustand::Fertig,
        (_, Ausgang::Abgebrochen) => Zustand::Abgebrochen,
        (_, Ausgang::Gescheitert) => Zustand::Frei,
    };
    Some(Meldung { id: e.id.clone(), wann: e.auf_dem_server(), hoechstens: e.hoechstens, kosten: e.kosten, zustand })
}

fn steht_aus(e: &Eintrag) -> bool {
    e.ausgang != Ausgang::Laeuft && matches!(e.server, Some(Serverstand::Gefragt | Serverstand::Zugesagt))
}

/// Wie weit der Server von einem Auftrag weiß.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Serverstand {
    /// Er wird gleich gefragt oder wurde es. Gesendet ist noch nichts.
    Gefragt,
    /// Er hat zugesagt. Ab hier kann etwas hinausgegangen sein.
    Zugesagt,
    /// Er kennt das Ende.
    Gemeldet,
}

impl Kostenbuch {
    fn gesehen(&self) -> Gesehen {
        // Unlesbar ist wie unbekannt: Dann wird alles gemeldet.
        self.lies(DATEI, Gesehen::default()).ok().filter(|g| g.format == FORMAT).unwrap_or_default()
    }

    /// Ob es etwas gibt, das der Server noch nicht weiß. Seit dem Start der
    /// App noch nicht abgeglichen zählt auch. Legt nichts an.
    pub fn steht_etwas_aus(&self) -> Result<bool, Buchfehler> {
        if !self.gibt_es() {
            return Ok(false);
        }
        let ganz = GANZ_GEMELDET.lock().unwrap_or_else(|e| e.into_inner()).contains(self.ordner());
        Ok(!ganz || self.allein(|| Ok(self.lies_buch()?.eintraege.iter().any(steht_aus)))?)
    }

    /// Meldet dem Server, was er noch nicht weiß, und holt seinen Stand.
    ///
    /// Alles aus seinem laufenden Monat meldet er neu:
    /// - beim ersten Mal nach dem Start der App,
    /// - bei einem anderen Server,
    /// - wenn dessen Nummer kleiner ist als zuletzt gesehen,
    /// - wenn er weniger zählt, als dieser PC ihm schon gemeldet hat.
    ///
    /// Während der Anfragen ist das Buch frei. Ein Eintrag gilt nur dann als
    /// gemeldet, wenn er danach noch genauso dasteht.
    pub fn gleiche_ab(&self, zaehler: &dyn Zaehler, abbruch: &AtomicBool) -> Result<Stand, Abgleichfehler> {
        let server = zaehler.kennung();
        let lies = || self.allein(|| Ok((self.gesehen(), if self.gibt_es() { self.lies_buch()?.eintraege } else { Vec::new() })));
        let (vorher, eintraege) = lies()?;
        let mut alles = vorher.server != server || !GANZ_GEMELDET.lock().unwrap_or_else(|e| e.into_inner()).contains(self.ordner());

        let mut gemeldet: Vec<Meldung> = eintraege.iter().filter(|e| steht_aus(e)).filter_map(meldung).collect();
        let mut stand = if gemeldet.is_empty() { zaehler.stand(abbruch)? } else { zaehler.melde(&gemeldet, abbruch)? };
        let in_seinem_monat = |e: &&Eintrag| monat(e.auf_dem_server()) == monat(stand.jetzt);
        let hier: Betrag = eintraege.iter().filter(|e| e.server == Some(Serverstand::Gemeldet)).filter(in_seinem_monat).map(|e| e.kosten).sum();
        alles |= stand.nummer < vorher.nummer || stand.verbraucht.saturating_add(stand.reserviert) < hier;
        if alles {
            let ganz: Vec<Meldung> = eintraege.iter().filter(in_seinem_monat).filter_map(meldung).collect();
            if !ganz.is_empty() {
                stand = zaehler.melde(&ganz, abbruch)?;
                gemeldet.extend(ganz);
            }
        }

        self.allein(|| {
            let jetzt = self.gesehen();
            // Kleiner wird die Nummer nur, wenn der Server wirklich von vorn
            // begann und das hier noch niemand anderes festgehalten hat.
            let nummer = if jetzt == vorher { stand.nummer } else { stand.nummer.max(jetzt.nummer) };
            let neu = Gesehen { format: FORMAT, server, nummer };
            if neu != jetzt {
                self.schreibe(DATEI, &neu)?;
            }
            if gemeldet.is_empty() {
                return Ok(());
            }
            let mut buch = self.lies_buch()?;
            let mut geaendert = false;
            for e in buch.eintraege.iter_mut().filter(|e| steht_aus(e)) {
                if meldung(e).is_some_and(|m| gemeldet.contains(&m)) {
                    e.server = Some(Serverstand::Gemeldet);
                    geaendert = true;
                }
            }
            if geaendert { self.schreibe_buch(&buch) } else { Ok(()) }
        })?;
        if alles {
            GANZ_GEMELDET.lock().unwrap_or_else(|e| e.into_inner()).insert(self.ordner().to_path_buf());
        }
        Ok(stand)
    }

    /// Was von diesem Stand auf diesen PC entfällt, ohne das Reservierte.
    pub fn davon_hier(&self, stand: &Stand) -> Result<Betrag, Buchfehler> {
        if !self.gibt_es() {
            return Ok(0);
        }
        self.allein(|| {
            let buch = self.lies_buch()?;
            Ok(buch.eintraege.iter().filter(|e| e.server.is_some() && e.ausgang != Ausgang::Laeuft && monat(e.auf_dem_server()) == monat(stand.jetzt)).map(|e| e.kosten).sum())
        })
    }
}

#[cfg(test)]
#[path = "zaehler_tests.rs"]
mod tests;
