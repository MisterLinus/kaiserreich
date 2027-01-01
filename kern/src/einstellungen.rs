//! Allgemeine Einstellungen der App.
//!
//! Sie liegen als `einstellungen.toml` im Datenordner und reisen damit auf
//! dem Stick mit. Eigene Einstellungen je Arbeitsbereich kommen später dazu
//! und überlagern dann diese hier.
//!
//! Enthalten: [`Allgemein`] (Einrichtung), Sicherung, Bildschirmschoner, das [`Aussehen`], das
//! [`Fenster`], das Hauptmenü und die eigenen Tastenkürzel. Eigene Hintergrundbilder werden in den Ordner
//! `hintergruende` des Datenordners kopiert.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::dateiname::{dateiname, freier_pfad};
use crate::export::Exporteinstellung;
use crate::update::Updateeinstellung;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::hauptmenue::Hauptmenue;
use crate::schoner::Bildschirmschoner;
use crate::sicherung::Sicherungseinstellung;

pub(crate) const DATEI: &str = "einstellungen.toml";
pub const HINTERGRUND_ORDNER: &str = "hintergruende";
const BILD_ENDUNGEN: &[&str] = &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp"];
/// Eigene Schriften, die der Nutzer selbst hochlädt.
pub const SCHRIFT_ORDNER: &str = "schriften";
pub const SCHRIFT_ENDUNGEN: &[&str] = &["ttf", "otf", "woff", "woff2"];

pub const SCHRIFTGRAD_MIN: u16 = 50;
pub const SCHRIFTGRAD_MAX: u16 = 200;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Design {
    /// Richtet sich nach der Einstellung von Windows.
    System,
    Hell,
    /// Ab Werk dunkel, wie im Entwurf für das Wiki entschieden (15.12.2026).
    #[default]
    Dunkel,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Schrift {
    #[default]
    Standard,
    Serife,
    Breit,
}

/// Wie die Seitenleiste aussieht (Phase 4, Schritt C).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Seitenleiste {
    /// Holz bei Dunkel, Pergament bei Hell, als Bild.
    #[default]
    Gemalt,
    /// Die Darstellung aus 0.4.2.
    Gezeichnet,
}

impl Seitenleiste {
    fn ist_vorgabe(&self) -> bool {
        *self == Self::default()
    }
}

/// Eine Farbe in der Form `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Farbe(String);

impl Farbe {
    pub fn parse(text: &str) -> Ergebnis<Self> {
        let klein = text.trim().to_ascii_lowercase();
        let gueltig = klein.len() == 7 && klein.starts_with('#') && klein[1..].bytes().all(|b| b.is_ascii_hexdigit());
        if gueltig { Ok(Self(klein)) } else { Err(Fehler::UngueltigeFarbe(text.to_string())) }
    }

    pub fn als_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Farbe {
    type Error = Fehler;
    fn try_from(text: String) -> Ergebnis<Self> {
        Self::parse(&text)
    }
}

impl From<Farbe> for String {
    fn from(farbe: Farbe) -> String {
        farbe.0
    }
}

/// Wie viel sich in der App von selbst bewegt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bewegung {
    #[default]
    Normal,
    /// Effekte und Videos ruhen, Hintergründe wechseln weiter.
    Ruhig,
    /// Nichts bewegt sich von selbst.
    Aus,
}

/// Was das Gestaltungsmenü einstellt (0.4.5). Die Vorgabe sieht aus wie 0.4.4.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gestaltung {
    /// Frei gewählt. Die App korrigiert sie nie (E-169).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schriftfarbe: Option<Farbe>,
    /// Breite des Artikeltextes in rem; 0 heißt: ganze Breite.
    pub textbreite: u16,
    /// Prozent des gewohnten Zeilenabstands.
    pub zeilenabstand: u16,
    /// Prozent der gewohnten Größe.
    pub erklaertexte: u16,
    pub kontrast: bool,
    pub titelschrift_aus: bool,
    pub holz_aus: bool,
    pub buch_aus: bool,
    /// Kein Pergament, Holz und Leder, nur Farben (0.5.3).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub texturen_aus: bool,
    /// Stärke des Musters hinter den Stammbäumen, 0 bis 100.
    pub baummuster: u16,
    pub bewegung: Bewegung,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Gestaltung {
    fn default() -> Self {
        Self {
            schriftfarbe: None,
            textbreite: 0,
            zeilenabstand: 100,
            erklaertexte: 100,
            kontrast: false,
            titelschrift_aus: false,
            holz_aus: false,
            buch_aus: false,
            texturen_aus: false,
            baummuster: 100,
            bewegung: Bewegung::Normal,
            weitere: toml::Table::new(),
        }
    }
}

impl Gestaltung {
    fn ist_vorgabe(&self) -> bool {
        *self == Self::default()
    }

    fn bereinigt(mut self) -> Self {
        if self.textbreite != 0 {
            self.textbreite = self.textbreite.clamp(24, 120);
        }
        self.zeilenabstand = self.zeilenabstand.clamp(80, 160);
        self.erklaertexte = self.erklaertexte.clamp(100, 150);
        self.baummuster = self.baummuster.min(100);
        self
    }
}

