//! Was das Hauptmenü braucht: seine Einstellungen, die Hintergründe je
//! Arbeitsbereich, die Menümusik und die zuletzt offenen Tabs für „Weiter“.
//!
//! Ablage im Datenordner:
//!
//! ```text
//! <Arbeitsbereich>/hauptmenue/   Bilder und Videos, die das Menü zeigt
//! musik/hauptmenue/              Musikstücke für das Menü
//! sitzung.toml                   zuletzt offene Tabs
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::dateiname::{dateiname, freier_pfad, vergleichsform};
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::FORMATVERSION;

pub const MENUE_ORDNER: &str = "hauptmenue";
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

/// Einstellungen des Hauptmenüs, Abschnitt `[hauptmenue]` der Einstellungen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hauptmenue {
    /// Ob die Hintergründe wechseln. Aus: Es bleibt beim ersten Bild.
    #[serde(default = "wahr")]
    pub wechsel: bool,
    /// Sekunden, bis der nächste Hintergrund erscheint.
    #[serde(default = "standard_takt")]
    pub takt: u32,
    #[serde(default = "wahr")]
    pub musik: bool,
    /// 0 bis 100
    #[serde(default = "standard_lautstaerke")]
    pub lautstaerke: u8,
    /// Ob bewegte Effekte über den Hintergründen laufen.
    #[serde(default = "wahr")]
    pub effekte: bool,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Hauptmenue {
    fn default() -> Self {
        Self { wechsel: true, takt: standard_takt(), musik: true, lautstaerke: standard_lautstaerke(), effekte: true, weitere: toml::Table::new() }
    }
}

impl Hauptmenue {
    pub fn bereinigt(mut self) -> Self {
        self.takt = self.takt.clamp(TAKT_MIN, TAKT_MAX);
        self.lautstaerke = self.lautstaerke.min(100);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Medienart {
    Bild,
    Video,
}

/// Ein Hintergrund des Hauptmenüs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menuehintergrund {
    /// Name des Arbeitsbereichs, zu dem er gehört.
    pub bereich: String,
    pub pfad: PathBuf,
    pub art: Medienart,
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

/// Die Dateien eines Ordners, nach Namen sortiert. Fehlt er, ist die Liste leer.
pub(crate) fn dateien(ordner: &Path) -> Vec<PathBuf> {
    let mut liste: Vec<PathBuf> =
        fs::read_dir(ordner).map(|e| e.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect()).unwrap_or_default();
    liste.sort_by_key(|p| vergleichsform(&p.file_name().unwrap_or_default().to_string_lossy()));
    liste
}

impl Arbeitsbereich {
    /// Der Ordner mit den Hintergründen dieses Bereichs für das Hauptmenü.
    pub fn menue_ordner(&self) -> PathBuf {
        self.ordner.join(MENUE_ORDNER)
    }

    pub fn menue_hintergruende(&self) -> Vec<Menuehintergrund> {
        dateien(&self.menue_ordner())
            .into_iter()
            .filter_map(|pfad| medienart(&pfad).map(|art| Menuehintergrund { bereich: self.angaben.name.clone(), pfad, art }))
            .collect()
    }

    /// Kopiert ein Bild oder Video in den Menü-Ordner dieses Bereichs. Die
    /// Ursprungsdatei bleibt unberührt.
    pub fn uebernimm_menue_hintergrund(&self, quelle: &Path) -> Ergebnis<PathBuf> {
        if !quelle.is_file() || medienart(quelle).is_none() {
            return Err(Fehler::KeinBild(quelle.to_path_buf()));
        }
        let ordner = self.menue_ordner();
        fs::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        let stamm = quelle.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let ziel = freier_pfad(&ordner, &dateiname(&stamm), &endung(quelle));
        crate::ablage::uebernimm(quelle, &ziel, crate::ablage::Zustand::WieAmPlatz)?;
        // Liegt neben dem Bild eine Effektdatei, kommt sie mit.
        crate::effekte::uebernimm(quelle, &ziel);
        Ok(ziel)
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
            bereiche: vec![Sitzungsbereich { tabs: vec![seite.to_string()], aktiv: 0 }],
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
    /// Alle Hintergründe für das Hauptmenü, Bereich für Bereich. Bereiche,
    /// die das in ihren Einstellungen abgeschaltet haben, bleiben außen vor.
    pub fn menue_hintergruende(&self) -> Ergebnis<Vec<Menuehintergrund>> {
        Ok(self
            .arbeitsbereiche()?
            .into_iter()
            .filter_map(|e| e.ergebnis.ok())
            .filter(|b| b.angaben.einstellungen.menue_hintergruende)
            .flat_map(|b| b.menue_hintergruende())
            .collect())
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
    fn hintergruende_je_bereich_in_fester_reihenfolge() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        assert!(daten.menue_hintergruende().unwrap().is_empty());

        let welt = daten.lege_arbeitsbereich_an("World of Empire", Art::Welt).unwrap();
        let kampagne = daten.lege_arbeitsbereich_an("Ashes of Crime", Art::Kampagne).unwrap();
        assert!(welt.menue_ordner().is_dir(), "der Ordner entsteht mit dem Arbeitsbereich");
        for name in ["b.JPG", "a.png", "notiz.txt", "film.webm"] {
            fs::write(welt.menue_ordner().join(name), b"x").unwrap();
        }
        fs::write(kampagne.menue_ordner().join("stadt.webp"), b"x").unwrap();
        fs::create_dir(kampagne.menue_ordner().join("unterordner.png")).unwrap();

        let alle = daten.menue_hintergruende().unwrap();
        let kurz: Vec<_> =
            alle.iter().map(|h| (h.bereich.as_str(), h.pfad.file_name().unwrap().to_str().unwrap(), h.art)).collect();
        assert_eq!(
            kurz,
            [
                ("Ashes of Crime", "stadt.webp", Medienart::Bild),
                ("World of Empire", "a.png", Medienart::Bild),
                ("World of Empire", "b.JPG", Medienart::Bild),
                ("World of Empire", "film.webm", Medienart::Video),
            ]
        );
    }

    #[test]
    fn uebernimmt_bilder_ohne_etwas_zu_ueberschreiben() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("daten"));
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let quelle = tmp.path().join("Burg Nacht.PNG");
        fs::write(&quelle, b"eins").unwrap();

        let erstes = welt.uebernimm_menue_hintergrund(&quelle).unwrap();
        let zweites = welt.uebernimm_menue_hintergrund(&quelle).unwrap();
        assert_ne!(erstes, zweites);
        assert_eq!(erstes.parent().unwrap(), welt.menue_ordner());
        assert_eq!(endung(&erstes), "png");
        assert_eq!(welt.menue_hintergruende().len(), 2);
        assert!(quelle.is_file());

        let text = tmp.path().join("liste.txt");
        fs::write(&text, b"x").unwrap();
        assert!(matches!(welt.uebernimm_menue_hintergrund(&text), Err(Fehler::KeinBild(_))));
    }

    #[test]
    fn effekte_kommen_mit_dem_bild_und_lassen_sich_nur_dort_speichern() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("daten"));
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let quelle = tmp.path().join("Lager.png");
        fs::write(&quelle, b"bild").unwrap();
        fs::write(tmp.path().join("Lager.png.effekte.toml"), "formatversion = 1\n[[effekt]]\nart = \"glut\"\nx = 84\ny = 84\nbreite = 9\nhoehe = 10\n").unwrap();

