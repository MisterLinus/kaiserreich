//! Was das Hauptmenü braucht: seine Einstellungen, die Hintergründe, die
//! Menümusik und die zuletzt offenen Tabs für „Weiter“.
//!
//! Die Hintergründe gehören keinem Arbeitsbereich, sondern dem Datenordner.
//! Ablage im Datenordner:
//!
//! ```text
//! hauptmenue/                    Bilder und Videos, die das Menü zeigt
//!   hintergruende.toml           Reihenfolge, an oder aus, Markierung
//!   <Bild>.effekte.toml          bewegte Effekte zu einem Bild
//!   standbilder/<Video>.<Endung> das Standbild zu einem Video, etwa
//!                                Sturm.webm.png
//!   4k/<Video>.<Endung>          die 4K-Fassung eines Videos, etwa
//!                                Sturm.mp4.mp4
//!   lang/<Video>/                eine lange Fassung mit eigenem Ton, die man
//!                                statt des Videos wählen kann: film.mp4,
//!                                wahlweise film-4k.mp4, szene.json und die
//!                                Bilder und Klänge dazu
//! musik/hauptmenue/              Musikstücke für das Menü
//! sitzung.toml                   zuletzt offene Tabs
//! ```
//!
//! Bis Ende 2026 lagen die Hintergründe je Arbeitsbereich in
//! `<Arbeitsbereich>/hauptmenue/`. Solche Dateien zieht die App beim ersten
//! Lesen von selbst in den gemeinsamen Ordner um; der Name des Bereichs wird
//! ihre Markierung.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::dateiname::{dateiname, freier_pfad, vergleichsform};
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::FORMATVERSION;

pub const MENUE_ORDNER: &str = "hauptmenue";
/// Ausweichname, falls ein Arbeitsbereich schon den Ordner „hauptmenue“ belegt.
const MENUE_ORDNER_AUSWEICH: &str = "hauptmenue-hintergruende";
const LISTE_DATEI: &str = "hintergruende.toml";
const STANDBILD_ORDNER: &str = "standbilder";
const VIERK_ORDNER: &str = "4k";
const LANG_ORDNER: &str = "lang";
/// Die feste Benennung in einer langen Fassung (0.5.4).
const LANG_FILM: &str = "film.mp4";
const LANG_VIERK: &str = "film-4k.mp4";
const LANG_SZENE: &str = "szene.json";
/// So lang darf eine Markierung höchstens sein.
pub const MARKIERUNG_MAX: usize = 60;
const MUSIK_ORDNER: [&str; 2] = ["musik", "hauptmenue"];
const SITZUNG_DATEI: &str = "sitzung.toml";

const BILD_ENDUNGEN: &[&str] = &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp"];
const VIDEO_ENDUNGEN: &[&str] = &["mp4", "webm"];
const MUSIK_ENDUNGEN: &[&str] = &["mp3", "ogg", "oga", "opus", "wav", "flac", "m4a"];

pub const TAKT_MIN: u32 = 3;
pub const TAKT_MAX: u32 = 600;

fn wahr() -> bool {
    true
}
fn standard_takt() -> u32 {
    10
}
fn standard_lautstaerke() -> u8 {
    40
}

/// Womit dieser PC ein Video zeigt (0.5.3). Fehlt eine Fassung oder startet
/// sie nicht, nimmt die Oberfläche die nächste: 4K, 1080p, Standbild.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fassung {
    #[serde(rename = "4k")]
    VierK,
    #[default]
    #[serde(rename = "1080p")]
    FullHd,
    #[serde(rename = "standbild")]
    Standbild,
}

/// Einstellungen des Hauptmenüs, Abschnitt `[hauptmenue]` der Einstellungen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hauptmenue {
    /// Ob die Hintergründe wechseln. Aus: Es bleibt beim ersten Bild.
    #[serde(default = "wahr")]
    pub wechsel: bool,
    /// Sekunden, bis der nächste Hintergrund erscheint.
    #[serde(default = "standard_takt")]
    pub takt: u32,
    /// Ob die Musik im Hauptmenü läuft.
    #[serde(default = "wahr")]
    pub musik: bool,
    /// Ob dieselben Stücke auch im Wiki laufen (0.5.1).
    #[serde(default)]
    pub musik_wiki: bool,
    /// 0 bis 100
    #[serde(default = "standard_lautstaerke")]
    pub lautstaerke: u8,
    /// Ob bewegte Effekte über den Hintergründen laufen.
    #[serde(default = "wahr")]
    pub effekte: bool,
    /// Zeigt nur Hintergründe mit dieser Markierung. Leer: alle.
    #[serde(default)]
    pub markierung: String,
    /// Zeigt die Hintergründe in zufälliger Reihenfolge. Gemischt wird
    /// einmal beim Start der App; bis zum nächsten Start bleibt es dabei.
    #[serde(default)]
    pub zufaellig: bool,
    /// Gilt nur für diesen PC und reist nicht mit dem Konto (0.5.3).
    #[serde(default)]
    pub fassung: Fassung,
    /// Videos (Dateinamen), statt derer dieser PC die lange Fassung zeigt.
    /// Reist ebenfalls nicht mit dem Konto (0.5.4).
    /// Seit 0.6.27 nur noch gelesen, siehe `uebernimm_lang`.
    #[serde(default)]
    pub lang: Vec<String>,
    /// Das Video (Dateiname), dessen lange, interaktive Fassung dieser PC
    /// dauerhaft zeigt (0.6.27). Leer: Es gilt `fassung`. Ein eigenes Feld,
    /// weil ältere Apps an einem unbekannten Wert in `fassung` scheitern.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub interaktiv: String,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Hauptmenue {
    fn default() -> Self {
        Self {
            wechsel: true,
            takt: standard_takt(),
            musik: true,
            musik_wiki: false,
            lautstaerke: standard_lautstaerke(),
            effekte: true,
            markierung: String::new(),
            zufaellig: false,
            fassung: Fassung::default(),
            lang: Vec::new(),
            interaktiv: String::new(),
            weitere: toml::Table::new(),
        }
    }
}

/// Eine Markierung ohne überflüssige Leerzeichen und nicht zu lang.
pub fn markierung(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MARKIERUNG_MAX).collect()
}

impl Hauptmenue {
    pub fn bereinigt(mut self) -> Self {
        self.takt = self.takt.clamp(TAKT_MIN, TAKT_MAX);
        self.lautstaerke = self.lautstaerke.min(100);
        self.markierung = markierung(&self.markierung);
        self.lang.sort();
        self.lang.dedup();
        self
    }

