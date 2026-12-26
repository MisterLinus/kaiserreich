//! Das Regelwerk der Charakterbögen in der App (0.6.1). Nur für die
//! Spielleitung: Kein Befehl hier steht in `rollen::FUER_SPIELER`.
//!
//! Die Regeln selbst stehen im Datenordner, die Rechnung im Kern
//! (`kern/src/regelwerk.rs`, `kern/src/rechner.rs`).

use std::path::Path;

use kaiserreich_kern::bogen::Schreiber;
use kaiserreich_kern::ki::geraet as kennzettel;
use kaiserreich_kern::rechner::{self, Figurwahl, Rechnung};
use kaiserreich_kern::regelwerk::{self, Entwurf, LISTEN, Pruefung, Regelordner, Regelwerk};
use kaiserreich_kern::Fehler;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::dienstbefehle::als_spielleitung;
use crate::{Zustand, geraet, melde, sperre};

/// Mehr liest die App gar nicht erst ein.
const GROESSTE_DATEI: u64 = 20 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub(crate) struct Listenname {
    id: &'static str,
    titel: &'static str,
}

/// Ein Eintrag, den ein anderes Gerät gleichzeitig geändert hatte.
#[derive(Debug, Serialize)]
pub(crate) struct Verdraengt {
    id: String,
    am: i64,
    eintrag: Option<regelwerk::Eintrag>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Regelstand {
    listen: Vec<Listenname>,
    eintraege: Vec<regelwerk::Eintrag>,
    verlauf: Vec<regelwerk::Fassung>,
    /// Welche Fassungen sich noch zurückholen lassen.
    vorhanden: Vec<String>,
    verdraengt: Vec<Verdraengt>,
    entwurf: Entwurf,
}

/// Die Kennung dieser Installation. Sie liegt beim Windows-Konto, nie im Datenordner.
pub(crate) fn geraetekennung(zustand: &Zustand) -> Result<String, Fehler> {
    let fehlt = || Fehler::Regelwerk { grund: "Auf diesem PC lässt sich keine Gerätekennung anlegen.".into() };
    let ort = zustand.umgebung.merkdatei.as_deref().and_then(Path::parent).ok_or_else(fehlt)?;
    let g = kennzettel::dieses(ort, || crate::fernkonten::geraetename(geraet::jetzt())).ok_or_else(fehlt)?;
    Ok(g.kennung.als_str().to_string())
}

/// Der Regelordner und die Kennung dieser Installation.
fn hier(zustand: &Zustand) -> Result<(Regelordner, String), Fehler> {
    Ok((Regelordner::neu(&als_spielleitung(zustand)?)?, geraetekennung(zustand)?))
}

fn schreiber(geraet: &str) -> Schreiber<'_> {
    Schreiber { wer: "spielleitung", geraet }
}

fn zeige(ordner: &Regelordner, r: Regelwerk, geraet: &str) -> Result<Regelstand, Fehler> {
    let mut verlauf = r.verlauf;
    verlauf.sort_by_key(|f| std::cmp::Reverse(f.am));
    Ok(Regelstand {
        listen: LISTEN.iter().map(|(id, titel)| Listenname { id, titel }).collect(),
        eintraege: r.eintraege,
        verlauf,
        vorhanden: ordner.vorhandene_fassungen().into_iter().collect(),
        verdraengt: r.ersetzt.iter().filter(|e| e.erledigt == 0).map(|e| Verdraengt { id: e.id.clone(), am: e.am, eintrag: regelwerk::ersetzter_eintrag(e) }).collect(),
        entwurf: ordner.lies_entwurf(geraet)?,
    })
}

/// Spieler lesen dieselben Regeln, so wie sie bei ihnen ankamen: ohne das,
/// was nur die Spielleitung sehen darf (`bogenreise::regeln_fuer`).
fn stand(zustand: &Zustand) -> Result<Regelstand, Fehler> {
    let (daten, konto) = crate::bogenbefehle::betrachter(zustand)?;
    if konto.is_some() {
        let ordner = Regelordner::neu(&daten)?;
        return zeige(&ordner, ordner.lies()?, &geraetekennung(zustand)?);
    }
    let (ordner, geraet) = hier(zustand)?;
    zeige(&ordner, ordner.lies()?, &geraet)
}

/// Schreibt unter der `schreibsperre` und prüft darin, wer es ist.
fn schreibend<T>(zustand: &Zustand, tu: impl FnOnce(&Regelordner, &str) -> Result<T, Fehler>) -> Result<T, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (ordner, geraet) = hier(zustand)?;
    tu(&ordner, &geraet)
}

fn speichere(zustand: &Zustand, entwurf: &Entwurf) -> Result<(), Fehler> {
    schreibend(zustand, |ordner, geraet| ordner.speichere_entwurf(geraet, entwurf))
}

fn uebernimm(zustand: &Zustand, entwurf: &Entwurf, geprueft: &str) -> Result<Regelstand, Fehler> {
    schreibend(zustand, |ordner, geraet| {
        let neu = ordner.uebernimm(entwurf, geprueft, schreiber(geraet))?;
        ordner.speichere_entwurf(geraet, &Entwurf::default())?;
        zeige(ordner, neu, geraet)
    })
}

/// Legt einen eingelesenen oder zurückgeholten Stand als Entwurf ab.
fn als_entwurf(zustand: &Zustand, hole: impl FnOnce(&Regelordner) -> Result<Entwurf, Fehler>) -> Result<Regelstand, Fehler> {
    schreibend(zustand, |ordner, geraet| {
        ordner.speichere_entwurf(geraet, &hole(ordner)?)?;
        zeige(ordner, ordner.lies()?, geraet)
    })
}