        let bild = welt.uebernimm_menue_hintergrund(&quelle).unwrap();
        let effekte = crate::effekte::lies(&bild);
        assert_eq!((effekte.len(), effekte[0].art), (1, crate::effekte::Art::Glut));
        // Die Effektdatei ist kein Hintergrund.
        assert_eq!(welt.menue_hintergruende().len(), 1);

        let mut neu = effekte.clone();
        neu[0].x = 86.5;
        let gespeichert = daten.speichere_effekte(&bild, neu).unwrap();
        assert_eq!(crate::effekte::lies(&bild)[0].x, 86.5);
        assert_eq!(gespeichert.len(), 1);
        assert!(matches!(daten.speichere_effekte(&quelle, gespeichert), Err(Fehler::KeinHintergrund)));
        assert!(!tmp.path().join("Lager.png.effekte.toml.effekte.toml").exists());

        // Alte Einstellungsdateien ohne den Schalter lassen die Effekte an.
        let alt: Hauptmenue = toml::from_str("wechsel = true").unwrap();
        assert!(alt.effekte);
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
                Sitzungsbereich { tabs: vec!["start".into(), "../böse".into(), "einstellungen".into()], aktiv: 2 },
                Sitzungsbereich { tabs: vec!["Nicht Erlaubt".into()], aktiv: 0 },
                Sitzungsbereich { tabs: vec!["bereich:abc".into()], aktiv: 7 },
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
                Sitzungsbereich { tabs: vec!["start".into(), "einstellungen".into()], aktiv: 1 },
                Sitzungsbereich { tabs: vec!["bereich:abc".into()], aktiv: 0 },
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
}
