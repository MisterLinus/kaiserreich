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
//!
//! Eigene Ebenen-Bilder (etwa ein freigestellter Kopf oder ein Vogel) liegen
//! in einem Ordner neben dem Bild, der wie das Bild mit dem Zusatz
//! `.ebenen` heißt. Ein Effekt nennt sein Ebenen-Bild mit `bild`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};

/// Zusatz am Namen des Bildes.
pub const ENDUNG: &str = ".effekte.toml";
/// Zusatz am Namen des Bildes für den Ordner mit Ebenen-Bildern.
pub const EBENEN: &str = ".ebenen";
/// Mehr Effekte je Bild nimmt die App nicht an.
pub const HOECHSTENS: usize = 40;
/// Mehr feste Punkte (etwa für ein Lauflicht) nimmt ein Effekt nicht an.
pub const HOECHSTENS_PUNKTE: usize = 200;
/// Dateiendungen, die als Ebenen-Bild taugen.
const EBENEN_ENDUNGEN: &[&str] = &["png", "webp", "avif", "gif", "jpg", "jpeg"];
/// Formen, die eine Art kennen kann. Unbekanntes fällt weg.
const FORMEN: &[&str] = &["herzschlag", "wabern", "atmen", "fledermaus", "vogel", "welle", "bleibt"];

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
    /// Ein Bildteil ruckelt kurz, etwa ein Tor, gegen das etwas schlägt.
    Beben,
    /// Ein Ring aus Licht oder Luft breitet sich aus, etwa ein Druckstoß.
    Ring,
    /// Eine Bildstelle wabert oder atmet.
    Verzerrung,
    /// Stoff, Haar oder Pflanzen wehen im Wind.
    Wehen,
    /// Ein Bildteil hebt und senkt sich langsam.
    Schweben,
    /// Ein Bildteil dreht sich kurz und zurück, etwa ein Kopf.
    Drehen,
    /// Eine Figur fliegt eine Strecke entlang, etwa eine Fledermaus.
    Flug,
    /// Eine Figur kreist im Feld.
    Kreisflug,
    /// Sternschnuppen, eine oder ein ganzer Schauer.
    Sternschnuppen,
    /// Ein Teil des Bildes dunkelt langsam nach, etwa der Himmel.
    Daemmerung,
    /// Lichter leuchten nacheinander auf oder erlöschen der Reihe nach.
    Lauflicht,
    /// Ein Lidschlag: Die Haut über dem Auge senkt sich kurz.
    Lidschlag,
    /// Ranken aus Schatten winden sich.
    Ranken,
    /// Ein Lichtkegel schwenkt hin und her, etwa ein Leuchtturm.
    Kegel,
    /// Eine Silhouette formt sich und zerfällt.
    Silhouette,
    /// Ein eigenes Ebenen-Bild über dem Hintergrund.
    Ebene,
    /// Eine züngelnde Flamme.
    Flamme,
    /// Ein Windstoß. Andere Effekte können sich an ihn koppeln.
    Windstoss,
    /// Eine ruhige Zone, etwa für Logo und Menü: Dort laufen Effekte gedämpft.
    Ruhe,
}

impl Art {
    /// Arten, die statt eines Feldes eine Strecke von x, y nach zu_x, zu_y haben.
    pub fn ist_strecke(self) -> bool {
        matches!(self, Art::Bahn | Art::Schimmer | Art::Flug | Art::Kegel)
    }
}

/// Wie ein Effekt sich mit dem Bild darunter mischt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mischung {
    /// Addiert Licht.
    Aufhellen,
    /// Hellt weich auf, ohne auszubrennen.
    Bildschirm,
    /// Dunkelt ab: Weiß bleibt, Farbe färbt ein.
    Abdunkeln,
    /// Deckt einfach ab.
    Normal,
}

/// Wie ein Effekt an einem anderen hängt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kopplung {
    /// Wird so hell, wie der andere gerade ist.
    Folgen,
    /// Läuft nur, wenn der andere etwas tut, etwas später.
    Ausloesen,
    /// Wird stärker, solange der andere etwas tut.
    Verstaerken,
}