    /// Bis 0.6.26 schaltete man lange Fassungen je Video ein, und sie
    /// wechselten sich mit den anderen ab. Jetzt ist es eine der vier Arten:
    /// Die erste, die es in `vorhanden` noch gibt, bleibt stehen. Wer nur
    /// Standbilder zeigte, sah nie eine und bleibt dabei.
    pub fn uebernimm_lang<'a>(mut self, vorhanden: impl IntoIterator<Item = &'a str>) -> Self {
        let alt = std::mem::take(&mut self.lang);
        if self.interaktiv.is_empty()
            && self.fassung != Fassung::Standbild
            && let Some(name) = vorhanden.into_iter().find(|v| alt.iter().any(|a| vergleichsform(a) == vergleichsform(v)))
        {
            self.interaktiv = name.to_string();
        }
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Medienart {
    Bild,
    Video,
}

/// Die lange Fassung eines Videos (0.5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Langfassung {
    pub ordner: PathBuf,
    pub film: PathBuf,
    pub vierk: Option<PathBuf>,
    /// Was über dem Film läuft und klingt. Die App deutet es in der Oberfläche.
    pub szene: Option<serde_json::Value>,
    /// Alles zusammen ohne die 4K-Fassung, in Byte: So viel lädt ein Spieler.
    pub groesse: u64,
}

/// Ein Hintergrund des Hauptmenüs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menuehintergrund {
    pub pfad: PathBuf,
    pub art: Medienart,
    /// Ausgeschaltete Hintergründe bleiben in der Liste, das Menü zeigt sie nicht.
    pub an: bool,
    /// Frei gewählt, etwa der Name einer Kampagne. Leer: keine.
    pub markierung: String,
    /// Bei einem Video: das Bild für den Sparmodus und für Spieler ohne Video.
    pub standbild: Option<PathBuf>,
    /// Bei einem Video: seine Fassung in 4K (0.5.3).
    pub vierk: Option<PathBuf>,
    /// Ob Spieler das Video bekommen; sonst nur das Standbild (0.5.3).
    pub spieler: bool,
}

/// Ein Hintergrund in der Liste: Reihenfolge, an oder aus, Markierung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Listeneintrag {
    /// Dateiname im Ordner der Hintergründe.
    pub datei: String,
    #[serde(default = "wahr")]
    pub an: bool,
    #[serde(default)]
    pub markierung: String,
    /// Bei einem Video: ob Spieler es bekommen (0.5.3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spieler: bool,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Listeneintrag {
    pub fn neu(datei: &str, an: bool, markierung: &str) -> Self {
        Self { datei: datei.to_string(), an, markierung: self::markierung(markierung), spieler: false, weitere: toml::Table::new() }
    }

    fn zu(h: &Menuehintergrund) -> Self {
        Self { spieler: h.spieler, ..Self::neu(&h.pfad.file_name().unwrap_or_default().to_string_lossy(), h.an, &h.markierung) }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Liste {
    formatversion: u32,
    #[serde(default, rename = "hintergrund")]
    eintraege: Vec<Listeneintrag>,
    #[serde(flatten)]
    weitere: toml::Table,
}

pub(crate) fn endung(pfad: &Path) -> String {
    pfad.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

pub(crate) fn medienart(pfad: &Path) -> Option<Medienart> {
    let endung = endung(pfad);
    if BILD_ENDUNGEN.contains(&endung.as_str()) {
        Some(Medienart::Bild)
    } else if VIDEO_ENDUNGEN.contains(&endung.as_str()) {
        Some(Medienart::Video)
    } else {
        None
    }
}

/// Was in einer langen Fassung liegen darf (0.5.4).
fn gehoert_zur_langfassung(pfad: &Path) -> bool {
    let name = pfad.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    [LANG_FILM, LANG_VIERK, LANG_SZENE].contains(&name.as_str()) || medienart(pfad) == Some(Medienart::Bild) || MUSIK_ENDUNGEN.contains(&endung(pfad).as_str())
}

fn ist_lang_vierk(pfad: &Path) -> bool {
    pfad.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(LANG_VIERK))
}

/// Die Dateien eines Ordners, nach Namen sortiert. Fehlt er, ist die Liste leer.
pub(crate) fn dateien(ordner: &Path) -> Vec<PathBuf> {
    let mut liste: Vec<PathBuf> =
        fs::read_dir(ordner).map(|e| e.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect()).unwrap_or_default();
    liste.sort_by_key(|p| vergleichsform(&p.file_name().unwrap_or_default().to_string_lossy()));
    liste
}

impl Arbeitsbereich {
    /// Wo dieser Bereich früher eigene Hintergründe hatte. Die App liest
    /// den Ordner nur noch, um sie in den gemeinsamen Ordner umzuziehen.
    pub fn menue_ordner(&self) -> PathBuf {
        self.ordner.join(MENUE_ORDNER)
    }
}

/// Die zuletzt offenen Tabs einer Hälfte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sitzungsbereich {
    /// Namen der Seiten in der Reihenfolge der Tabs.
    #[serde(default)]
    pub tabs: Vec<String>,
    /// Stelle des Tabs, der zu sehen war.
    #[serde(default)]
    pub aktiv: usize,
    /// So viele Tabs von links sind angeheftet (0.5.3).
    #[serde(default, skip_serializing_if = "keine")]
    pub angeheftet: usize,
}

fn keine(n: &usize) -> bool {
    *n == 0
}

fn halb() -> u8 {
    50
}

/// Was beim letzten Mal offen war. „Weiter“ im Hauptmenü stellt es wieder her.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sitzung {
    pub formatversion: u32,
    #[serde(default)]
    pub bereiche: Vec<Sitzungsbereich>,
    #[serde(default)]
    pub fokus: usize,
    /// Breite der linken Hälfte in Prozent.
    #[serde(default = "halb")]
    pub anteil: u8,
    /// Die gelösten Fenster mit ihren Tabs und ihrem Platz.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fenster: Vec<Sitzungsfenster>,
}

/// Höchstens so viele gelöste Fenster merkt sich die App.
pub const FENSTER_MAX: usize = 12;

/// Ein gelöstes Fenster: was darin offen war und wo es stand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sitzungsfenster {
    #[serde(default)]
    pub bereiche: Vec<Sitzungsbereich>,
    #[serde(default)]
    pub fokus: usize,
    #[serde(default = "halb")]
    pub anteil: u8,
    /// Linke obere Ecke in Bildschirmpunkten. Fehlt sie, wählt Windows den Platz.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
    #[serde(default = "fensterbreite")]
    pub breite: u32,
    #[serde(default = "fensterhoehe")]
    pub hoehe: u32,
    #[serde(default)]
    pub maximiert: bool,
}

fn fensterbreite() -> u32 {
    1000
}
fn fensterhoehe() -> u32 {
    700
}

impl Sitzungsfenster {
    /// Ein frisch gelöstes Fenster mit einer einzigen Seite.
    pub fn mit_seite(seite: &str) -> Self {
        Self {
            bereiche: vec![Sitzungsbereich { tabs: vec![seite.to_string()], aktiv: 0, angeheftet: 0 }],
            fokus: 0,
            anteil: halb(),
            x: None,
            y: None,
            breite: fensterbreite(),
            hoehe: fensterhoehe(),
            maximiert: false,
        }
    }

    /// Die Tabs dieses Fensters in der Form, die auch das Hauptfenster nutzt.
    pub fn tabs(&self) -> Sitzung {
        Sitzung {
            formatversion: FORMATVERSION,
            bereiche: self.bereiche.clone(),
            fokus: self.fokus,
            anteil: self.anteil,
            fenster: Vec::new(),
        }
    }

    /// Übernimmt neue Tabs, der Platz bleibt.
    pub fn mit_tabs(mut self, tabs: Sitzung) -> Self {
        self.bereiche = tabs.bereiche;
        self.fokus = tabs.fokus;
        self.anteil = tabs.anteil;
        self
    }

