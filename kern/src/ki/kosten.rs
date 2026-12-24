//! Das Kostenbuch: Vor jedem Auftrag wird der Höchstpreis reserviert, danach
//! durch den wirklichen Preis ersetzt.
//!
//! ```text
//! KI-Kosten/
//!   kosten.json    jeder Auftrag mit Zeit, Modell und Preis
//!   limits.json    was höchstens ausgegeben werden darf
//!   schaetzung.json  wie weit die Schätzung danebenlag (`material::Verhaeltnis`)
//!   zaehler.json   was die App zuletzt vom Server gesehen hat (`zaehler.rs`)
//!   sperre         hält zwei gleichzeitig laufende Apps auseinander
//!   laeuft-<id>    solange dieser Auftrag läuft, hält ihn seine App gesperrt
//! ```
//!
//! Die Reservierung steht auf der Platte, bevor etwas hinausgeht. Endet die
//! App mittendrin, bleibt der Höchstpreis stehen. Lieber zählt etwas zu viel
//! als zu wenig. Ist das Buch unlesbar, startet kein Auftrag.
//!
//! Ob ein Auftrag noch läuft, sagt seine gesperrte Datei: Windows gibt sie
//! frei, sobald die App endet, wie auch immer. So hält eine zweite App die
//! Aufträge der ersten nicht für abgestürzt.
//!
//! In der gewöhnlichen App zählt außerdem der Server mit, siehe `zaehler.rs`.
//!
//! Gezählt wird je Kalendermonat in Weltzeit, wie die Limits bei Anthropic.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::fs;
use std::fs::File;
use std::fs::TryLockError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use super::preise::{Betrag, DOLLAR, in_dollar};
use super::reaktionen;
use super::zaehler::{Serverstand, Zaehler, vergiss_abgleich};
use crate::ablage;
use crate::kennung::Kennung;
use crate::platte;

/// In der Testversion geht es nicht höher. Das gilt auch, wo niemand eine
/// andere Obergrenze nennt.
pub const HOECHSTES_MONATSLIMIT: Betrag = 20 * DOLLAR;
/// Die Obergrenze der gewöhnlichen App, siehe [`Kostenbuch::der_app`].
pub const HOECHSTES_MONATSLIMIT_DER_APP: Betrag = 70 * DOLLAR;
/// Gilt in beiden Fassungen.
pub const HOECHSTES_AUFTRAGSLIMIT: Betrag = DOLLAR;
/// So viel ist in der Testversion im Monat erlaubt, solange niemand etwas
/// anderes einstellt. In der gewöhnlichen App ist es ihre Obergrenze.
pub const VOREINGESTELLT: Betrag = 10 * DOLLAR;
/// Ab so viel Prozent des Monatslimits gibt es einen Hinweis.
pub const HINWEISE: [Betrag; 3] = [50, 75, 90];
/// So viele Aufträge dürfen zugleich laufen.
pub const GLEICHZEITIG: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub monat: Betrag,
    pub auftrag: Betrag,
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
    /// Die Kennung der Akte, wenn es eine gibt. Einträge von früher haben keine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub akte: Option<String>,
    /// Wie weit der Server davon weiß. Fehlt in der Testversion, sie zählt
    /// für sich.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server: Option<Serverstand>,
    /// Wann er zugesagt hat, nach seiner Uhr. Sie bestimmt dort den Monat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_am: Option<Timestamp>,
}

impl Eintrag {
    pub(super) fn auf_dem_server(&self) -> Timestamp {
        self.server_am.unwrap_or(self.wann)
    }

    /// Niemand weiß, wie der Auftrag ausging. Hatte der Server noch nicht
    /// zugesagt, ging sicher nichts hinaus. Sonst zählt der Höchstpreis.
    fn geht_verloren(&mut self) {
        (self.ausgang, self.kosten) = if self.server == Some(Serverstand::Gefragt) { (Ausgang::Gescheitert, 0) } else { (Ausgang::Abgebrochen, self.hoechstens) };
    }
}

/// Was für eine Akte im Buch steht.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gebucht {
    pub kosten: Betrag,
    /// Wie der Auftrag ausging, weiß niemand. Vorsichtshalber zählt der Höchstpreis.
    pub hoechstpreis: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct Buch {
    pub(super) eintraege: Vec<Eintrag>,
}