fn standard_staerke() -> u8 {
    35
}

fn standard_schriftgrad() -> u16 {
    100
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Aussehen {
    #[serde(default)]
    pub design: Design,
    /// Grundton aller Flächen. Fehlt sie, gilt der warme Standardton.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fensterfarbe: Option<Farbe>,
    /// Dateiname eines Bildes im Ordner `hintergruende`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hintergrund: Option<String>,
    /// Wie stark das Hintergrundbild durchscheint, 0 bis 100.
    #[serde(default = "standard_staerke")]
    pub hintergrund_staerke: u8,
    #[serde(default)]
    pub schrift: Schrift,
    /// Dateiname einer eigenen Schrift im Ordner `schriften`. Ist sie
    /// gesetzt, gilt sie statt `schrift` für den Fließtext.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eigene_schrift: Option<String>,
    /// Schriftgröße in Prozent, 50 bis 200. 100 entspricht 16 Pixel Fließtext.
    #[serde(default = "standard_schriftgrad")]
    pub schriftgrad: u16,
    /// Keine Bewegung und keine aufwendigen Effekte.
    #[serde(default)]
    pub sparmodus: bool,
    /// Steht nur in der Datei, wenn sie von der Vorgabe abweicht.
    #[serde(default, skip_serializing_if = "Seitenleiste::ist_vorgabe")]
    pub seitenleiste: Seitenleiste,
    /// Das Gestaltungsmenü (0.4.5). Steht nur in der Datei, was von der Vorgabe abweicht.
    #[serde(default, skip_serializing_if = "Gestaltung::ist_vorgabe")]
    pub gestaltung: Gestaltung,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Aussehen {
    fn default() -> Self {
        Self {
            design: Design::default(),
            fensterfarbe: None,
            hintergrund: None,
            hintergrund_staerke: standard_staerke(),
            schrift: Schrift::default(),
            eigene_schrift: None,
            schriftgrad: standard_schriftgrad(),
            sparmodus: false,
            seitenleiste: Seitenleiste::default(),
            gestaltung: Gestaltung::default(),
            weitere: toml::Table::new(),
        }
    }
}

impl Aussehen {
    /// Bringt Werte in ihre erlaubten Grenzen.
    pub fn bereinigt(mut self) -> Self {
        self.hintergrund_staerke = self.hintergrund_staerke.min(100);
        self.schriftgrad = self.schriftgrad.clamp(SCHRIFTGRAD_MIN, SCHRIFTGRAD_MAX);
        self.gestaltung = self.gestaltung.bereinigt();
        self.hintergrund = self.hintergrund.filter(|name| ist_schlichter_dateiname(name));
        self.eigene_schrift = self.eigene_schrift.filter(|name| ist_schlichter_dateiname(name) && ist_schrift(Path::new(name)));
        self
    }
}

/// Wie das Hauptfenster erscheint.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fenstermodus {
    /// Gewöhnliches Fenster mit eigener Leiste, in der Größe veränderbar.
    #[default]
    Fenster,
    /// Füllt den Bildschirm ohne Leiste, die Taskleiste bleibt sichtbar.
    Randlos,
    /// Füllt den ganzen Bildschirm.
    Vollbild,
}

pub const FENSTER_MIN_BREITE: u32 = 800;
pub const FENSTER_MIN_HOEHE: u32 = 600;

fn standard_breite() -> u32 {
    1280
}

fn standard_hoehe() -> u32 {
    800
}

fn wahr() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fenster {
    #[serde(default)]
    pub modus: Fenstermodus,
    /// Zuletzt genutzte Größe im Modus „Fenster“.
    #[serde(default = "standard_breite")]
    pub breite: u32,
    #[serde(default = "standard_hoehe")]
    pub hoehe: u32,
    #[serde(default)]
    pub maximiert: bool,
    /// Ob die Seitenleiste ausgeklappt ist.
    #[serde(default = "wahr")]
    pub seitenleiste: bool,
    /// Linke obere Ecke des Hauptfensters in Bildschirmpunkten. Daran
    /// erkennt die App beim Start auch den Bildschirm von zuletzt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
    /// Ob gelöste Fenster beim nächsten Start wieder aufgehen.
    #[serde(default = "wahr")]
    pub geloeste_merken: bool,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Fenster {
    fn default() -> Self {
        Self {
            modus: Fenstermodus::default(),
            breite: standard_breite(),
            hoehe: standard_hoehe(),
            maximiert: false,
            seitenleiste: true,
            x: None,
            y: None,
            geloeste_merken: true,
            weitere: toml::Table::new(),
        }
    }
}

impl Fenster {
    pub fn bereinigt(mut self) -> Self {
        self.breite = self.breite.clamp(FENSTER_MIN_BREITE, 20_000);
        self.hoehe = self.hoehe.clamp(FENSTER_MIN_HOEHE, 20_000);
        self
    }
}

/// Abschnitt allgemein der Einstellungen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Allgemein {
    /// Wahr, sobald der Einrichtungsassistent einmal durchlaufen ist.
    #[serde(default)]
    pub eingerichtet: bool,
    /// Ob die App nachfragt, bevor sie einen Speicherplatz lädt.
    #[serde(default = "wahr")]
    pub rueckfrage_laden: bool,
    /// Meldungen über Spieler warten im Postfach (0.5.6).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nicht_stoeren: bool,
    /// Womit die App nach dem Start beginnt.
    #[serde(default)]
    pub startseite: Startseite,
    /// Ob die App unten rechts auf neue Fehler hinweist (Debug-Menü).
    #[serde(default = "wahr")]
    pub fehlerhinweis: bool,
    /// Wie viele Sekunden ein Hinweis auf neue Inhalte stehen bleibt
    /// (Schritt 12d); 0 heißt: bis er weggeklickt wird.
    #[serde(default = "hinweisdauer")]
    pub hinweisdauer: u32,
    /// Welche Kacheln die Statistik-Seite zeigt und in welcher Reihenfolge
    /// (Schritt 13). Fehlt die Angabe, gilt die Auswahl ab Werk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statistikkacheln: Option<Vec<String>>,
    /// Ob die Einstellungen als Liste statt als Fenster erscheinen (0.4.5).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub einstellungsliste: bool,
    /// Ob sie als kleine Kacheln erscheinen, alle ausgeklappt (0.5.3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub einstellungen_klein: bool,
    /// Gespeicherte Anordnungen für Charakterbögen (0.6.11). Sie gehören dem
    /// Konto, gelten für alle seine Charaktere und reisen mit der Cloud.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bogenplaetze: Vec<Bogenplatz>,
    /// Bögen mit Stern (0.6.26), nach Kennung. Sie stehen der Spielleitung
    /// oben in der Leiste und reisen wie die Anordnungen mit dem Konto.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bogensterne: Vec<String>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

/// Eine gespeicherte Anordnung für Charakterbögen (0.6.11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bogenplatz {
    pub name: String,
    /// Was wo steht, so wie die Oberfläche es ablegt. Der Kern liest es nicht.
    pub inhalt: String,
}

/// So viele Anordnungen hat ein Konto höchstens.
pub const BOGENPLAETZE: usize = 10;
/// So viele Sterne merkt sich ein Konto höchstens.
const BOGENSTERNE: usize = 500;
const BOGENPLATZ_NAME_MAX: usize = 60;
const BOGENPLATZ_INHALT_MAX: usize = 200_000;

/// Die Anzeigedauern, die sich wählen lassen (Sekunden; 0 = bleibt stehen).
pub const HINWEISDAUERN: [u32; 6] = [1, 3, 5, 10, 30, 0];

fn hinweisdauer() -> u32 {
    5
}

/// Womit die App nach dem Start beginnt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Startseite {
    /// Das Hauptmenü, wie bisher.
    #[default]
    Hauptmenue,
    /// Die Startseite des Wikis (bei mehreren Welten die Übersicht).
    Wiki,
    /// Die Lese-Ecke (bei mehreren Welten die große Lese-Ecke).
    Leseecke,
    /// Die Tabs vom letzten Mal, wie „Weiter“.
    Tabs,
}

