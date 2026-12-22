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
pub mod claude;
pub mod kosten;
pub mod preise;
pub mod probe;

use std::time::Duration;

use serde::Serialize;
use zeroize::Zeroizing;

/// Was die KI tun soll. Enthält nichts, was nur ein Anbieter versteht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auftrag {
    pub modell: String,
    pub text: String,
    /// So lang darf die Antwort höchstens werden, samt Nachdenken, in Token.
    pub laengste_antwort: u64,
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Antwort {
    pub text: String,
    pub ende: Ende,
    pub verbrauch: Verbrauch,
}

/// Warum es nicht ging, so getrennt, dass die Meldung den richtigen Rat gibt.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Kifehler {
    #[error("Es ist noch kein Schlüssel eingetragen.")]
    KeinSchluessel,
    #[error("Der Schlüssel gilt nicht. Er ist falsch eingetragen, gelöscht oder abgelaufen. Lege in der Claude Console einen neuen an und trage ihn hier ein.")]
    SchluesselUngueltig,
    #[error("Der Schlüssel gilt für die ganze Organisation und nicht für einen Bereich. Lege in der Claude Console einen neuen an und wähle bei „Scope“ den Bereich „Kaiserreich Testversion“.")]
    SchluesselOhneBereich,
    #[error("Der Schlüssel darf das nicht. Prüfe in der Claude Console, zu welchem Bereich er gehört.")]
    KeinZugriff,
    #[error("Claude ist nicht erreichbar. Prüfe deine Internetverbindung.")]
    KeinInternet,
    #[error("Das Guthaben bei Anthropic ist aufgebraucht oder es fehlt eine Zahlungsangabe.")]
    GuthabenLeer,
    #[error("{0}")]
    LimitDerApp(kosten::Limitgrund),
    #[error("Dein Ausgabenlimit bei Anthropic ist erreicht. Du änderst es in der Claude Console.")]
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
    /// Das Kostenbuch ließ sich nicht führen. Ohne Buch wird nicht gesendet.
    #[error("Die Kosten lassen sich gerade nicht festhalten, deshalb wird nichts gesendet: {0}")]
    Kostenbuch(String),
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
            Kifehler::Kostenbuch(_) => "kostenbuch",
        }
    }
}

/// Wer die Aufträge beantwortet.
pub trait Anbieter: Sync {
    /// Welche Modelle der Zugang nutzen darf. Kostet nichts.
    fn modelle(&self) -> Result<Vec<String>, Kifehler>;
    /// Wie viele Token der Auftrag ungefähr lang ist. Kostet nichts.
    fn zaehle(&self, auftrag: &Auftrag) -> Result<u64, Kifehler>;
    /// Sendet den Auftrag. Das kostet.
    fn sende(&self, auftrag: &Auftrag) -> Result<Antwort, Kifehler>;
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

impl std::fmt::Debug for Schluessel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
    Some(Auftrag { modell: modell.into(), text: TESTFRAGE.into(), laengste_antwort })
}

#[cfg(test)]
mod tests;