impl Buch {
    /// Über alle Monate, bei den Reaktionen der Figuren nur in diesem.
    fn frei_fuer(&self, jetzt: Timestamp, zweck: &str, deckel: Betrag) -> Betrag {
        deckel.saturating_sub(if zweck == reaktionen::ZWECK { self.im_monat(jetzt, zweck) } else { self.eintraege.iter().filter(|e| e.zweck == zweck).map(|e| e.kosten).sum() })
    }

    fn im_monat(&self, jetzt: Timestamp, zweck: &str) -> Betrag {
        self.eintraege.iter().filter(|e| e.zweck == zweck && monat(e.wann) == monat(jetzt)).map(|e| e.kosten).sum()
    }
}

/// Welches Limit einen Auftrag aufgehalten hat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Limitgrund {
    Auftrag { hoechstens: Betrag, limit: Betrag },
    Monat { hoechstens: Betrag, frei: Betrag },
    Gleichzeitig,
    /// Der Deckel für alles mit demselben Zweck: für die Messung und, ohne
    /// dass es jemand liest, für die Reaktionen der Figuren.
    Zweck { hoechstens: Betrag, frei: Betrag },
    /// Das Limit auf dem Server, für alle PCs zusammen.
    Gemeinsam { hoechstens: Betrag, frei: Betrag },
}

impl Limitgrund {
    /// Der Satz allein, für die Vorschau: Dort hat noch niemand gestartet.
    pub fn grund(&self) -> String {
        match self {
            Limitgrund::Auftrag { hoechstens, limit } => format!("Der Auftrag könnte bis zu {} kosten. Dein Limit je Auftrag ist {}.", in_dollar(*hoechstens), in_dollar(*limit)),
            Limitgrund::Monat { hoechstens, frei } => format!("Der Auftrag könnte bis zu {} kosten. Von deinem Monatslimit sind noch {} frei.", in_dollar(*hoechstens), in_dollar(*frei)),
            Limitgrund::Gleichzeitig => format!("Es laufen schon {GLEICHZEITIG} Aufträge. Warte, bis einer fertig ist."),
            Limitgrund::Zweck { hoechstens, frei } => format!("Die Messung könnte bis zu {} kosten. Für Messungen sind noch {} von {} frei.", in_dollar(*hoechstens), in_dollar(*frei), in_dollar(super::messung::DECKEL)),
            Limitgrund::Gemeinsam { hoechstens, frei } => format!("Der Auftrag könnte bis zu {} kosten. Vom gemeinsamen Monatslimit aller PCs sind noch {} frei.", in_dollar(*hoechstens), in_dollar(*frei)),
        }
    }
}

impl fmt::Display for Limitgrund {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Nicht gestartet: {}", self.grund())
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

/// Die gesperrten Dateien der Aufträge, die in dieser App gerade laufen.
/// Steht ein Auftrag im Buch als laufend und hält ihn hier und anderswo
/// niemand mehr, ließ sich nur sein Ende nicht eintragen.
static LAUFEND: Mutex<BTreeMap<String, File>> = Mutex::new(BTreeMap::new());
const LAEUFT: &str = "laeuft-";

#[derive(Debug, Clone)]
pub struct Kostenbuch {
    ordner: PathBuf,
    /// Höher lässt sich das Monatslimit nicht stellen.
    obergrenze: Betrag,
    /// Das Monatslimit, solange niemand eines eingestellt hat.
    voreingestellt: Betrag,
    /// Für welche Akte es bucht.
    akte: Option<String>,
    /// Ob der Server mitzählen muss.
    gemeinsam: bool,
    zaehler: Option<Arc<dyn Zaehler>>,
    uhr: fn() -> Timestamp,
}

pub(super) fn monat(zeit: Timestamp) -> (i16, i8) {
    let d = zeit.to_zoned_datetime(TimeZone::UTC);
    (d.year(), d.month())
}

/// Die höchste Stufe aus [`HINWEISE`], die schon erreicht ist.
pub fn hinweis(limit: Betrag, verbraucht: Betrag) -> Option<Betrag> {
    HINWEISE.map(|h| limit * h / 100).into_iter().rfind(|h| *h > 0 && verbraucht >= *h)
}

impl Kostenbuch {
    /// Mit den Limits der Testversion.
    pub fn neu(ordner: &Path) -> Self {
        Self { ordner: ordner.to_path_buf(), obergrenze: HOECHSTES_MONATSLIMIT, voreingestellt: VOREINGESTELLT, akte: None, gemeinsam: false, zaehler: None, uhr: Timestamp::now }
    }