impl Default for Allgemein {
    fn default() -> Self {
        Self { eingerichtet: false, rueckfrage_laden: true, nicht_stoeren: false, startseite: Startseite::Hauptmenue, fehlerhinweis: true, hinweisdauer: hinweisdauer(), statistikkacheln: None, einstellungsliste: false, einstellungen_klein: false, bogenplaetze: Vec::new(), bogensterne: Vec::new(), weitere: toml::Table::new() }
    }
}

impl Allgemein {
    pub fn bereinigt(mut self) -> Self {
        // Die Einstellung „Sprache“ gab es bis Schritt 6. Sie ist entfallen.
        self.weitere.remove("sprache");
        if let Some(k) = &mut self.statistikkacheln {
            // Nur kurze, schlichte Namen, jeder einmal; mehr als 64 gibt es nicht.
            let mut gesehen = std::collections::HashSet::new();
            k.retain(|n| n.len() <= 40 && !n.is_empty() && n.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') && gesehen.insert(n.clone()));
            k.truncate(64);
        }
        for p in &mut self.bogenplaetze {
            p.name = p.name.trim().chars().take(BOGENPLATZ_NAME_MAX).collect();
        }
        self.bogenplaetze.retain(|p| !p.name.is_empty() && p.inhalt.len() <= BOGENPLATZ_INHALT_MAX && serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&p.inhalt).is_ok());
        self.bogenplaetze.truncate(BOGENPLAETZE);
        let mut gesehen = std::collections::HashSet::new();
        self.bogensterne.retain(|s| crate::kennung::Kennung::parse(s).is_ok() && gesehen.insert(s.clone()));
        self.bogensterne.truncate(BOGENSTERNE);
        if !HINWEISDAUERN.contains(&self.hinweisdauer) {
            self.hinweisdauer = hinweisdauer();
        }
        self
    }
}

/// Wie Änderungen zu den Spielern gehen (Schritt 12d).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Liveeinstellung {
    /// Wahr: Nichts geht raus, bis die Spielleitung „Änderungen senden“
    /// klickt. Falsch (Vorgabe): etwa 30 Sekunden nach dem Speichern.
    #[serde(default)]
    pub erst_auf_klick: bool,
}