/// Die Seite, an der ein wehendes Ding festhängt, oder um die sich etwas dreht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Anker {
    Links,
    Rechts,
    Oben,
    Unten,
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

    // ----- Feineres, alles freiwillig -----
    /// Zweite Farbe: Der Effekt wechselt im Lauf von `farbe` zu ihr.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub farbe2: Option<String>,
    /// Wohin sich etwas bewegt, in Grad: 0 rechts, 90 abwärts, 180 links, 270 aufwärts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub richtung: Option<f32>,
    /// Pendelt hin und her statt durchzuziehen (Nebel, der steigt und sinkt).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pendeln: Option<bool>,
    /// 0 bis 1: wie stark Teilchen zu einer Seite hin ausdünnen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ausduennen: Option<f32>,
    /// Zu welcher Seite sie ausdünnen, in Grad wie `richtung`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duenn_richtung: Option<f32>,
    /// Eine besondere Form der Art, etwa `herzschlag` beim Licht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// Sekunden zum Aufblenden, Halten und Abblenden. Zusammen ergeben sie die Dauer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auf: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halten: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ab: Option<f32>,
    /// So oft blinkt es je Ereignis, etwa 3 für ein Signal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiederholen: Option<u32>,
    /// Wie der Effekt sich mit dem Bild mischt. Ohne: wie die Art es vorsieht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mischung: Option<Mischung>,
    /// Der Name eines anderen Effekts, an dem dieser hängt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ausloeser: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kopplung: Option<Kopplung>,
    /// Sekunden, um die dieser Effekt dem anderen folgt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verzoegerung: Option<f32>,
    /// 0 bis 5: wie viel stärker er beim Verstärken wird.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verstaerkung: Option<f32>,
    /// Falsch: läuft auch in einer ruhigen Zone ungedämpft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruhezone: Option<bool>,
    /// Grad: wie weit sich etwas dreht oder ein Kegel schwenkt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winkel: Option<f32>,
    /// Grad: wie weit ein Lichtkegel sich öffnet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oeffnung: Option<f32>,
    /// Wie weit sich etwas bewegt oder wie groß es ist, in Prozent der Bildhöhe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weite: Option<f32>,
    /// Feste Punkte in Prozent des Bildes, etwa Fenster für ein Lauflicht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub punkte: Option<Vec<[f32; 2]>>,
    /// Ein Ebenen-Bild aus dem Ordner `<Bild>.ebenen`, nur der Dateiname.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bild: Option<String>,
    /// Wo ein wehendes Ding festhängt, oder um welche Seite sich etwas dreht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anker: Option<Anker>,

    #[serde(flatten)]
    pub weitere: toml::Table,
}

fn in_grenzen(wert: f32, von: f32, bis: f32, sonst: f32) -> f32 {
    if wert.is_finite() { wert.clamp(von, bis) } else { sonst }
}