    /// Mit den Limits der gewöhnlichen App. Gesendet wird damit nur, wenn der
    /// Server mitzählt, siehe [`Kostenbuch::mit_zaehler`].
    pub fn der_app(ordner: &Path) -> Self {
        Self { obergrenze: HOECHSTES_MONATSLIMIT_DER_APP, voreingestellt: HOECHSTES_MONATSLIMIT_DER_APP, gemeinsam: true, ..Self::neu(ordner) }
    }

    /// Dasselbe Buch mit Anschluss an den Server. Das Buch der Testversion
    /// bekommt nie einen.
    pub fn mit_zaehler(self, zaehler: Option<Arc<dyn Zaehler>>) -> Self {
        Self { zaehler: zaehler.filter(|_| self.gemeinsam), ..self }
    }

    /// Nur für Tests, etwa zum Monatswechsel.
    pub fn mit_uhr(self, uhr: fn() -> Timestamp) -> Self {
        Self { uhr, ..self }
    }

    pub fn jetzt(&self) -> Timestamp {
        (self.uhr)()
    }

    pub fn ist_gemeinsam(&self) -> bool {
        self.gemeinsam
    }

    pub fn zaehler(&self) -> Option<&Arc<dyn Zaehler>> {
        self.zaehler.as_ref()
    }

    pub(super) fn ordner(&self) -> &Path {
        &self.ordner
    }

    /// Ob schon etwas gebucht ist.
    pub fn gibt_es(&self) -> bool {
        self.ordner.join("kosten.json").exists()
    }

    /// Höher lässt sich das Monatslimit nicht stellen.
    pub fn hoechstes_monatslimit(&self) -> Betrag {
        self.obergrenze
    }

    /// Dasselbe Buch. Was es reserviert, gehört zu dieser Akte.
    pub fn fuer(self, akte: &Kennung) -> Self {
        Self { akte: Some(akte.to_string()), ..self }
    }

    /// Was zu jeder Akte gebucht ist, über alle Monate. Was nichts gekostet
    /// hat, fehlt.
    pub fn nach_akten(&self) -> Buchergebnis<HashMap<String, Gebucht>> {
        self.allein(|| {
            let mut aus: HashMap<String, Gebucht> = HashMap::new();
            for e in self.lies_buch()?.eintraege.into_iter().filter(|e| e.kosten > 0) {
                let Some(akte) = e.akte else { continue };
                let g = aus.entry(akte).or_default();
                g.kosten += e.kosten;
                g.hoechstpreis |= matches!(e.ausgang, Ausgang::Laeuft | Ausgang::Abgebrochen);
            }
            Ok(aus)
        })
    }

    /// Lässt immer nur einen ans Buch, auch über zwei laufende Apps hinweg.
    pub(super) fn allein<T>(&self, tu: impl FnOnce() -> Buchergebnis<T>) -> Buchergebnis<T> {
        let _hier = ZUGRIFF.lock().unwrap_or_else(|e| e.into_inner());
        platte::create_dir_all(&self.ordner)?;
        let sperre = platte::erstelle(self.ordner.join("sperre"))?;
        sperre.lock()?;
        // Mit dem Ende von `sperre` geht das Schloss wieder auf.
        tu()
    }