/// Die persönliche Cloud (Schritt 12e). Gilt für dieses Gerät.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cloudeinstellung {
    /// Wahr: Außer der Anmeldung verlässt nichts den PC. Ab Werk falsch.
    #[serde(default)]
    pub aus: bool,
    /// Wahr: alles in der Cloud mit dem Kontoschlüssel verschlossen. Ab Werk falsch.
    #[serde(default)]
    pub verschluesselt: bool,
    /// Für wen das Ausschalten den Server noch nicht erreicht hat (0.4.9).
    /// Steht hier jemand, holt die App es bei seiner nächsten Verbindung nach.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aus_offen: Option<String>,
}

/// Eigene Tastenkürzel: Name des Befehls → Taste, zum Beispiel
/// `"tab.schliessen" = "Strg+W"`. Ein leerer Wert heißt „keine Taste“.
/// Welche Befehle es gibt, weiß die Oberfläche; der Kern bewahrt nur auf.
pub type Tastenkuerzel = BTreeMap<String, String>;

/// Was in der Testansicht zu einem Versuch festgehalten ist (E-043).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Versuch {
    /// Die zuletzt angesehene Fassung.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fassung: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub beobachtung: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entscheidung: Option<Versuchsentscheidung>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Versuchsentscheidung {
    Uebernehmen,
    Ueberarbeiten,
    Zurueckstellen,
    Verwerfen,
}

/// Kennung des Versuchs → was dazu festgehalten ist.
pub type Versuche = BTreeMap<String, Versuch>;

fn bereinige_tastenkuerzel(kuerzel: Tastenkuerzel) -> Tastenkuerzel {
    kuerzel
        .into_iter()
        .map(|(befehl, taste)| (befehl.trim().to_string(), taste.trim().to_string()))
        .filter(|(befehl, taste)| !befehl.is_empty() && befehl.chars().count() <= 120 && taste.chars().count() <= 40)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Einstellungen {
    pub formatversion: u32,
    #[serde(default)]
    pub allgemein: Allgemein,
    #[serde(default)]
    pub aussehen: Aussehen,
    #[serde(default)]
    pub fenster: Fenster,
    #[serde(default)]
    pub hauptmenue: Hauptmenue,
    #[serde(default)]
    pub sicherung: Sicherungseinstellung,
    #[serde(default)]
    pub bildschirmschoner: Bildschirmschoner,
    #[serde(default)]
    pub export: Exporteinstellung,
    #[serde(default)]
    pub updates: Updateeinstellung,
    #[serde(default)]
    pub live: Liveeinstellung,
    #[serde(default)]
    pub cloud: Cloudeinstellung,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tastenkuerzel: Tastenkuerzel,
    /// Was die Spielleitung in der Testansicht festgehalten hat (0.4.5).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub versuche: Versuche,
    /// Einstellungen, die diese App-Version nicht kennt. Bleiben erhalten.
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Einstellungen {
    fn default() -> Self {
        Self {
            formatversion: FORMATVERSION,
            allgemein: Allgemein::default(),
            aussehen: Aussehen::default(),
            fenster: Fenster::default(),
            hauptmenue: Hauptmenue::default(),
            sicherung: Sicherungseinstellung::default(),
            bildschirmschoner: Bildschirmschoner::default(),
            export: Exporteinstellung::default(),
            updates: Updateeinstellung::default(),
            live: Liveeinstellung::default(),
            cloud: Cloudeinstellung::default(),
            tastenkuerzel: Tastenkuerzel::new(),
            versuche: Versuche::new(),
            weitere: toml::Table::new(),
        }
    }
}

impl Einstellungen {
    /// Bringt alle Werte in ihre erlaubten Grenzen.
    pub fn bereinigt(mut self) -> Self {
        self.allgemein = self.allgemein.bereinigt();
        self.aussehen = self.aussehen.bereinigt();
        self.fenster = self.fenster.bereinigt();
        self.hauptmenue = self.hauptmenue.bereinigt();
        self.sicherung = self.sicherung.bereinigt();
        self.bildschirmschoner = self.bildschirmschoner.bereinigt();
        self.export = self.export.bereinigt();
        self.tastenkuerzel = bereinige_tastenkuerzel(self.tastenkuerzel);
        for v in self.versuche.values_mut() {
            v.beobachtung = v.beobachtung.chars().take(4000).collect();
        }
        self
    }
}

/// Ein Name ohne Ordneranteile. Schützt davor, dass eine veränderte
/// Einstellungsdatei auf Dateien außerhalb des Hintergrund-Ordners zeigt.
fn ist_schlichter_dateiname(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':'])
}

fn ist_schrift(pfad: &Path) -> bool {
    pfad.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .is_some_and(|e| SCHRIFT_ENDUNGEN.contains(&e.as_str()))
}

fn ist_bild(pfad: &Path) -> bool {
    pfad.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .is_some_and(|e| BILD_ENDUNGEN.contains(&e.as_str()))
}