fn farbe_gueltig(farbe: &str) -> bool {
    farbe.len() == 7 && farbe.starts_with('#') && farbe[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn wert_in(wert: Option<f32>, von: f32, bis: f32) -> Option<f32> {
    wert.filter(|w| w.is_finite()).map(|w| w.clamp(von, bis))
}

/// Ein Name für ein Ebenen-Bild: nur ein Dateiname, ohne Ordner, mit einer
/// Bildendung. Alles andere fällt weg.
pub fn ebenen_name(name: &str) -> Option<String> {
    let name = name.trim();
    let endung = Path::new(name).extension()?.to_string_lossy().to_ascii_lowercase();
    let erlaubt = !name.is_empty()
        && name.chars().count() <= 120
        && !name.contains(['/', '\\', ':'])
        && !name.starts_with('.')
        && EBENEN_ENDUNGEN.contains(&endung.as_str());
    erlaubt.then(|| name.to_string())
}

impl Effekt {
    /// Bringt alle Werte in ihre Grenzen.
    pub fn bereinigt(mut self) -> Self {
        self.name = self.name.trim().chars().take(60).collect();
        let bahn = self.art.ist_strecke();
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
        self.farbe2 = self.farbe2.map(|f| f.trim().to_ascii_lowercase()).filter(|f| farbe_gueltig(f));
        self.richtung = wert_in(self.richtung, -360.0, 360.0);
        self.duenn_richtung = wert_in(self.duenn_richtung, -360.0, 360.0);
        self.ausduennen = wert_in(self.ausduennen, 0.0, 1.0);
        self.form = self.form.map(|f| f.trim().to_lowercase()).filter(|f| FORMEN.contains(&f.as_str()));
        self.auf = wert_in(self.auf, 0.0, 600.0);
        self.halten = wert_in(self.halten, 0.0, 600.0);
        self.ab = wert_in(self.ab, 0.0, 600.0);
        self.wiederholen = self.wiederholen.map(|n| n.clamp(1, 20));
        self.ausloeser = self.ausloeser.map(|n| n.trim().chars().take(60).collect::<String>()).filter(|n| !n.is_empty());
        if self.ausloeser.is_none() {
            self.kopplung = None;
        }
        self.verzoegerung = wert_in(self.verzoegerung, 0.0, 600.0);
        self.verstaerkung = wert_in(self.verstaerkung, 0.0, 5.0);
        self.winkel = wert_in(self.winkel, -180.0, 180.0);
        self.oeffnung = wert_in(self.oeffnung, 1.0, 170.0);
        self.weite = wert_in(self.weite, 0.0, 50.0);
        self.punkte = self
            .punkte
            .map(|liste| {
                liste
                    .into_iter()
                    .filter(|[x, y]| x.is_finite() && y.is_finite())
                    .map(|[x, y]| [x.clamp(0.0, 100.0), y.clamp(0.0, 100.0)])
                    .take(HOECHSTENS_PUNKTE)
                    .collect::<Vec<_>>()
            })
            .filter(|liste| !liste.is_empty());
        self.bild = self.bild.and_then(|b| ebenen_name(&b));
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

/// Wo die Ebenen-Bilder zu einem Bild liegen.
pub fn ebenen_zu(bild: &Path) -> PathBuf {
    let mut name = bild.file_name().unwrap_or_default().to_os_string();
    name.push(EBENEN);
    bild.with_file_name(name)
}

/// Kopiert die Ebenen-Bilder, die jemand neben ein Bild gelegt hat, zum
/// übernommenen Bild. Der Ordner darf wie das Bild samt Endung heißen
/// (`Bild.png.ebenen`) oder ohne (`Bild.ebenen`). Ebenen-Bilder, die am
/// Ziel von einem früheren Bild gleichen Namens liegen, verschwinden.
/// Liefert, wie viele Bilder mitgekommen sind.
pub fn uebernimm_ebenen(quelle: &Path, ziel: &Path) -> usize {
    let ordner = ebenen_zu(ziel);
    if ordner.is_dir() {
        let _ = crate::platte::remove_dir_all(&ordner);
    }
    let kandidaten = [ebenen_zu(quelle), ebenen_zu(&quelle.with_extension(""))];
    let Some(gefunden) = kandidaten.iter().find(|p| p.is_dir()) else { return 0 };
    let Ok(eintraege) = fs::read_dir(gefunden) else { return 0 };
    let mut anzahl = 0;
    for pfad in eintraege.flatten().map(|e| e.path()).filter(|p| p.is_file()) {
        let Some(name) = pfad.file_name().and_then(|n| ebenen_name(&n.to_string_lossy())) else { continue };
        if crate::platte::create_dir_all(&ordner).is_ok() && ablage::uebernimm(&pfad, &ordner.join(name), ablage::Zustand::WieAmPlatz).is_ok() {
            anzahl += 1;
        }
    }
    anzahl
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
            crate::platte::remove_file(&datei).map_err(Fehler::datei(&datei))?;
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
    uebernimm_ebenen(quelle, ziel);
    let ohne_endung = quelle.with_extension("");
    let kandidaten = [datei_zu(quelle), datei_zu(&ohne_endung)];
    let Some(gefunden) = kandidaten.iter().find(|p| p.is_file()) else {
        // Lag an diesem Platz früher ein Bild mit Effekten, gelten sie nicht
        // für das neue Bild gleichen Namens.
        let _ = crate::platte::remove_file(datei_zu(ziel));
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
    fn neue_arten_und_feines_bleiben_in_ihren_grenzen() {
        let text = "art = \"lauflicht\"\nx = 10\ny = 10\nbreite = 20\nhoehe = 20\nrichtung = 900\nausduennen = 3\nform = \"Herzschlag\"\nfarbe2 = \"#AA00FF\"\nauf = -1\nwiederholen = 99\nmischung = \"bildschirm\"\nkopplung = \"ausloesen\"\nausloeser = \"  \"\nweite = 80\npunkte = [[5, 150], [-3, 20]]\nbild = \"../geheim.png\"\nanker = \"oben\"";
        let e: Effekt = toml::from_str(text).unwrap();
        let e = e.bereinigt();
        assert_eq!((e.art, e.richtung, e.ausduennen, e.form.as_deref()), (Art::Lauflicht, Some(360.0), Some(1.0), Some("herzschlag")));
        assert_eq!((e.farbe2.as_deref(), e.auf, e.wiederholen, e.mischung), (Some("#aa00ff"), Some(0.0), Some(20), Some(Mischung::Bildschirm)));
        assert_eq!((e.ausloeser.as_deref(), e.kopplung), (None, None), "ohne Auslöser keine Kopplung");
        assert_eq!((e.weite, e.punkte.clone(), e.bild.clone(), e.anker), (Some(50.0), Some(vec![[5.0, 100.0], [0.0, 20.0]]), None, Some(Anker::Oben)));
        // Ungenutztes landet nicht in der Datei.
        let datei = toml::to_string(&neu_nebel_ohne_feines()).unwrap();
        assert!(!datei.contains("richtung") && !datei.contains("punkte"), "{datei}");
        assert_eq!(ebenen_name("Phönix-Kopf.png").as_deref(), Some("Phönix-Kopf.png"));
        for falsch in ["a/b.png", "c:\\x.png", ".png", "text.txt", ""] {
            assert_eq!(ebenen_name(falsch), None, "{falsch}");
        }
        let flug: Effekt = toml::from_str("art = \"flug\"\nx = -10\ny = 5\nzu_x = 110\nzu_y = 30").unwrap();
        assert_eq!(flug.bereinigt().x, -10.0, "eine Flugbahn darf außerhalb beginnen");
    }

    fn neu_nebel_ohne_feines() -> Effekt {
        nebel().bereinigt()
    }

    #[test]
    fn ebenen_bilder_reisen_mit() {
        let tmp = tempfile::tempdir().unwrap();
        let quelle = tmp.path().join("Phönix.png");
        fs::write(&quelle, b"bild").unwrap();
        let ordner = tmp.path().join("Phönix.ebenen");
        fs::create_dir_all(&ordner).unwrap();
        fs::write(ordner.join("Kopf.png"), b"kopf").unwrap();
        fs::write(ordner.join("notiz.txt"), b"nein").unwrap();
        let ziel = tmp.path().join("ziel").join("Phönix.png");
        fs::create_dir_all(ziel.parent().unwrap()).unwrap();
        fs::create_dir_all(ebenen_zu(&ziel)).unwrap();
        fs::write(ebenen_zu(&ziel).join("alt.png"), b"alt").unwrap();
        assert_eq!(uebernimm_ebenen(&quelle, &ziel), 1);
        assert!(ebenen_zu(&ziel).join("Kopf.png").is_file());
        assert!(!ebenen_zu(&ziel).join("alt.png").exists(), "Ebenen eines früheren Bildes gleichen Namens verschwinden");
        assert!(!ebenen_zu(&ziel).join("notiz.txt").exists());
        assert_eq!(ebenen_zu(&ziel).file_name().unwrap(), "Phönix.png.ebenen");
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