    fn bereinigt(mut self) -> Option<Self> {
        let tabs = self.tabs().bereinigt()?;
        self.breite = self.breite.clamp(640, 20_000);
        self.hoehe = self.hoehe.clamp(480, 20_000);
        Some(self.mit_tabs(tabs))
    }
}

/// Namen von Seiten sind kurz und bestehen nur aus einfachen Zeichen.
pub fn seite_gueltig(seite: &str) -> bool {
    (1..=80).contains(&seite.len()) && seite.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b":_-".contains(&b))
}

impl Sitzung {
    /// Entfernt alles Unbrauchbare. Bleibt nichts übrig, gibt es keine Sitzung.
    pub fn bereinigt(mut self) -> Option<Self> {
        self.formatversion = FORMATVERSION;
        for bereich in &mut self.bereiche {
            let aktiv = bereich.tabs.get(bereich.aktiv).cloned();
            bereich.angeheftet = bereich.tabs.iter().take(bereich.angeheftet).filter(|s| seite_gueltig(s)).count().min(50);
            bereich.tabs.retain(|s| seite_gueltig(s));
            bereich.tabs.truncate(50);
            bereich.aktiv = aktiv.and_then(|a| bereich.tabs.iter().position(|s| *s == a)).unwrap_or(0);
        }
        self.bereiche.retain(|b| !b.tabs.is_empty());
        self.bereiche.truncate(2);
        self.fokus = self.fokus.min(self.bereiche.len().saturating_sub(1));
        self.anteil = self.anteil.clamp(20, 80);
        self.fenster = self.fenster.into_iter().filter_map(Sitzungsfenster::bereinigt).take(FENSTER_MAX).collect();
        (!self.bereiche.is_empty()).then_some(self)
    }
}

impl Datenordner {
    /// Der Ordner mit den Hintergründen des Hauptmenüs. Heißt ausnahmsweise
    /// ein Arbeitsbereich „hauptmenue“, weicht die App auf einen anderen
    /// Namen aus, damit sich beides nicht in die Quere kommt.
    pub fn menue_ordner(&self) -> PathBuf {
        let ordner = self.wurzel.join(MENUE_ORDNER);
        if ordner.join(crate::datenordner::ARBEITSBEREICH_DATEI).is_file() { self.wurzel.join(MENUE_ORDNER_AUSWEICH) } else { ordner }
    }

    fn lies_liste(&self) -> Vec<Listeneintrag> {
        let Ok(text) = ablage::lies_text(&self.menue_ordner().join(LISTE_DATEI)) else { return Vec::new() };
        match toml::from_str::<Liste>(&text) {
            Ok(liste) if liste.formatversion <= FORMATVERSION => liste.eintraege,
            _ => Vec::new(),
        }
    }

    fn schreibe_liste(&self, eintraege: &[Listeneintrag]) -> Ergebnis<()> {
        self.stelle_wurzel_sicher()?;
        let ordner = self.menue_ordner();
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let liste = Liste { formatversion: FORMATVERSION, eintraege: eintraege.to_vec(), weitere: toml::Table::new() };
        let text = toml::to_string(&liste).expect("Eine Liste ist immer schreibbar");
        ablage::schreibe_atomar(&ordner.join(LISTE_DATEI), text.as_bytes())
    }

    /// Alle Hintergründe in ihrer Reihenfolge, auch die ausgeschalteten.
    /// Dateien, die jemand von Hand in den Ordner gelegt hat, stehen hinten
    /// und sind an. Alte Hintergründe aus den Arbeitsbereichen ziehen dabei
    /// einmalig um.
    pub fn alle_menue_hintergruende(&self) -> Vec<Menuehintergrund> {
        let _ = self.ziehe_alte_hintergruende_um();
        let mut dateien: Vec<PathBuf> = dateien(&self.menue_ordner()).into_iter().filter(|p| medienart(p).is_some()).collect();
        let mut liste = Vec::new();
        for eintrag in self.lies_liste() {
            let gesucht = vergleichsform(&eintrag.datei);
            if let Some(stelle) = dateien.iter().position(|p| vergleichsform(&p.file_name().unwrap_or_default().to_string_lossy()) == gesucht) {
                let pfad = dateien.remove(stelle);
                liste.push(self.hintergrund(pfad, eintrag.an, markierung(&eintrag.markierung), eintrag.spieler));
            }
        }
        liste.extend(dateien.into_iter().map(|pfad| self.hintergrund(pfad, true, String::new(), false)));
        liste
    }

    fn hintergrund(&self, pfad: PathBuf, an: bool, markierung: String, spieler: bool) -> Menuehintergrund {
        let art = medienart(&pfad).unwrap_or(Medienart::Bild);
        let (standbild, vierk) = (self.standbild_zu(&pfad), self.vierk_zu(&pfad));
        Menuehintergrund { pfad, art, an, markierung, standbild, vierk, spieler: spieler && art == Medienart::Video }
    }

    /// Die Hintergründe, die das Hauptmenü zeigt: eingeschaltet und, wenn
    /// eine Markierung gewählt ist, nur die mit dieser Markierung.
    pub fn menue_hintergruende(&self, nur_markierung: &str) -> Vec<Menuehintergrund> {
        let filter = vergleichsform(&markierung(nur_markierung));
        self.alle_menue_hintergruende().into_iter().filter(|h| h.an && (filter.is_empty() || vergleichsform(&h.markierung) == filter)).collect()
    }

    /// Wie [`Self::uebernimm_menue_hintergrund`] eine Datei nennen wird. Wer
    /// vorher eine Sperre einträgt (0.6.27), braucht den Namen schon.
    pub fn menue_zielname(&self, quelle: &Path) -> String {
        let stamm = quelle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        freier_pfad(&self.menue_ordner(), &dateiname(&stamm), &endung(quelle)).file_name().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// Kopiert ein Bild oder Video in den Ordner der Hintergründe und hängt
    /// es hinten an. Die Ursprungsdatei bleibt unberührt; eine Effektdatei
    /// daneben kommt mit.
    pub fn uebernimm_menue_hintergrund(&self, quelle: &Path, markierung: &str) -> Ergebnis<PathBuf> {
        if !quelle.is_file() || medienart(quelle).is_none() {
            return Err(Fehler::KeinBild(quelle.to_path_buf()));
        }
        self.stelle_wurzel_sicher()?;
        let ordner = self.menue_ordner();
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let stamm = quelle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let ziel = freier_pfad(&ordner, &dateiname(&stamm), &endung(quelle));
        ablage::uebernimm(quelle, &ziel, ablage::Zustand::WieAmPlatz)?;
        crate::effekte::uebernimm(quelle, &ziel);
        let mut liste = self.liste_wie_gezeigt();
        let name = ziel.file_name().unwrap_or_default().to_string_lossy().into_owned();
        liste.retain(|e| vergleichsform(&e.datei) != vergleichsform(&name));
        liste.push(Listeneintrag::neu(&name, true, markierung));
        self.schreibe_liste(&liste)?;
        Ok(ziel)
    }

    /// Das Standbild zu einem Video. Es liegt in einem Unterordner und trägt
    /// den ganzen Namen des Videos; so taucht es nie selbst als Hintergrund
    /// auf und findet nach dem Zurückholen des Videos wieder zu ihm.
    pub fn standbild_zu(&self, video: &Path) -> Option<PathBuf> {
        self.beigabe(video, STANDBILD_ORDNER, Medienart::Bild)
    }

    /// Die 4K-Fassung eines Videos, abgelegt wie sein Standbild (0.5.3).
    pub fn vierk_zu(&self, video: &Path) -> Option<PathBuf> {
        self.beigabe(video, VIERK_ORDNER, Medienart::Video)
    }

    fn beigabe(&self, video: &Path, ordner: &str, art: Medienart) -> Option<PathBuf> {
        if medienart(video) != Some(Medienart::Video) {
            return None;
        }
        let gesucht = vergleichsform(&video.file_name()?.to_string_lossy());
        dateien(&self.menue_ordner().join(ordner))
            .into_iter()
            .filter(|p| medienart(p) == Some(art))
            .find(|p| p.file_stem().is_some_and(|s| vergleichsform(&s.to_string_lossy()) == gesucht))
    }

    /// Der Ordner mit der langen Fassung eines Videos.
    fn lang_ordner(&self, video: &Path) -> Option<PathBuf> {
        if medienart(video) != Some(Medienart::Video) {
            return None;
        }
        let gesucht = vergleichsform(&video.file_name()?.to_string_lossy());
        fs::read_dir(self.menue_ordner().join(LANG_ORDNER))
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.is_dir() && p.file_name().is_some_and(|n| vergleichsform(&n.to_string_lossy()) == gesucht))
    }