/// Schreibt Einstellungen in genau diese Datei, ohne sonst etwas anzulegen.
pub(crate) fn schreibe_einstellungen(datei: &std::path::Path, einstellungen: &Einstellungen) -> Ergebnis<()> {
    let mut sauber = einstellungen.clone().bereinigt();
    sauber.formatversion = FORMATVERSION;
    let text = toml::to_string(&sauber).expect("Einstellungen sind immer schreibbar");
    ablage::schreibe_atomar(datei, text.as_bytes())
}

impl Datenordner {
    pub(crate) fn einstellungen_datei(&self) -> PathBuf {
        self.wurzel.join(DATEI)
    }

    /// Ob in diesem Datenordner schon Einstellungen liegen.
    pub fn hat_einstellungen(&self) -> bool {
        self.einstellungen_datei().is_file()
    }

    pub fn hintergrund_ordner(&self) -> PathBuf {
        self.wurzel.join(HINTERGRUND_ORDNER)
    }

    /// Liest die Einstellungen. Gibt es noch keine, gelten die Vorgaben.
    pub fn lies_einstellungen(&self) -> Ergebnis<Einstellungen> {
        let datei = self.einstellungen_datei();
        if !datei.is_file() {
            return Ok(Einstellungen::default());
        }
        let unlesbar = |grund: String| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund };
        let tabelle: toml::Table = toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| unlesbar(e.to_string()))?;
        let version = tabelle.get("formatversion").and_then(|v| v.as_integer()).and_then(|v| u32::try_from(v).ok()).unwrap_or(1);
        format::pruefe_version(version)?;
        let einstellungen: Einstellungen = tabelle.try_into().map_err(|e: toml::de::Error| unlesbar(e.to_string()))?;
        Ok(einstellungen.bereinigt())
    }

    pub fn speichere_einstellungen(&self, einstellungen: &Einstellungen) -> Ergebnis<()> {
        self.stelle_wurzel_sicher()?;
        schreibe_einstellungen(&self.einstellungen_datei(), einstellungen)
    }

    /// Kopiert ein Bild in den Hintergrund-Ordner und liefert seinen
    /// Dateinamen dort. Die Ursprungsdatei bleibt unberührt.
    pub fn uebernimm_hintergrund(&self, quelle: &Path) -> Ergebnis<String> {
        if !quelle.is_file() || !ist_bild(quelle) {
            return Err(Fehler::KeinBild(quelle.to_path_buf()));
        }
        self.stelle_wurzel_sicher()?;
        let ordner = self.hintergrund_ordner();
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let stamm = quelle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let endung = quelle.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let ziel = freier_pfad(&ordner, &dateiname(&stamm), &endung);
        ablage::uebernimm(quelle, &ziel, ablage::Zustand::WieAmPlatz)?;
        Ok(ziel.file_name().unwrap_or_default().to_string_lossy().into_owned())
    }

    pub fn schrift_ordner(&self) -> PathBuf {
        self.wurzel.join(SCHRIFT_ORDNER)
    }

    /// Kopiert eine Schriftdatei in den Schriften-Ordner und liefert ihren
    /// Dateinamen dort. Die Ursprungsdatei bleibt unberührt.
    pub fn uebernimm_schrift(&self, quelle: &Path) -> Ergebnis<String> {
        if !quelle.is_file() || !ist_schrift(quelle) {
            return Err(Fehler::KeineSchrift(quelle.to_path_buf()));
        }
        self.stelle_wurzel_sicher()?;
        let ordner = self.schrift_ordner();
        crate::platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let stamm = quelle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let endung = quelle.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let ziel = freier_pfad(&ordner, &dateiname(&stamm), &endung);
        ablage::uebernimm(quelle, &ziel, ablage::Zustand::WieAmPlatz)?;
        Ok(ziel.file_name().unwrap_or_default().to_string_lossy().into_owned())
    }

    /// Der volle Pfad einer eigenen Schrift, falls es sie gibt.
    pub fn schrift_pfad(&self, name: &str) -> Option<PathBuf> {
        let pfad = self.schrift_ordner().join(name);
        (ist_schlichter_dateiname(name) && ist_schrift(&pfad) && pfad.is_file()).then_some(pfad)
    }

    /// Alle hochgeladenen Schriften, nach Namen geordnet.
    pub fn schriften(&self) -> Vec<String> {
        let mut namen: Vec<String> = fs::read_dir(self.schrift_ordner())
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file() && ist_schrift(&e.path()))
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        namen.sort_by_key(|n| n.to_lowercase());
        namen
    }

    /// Der volle Pfad eines Hintergrundbildes, falls es existiert.
    pub fn hintergrund_pfad(&self, name: &str) -> Option<PathBuf> {
        let pfad = self.hintergrund_ordner().join(name);
        (ist_schlichter_dateiname(name) && ist_bild(&pfad) && pfad.is_file()).then_some(pfad)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ohne_datei_gelten_die_vorgaben_und_nichts_wird_angelegt() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Kaiserreich"));
        let e = daten.lies_einstellungen().unwrap();
        assert_eq!(e, Einstellungen::default());
        assert_eq!(e.aussehen.design, Design::Dunkel);
        assert_eq!(e.aussehen.schriftgrad, 100);
        assert!(!daten.wurzel.exists());
    }

    #[test]
    fn speichern_und_lesen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let mut e = Einstellungen::default();
        e.aussehen.design = Design::Hell;
        e.aussehen.fensterfarbe = Some(Farbe::parse("#3A5F8C").unwrap());
        e.aussehen.schrift = Schrift::Serife;
        e.aussehen.schriftgrad = 125;
        e.aussehen.sparmodus = true;
        daten.speichere_einstellungen(&e).unwrap();
        let gelesen = daten.lies_einstellungen().unwrap();
        assert_eq!(gelesen, e);
        assert_eq!(gelesen.aussehen.fensterfarbe.unwrap().als_str(), "#3a5f8c");
        assert!(tmp.path().join("kaiserreich.toml").is_file(), "der Datenordner ist als solcher gekennzeichnet");
    }

    #[test]
    fn versuche_bleiben_und_kein_speicherplatz_verstellt_sie() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        daten.speichere_einstellungen(&Einstellungen::default()).unwrap();
        assert!(!fs::read_to_string(tmp.path().join(DATEI)).unwrap().contains("versuche"));
        daten.speichere_auf_platz(1, "leer").unwrap();
        let mut e = Einstellungen::default();
        let v = Versuch { fassung: Some("b".into()), beobachtung: "Gut lesbar.\nZweite Zeile".into(), entscheidung: Some(Versuchsentscheidung::Uebernehmen) };
        e.versuche.insert("namen".into(), v.clone());
        daten.speichere_einstellungen(&e).unwrap();
        assert_eq!(daten.lies_einstellungen().unwrap().versuche["namen"], v);
        assert_eq!(daten.lade_von_platz(1, None).unwrap().versuche["namen"], v);
    }

    /// Anordnungen für Bögen (0.6.11): höchstens zehn, benannt, lesbar. Ein
    /// Speicherplatz der Einstellungen nimmt sie nicht mit und verstellt sie nicht.
    #[test]
    fn bogenplaetze_bleiben_beim_konto() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let platz = |name: &str, inhalt: &str| Bogenplatz { name: name.into(), inhalt: inhalt.into() };
        let mut e = Einstellungen::default();
        daten.speichere_einstellungen(&e).unwrap();
        assert!(!fs::read_to_string(tmp.path().join(DATEI)).unwrap().contains("bogenplaetze"));
        daten.speichere_auf_platz(1, "ohne").unwrap();
        e.allgemein.bogenplaetze = (0..12).map(|i| platz(&format!("  Platz {i} "), r#"{"v":1,"bausteine":[],"kacheln":[]}"#)).collect();
        e.allgemein.bogenplaetze.insert(1, platz("  ", "{}"));
        e.allgemein.bogenplaetze.insert(2, platz("Kaputt", "kein json"));
        daten.speichere_einstellungen(&e.clone().bereinigt()).unwrap();
        // Ein Stern bleibt ebenso, aber nur an etwas, das ein Bogen sein kann (0.6.26).
        let stern = crate::kennung::Kennung::neu().to_string();
        e.allgemein.bogensterne = vec![stern.clone(), "../boese".into(), stern.clone()];
        daten.speichere_einstellungen(&e.clone().bereinigt()).unwrap();
        assert_eq!(daten.lade_von_platz(1, None).unwrap().allgemein.bogensterne, [stern.clone()]);
        assert_eq!(daten.lade_von_platz(1, Some(&[crate::profile::Platzbereich::Uebriges])).unwrap().allgemein.bogensterne, [stern]);
        let da = daten.lies_einstellungen().unwrap().allgemein.bogenplaetze;
        assert_eq!(da.len(), BOGENPLAETZE);
        assert_eq!((da[0].name.as_str(), da[1].name.as_str()), ("Platz 0", "Platz 1"), "ohne Namen oder unlesbar fällt heraus");
        assert_eq!(daten.lade_von_platz(1, None).unwrap().allgemein.bogenplaetze, da);
        assert_eq!(daten.lade_von_platz(1, Some(&[crate::profile::Platzbereich::Uebriges])).unwrap().allgemein.bogenplaetze, da);
    }

    #[test]
    fn seitenleiste_steht_nur_gewaehlt_in_der_datei() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let mut e = Einstellungen::default();
        daten.speichere_einstellungen(&e).unwrap();
        assert!(!fs::read_to_string(tmp.path().join(DATEI)).unwrap().contains("gemalt"));
        e.aussehen.seitenleiste = Seitenleiste::Gezeichnet;
        daten.speichere_einstellungen(&e).unwrap();
        assert_eq!(daten.lies_einstellungen().unwrap().aussehen.seitenleiste, Seitenleiste::Gezeichnet);
    }

    #[test]
    fn werte_bleiben_in_ihren_grenzen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        fs::write(
            tmp.path().join(DATEI),
            "formatversion = 1\n[aussehen]\nschriftgrad = 40\nhintergrund_staerke = 250\nhintergrund = \"..\\\\..\\\\geheim.png\"\n",
        )
        .unwrap();
        let a = daten.lies_einstellungen().unwrap().aussehen;
        assert_eq!(a.schriftgrad, 50, "kleiner als 50 % geht es nicht");
        assert_eq!(a.hintergrund_staerke, 100);
        assert_eq!(a.hintergrund, None, "Pfade nach außerhalb werden verworfen");
    }

    #[test]
    fn unbekanntes_bleibt_erhalten_und_kaputtes_wird_gemeldet() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        fs::write(
            tmp.path().join(DATEI),
            "formatversion = 1\nsprache = \"de\"\n[aussehen]\ndesign = \"dunkel\"\nrabe = \"gold\"\n[musik]\nlautstaerke = 70\n",
        )
        .unwrap();
        let e = daten.lies_einstellungen().unwrap();
        assert_eq!(e.aussehen.design, Design::Dunkel);
        daten.speichere_einstellungen(&e).unwrap();
        let text = ablage::lies_text(&tmp.path().join(DATEI)).unwrap();
        for erhalten in ["sprache", "rabe", "lautstaerke = 70"] {
            assert!(text.contains(erhalten), "{erhalten} fehlt in:\n{text}");
        }

        fs::write(tmp.path().join(DATEI), "[aussehen]\ndesign = \"lila\"\n").unwrap();
        assert!(matches!(daten.lies_einstellungen(), Err(Fehler::EinstellungUnlesbar { .. })));
        fs::write(tmp.path().join(DATEI), "formatversion = 5\n").unwrap();
        assert!(matches!(daten.lies_einstellungen(), Err(Fehler::FormatZuNeu { .. })));
    }

    #[test]
    fn startseite() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        assert_eq!(Einstellungen::default().allgemein.startseite, Startseite::Hauptmenue, "ab Werk wie bisher");
        let mut e = Einstellungen::default();
        e.allgemein.startseite = Startseite::Leseecke;
        daten.speichere_einstellungen(&e).unwrap();
        assert!(ablage::lies_text(&tmp.path().join(DATEI)).unwrap().contains("startseite = \"leseecke\""));
        assert_eq!(daten.lies_einstellungen().unwrap().allgemein.startseite, Startseite::Leseecke);
    }

    #[test]
    fn fenster_und_tastenkuerzel() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let mut e = Einstellungen::default();
        assert_eq!(e.fenster.modus, Fenstermodus::Fenster);
        assert!(e.fenster.seitenleiste);
        e.fenster.modus = Fenstermodus::Randlos;
        e.fenster.breite = 1600;
        e.fenster.seitenleiste = false;
        e.tastenkuerzel.insert("tab.schliessen".into(), "Strg+Q".into());
        e.tastenkuerzel.insert("seite:einstellungen".into(), "F2".into());
        e.tastenkuerzel.insert("fenster.vollbild".into(), "".into());
        daten.speichere_einstellungen(&e).unwrap();
        assert_eq!(daten.lies_einstellungen().unwrap(), e);

        fs::write(
            tmp.path().join(DATEI),
            "formatversion = 1\n[fenster]\nbreite = 10\nhoehe = 99999\nmodus = \"vollbild\"\n[tastenkuerzel]\n\" tab.neu \" = \" Strg+N \"\n\"\" = \"F1\"\n",
        )
        .unwrap();
        let gelesen = daten.lies_einstellungen().unwrap();
        assert_eq!((gelesen.fenster.breite, gelesen.fenster.hoehe), (FENSTER_MIN_BREITE, 20_000));
        assert_eq!(gelesen.fenster.modus, Fenstermodus::Vollbild);
        assert_eq!(gelesen.tastenkuerzel, Tastenkuerzel::from([("tab.neu".to_string(), "Strg+N".to_string())]));
    }

    #[test]
    fn fensterplatz_und_einrichtung() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let mut e = Einstellungen::default();
        assert!(!e.allgemein.eingerichtet, "vor dem ersten Start ist nichts eingerichtet");
        assert!(e.fenster.geloeste_merken);
        assert_eq!((e.fenster.x, e.fenster.y), (None, None));
        e.allgemein.eingerichtet = true;
        e.fenster.x = Some(-1500);
        e.fenster.y = Some(200);
        e.fenster.geloeste_merken = false;
        e.allgemein.einstellungsliste = true;
        e.allgemein.einstellungen_klein = true;
        daten.speichere_einstellungen(&e).unwrap();
        assert_eq!(daten.lies_einstellungen().unwrap(), e);

        fs::write(tmp.path().join(DATEI), "formatversion = 1\n[allgemein]\nsprache = \"xx\"\nneu = 1\n").unwrap();
        let gelesen = daten.lies_einstellungen().unwrap();
        assert!(!gelesen.allgemein.weitere.contains_key("sprache"), "die entfallene Einstellung verschwindet");
        assert_eq!(gelesen.allgemein.weitere.get("neu").and_then(|v| v.as_integer()), Some(1));
        assert_eq!((gelesen.sicherung.beim_start, gelesen.sicherung.behalten), (true, 30));
        assert_eq!((gelesen.bildschirmschoner.an, gelesen.bildschirmschoner.minuten), (true, 15));
    }

    #[test]
    fn gestaltung_bleibt_und_haelt_grenzen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let mut e = Einstellungen::default();
        daten.speichere_einstellungen(&e).unwrap();
        assert!(!fs::read_to_string(tmp.path().join(DATEI)).unwrap().contains("gestaltung"), "die Vorgabe steht nicht in der Datei");
        // Was die Oberfläche schickt, darf Angaben weglassen.
        e.aussehen.gestaltung = toml::from_str("schriftfarbe = \"#AA0011\"\nzeilenabstand = 900\ntextbreite = 3\nbewegung = \"aus\"\n").unwrap();
        e.aussehen = e.aussehen.bereinigt();
        daten.speichere_einstellungen(&e).unwrap();
        let g = daten.lies_einstellungen().unwrap().aussehen.gestaltung;
        assert_eq!(g, e.aussehen.gestaltung);
        assert_eq!((g.schriftfarbe.unwrap().als_str(), g.zeilenabstand, g.textbreite, g.bewegung), ("#aa0011", 160, 24, Bewegung::Aus));
        assert_eq!((g.erklaertexte, g.baummuster), (100, 100));
    }

    #[test]
    fn farben() {
        assert!(Farbe::parse("#d9b44a").is_ok());
        for falsch in ["", "d9b44a", "#d9b44", "#d9b44az", "rot", "#d9b44a80", "#ääääää"] {
            assert!(Farbe::parse(falsch).is_err(), "{falsch}");
        }
    }

    #[test]
    fn eigener_hintergrund() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let bild = tmp.path().join("Kaiserpalast: Abendröte.PNG");
        let bild = tmp.path().join(dateiname(&bild.file_name().unwrap().to_string_lossy()));
        fs::write(&bild, b"bild").unwrap();

        let name = daten.uebernimm_hintergrund(&bild).unwrap();
        assert_eq!(name, "Kaiserpalast, Abendröte.png");
        assert_eq!(daten.uebernimm_hintergrund(&bild).unwrap(), "Kaiserpalast, Abendröte (2).png");
        assert!(bild.is_file(), "das Original bleibt, wo es ist");
        assert_eq!(daten.hintergrund_pfad(&name).unwrap(), daten.hintergrund_ordner().join(&name));
        assert!(daten.arbeitsbereiche().unwrap().is_empty(), "der Hintergrund-Ordner ist kein Arbeitsbereich");

        let text = tmp.path().join("notiz.txt");
        fs::write(&text, "x").unwrap();
        assert!(matches!(daten.uebernimm_hintergrund(&text), Err(Fehler::KeinBild(_))));
        assert!(matches!(daten.uebernimm_hintergrund(&tmp.path().join("fehlt.png")), Err(Fehler::KeinBild(_))));
        assert_eq!(daten.hintergrund_pfad("fehlt.png"), None);
        assert_eq!(daten.hintergrund_pfad("../Kaiserpalast.png"), None);
        assert_eq!(daten.hintergrund_pfad("..\\einstellungen.toml"), None);
    }

    #[test]
    fn eigene_schrift() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        assert!(daten.schriften().is_empty());
        let datei = tmp.path().join("Fraktur Alt.TTF");
        fs::write(&datei, b"schrift").unwrap();
        let name = daten.uebernimm_schrift(&datei).unwrap();
        assert_eq!(name, "Fraktur Alt.ttf");
        assert_eq!(daten.uebernimm_schrift(&datei).unwrap(), "Fraktur Alt (2).ttf");
        assert!(datei.is_file(), "das Original bleibt, wo es ist");
        assert_eq!(daten.schriften(), vec!["Fraktur Alt (2).ttf".to_string(), "Fraktur Alt.ttf".to_string()]);
        assert_eq!(daten.schrift_pfad(&name).unwrap(), daten.schrift_ordner().join(&name));
        assert!(daten.arbeitsbereiche().unwrap().is_empty(), "der Schriften-Ordner ist kein Arbeitsbereich");

        let bild = tmp.path().join("bild.png");
        fs::write(&bild, b"x").unwrap();
        assert!(matches!(daten.uebernimm_schrift(&bild), Err(Fehler::KeineSchrift(_))));
        assert_eq!(daten.schrift_pfad("../geheim.ttf"), None);

        let a = Aussehen { eigene_schrift: Some("..\\geheim.ttf".into()), ..Aussehen::default() }.bereinigt();
        assert_eq!(a.eigene_schrift, None, "Pfade nach außerhalb werden verworfen");
        let a = Aussehen { eigene_schrift: Some("bild.png".into()), ..Aussehen::default() }.bereinigt();
        assert_eq!(a.eigene_schrift, None, "nur Schriftdateien");
        let a = Aussehen { eigene_schrift: Some(name.clone()), ..Aussehen::default() }.bereinigt();
        assert_eq!(a.eigene_schrift, Some(name));
    }

    /// 0.6.23: Der Tiefenwald steht als eigene Angabe neben „dunkel“. Eine App
    /// ohne ihn liest die Datei, zeigt „Dunkel“ und lässt die Angabe stehen.
    #[test]
    fn eine_unbekannte_farbwelt_stoert_nicht_und_bleibt_stehen() {
        let e: Einstellungen = toml::from_str("formatversion = 1\n[aussehen]\ndesign = \"dunkel\"\nfarbwelt = \"tiefenwald\"\n").unwrap();
        assert_eq!(e.aussehen.design, Design::Dunkel);
        assert!(toml::to_string(&e).unwrap().contains("farbwelt = \"tiefenwald\""));
    }
}
