//! Friedhöfe, Tafel der Lebenden und Profile der Spieler (0.6.13).
//!
//! ```text
//! spielerwelt/spielerwelt.json          Gräber und Bilderlisten, nur die Spielleitung schreibt
//! spielerwelt/bild-<Kennung>.jpg        Bilder von Gräbern ohne Bogen, Steine und Szenen
//! charakterarchiv/<Bogen>/<Kennung>.json  feste Fassungen
//! charakterarchiv/<Bogen>/bild-….jpg      ihre Bilder
//! ```
//!
//! **Eine Akte** hält einen Charakter fest, auch einen aus der Zeit vor der
//! App: ohne Bogen, und sogar von jemandem ohne Konto. Ist er gefallen, steht
//! sein Stein an einem festen Platz auf dem Friedhof seines Spielers; lebt er,
//! steht er auf dessen Tafel. Akten ohne Konto sieht nur die Spielleitung.
//!
//! **Eine feste Fassung** hält einen Bogen mit allen fertigen Zahlen und den
//! benutzten Regeln fest und rechnet nie neu. Sie hat zwei Teile: den ganzen
//! für die Spielleitung und den, den der Besitzer an diesem Tag sah.
//!
//! **Was ein Spieler selbst bestimmt**, steht an seinen Bögen und reist mit
//! ihnen: die Blume am Bogen (`blume`), sein Profil an einem eigenen Bogen
//! der Art `profil`.
//!
//! **Verborgenes.** Jeder Betrachter bekommt seine eigene [`Weltsicht`].
//! Einen Artikel, den er nicht sehen darf, gibt es darin nicht.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ablage;
use crate::bogen::{Bogen, Bogenordner, Ersetzt, Profilangabe, Schreiber, Vereinbar, Vermerk, Weitere, gib_kennungen, kannte, leer, mache_eindeutig, schreibe_verschluesselt, vereine, vermerke};
use crate::bogenreise::{fuer_spieler, kennungen_in, mit_sicht, regeln_fuer};
use crate::datenordner::{ARBEITSBEREICH_DATEI, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kampagne::{self, Kampagnenordner, Person, Werkzeug};
use crate::kennung::Kennung;
use crate::lebenslauf::Profilkampagne;
use crate::regelwerk::{Eintrag, Regelwerk};
use crate::spielserie::Spielserie;

pub const ORDNER: &str = "spielerwelt";
pub const DATEI: &str = "spielerwelt.json";
pub const ARCHIV: &str = "charakterarchiv";
const FORMAT: u32 = 1;
/// Es gibt nur eine, auf jedem Gerät dieselbe.
const KENNUNG: &str = "spielerwelt01";
pub const GEFALLEN: &str = "gefallen";
pub const RUHESTAND: &str = "ruhestand";
pub const LEBT: &str = "lebt";
pub const OFFEN: &str = "offen";
/// Die Art des Bogens, an dem ein Spieler sein Profil führt.
pub const PROFIL: &str = "profil";
const SPIELLEITUNG: &str = "spielleitung";
/// Davor steht am Profil die Kennung eines eigenen Charakters, dessen Bild er
/// zeigt (0.6.20). Dafür braucht er keine Freigabe.
const EIGEN: &str = "eigen-";
/// So viele Artikel pinnt ein Spieler höchstens an, so viele besondere Charaktere zeigt er.
pub const ANGEPINNT: usize = 3;
pub const BESONDERE: usize = 3;
/// Wofür ein Charakter besonders sein kann.
/// Dazu kommt [`EIGENE_KATEGORIE`] mit einem selbst gewählten Namen (0.6.27).
pub const BESONDERS: [&str; 9] =
    ["erster_charakter", "erster_tod", "liebling", "schmerzhaftester_tod", "letzter_charakter", "erste_kampagne", "hoechstes_level", "am_laengsten", "schoenster_moment"];
pub const EIGENE_KATEGORIE: &str = "eigen";
/// So viele Zeichen hat ihr Name höchstens, siehe `spielerwelt.svelte.ts`.
pub const LAENGSTE_KATEGORIE: usize = 30;

// ---------- Die Datei ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Verweis {
    #[serde(default)]
    pub id: String,
    /// Ein freier Name, etwa einer Kampagne aus der Zeit vor der App.
    #[serde(default, skip_serializing_if = "leer")]
    pub name: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Akte {
    #[serde(default)]
    pub id: String,
    /// Kennung des Kontos, auf dessen Friedhof es steht, oder die einer
    /// [`Spielerangabe`] ohne Konto.
    #[serde(default)]
    pub spieler: String,
    /// `gefallen`, `lebt`, `ruhestand` oder `offen`, wenn es niemand mehr weiß.
    #[serde(default)]
    pub stand: String,
    #[serde(default)]
    pub name: String,
    /// Bei einer Akte ohne Bogen, frei geschrieben.
    #[serde(default, skip_serializing_if = "leer")]
    pub volk: String,
    /// Wie es ausging, in Worten der Spielleitung. Nur sie liest es.
    #[serde(default, skip_serializing_if = "leer")]
    pub notiz: String,
    /// Bei einem Grab ohne Bogen eine Datei der Spielerwelt, sonst eine des Archivs.
    #[serde(default, skip_serializing_if = "leer")]
    pub bild: String,
    /// In der Spielwelt, frei geschrieben.
    #[serde(default, skip_serializing_if = "leer")]
    pub todestag: String,
    /// `<Welt>/<Artikel>`.
    #[serde(default, skip_serializing_if = "leer")]
    pub artikel: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub bogen: String,
    /// Die feste Fassung, die am Grab liegt.
    #[serde(default, skip_serializing_if = "leer")]
    pub fassung: String,
    /// Zu welchen Kampagnen er gehörte, für ihre späteren Friedhöfe.
    #[serde(default, skip_serializing_if = "leer")]
    pub kampagnen: Vec<Verweis>,
    /// Die Mitspieler seiner Kampagnen erfahren davon, seit diesem Zeitpunkt
    /// in Millisekunden. 0, wenn es still bleibt.
    #[serde(default, skip_serializing_if = "leer")]
    pub gemeldet: i64,
    /// Ein Einzelgrab mit eigener Gestaltung.
    #[serde(default, skip_serializing_if = "leer")]
    pub besonders: bool,
    /// Bleibt stehen, wenn das Grab nicht mehr besonders ist.
    #[serde(default, skip_serializing_if = "leer")]
    pub gedenken: Gedenken,
    /// Der Platz auf dem Friedhof, ab 1. Er ändert sich nie. 0 ohne Stein.
    #[serde(default)]
    pub nr: u32,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Was ein besonderes Grab erzählt (0.6.17): ein eigener Stein auf der Wiese
/// und eine Gedenkseite. Bilder sind Dateien der Spielerwelt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Gedenken {
    /// Erst dann sieht ein Spieler etwas davon.
    #[serde(default, skip_serializing_if = "leer")]
    pub frei: bool,
    /// Oben die Farben, unten im selben Bild die Deckung in Grau: JPEG kennt
    /// keine Durchsicht, und andere Dateien reisen nicht.
    #[serde(default, skip_serializing_if = "leer")]
    pub stein: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub szene: String,
    /// Wo Bildnis und Schrift auf dem Stein sitzen, in Tausendsteln: Mitte,
    /// Oberkante und Breite. 0 wie beim gewöhnlichen Stein.
    #[serde(default, skip_serializing_if = "leer")]
    pub mitte: u32,
    #[serde(default, skip_serializing_if = "leer")]
    pub oben: u32,
    #[serde(default, skip_serializing_if = "leer")]
    pub breite: u32,
    #[serde(default, skip_serializing_if = "leer")]
    pub zitate: Vec<Zitat>,
    #[serde(default, skip_serializing_if = "leer")]
    pub dinge: Vec<Ding>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Zitat {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub text: String,
    /// Von wem es ist.
    #[serde(default, skip_serializing_if = "leer")]
    pub quelle: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Etwas aus dem Leben, das auf der Gedenkseite steht.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ding {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub text: String,
    /// `<Welt>/<Artikel>`.
    #[serde(default, skip_serializing_if = "leer")]
    pub artikel: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Wann am Tisch gespielt wird (0.6.22). Mit dem Kalender der Spielwelt hat
/// das nichts zu tun.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Spieltermin {
    #[serde(default)]
    pub id: String,
    /// `JJJJ-MM-TT`, leer solange er offen ist.
    #[serde(default, skip_serializing_if = "leer")]
    pub datum: String,
    /// `HH:MM`, so wie es in Deutschland auf der Uhr steht. Ohne Umrechnung
    /// stimmt es auch nach dem Wechsel zwischen Sommer- und Winterzeit.
    #[serde(default, skip_serializing_if = "leer")]
    pub zeit: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub text: String,
    /// Kennung einer Kampagne.
    #[serde(default, skip_serializing_if = "leer")]
    pub kampagne: String,
    /// Die Konten, die dazugehören. Nur sie und die Spielleitung sehen ihn.
    #[serde(default, skip_serializing_if = "leer")]
    pub fuer: Vec<Verweis>,
    /// Nur an fertigen Abenden einer Serie: deren Kennung (0.6.27).
    #[serde(default, skip_serializing_if = "leer")]
    pub serie: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

impl Spieltermin {
    pub(crate) fn stimmt(&self) -> bool {
        let zwei = |t: &str, bis: u8| t.len() == 2 && t.bytes().all(|b| b.is_ascii_digit()) && t.parse::<u8>().is_ok_and(|n| n <= bis);
        let zeit = self.zeit.is_empty() || self.zeit.split_once(':').is_some_and(|(h, m)| zwei(h, 23) && zwei(m, 59));
        zeit && (self.datum.is_empty() || self.datum.len() == 10 && self.datum.parse::<jiff::civil::Date>().is_ok())
    }
}

/// Was die Spielleitung zu einem Spieler festlegt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Spielerangabe {
    /// Kennung des Kontos, bei einem früheren Spieler eine eigene.
    #[serde(default)]
    pub id: String,
    /// Nur bei jemandem ohne Konto: wie er heißt.
    #[serde(default, skip_serializing_if = "leer")]
    pub name: String,
    /// Bis 0.6.14: Artikel, aus deren Bildern er Profil- und Hintergrundbild
    /// wählt. Heute stehen sie in [`Spielerwelt::freigaben`].
    #[serde(default, skip_serializing_if = "leer")]
    pub bilder: Vec<Verweis>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Arten von Freigaben. Spätere, etwa Orden, kommen in dieselbe Liste.
pub const PROFILBILD: &str = "profilbild";
pub const BANNER: &str = "banner";
pub const HINTERGRUND: &str = "hintergrund";
/// Ein runder Rahmen um das Profilbild (0.6.27). Seine Datei ist wie ein
/// Grabstein aufgebaut: oben die Farben, darunter die Deckung.
pub const RAHMEN: &str = "rahmen";

/// Wo in einem Rahmen das Bild sitzt: Mitte und Durchmesser der Öffnung in
/// Tausendsteln seiner Breite, gemessen beim Dazulegen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Oeffnung {
    pub x: u32,
    pub y: u32,
    pub weite: u32,
}

impl Oeffnung {
    fn stimmt(self) -> bool {
        (200..=1000).contains(&self.weite) && self.x <= 1000 && self.y <= 2000
    }
}

/// Welcher Teil des Profilbilds im Kreis steht (0.6.27).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ausschnitt {
    /// Zu welchem Bild er gehört. Ein anderes übernimmt ihn nie. Steht nur da,
    /// solange das noch zu prüfen ist.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub datei: String,
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Ausschnitt {
    /// Liest `<Bild> <x> <y> <zoom>`.
    fn lies(text: &str) -> Option<Self> {
        let mut teile = text.split(' ');
        let datei = teile.next().filter(|d| !d.is_empty())?.to_string();
        let mut zahl = |von: f64, bis: f64| teile.next()?.parse::<f64>().ok().filter(|z| (von..=bis).contains(z));
        let aus = Self { datei, x: zahl(0.0, 100.0)?, y: zahl(0.0, 100.0)?, zoom: zahl(1.0, 4.0)? };
        teile.next().is_none().then_some(aus)
    }
}

/// Behält den Ausschnitt nur, wenn er zu einem dieser Namen des Bildes gehört.
fn behalte_ausschnitt(p: &mut Profilsicht, namen: &[&str]) {
    p.ausschnitt = p.ausschnitt.take().filter(|a| a.datei.is_empty() || namen.iter().any(|n| !n.is_empty() && *n == a.datei)).map(|a| Ausschnitt { datei: String::new(), ..a });
}

/// Etwas, das Spieler an ihrem Profil benutzen dürfen (0.6.15).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Freigabe {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub art: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub name: String,
    /// Bei einem Profilbild aus dem Wiki der Artikel, dessen Bild es ist:
    /// `<Welt>/<Artikel>`. Ein eigenes hat stattdessen eine Datei (0.6.16).
    #[serde(default, skip_serializing_if = "leer")]
    pub artikel: String,
    /// Eine Datei der Spielerwelt.
    #[serde(default, skip_serializing_if = "leer")]
    pub bild: String,
    /// Bei einem Rahmen der Name seines Sets und die Öffnung (0.6.27).
    #[serde(default, skip_serializing_if = "leer")]
    pub set: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub oeffnung: Option<Oeffnung>,
    /// Für alle Spieler, auch für solche, die erst später dazukommen.
    #[serde(default, skip_serializing_if = "leer")]
    pub alle: bool,
    /// Kennungen der Konten, die es außerdem benutzen dürfen.
    #[serde(default, skip_serializing_if = "leer")]
    pub fuer: Vec<Verweis>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

impl Freigabe {
    pub fn gilt(&self, konto: &str) -> bool {
        self.alle || self.fuer.iter().any(|v| v.id == konto)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spielerwelt {
    pub formatversion: u32,
    pub id: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub freigaben: Vec<Freigabe>,
    #[serde(default, skip_serializing_if = "leer")]
    pub akten: Vec<Akte>,
    #[serde(default, skip_serializing_if = "leer")]
    pub spieler: Vec<Spielerangabe>,
    /// Spieltermine (0.6.22).
    #[serde(default, skip_serializing_if = "leer")]
    pub termine: Vec<Spieltermin>,
    /// Spieltermine, die sich wiederholen (0.6.27).
    #[serde(default, skip_serializing_if = "leer")]
    pub serien: Vec<Spielserie>,
    /// Das Profil der Spielleitung (0.6.27), dieselben Angaben wie am
    /// Profilbogen eines Spielers.
    #[serde(default, skip_serializing_if = "leer")]
    pub leitung: Vec<Profilangabe>,
    #[serde(default, skip_serializing_if = "leer")]
    pub ersetzt: Vec<Ersetzt>,
    #[serde(default, skip_serializing_if = "leer")]
    pub buch: BTreeMap<String, Vermerk>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

impl Default for Spielerwelt {
    fn default() -> Self {
        Self { formatversion: FORMAT, id: KENNUNG.into(), freigaben: vec![], akten: vec![], spieler: vec![], termine: vec![], serien: vec![], leitung: vec![], ersetzt: vec![], buch: BTreeMap::new(), weitere: Default::default() }
    }
}

impl Vereinbar for Spielerwelt {
    const FORMAT: u32 = FORMAT;
    const DATEI: &'static str = DATEI;
    fn teile(&self) -> (u32, &str, &BTreeMap<String, Vermerk>, &Vec<Ersetzt>) {
        (self.formatversion, &self.id, &self.buch, &self.ersetzt)
    }
    fn verwaltung(&mut self) -> (&mut BTreeMap<String, Vermerk>, &mut Vec<Ersetzt>) {
        (&mut self.buch, &mut self.ersetzt)
    }
    /// Bis 0.6.14 stand an jedem Spieler eine Liste von Artikeln. Gibt es noch
    /// keine Freigaben, entstehen sie daraus, mit überall derselben Kennung.
    fn nach_dem_lesen(&mut self) {
        let alt: Vec<(String, String)> = self.spieler.iter_mut().flat_map(|s| std::mem::take(&mut s.bilder).into_iter().map(|v| (s.id.clone(), v.id)).collect::<Vec<_>>()).collect();
        self.spieler.retain(|s| !s.name.is_empty() || s.weitere != Weitere::default());
        // Einmal umgestellt, gelten nur noch die Freigaben, auch wenn die letzte entzogen ist.
        if !self.freigaben.is_empty() || self.buch.keys().any(|o| o.starts_with("freigaben")) {
            return;
        }
        for (konto, artikel) in alt.into_iter().filter(|(_, a)| !a.is_empty()) {
            let id = freigabe_fuer_artikel(&artikel);
            let i = self.freigaben.iter().position(|f| f.id == id).unwrap_or_else(|| {
                self.freigaben.push(Freigabe { id, art: PROFILBILD.into(), artikel, ..Default::default() });
                self.freigaben.len() - 1
            });
            if !self.freigaben[i].gilt(&konto) {
                self.freigaben[i].fuer.push(Verweis { id: konto, ..Default::default() });
            }
        }
    }
    /// In der Datei stehen die Listen zusätzlich so, wie 0.6.14 sie kennt:
    /// Wer dorthin zurückgeht, verliert keine Auswahl.
    fn text(&self) -> String {
        let mut neu = self.clone();
        for s in &mut neu.spieler {
            s.bilder.clear();
        }
        let bilder = || self.freigaben.iter().filter(|f| f.art == PROFILBILD && !f.artikel.is_empty());
        let konten: BTreeSet<&str> = bilder().flat_map(|f| &f.fuer).map(|v| v.id.as_str()).collect();
        for konto in konten {
            let bilder = bilder().filter(|f| f.gilt(konto)).map(|f| Verweis { id: f.artikel.clone(), ..Default::default() }).collect();
            match neu.spieler.iter_mut().find(|s| s.id == konto) {
                Some(s) => s.bilder = bilder,
                None => neu.spieler.push(Spielerangabe { id: konto.into(), bilder, ..Default::default() }),
            }
        }
        serde_json::to_string_pretty(&neu).expect("immer schreibbar")
    }
}

/// Die Kennung der Freigabe eines Artikelbilds. In einer Kennung ist `/` nicht erlaubt.
pub fn freigabe_fuer_artikel(artikel: &str) -> String {
    format!("artikel-{}", artikel.replace('/', "-"))
}

impl Spielerwelt {
    /// Der kleinste freie Platz auf einem Friedhof. Was dort steht, rückt nie.
    pub fn freier_platz(&self, spieler: &str) -> u32 {
        let belegt: BTreeSet<u32> = self.akten.iter().filter(|g| g.spieler == spieler && g.nr > 0).map(|g| g.nr).collect();
        (1..).find(|n| !belegt.contains(n)).expect("Zahlen gibt es genug")
    }
}

pub(crate) fn ist_spielerwelt(rel: &str) -> bool {
    rel == format!("{ORDNER}/{DATEI}")
}

// ---------- Feste Fassungen ----------

/// Ein Bogen mit allem, was nötig ist, um ihn ohne Rechnung zu zeigen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Festteil {
    pub bogen: Bogen,
    pub rechnung: Value,
    pub kampf: Value,
    pub regeln: Vec<Eintrag>,
    /// Die Werkzeuge der Kampagne, die als Baustein am Bogen standen.
    #[serde(default, skip_serializing_if = "leer")]
    pub werkzeuge: Vec<Festwerkzeug>,
    /// Welche `regeln` aus der Kampagne stammen. Besucher bekommen sie nicht.
    #[serde(default, skip_serializing_if = "leer")]
    pub eigene_regeln: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Festwerkzeug {
    /// `<Kampagne>/<Werkzeug>`, wie am Baustein.
    pub id: String,
    pub werkzeug: Werkzeug,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fest {
    pub formatversion: u32,
    pub id: Kennung,
    pub bogen: Kennung,
    /// Etwa „auf Level 5“. Beim Archivieren leer.
    #[serde(default)]
    pub name: String,
    /// Wann, in Millisekunden seit 1970.
    pub am: i64,
    /// Kennung und Name der Kampagne, in der er gerade spielte (0.6.26).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kampagne: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kampagnenname: String,
    /// Der Besitzer darf `name` lesen. Bis 0.6.25 sah ihn nur die Spielleitung.
    #[serde(default, skip_serializing_if = "leer")]
    pub name_offen: bool,
    pub leitung: Festteil,
    pub spieler: Festteil,
}

/// Eine feste Fassung in der Liste ihres Besitzers (0.6.26).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Festzeile {
    pub bogen: String,
    pub id: String,
    pub name: String,
    pub am: i64,
    pub level: u32,
    pub kampagne: String,
    pub kampagnenname: String,
    /// Die Datei, in der sie zu ihm reist, und die Bilder darin.
    pub datei: String,
    pub groesse: usize,
    pub bilder: Vec<String>,
}

impl Festzeile {
    /// Die Namen ihrer Stücke und Bilder im Fach des Bogens beim Dienst.
    pub(crate) fn namen(&self) -> Vec<String> {
        let datei = Weltangabe { name: self.datei.clone(), groesse: self.groesse };
        datei.stuecke().into_iter().chain(self.bilder.iter().filter_map(|b| kurzname(b)).map(String::from)).collect()
    }
}

/// Wann ein Charakter ein Level erreichte, aus dem Verlauf der Spielleitung.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aufstiegstag {
    pub bogen: String,
    pub level: u32,
    pub am: i64,
}

/// Eine Zeile der Liste, ohne Inhalt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Festkopf {
    pub id: Kennung,
    pub name: String,
    pub am: i64,
    pub level: u32,
    /// Kennung und Name der Kampagne, in der er damals spielte (0.6.26).
    pub kampagne: String,
    pub kampagnenname: String,
}

/// Listen, aus denen ein Bogen nur nennt, was er hat. Der Rest des
/// Regelbuchs gehört nicht in eine feste Fassung.
fn ist_auswahl(liste: &str) -> bool {
    !matches!(liste, "grundwert" | "wert" | "zahl" | "vorrat" | "probengruppe" | "probe" | "element")
}

fn festteil(r: &Regelwerk, b: &Bogen) -> Festteil {
    let mut e = crate::rechner::rechne(r, b);
    let kampf = crate::kampf::kampf(r, b, &e);
    // Was er noch hätte wählen dürfen, hatte er nie (0.6.21).
    e.fremde.clear();
    let (rechnung, kampf) = (serde_json::to_value(&e).expect("immer schreibbar"), serde_json::to_value(&kampf).expect("immer schreibbar"));
    // Auch was die Rechnung nennt, etwa eine Kampfkunst der Klasse.
    let mut genannt = kennungen_in(b);
    fn sammle(w: &Value, aus: &mut BTreeSet<String>) {
        match w {
            Value::String(s) => drop(aus.insert(s.rsplit(':').next().unwrap_or_default().into())),
            Value::Array(l) => l.iter().for_each(|x| sammle(x, aus)),
            Value::Object(o) => o.values().for_each(|x| sammle(x, aus)),
            _ => {}
        }
    }
    sammle(&rechnung, &mut genannt);
    sammle(&kampf, &mut genannt);
    let regeln = r.eintraege.iter().filter(|e| !ist_auswahl(&e.liste) || genannt.contains(&e.id)).cloned().collect();
    Festteil { bogen: b.clone(), rechnung, kampf, regeln, werkzeuge: vec![], eigene_regeln: vec![] }
}

/// Friert einen Bogen nach den Grundregeln ein. `sieht` ist die Sicht seines Besitzers.
pub fn friere_ein(r: &Regelwerk, b: &Bogen, name: &str, sieht: &dyn Fn(&str) -> bool, am: i64) -> Fest {
    friere_mit(r, (&[], &[]), b, name, sieht, am)
}

/// Dazu die eigenen Regeln seiner Kampagne: erst die für die Spielleitung,
/// dann nur die, die der Spieler auf der Seite der Kampagne auch bekommt.
fn friere_mit(r: &Regelwerk, schicht: (&[Eintrag], &[Eintrag]), b: &Bogen, name: &str, sieht: &dyn Fn(&str) -> bool, am: i64) -> Fest {
    let ganz = Bogen { buch: BTreeMap::new(), ersetzt: vec![], anhaenge: vec![], ..b.clone() };
    let seiner = fuer_spieler(&mit_sicht(&ganz, sieht).unwrap_or_else(|| ganz.clone()), None);
    let seine_regeln = regeln_fuer(r, std::slice::from_ref(b), sieht).mit_schicht(schicht.1);
    let mut spieler = festteil(&seine_regeln, &seiner);
    spieler.eigene_regeln = spieler.regeln.iter().filter(|e| schicht.1.iter().any(|s| s.id == e.id)).map(|e| e.id.clone()).collect();
    Fest { formatversion: FORMAT, id: Kennung::neu(), bogen: b.id.clone(), name: name.into(), am, kampagne: String::new(), kampagnenname: String::new(), name_offen: true, leitung: festteil(&r.mit_schicht(schicht.0), &ganz), spieler }
}

/// Was die Spielleitung selbst sieht: alle Konten und dahinter die früheren
/// Spieler ohne Konto. Zu den Spielern reist diese Sicht nie.
pub fn sicht_der_leitung(w: &Spielerwelt, konten: &[(String, String)], boegen: &[Bogen], r: &Regelwerk, blick: &Blick) -> Weltsicht {
    let mut frueher: Vec<(String, String)> = w.spieler.iter().filter(|s| !s.name.trim().is_empty() && !konten.iter().any(|(k, _)| *k == s.id)).map(|s| (s.id.clone(), s.name.clone())).collect();
    frueher.sort_by_key(|(_, name)| name.to_lowercase());
    let mut sicht = weltsicht(w, &[konten, &frueher].concat(), boegen, r, blick);
    for s in &mut sicht.spieler {
        s.ohne_konto = frueher.iter().any(|(k, _)| *k == s.konto);
    }
    sicht
}

/// Der Teil, den ein anderer mit einer Blume zu sehen bekommt: Was der
/// Besitzer damals sah, ohne die Artikel, die dieser Betrachter nicht sieht.
/// Was zu einer Kampagne gehört, bekommt nur der Besitzer selbst zurück: Ob
/// ein Besucher dort mitspielt und was er lesen darf, regelt die Kampagne.
/// Von ihren eigenen Regeln bleibt nur der Name dessen, was der Charakter hat,
/// ebenso von Zaubern, die nur der Besitzer bekommen hat (E-403), und von
/// allem, was niemand frei wählen kann, etwa einem vergebenen Volk (0.6.19).
pub fn fuer_besucher(f: &Festteil, eigener: bool, sieht: &dyn Fn(&str) -> bool) -> Festteil {
    let mut neu = f.clone();
    if !eigener {
        let b = &mut neu.bogen;
        b.blog.clear();
        b.ohne_beutebuch();
        b.ausgeschaltet.clear();
        b.bucheintraege.clear();
        b.blattnotizen.clear();
        b.abgaben.clear();
        b.antraege.clear();
        b.kampagnen.clear();
        b.lebenslauf.clear();
        b.anhaenge.clear();
        b.aufstiege.iter_mut().for_each(|a| a.am = 0);
        b.bausteine.retain(|x| !x.id.starts_with("werkzeug:"));
        let mut texte: Vec<String> = std::mem::take(&mut b.kampagnenwerte).into_iter().map(|w| w.text).collect();
        neu.werkzeuge.clear();
        let eigene = std::mem::take(&mut neu.eigene_regeln);
        let mut gekuerzt = vec![];
        for e in neu.regeln.iter_mut().filter(|e| eigene.contains(&e.id) || !e.ist_waehlbar()) {
            gekuerzt.push(e.name.clone());
            texte.push(std::mem::take(&mut e.text));
            texte.extend(std::mem::take(&mut e.felder).into_values());
            *e = Eintrag { id: std::mem::take(&mut e.id), liste: std::mem::take(&mut e.liste), name: std::mem::take(&mut e.name), ..Default::default() };
        }
        // Was die Gekürzten geben, steht seit 0.6.21 auch einzeln da.
        ohne_gaben(&mut neu.rechnung, &mut neu.kampf, &gekuerzt);
        texte.extend(nur_zaubernamen(&mut neu));
        // Rechnung und Kampfansicht wiederholen manchen Text.
        texte.retain(|t| t.chars().count() >= 4);
        for w in [&mut neu.rechnung, &mut neu.kampf] {
            streiche(w, &texte);
        }
    }
    neu.bogen = fuer_spieler(&mit_sicht(&neu.bogen, sieht).unwrap_or_else(|| neu.bogen.clone()), None);
    neu.bogen.begleiter.iter_mut().filter(|b| !b.ziel.is_empty() && !sieht(&b.ziel)).for_each(|b| b.ziel.clear());
    for e in neu.regeln.iter_mut().filter(|e| !e.artikel.is_empty() && !sieht(&e.artikel)) {
        e.artikel.clear();
    }
    neu
}

/// Nimmt Schutz, geübte Waffen, Merkmale und Kampfhinweise heraus, die nur aus Einträgen
/// kommen, von denen ein Besucher bloß den Namen erfährt. Trägt so ein Eintrag
/// zu einer Zahl bei, steht nur die Zahl da, nicht mehr ihre Herkunft (0.6.22).
fn ohne_gaben(rechnung: &mut Value, kampf: &mut Value, namen: &[String]) {
    let geheim = |q: &Value| q.as_str().is_some_and(|q| namen.iter().any(|n| q == n || q.strip_prefix(n.as_str()).is_some_and(|rest| rest.starts_with(", Level "))));
    for feld in ["gebracht", "nachholbar", "schutzwahlen"] {
        if let Some(l) = rechnung.get_mut(feld).and_then(Value::as_array_mut) {
            l.clear();
        }
    }
    fn ohne_herkunft(w: &mut Value, geheim: &dyn Fn(&Value) -> bool) {
        match w {
            Value::Array(l) => l.iter_mut().for_each(|x| ohne_herkunft(x, geheim)),
            Value::Object(o) => {
                if let Some(teile) = o.get_mut("teile").and_then(Value::as_array_mut).filter(|t| t.iter().any(|t| t.get("quelle").is_some_and(geheim))) {
                    teile.clear();
                }
                o.values_mut().for_each(|x| ohne_herkunft(x, geheim));
            }
            _ => {}
        }
    }
    ohne_herkunft(rechnung, &geheim);
    ohne_herkunft(kampf, &geheim);
    for feld in ["schutz", "geuebt", "merkmale"] {
        if let Some(l) = rechnung.get_mut(feld).and_then(Value::as_array_mut) {
            l.retain_mut(|x| {
                let Some(q) = x.get_mut("quellen").and_then(Value::as_array_mut) else { return true };
                q.retain(|q| !geheim(q));
                !q.is_empty()
            });
        }
    }
    for feld in ["beginn", "hinweise"] {
        if let Some(l) = kampf.get_mut(feld).and_then(Value::as_array_mut) {
            l.retain(|x| !x.get("quelle").is_some_and(geheim));
        }
    }
}

/// Kürzt Zauber, die nicht für alle in der Liste stehen, auf ihren Namen: in
/// den Regeln, am Bogen, bei Begleitern und in der Kampfansicht. Zurück kommen
/// ihre Texte.
fn nur_zaubernamen(f: &mut Festteil) -> Vec<String> {
    let mut texte = Vec::new();
    let offen: BTreeSet<String> = f.regeln.iter().filter(|e| e.liste == "zauber" && e.oeffentlich).map(|e| e.id.clone()).collect();
    let mut ids = BTreeSet::new();
    for e in f.regeln.iter_mut().filter(|e| e.liste == "zauber" && !e.oeffentlich) {
        ids.insert(e.id.clone());
        texte.push(std::mem::take(&mut e.text));
        *e = Eintrag { id: std::mem::take(&mut e.id), liste: std::mem::take(&mut e.liste), name: std::mem::take(&mut e.name), ..Default::default() };
    }
    let b = &mut f.bogen;
    let am_bogen = b.faehigkeiten.iter_mut().chain(b.begleiter.iter_mut().flat_map(|x| &mut x.faehigkeiten)).chain(b.seiten.iter_mut().flat_map(|s| &mut s.stufen).flat_map(|s| &mut s.faehigkeiten)).chain(b.gegenstaende.iter_mut().flat_map(|g| &mut g.faehigkeiten));
    for z in am_bogen.filter(|z| z.art == "zauber" && !offen.contains(&z.vorlage)) {
        ids.insert(z.id.clone());
        texte.push(std::mem::take(&mut z.text));
        *z = crate::bogen::Faehigkeit { id: std::mem::take(&mut z.id), art: std::mem::take(&mut z.art), vorlage: std::mem::take(&mut z.vorlage), name: std::mem::take(&mut z.name), ..Default::default() };
    }
    // Was schon eingesetzt war, verriete seine Begrenzung.
    b.verbraucht.retain(|v| !ids.contains(&v.faehigkeit) && !ids.contains(v.id.split('@').next().unwrap_or_default()));
    let leere = |liste: Option<&mut Value>| {
        for a in liste.and_then(Value::as_array_mut).into_iter().flatten() {
            if a["id"].as_str().is_some_and(|i| ids.contains(i)) {
                let leer = crate::kampf::Aktion { id: a["id"].as_str().unwrap_or_default().into(), art: "zauber".into(), name: a["name"].as_str().unwrap_or_default().into(), ..Default::default() };
                *a = serde_json::to_value(leer).expect("immer schreibbar");
            }
        }
    };
    leere(f.kampf.get_mut("aktionen"));
    for x in f.kampf.get_mut("begleitung").and_then(Value::as_array_mut).into_iter().flatten() {
        leere(x.get_mut("aktionen"));
    }
    texte
}

/// Nimmt jeden dieser Texte aus allem, was darin steht.
fn streiche(w: &mut Value, texte: &[String]) {
    match w {
        Value::String(s) => {
            for t in texte.iter().filter(|t| !t.is_empty()) {
                if s.contains(t.as_str()) {
                    *s = s.replace(t.as_str(), "");
                }
            }
        }
        Value::Array(l) => l.iter_mut().for_each(|x| streiche(x, texte)),
        Value::Object(o) => o.values_mut().for_each(|x| streiche(x, texte)),
        _ => {}
    }
}

/// Wie ein Bild beim Reisen heißt: nach seinem Inhalt. Hieße es wie auf dem
/// Bogen, könnte ein anderer dort denselben Namen eintragen und so das Bild
/// an einem fremden Grab austauschen.
fn reisename(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("bild-{}.jpg", &crate::schutz::hex(&Sha256::digest(bytes))[..26])
}

fn benenne_um(b: &mut Bogen, von: &str, nach: &str) {
    let namen = std::iter::once(&mut b.bild).chain(b.gegenstaende.iter_mut().map(|g| &mut g.bild)).chain(b.begleiter.iter_mut().map(|x| &mut x.bild)).chain(b.blog.iter_mut().flat_map(|x| &mut x.bilder).map(|x| &mut x.id));
    namen.filter(|n| *n == von).for_each(|n| *n = nach.into());
}

/// Was zu einem Spieler reist, in der Reihenfolge, in der es Platz bekam.
#[derive(Default)]
struct Gepaeck {
    dateien: BTreeMap<String, Vec<u8>>,
    folge: Vec<String>,
    je_spieler: BTreeMap<String, usize>,
}

impl Gepaeck {
    /// `wessen` nennt den Spieler, bei dem es zählt. Seine Bilder nehmen den
    /// anderen nicht den Platz.
    fn nimm(&mut self, name: &str, bytes: Vec<u8>, wessen: Option<&str>) -> bool {
        if self.dateien.contains_key(name) {
            return true;
        }
        let voll = wessen.is_some_and(|k| self.je_spieler.get(k).is_some_and(|n| *n >= HOECHSTENS_JE_SPIELER));
        if voll || self.folge.len() >= HOECHSTENS_DATEIEN || kurzname(name).is_none() {
            return false;
        }
        if let Some(k) = wessen {
            *self.je_spieler.entry(k.into()).or_default() += 1;
        }
        self.dateien.insert(name.into(), bytes);
        self.folge.push(name.into());
        true
    }
}

// ---------- Was ein Betrachter sieht ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Grabsicht {
    pub id: String,
    pub nr: u32,
    pub name: String,
    pub bild: String,
    pub todestag: String,
    pub artikel: String,
    pub besonders: bool,
    /// Nur an einem besonderen Grab, bei Spielern erst nach der Freigabe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gedenken: Option<Gedenken>,
    /// Nur an eigenen Gräbern und für die Spielleitung: der Bogen, an den die Blume kommt.
    pub bogen: String,
    pub blume: bool,
    /// Die feste Fassung, soweit er sie öffnen darf.
    pub fassung: String,
    /// Beim Spieler die Datei, in der sie ankam.
    pub datei: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lebender {
    pub person: Person,
    pub artikel: String,
    pub ruhestand: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Besonderer {
    pub art: String,
    /// Der Name einer eigenen Kategorie (0.6.27).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub titel: String,
    pub person: Person,
    pub artikel: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profilsicht {
    /// Ein eigenes Bild der Spielleitung (0.6.16). Es geht dem Artikelbild vor.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bilddatei: String,
    /// Der Bogen oder die Akte, zu der es gehört (0.6.20). Nur für die
    /// Spielleitung, zu Spielern reist das Bild selbst.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bildwer: String,
    /// Artikel, dessen Bild er zeigt.
    pub bild: String,
    /// Artikel, dessen Bild oben steht. So wählte man bis 0.6.14.
    pub hintergrund: String,
    /// Das Banner oben, eine Datei der Spielerwelt (0.6.15).
    pub banner: String,
    /// Das Bild hinter der ganzen Seite, ebenso.
    pub seitenbild: String,
    pub zitat: String,
    /// Der aktuelle Charakter, groß oben.
    pub aktuell: Option<Lebender>,
    pub angepinnt: Vec<String>,
    pub notiz: String,
    pub besondere: Vec<Besonderer>,
    /// Die Blöcke in ihrer Reihenfolge; einer mit `-` davor ist ausgeblendet.
    pub bloecke: Vec<String>,
    /// Zeichen und Wachsfarbe (0.6.26). Andere sehen nur ein Siegel, das ihm auch gehört.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub siegel: String,
    /// Nur beim eigenen Profil: Jemand anderes hatte es zuerst.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub siegelstreit: bool,
    /// Fehlt er, gilt der übliche Ausschnitt (0.6.27).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ausschnitt: Option<Ausschnitt>,
    /// Die Datei des gewählten Rahmens und seine Öffnung (0.6.27).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub rahmen: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oeffnung: Option<Oeffnung>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spielersicht {
    pub konto: String,
    pub name: String,
    pub mein: bool,
    /// Ein früherer Spieler ohne Konto. Ihn sieht nur die Spielleitung.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ohne_konto: bool,
    pub graeber: Vec<Grabsicht>,
    pub lebende: Vec<Lebender>,
    pub profil: Profilsicht,
    /// Nur beim eigenen Profil: die Artikel, aus deren Bildern er wählt.
    pub bilderliste: Vec<String>,
    /// Ebenso: die Profilbilder, Banner und Hintergründe, die er benutzen darf,
    /// dahinter die Bilder seiner eigenen Charaktere (0.6.20).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub auswahl: Vec<Auswahlbild>,
    /// Ebenso: die festen Fassungen seiner Charaktere (0.6.26).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub feste: Vec<Festzeile>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aufstiege: Vec<Aufstiegstag>,
    /// Seine Kampagnen, soweit der Betrachter davon wissen darf (0.6.26).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub kampagnen: Vec<Profilkampagne>,
    /// Was er am liebsten spielt (0.6.26). Fehlt, wenn er es ausblendet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typ: Option<crate::spielerprofil::Spielertyp>,
    /// Nur beim eigenen Profil: Siegel, die andere tragen (0.6.26).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub siegelvergeben: Vec<String>,
}

/// Ein eigenes Profilbild, ein Banner oder ein Hintergrund, den ein Spieler wählen darf.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Auswahlbild {
    pub id: String,
    pub art: String,
    pub name: String,
    pub bild: String,
    /// Wie [`Profilsicht::bildwer`].
    #[serde(skip_serializing_if = "String::is_empty")]
    pub wer: String,
    /// Nur bei einem Rahmen (0.6.27).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub set: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oeffnung: Option<Oeffnung>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weltsicht {
    pub spieler: Vec<Spielersicht>,
    /// Das Profil der Spielleitung (0.6.27). Es steht für sich und nicht unter
    /// den Spielern: Ihr gehören auch geheime Figuren, und sie ist niemand,
    /// der einen Platz, einen Termin oder eine Freigabe bekommt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leitung: Option<Box<Spielersicht>>,
    /// Wen Mitspieler einer gemeinsamen Kampagne verloren haben, der neueste zuerst.
    pub nachrufe: Vec<Nachruf>,
    /// Nur die Spieltermine, zu denen er gehört (0.6.22).
    #[serde(skip_serializing_if = "leer")]
    pub termine: Vec<Spieltermin>,
    /// Abende einer Serie, die ausfallen (0.6.27). Sie stehen für sich, damit
    /// eine ältere App sie nicht als gültige Termine zeigt.
    #[serde(skip_serializing_if = "leer")]
    pub ausgefallen: Vec<Spieltermin>,
    /// Bilder und feste Fassungen, die dazu reisen.
    pub dateien: Vec<Weltangabe>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Nachruf {
    /// Die Kennung des Grabs.
    pub id: String,
    pub konto: String,
    pub name: String,
    pub am: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weltangabe {
    /// `bild-<Kennung>.jpg` oder `fest-<Prüfwert>.json`.
    pub name: String,
    pub groesse: usize,
}

impl Weltangabe {
    /// So heißen seine Stücke beim Dienst.
    pub(crate) fn stuecke(&self) -> Vec<String> {
        let Some(kurz) = kurzname(&self.name) else { return vec![] };
        if kurz.starts_with("bild-") { vec![kurz.into()] } else { (0..self.groesse.div_ceil(kampagne::STUECK).max(1)).map(|i| format!("{kurz}-{i}")).collect() }
    }
}

/// Der Name ohne Endung, oder nichts, wenn die App so etwas nicht anlegt.
fn kurzname(name: &str) -> Option<&str> {
    if let Some(k) = name.strip_suffix(".jpg") {
        return Kennung::parse(k.strip_prefix("bild-")?).ok().map(|_| k);
    }
    let k = name.strip_suffix(".json")?;
    k.strip_prefix("fest-").filter(|p| p.len() == 16 && p.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())).map(|_| k)
}

/// So viele Dateien der Spielerwelt reisen höchstens zu einem Spieler. Der
/// Dienst nimmt je Spieler 200 an, und die Kampagnen gehen vor.
const HOECHSTENS_DATEIEN: usize = 72;
/// So viele Stücke und Bilder fester Fassungen reisen je Charakter. Der Dienst
/// nimmt je Bogen 200 an, und die Bilder des lebenden gehen vor.
const HOECHSTENS_JE_BOGEN: usize = 120;
/// So viele eigene Profilbilder, Banner und Hintergründe hat ein Spieler höchstens zur Wahl.
pub const HOECHSTENS_AUSWAHL: usize = 24;
/// So viele Bilder eines anderen Spielers, die Steine nicht mitgezählt.
const HOECHSTENS_JE_SPIELER: usize = 12;

/// Der Wikiartikel über einen Charakter, wie ihn sein Bogen nennt.
pub fn artikel_von(b: &Bogen) -> String {
    b.seiten.iter().find(|s| s.art == "artikel" && s.felder.contains_key("Eigener Artikel")).map(|s| s.ziel.clone()).unwrap_or_default()
}

/// Eine Angabe am Profilbogen.
fn angabe<'a>(b: Option<&'a Bogen>, id: &str) -> &'a str {
    b.and_then(|b| b.profil.iter().find(|p| p.id == id)).map_or("", |p| p.wert.as_str())
}

/// Titel und Bild eines Wikiartikels. Das Bild ist ein quadratisches JPEG oder leer.
pub type Wikifigur = (String, Vec<u8>);
/// Davor steht an einer besonderen Figur der Spielleitung, aus welchem Artikel
/// ihr Bild kommt, bis es für die Reise verpackt ist. Es verlässt nie den Kern.
const AUS_ARTIKEL: &str = "artikel:";

/// Wer schaut: ein Spieler oder die Spielleitung, die alles sieht.
pub struct Blick<'a> {
    /// Leer bei der Spielleitung.
    pub konto: &'a str,
    pub sieht: &'a dyn Fn(&str) -> bool,
    /// Das Todesdatum aus einem Artikel, so wie dieser Betrachter ihn sieht,
    /// sonst leer. Gefragt wird nur, wenn am Grab keines steht.
    pub todestag: &'a dyn Fn(&str) -> String,
    /// Titel und Bild eines Artikels ohne Rücksicht darauf, wer ihn sieht.
    /// Gefragt wird nur nach dem, was die Spielleitung auf ihr Profil gestellt hat (0.6.29).
    pub figur: &'a dyn Fn(&str) -> Option<Wikifigur>,
}

/// Baut die Friedhöfe und Profile aller Spieler für einen Betrachter.
/// `konten` nennt Kennung und Anzeigename.
pub fn weltsicht(w: &Spielerwelt, konten: &[(String, String)], boegen: &[Bogen], r: &Regelwerk, blick: &Blick) -> Weltsicht {
    let artikel = |a: &str| if !a.is_empty() && (blick.sieht)(a) { a.to_string() } else { String::new() };
    let spieler = konten.iter().map(|(konto, name)| {
        let mein = blick.konto == konto;
        let nah = mein || blick.konto.is_empty();
        let seine: Vec<&Bogen> = boegen.iter().filter(|b| b.besitzer == *konto).collect();
        let lebender = |b: &Bogen| Lebender { person: kampagne::person(b, r), artikel: artikel(&artikel_von(b)), ruhestand: b.zustand == RUHESTAND };
        let ohne_bogen = |g: &Akte| Lebender {
            person: Person { bogen: g.id.clone(), name: g.name.clone(), bild: g.bild.clone(), volk: g.volk.clone(), ..Default::default() },
            artikel: artikel(&g.artikel),
            ruhestand: g.stand == RUHESTAND,
        };
        let mut graeber: Vec<Grabsicht> = w
            .akten
            .iter()
            .filter(|g| g.spieler == *konto && g.stand == GEFALLEN)
            .map(|g| {
                let b = seine.iter().find(|b| !g.bogen.is_empty() && b.id.als_str() == g.bogen);
                // Ohne Bogen gibt es nichts, was eine Blume freigeben könnte.
                let blume = !g.fassung.is_empty() && b.is_some_and(|b| b.blume);
                let zeigt = g.besonders && (blick.konto.is_empty() || g.gedenken.frei);
                Grabsicht {
                    id: g.id.clone(),
                    nr: g.nr,
                    name: g.name.clone(),
                    bild: g.bild.clone(),
                    // Von Hand geht vor. Aus einem Artikel, den er nicht sieht, erfährt er nichts.
                    todestag: if !g.todestag.trim().is_empty() || artikel(&g.artikel).is_empty() { g.todestag.clone() } else { (blick.todestag)(&g.artikel) },
                    artikel: artikel(&g.artikel),
                    besonders: zeigt,
                    gedenken: zeigt.then(|| {
                        let d = &g.gedenken;
                        let dinge = d.dinge.iter().map(|x| Ding { id: x.id.clone(), name: x.name.clone(), text: x.text.clone(), artikel: artikel(&x.artikel), ..Default::default() });
                        let zitate = d.zitate.iter().map(|z| Zitat { id: z.id.clone(), text: z.text.clone(), quelle: z.quelle.clone(), ..Default::default() });
                        Gedenken { dinge: dinge.collect(), zitate: zitate.collect(), weitere: Weitere::default(), ..d.clone() }
                    }),
                    bogen: if nah { g.bogen.clone() } else { String::new() },
                    blume,
                    fassung: if nah || blume { g.fassung.clone() } else { String::new() },
                    datei: String::new(),
                }
            })
            .collect();
        graeber.sort_by_key(|g| g.nr);
        // Wer noch keinen Namen hat, steht nicht auf der Tafel.
        let steht = |b: &&&Bogen| b.art == "charakter" && b.zustand != GEFALLEN && !b.name.trim().is_empty();
        // Gibt es zu einer Akte einen Bogen, zählt der Bogen.
        let akten = w.akten.iter().filter(|g| g.spieler == *konto && g.bogen.is_empty() && [LEBT, RUHESTAND].contains(&g.stand.as_str()));
        let mut lebende: Vec<Lebender> = seine.iter().filter(steht).map(|b| lebender(b)).chain(akten.map(ohne_bogen)).collect();
        lebende.sort_by(|a, b| (a.ruhestand, a.person.name.to_lowercase()).cmp(&(b.ruhestand, b.person.name.to_lowercase())));
        let p = seine.iter().find(|b| b.art == PROFIL).copied();
        let frei = || w.freigaben.iter().filter(|f| f.gilt(konto));
        let liste: Vec<&str> = frei().filter(|f| f.art == PROFILBILD && !f.artikel.is_empty()).map(|f| f.artikel.as_str()).collect();
        let mut auswahl: Vec<Auswahlbild> = frei().filter_map(auswahlbild).collect();
        // Von der Tafel und vom Friedhof: Beides sehen ohnehin alle.
        let eigen = |id: &str, wer: &str, name: &str, bild: &str| Auswahlbild { id: format!("{EIGEN}{id}"), art: PROFILBILD.into(), name: name.into(), bild: bild.into(), wer: wer.into(), ..Default::default() };
        auswahl.extend(lebende.iter().map(|l| &l.person).filter(|p| !p.bild.is_empty()).map(|p| eigen(&p.bogen, &p.bogen, &p.name, &p.bild)));
        auswahl.extend(w.akten.iter().filter(|g| g.spieler == *konto && g.stand == GEFALLEN && !g.bild.is_empty()).map(|g| eigen(if g.bogen.is_empty() { &g.id } else { &g.bogen }, &g.id, &g.name, &g.bild)));
        let akte = |wer: &str| w.akten.iter().find(|g| g.spieler == *konto && g.id == wer && [LEBT, RUHESTAND, GEFALLEN].contains(&g.stand.as_str())).map(ohne_bogen);
        let finde = |wer: &str| seine.iter().find(|b| b.art == "charakter" && b.id.als_str() == wer).map(|b| lebender(b)).or_else(|| akte(wer));
        let lebt = |wer: &str| lebende.iter().find(|l| l.person.bogen == wer).cloned();
        let mut profil = profilsicht(p, &liste, &auswahl, &artikel, &lebt, &finde);
        if !nah {
            ohne_ausgeblendetes(&mut profil);
        }
        let offen: Vec<&str> = lebende.iter().map(|l| l.person.volk.as_str()).collect();
        let typ = if nah || !profil.bloecke.iter().any(|b| b == "-typ") {
            crate::spielerprofil::typ(&seine, &w.akten.iter().filter(|a| a.spieler == *konto).collect::<Vec<_>>(), r, (!nah).then_some(&offen[..]))
        } else {
            None
        };
        let bilderliste = if nah { liste.iter().map(|a| artikel(a)).filter(|a| !a.is_empty()).collect() } else { vec![] };
        Spielersicht { konto: konto.clone(), name: name.clone(), mein, ohne_konto: false, graeber, lebende, profil, bilderliste, typ, auswahl: if nah { auswahl } else { vec![] }, ..Default::default() }
    });
    // Nur wer selbst in einer dieser Kampagnen spielt, bekommt die Nachricht.
    let meine: BTreeSet<&str> = boegen.iter().filter(|b| b.besitzer == blick.konto && !blick.konto.is_empty()).flat_map(|b| &b.kampagnen).filter_map(|k| k.split('/').next()).collect();
    let mut nachrufe: Vec<Nachruf> = w
        .akten
        .iter()
        .filter(|g| g.stand == GEFALLEN && g.gemeldet > 0 && g.spieler != blick.konto && g.kampagnen.iter().any(|k| meine.contains(k.id.as_str())))
        .filter(|g| konten.iter().any(|(k, _)| *k == g.spieler))
        .map(|g| Nachruf { id: g.id.clone(), konto: g.spieler.clone(), name: g.name.clone(), am: g.gemeldet })
        .collect();
    nachrufe.sort_by_key(|n| std::cmp::Reverse(n.am));
    let dabei = |t: &&Spieltermin| blick.konto.is_empty() || t.fuer.iter().any(|v| v.id == blick.konto);
    // Zu einem Spieler geht nur, was diese App kennt.
    let termin = |t: &Spieltermin| Spieltermin { fuer: t.fuer.iter().map(|v| Verweis { id: v.id.clone(), ..Default::default() }).collect(), weitere: Weitere::default(), ..t.clone() };
    let (abende, ausgefallen) = crate::spielserie::fertige(&w.serien, TimeZone::UTC.to_datetime(Timestamp::now()).date());
    let termine = w.termine.iter().chain(&abende).filter(dabei).map(termin).collect();
    let ausgefallen = ausgefallen.iter().filter(dabei).map(termin).collect();
    let leitung = leitungsprofil(w, boegen, blick, &artikel).map(Box::new);
    let mut sicht = Weltsicht { spieler: spieler.collect(), leitung, nachrufe, termine, ausgefallen, dateien: vec![] };
    crate::spielerprofil::trage_siegel_ein(&mut sicht, boegen, blick.konto.is_empty());
    sicht
}

/// Was ein Spieler aus einer Freigabe wählen kann. Artikel stehen in einer eigenen Liste.
fn auswahlbild(f: &Freigabe) -> Option<Auswahlbild> {
    let passt = [PROFILBILD, BANNER, HINTERGRUND].contains(&f.art.as_str()) || f.art == RAHMEN && f.oeffnung.is_some_and(Oeffnung::stimmt);
    (passt && !f.bild.is_empty()).then(|| Auswahlbild { id: f.id.clone(), art: f.art.clone(), name: f.name.clone(), bild: f.bild.clone(), wer: String::new(), set: f.set.clone(), oeffnung: f.oeffnung })
}

/// Das Profil der Spielleitung (0.6.27). Darin steht nur, was sie ausdrücklich
/// ausgesucht hat. Ihre übrigen Figuren, ihre Kampagnen und ihr Spielertyp
/// kommen nicht vor, auch nicht als Zahl: Sie würden Geheimes verraten.
fn leitungsprofil(w: &Spielerwelt, boegen: &[Bogen], blick: &Blick, artikel: &dyn Fn(&str) -> String) -> Option<Spielersicht> {
    let selbst = blick.konto.is_empty();
    if w.leitung.is_empty() && !selbst {
        return None;
    }
    let p = Bogen { profil: w.leitung.clone(), ..Bogen::neu("") };
    // Benutzen darf sie alles, was es gibt, ohne es sich freizugeben.
    let auswahl: Vec<Auswahlbild> = w.freigaben.iter().filter_map(auswahlbild).collect();
    let liste: Vec<&str> = w.freigaben.iter().filter(|f| f.art == PROFILBILD && !f.artikel.is_empty()).map(|f| f.artikel.as_str()).collect();
    // Seit 0.6.29 jeder Charakter: ein Wikiartikel (`<Welt>/<Artikel>`), jeder
    // Bogen und jede Akte, auch Geheimes. Gewarnt hat vorher die App.
    let finde = |wer: &str| {
        let (ziel, name, bild) = if wer.contains('/') {
            (wer.to_string(), String::new(), String::new())
        } else if let Some(b) = boegen.iter().find(|b| b.art == "charakter" && b.id.als_str() == wer) {
            (artikel_von(b), b.name.clone(), b.bild.clone())
        } else {
            let g = w.akten.iter().find(|g| g.id == wer)?;
            (g.artikel.clone(), g.name.clone(), g.bild.clone())
        };
        // Name und Bild kommen aus dem Wiki, solange es den Artikel gibt.
        let (name, bild) = match (blick.figur)(&ziel) {
            Some((titel, b)) => (titel, if b.is_empty() { bild } else { format!("{AUS_ARTIKEL}{ziel}") }),
            None if wer.contains('/') => return None,
            None => (name, bild),
        };
        // Sie selbst sieht das Bild des Artikels wie überall.
        let bild = if selbst && bild.starts_with(AUS_ARTIKEL) { String::new() } else { bild };
        // Nur Name und Bild. Volk, Klasse und Level gehen niemanden etwas an.
        Some(Lebender { person: Person { bogen: wer.into(), name, bild, ..Default::default() }, artikel: artikel(&ziel), ruhestand: false })
    };
    let mut profil = profilsicht(Some(&p), &liste, &auswahl, artikel, &|_| None, &finde);
    if !selbst {
        ohne_ausgeblendetes(&mut profil);
    }
    let bilderliste = if selbst { liste.iter().map(|a| artikel(a)).filter(|a| !a.is_empty()).collect() } else { vec![] };
    Some(Spielersicht { konto: SPIELLEITUNG.into(), name: "Spielleitung".into(), mein: selbst, profil, bilderliste, auswahl: if selbst { auswahl } else { vec![] }, ..Default::default() })
}

/// Was ein Spieler hier selbst geändert hat, gilt bei ihm sofort: seine
/// Blumen und sein Profil. Die Spielleitung bestätigt es beim nächsten Abgleich.
pub fn mit_eigenem(w: &mut Weltsicht, konto: &str, boegen: &[Bogen], sieht: &dyn Fn(&str) -> bool) {
    let Some(s) = w.spieler.iter_mut().find(|s| s.konto == konto) else { return };
    for g in s.graeber.iter_mut().filter(|g| !g.fassung.is_empty()) {
        if let Some(b) = boegen.iter().find(|b| b.id.als_str() == g.bogen) {
            g.blume = b.blume;
        }
    }
    let p = boegen.iter().find(|b| b.art == PROFIL && b.besitzer == konto);
    let tote = s.graeber.iter().map(|g| Lebender {
        person: Person { bogen: if g.bogen.is_empty() { g.id.clone() } else { g.bogen.clone() }, name: g.name.clone(), bild: g.bild.clone(), ..Default::default() },
        artikel: g.artikel.clone(),
        ruhestand: false,
    });
    let alle: Vec<Lebender> = s.lebende.iter().cloned().chain(tote).collect();
    let liste: Vec<&str> = s.bilderliste.iter().map(String::as_str).collect();
    let artikel = |a: &str| if !a.is_empty() && sieht(a) { a.to_string() } else { String::new() };
    let lebt = |id: &str| s.lebende.iter().find(|l| l.person.bogen == id).cloned();
    s.profil = profilsicht(p, &liste, &s.auswahl, &artikel, &lebt, &|id| alle.iter().find(|l| l.person.bogen == id).cloned());
    let bild = s.profil.bilddatei.clone();
    behalte_ausschnitt(&mut s.profil, &[&bild]);
    s.profil.siegel = p.and_then(crate::spielerprofil::gewaehlt).unwrap_or_default().into();
    s.profil.siegelstreit = s.siegelvergeben.contains(&s.profil.siegel);
}

/// Was der Besitzer ausgeblendet hat, reist gar nicht erst zu den anderen (0.6.18). Den
/// aktuellen Charakter nennt die Seite auch neben dem Zitat, er bleibt.
fn ohne_ausgeblendetes(p: &mut Profilsicht) {
    let aus = |id: &str| p.bloecke.iter().find(|b| b.trim_start_matches('-') == id).is_some_and(|b| b.starts_with('-'));
    let (besondere, angepinnt, notiz) = (aus("besondere"), aus("angepinnt"), aus("notiz"));
    if besondere {
        p.besondere.clear();
    }
    if angepinnt {
        p.angepinnt.clear();
    }
    if notiz {
        p.notiz.clear();
    }
}

/// Liest das Profil aus seinem Bogen. Nur Artikel aus der Liste der
/// Spielleitung werden zu Bildern, auch wenn dort etwas anderes steht.
fn profilsicht(
    p: Option<&Bogen>,
    liste: &[&str],
    auswahl: &[Auswahlbild],
    artikel: &dyn Fn(&str) -> String,
    lebt: &dyn Fn(&str) -> Option<Lebender>,
    finde: &dyn Fn(&str) -> Option<Lebender>,
) -> Profilsicht {
    let aus_liste = |id: &str| liste.iter().find(|a| **a == angabe(p, id)).map_or(String::new(), |a| artikel(a));
    let gewaehlt = |id: &str, art: &str| auswahl.iter().find(|x| x.art == art && x.id == angabe(p, id)).map_or(String::new(), |x| x.bild.clone());
    let bildwer = auswahl.iter().find(|x| x.art == PROFILBILD && x.id == angabe(p, "bild")).map_or(String::new(), |x| x.wer.clone());
    let besondere = (1..=BESONDERE).filter_map(|i| {
        let (art, wer) = (angabe(p, &format!("besonders{i}")), angabe(p, &format!("besonderer{i}")));
        // Ein Name zählt nur, wenn er passt, auch wenn ein Gerät anderes schickt.
        let titel = angabe(p, &format!("besondername{i}")).trim();
        let titel = if art == EIGENE_KATEGORIE && !titel.is_empty() && titel.chars().count() <= LAENGSTE_KATEGORIE { titel } else { "" };
        let l = if (BESONDERS.contains(&art) || !titel.is_empty()) && !wer.is_empty() { finde(wer)? } else { return None };
        Some(Besonderer { art: art.into(), titel: titel.into(), person: l.person, artikel: l.artikel })
    });
    let bild = aus_liste("bild");
    let rahmen = auswahl.iter().find(|x| x.art == RAHMEN && x.id == angabe(p, "rahmen"));
    // Bei einer Datei prüft erst, wer sie vor sich hat: Auf der Reise heißt sie anders.
    let mut ausschnitt = Ausschnitt::lies(angabe(p, "ausschnitt")).filter(|a| a.datei == bild || !a.datei.contains('/'));
    if let Some(a) = ausschnitt.as_mut().filter(|a| a.datei == bild) {
        a.datei.clear();
    }
    Profilsicht {
        bild,
        ausschnitt,
        rahmen: rahmen.map_or(String::new(), |x| x.bild.clone()),
        oeffnung: rahmen.and_then(|x| x.oeffnung),
        bilddatei: gewaehlt("bild", PROFILBILD),
        bildwer,
        hintergrund: aus_liste("hintergrund"),
        banner: gewaehlt("hintergrund", BANNER),
        seitenbild: gewaehlt("seitenbild", HINTERGRUND),
        zitat: angabe(p, "zitat").into(),
        aktuell: lebt(angabe(p, "aktuell")),
        angepinnt: (1..=ANGEPINNT).map(|i| artikel(angabe(p, &format!("pin{i}")))).filter(|a| !a.is_empty()).collect(),
        notiz: angabe(p, "notiz").into(),
        besondere: besondere.collect(),
        bloecke: angabe(p, "bloecke").split(',').filter(|x| !x.is_empty()).map(String::from).collect(),
        ..Default::default()
    }
}

/// Kennung und Anzeigename aller Konten.
pub fn konten(daten: &Datenordner) -> Ergebnis<Vec<(String, String)>> {
    let jetzt = Timestamp::now().as_second().max(0) as u64;
    let name = |k: &crate::konten::Kontoansicht| if k.anzeigename.trim().is_empty() { k.name.clone() } else { k.anzeigename.clone() };
    Ok(daten.kontenstand(jetzt)?.konten.iter().filter(|k| k.geloescht.is_none()).map(|k| (k.kennung.to_string(), name(k))).collect())
}

const REISENAME: &str = "spielerwelt";

/// Legt die Sicht ins Regelpaket eines Spielers.
pub fn lege_bei(r: &mut Regelwerk, w: &Weltsicht) {
    r.weitere.0.remove(REISENAME);
    if !w.spieler.is_empty() {
        r.weitere.0.insert(REISENAME.into(), serde_json::to_value(w).expect("immer schreibbar"));
    }
}

/// Was beim Spieler ankam.
pub fn beigelegt(r: &Regelwerk) -> Weltsicht {
    r.weitere.0.get(REISENAME).and_then(|w| serde_json::from_value(w.clone()).ok()).unwrap_or_default()
}

// ---------- Auf der Platte ----------

fn kaputt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

pub struct Weltordner {
    daten: Datenordner,
}

/// Was beim Archivieren zum Grab kommt.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Abschied {
    pub todestag: String,
    pub artikel: String,
    /// Die Mitspieler seiner Kampagnen erfahren davon.
    pub melden: bool,
}

impl Weltordner {
    pub fn neu(daten: &Datenordner) -> Ergebnis<Self> {
        for o in [ORDNER, ARCHIV] {
            if daten.wurzel.join(o).join(ARBEITSBEREICH_DATEI).exists() {
                return Err(Fehler::NameReserviert(o.into()));
            }
        }
        Ok(Self { daten: daten.clone() })
    }

    fn pfad(&self) -> PathBuf {
        self.daten.wurzel.join(ORDNER).join(DATEI)
    }

    pub fn lies(&self) -> Ergebnis<Spielerwelt> {
        let pfad = self.pfad();
        if pfad.is_file() { Spielerwelt::aus_bytes(&ablage::lies_bytes(&pfad)?, &pfad) } else { Ok(Spielerwelt::default()) }
    }

    /// Wie [`Bogenordner::speichere`]. Wer das ruft, hält die Schreibsperre.
    pub fn speichere(&self, gelesen: &Spielerwelt, neu: &Spielerwelt, s: Schreiber) -> Ergebnis<Spielerwelt> {
        let mut wert = serde_json::to_value(neu).expect("immer schreibbar");
        gib_kennungen(&mut wert);
        mache_eindeutig(&mut wert);
        let mut neu: Spielerwelt = serde_json::from_value(wert).expect("eben geschrieben");
        let pfad = self.pfad();
        let da = if pfad.is_file() { Some(self.lies()?) } else { None };
        let ohne = Vermerk::default();
        let selbst = da.iter().flat_map(|d| &d.buch).any(|(ort, v)| v.geraet == s.geraet && !kannte(gelesen.buch.get(ort).unwrap_or(&ohne), v));
        let zweites = format!("{}~{}", s.geraet, Kennung::neu().als_str());
        vermerke(Some(gelesen), &mut neu, Schreiber { geraet: if selbst { &zweites } else { s.geraet }, ..s }, Timestamp::now().as_millisecond());
        if let Some(da) = &da {
            neu = vereine(da, &neu)?;
        }
        schreibe_verschluesselt(&self.daten, &pfad, &neu.text())?;
        Ok(neu)
    }

    /// Speichert, was die Spielleitung an Akten und Listen änderte. Plätze
    /// der Steine vergibt nur diese Stelle, einmal vergeben ändern sie sich nie.
    pub fn speichere_akten(&self, gelesen: &Spielerwelt, neu: &Spielerwelt, s: Schreiber) -> Ergebnis<Spielerwelt> {
        let mut neu = neu.clone();
        if neu.akten.iter().any(|a| ![GEFALLEN, LEBT, RUHESTAND, OFFEN].contains(&a.stand.as_str())) {
            return Err(kaputt("Diesen Stand kennt die App nicht."));
        }
        if neu.freigaben.iter().any(|f| (f.art == PROFILBILD && f.artikel.is_empty() == f.bild.is_empty()) || (!f.bild.is_empty() && !kurzname(&f.bild).is_some_and(|k| k.starts_with("bild-")))) {
            return Err(kaputt("Zu dieser Freigabe fehlt das Bild."));
        }
        if neu.freigaben.iter().any(|f| f.art == RAHMEN && (f.bild.is_empty() || !f.oeffnung.is_some_and(Oeffnung::stimmt))) {
            return Err(kaputt("Zu diesem Rahmen fehlt die Öffnung."));
        }
        let bilder = |a: &Akte| [&a.gedenken.stein, &a.gedenken.szene].into_iter().all(|b| b.is_empty() || kurzname(b).is_some_and(|k| k.starts_with("bild-")));
        if !neu.akten.iter().all(bilder) {
            return Err(kaputt("Zu diesem Grab fehlt ein Bild."));
        }
        if !neu.termine.iter().all(Spieltermin::stimmt) || !neu.serien.iter().all(Spielserie::stimmt) {
            return Err(kaputt("Tag oder Uhrzeit dieses Spieltermins gibt es nicht."));
        }
        // Wer fortgeht, lässt keine Akte zurück (0.6.28), auch keine, die hier noch niemand sah.
        let fort = |id: &str| gelesen.spieler.iter().any(|x| x.id == id) && !neu.spieler.iter().any(|x| x.id == id);
        if gelesen.spieler.iter().any(|x| fort(&x.id)) && self.lies()?.akten.iter().chain(&neu.akten).any(|a| fort(&a.spieler)) {
            return Err(kaputt("An diesem Spieler hängt noch eine Akte. Ordne sie erst jemand anderem zu oder lösche sie."));
        }
        // Erst behält jeder, der schon liegt, seinen Platz, dann kommen die Neuen.
        for a in &mut neu.akten {
            let alt = gelesen.akten.iter().find(|x| !a.id.is_empty() && x.id == a.id);
            a.nr = alt.filter(|x| x.spieler == a.spieler && a.stand == GEFALLEN).map_or(0, |x| x.nr);
        }
        for i in 0..neu.akten.len() {
            if neu.akten[i].stand == GEFALLEN && neu.akten[i].nr == 0 {
                neu.akten[i].nr = neu.freier_platz(&neu.akten[i].spieler);
            }
        }
        self.speichere(gelesen, &neu, s)
    }

    /// Ein Charakter gehört jetzt jemand anderem: Sein Grab zieht um.
    pub fn haenge_um(&self, bogen: &Kennung, besitzer: &str, s: Schreiber) -> Ergebnis<()> {
        let da = self.lies()?;
        let mut neu = da.clone();
        let nr = neu.freier_platz(besitzer);
        let Some(a) = neu.akten.iter_mut().find(|a| a.bogen == bogen.als_str() && a.spieler != besitzer) else { return Ok(()) };
        (a.spieler, a.nr) = (besitzer.into(), nr);
        self.speichere(&da, &neu, s).map(|_| ())
    }

    fn archiv(&self, bogen: &Kennung) -> PathBuf {
        self.daten.wurzel.join(ARCHIV).join(bogen.als_str())
    }

    /// Friert einen Bogen ein, samt den eigenen Regeln seiner Kampagne und
    /// ihren Werkzeugen, die als Baustein an ihm stehen. `r` sind die
    /// Grundregeln. Für den Spieler gilt nur, was ihm die Kampagne auch sonst zeigt.
    pub fn friere(&self, r: &Regelwerk, b: &Bogen, name: &str, sieht: &dyn Fn(&str) -> bool, am: i64) -> Ergebnis<Fest> {
        let ordner = Kampagnenordner::neu(&self.daten)?;
        // Am Bogen steht nur die Bitte um einen Platz. Ob er ihn hat, weiß die Kampagne.
        let seine: Vec<kampagne::Kampagne> = b.kampagnen.iter().filter_map(|k| ordner.lies(&Kennung::parse(k.split('/').next()?).ok()?).ok()).filter(|k| k.plaetze.iter().any(|p| p.bogen == b.id.als_str())).collect();
        if seine.is_empty() {
            return Ok(friere_ein(r, b, name, sieht, am));
        }
        let sichten = if matches!(b.besitzer.as_str(), "" | SPIELLEITUNG) { vec![] } else { ordner.sichten(&b.besitzer, r, sieht)? };
        let sicht = |k: &kampagne::Kampagne| sichten.iter().find(|s| s.id == k.id.als_str());
        let mit_regeln = seine.iter().find(|k| !k.regeln.is_empty());
        let schicht = (mit_regeln.map_or(&[][..], |k| &k.regeln), mit_regeln.and_then(sicht).map_or(&[][..], |s| &s.regeln));
        let mut f = friere_mit(r, schicht, b, name, sieht, am);
        (f.kampagne, f.kampagnenname) = (seine[0].id.to_string(), seine[0].name.clone());
        for (k, w) in b.bausteine.iter().filter_map(|x| x.id.strip_prefix("werkzeug:")?.split_once('/')) {
            let Some(ganz) = seine.iter().find(|x| x.id.als_str() == k) else { continue };
            let fest = |alle: &[Werkzeug]| alle.iter().find(|x| x.id == w && (x.bogen.is_empty() || x.bogen == b.id.als_str())).map(|x| Festwerkzeug { id: format!("{k}/{w}"), werkzeug: x.clone() });
            f.leitung.werkzeuge.extend(fest(&ganz.werkzeuge));
            f.spieler.werkzeuge.extend(sicht(ganz).and_then(|s| fest(&s.werkzeuge)));
        }
        Ok(f)
    }

    /// Legt eine feste Fassung mit ihren Bildern ab. Eine vorhandene ändert sich nie.
    pub fn lege_fest_ab(&self, f: &Fest) -> Ergebnis<()> {
        let (ordner, boegen) = (self.archiv(&f.bogen), Bogenordner::neu(&self.daten)?);
        for bild in crate::bogenreise::bildnamen(&f.leitung.bogen) {
            if let Some(von) = boegen.bildpfad(&f.bogen, &bild)
                && !ordner.join(&bild).exists()
            {
                schreibe_bild(&self.daten, &ordner.join(&bild), &ablage::lies_bytes(&von)?)?;
            }
        }
        schreibe_verschluesselt(&self.daten, &ordner.join(format!("{}.json", f.id)), &serde_json::to_string(f).expect("immer schreibbar"))
    }

    /// Nimmt eine eben abgelegte Fassung zurück, wenn der Abschluss daneben scheiterte.
    pub(crate) fn nimm_fest_zurueck(&self, f: &Fest) {
        let _ = crate::platte::remove_file(self.archiv(&f.bogen).join(format!("{}.json", f.id)));
    }

    pub fn lies_fest(&self, bogen: &Kennung, id: &Kennung) -> Ergebnis<Fest> {
        let pfad = self.archiv(bogen).join(format!("{id}.json"));
        serde_json::from_str(&ablage::lies_text(&pfad)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad, grund: format!("Zeile {}, Spalte {}", e.line(), e.column()) })
    }

    /// Alle festen Fassungen eines Charakters, die neueste zuerst.
    pub fn feste(&self, bogen: &Kennung) -> Vec<Festkopf> {
        let dateien = std::fs::read_dir(self.archiv(bogen)).into_iter().flatten().flatten();
        let mut aus: Vec<Festkopf> = dateien
            .filter_map(|d| Kennung::parse(d.file_name().to_str()?.strip_suffix(".json")?).ok())
            .filter_map(|id| self.lies_fest(bogen, &id).ok())
            .map(|f| Festkopf { level: f.leitung.bogen.aufstiege.iter().map(|a| a.level).max().unwrap_or(0), id: f.id, name: f.name, am: f.am, kampagne: f.kampagne, kampagnenname: f.kampagnenname })
            .collect();
        aus.sort_by_key(|f| std::cmp::Reverse(f.am));
        aus
    }

    /// Ein Bild am Grab: aus dem Archiv oder, ohne Bogen, aus der Spielerwelt.
    pub fn bildpfad(&self, g: &Akte) -> Option<PathBuf> {
        Kennung::parse(g.bild.strip_prefix("bild-")?.strip_suffix(".jpg")?).ok()?;
        let ordner = match Kennung::parse(&g.bogen) {
            Ok(b) => self.archiv(&b),
            Err(_) => self.daten.wurzel.join(ORDNER),
        };
        Some(ordner.join(&g.bild)).filter(|p| p.is_file())
    }

    pub fn archivbild(&self, bogen: &Kennung, name: &str) -> Option<PathBuf> {
        Kennung::parse(name.strip_prefix("bild-")?.strip_suffix(".jpg")?).ok()?;
        Some(self.archiv(bogen).join(name)).filter(|p| p.is_file())
    }

    /// Bei jedem Bogen nur die Kampagnen, in denen er wirklich einen Platz hat.
    /// Am Bogen steht bloß die Bitte darum, und die schreibt der Spieler selbst.
    fn nur_mit_platz(&self, boegen: &[Bogen]) -> Ergebnis<Vec<Bogen>> {
        let kampagnen = Kampagnenordner::neu(&self.daten)?.lesbare();
        let hat = |b: &Bogen, bitte: &str| kampagnen.iter().any(|k| Some(k.id.als_str()) == bitte.split('/').next() && k.plaetze.iter().any(|p| p.bogen == b.id.als_str()));
        Ok(boegen
            .iter()
            .map(|b| {
                let mut neu = b.clone();
                neu.kampagnen.retain(|k| hat(b, k));
                neu
            })
            .collect())
    }

    /// Ihr Profil trägt denselben Namen wie ihre Zeile in den Ranglisten.
    fn nenne_leitung(&self, w: &mut Weltsicht) {
        let name = self.daten.spielleitung().ok().flatten().map(|s| s.anzeigename).filter(|n| !n.trim().is_empty());
        if let (Some(l), Some(name)) = (&mut w.leitung, name) {
            l.name = name;
        }
    }

    /// Lässt in der Sicht der Spielleitung nur Ausschnitte stehen, die zum
    /// gezeigten Bild gehören (0.6.27). Ein Spieler kennt dessen Datei unter
    /// dem Namen, unter dem sie zu ihm reiste.
    pub fn pruefe_ausschnitte(&self, w: &mut Weltsicht) -> Ergebnis<()> {
        self.nenne_leitung(w);
        let (welt, ordner) = (self.lies()?, Bogenordner::neu(&self.daten)?);
        for p in w.spieler.iter_mut().chain(w.leitung.as_deref_mut()).map(|s| &mut s.profil).filter(|p| p.ausschnitt.as_ref().is_some_and(|a| !a.datei.is_empty())) {
            let akte = || welt.akten.iter().find(|a| a.id == p.bildwer).and_then(|a| self.bildpfad(a));
            let pfad = if p.bildwer.is_empty() { self.reisedatei(&p.bilddatei) } else { Kennung::parse(&p.bildwer).ok().and_then(|k| ordner.bildpfad(&k, &p.bilddatei)).or_else(akte) };
            let reist = pfad.and_then(|p| ablage::lies_bytes(&p).ok()).map_or(String::new(), |b| reisename(&b));
            let hier = p.bilddatei.clone();
            behalte_ausschnitt(p, &[&hier, &reist]);
        }
        Ok(())
    }

    /// Die Sicht eines Spielers mit allem, was dazu reist: die Bilder und die
    /// festen Fassungen, die er öffnen darf.
    pub fn sicht_mit_dateien(&self, blick: &Blick, konten: &[(String, String)], boegen: &[Bogen], r: &Regelwerk) -> Ergebnis<(Weltsicht, BTreeMap<String, Vec<u8>>)> {
        let welt = self.lies()?;
        let mut w = weltsicht(&welt, konten, &self.nur_mit_platz(boegen)?, r, blick);
        // Das Eigene zuerst: Reicht der Platz nicht, fehlt eher Fremdes.
        w.spieler.sort_by_key(|s| !s.mein);
        // Die Bilder der Spielleitung reisen wie die eines Mitspielers. Nur
        // dafür steht sie kurz in der Liste, zuletzt.
        let mit_leitung = w.leitung.take().map(|l| w.spieler.push(*l)).is_some();
        let bilder_hier: Vec<String> = w.spieler.iter().map(|s| s.profil.bilddatei.clone()).collect();
        let ordner = Bogenordner::neu(&self.daten)?;
        let mut gepaeck = Gepaeck::default();
        // Profilbilder eigener Charaktere, schon unter ihrem Reisenamen.
        let mut fertig: BTreeSet<String> = BTreeSet::new();
        // Erst die Blumen, dann die Steine und erst danach alles, wovon ein
        // Spieler beliebig viel anlegen kann.
        let mut spaeter: Vec<(String, bool, String, Vec<u8>)> = vec![];
        for s in &mut w.spieler {
            let eigener = s.mein;
            for g in s.graeber.iter_mut().filter(|g| !g.fassung.is_empty()) {
                let akte = welt.akten.iter().find(|a| a.id == g.id);
                let ids = akte.and_then(|a| Some((Kennung::parse(&a.bogen).ok()?, Kennung::parse(&g.fassung).ok()?)));
                let Some((bogen, f)) = ids.and_then(|(b, f)| Some((b.clone(), self.lies_fest(&b, &f).ok()?))) else {
                    (g.fassung, g.blume) = (String::new(), false);
                    continue;
                };
                // Sein eigener so, wie er ihn damals sah. Ein Artikel, den er
                // inzwischen nicht mehr sieht, fehlt auch ihm.
                let mut teil = fuer_besucher(&f.spieler, eigener, blick.sieht);
                let mut bilder = vec![];
                for b in crate::bogenreise::bildnamen(&teil.bogen) {
                    if let Some(bytes) = self.archivbild(&bogen, &b).and_then(|p| ablage::lies_bytes(&p).ok()) {
                        let name = reisename(&bytes);
                        benenne_um(&mut teil.bogen, &b, &name);
                        bilder.push((s.konto.clone(), eigener, name, bytes));
                    }
                }
                let text = serde_json::to_string(&teil).expect("immer schreibbar");
                let name = format!("fest-{:016x}.json", crate::archiv::pruefwert(text.as_bytes()));
                if gepaeck.nimm(&name, text.into_bytes(), None) {
                    g.datei = name;
                    spaeter.extend(bilder);
                } else {
                    (g.fassung, g.blume) = (String::new(), false);
                }
            }
        }
        for g in w.spieler.iter_mut().flat_map(|s| &mut s.graeber).filter(|g| !g.bild.is_empty()) {
            let bytes = welt.akten.iter().find(|a| a.id == g.id).and_then(|a| self.bildpfad(a)).and_then(|p| ablage::lies_bytes(&p).ok());
            g.bild = bytes.map(|b| (reisename(&b), b)).filter(|(n, b)| gepaeck.nimm(n, b.clone(), None)).map(|(n, _)| n).unwrap_or_default();
        }
        // Erst alle Steine, dann die großen Szenen.
        fn stein(d: &mut Gedenken) -> &mut String {
            &mut d.stein
        }
        fn szene(d: &mut Gedenken) -> &mut String {
            &mut d.szene
        }
        for welches in [stein as fn(&mut Gedenken) -> &mut String, szene] {
            for bild in w.spieler.iter_mut().flat_map(|s| &mut s.graeber).filter_map(|g| g.gedenken.as_mut()).map(welches).filter(|b| !b.is_empty()) {
                let bytes = self.reisedatei(bild).and_then(|p| ablage::lies_bytes(&p).ok());
                *bild = bytes.map(|b| (reisename(&b), b)).filter(|(n, b)| gepaeck.nimm(n, b.clone(), None)).map(|(n, _)| n).unwrap_or_default();
            }
        }
        // Was ausgesucht ist, dann die eigenen Porträts und das, woraus er selbst
        // aussucht (0.6.15). Zuletzt, wovon andere viel anlegen können.
        for s in &mut w.spieler {
            let zeigt = [s.profil.bilddatei.clone(), s.profil.banner.clone(), s.profil.seitenbild.clone()];
            let mut frei = HOECHSTENS_AUSWAHL;
            // Was er gerade zeigt, bleibt in jedem Fall wählbar.
            s.auswahl.retain(|x| {
                // Eigene Charaktere reisen ohnehin mit und zählen nicht, und
                // Rahmen nehmen den Bildern keinen Platz (0.6.27).
                if x.id.starts_with(EIGEN) || x.art == RAHMEN {
                    return true;
                }
                let platz = frei > 0;
                frei -= usize::from(platz);
                platz || zeigt.contains(&x.bild)
            });
        }
        let bild_von = |wer: &str, bild: &str| -> Option<Vec<u8>> {
            if let Some(ziel) = bild.strip_prefix(AUS_ARTIKEL) {
                return (blick.figur)(ziel).map(|(_, b)| b).filter(|b| !b.is_empty());
            }
            let akte = welt.akten.iter().find(|a| a.id == wer).and_then(|a| self.bildpfad(a));
            let pfad = Kennung::parse(wer).ok().and_then(|k| ordner.bildpfad(&k, bild)).or(akte)?;
            ablage::lies_bytes(&pfad).ok()
        };
        for p in w.spieler.iter_mut().map(|s| &mut s.profil).filter(|p| !p.bildwer.is_empty()) {
            let bytes = bild_von(&std::mem::take(&mut p.bildwer), &p.bilddatei);
            p.bilddatei = bytes.map(|b| (reisename(&b), b)).filter(|(n, b)| gepaeck.nimm(n, b.clone(), None)).map(|(n, _)| n).unwrap_or_default();
            fertig.insert(p.bilddatei.clone());
        }
        let mut nimm = |bild: &mut String| {
            if fertig.contains(bild) {
                return;
            }
            let bytes = self.reisedatei(bild).and_then(|p| ablage::lies_bytes(&p).ok());
            *bild = bytes.map(|b| (reisename(&b), b)).filter(|(n, b)| gepaeck.nimm(n, b.clone(), None)).map(|(n, _)| n).unwrap_or_default();
        };
        for p in w.spieler.iter_mut().map(|s| &mut s.profil) {
            [&mut p.bilddatei, &mut p.banner, &mut p.seitenbild].into_iter().filter(|b| !b.is_empty()).for_each(&mut nimm);
        }
        for (p, hier) in w.spieler.iter_mut().map(|s| &mut s.profil).zip(&bilder_hier) {
            if !p.rahmen.is_empty() {
                nimm(&mut p.rahmen);
            }
            let da = p.bilddatei.clone();
            // Kam das Bild nicht mit, gilt auch sein Ausschnitt nicht.
            behalte_ausschnitt(p, &[&da, if da.is_empty() { "" } else { hier }]);
        }
        let mut spaeter = Some(spaeter);
        for s in &mut w.spieler {
            // Eigenes kommt zuerst, siehe oben. Danach, was dort zurückgestellt wurde.
            if !s.mein {
                for (konto, eigener, name, bytes) in spaeter.take().into_iter().flatten() {
                    gepaeck.nimm(&name, bytes, (!eigener).then_some(&konto));
                }
            }
            let fremd = (!s.mein).then_some(s.konto.as_str());
            let personen = s.profil.aktuell.iter_mut().map(|l| &mut l.person).chain(s.profil.besondere.iter_mut().map(|b| &mut b.person)).chain(s.lebende.iter_mut().map(|l| &mut l.person));
            for p in personen.filter(|p| !p.bild.is_empty()) {
                p.bild = bild_von(&p.bogen, &p.bild).map(|b| (reisename(&b), b)).filter(|(n, b)| gepaeck.nimm(n, b.clone(), fremd)).map(|(n, _)| n).unwrap_or_default();
            }
            for x in s.auswahl.iter_mut().filter(|x| x.art != RAHMEN) {
                let wer = std::mem::take(&mut x.wer);
                let bytes = if wer.is_empty() { self.reisedatei(&x.bild).and_then(|p| ablage::lies_bytes(&p).ok()) } else { bild_von(&wer, &x.bild) };
                x.bild = bytes.map(|b| (reisename(&b), b)).filter(|(n, b)| gepaeck.nimm(n, b.clone(), None)).map(|(n, _)| n).unwrap_or_default();
            }
        }
        for (konto, eigener, name, bytes) in spaeter.into_iter().flatten() {
            gepaeck.nimm(&name, bytes, (!eigener).then_some(&konto));
        }
        for s in &mut w.spieler {
            for x in s.auswahl.iter_mut().filter(|x| x.art == RAHMEN) {
                let bytes = self.reisedatei(&x.bild).and_then(|p| ablage::lies_bytes(&p).ok());
                x.bild = bytes.map(|b| (reisename(&b), b)).filter(|(n, b)| gepaeck.nimm(n, b.clone(), None)).map(|(n, _)| n).unwrap_or_default();
            }
            s.auswahl.retain(|x| !x.bild.is_empty());
        }
        if mit_leitung {
            w.leitung = w.spieler.pop().map(Box::new);
            // Auch die Kennung eines geheimen Artikels geht niemanden etwas an.
            w.leitung.iter_mut().flat_map(|l| &mut l.profil.besondere).for_each(|b| b.person.bogen.clear());
            self.nenne_leitung(&mut w);
        }
        w.dateien = gepaeck.folge.iter().map(|n| Weltangabe { name: n.clone(), groesse: gepaeck.dateien[n].len() }).collect();
        let mut dateien = gepaeck.dateien;
        if let Some(s) = w.spieler.iter_mut().find(|s| s.mein) {
            self.trage_feste_ein(s, boegen, blick.sieht, &mut dateien)?;
        }
        self.trage_kampagnen_ein(&mut w, blick.konto, boegen)?;
        Ok((w, dateien))
    }

    /// Die festen Fassungen seiner eigenen Charaktere (0.6.26). Sie reisen im
    /// Fach des jeweiligen Bogens und stehen darum nicht in [`Weltsicht::dateien`].
    fn trage_feste_ein(&self, s: &mut Spielersicht, boegen: &[Bogen], sieht: &dyn Fn(&str) -> bool, dateien: &mut BTreeMap<String, Vec<u8>>) -> Ergebnis<()> {
        let kampagnen = Kampagnenordner::neu(&self.daten)?.lesbare();
        let ordner = Bogenordner::neu(&self.daten)?;
        for b in boegen.iter().filter(|b| b.besitzer == s.konto && b.art != PROFIL) {
            let (id, mut platz) = (b.id.to_string(), HOECHSTENS_JE_BOGEN);
            let tage = crate::lebenslauf::aufstiegstage(&b.aufstiege, &ordner.verlauf(&b.id));
            s.aufstiege.extend(tage.into_iter().map(|(level, am)| Aufstiegstag { bogen: id.clone(), level, am }));
            for kopf in self.feste(&b.id) {
                let Ok(f) = self.lies_fest(&b.id, &kopf.id) else { continue };
                // Was damals einem anderen gehörte, war nie für ihn bestimmt.
                if f.leitung.bogen.besitzer != s.konto {
                    continue;
                }
                let mut teil = fuer_besucher(&f.spieler, true, sieht);
                let mut bilder = vec![];
                for alt in crate::bogenreise::bildnamen(&teil.bogen) {
                    if let Some(bytes) = self.archivbild(&b.id, &alt).and_then(|p| ablage::lies_bytes(&p).ok()) {
                        let name = reisename(&bytes);
                        benenne_um(&mut teil.bogen, &alt, &name);
                        if !bilder.contains(&name) {
                            bilder.push(name.clone());
                            dateien.insert(name, bytes);
                        }
                    }
                }
                let text = serde_json::to_string(&teil).expect("immer schreibbar");
                let datei = format!("fest-{:016x}.json", crate::archiv::pruefwert(text.as_bytes()));
                // Von einer Kampagne, die erst vorbereitet wird, erfährt er nichts.
                let geheim = kampagnen.iter().any(|k| k.id.als_str() == f.kampagne && k.stand == kampagne::VORBEREITUNG);
                let (kampagne, kampagnenname) = if geheim { Default::default() } else { (f.kampagne, f.kampagnenname) };
                let name = if f.name_offen && !geheim || f.name == "Gefallen" || f.name == "Im Ruhestand" { f.name } else { String::new() };
                let zeile = Festzeile { bogen: id.clone(), id: kopf.id.to_string(), name, am: f.am, level: kopf.level, kampagne, kampagnenname, datei: datei.clone(), groesse: text.len(), bilder };
                let braucht = zeile.namen().len();
                if braucht > platz {
                    break;
                }
                platz -= braucht;
                dateien.insert(datei, text.into_bytes());
                s.feste.push(zeile);
            }
        }
        Ok(())
    }

    /// Die Kampagnen jedes Spielers, soweit `blick` davon wissen darf.
    pub fn trage_kampagnen_ein(&self, w: &mut Weltsicht, blick: &str, boegen: &[Bogen]) -> Ergebnis<()> {
        let kampagnen = Kampagnenordner::neu(&self.daten)?.lesbare();
        let akten = self.lies()?.akten;
        let alle: BTreeMap<String, Bogen> = boegen.iter().map(|b| (b.id.to_string(), b.clone())).collect();
        for s in &mut w.spieler {
            let nah = blick.is_empty() || s.mein;
            if nah || !s.profil.bloecke.iter().any(|b| b == "-kampagnen") {
                s.kampagnen = crate::lebenslauf::profilkampagnen(&kampagnen, &alle, &akten, &s.konto, blick);
            }
        }
        Ok(())
    }

    /// Eine Datei, wie sie bei einem Spieler ankam.
    pub fn reisedatei(&self, name: &str) -> Option<PathBuf> {
        kurzname(name)?;
        Some(self.daten.wurzel.join(ORDNER).join(name)).filter(|p| p.is_file())
    }

    /// Legt beim Spieler eine angekommene Datei ab.
    pub(crate) fn schreibe_reisedatei(&self, name: &str, bytes: &[u8]) -> Ergebnis<()> {
        let passt = kurzname(name).is_some() && if name.ends_with(".jpg") { bytes.starts_with(&[0xFF, 0xD8, 0xFF]) } else { serde_json::from_slice::<Festteil>(bytes).is_ok() };
        if !passt {
            return Err(kaputt("Diese Datei kennt die App nicht."));
        }
        schreibe_bild(&self.daten, &self.daten.wurzel.join(ORDNER).join(name), bytes)
    }

    /// Räumt beim Spieler weg, was seine Sicht nicht mehr nennt, etwa nach
    /// einer weggenommenen Blume.
    pub(crate) fn raeume_reisedateien(&self, bleibt: &BTreeSet<&str>) -> bool {
        let mut weg = false;
        for d in std::fs::read_dir(self.daten.wurzel.join(ORDNER)).into_iter().flatten().flatten() {
            let name = d.file_name().to_string_lossy().into_owned();
            if kurzname(&name).is_some() && !bleibt.contains(name.as_str()) {
                weg |= crate::platte::remove_file(d.path()).is_ok();
            }
        }
        weg
    }

    /// Legt ein Bild für ein Grab ohne Bogen ab und liefert seinen Namen.
    pub fn lege_bild(&self, jpeg: &[u8]) -> Ergebnis<String> {
        if !jpeg.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Err(kaputt("Dieses Bild kennt die App nicht."));
        }
        let name = format!("bild-{}.jpg", Kennung::neu().als_str());
        schreibe_bild(&self.daten, &self.daten.wurzel.join(ORDNER).join(&name), jpeg)?;
        Ok(name)
    }

    /// Setzt den Stand eines Charakters. Ein gefallener bekommt eine feste
    /// Fassung und ein Grab; wer zurückkommt, verliert nur das Grab. Wer das
    /// ruft, ist die Spielleitung und hält die Schreibsperre. `r` sind die Grundregeln.
    pub fn setze_stand(&self, r: &Regelwerk, id: &Kennung, stand: &str, wie: &Abschied, sieht: &dyn Fn(&str) -> bool, s: Schreiber) -> Ergebnis<Bogen> {
        if !["", GEFALLEN, RUHESTAND].contains(&stand) {
            return Err(kaputt("Diesen Stand kennt die App nicht."));
        }
        let boegen = Bogenordner::neu(&self.daten)?;
        let da = boegen.lies(id)?;
        if da.art != "charakter" {
            return Err(kaputt("Das geht nur bei einem Charakter."));
        }
        if da.zustand == stand {
            return Ok(da);
        }
        let mut welt = self.lies()?;
        let vorher = welt.clone();
        if !stand.is_empty() {
            // Erst die Fassung, dann alles andere: Scheitert sie, hat sich nichts geändert.
            let f = self.friere(r, &da, if stand == GEFALLEN { "Gefallen" } else { "Im Ruhestand" }, sieht, Timestamp::now().as_millisecond())?;
            self.lege_fest_ab(&f)?;
            if stand == GEFALLEN && !matches!(da.besitzer.as_str(), "" | SPIELLEITUNG) {
                welt.akten.retain(|g| g.bogen != id.als_str());
                welt.akten.push(Akte {
                    // Eine eigene Kennung: Die des Bogens bliebe Besuchern sonst nicht verborgen.
                    id: Kennung::neu().to_string(),
                    spieler: da.besitzer.clone(),
                    stand: GEFALLEN.into(),
                    name: da.name.clone(),
                    bild: da.bild.clone(),
                    todestag: wie.todestag.trim().into(),
                    artikel: if wie.artikel.is_empty() { artikel_von(&da) } else { wie.artikel.clone() },
                    bogen: id.to_string(),
                    fassung: f.id.to_string(),
                    gemeldet: if wie.melden { f.am } else { 0 },
                    kampagnen: self.nur_mit_platz(std::slice::from_ref(&da))?.remove(0).kampagnen.iter().filter_map(|k| k.split('/').next()).map(|k| Verweis { id: k.into(), ..Default::default() }).collect(),
                    nr: welt.freier_platz(&da.besitzer),
                    ..Default::default()
                });
            }
        }
        if stand != GEFALLEN {
            welt.akten.retain(|g| g.bogen != id.als_str());
        }
        // Die Blume gehört zu diesem Grab. Ein späteres beginnt ohne.
        let neu = Bogen { zustand: stand.into(), blume: da.blume && stand == GEFALLEN, ..da.clone() };
        let neu = boegen.speichere(Some(&da), &neu, s)?;
        if welt != vorher {
            self.speichere(&vorher, &welt, s)?;
        }
        Ok(neu)
    }
}

/// Verschlüsselt selbst, wie [`schreibe_verschluesselt`] es mit Text tut.
fn schreibe_bild(daten: &Datenordner, pfad: &std::path::Path, bytes: &[u8]) -> Ergebnis<()> {
    // Ist der Ordner geschützt und gerade gesperrt, schreibt niemand offen hinein.
    if crate::krypto::schreibschluessel(pfad).is_none() && daten.schutzstand()?.verschluesselung {
        return Err(Fehler::Gesperrt);
    }
    if let Some(o) = pfad.parent() {
        crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
    }
    ablage::schreibe_atomar(pfad, bytes)
}

#[cfg(test)]
#[path = "spielerwelt_tests.rs"]
mod tests;
