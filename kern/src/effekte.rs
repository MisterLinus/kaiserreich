//! Bewegte Effekte über einem Hintergrundbild: Nebel, Funken, Blitze und
//! Ähnliches. Die App legt sie live über das Bild; das Bild selbst bleibt,
//! wie es ist.
//!
//! Zu jedem Bild kann eine Effektdatei gehören. Sie liegt neben dem Bild und
//! heißt wie das Bild mit dem Zusatz `.effekte.toml`:
//!
//! ```text
//! <Arbeitsbereich>/hauptmenue/Nachtlager.png
//! <Arbeitsbereich>/hauptmenue/Nachtlager.png.effekte.toml
//! ```
//!
//! Alle Orte stehen in Prozent des Bildes, damit sie bei jeder Auflösung
//! passen: `x` und `y` sind die linke obere Ecke des Feldes.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};

/// Zusatz am Namen des Bildes.
pub const ENDUNG: &str = ".effekte.toml";
/// Mehr Effekte je Bild nimmt die App nicht an.
pub const HOECHSTENS: usize = 40;

/// Was ein Effekt zeigt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Art {
    /// Schwaden ziehen langsam nach rechts.
    Nebel,
    /// Feine Teilchen treiben aufwärts.
    Staub,
    /// Ein Licht wird heller und dunkler.
    Puls,
    /// Glimmen, dazu steigen ab und zu Funken auf.
    Glut,
    /// Rauch steigt auf.
    Rauch,
    /// Eine Lichtkugel baut sich auf und vergeht.
    Magie,
    /// Dunkle Schatten treiben im Feld.
    Schatten,
    /// Ein Glanz läuft eine Strecke entlang, etwa an einer Klinge.
    Schimmer,
    /// Kleine Lichter blinzeln einzeln.
    Lichter,
    /// Ein Blitz mit Nachglühen.
    Blitz,
    /// Helle Bänder fließen durch das Feld.
    Baender,
    /// Kleine Wellen, dazu ab und zu ein Ring im Wasser.
    Wellen,
    /// Ein einzelnes Ding treibt auf einer Bahn durchs Bild, etwa eine Feder.
    Bahn,
    /// Ein kurzes Aufblitzen an wechselnden Stellen, etwa in Augen.
    Glanz,
}

fn wahr() -> bool {
    true
}
fn halb() -> f32 {
    0.5
}
fn vier() -> f32 {
    4.0
}
fn weiss() -> String {
    "#ffffff".into()
}

/// Ein Effekt über einem Bild.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Effekt {
    /// Frei gewählter Name, etwa „Bodennebel“.
    #[serde(default)]
    pub name: String,
    pub art: Art,
    /// Ausgeschaltete Effekte bleiben in der Datei, werden aber nicht gezeigt.
    #[serde(default = "wahr")]
    pub an: bool,
    /// Linke obere Ecke und Größe des Feldes in Prozent des Bildes.
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub breite: f32,
    #[serde(default)]
    pub hoehe: f32,
    /// Nur bei Bahn und Schimmer: der Punkt, an dem die Strecke endet. Sie
    /// beginnt bei x, y. Die Breite ist dann die Größe des Dings in Prozent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zu_x: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zu_y: Option<f32>,
    /// 0 (unsichtbar) bis 1 (kräftig).
    #[serde(default = "halb")]
    pub staerke: f32,
    /// Sekunden für einen Durchlauf: ein Puls, ein Aufstieg, ein Blitz.
    #[serde(default = "vier")]
    pub dauer: f32,
    /// Sekunden zwischen zwei Ereignissen. 0 heißt: läuft dauernd.
    #[serde(default)]
    pub alle: f32,
    /// So viele Sekunden früher oder später kann ein Ereignis kommen.
    #[serde(default)]
    pub streuung: f32,
    /// Wie viele Teilchen, Funken oder Lichter. 0 heißt: die App wählt.
    #[serde(default)]
    pub anzahl: u32,
    /// Farbe als `#rrggbb`.
    #[serde(default = "weiss")]
    pub farbe: String,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

fn in_grenzen(wert: f32, von: f32, bis: f32, sonst: f32) -> f32 {
    if wert.is_finite() { wert.clamp(von, bis) } else { sonst }
}

