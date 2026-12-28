//! Unterschriften und Kampagnenpakete in der App (0.6.14).
//!
//! Ein Spieler gibt seine Entscheidung am eigenen Bogen ab. Eingetragen wird
//! sie von der App der Spielleitung (`kern/src/unterschriften.rs`), und nur
//! aus deren Kampagne entsteht, was andere Spieler sehen.

use std::collections::BTreeMap;
use std::path::Path;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::ablage;
use kaiserreich_kern::bogen::{Abgabe, Antrag, Bogen, Bogenordner, Schreiber as Wer};
use kaiserreich_kern::kampagne::{self, Kampagnenordner, Sicht};
use kaiserreich_kern::kampagnenpaket::{self, Paketschau};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::regelwerk::Regelordner;
use kaiserreich_kern::sicherung::Anlass;
use kaiserreich_kern::unterschriften as u;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::dienstbefehle::als_spielleitung;
use crate::kampagnenbefehle::{aendernd, kaputt, kennung, nebenher, schreibend};
use crate::regelbefehle::geraetekennung;
use crate::sitzungsbefehle::{als_spieler, eigener_bogen};
use crate::{Zustand, sperre};

fn jetzt() -> i64 {
    crate::geraet::jetzt() as i64 * 1000
}

/// Ändert den eigenen Bogen, mit dem dieser Spieler in der Kampagne sitzt.
fn mit_meinem_bogen(zustand: &Zustand, id: &str, tu: impl FnOnce(&Sicht, &mut Bogen) -> Result<(), Fehler>) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (daten, konto) = als_spieler(zustand)?;
    let sichten = kampagne::beigelegt(&Regelordner::neu(&daten)?.lies()?);
    let sicht = sichten.iter().find(|k| k.id == id).ok_or_else(|| kaputt("Diese Kampagne gibt es nicht (mehr)."))?;
    let bogen = sicht.plaetze.iter().find(|p| p.mein).and_then(|p| p.person.as_ref()).ok_or_else(|| kaputt("Dafür brauchst du einen Platz in der Kampagne."))?;
    let ordner = Bogenordner::neu(&daten)?;
    let da = eigener_bogen(&ordner, &konto, &bogen.bogen)?;
    let mut neu = da.clone();
    tu(sicht, &mut neu)?;
    if neu != da {
        let geraet = geraetekennung(zustand)?;
        ordner.speichere(Some(&da), &neu, Wer { wer: konto.als_str(), geraet: &geraet })?;
        crate::bogenreisen::vormerken(zustand);
    }
    Ok(())
}

fn gib_ab(sicht: &Sicht, b: &mut Bogen, blatt: &str, stand: &str, text: &str) -> Result<(), Fehler> {
    let x = sicht.blaetter.iter().find(|x| x.id == blatt).ok_or_else(|| kaputt("Dieses Blatt liegt nicht (mehr) aus."))?;
    let Some(mein) = &x.mein else { return Err(kaputt("Dein Platz vertritt niemanden, der hier unterschreibt.")) };
    if stand == u::BEDINGUNG && text.trim().is_empty() {
        return Err(kaputt("Schreib dazu, wie der Text lauten soll."));
    }
    // Was noch unterwegs ist, gilt für ihn schon.
    let unterwegs = b.abgaben.iter().find(|a| a.id == blatt && a.fraktion == mein.fraktion && a.am > mein.gezaehlt);
    let bisher = unterwegs.map_or(mein.stand.as_str(), |a| a.stand.as_str());
    if !u::erlaubt(stand, text, bisher, x.aufgedeckt) {
        return Err(kaputt(if x.aufgedeckt { "Dieses Blatt liegt inzwischen offen. Eine Unterschrift lässt sich noch streichen, aber nicht mehr zurücknehmen." } else { "Streichen lässt sich eine Unterschrift erst, wenn das Blatt offen liegt." }));
    }
    if text.chars().count() > u::LAENGSTER_TEXT {
        return Err(kaputt("Der Text ist zu lang."));
    }
    let letzte = b.abgaben.iter().find(|a| a.id == blatt).map_or(0, |a| a.am).max(mein.gezaehlt);
    let neu = Abgabe {
        id: blatt.into(),
        kampagne: sicht.id.clone(),
        fraktion: mein.fraktion.clone(),
        stand: stand.into(),
        text: if stand == u::BEDINGUNG { text.trim().into() } else { String::new() },
        fassung: x.fassung,
        am: u::naechstes(jetzt(), letzte),
        ..Default::default()
    };
    match b.abgaben.iter_mut().find(|a| a.id == blatt) {
        Some(a) => *a = neu,
        None => b.abgaben.push(neu),
    }
    Ok(())
}

