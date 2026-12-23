//! Auf welchem Gerät ein Auftrag läuft (0.5.0, Schritt 8).
//!
//! Die Kennung ist zufällig und liegt neben dem Kostenbuch, nicht im
//! Datenordner: Den nimmt man auf einem Stick oder mit einem Export mit, und
//! dann hießen zwei Geräte gleich. Der Name ist ebenso wenig der des Rechners.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::akte::{Akte, Aktenstand, FORMAT, Weitere};
use super::ordner;
use crate::ablage;
use crate::fehler::Fehler;
use crate::kennung::Kennung;

const DATEI: &str = "ki-geraet.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Geraet {
    pub kennung: Kennung,
    pub name: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Serialize, Deserialize)]
struct Datei {
    format: u32,
    #[serde(flatten)]
    geraet: Geraet,
}

/// Zwei Aufträge zugleich sollen sich auf eine Kennung einigen.
static ANLEGEN: Mutex<()> = Mutex::new(());

/// Dieses Gerät. `ordner` ist der Platz des Kostenbuchs. Beim ersten Mal
/// entsteht die Kennung, auch wenn die Datei beschädigt ist. `None`, wenn sie
/// sich nicht lesen oder nicht ablegen lässt: Eine flüchtige Kennung machte aus
/// den eigenen Aufträgen später fremde.
pub fn dieses(ordner: &Path, name: impl FnOnce() -> String) -> Option<Geraet> {
    let _eins = ANLEGEN.lock().unwrap_or_else(|e| e.into_inner());
    let datei = ordner.join(DATEI);
    match ordner::lies::<Datei>(&datei) {
        Ok(d) => return Some(d.geraet),
        Err(Fehler::EinstellungUnlesbar { .. }) => {}
        Err(Fehler::Datei { quelle, .. }) if quelle.kind() == ErrorKind::NotFound => {}
        Err(_) => return None,
    }
    let neu = Datei { format: FORMAT, geraet: Geraet { kennung: Kennung::neu(), name: name(), weitere: Weitere::new() } };
    crate::platte::create_dir_all(ordner).ok()?;
    ablage::schreibe_atomar(&datei, &serde_json::to_vec_pretty(&neu).expect("immer schreibbar")).ok()?;
    Some(neu.geraet)
}

/// Alte Akten ohne Gerät gelten nicht als fremd. Kennt dieses Gerät sich selbst
/// nicht, gilt jedes als fremd: Lieber einmal zu viel gewarnt als zweimal
/// bezahlt.
pub fn ist_fremd(geraet: Option<&Geraet>, hier: Option<&Geraet>) -> bool {
    geraet.is_some_and(|g| hier.is_none_or(|h| h.kennung != g.kennung))
}

/// Ob der Auftrag auf einem anderen Gerät begann und noch kein Ende hat. Ob er
/// dort noch läuft oder abgerissen ist, weiß nur das andere.
pub fn laeuft_anderswo(akte: &Akte, hier: Option<&Geraet>) -> bool {
    akte.stand == Aktenstand::Begonnen && ist_fremd(akte.geraet.as_ref(), hier)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn die_kennung_bleibt_und_ist_je_ordner_eine_andere() {
        let tmp = tempfile::tempdir().unwrap();
        let (eins, zwei) = (tmp.path().join("eins"), tmp.path().join("zwei"));
        let hier = dieses(&eins, || "Windows-PC (20.12.2026)".into()).unwrap();
        assert_eq!(dieses(&eins, || "anders".into()).unwrap(), hier, "auch der Name bleibt");
        assert_ne!(dieses(&zwei, || "Windows-PC (20.12.2026)".into()).unwrap().kennung, hier.kennung);
    }

    #[test]
    fn beschaedigt_entsteht_sie_neu_und_eine_neuere_bleibt_stehen() {
        let tmp = tempfile::tempdir().unwrap();
        let datei = tmp.path().join(DATEI);
        std::fs::write(&datei, "{ kaputt").unwrap();
        let hier = dieses(tmp.path(), || "PC".into()).unwrap();
        assert_eq!(dieses(tmp.path(), || "PC".into()), Some(hier));
        let neuer = r#"{ "format": 9, "ganz": "anders" }"#;
        std::fs::write(&datei, neuer).unwrap();
        assert_eq!(dieses(tmp.path(), || "PC".into()), None);
        assert_eq!(std::fs::read_to_string(&datei).unwrap(), neuer);
        // Der Platz ist belegt: kein Gerät, aber auch kein Fehler.
        let belegt = tmp.path().join("belegt");
        std::fs::write(&belegt, "x").unwrap();
        assert_eq!(dieses(&belegt, || "PC".into()), None);
    }
}