fn farbe_gueltig(farbe: &str) -> bool {
    farbe.len() == 7 && farbe.starts_with('#') && farbe[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

impl Effekt {
    /// Bringt alle Werte in ihre Grenzen.
    pub fn bereinigt(mut self) -> Self {
        self.name = self.name.trim().chars().take(60).collect();
        let bahn = matches!(self.art, Art::Bahn | Art::Schimmer);
        // Eine Bahn darf knapp außerhalb des Bildes beginnen und enden.
        let (von, bis) = if bahn { (-20.0, 120.0) } else { (0.0, 100.0) };
        self.x = in_grenzen(self.x, von, bis, 0.0);
        self.y = in_grenzen(self.y, von, bis, 0.0);
        if bahn {
            self.zu_x = Some(in_grenzen(self.zu_x.unwrap_or(50.0), von, bis, 50.0));
            self.zu_y = Some(in_grenzen(self.zu_y.unwrap_or(50.0), von, bis, 50.0));
            self.breite = in_grenzen(self.breite, 0.0, 100.0, 0.0);
            self.hoehe = in_grenzen(self.hoehe, 0.0, 100.0, 0.0);
        } else {
            self.zu_x = None;
            self.zu_y = None;
            self.breite = in_grenzen(self.breite, 0.5, 100.0 - self.x.min(99.5), 10.0);
            self.hoehe = in_grenzen(self.hoehe, 0.5, 100.0 - self.y.min(99.5), 10.0);
        }
        self.staerke = in_grenzen(self.staerke, 0.0, 1.0, halb());
        self.dauer = in_grenzen(self.dauer, 0.05, 600.0, vier());
        self.alle = in_grenzen(self.alle, 0.0, 3600.0, 0.0);
        self.streuung = in_grenzen(self.streuung, 0.0, self.alle / 2.0, 0.0);
        self.anzahl = self.anzahl.min(400);
        self.farbe = self.farbe.trim().to_ascii_lowercase();
        if !farbe_gueltig(&self.farbe) {
            self.farbe = weiss();
        }
        self
    }
}

/// Der Inhalt einer Effektdatei.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Effektdatei {
    pub formatversion: u32,
    #[serde(default, rename = "effekt")]
    pub effekte: Vec<Effekt>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

/// Wo die Effektdatei zu einem Bild liegt.
pub fn datei_zu(bild: &Path) -> PathBuf {
    let mut name = bild.file_name().unwrap_or_default().to_os_string();
    name.push(ENDUNG);
    bild.with_file_name(name)
}

/// Bringt eine Liste in ihre Grenzen.
pub fn bereinige(effekte: Vec<Effekt>) -> Vec<Effekt> {
    effekte.into_iter().take(HOECHSTENS).map(Effekt::bereinigt).collect()
}

/// Liest die Effekte aus einer Effektdatei.
pub fn lies_datei(datei: &Path) -> Ergebnis<Vec<Effekt>> {
    let text = ablage::lies_text(datei)?;
    let inhalt: Effektdatei = toml::from_str(&text).map_err(|e| Fehler::Effektdatei { pfad: datei.to_path_buf(), grund: e.message().to_string() })?;
    format::pruefe_version(inhalt.formatversion)?;
    Ok(bereinige(inhalt.effekte))
}

/// Die Effekte zu einem Bild. Gibt es keine Effektdatei oder ist sie nicht
/// lesbar, bleibt das Bild ruhig.
pub fn lies(bild: &Path) -> Vec<Effekt> {
    let datei = datei_zu(bild);
    if !datei.is_file() {
        return Vec::new();
    }
    lies_datei(&datei).unwrap_or_default()
}

/// Schreibt die Effekte zu einem Bild. Eine leere Liste entfernt die Datei.
pub fn speichere(bild: &Path, effekte: Vec<Effekt>) -> Ergebnis<Vec<Effekt>> {
    let datei = datei_zu(bild);
    let effekte = bereinige(effekte);
    if effekte.is_empty() {
        if datei.is_file() {
            fs::remove_file(&datei).map_err(Fehler::datei(&datei))?;
        }
        return Ok(effekte);
    }
    let inhalt = Effektdatei { formatversion: FORMATVERSION, effekte: effekte.clone(), weitere: toml::Table::new() };
    let text = toml::to_string_pretty(&inhalt).map_err(|e| Fehler::Effektdatei { pfad: datei.clone(), grund: e.to_string() })?;
    ablage::schreibe_atomar(&datei, text.as_bytes())?;
    Ok(effekte)
}

/// Sucht die Effektdatei, die jemand neben ein Bild gelegt hat, und kopiert
/// sie zum übernommenen Bild. Sie darf wie das Bild samt Endung heißen
/// (`Bild.png.effekte.toml`) oder ohne (`Bild.effekte.toml`). Eine Datei, die
/// sich nicht lesen lässt, bleibt liegen; das Bild kommt dann ohne Effekte.
/// Wird ein Bild gelöscht, bleibt seine Effektdatei liegen: Holt man es aus
/// dem Papierkorb zurück, hat es seine Effekte wieder.
pub fn uebernimm(quelle: &Path, ziel: &Path) -> bool {
    let ohne_endung = quelle.with_extension("");
    let kandidaten = [datei_zu(quelle), datei_zu(&ohne_endung)];
    let Some(gefunden) = kandidaten.iter().find(|p| p.is_file()) else {
        // Lag an diesem Platz früher ein Bild mit Effekten, gelten sie nicht
        // für das neue Bild gleichen Namens.
        let _ = fs::remove_file(datei_zu(ziel));
        return false;
    };
    match lies_datei(gefunden) {
        Ok(effekte) if !effekte.is_empty() => speichere(ziel, effekte).is_ok(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nebel() -> Effekt {
        toml::from_str("art = \"nebel\"\nname = \"Bodennebel\"\nx = 0\ny = 62\nbreite = 45\nhoehe = 38\nstaerke = 0.15\ndauer = 60\nfarbe = \"#7FB8B0\"").unwrap()
    }

    #[test]
    fn schreibt_und_liest_neben_dem_bild() {
        let tmp = tempfile::tempdir().unwrap();
        let bild = tmp.path().join("Nachtlager.png");
        fs::write(&bild, b"bild").unwrap();
        assert!(lies(&bild).is_empty(), "ohne Datei bleibt das Bild ruhig");

        let gespeichert = speichere(&bild, vec![nebel()]).unwrap();
        assert_eq!(datei_zu(&bild).file_name().unwrap(), "Nachtlager.png.effekte.toml");
        let text = fs::read_to_string(datei_zu(&bild)).unwrap();
        assert!(text.contains("formatversion = 1") && text.contains("[[effekt]]") && text.contains("art = \"nebel\""), "{text}");
        assert_eq!(lies(&bild), gespeichert);
        assert_eq!(gespeichert[0].farbe, "#7fb8b0");
        assert!(gespeichert[0].an && gespeichert[0].zu_x.is_none());

        speichere(&bild, Vec::new()).unwrap();
        assert!(!datei_zu(&bild).exists(), "ohne Effekte gibt es keine Datei");
    }

    #[test]
    fn bringt_werte_in_ihre_grenzen() {
        let wild = Effekt { x: 90.0, breite: 500.0, y: -5.0, hoehe: f32::NAN, staerke: 7.0, dauer: 0.0, alle: 10.0, streuung: 99.0, anzahl: 100_000, farbe: "rot".into(), name: " x ".repeat(100), ..nebel() };
        let e = wild.bereinigt();
        assert_eq!((e.x, e.breite, e.y, e.hoehe), (90.0, 10.0, 0.0, 10.0));
        assert_eq!((e.staerke, e.dauer, e.streuung, e.anzahl), (1.0, 0.05, 5.0, 400));
        assert_eq!(e.farbe, "#ffffff");
        assert!(e.name.chars().count() <= 60);

        let bahn: Effekt = toml::from_str("art = \"bahn\"\nx = 100\ny = 20\nzu_x = 40\nzu_y = 60\ndauer = 14\nalle = 90").unwrap();
        let bahn = bahn.bereinigt();
        assert_eq!((bahn.x, bahn.zu_x, bahn.zu_y), (100.0, Some(40.0), Some(60.0)));
        assert_eq!(bereinige(vec![nebel(); 100]).len(), HOECHSTENS);
    }

    #[test]
    fn unlesbares_und_zu_neues_laesst_das_bild_ruhig() {
        let tmp = tempfile::tempdir().unwrap();
        let bild = tmp.path().join("a.png");
        fs::write(datei_zu(&bild), "das ist kein toml [").unwrap();
        assert!(matches!(lies_datei(&datei_zu(&bild)), Err(Fehler::Effektdatei { .. })));
        assert!(lies(&bild).is_empty());
        fs::write(datei_zu(&bild), "formatversion = 99\n[[effekt]]\nart = \"nebel\"").unwrap();
        assert!(matches!(lies_datei(&datei_zu(&bild)), Err(Fehler::FormatZuNeu { .. })));
        fs::write(datei_zu(&bild), "formatversion = 1\n[[effekt]]\nart = \"feuerwerk\"").unwrap();
        assert!(lies(&bild).is_empty(), "eine unbekannte Art macht die Datei unlesbar, nicht die App kaputt");
    }

    #[test]
    fn effektdatei_reist_beim_uebernehmen_mit() {
        let tmp = tempfile::tempdir().unwrap();
        let quelle = tmp.path().join("Mein Bild.png");
        let ziel = tmp.path().join("ziel").join("Mein Bild.png");
        fs::create_dir_all(ziel.parent().unwrap()).unwrap();
        assert!(!uebernimm(&quelle, &ziel), "ohne Datei daneben passiert nichts");
        // Von Hand geschrieben, ohne die Endung des Bildes im Namen.
        fs::write(tmp.path().join("Mein Bild.effekte.toml"), "formatversion = 1\n\n[[effekt]]\nart = \"puls\"\nx = 60\ny = 54\nbreite = 8\nhoehe = 12\n").unwrap();
        assert!(uebernimm(&quelle, &ziel));
        let effekte = lies(&ziel);
        assert_eq!((effekte.len(), effekte[0].art, effekte[0].dauer), (1, Art::Puls, 4.0));
    }
}