fn bringe_ein(sicht: &Sicht, b: &mut Bogen, id: &str, name: &str, text: &str) -> Result<(), Fehler> {
    if !sicht.antraege_offen {
        return Err(kaputt("Eigene Vorlagen sind gerade nicht möglich."));
    }
    let (name, text) = (name.trim(), text.trim());
    if name.is_empty() || text.is_empty() {
        return Err(kaputt("Gib deiner Vorlage einen Namen und einen Text."));
    }
    if name.chars().count() > u::LAENGSTER_NAME || text.chars().count() > u::LAENGSTER_TEXT {
        return Err(kaputt("Der Text ist zu lang."));
    }
    // Was die Spielleitung beantwortet hat, bleibt stehen. Danach ist es eine neue.
    let beantwortet = sicht.antworten.iter().any(|a| a.id == id);
    if let Some(a) = b.antraege.iter_mut().find(|a| a.id == id && !id.is_empty() && !beantwortet) {
        (a.name, a.text, a.am) = (name.into(), text.into(), u::naechstes(jetzt(), a.am));
        return Ok(());
    }
    if b.antraege.len() >= u::HOECHSTENS_ANTRAEGE {
        return Err(kaputt("An diesem Bogen stehen schon sehr viele Vorlagen."));
    }
    b.antraege.push(Antrag { id: Kennung::neu().to_string(), kampagne: sicht.id.clone(), name: name.into(), text: text.into(), am: jetzt(), ..Default::default() });
    Ok(())
}

/// Was der Spieler selbst schon abgegeben hat, auch wenn es noch unterwegs ist.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Eigene {
    abgaben: Vec<Abgabe>,
    antraege: Vec<Antrag>,
}

pub(crate) fn eigene(zustand: &Zustand, id: &str) -> Result<Eigene, Fehler> {
    let (daten, konto) = als_spieler(zustand)?;
    let sichten = kampagne::beigelegt(&Regelordner::neu(&daten)?.lies()?);
    let Some(bogen) = sichten.iter().filter(|k| k.id == id).flat_map(|k| &k.plaetze).find(|p| p.mein).and_then(|p| p.person.as_ref()) else { return Ok(Eigene::default()) };
    let b = eigener_bogen(&Bogenordner::neu(&daten)?, &konto, &bogen.bogen)?;
    let hier = |k: &str| k == id;
    Ok(Eigene { abgaben: b.abgaben.into_iter().filter(|a| hier(&a.kampagne)).collect(), antraege: b.antraege.into_iter().filter(|a| hier(&a.kampagne)).collect() })
}

#[tauri::command]
pub(crate) async fn unterschriften_eigene(app: AppHandle, kampagne: String) -> Result<Eigene, Fehler> {
    nebenher(app, move |_, z| eigene(z, &kampagne)).await
}

#[tauri::command]
pub(crate) async fn unterschrift_abgeben(app: AppHandle, kampagne: String, blatt: String, stand: String, text: String) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        mit_meinem_bogen(z, &kampagne, |k, b| gib_ab(k, b, &blatt, &stand, &text))?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

#[tauri::command]
pub(crate) async fn unterschrift_vorlage(app: AppHandle, kampagne: String, id: String, name: String, text: String) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        mit_meinem_bogen(z, &kampagne, |k, b| bringe_ein(k, b, &id, &name, &text))?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

#[tauri::command]
pub(crate) async fn unterschrift_vorlage_zurueck(app: AppHandle, kampagne: String, id: String) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        mit_meinem_bogen(z, &kampagne, |k, b| {
            if k.antworten.iter().any(|a| a.id == id && a.stand == u::AUSGELEGT) {
                return Err(kaputt("Deine Vorlage liegt schon aus."));
            }
            b.antraege.retain(|a| a.id != id);
            Ok(())
        })?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

// ---------- Pakete ----------

