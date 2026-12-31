//! Die Künstliche Intelligenz (0.5.0, ab Schritt 2): die feste Stelle, an der
//! ein Anbieter angeschlossen ist.
//!
//! Der Rest der App kennt nur [`Auftrag`], [`Antwort`] und [`Anbieter`]. Wer
//! dahinter antwortet, ist austauschbar: Claude (`claude`, die Verbindung
//! dazu steckt in der Hülle) oder ein nachgestellter Anbieter (`probe`), der
//! nichts kostet und jeden Fehler auf Wunsch zeigt.
//!
//! Gesendet wird nur über [`ablauf::fuehre_aus`]. Dort wird vorher gezählt,
//! der Höchstpreis reserviert und das Limit geprüft.

pub mod ablauf;
pub mod akte;
pub mod annahme;
pub mod auswertung;
pub mod bildangaben;
pub mod blickwinkel;
pub mod claude;
pub mod entscheidungen;
pub mod figurdatei;
pub mod formen;
pub mod geraet;
pub mod gespraech;
pub mod kosten;
pub mod lauf;
pub mod material;
pub mod messung;
pub mod ordner;
pub mod plan;
pub mod preise;
pub mod probe;
pub mod profile;
pub mod pruefstand;
pub mod reaktionen;
pub mod schutz;
pub mod verwandte;
pub mod vorlagen;
pub mod zaehler;

use std::fmt;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde::Serialize;
use zeroize::Zeroizing;

/// Was die KI tun soll. Enthält nichts, was nur ein Anbieter versteht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auftrag {
    pub modell: String,
    /// Die Regeln der App, nie Text aus der Welt.
    pub anweisung: String,
    /// Der eigentliche Auftrag, hinter dem Material.
    pub text: String,
    /// Aus der Welt. Gilt immer als ungeprüft.
    pub material: Vec<Material>,
    pub bilder: Vec<Bild>,
    pub form: Option<Form>,
    pub gruendlichkeit: Gruendlichkeit,
    /// So lang darf die Antwort höchstens werden, samt Nachdenken, in Token.
    pub laengste_antwort: u64,
    /// Gleich danach fragt jemand noch einmal zu demselben Material: Claude soll
    /// es kurz behalten. Das erste Mal kostet etwas mehr, jedes weitere viel weniger.
    pub merken: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gruendlichkeit {
    Niedrig,
    Mittel,
}

/// Ein Artikel oder eine Entscheidung, so wie sie hinausgeht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Material {
    pub art: Materialart,
    pub kennung: String,
    pub titel: String,
    pub geprueft: bool,
    pub angaben: Vec<String>,
    pub absaetze: Vec<Materialabsatz>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Materialart {
    Artikel,
    Entscheidung,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Materialabsatz {
    pub nr: u32,
    /// Fehlt ganz, wenn der Auftrag nur Offenes sieht.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geheim: Option<bool>,
    pub text: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Bild {
    pub name: String,
    /// Der Medientyp, etwa „image/png“.
    pub art: &'static str,
    pub daten: Vec<u8>,
    pub breite: u32,
    pub hoehe: u32,
}

/// Ohne die Bytes: Die gehören in keine Fehlersuche.
impl fmt::Debug for Bild {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bild({}, {}, {}x{}, {} Byte)", self.name, self.art, self.breite, self.hoehe, self.daten.len())
    }
}

/// Die verlangte Form der Antwort.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub name: &'static str,
    pub schema: serde_json::Value,
}