fn aus_datei(ordner: &Regelordner, pfad: &Path) -> Result<Entwurf, Fehler> {
    if std::fs::metadata(pfad).is_ok_and(|m| m.len() > GROESSTE_DATEI) {
        return Err(Fehler::Regelwerk { grund: "Diese Datei ist zu groß für ein Regelwerk.".into() });
    }
    ordner.aus_datei(&kaiserreich_kern::ablage::lies_bytes(pfad)?)
}

/// Rechnet eine Probefigur aus, mit oder ohne den Entwurf.
fn probe(zustand: &Zustand, wahl: &Figurwahl, entwurf: Option<&Entwurf>) -> Result<Rechnung, Fehler> {
    let r = hier(zustand)?.0.lies()?;
    let r = entwurf.map_or_else(|| r.clone(), |e| r.mit(e));
    Ok(rechner::rechne(&r, &rechner::figur(&r, wahl)))
}

async fn nebenher<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&AppHandle, &Zustand) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    tauri::async_runtime::spawn_blocking(move || tu(&app, &app.state::<Zustand>())).await.map_err(|_| Fehler::Regelwerk { grund: "Das ist abgestürzt. Die Stelle steht im Fehlerbericht.".into() })?
}

/// Sagt offenen Seiten, dass sich etwas geändert hat.
pub(crate) fn melde_neu(app: &AppHandle) {
    melde(app, "regelwerk", "app", ());
}

#[tauri::command]
pub(crate) async fn regelwerk_stand(app: AppHandle) -> Result<Regelstand, Fehler> {
    nebenher(app, |_, z| stand(z)).await
}

#[tauri::command]
pub(crate) async fn regelwerk_entwurf_speichern(app: AppHandle, entwurf: Entwurf) -> Result<(), Fehler> {
    nebenher(app, move |_, z| speichere(z, &entwurf)).await
}

#[tauri::command]
pub(crate) async fn regelwerk_pruefen(app: AppHandle, entwurf: Entwurf) -> Result<Pruefung, Fehler> {
    nebenher(app, move |_, z| hier(z)?.0.pruefe(&entwurf)).await
}

#[tauri::command]
pub(crate) async fn regelwerk_uebernehmen(app: AppHandle, entwurf: Entwurf, geprueft: String) -> Result<Regelstand, Fehler> {
    nebenher(app, move |app, z| {
        let neu = uebernimm(z, &entwurf, &geprueft)?;
        melde_neu(app);
        Ok(neu)
    })
    .await
}

/// Fragt nach einer Regeldatei. `None`, wenn die Spielleitung abbricht.
#[tauri::command]
pub(crate) async fn regelwerk_einlesen(app: AppHandle) -> Result<Option<Regelstand>, Fehler> {
    nebenher(app, |app, z| {
        als_spielleitung(z)?;
        let wahl = app.dialog().file().set_title("Regeldatei auswählen").add_filter("Regelwerk (.json)", &["json"]).blocking_pick_file();
        wahl.and_then(|w| w.into_path().ok()).map(|pfad| als_entwurf(z, |o| aus_datei(o, &pfad))).transpose()
    })
    .await
}

#[tauri::command]
pub(crate) async fn regelwerk_fassung_holen(app: AppHandle, id: String) -> Result<Regelstand, Fehler> {
    nebenher(app, move |_, z| als_entwurf(z, |o| o.aus_fassung(&id))).await
}

#[tauri::command]
pub(crate) async fn regelwerk_verdraengt_erledigen(app: AppHandle, id: String) -> Result<Regelstand, Fehler> {
    nebenher(app, move |_, z| {
        schreibend(z, |ordner, geraet| {
            let neu = ordner.erledige(&id, schreiber(geraet))?;
            zeige(ordner, neu, geraet)
        })
    })
    .await
}

#[tauri::command]
pub(crate) async fn regelwerk_rechnen(app: AppHandle, wahl: Figurwahl, entwurf: Option<Entwurf>) -> Result<Rechnung, Fehler> {
    nebenher(app, move |_, z| probe(z, &wahl, entwurf.as_ref())).await
}

/// Zeigt Zauber allen Spielern oder nimmt sie wieder aus ihrem Regelbuch (0.6.5).
#[tauri::command]
pub(crate) async fn regelwerk_oeffentlich(app: AppHandle, ids: Vec<String>, an: bool) -> Result<Regelstand, Fehler> {
    sofort(app, move |ordner, s| ordner.setze_oeffentlich(&ids, an, s)).await
}

/// Verbindet Einträge mit ihren Wikiartikeln (0.6.5).
#[tauri::command]
pub(crate) async fn regelwerk_artikel(app: AppHandle, paare: std::collections::BTreeMap<String, String>) -> Result<Regelstand, Fehler> {
    sofort(app, move |ordner, s| ordner.setze_artikel(&paare, s)).await
}

async fn sofort(app: AppHandle, tu: impl FnOnce(&Regelordner, Schreiber) -> Result<Regelwerk, Fehler> + Send + 'static) -> Result<Regelstand, Fehler> {
    nebenher(app, move |app, z| {
        let neu = schreibend(z, |ordner, geraet| {
            let neu = tu(ordner, schreiber(geraet))?;
            zeige(ordner, neu, geraet)
        })?;
        melde_neu(app);
        Ok(neu)
    })
    .await
}

#[cfg(test)]
#[path = "regelbefehle_tests.rs"]
mod tests;