#[derive(Debug, Serialize)]
pub(crate) struct Paketdatei {
    pfad: String,
    schau: Paketschau,
}

pub(crate) fn paket_schau(zustand: &Zustand, pfad: &Path) -> Result<Paketschau, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let (k, dateien) = lies_paket(pfad)?;
    let artikel = crate::sitzungsbefehle::artikelsuche(zustand, &daten)?;
    let regeln = Regelordner::neu(&daten)?.lies()?;
    let da: Vec<_> = Kampagnenordner::neu(&daten)?.alle().into_iter().filter_map(|(_, k)| k.ok()).collect();
    Ok(kampagnenpaket::schau(&k, &dateien, &|a| artikel(a.split_once('/').map_or(a, |(_, k)| k), "").is_some(), &|id| regeln.eintrag(id).is_some(), &da))
}

type Inhalt = (kampagne::Kampagne, BTreeMap<String, Vec<u8>>);

fn lies_paket(pfad: &Path) -> Result<Inhalt, Fehler> {
    if std::fs::metadata(pfad).is_ok_and(|m| m.len() > kampagnenpaket::GROESSTES_PAKET as u64) {
        return Err(kaputt("Dieses Paket ist zu groß."));
    }
    kampagnenpaket::lies(&ablage::lies_bytes(pfad)?)
}

pub(crate) fn paket_einlesen(zustand: &Zustand, pfad: &Path) -> Result<String, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let (mut k, dateien) = lies_paket(pfad)?;
    // Artikel tragen hier oft einen anderen Arbeitsbereich davor. Gefunden
    // werden sie an ihrer Kennung.
    {
        let artikel = crate::sitzungsbefehle::artikelsuche(zustand, &daten)?;
        kampagnenpaket::richte_artikel(&mut k, &|a| artikel(a.split_once('/').map_or(a, |(_, k)| k), ""));
    }
    crate::sichere(zustand, Anlass::Import)?;
    schreibend(zustand, |o, _, s| Ok(kampagnenpaket::lege_an(o, k, dateien, s)?.id.to_string()))
}

/// Sichert eine Kampagne als eine Datei. Sie ist nicht verschlüsselt und
/// enthält alles Geheime; das sagt die Oberfläche dazu.
#[tauri::command]
pub(crate) async fn kampagne_paket_sichern(app: AppHandle, id: String) -> Result<bool, Fehler> {
    nebenher(app, move |app, z| {
        let daten = als_spielleitung(z)?;
        let id = kennung(&id)?;
        let o = Kampagnenordner::neu(&daten)?;
        let name: String = o.lies(&id)?.name.chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { ' ' }).collect();
        let name = if name.trim().is_empty() { "Kampagne" } else { name.trim() };
        let Some(pfad) = app.dialog().file().set_title("Kampagne sichern").set_file_name(format!("{name}.kampagne")).add_filter("Kampagnenpaket", &["kampagne"]).blocking_save_file().and_then(|w| w.into_path().ok()) else { return Ok(false) };
        ablage::schreibe_atomar(&pfad, &kampagnenpaket::packe(&o, &id, env!("CARGO_PKG_VERSION"))?)?;
        Ok(true)
    })
    .await
}

/// Zeigt, was in einem Paket steckt. Gespeichert wird nichts.
#[tauri::command]
pub(crate) async fn kampagne_paket_lesen(app: AppHandle) -> Result<Option<Paketdatei>, Fehler> {
    nebenher(app, move |app, z| {
        als_spielleitung(z)?;
        let Some(pfad) = app.dialog().file().set_title("Kampagnenpaket auswählen").add_filter("Kampagnenpaket", &["kampagne"]).blocking_pick_file().and_then(|w| w.into_path().ok()) else { return Ok(None) };
        Ok(Some(Paketdatei { schau: paket_schau(z, &pfad)?, pfad: pfad.to_string_lossy().into_owned() }))
    })
    .await
}

#[tauri::command]
pub(crate) async fn kampagne_paket_einlesen(app: AppHandle, pfad: String) -> Result<String, Fehler> {
    aendernd(app, move |_, z| paket_einlesen(z, Path::new(&pfad))).await
}

#[cfg(test)]
#[path = "unterschriftsbefehle_tests.rs"]
mod tests;
