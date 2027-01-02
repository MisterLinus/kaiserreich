//! „Ansehen als …“ für „Pen & Paper“ (0.6.13).
//!
//! Schaut die Spielleitung als ein Spieler, lesen die Befehle für Bögen,
//! Regeln, Kampagnen und Friedhöfe nicht im echten Datenordner, sondern in
//! einem Schatten davon: genau das, was zu diesem Spieler reist
//! (`kaiserreich_kern::bogenreise::baue_ansicht`). Dort liegt nichts
//! Verborgenes, also kann auch keine Seite etwas davon zeigen.
//!
//! Der Schatten liegt beim Windows-Konto neben den Einstellungen dieses PCs,
//! nie im Datenordner und in keiner Sicherung. Er ist verschlüsselt mit einem
//! Schlüssel, den es nur im Speicher gibt, und verschwindet beim
//! Zurückschalten, beim Sperren und sobald sich an den Bögen etwas ändert; dann entsteht er neu.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::krypto::{self, Schluessel, SchluesselId};
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::{Fehler, bogenreise, platte};

use crate::{Zustand, sperre};

pub(crate) const NUR_ANSEHEN: &str = "In der Spieleransicht wird nichts geändert. Zum Bearbeiten oben auf „Zurück zur Spielleitung“.";
const ORDNER: &str = "Spieleransicht";
/// Was nach einem Absturz liegen blieb, räumt der nächste Schatten weg.
const LIEGEN_GEBLIEBEN: Duration = Duration::from_secs(12 * 60 * 60);

pub(crate) struct Schatten {
    konto: Kennung,
    wurzel: PathBuf,
    schluessel: SchluesselId,
}

impl Drop for Schatten {
    fn drop(&mut self) {
        krypto::vergiss_schluessel(self.schluessel);
        let _ = platte::remove_dir_all(&self.wurzel);
    }
}

/// Vor dem Schreiben nach einem Dateidialog: Vielleicht wurde in der
/// Zwischenzeit umgeschaltet.
pub(crate) fn darf_aendern(zustand: &Zustand) -> Result<(), Fehler> {
    if sperre(&zustand.ansicht).is_some() { Err(Fehler::Regelwerk { grund: NUR_ANSEHEN.into() }) } else { Ok(()) }
}

/// Vergisst den Schatten. Der nächste Blick baut ihn neu.
pub(crate) fn raeume(zustand: &Zustand) {
    drop(sperre(&zustand.schatten).take());
}

/// Der Datenordner, den der angesehene Spieler hätte, und sein Konto. `None`,
/// wenn die Spielleitung gerade als sie selbst schaut.
pub(crate) fn schatten(zustand: &Zustand) -> Result<Option<(Datenordner, Kennung)>, Fehler> {
    let schaut = || sperre(&zustand.anmeldung).is_some() && sperre(&zustand.ansicht).is_some();
    if !schaut() {
        return Ok(None);
    }
    let mut da = sperre(&zustand.schatten);
    // Erst jetzt gelesen: Wer hier warten musste, weil gerade jemand
    // zurückschaltete, baute sonst danach noch einen Schatten.
    if !schaut() {
        return Err(Fehler::Abgebrochen);
    }
    let wer = sperre(&zustand.betrachter).clone();
    let Betrachter::Spieler { konto, .. } = &wer else { return Err(Fehler::NurSpielleitung) };
    if let Some(s) = da.as_ref().filter(|s| &s.konto == konto) {
        return Ok(Some((Datenordner::neu(&s.wurzel), konto.clone())));
    }
    drop(da.take());
    let ort = zustand.umgebung.merkdatei.as_deref().and_then(Path::parent);
    let oben = ort.ok_or_else(|| Fehler::Regelwerk { grund: "Auf diesem PC lässt sich die Spieleransicht nicht anlegen.".into() })?.join(ORDNER);
    for e in std::fs::read_dir(&oben).into_iter().flatten().flatten() {
        let alt = e.metadata().and_then(|m| m.modified()).is_ok_and(|m| SystemTime::now().duration_since(m).is_ok_and(|d| d > LIEGEN_GEBLIEBEN));
        if alt {
            let _ = platte::remove_dir_all(e.path());
        }
    }
    // Ab hier räumt `Drop` auf, auch wenn der Bau scheitert.
    let neu = Schatten { konto: konto.clone(), wurzel: oben.join(Kennung::neu().als_str()), schluessel: krypto::zufall() };
    krypto::merke_schluessel(neu.schluessel, Schluessel::neu());
    krypto::verschluessle_unter(&neu.wurzel, neu.schluessel);
    let ziel = Datenordner::neu(&neu.wurzel);
    let sieht = |a: &str| crate::bogenreisen::sieht(zustand, &wer, a);
    let todestag = |a: &str| crate::bogenreisen::todestag(zustand, &wer, a);
    bogenreise::baue_ansicht(&zustand.datenordner()?, konto, &sieht, &todestag, &|a| crate::bogenreisen::figur(zustand, a), &ziel)?;
    *da = Some(neu);
    Ok(Some((ziel, konto.clone())))
}

#[cfg(test)]
#[path = "ansicht_tests.rs"]
mod tests;