    /// Die lange Fassung eines Videos (0.5.4). Ohne `film.mp4` gibt es keine.
    pub fn lang_zu(&self, video: &Path) -> Option<Langfassung> {
        let ordner = self.lang_ordner(video)?;
        let film = Some(ordner.join(LANG_FILM)).filter(|p| p.is_file())?;
        let szene = ablage::lies_text(&ordner.join(LANG_SZENE)).ok().and_then(|t| serde_json::from_str(&t).ok());
        let groesse = dateien(&ordner).iter().filter(|p| gehoert_zur_langfassung(p) && !ist_lang_vierk(p)).filter_map(|p| fs::metadata(p).ok()).map(|m| m.len()).sum();
        Some(Langfassung { vierk: Some(ordner.join(LANG_VIERK)).filter(|p| p.is_file()), ordner, film, szene, groesse })
    }

    /// Kopiert einen Ordner als lange Fassung zu einem Video. Er muss
    /// `film.mp4` enthalten; übernommen werden nur Bilder, Klänge, die Filme
    /// und `szene.json`. Eine bisherige Fassung kommt in den Papierkorb.
    pub fn setze_lang(&self, video: &Path, quelle: &Path) -> Ergebnis<Langfassung> {
        self.pruefe_menue_video(video)?;
        if !quelle.join(LANG_FILM).is_file() {
            return Err(Fehler::KeineLangfassung(quelle.to_path_buf()));
        }
        if let Ok(text) = ablage::lies_text(&quelle.join(LANG_SZENE))
            && serde_json::from_str::<serde_json::Value>(&text).is_err()
        {
            return Err(Fehler::KeineLangfassung(quelle.to_path_buf()));
        }
        let unter = self.menue_ordner().join(LANG_ORDNER);
        let name = video.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // Erst die Kopie, dann der Tausch: Scheitert sie, bleibt die bisherige.
        let neu = unter.join(format!("{name}.neu"));
        let kopiere = || -> Ergebnis<()> {
            let _ = crate::platte::remove_dir_all(&neu);
            crate::platte::create_dir_all(&neu).map_err(Fehler::datei(&neu))?;
            for datei in dateien(quelle).iter().filter(|p| gehoert_zur_langfassung(p)) {
                ablage::uebernimm(datei, &neu.join(datei.file_name().unwrap_or_default()), ablage::Zustand::WieAmPlatz)?;
            }
            self.entferne_lang(video)
        };
        if let Err(f) = kopiere() {
            let _ = crate::platte::remove_dir_all(&neu);
            return Err(f);
        }
        let ziel = unter.join(&name);
        ablage::benenne_um(&neu, &ziel).map_err(Fehler::datei(&ziel))?;
        self.lang_zu(video).ok_or(Fehler::KeinHintergrund)
    }

    /// Legt die lange Fassung eines Videos in den Papierkorb.
    pub fn entferne_lang(&self, video: &Path) -> Ergebnis<()> {
        self.pruefe_menue_video(video)?;
        if let Some(alt) = self.lang_ordner(video) {
            self.wirf_weg(&alt, crate::papierkorb::Art::Hintergrund)?;
        }
        Ok(())
    }

    /// Die langen Fassungen, die Spieler auf Wunsch laden können: die der
    /// eingeschalteten und freigeschalteten Videos, ohne 4K. Je Video die
    /// Dateien mit ihrem Platz im Ordner der Hintergründe.
    pub(crate) fn langfassungen_fuer_spieler(&self) -> Vec<(String, Vec<(String, PathBuf)>)> {
        let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.alle_menue_hintergruende()
            .iter()
            .filter(|h| h.an && h.spieler)
            .filter_map(|h| {
                let ordner = self.lang_ordner(&h.pfad).filter(|o| o.join(LANG_FILM).is_file())?;
                let video = name(&h.pfad);
                let alles = dateien(&ordner)
                    .into_iter()
                    .filter(|p| gehoert_zur_langfassung(p) && !ist_lang_vierk(p))
                    .map(|p| (format!("{LANG_ORDNER}/{video}/{}", name(&p)), p))
                    .collect();
                Some((video, alles))
            })
            .collect()
    }

    /// Nur Videos aus dem Ordner der Hintergründe bekommen ein Standbild oder eine 4K-Fassung.
    fn pruefe_menue_video(&self, video: &Path) -> Ergebnis<()> {
        let bekannt = video.parent() == Some(self.menue_ordner().as_path()) && video.is_file() && medienart(video) == Some(Medienart::Video);
        if bekannt { Ok(()) } else { Err(Fehler::KeinHintergrund) }
    }

    /// Kopiert ein Bild als Standbild zu einem Video. Ein bisheriges kommt
    /// in den Papierkorb, die Ursprungsdatei bleibt unberührt.
    pub fn setze_standbild(&self, video: &Path, quelle: &Path) -> Ergebnis<PathBuf> {
        self.setze_beigabe(video, quelle, STANDBILD_ORDNER, Medienart::Bild)
    }

    /// Kopiert ein Video als 4K-Fassung zu einem Video.
    pub fn setze_vierk(&self, video: &Path, quelle: &Path) -> Ergebnis<PathBuf> {
        self.setze_beigabe(video, quelle, VIERK_ORDNER, Medienart::Video)
    }

