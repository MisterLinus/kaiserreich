//! Das Kostenbuch: Vor jedem Auftrag wird der Höchstpreis reserviert, danach
//! durch den wirklichen Preis ersetzt.
//!
//! ```text
//! KI-Kosten/
//!   kosten.json   jeder Auftrag mit Zeit, Modell und Preis
//!   limits.json   was höchstens ausgegeben werden darf
//!   sperre        hält zwei gleichzeitig laufende Apps auseinander
//! ```
//!
//! Die Reservierung steht auf der Platte, bevor etwas hinausgeht. Endet die
//! App mittendrin, bleibt der Höchstpreis stehen. Lieber zählt etwas zu viel
//! als zu wenig. Ist das Buch unlesbar, startet kein Auftrag.
//!
//! Gezählt wird je Kalendermonat in Weltzeit, wie die Limits bei Anthropic.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use super::preise::{Betrag, DOLLAR, in_dollar};
use crate::ablage;
use crate::kennung::Kennung;
use crate::platte;

/// In der Testversion geht es nicht höher.
pub const HOECHSTES_MONATSLIMIT: Betrag = 20 * DOLLAR;
pub const HOECHSTES_AUFTRAGSLIMIT: Betrag = DOLLAR;
/// Ab diesen Ausgaben im Monat gibt es einen Hinweis.
pub const HINWEISE: [Betrag; 3] = [10 * DOLLAR, 15 * DOLLAR, 18 * DOLLAR];
/// So viele Aufträge dürfen zugleich laufen.
pub const GLEICHZEITIG: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub monat: Betrag,
    pub auftrag: Betrag,
}