    pub(super) fn lies<T: serde::de::DeserializeOwned>(&self, name: &str, fehlt: T) -> Buchergebnis<T> {
        let datei = self.ordner.join(name);
        match fs::read(&datei) {
            Ok(inhalt) => serde_json::from_slice(&inhalt).map_err(|e| Buchfehler::Datei(format!("„{}“ ist unlesbar ({e}).", datei.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(fehlt),
            Err(e) => Err(e.into()),
        }
    }

    /// Das Buch, wie es wirklich steht: ohne die, die nur noch zu laufen scheinen.
    pub(super) fn lies_buch(&self) -> Buchergebnis<Buch> {
        let mut buch = self.lies("kosten.json", Buch::default())?;
        for e in buch.eintraege.iter_mut().filter(|e| e.ausgang == Ausgang::Laeuft) {
            if !self.laeuft_wirklich(&e.id) {
                e.geht_verloren();
            }
        }
        Ok(buch)
    }

    fn laufdatei(&self, id: &str) -> PathBuf {
        self.ordner.join(format!("{LAEUFT}{id}"))
    }

    /// Ob diese oder eine andere App den Auftrag noch hält. Lässt sich das
    /// nicht klären, läuft er: Dann belegt er höchstens einen Platz zu lang.
    fn laeuft_wirklich(&self, id: &str) -> bool {
        if LAUFEND.lock().unwrap_or_else(|e| e.into_inner()).contains_key(id) {
            return true;
        }
        match File::open(self.laufdatei(id)) {
            Ok(datei) => datei.try_lock().is_err(),
            Err(e) => e.kind() != ErrorKind::NotFound,
        }
    }

    /// Hält den Auftrag fest, bis er endet oder die App.
    fn halte(&self, id: &str) -> Buchergebnis<()> {
        let datei = platte::erstelle(self.laufdatei(id))?;
        datei.try_lock().map_err(|e| match e {
            TryLockError::Error(e) => e,
            TryLockError::WouldBlock => ErrorKind::WouldBlock.into(),
        })?;
        LAUFEND.lock().unwrap_or_else(|e| e.into_inner()).insert(id.to_owned(), datei);
        Ok(())
    }

    fn lasse_los(&self, id: &str) {
        let datei = LAUFEND.lock().unwrap_or_else(|e| e.into_inner()).remove(id);
        if datei.is_some() {
            drop(datei);
            let _ = platte::remove_file(self.laufdatei(id));
        }
    }

    pub(super) fn schreibe_buch(&self, buch: &Buch) -> Buchergebnis<()> {
        self.schreibe("kosten.json", buch)
    }

    pub(super) fn schreibe<T: Serialize>(&self, name: &str, inhalt: &T) -> Buchergebnis<()> {
        ablage::schreibe_atomar(&self.ordner.join(name), &serde_json::to_vec_pretty(inhalt).expect("immer schreibbar")).map_err(|e| Buchfehler::Datei(e.to_string()))
    }

    fn lies_limits(&self) -> Buchergebnis<Limits> {
        let l = self.lies("limits.json", Limits { monat: self.voreingestellt, auftrag: HOECHSTES_AUFTRAGSLIMIT })?;
        Ok(Limits { monat: l.monat.min(self.obergrenze), auftrag: l.auftrag.min(HOECHSTES_AUFTRAGSLIMIT) })
    }

    pub fn setze_limits(&self, limits: Limits) -> Buchergebnis<()> {
        if limits.monat > self.obergrenze || limits.auftrag > HOECHSTES_AUFTRAGSLIMIT {
            return Err(Buchfehler::Datei(format!("Mehr als {} im Monat und {} je Auftrag geht nicht.", in_dollar(self.obergrenze), in_dollar(HOECHSTES_AUFTRAGSLIMIT))));
        }
        self.allein(|| self.schreibe("limits.json", &limits))
    }

    /// Beim Start der App: Was noch als laufend dasteht und keine andere App
    /// hält, hat ein Absturz hinterlassen.
    pub fn raeume_auf(&self) -> Buchergebnis<()> {
        vergiss_abgleich(self);
        if !self.gibt_es() {
            return Ok(());
        }
        self.allein(|| {
            let laeuft = |b: &Buch| b.eintraege.iter().filter(|e| e.ausgang == Ausgang::Laeuft).map(|e| e.id.clone()).collect::<Vec<_>>();
            let vorher = laeuft(&self.lies("kosten.json", Buch::default())?);
            // Eine App, die gerade startet, hat selbst noch nichts laufen.
            for id in &vorher {
                self.lasse_los(id);
            }
            let buch = self.lies_buch()?;
            let noch = laeuft(&buch);
            if noch != vorher {
                self.schreibe_buch(&buch)?;
            }
            // Angelegt werden diese Dateien nur, während jemand das Buch hat.
            for datei in fs::read_dir(&self.ordner)?.flatten() {
                let name = datei.file_name().to_string_lossy().into_owned();
                if name.strip_prefix(LAEUFT).is_some_and(|id| !noch.iter().any(|n| n == id)) {
                    let _ = platte::remove_file(datei.path());
                }
            }
            Ok(())
        })
    }

    pub fn uebersicht(&self, jetzt: Timestamp) -> Buchergebnis<Uebersicht> {
        self.allein(|| {
            let limits = self.lies_limits()?;
            let buch = self.lies_buch()?;
            let mut eintraege: Vec<Eintrag> = buch.eintraege.into_iter().filter(|e| monat(e.wann) == monat(jetzt)).collect();
            eintraege.reverse();
            let summe = |laeuft: bool| eintraege.iter().filter(|e| (e.ausgang == Ausgang::Laeuft) == laeuft).map(|e| e.kosten).sum::<Betrag>();
            let (verbraucht, reserviert) = (summe(false), summe(true));
            Ok(Uebersicht {
                limits,
                verbraucht,
                reserviert,
                frei: limits.monat.saturating_sub(verbraucht + reserviert),
                hinweis: hinweis(limits.monat, verbraucht),
                eintraege,
            })
        })
    }

    pub fn uebersicht_jetzt(&self) -> Buchergebnis<Uebersicht> {
        self.uebersicht(self.jetzt())
    }

    /// Was unter `deckel` für diesen Zweck noch frei ist, über alle Monate.
    pub fn frei_fuer(&self, zweck: &str, deckel: Betrag) -> Buchergebnis<Betrag> {
        self.allein(|| Ok(self.lies_buch()?.frei_fuer(self.jetzt(), zweck, deckel)))
    }

    /// Was in diesem Monat für diesen Zweck gebucht ist.
    pub fn im_monat(&self, zweck: &str) -> Buchergebnis<Betrag> {
        self.allein(|| Ok(self.lies_buch()?.im_monat(self.jetzt(), zweck)))
    }

    /// Das Buch, wenn ein Auftrag zu diesem Preis jetzt beginnen dürfte.
    fn lies_fuer(&self, jetzt: Timestamp, zweck: &str, hoechstens: Betrag, deckel: Option<Betrag>) -> Buchergebnis<Buch> {
        let limits = self.lies_limits()?;
        let buch = self.lies_buch()?;
        if hoechstens > limits.auftrag {
            return Err(Buchfehler::Limit(Limitgrund::Auftrag { hoechstens, limit: limits.auftrag }));
        }
        // Die Reaktionen der Figuren belegen keinen Platz und warten auf keinen.
        let auftrag = |z: &str| z != reaktionen::ZWECK;
        if auftrag(zweck) && buch.eintraege.iter().filter(|e| e.ausgang == Ausgang::Laeuft && auftrag(&e.zweck)).count() >= GLEICHZEITIG {
            return Err(Buchfehler::Limit(Limitgrund::Gleichzeitig));
        }
        let belegt: Betrag = buch.eintraege.iter().filter(|e| monat(e.wann) == monat(jetzt)).map(|e| e.kosten).sum();
        let frei = limits.monat.saturating_sub(belegt);
        if hoechstens > frei {
            return Err(Buchfehler::Limit(Limitgrund::Monat { hoechstens, frei }));
        }
        if let Some(frei) = deckel.map(|d| buch.frei_fuer(jetzt, zweck, d)).filter(|frei| hoechstens > *frei) {
            return Err(Buchfehler::Limit(Limitgrund::Zweck { hoechstens, frei }));
        }
        Ok(buch)
    }

    /// Prüft dasselbe wie [`Kostenbuch::reserviere`], hält aber nichts fest.
    pub fn pruefe(&self, jetzt: Timestamp, zweck: &str, hoechstens: Betrag, deckel: Option<Betrag>) -> Buchergebnis<()> {
        self.allein(|| self.lies_fuer(jetzt, zweck, hoechstens, deckel).map(drop))
    }

    /// Prüft jedes Limit und hält den Höchstpreis fest. Erst danach darf
    /// etwas hinausgehen. `deckel` begrenzt alles mit demselben Zweck.
    pub fn reserviere(&self, jetzt: Timestamp, zweck: &str, modell: &str, hoechstens: Betrag, deckel: Option<Betrag>) -> Buchergebnis<Reservierung> {
        self.allein(|| {
            let mut buch = self.lies_fuer(jetzt, zweck, hoechstens, deckel)?;
            let id = Kennung::neu().als_str().to_owned();
            let server = self.gemeinsam.then_some(Serverstand::Gefragt);
            buch.eintraege.push(Eintrag { id: id.clone(), wann: jetzt, zweck: zweck.into(), modell: modell.into(), ausgang: Ausgang::Laeuft, hoechstens, kosten: hoechstens, akte: self.akte.clone(), server, server_am: None });
            if let Err(e) = self.halte(&id).and_then(|()| self.schreibe_buch(&buch)) {
                self.lasse_los(&id);
                return Err(e);
            }
            Ok(Reservierung { buch: self.clone(), id, offen: true })
        })
    }

    fn schliesse_ab(&self, id: &str, ende: impl FnOnce(&mut Eintrag)) -> Buchergebnis<()> {
        self.allein(|| {
            let mut buch = self.lies_buch()?;
            let e = buch.eintraege.iter_mut().find(|e| e.id == id).ok_or_else(|| Buchfehler::Datei("Der Auftrag fehlt im Kostenbuch.".into()))?;
            ende(e);
            self.schreibe_buch(&buch)
        })
    }

    /// Der Server hat zugesagt. Kehrt erst zurück, wenn das sicher auf der
    /// Platte steht: Danach geht der Auftrag hinaus, und nach einem Absturz
    /// muss der Höchstpreis zählen.
    fn sage_zu(&self, id: &str, am: Timestamp) -> Buchergebnis<()> {
        self.allein(|| {
            let mut buch = self.lies_buch()?;
            let e = buch.eintraege.iter_mut().find(|e| e.id == id && e.ausgang == Ausgang::Laeuft && e.server.is_some()).ok_or_else(|| Buchfehler::Datei("Der Auftrag fehlt im Kostenbuch.".into()))?;
            (e.server, e.server_am) = (Some(Serverstand::Zugesagt), Some(am));
            self.schreibe_buch(&buch)?;
            Ok(platte::sichere(self.ordner.join("kosten.json"))?)
        })
    }
}

/// Ein laufender Auftrag im Buch. Geht er verloren, ohne abgeschlossen zu
/// sein, zählt der Höchstpreis, vor der Zusage des Servers nichts. Lässt sich
/// das Ende nicht eintragen, bleibt er offen und der Versuch lässt sich
/// wiederholen.
#[derive(Debug)]
pub struct Reservierung {
    buch: Kostenbuch,
    id: String,
    offen: bool,
}

impl Reservierung {
    pub(super) fn id(&self) -> &str {
        &self.id
    }

    /// Der Server zählt den Auftrag mit, seit `am` nach seiner Uhr. Erst
    /// danach darf er hinaus.
    pub fn sage_zu(&mut self, am: Timestamp) -> Buchergebnis<()> {
        self.buch.sage_zu(&self.id, am)
    }

    /// Ob sicher nichts zählt, auch wenn sich sein Ende nicht eintragen lässt.
    /// Im Zweifel nein.
    pub(super) fn ist_kostenlos(&self) -> bool {
        self.buch.allein(|| Ok(self.buch.lies_buch()?.eintraege.iter().any(|e| e.id == self.id && e.server == Some(Serverstand::Gefragt)))).unwrap_or(false)
    }

    /// Der Auftrag ist beantwortet und hat so viel gekostet.
    pub fn fertig(&mut self, kosten: Betrag) -> Buchergebnis<()> {
        self.schliesse(Ausgang::Fertig, kosten)
    }

    /// Der Auftrag wurde sicher nicht ausgeführt.
    pub fn frei(&mut self) -> Buchergebnis<()> {
        self.schliesse(Ausgang::Gescheitert, 0)
    }

    fn schliesse(&mut self, ausgang: Ausgang, kosten: Betrag) -> Buchergebnis<()> {
        self.buch.schliesse_ab(&self.id, |e| (e.ausgang, e.kosten) = (ausgang, kosten))?;
        self.offen = false;
        Ok(())
    }
}

impl Drop for Reservierung {
    fn drop(&mut self) {
        // Gelingt das nicht, gilt er trotzdem als verloren, sobald ihn
        // niemand mehr hält.
        if self.offen {
            let _ = self.buch.schliesse_ab(&self.id, Eintrag::geht_verloren);
        }
        self.buch.lasse_los(&self.id);
    }
}

#[cfg(test)]
mod tests {
    use super::super::messung::{DECKEL, ZWECK};
    use super::super::preise::CENT;
    use super::*;

    #[test]
    fn jede_fassung_hat_ihre_obergrenze() {
        let (tmp, jetzt) = (tempfile::tempdir().unwrap(), Timestamp::now());
        let (test, app) = (Kostenbuch::neu(&tmp.path().join("test")), Kostenbuch::der_app(&tmp.path().join("app")));
        let monat = |b: &Kostenbuch| b.uebersicht(jetzt).unwrap().limits.monat;
        assert_eq!((monat(&test), monat(&app)), (10 * DOLLAR, 70 * DOLLAR), "voreingestellt");
        for (buch, grenze) in [(&test, 20 * DOLLAR), (&app, 70 * DOLLAR)] {
            assert_eq!(buch.hoechstes_monatslimit(), grenze);
            buch.setze_limits(Limits { monat: grenze, auftrag: DOLLAR }).unwrap();
            for zu_viel in [Limits { monat: grenze + 1, auftrag: DOLLAR }, Limits { monat: DOLLAR, auftrag: DOLLAR + 1 }] {
                let Err(Buchfehler::Datei(grund)) = buch.setze_limits(zu_viel) else { panic!("{zu_viel:?}") };
                assert!(grund.contains(&in_dollar(grenze)) && !grund.contains("Testversion"), "{grund}");
            }
            assert_eq!(monat(buch), grenze, "Abgelehntes ändert nichts");
            // Ein Auftrag für eine Akte rechnet mit derselben Grenze.
            assert_eq!(monat(&buch.clone().fuer(&Kennung::neu())), grenze);
        }
        // Auch von Hand eingetragen geht es nicht höher.
        let von_hand = Limits { monat: 500 * DOLLAR, auftrag: 50 * DOLLAR };
        app.schreibe("limits.json", &von_hand).unwrap();
        assert_eq!(app.uebersicht(jetzt).unwrap().limits, Limits { monat: 70 * DOLLAR, auftrag: DOLLAR });
        // Im Monat ist bei 70 $ Schluss, je Auftrag bei 1 $.
        for _ in 0..70 {
            app.reserviere(jetzt, "x", "claude-opus-5-6", DOLLAR, None).unwrap().fertig(DOLLAR).unwrap();
        }
        assert!(matches!(app.reserviere(jetzt, "x", "claude-opus-5-6", 1, None), Err(Buchfehler::Limit(Limitgrund::Monat { frei: 0, .. }))));
        assert!(matches!(app.reserviere(jetzt, "x", "claude-opus-5-6", DOLLAR + 1, None), Err(Buchfehler::Limit(Limitgrund::Auftrag { .. }))));
    }

    #[test]
    fn messungen_teilen_sich_drei_dollar() {
        let tmp = tempfile::tempdir().unwrap();
        let buch = Kostenbuch::neu(tmp.path());
        let nimm = |wann: &str, betrag| buch.reserviere(wann.parse().unwrap(), ZWECK, "claude-sonnet-5-6", betrag, Some(DECKEL));
        // Über zwei Monate: Der Deckel beginnt nicht neu, ein Abbruch zählt voll.
        nimm("2026-12-22T12:00:00Z", DOLLAR).unwrap().fertig(90 * CENT).unwrap();
        drop(nimm("2026-12-31T12:00:00Z", DOLLAR).unwrap());
        nimm("2027-01-02T12:00:00Z", DOLLAR).unwrap().fertig(DOLLAR).unwrap();
        assert_eq!(buch.frei_fuer(ZWECK, DECKEL).unwrap(), 10 * CENT);
        let Err(Buchfehler::Limit(grund)) = nimm("2027-01-03T12:00:00Z", 11 * CENT) else { panic!("der Deckel hält nicht") };
        assert_eq!(grund, Limitgrund::Zweck { hoechstens: 11 * CENT, frei: 10 * CENT });
        assert_eq!(grund.to_string(), "Nicht gestartet: Die Messung könnte bis zu 0,11 $ kosten. Für Messungen sind noch 0,10 $ von 3,00 $ frei.");
        nimm("2027-01-03T12:00:00Z", 10 * CENT).unwrap().frei().unwrap();
        // Andere Aufträge berührt der Deckel nicht.
        buch.reserviere("2027-01-03T12:00:00Z".parse().unwrap(), "profil:wiki-lektor", "claude-sonnet-5-6", DOLLAR, None).unwrap().frei().unwrap();
        assert_eq!(buch.frei_fuer(ZWECK, DECKEL).unwrap(), 10 * CENT);
    }
}