    fn setze_beigabe(&self, video: &Path, quelle: &Path, unter: &str, art: Medienart) -> Ergebnis<PathBuf> {
        self.pruefe_menue_video(video)?;
        if !quelle.is_file() || medienart(quelle) != Some(art) {
            return Err(Fehler::KeinBild(quelle.to_path_buf()));
        }
        let ordner = self.menue_ordner().join(unter);
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let name = video.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // Erst die Kopie, dann der Tausch: Scheitert sie, bleibt das Bisherige.
        let neu = ordner.join(format!("{name}.neu"));
        ablage::uebernimm(quelle, &neu, ablage::Zustand::WieAmPlatz)?;
        if let Err(f) = self.entferne_beigabe(video, unter, art) {
            let _ = crate::platte::remove_file(&neu);
            return Err(f);
        }
        let ziel = ordner.join(format!("{name}.{}", endung(quelle)));
        crate::platte::rename(&neu, &ziel).map_err(Fehler::datei(&ziel))?;
        Ok(ziel)
    }

    /// Legt das Standbild eines Videos in den Papierkorb. Hat es keins, geschieht nichts.
    pub fn entferne_standbild(&self, video: &Path) -> Ergebnis<()> {
        self.entferne_beigabe(video, STANDBILD_ORDNER, Medienart::Bild)
    }

    /// Legt die 4K-Fassung eines Videos in den Papierkorb.
    pub fn entferne_vierk(&self, video: &Path) -> Ergebnis<()> {
        self.entferne_beigabe(video, VIERK_ORDNER, Medienart::Video)
    }

    fn entferne_beigabe(&self, video: &Path, unter: &str, art: Medienart) -> Ergebnis<()> {
        self.pruefe_menue_video(video)?;
        if let Some(alt) = self.beigabe(video, unter, art) {
            self.wirf_weg(&alt, crate::papierkorb::Art::Hintergrund)?;
        }
        Ok(())
    }

    /// Die Hintergründe, wie Spieler sie bekommen: Bilder unverändert, ein
    /// freigeschaltetes Video samt Standbild (0.5.3), sonst statt des Videos
    /// nur sein Standbild und ohne Standbild gar nichts (0.4.4). Die
    /// 4K-Fassung bleibt immer hier. Jede Datei mit ihrem Platz im Ordner der
    /// Hintergründe, dazu die passende Liste, falls es eine gibt.
    pub(crate) fn menue_hintergruende_fuer_spieler(&self, frei: &dyn Fn(&str) -> bool) -> (Vec<(String, PathBuf)>, Option<Vec<u8>>) {
        let mut alle = self.alle_menue_hintergruende();
        let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let bisher = alle.len();
        alle.retain(|h| frei(&name(&h.pfad)));
        // Auch in der Liste steht nur, was er bekommt.
        let gekuerzt = alle.len() < bisher;
        let mut dateien = Vec::new();
        for h in alle.iter().filter(|h| h.an) {
            if h.art == Medienart::Bild || h.spieler {
                dateien.push((name(&h.pfad), h.pfad.clone()));
                dateien.extend(h.standbild.iter().map(|s| (format!("{STANDBILD_ORDNER}/{}", name(s)), s.clone())));
            } else {
                dateien.extend(h.standbild.iter().map(|s| (name(s), s.clone())));
            }
        }
        let datei = self.menue_ordner().join(LISTE_DATEI);
        if !gekuerzt && !alle.iter().any(|h| h.art == Medienart::Video) {
            return (dateien, fs::read(&datei).ok());
        }
        let eintraege = alle
            .iter()
            .filter_map(|h| {
                let pfad = if h.art == Medienart::Video && !h.spieler { h.standbild.as_ref()? } else { &h.pfad };
                Some(Listeneintrag::neu(&name(pfad), h.an, &h.markierung))
            })
            .collect();
        let liste = Liste { formatversion: FORMATVERSION, eintraege, weitere: toml::Table::new() };
        (dateien, Some(toml::to_string(&liste).expect("Eine Liste ist immer schreibbar").into_bytes()))
    }

    /// Die Liste so, wie sie gerade gilt, samt Dateien ohne Eintrag.
    fn liste_wie_gezeigt(&self) -> Vec<Listeneintrag> {
        self.alle_menue_hintergruende()
            .iter()
            .map(Listeneintrag::zu)
            .collect()
    }

    /// Übernimmt eine neue Reihenfolge, an und aus und die Markierungen.
    /// Einträge ohne Datei fallen weg; Dateien, die in der neuen Liste
    /// fehlen, bleiben hinten stehen.
    pub fn ordne_menue_hintergruende(&self, neu: Vec<Listeneintrag>) -> Ergebnis<Vec<Menuehintergrund>> {
        let vorhanden = self.liste_wie_gezeigt();
        let mut liste: Vec<Listeneintrag> = Vec::new();
        for eintrag in neu {
            let gesucht = vergleichsform(&eintrag.datei);
            let Some(alt) = vorhanden.iter().find(|v| vergleichsform(&v.datei) == gesucht) else { continue };
            if liste.iter().any(|e| vergleichsform(&e.datei) == gesucht) {
                continue;
            }
            liste.push(Listeneintrag { datei: alt.datei.clone(), an: eintrag.an, markierung: markierung(&eintrag.markierung), spieler: eintrag.spieler, weitere: eintrag.weitere });
        }
        for alt in vorhanden {
            if !liste.iter().any(|e| vergleichsform(&e.datei) == vergleichsform(&alt.datei)) {
                liste.push(alt);
            }
        }
        self.schreibe_liste(&liste)?;
        Ok(self.alle_menue_hintergruende())
    }

