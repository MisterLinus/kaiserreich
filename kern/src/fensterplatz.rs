//! Wo ein Fenster zuletzt stand und ob es dort wieder erscheinen darf.
//!
//! Die App merkt sich den Platz ihrer Fenster. Beim nächsten Start kann der
//! Bildschirm von damals fehlen (Laptop ohne zweiten Monitor, fremder PC am
//! Stick). Dann darf ein Fenster nicht im Unsichtbaren landen.

use serde::{Deserialize, Serialize};

/// Ein Rechteck in Bildschirmpunkten, etwa die Fläche eines Bildschirms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rechteck {
    pub x: i32,
    pub y: i32,
    pub breite: u32,
    pub hoehe: u32,
}

impl Rechteck {
    pub fn enthaelt(&self, x: i64, y: i64) -> bool {
        let (links, oben) = (i64::from(self.x), i64::from(self.y));
        x >= links && y >= oben && x < links + i64::from(self.breite) && y < oben + i64::from(self.hoehe)
    }

    /// Die linke obere Ecke, an der ein Fenster dieser Größe mittig sitzt.
    pub fn mittig(&self, breite: u32, hoehe: u32) -> (i32, i32) {
        let rand = |frei: u32, belegt: u32| (i64::from(frei) - i64::from(belegt)).max(0) / 2;
        (
            (i64::from(self.x) + rand(self.breite, breite)) as i32,
            (i64::from(self.y) + rand(self.hoehe, hoehe)) as i32,
        )
    }
}

/// Streifen am oberen Fensterrand, an dem man das Fenster greift.
const GRIFF: i64 = 20;

/// Prüft, ob ein Fenster an seinem gemerkten Platz noch zu greifen wäre: Die
/// Mitte seiner oberen Leiste muss auf einem der Bildschirme liegen. Liefert
/// den Bildschirm, auf dem es steht.
pub fn bildschirm_fuer(fenster: &Rechteck, bildschirme: &[Rechteck]) -> Option<Rechteck> {
    let mitte = i64::from(fenster.x) + i64::from(fenster.breite) / 2;
    let griff = i64::from(fenster.y) + GRIFF;
    bildschirme.iter().copied().find(|b| b.enthaelt(mitte, griff))
}

/// Der Platz, an dem das Fenster erscheinen soll: der gemerkte, wenn sein
/// Bildschirm noch da ist, sonst keiner. Dann bestimmt Windows den Platz.
pub fn sichtbarer_platz(fenster: &Rechteck, bildschirme: &[Rechteck]) -> Option<(i32, i32)> {
    bildschirm_fuer(fenster, bildschirme).map(|_| (fenster.x, fenster.y))
}

/// Welches von mehreren Fenstern unter einem Punkt liegt. `fenster` ist von
/// vorn nach hinten geordnet; das vorderste gewinnt.
pub fn fenster_unter<'a>(x: i64, y: i64, fenster: &'a [(String, Rechteck)]) -> Option<&'a str> {
    fenster.iter().find(|(_, flaeche)| flaeche.enthaelt(x, y)).map(|(name, _)| name.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINKS: Rechteck = Rechteck { x: -1920, y: 0, breite: 1920, hoehe: 1080 };
    const HAUPT: Rechteck = Rechteck { x: 0, y: 0, breite: 2560, hoehe: 1440 };

    #[test]
    fn fenster_bleibt_auf_seinem_bildschirm() {
        let fenster = Rechteck { x: -1500, y: 200, breite: 1000, hoehe: 700 };
        assert_eq!(bildschirm_fuer(&fenster, &[HAUPT, LINKS]), Some(LINKS));
        assert_eq!(sichtbarer_platz(&fenster, &[HAUPT, LINKS]), Some((-1500, 200)));
    }

    #[test]
    fn fehlt_der_bildschirm_gibt_es_keinen_platz() {
        let fenster = Rechteck { x: -1500, y: 200, breite: 1000, hoehe: 700 };
        assert_eq!(sichtbarer_platz(&fenster, &[HAUPT]), None);
        assert_eq!(sichtbarer_platz(&fenster, &[]), None);
    }

    #[test]
    fn die_obere_leiste_muss_greifbar_sein() {
        // Fast ganz nach unten aus dem Bild geschoben: Die Leiste ist noch da.
        let unten = Rechteck { x: 100, y: 1400, breite: 1000, hoehe: 700 };
        assert!(sichtbarer_platz(&unten, &[HAUPT]).is_some());
        // Über den oberen Rand hinaus: Die Leiste wäre nicht mehr zu greifen.
        let oben = Rechteck { x: 100, y: -300, breite: 1000, hoehe: 700 };
        assert_eq!(sichtbarer_platz(&oben, &[HAUPT]), None);
        // Maximierte Fenster ragen ein paar Punkte über den Rand; das zählt.
        let maximiert = Rechteck { x: -8, y: -8, breite: 2576, hoehe: 1416 };
        assert!(sichtbarer_platz(&maximiert, &[HAUPT]).is_some());
    }

    #[test]
    fn mittig_auf_einem_bildschirm() {
        assert_eq!(LINKS.mittig(1000, 700), (-1460, 190));
        assert_eq!(HAUPT.mittig(4000, 3000), (0, 0), "zu große Fenster beginnen in der Ecke");
    }

    #[test]
    fn das_vorderste_fenster_unter_dem_zeiger_gewinnt() {
        let fenster = vec![
            ("fenster-2".to_string(), Rechteck { x: 500, y: 500, breite: 800, hoehe: 600 }),
            ("main".to_string(), Rechteck { x: 0, y: 0, breite: 1280, hoehe: 800 }),
        ];
        assert_eq!(fenster_unter(600, 600, &fenster), Some("fenster-2"));
        assert_eq!(fenster_unter(100, 100, &fenster), Some("main"));
        assert_eq!(fenster_unter(2000, 100, &fenster), None);
    }
}