impl Default for Limits {
    fn default() -> Self {
        Self { monat: HOECHSTES_MONATSLIMIT, auftrag: HOECHSTES_AUFTRAGSLIMIT }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ausgang {
    Laeuft,
    Fertig,
    /// Ausgang ungewiss: Es zählt der Höchstpreis.
    Abgebrochen,
    /// Vom Anbieter abgelehnt, ohne Kosten.
    Gescheitert,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Eintrag {
    pub id: String,
    pub wann: Timestamp,
    pub zweck: String,
    pub modell: String,
    pub ausgang: Ausgang,
    /// Was höchstens anfallen kann.
    pub hoechstens: Betrag,
    /// Was zählt: beim Laufen und nach einem Abbruch der Höchstpreis.
    pub kosten: Betrag,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Buch {
    eintraege: Vec<Eintrag>,
}

/// Welches Limit einen Auftrag aufgehalten hat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Limitgrund {
    Auftrag { hoechstens: Betrag, limit: Betrag },
    Monat { hoechstens: Betrag, frei: Betrag },
    Gleichzeitig,
}

impl fmt::Display for Limitgrund {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Limitgrund::Auftrag { hoechstens, limit } => write!(f, "Nicht gestartet: Der Auftrag könnte bis zu {} kosten. Dein Limit je Auftrag ist {}.", in_dollar(*hoechstens), in_dollar(*limit)),
            Limitgrund::Monat { hoechstens, frei } => write!(f, "Nicht gestartet: Der Auftrag könnte bis zu {} kosten. Von deinem Monatslimit sind noch {} frei.", in_dollar(*hoechstens), in_dollar(*frei)),
            Limitgrund::Gleichzeitig => write!(f, "Nicht gestartet: Es laufen schon {GLEICHZEITIG} Aufträge. Warte, bis einer fertig ist."),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Uebersicht {
    pub limits: Limits,
    /// In diesem Monat ausgegeben, ohne das Reservierte.
    pub verbraucht: Betrag,
    pub reserviert: Betrag,
    pub frei: Betrag,
    /// Die höchste erreichte Hinweisstufe.
    pub hinweis: Option<Betrag>,
    /// Die Aufträge dieses Monats, der neueste zuerst.
    pub eintraege: Vec<Eintrag>,
}

#[derive(Debug)]
pub enum Buchfehler {
    Limit(Limitgrund),
    Datei(String),
}

impl From<std::io::Error> for Buchfehler {
    fn from(e: std::io::Error) -> Self {
        Buchfehler::Datei(e.to_string())
    }
}

type Buchergebnis<T> = Result<T, Buchfehler>;

/// Welche Seiten des Buchs gerade jemand in der Hand hat.
static ZUGRIFF: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone)]
pub struct Kostenbuch {
    ordner: PathBuf,
}

fn monat(zeit: Timestamp) -> (i16, i8) {
    let d = zeit.to_zoned_datetime(TimeZone::UTC);
    (d.year(), d.month())
}

impl Kostenbuch {
    pub fn neu(ordner: &Path) -> Self {
        Self { ordner: ordner.to_path_buf() }
    }

    /// Lässt immer nur einen ans Buch, auch über zwei laufende Apps hinweg.
    fn allein<T>(&self, tu: impl FnOnce() -> Buchergebnis<T>) -> Buchergebnis<T> {
        let _hier = ZUGRIFF.lock().unwrap_or_else(|e| e.into_inner());
        platte::create_dir_all(&self.ordner)?;
        let sperre = platte::erstelle(self.ordner.join("sperre"))?;
        sperre.lock()?;
        // Mit dem Ende von `sperre` geht das Schloss wieder auf.
        tu()
    }

    fn lies<T: Default + serde::de::DeserializeOwned>(&self, name: &str) -> Buchergebnis<T> {
        let datei = self.ordner.join(name);
        match fs::read(&datei) {
            Ok(inhalt) => serde_json::from_slice(&inhalt).map_err(|e| Buchfehler::Datei(format!("„{}“ ist unlesbar ({e}).", datei.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn schreibe<T: Serialize>(&self, name: &str, inhalt: &T) -> Buchergebnis<()> {
        ablage::schreibe_atomar(&self.ordner.join(name), &serde_json::to_vec_pretty(inhalt).expect("immer schreibbar")).map_err(|e| Buchfehler::Datei(e.to_string()))
    }

    fn lies_limits(&self) -> Buchergebnis<Limits> {
        let l: Limits = self.lies("limits.json")?;
        Ok(Limits { monat: l.monat.min(HOECHSTES_MONATSLIMIT), auftrag: l.auftrag.min(HOECHSTES_AUFTRAGSLIMIT) })
    }

    pub fn setze_limits(&self, limits: Limits) -> Buchergebnis<()> {
        if limits.monat > HOECHSTES_MONATSLIMIT || limits.auftrag > HOECHSTES_AUFTRAGSLIMIT {
            return Err(Buchfehler::Datei(format!("Mehr als {} im Monat und {} je Auftrag geht in der Testversion nicht.", in_dollar(HOECHSTES_MONATSLIMIT), in_dollar(HOECHSTES_AUFTRAGSLIMIT))));
        }
        self.allein(|| self.schreibe("limits.json", &limits))
    }

    /// Beim Start der App: Was noch als laufend dasteht, hat ein Absturz
    /// hinterlassen.
    pub fn raeume_auf(&self) -> Buchergebnis<()> {
        if !self.ordner.join("kosten.json").exists() {
            return Ok(());
        }
        self.allein(|| {
            let mut buch: Buch = self.lies("kosten.json")?;
            let mut offen = false;
            for e in buch.eintraege.iter_mut().filter(|e| e.ausgang == Ausgang::Laeuft) {
                e.ausgang = Ausgang::Abgebrochen;
                offen = true;
            }
            if offen { self.schreibe("kosten.json", &buch) } else { Ok(()) }
        })
    }

    pub fn uebersicht(&self, jetzt: Timestamp) -> Buchergebnis<Uebersicht> {
        self.allein(|| {
            let limits = self.lies_limits()?;
            let buch: Buch = self.lies("kosten.json")?;
            let mut eintraege: Vec<Eintrag> = buch.eintraege.into_iter().filter(|e| monat(e.wann) == monat(jetzt)).collect();
            eintraege.reverse();
            let summe = |laeuft: bool| eintraege.iter().filter(|e| (e.ausgang == Ausgang::Laeuft) == laeuft).map(|e| e.kosten).sum::<Betrag>();
            let (verbraucht, reserviert) = (summe(false), summe(true));
            Ok(Uebersicht {
                limits,
                verbraucht,
                reserviert,
                frei: limits.monat.saturating_sub(verbraucht + reserviert),
                hinweis: HINWEISE.into_iter().rfind(|h| verbraucht >= *h),
                eintraege,
            })
        })
    }

    pub fn uebersicht_jetzt(&self) -> Buchergebnis<Uebersicht> {
        self.uebersicht(Timestamp::now())
    }

    /// Prüft jedes Limit und hält den Höchstpreis fest. Erst danach darf
    /// etwas hinausgehen.
    pub fn reserviere(&self, jetzt: Timestamp, zweck: &str, modell: &str, hoechstens: Betrag) -> Buchergebnis<Reservierung> {
        self.allein(|| {
            let limits = self.lies_limits()?;
            let mut buch: Buch = self.lies("kosten.json")?;
            if hoechstens > limits.auftrag {
                return Err(Buchfehler::Limit(Limitgrund::Auftrag { hoechstens, limit: limits.auftrag }));
            }
            if buch.eintraege.iter().filter(|e| e.ausgang == Ausgang::Laeuft).count() >= GLEICHZEITIG {
                return Err(Buchfehler::Limit(Limitgrund::Gleichzeitig));
            }
            let belegt: Betrag = buch.eintraege.iter().filter(|e| monat(e.wann) == monat(jetzt)).map(|e| e.kosten).sum();
            let frei = limits.monat.saturating_sub(belegt);
            if hoechstens > frei {
                return Err(Buchfehler::Limit(Limitgrund::Monat { hoechstens, frei }));
            }
            let id = Kennung::neu().als_str().to_owned();
            buch.eintraege.push(Eintrag { id: id.clone(), wann: jetzt, zweck: zweck.into(), modell: modell.into(), ausgang: Ausgang::Laeuft, hoechstens, kosten: hoechstens });
            self.schreibe("kosten.json", &buch)?;
            Ok(Reservierung { buch: self.clone(), id, offen: true })
        })
    }

    fn schliesse_ab(&self, id: &str, ausgang: Ausgang, kosten: Option<Betrag>) -> Buchergebnis<()> {
        self.allein(|| {
            let mut buch: Buch = self.lies("kosten.json")?;
            let e = buch.eintraege.iter_mut().find(|e| e.id == id).ok_or_else(|| Buchfehler::Datei("Der Auftrag fehlt im Kostenbuch.".into()))?;
            e.ausgang = ausgang;
            e.kosten = kosten.unwrap_or(e.hoechstens);
            self.schreibe("kosten.json", &buch)
        })
    }
}

/// Ein laufender Auftrag im Buch. Geht er verloren, ohne abgeschlossen zu
/// sein, zählt der Höchstpreis.
#[derive(Debug)]
pub struct Reservierung {
    buch: Kostenbuch,
    id: String,
    offen: bool,
}

impl Reservierung {
    /// Der Auftrag ist beantwortet und hat so viel gekostet.
    pub fn fertig(mut self, kosten: Betrag) -> Buchergebnis<()> {
        self.offen = false;
        self.buch.schliesse_ab(&self.id, Ausgang::Fertig, Some(kosten))
    }

    /// Der Auftrag wurde sicher nicht ausgeführt.
    pub fn frei(mut self) -> Buchergebnis<()> {
        self.offen = false;
        self.buch.schliesse_ab(&self.id, Ausgang::Gescheitert, Some(0))
    }
}

impl Drop for Reservierung {
    fn drop(&mut self) {
        if self.offen {
            let _ = self.buch.schliesse_ab(&self.id, Ausgang::Abgebrochen, None);
        }
    }
}