    /// Zieht Hintergründe, die noch in einem Arbeitsbereich liegen, in den
    /// gemeinsamen Ordner um. Der Name des Bereichs wird ihre Markierung;
    /// hatte der Bereich seine Hintergründe abgeschaltet, sind sie aus.
    /// Liefert, wie viele umgezogen sind.
    fn ziehe_alte_hintergruende_um(&self) -> Ergebnis<usize> {
        let mut neu = Vec::new();
        for bereich in self.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
            let alt = bereich.menue_ordner();
            for pfad in dateien(&alt).into_iter().filter(|p| medienart(p).is_some()) {
                let ordner = self.menue_ordner();
                crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
                let stamm = pfad.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let ziel = freier_pfad(&ordner, &stamm, &endung(&pfad));
                crate::platte::rename(&pfad, &ziel).map_err(Fehler::datei(&pfad))?;
                let effekte = crate::effekte::datei_zu(&pfad);
                if effekte.is_file() {
                    let _ = crate::platte::rename(&effekte, crate::effekte::datei_zu(&ziel));
                }
                let ebenen = crate::effekte::ebenen_zu(&pfad);
                if ebenen.is_dir() {
                    let _ = crate::platte::rename(&ebenen, crate::effekte::ebenen_zu(&ziel));
                }
                let name = ziel.file_name().unwrap_or_default().to_string_lossy().into_owned();
                neu.push(Listeneintrag::neu(&name, bereich.angaben.einstellungen.menue_hintergruende, &bereich.angaben.name));
            }
            // Ein leer gewordener Ordner verschwindet; liegt noch etwas darin, bleibt er.
            let _ = crate::platte::remove_dir(&alt);
        }
        if neu.is_empty() {
            return Ok(0);
        }
        let mut liste = self.lies_liste();
        let anzahl = neu.len();
        liste.extend(neu);
        self.schreibe_liste(&liste)?;
        Ok(anzahl)
    }

    pub fn menue_musik_ordner(&self) -> PathBuf {
        MUSIK_ORDNER.iter().fold(self.wurzel.clone(), |pfad, teil| pfad.join(teil))
    }

    /// Die Musikstücke für das Hauptmenü, nach Namen sortiert.
    pub fn menue_musik(&self) -> Vec<PathBuf> {
        dateien(&self.menue_musik_ordner()).into_iter().filter(|p| MUSIK_ENDUNGEN.contains(&endung(p).as_str())).collect()
    }

    /// Die zuletzt offenen Tabs. Fehlt die Datei oder ist sie unbrauchbar,
    /// gibt es keine; die App beginnt dann einfach frisch.
    pub fn lies_sitzung(&self) -> Option<Sitzung> {
        let text = ablage::lies_text(&self.wurzel.join(SITZUNG_DATEI)).ok()?;
        let sitzung: Sitzung = toml::from_str(&text).ok()?;
        (sitzung.formatversion <= FORMATVERSION).then(|| sitzung.bereinigt()).flatten()
    }

    pub fn speichere_sitzung(&self, sitzung: &Sitzung) -> Ergebnis<()> {
        let Some(sauber) = sitzung.clone().bereinigt() else {
            return Ok(());
        };
        self.stelle_wurzel_sicher()?;
        let text = toml::to_string(&sauber).expect("Eine Sitzung ist immer schreibbar");
        ablage::schreibe_atomar(&self.wurzel.join(SITZUNG_DATEI), text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::Art;

    #[test]
    fn hintergruende_gehoeren_dem_datenordner_und_haben_eine_reihenfolge() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("daten"));
        assert!(daten.alle_menue_hintergruende().is_empty());
        let quelle = |name: &str| {
            let p = tmp.path().join(name);
            fs::write(&p, name.as_bytes()).unwrap();
            p
        };
        let burg = daten.uebernimm_menue_hintergrund(&quelle("Burg.png"), "").unwrap();
        let lager = daten.uebernimm_menue_hintergrund(&quelle("Lager.jpg"), "  Born to   be a Hero ").unwrap();
        let film = daten.uebernimm_menue_hintergrund(&quelle("Sturm.webm"), "").unwrap();
        assert_eq!(burg.parent().unwrap(), daten.wurzel.join("hauptmenue"));
        // Von Hand hineingelegt: steht hinten und ist an.
        fs::write(daten.menue_ordner().join("Abend.png"), b"x").unwrap();
        fs::write(daten.menue_ordner().join("notiz.txt"), b"x").unwrap();
        let namen = |liste: &[Menuehintergrund]| liste.iter().map(|h| h.pfad.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
        let alle = daten.alle_menue_hintergruende();
        assert_eq!(namen(&alle), ["Burg.png", "Lager.jpg", "Sturm.webm", "Abend.png"]);
        assert_eq!((alle[1].markierung.as_str(), alle[2].art), ("Born to be a Hero", Medienart::Video));

        // Neu ordnen, eines ausschalten, eine Markierung setzen; Unbekanntes fällt weg.
        let neu = vec![
            Listeneintrag::neu("Sturm.webm", true, "Dauersturm"),
            Listeneintrag::neu("burg.PNG", false, ""),
            Listeneintrag::neu("../gibt es nicht.png", true, ""),
            Listeneintrag::neu("Sturm.webm", false, "doppelt"),
        ];
        let alle = daten.ordne_menue_hintergruende(neu).unwrap();
        assert_eq!(namen(&alle), ["Sturm.webm", "Burg.png", "Lager.jpg", "Abend.png"]);
        assert_eq!((alle[0].markierung.as_str(), alle[0].an, alle[1].an), ("Dauersturm", true, false));

        // Das Menü zeigt nur, was an ist, auf Wunsch nur eine Markierung.
        assert_eq!(namen(&daten.menue_hintergruende("")), ["Sturm.webm", "Lager.jpg", "Abend.png"]);
        assert_eq!(namen(&daten.menue_hintergruende("born TO be a hero")), ["Lager.jpg"]);
        assert!(daten.menue_hintergruende("Gibt es nicht").is_empty());
        assert!(film.is_file() && lager.is_file());
    }

    #[test]
    fn alte_hintergruende_ziehen_aus_den_arbeitsbereichen_um() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("World of Empire", Art::Welt).unwrap();
        let kampagne = daten.lege_arbeitsbereich_an("Ashes of Crime", Art::Kampagne).unwrap();
        assert!(!welt.menue_ordner().exists(), "neue Bereiche bekommen keinen eigenen Ordner mehr");
        for (bereich, namen) in [(&welt, &["b.JPG", "a.png", "notiz.txt"][..]), (&kampagne, &["a.png"][..])] {
            fs::create_dir_all(bereich.menue_ordner()).unwrap();
            for name in namen {
                fs::write(bereich.menue_ordner().join(name), name.as_bytes()).unwrap();
            }
        }
        fs::write(crate::effekte::datei_zu(&welt.menue_ordner().join("a.png")), "formatversion = 1").unwrap();
        let mut e = kampagne.angaben.einstellungen.clone();
        e.menue_hintergruende = false;
        daten.aendere_arbeitsbereich(&kampagne.angaben.id.to_string(), "Ashes of Crime", Art::Kampagne, e).unwrap();

        let alle = daten.alle_menue_hintergruende();
        let kurz: Vec<_> = alle.iter().map(|h| (h.pfad.file_name().unwrap().to_str().unwrap(), h.markierung.as_str(), h.an)).collect();
        assert_eq!(kurz, [("a.png", "Ashes of Crime", false), ("a (2).png", "World of Empire", true), ("b.jpg", "World of Empire", true)]);
        assert_eq!(fs::read(&alle[1].pfad).unwrap(), b"a.png");
        assert!(crate::effekte::datei_zu(&alle[1].pfad).is_file(), "die Effektdatei zieht mit");
        assert!(!kampagne.menue_ordner().exists(), "der leere Ordner ist weg");
        assert!(welt.menue_ordner().join("notiz.txt").is_file(), "Fremdes bleibt, wo es war");
        // Ein zweites Lesen zieht nichts doppelt um.
        assert_eq!(daten.alle_menue_hintergruende().len(), 3);
    }

    #[test]
    fn ein_bereich_namens_hauptmenue_stoert_nicht() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let bereich = daten.lege_arbeitsbereich_an("hauptmenue", Art::Welt).unwrap();
        assert_eq!(bereich.ordner, daten.wurzel.join("hauptmenue"));
        let quelle = tmp.path().join("x.png");
        fs::write(&quelle, b"x").unwrap();
        let bild = daten.uebernimm_menue_hintergrund(&quelle, "").unwrap();
        assert_eq!(bild.parent().unwrap(), daten.wurzel.join("hauptmenue-hintergruende"));
        assert_eq!(daten.alle_menue_hintergruende().len(), 1);
    }

    #[test]
    fn effekte_kommen_mit_dem_bild_und_lassen_sich_nur_dort_speichern() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("daten"));
        let quelle = tmp.path().join("Lager.png");
        fs::write(&quelle, b"bild").unwrap();
        fs::write(tmp.path().join("Lager.png.effekte.toml"), "formatversion = 1\n[[effekt]]\nart = \"glut\"\nx = 84\ny = 84\nbreite = 9\nhoehe = 10\n").unwrap();

        let bild = daten.uebernimm_menue_hintergrund(&quelle, "").unwrap();
        let effekte = crate::effekte::lies(&bild);
        assert_eq!((effekte.len(), effekte[0].art), (1, crate::effekte::Art::Glut));
        // Weder die Effektdatei noch die Liste sind ein Hintergrund.
        assert_eq!(daten.alle_menue_hintergruende().len(), 1);
        let zweites = daten.uebernimm_menue_hintergrund(&quelle, "").unwrap();
        assert_eq!(zweites.file_name().unwrap(), "Lager (2).png", "nichts wird überschrieben");
        assert!(quelle.is_file());
        let text = tmp.path().join("liste.txt");
        fs::write(&text, b"x").unwrap();
        assert!(matches!(daten.uebernimm_menue_hintergrund(&text, ""), Err(Fehler::KeinBild(_))));

        let mut neu = effekte.clone();
        neu[0].x = 86.5;
        let gespeichert = daten.speichere_effekte(&bild, neu).unwrap();
        assert_eq!(crate::effekte::lies(&bild)[0].x, 86.5);
        assert_eq!(gespeichert.len(), 1);
        assert!(matches!(daten.speichere_effekte(&quelle, gespeichert), Err(Fehler::KeinHintergrund)));
        assert!(!tmp.path().join("Lager.png.effekte.toml.effekte.toml").exists());

        // Alte Einstellungsdateien ohne den Schalter lassen die Effekte an.
        let alt: Hauptmenue = toml::from_str("wechsel = true").unwrap();
        assert!(alt.effekte && alt.markierung.is_empty());
    }

    #[test]
    fn eine_4k_fassung_gehoert_zu_ihrem_video_und_zaehlt_nicht_selbst() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("daten"));
        let lege = |name: &str, inhalt: &[u8]| {
            let p = tmp.path().join(name);
            fs::write(&p, inhalt).unwrap();
            p
        };
        let video = daten.uebernimm_menue_hintergrund(&lege("Sturm.mp4", b"klein"), "").unwrap();
        let burg = daten.uebernimm_menue_hintergrund(&lege("Burg.png", b"burg"), "").unwrap();
        assert!(daten.setze_vierk(&burg, &lege("x.mp4", b"x")).is_err(), "nur zu einem Video");
        assert!(daten.setze_vierk(&video, &lege("y.png", b"y")).is_err(), "nur ein Video");
        daten.setze_vierk(&video, &lege("erstes.mp4", b"eins")).unwrap();
        let vierk = daten.setze_vierk(&video, &lege("zweites.webm", b"zwei")).unwrap();
        let alle = daten.alle_menue_hintergruende();
        assert_eq!(alle.len(), 2, "beides zusammen ist ein Eintrag");
        assert_eq!((alle[0].vierk.as_ref(), alle[0].standbild.as_ref(), alle[0].spieler), (Some(&vierk), None, false));

        // Der Schalter für Spieler hält, an einem Bild bewirkt er nichts.
        let an = |datei: &str| Listeneintrag { spieler: true, ..Listeneintrag::neu(datei, true, "") };
        let alle = daten.ordne_menue_hintergruende(vec![an("Burg.png"), an("Sturm.mp4")]).unwrap();
        assert_eq!((alle[0].spieler, alle[1].spieler), (false, true));
        daten.uebernimm_menue_hintergrund(&lege("Neu.png", b"neu"), "").unwrap();
        assert!(daten.alle_menue_hintergruende()[1].spieler, "auch wenn etwas dazukommt");

        // Mit dem Video geht auch seine 4K-Fassung und kommt wieder an ihren Platz.
        daten.loesche_menue_hintergrund(&video).unwrap();
        assert!(!video.exists() && !vierk.exists());
        for e in daten.papierkorb().unwrap().into_iter().filter(|e| e.name != "Sturm.mp4.mp4") {
            daten.stelle_wieder_her(&e.id).unwrap();
        }
        let wieder = daten.alle_menue_hintergruende().into_iter().find(|h| h.pfad == video).unwrap();
        assert_eq!(fs::read(wieder.vierk.unwrap()).unwrap(), b"zwei");
        daten.entferne_vierk(&video).unwrap();
        assert_eq!(daten.vierk_zu(&video), None);
    }

    #[test]
    fn eine_lange_fassung_kommt_als_ordner_und_nimmt_nur_passendes_mit() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("daten"));
        let quelle = tmp.path().join("Sturm.mp4");
        fs::write(&quelle, b"kurz").unwrap();
        let video = daten.uebernimm_menue_hintergrund(&quelle, "").unwrap();
        let ordner = tmp.path().join("Lang");
        fs::create_dir(&ordner).unwrap();
        assert!(matches!(daten.setze_lang(&video, &ordner), Err(Fehler::KeineLangfassung(_))), "ohne film.mp4");
        for (name, inhalt) in [("film.mp4", "lang"), ("film-4k.mp4", "lang in 4k"), ("bild.png", "b"), ("wind.ogg", "w"), ("Skript.exe", "x"), ("szene.json", "kaputt")] {
            fs::write(ordner.join(name), inhalt).unwrap();
        }
        assert!(matches!(daten.setze_lang(&video, &ordner), Err(Fehler::KeineLangfassung(_))), "mit beschädigter Szene");
        fs::write(ordner.join("szene.json"), "{\"dauer\":108}").unwrap();
        let lang = daten.setze_lang(&video, &ordner).unwrap();
        assert_eq!(lang.szene.as_ref().unwrap()["dauer"], 108);
        assert_eq!(lang.groesse, 4 + 1 + 1 + 13, "ohne 4K");
        assert!(lang.vierk.is_some() && !lang.ordner.join("Skript.exe").exists());
        assert_eq!(daten.alle_menue_hintergruende().len(), 1, "sie ist kein eigener Hintergrund");

        // Eine neue ersetzt die alte; mit dem Video geht sie und kommt zurück.
        fs::remove_file(ordner.join("film-4k.mp4")).unwrap();
        assert_eq!(daten.setze_lang(&video, &ordner).unwrap().vierk, None);
        daten.loesche_menue_hintergrund(&video).unwrap();
        assert!(!lang.ordner.exists());
        let juengste = daten.papierkorb().unwrap();
        assert_eq!(juengste.len(), 3);
        for e in juengste.iter().filter(|e| !e.id.is_empty()) {
            daten.stelle_wieder_her(&e.id).unwrap();
        }
        assert!(video.is_file() && daten.lang_zu(&video).is_some());
        daten.entferne_lang(&video).unwrap();
        assert_eq!(daten.lang_zu(&video), None);
    }

    #[test]
    fn findet_menuemusik() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        assert!(daten.menue_musik().is_empty());
        fs::create_dir_all(daten.menue_musik_ordner()).unwrap();
        for name in ["thema.mp3", "Auftakt.ogg", "cover.jpg"] {
            fs::write(daten.menue_musik_ordner().join(name), b"x").unwrap();
        }
        let namen: Vec<_> = daten.menue_musik().iter().map(|p| p.file_name().unwrap().to_str().unwrap().to_string()).collect();
        assert_eq!(namen, ["Auftakt.ogg", "thema.mp3"]);
    }

    #[test]
    fn einstellungen_bleiben_in_grenzen() {
        let menue: Hauptmenue = toml::from_str("takt = 1\nlautstaerke = 250\nneu = \"x\"").unwrap();
        let menue = menue.bereinigt();
        assert_eq!((menue.takt, menue.lautstaerke, menue.wechsel, menue.musik), (TAKT_MIN, 100, true, true));
        assert_eq!(menue.weitere.get("neu").and_then(|v| v.as_str()), Some("x"));
        assert_eq!(Hauptmenue::default().takt, 10);
    }

    #[test]
    fn sitzung_merkt_tabs_und_verwirft_unbrauchbares() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        assert_eq!(daten.lies_sitzung(), None);

        let sitzung = Sitzung {
            formatversion: 1,
            bereiche: vec![
                Sitzungsbereich { tabs: vec!["start".into(), "../böse".into(), "einstellungen".into()], aktiv: 2, angeheftet: 2 },
                Sitzungsbereich { tabs: vec!["Nicht Erlaubt".into()], aktiv: 0, angeheftet: 0 },
                Sitzungsbereich { tabs: vec!["bereich:abc".into()], aktiv: 7, angeheftet: 0 },
            ],
            fokus: 2,
            anteil: 95,
            fenster: vec![
                Sitzungsfenster { x: Some(-1500), y: Some(40), breite: 10, maximiert: true, ..Sitzungsfenster::mit_seite("einstellungen") },
                Sitzungsfenster::mit_seite("Nicht Erlaubt"),
            ],
        };
        daten.speichere_sitzung(&sitzung).unwrap();
        let gelesen = daten.lies_sitzung().unwrap();
        assert_eq!(
            gelesen.bereiche,
            [
                Sitzungsbereich { tabs: vec!["start".into(), "einstellungen".into()], aktiv: 1, angeheftet: 1 },
                Sitzungsbereich { tabs: vec!["bereich:abc".into()], aktiv: 0, angeheftet: 0 },
            ]
        );
        assert_eq!((gelesen.fokus, gelesen.anteil), (1, 80));
        assert_eq!(
            gelesen.fenster,
            [Sitzungsfenster { x: Some(-1500), y: Some(40), breite: 640, maximiert: true, ..Sitzungsfenster::mit_seite("einstellungen") }],
            "gelöste Fenster behalten Tabs und Platz, leere fallen weg"
        );
        let alt: Sitzung = toml::from_str("formatversion = 1\n[[bereiche]]\ntabs = [\"start\"]\n").unwrap();
        assert!(alt.fenster.is_empty(), "eine Sitzung ohne gelöste Fenster bleibt lesbar");

        fs::write(tmp.path().join(SITZUNG_DATEI), "kein toml [").unwrap();
        assert_eq!(daten.lies_sitzung(), None, "eine kaputte Datei stört den Start nicht");
        fs::write(tmp.path().join(SITZUNG_DATEI), "formatversion = 99\n[[bereiche]]\ntabs = [\"start\"]\n").unwrap();
        assert_eq!(daten.lies_sitzung(), None);

        let leer = Sitzung { formatversion: 1, bereiche: vec![], fokus: 0, anteil: 50, fenster: vec![] };
        daten.speichere_sitzung(&leer).unwrap();
        assert_eq!(daten.lies_sitzung(), None, "eine leere Sitzung überschreibt nichts");
    }

    #[test]
    fn standbild_waehlen_tauschen_entfernen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let lege = |name: &str, inhalt: &[u8]| {
            let p = tmp.path().join(name);
            fs::write(&p, inhalt).unwrap();
            p
        };
        let video = daten.uebernimm_menue_hintergrund(&lege("Sturm.webm", b"film"), "Kampagne").unwrap();
        let burg = daten.uebernimm_menue_hintergrund(&lege("Burg.png", b"burg"), "").unwrap();
        assert_eq!(daten.alle_menue_hintergruende()[0].standbild, None);

        daten.setze_standbild(&video, &lege("erstes.png", b"eins")).unwrap();
        let zweites = daten.setze_standbild(&video, &lege("zweites.jpg", b"zwei")).unwrap();
        let alle = daten.alle_menue_hintergruende();
        assert_eq!(alle.len(), 2, "das Standbild ist kein eigener Hintergrund");
        assert_eq!(alle[0].standbild.as_deref(), Some(zweites.as_path()));
        assert_eq!(fs::read(&zweites).unwrap(), b"zwei");
        assert_eq!(daten.papierkorb().unwrap().len(), 1, "das alte liegt im Papierkorb");

        // Bilder bekommen keins, Videos und Fremdes taugen nicht dazu.
        assert!(daten.setze_standbild(&burg, &lege("x.png", b"x")).is_err());
        assert!(daten.setze_standbild(&video, &lege("y.mp4", b"y")).is_err());
        assert_eq!(daten.standbild_zu(&video), Some(zweites));

        // Ordnen und Umschalten lassen es stehen.
        daten.ordne_menue_hintergruende(vec![Listeneintrag::neu("Burg.png", true, ""), Listeneintrag::neu("Sturm.webm", false, "")]).unwrap();
        assert!(daten.alle_menue_hintergruende()[1].standbild.is_some());
        // Nach dem Löschen und Zurückholen des Videos gehört es wieder dazu.
        let id = daten.loesche_menue_hintergrund(&video).unwrap();
        assert_eq!(daten.alle_menue_hintergruende().len(), 1);
        daten.stelle_wieder_her(&id).unwrap();
        assert!(daten.standbild_zu(&video).is_some());

        daten.entferne_standbild(&video).unwrap();
        daten.entferne_standbild(&video).unwrap();
        assert_eq!(daten.standbild_zu(&video), None);
    }

    #[test]
    fn eine_eingeschaltete_lange_fassung_wird_zur_art_interaktiv() {
        let alt = Hauptmenue { lang: vec!["Sturm.mp4".into(), "Weg.mp4".into()], ..Default::default() };
        let neu = alt.clone().uebernimm_lang(["Ruhe.mp4", "Sturm.mp4"]);
        assert_eq!((neu.interaktiv.as_str(), neu.lang.len()), ("Sturm.mp4", 0));
        assert_eq!(alt.clone().uebernimm_lang(["Ruhe.mp4"]).interaktiv, "", "gibt es sie nicht mehr, bleibt alles wie eingestellt");
        let still = Hauptmenue { fassung: Fassung::Standbild, ..alt.clone() }.uebernimm_lang(["Sturm.mp4"]);
        assert_eq!(still.interaktiv, "", "nur Standbilder heißt weiter nur Standbilder");
        let gewaehlt = Hauptmenue { interaktiv: "Ruhe.mp4".into(), ..alt }.uebernimm_lang(["Sturm.mp4", "Ruhe.mp4"]);
        assert_eq!(gewaehlt.interaktiv, "Ruhe.mp4", "die neue Wahl geht vor");
        assert!(!toml::to_string(&Hauptmenue::default()).unwrap().contains("interaktiv"), "ohne Wahl steht nichts in der Datei");
    }
}