/// Was ein Auftrag wirklich verbraucht hat, in Token.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Verbrauch {
    pub eingabe: u64,
    pub zwischenspeicher_geschrieben: u64,
    pub zwischenspeicher_gelesen: u64,
    pub ausgabe: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Ende {
    Fertig,
    /// Die längste erlaubte Antwort war erreicht.
    Abgeschnitten,
    /// Der Anbieter wollte nicht antworten.
    Abgelehnt,
    /// Die Antwort hat nicht die verlangte Form.
    FormVerfehlt,
    /// Ein Ende, das die App nicht kennt.
    Unerwartet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Antwort {
    pub text: String,
    pub ende: Ende,
    /// Welches Modell geantwortet hat.
    pub modell: String,
    /// Was der Anbieter zum Ende sagt, wenn es kein gewöhnliches ist.
    pub grund: Option<String>,
    pub verbrauch: Verbrauch,
}

/// Was dazu gesagt wird, wenn das Kostenbuch den wirklichen Preis nicht nimmt.
const UNGEBUCHT: &str = "Die Kosten ließen sich nicht festhalten, vorsichtshalber zählt der Höchstpreis.";
const VORHER_ABGEBROCHEN: &str = "Abgebrochen, bevor Claude den Auftrag bearbeitet hat.";

/// Wie der Bereich in der Claude Console heißt, zu dem der Schlüssel gehört.
/// Einen Zwischenstand („-test“) gibt es nur als Testversion, dafür sorgen
/// `build.rs` und `sperre_ein` in der Hülle.
fn bereich_in_der_console(version: &str) -> &'static str {
    if version.contains("-test") { "Kaiserreich Testversion" } else { "Kaiserreich" }
}

/// Warum es nicht ging, so getrennt, dass die Meldung den richtigen Rat gibt.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Kifehler {
    #[error("Es ist noch kein Schlüssel eingetragen.")]
    KeinSchluessel,
    #[error("Der Schlüssel gilt nicht. Er ist falsch eingetragen, gelöscht oder abgelaufen. Lege in der Claude Console einen neuen an und trage ihn in den Einstellungen unter „KI“ ein.")]
    SchluesselUngueltig,
    #[error("Der Schlüssel gilt für die ganze Organisation und nicht für einen Bereich. Lege in der Claude Console einen neuen an und wähle bei „Scope“ den Bereich „{}“.", bereich_in_der_console(crate::APP_VERSION))]
    SchluesselOhneBereich,
    #[error("Der Schlüssel darf das nicht. Prüfe in der Claude Console, zu welchem Bereich er gehört.")]
    KeinZugriff,
    #[error("Claude ist nicht erreichbar. Prüfe deine Internetverbindung.")]
    KeinInternet,
    #[error("Das Guthaben bei Anthropic ist aufgebraucht oder es fehlt eine Zahlungsangabe.")]
    GuthabenLeer,
    #[error("{0}")]
    LimitDerApp(kosten::Limitgrund),
    #[error("Dein Ausgabenlimit bei Anthropic ist erreicht. Es ist nicht das der App: Du änderst es in der Claude Console unter „Spend limits“, für den Bereich „{}“ bei „Workspace limits“.", bereich_in_der_console(crate::APP_VERSION))]
    LimitBeiAnthropic,
    #[error("Claude ist gerade überlastet. Versuche es in ein paar Minuten noch einmal.")]
    Ueberlastet {
        /// Wie lange der Anbieter warten lassen will.
        warten: Option<Duration>,
        /// Ob ein neuer Versuch überhaupt etwas bringt.
        nochmal: bool,
    },
    #[error("Das Modell „{0}“ gibt es für diesen Schlüssel nicht.")]
    ModellUnbekannt(String),
    /// Der Auftrag ging hinaus, die Antwort kam nicht an. Er kann gekostet haben.
    #[error("Die Verbindung ist abgerissen, bevor die Antwort da war. Vorsichtshalber zählt der Höchstpreis.")]
    Abgerissen,
    #[error("Claude hat den Auftrag nicht angenommen: {0}")]
    Unklar(String),
    /// Der gemeinsame Zähler auf dem Server zählt nicht mit. Dann geht nichts hinaus.
    #[error("{0}")]
    Zaehler(zaehler::Zaehlerfehler),
    /// Das Kostenbuch ließ sich nicht führen. Ohne Buch wird nicht gesendet.
    #[error("Die Kosten lassen sich gerade nicht festhalten, deshalb startet kein Auftrag: {0}")]
    Kostenbuch(String),
    /// Der Auftrag scheiterte, und auch das ließ sich nicht ins Buch schreiben.
    #[error("{} {UNGEBUCHT}", if matches!(**.0, Kifehler::Abgebrochen { unterwegs: false }) { VORHER_ABGEBROCHEN.into() } else { .0.to_string() })]
    Ungebucht(Box<Kifehler>),
    /// Ob der Text schon zum Zählen bei Claude war, weiß nur, wer den Auftrag
    /// begleitet hat (`lauf.rs`). Hier steht deshalb nichts davon.
    #[error("{}", if *unterwegs { "Abgebrochen. Der Auftrag war schon bei Claude, deshalb zählt vorsichtshalber der Höchstpreis.".into() } else { format!("{VORHER_ABGEBROCHEN} Das kostet nichts.") })]
    Abgebrochen { unterwegs: bool },
    #[error("Der Auftrag ist zu groß für Claude. Nimm weniger verwandte Artikel und starte neu.")]
    ZuGross,
    #[error("Der Auftrag wäre teurer als angezeigt (bis zu {} statt {}) und ist deshalb nicht gestartet. Sieh dir die Vorschau noch einmal an, sie rechnet jetzt mit dem, was Claude gezählt hat. Claude hat den Text nur gezählt, nicht bearbeitet.", preise::in_dollar(*hoechstens), preise::in_dollar(*zugesagt))]
    TeurerAlsZugesagt { hoechstens: preise::Betrag, zugesagt: preise::Betrag },
    /// Eigener Fall, damit die Oberfläche den Ausweg gleich anbieten kann.
    #[error("Die Datei mit den Bildangaben ist beschädigt. Auf der Seite „KI-Bildangaben“ kannst du sie beiseitelegen und neu anfangen.")]
    BildangabenBeschaedigt,
    /// Die App selbst nimmt den Auftrag oder die Änderung nicht an.
    #[error("{0}")]
    Abgewiesen(String),
}

