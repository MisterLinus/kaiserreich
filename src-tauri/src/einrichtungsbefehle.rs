//! Der Einrichtungsassistent (Phase 3, Schritt 15): Anpassung und
//! Fortschritt aus `einrichtung.toml`.
//!
//! Lesen und den eigenen Fortschritt merken dürfen auch Spieler. Die
//! Anpassung ändert nur die Spielleitung; ein Spieler sieht von ihr nur die
//! Vorgaben für seinen Assistenten, die mit seinem Wiki kommen.

use kaiserreich_kern::Fehler;
use kaiserreich_kern::einrichtung::{Anpassung, Einrichtung, Fortschritt, Nachtragsart};
use serde::Serialize;
use tauri::State;

use crate::{Zustand, sperre};

/// Was die Oberfläche zum Assistenten braucht.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Einrichtungsstand {
    /// Die Anpassung des Admin-Assistenten; beim Spieler der Werkszustand.
    admin: Anpassung,
    /// Die Anpassung des Spieler-Assistenten: bei der Spielleitung ihre
    /// eigene, beim Spieler die mitgekommene.
    spieler: Anpassung,
    nachtrag: Nachtragsart,
    stand: Fortschritt,
}

fn antwort(zustand: &Zustand, e: Einrichtung) -> Result<Einrichtungsstand, Fehler> {
    if sperre(&zustand.betrachter).ist_spielleiter() {
        return Ok(Einrichtungsstand { admin: e.admin, spieler: e.spieler, nachtrag: e.nachtrag, stand: e.stand });
    }
    let vorgabe = zustand.datenordner()?.spielervorgabe().unwrap_or_default();
    Ok(Einrichtungsstand { admin: Anpassung::default(), spieler: vorgabe, nachtrag: Nachtragsart::Automatisch, stand: e.stand })
}

#[tauri::command]
pub(crate) fn einrichtung_stand(zustand: State<'_, Zustand>) -> Result<Einrichtungsstand, Fehler> {
    let e = zustand.datenordner()?.lies_einrichtung()?;
    antwort(&zustand, e)
}

/// Merkt, wie weit dieses Gerät ist: offener Lauf, gesehene Schritte,
/// zuletzt gewählte Stufe und Stand des Katalogs.
#[tauri::command]
pub(crate) fn einrichtung_fortschritt(zustand: State<'_, Zustand>, stand: Fortschritt) -> Result<Einrichtungsstand, Fehler> {
    let e = zustand.datenordner()?.merke_einrichtungsstand(stand)?;
    antwort(&zustand, e)
}

/// Die Anpassung beider Assistenten. Nur die Spielleitung (siehe `rollen.rs`).
#[tauri::command]
pub(crate) fn einrichtung_anpassen(
    zustand: State<'_, Zustand>,
    admin: Anpassung,
    spieler: Anpassung,
    nachtrag: Nachtragsart,
) -> Result<Einrichtungsstand, Fehler> {
    let e = zustand.datenordner()?.passe_einrichtung_an(admin, spieler, nachtrag)?;
    antwort(&zustand, e)
}
