//! Entwürfe für den Blog eines Spielers (0.6.9).
//!
//! Ein Entwurf liegt neben dem Bogen, nicht darin: Der Bogen reist zur
//! Spielleitung, diese Datei nie. Erst beim Veröffentlichen kommt der Beitrag
//! in den Bogen.

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::bogen::{Beitrag, Bogenordner, schreibe_verschluesselt};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;

pub const DATEI: &str = "blog-entwuerfe.json";
/// So lang darf ein Beitrag sein. Alle Beiträge reisen zusammen zu den Mitspielern.
pub const LAENGSTER_TEXT: usize = 40_000;
pub const BILDER_JE_BEITRAG: usize = 6;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Datei {
    entwuerfe: Vec<Beitrag>,
}

fn abgelehnt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

/// Passt ein Beitrag so in einen Blog?
pub fn pruefe(b: &Beitrag) -> Ergebnis<()> {
    if b.text.chars().count() > LAENGSTER_TEXT {
        return Err(abgelehnt("Der Beitrag ist zu lang (höchstens 40.000 Zeichen). Teile ihn auf zwei auf."));
    }
    if b.bilder.len() > BILDER_JE_BEITRAG {
        return Err(abgelehnt("Ein Beitrag hat höchstens sechs Bilder."));
    }
    Ok(())
}

impl Bogenordner {
    pub fn blogentwuerfe(&self, id: &Kennung) -> Ergebnis<Vec<Beitrag>> {
        let pfad = self.pfad(id).with_file_name(DATEI);
        if !pfad.is_file() {
            return Ok(vec![]);
        }
        serde_json::from_str::<Datei>(&ablage::lies_text(&pfad)?).map(|d| d.entwuerfe).map_err(|_| abgelehnt("Deine Blog-Entwürfe sind gerade nicht lesbar."))
    }

    pub fn schreibe_blogentwuerfe(&self, id: &Kennung, entwuerfe: Vec<Beitrag>) -> Ergebnis<()> {
        let text = serde_json::to_string_pretty(&Datei { entwuerfe }).expect("immer schreibbar");
        schreibe_verschluesselt(&self.daten, &self.pfad(id).with_file_name(DATEI), &text)
    }
}