/// Kurz für `Fehler::Ki(Kifehler::Abgewiesen(…))`.
pub(crate) fn abgewiesen(grund: impl Into<String>) -> crate::Fehler {
    Kifehler::Abgewiesen(grund.into()).into()
}

impl Kifehler {
    /// Kurzer Name für Protokoll und Oberfläche.
    pub fn art(&self) -> &'static str {
        match self {
            Kifehler::KeinSchluessel => "kein_schluessel",
            Kifehler::SchluesselUngueltig => "schluessel_ungueltig",
            Kifehler::SchluesselOhneBereich => "schluessel_ohne_bereich",
            Kifehler::KeinZugriff => "kein_zugriff",
            Kifehler::KeinInternet => "kein_internet",
            Kifehler::GuthabenLeer => "guthaben_leer",
            Kifehler::LimitDerApp(_) => "limit_der_app",
            Kifehler::LimitBeiAnthropic => "limit_bei_anthropic",
            Kifehler::Ueberlastet { .. } => "ueberlastet",
            Kifehler::ModellUnbekannt(_) => "modell_unbekannt",
            Kifehler::Abgerissen => "abgerissen",
            Kifehler::Unklar(_) => "unklar",
            Kifehler::Zaehler(_) => "zaehler",
            Kifehler::Kostenbuch(_) => "kostenbuch",
            Kifehler::Ungebucht(f) => f.art(),
            Kifehler::Abgebrochen { .. } => "abgebrochen",
            Kifehler::ZuGross => "zu_gross",
            Kifehler::TeurerAlsZugesagt { .. } => "teurer_als_zugesagt",
            Kifehler::BildangabenBeschaedigt => "bildangaben_beschaedigt",
            Kifehler::Abgewiesen(_) => "abgewiesen",
        }
    }

    /// Woran der Auftrag scheiterte, egal ob das im Kostenbuch steht.
    pub fn ursache(&self) -> &Kifehler {
        if let Kifehler::Ungebucht(f) = self { f } else { self }
    }
}

/// Wer die Aufträge beantwortet.
pub trait Anbieter: Sync {
    /// Welche Modelle der Zugang nutzen darf. Kostet nichts.
    fn modelle(&self) -> Result<Vec<String>, Kifehler>;
    /// Wie viele Token der Auftrag ungefähr lang ist. Kostet nichts.
    fn zaehle(&self, auftrag: &Auftrag) -> Result<u64, Kifehler>;
    /// Sendet den Auftrag. Das kostet. Wird `abbruch` unterwegs wahr, endet
    /// das Warten mit [`Kifehler::Abgebrochen`].
    fn sende(&self, auftrag: &Auftrag, abbruch: &AtomicBool) -> Result<Antwort, Kifehler>;
}

/// So beginnt alles, womit man sich bei Anthropic ausweist.
const ANFANG: &str = "sk-ant-";

/// Die Zeichen, die hinter „Bearer“ stehen dürfen.
fn gehoert_dazu(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-_.~+/=".contains(c)
}

/// Ersetzt alles, was wie ein Schlüssel aussieht, egal welcher Art. Geht über
/// jeden Text, der in einem Bericht oder Protokoll landet.
pub fn schwaerze(text: &str) -> String {
    let mut stuecke = text.split(ANFANG);
    let mut aus = stuecke.next().unwrap_or_default().to_owned();
    for stueck in stuecke {
        aus.push_str("(Schlüssel entfernt)");
        aus.push_str(stueck.trim_start_matches(gehoert_dazu));
    }
    aus
}

/// Der Schlüssel zu Claude. Er zeigt sich nirgends: nicht beim Ausgeben zur
/// Fehlersuche und nicht beim Speichern. Der Speicher wird danach geleert.
#[derive(Clone)]
pub struct Schluessel(Zeroizing<String>);

impl fmt::Debug for Schluessel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Schluessel(…)")
    }
}

impl Schluessel {
    /// Nimmt jede Art an, mit der man Claude fragen darf: persönliche, die
    /// eines Dienstkontos und die alten eines Bereichs. Ihre Anfänge legt
    /// Anthropic nirgends fest, deshalb zählt nur der gemeinsame. Ob ein
    /// Schlüssel wirklich gilt, sagt erst „Verbindung prüfen“.
    pub fn neu(eingabe: &str) -> Result<Self, &'static str> {
        let s = eingabe.trim();
        if s.is_empty() {
            return Err("Füge erst den Schlüssel ein.");
        }
        if s.starts_with("sk-ant-admin") {
            return Err("Das ist ein Verwaltungsschlüssel. Er darf zu viel. Lege in der Claude Console einen gewöhnlichen API-Schlüssel an.");
        }
        if ["sk-ant-oat", "sk-ant-ort"].iter().any(|a| s.starts_with(a)) {
            return Err("Das ist eine Anmeldung, die bald abläuft, und kein Schlüssel. Lege in der Claude Console einen API-Schlüssel an.");
        }
        if !s.starts_with(ANFANG) || !(30..=1000).contains(&s.len()) || !s.chars().all(gehoert_dazu) {
            return Err("Das sieht nicht nach einem Schlüssel für Claude aus. Er beginnt mit „sk-ant-“ und enthält keine Leerzeichen. Kopiere ihn ganz.");
        }
        Ok(Self(Zeroizing::new(s.to_owned())))
    }

    /// Die Zeile, mit der sich eine Anfrage ausweist.
    pub fn ausweis(&self) -> Zeroizing<String> {
        Zeroizing::new(format!("Bearer {}", *self.0))
    }

    /// Nur zum Verschließen.
    pub fn klartext(&self) -> &str {
        &self.0
    }

    /// Die letzten vier Zeichen, zum Wiedererkennen.
    pub fn ende(&self) -> &str {
        &self.0[self.0.len() - 4..]
    }
}

/// Die feste, harmlose Frage zum Ausprobieren. Aus der Welt steht nichts darin.
pub const TESTFRAGE: &str = "Antworte mit genau einem kurzen deutschen Satz: Wie viele Monate hat ein Jahr?";

/// Die Testfrage kostet höchstens etwa einen Cent, bei jedem Modell.
pub fn testfrage(modell: &str) -> Option<Auftrag> {
    let preis = preise::preis(modell, 0)?;
    let laengste_antwort = (9 * preise::CENT / 10 / preis.ausgabe).min(1000);
    Some(Auftrag {
        modell: modell.into(),
        anweisung: String::new(),
        text: TESTFRAGE.into(),
        material: Vec::new(),
        bilder: Vec::new(),
        form: None,
        gruendlichkeit: Gruendlichkeit::Niedrig,
        merken: false,
        laengste_antwort,
    })
}

#[cfg(test)]
mod tests;
