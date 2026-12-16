//! Befehle zum Lesen des Wikis eines Arbeitsbereichs. Die Regeln stehen im
//! Kern (`kern/src/wiki`). Hier wird das Verzeichnis der Artikel je
//! Arbeitsbereich vorgehalten und vor jeder Antwort mit den Dateien
//! abgeglichen, damit Änderungen von außen sofort sichtbar sind.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Arbeitsbereich;
use kaiserreich_kern::wiki::suche::{Suchanfrage, Suchfilter, Treffer};
use kaiserreich_kern::wiki::{self, Ansicht, Bildmitte, Kurz, Liste, Listenanfrage, Uebersicht, Verzeichnis, Wiki, Wikieinstellungen, Zufallskarte};
use tauri::{Manager, State, WebviewWindow};

use crate::{Zustand, melde};

/// Die Verzeichnisse der Arbeitsbereiche, nach ihrem Artikelordner.
#[derive(Default)]
pub(crate) struct Verzeichnisse(Mutex<HashMap<PathBuf, Arc<Mutex<Verzeichnis>>>>);

/// Gleicht das Verzeichnis des Bereichs mit den Dateien ab und ruft `f` damit auf.
fn mit_wiki<T>(zustand: &Zustand, id: &str, f: impl FnOnce(&Wiki, &Wikieinstellungen) -> Result<T, Fehler>) -> Result<T, Fehler> {
    let bereich: Arbeitsbereich = zustand.datenordner()?.arbeitsbereich(id)?;
    let ordner = bereich.artikel_ordner();
    let eintrag = {
        let mut alle = zustand.wiki.0.lock().unwrap_or_else(|e| e.into_inner());
        alle.entry(ordner.clone()).or_insert_with(|| Arc::new(Mutex::new(Verzeichnis::neu(&ordner)))).clone()
    };
    let mut verzeichnis = eintrag.lock().unwrap_or_else(|e| e.into_inner());
    verzeichnis.aktualisiere()?;
    let aufbau = bereich.aufbau()?;
    let medien = bereich.medien_ordner();
    let einst = bereich.angaben.einstellungen.wiki.clone().bereinigt();
    f(&Wiki::neu(&verzeichnis, &aufbau, &medien), &einst)
}

#[tauri::command]
pub(crate) async fn wiki_uebersicht(zustand: State<'_, Zustand>, id: String) -> Result<Uebersicht, Fehler> {
    mit_wiki(&zustand, &id, |w, e| Ok(w.uebersicht(e)))
}

#[tauri::command]
pub(crate) async fn wiki_liste(zustand: State<'_, Zustand>, id: String, anfrage: Listenanfrage) -> Result<Liste, Fehler> {
    mit_wiki(&zustand, &id, |w, _| Ok(w.liste(&anfrage)))
}

#[tauri::command]
pub(crate) async fn wiki_artikel(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Ansicht, Fehler> {
    mit_wiki(&zustand, &id, |w, e| w.ansicht(&kennung, e))
}

/// Ein Treffer mit dem Arbeitsbereich, in dem er steht.
#[derive(serde::Serialize)]
pub(crate) struct Bereichstreffer {
    bereich: String,
    bereichsname: String,
    #[serde(flatten)]
    treffer: Treffer,
}

#[derive(serde::Serialize)]
pub(crate) struct Suchantwort {
    treffer: Vec<Bereichstreffer>,
    gesamt: usize,
}

/// Sucht im Arbeitsbereich `id` oder, mit `alle_bereiche`, in allen: zuerst
/// in `id`, dann in den übrigen nach Namen.
#[tauri::command]
pub(crate) async fn wiki_suche(zustand: State<'_, Zustand>, id: String, anfrage: Suchanfrage, alle_bereiche: bool) -> Result<Suchantwort, Fehler> {
    let mut bereiche = vec![id.clone()];
    if alle_bereiche {
        let alle = zustand.datenordner()?.arbeitsbereiche()?;
        bereiche.extend(alle.into_iter().filter_map(|e| e.ergebnis.ok()).map(|a| a.angaben.id.als_str().to_string()).filter(|b| *b != id));
    }
    let einzeln = bereiche.len() == 1;
    // Je Bereich so viele, dass die gewünschte Seite der zusammengesetzten Liste sicher dabei ist.
    let je = if anfrage.anzahl == 0 { 25 } else { anfrage.anzahl.min(200) };
    let mut teil = anfrage.clone();
    if !einzeln {
        teil.anzahl = anfrage.ab + je;
        teil.ab = 0;
    }
    let mut treffer = Vec::new();
    let mut gesamt = 0;
    for b in bereiche {
        let name = zustand.datenordner()?.arbeitsbereich(&b)?.angaben.name;
        let ergebnis = mit_wiki(&zustand, &b, |w, _| Ok(w.suche(&teil)))?;
        gesamt += ergebnis.gesamt;
        treffer.extend(ergebnis.treffer.into_iter().map(|t| Bereichstreffer { bereich: b.clone(), bereichsname: name.clone(), treffer: t }));
    }
    if !einzeln {
        treffer = treffer.into_iter().skip(anfrage.ab).take(je).collect();
    }
    Ok(Suchantwort { treffer, gesamt })
}

/// Was die Filter der Suche anbieten, für eine Kategorie oder alle.
#[tauri::command]
pub(crate) async fn wiki_suchfilter(zustand: State<'_, Zustand>, id: String, kategorie: Option<String>) -> Result<Suchfilter, Fehler> {
    mit_wiki(&zustand, &id, |w, _| Ok(w.suchfilter(kategorie.as_deref())))
}

/// Zuletzt geänderte Artikel ab Stelle `ab`, höchstens bis zum 500. Artikel.
#[tauri::command]
pub(crate) async fn wiki_zuletzt(zustand: State<'_, Zustand>, id: String, ab: usize, anzahl: usize) -> Result<Vec<Kurz>, Fehler> {
    mit_wiki(&zustand, &id, |w, _| Ok(w.zuletzt(ab, anzahl.min(500))))
}

/// Je gewählter Kategorie oder Unter-Kategorie ein zufälliger Artikel.
#[tauri::command]
pub(crate) async fn wiki_zufall(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Zufallskarte>, Fehler> {
    mit_wiki(&zustand, &id, |w, e| Ok(w.zufall(&e.zufall)))
}

/// Setzt den Bildausschnitt eines Artikels in Prozent, oder entfernt ihn.
#[tauri::command]
pub(crate) async fn wiki_bildmitte(zustand: State<'_, Zustand>, id: String, kennung: String, mitte: Option<Bildmitte>) -> Result<(), Fehler> {
    mit_wiki(&zustand, &id, |w, _| wiki::setze_bildmitte(w.verzeichnis, &kennung, mitte))
}

/// Alle Artikel mit Bild, für das Bildausschnitt-Werkzeug.
#[tauri::command]
pub(crate) async fn wiki_bilder(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Kurz>, Fehler> {
    mit_wiki(&zustand, &id, |w, _| Ok(w.bilder()))
}

/// Öffnet einen Verweis nach außen im Standard-Browser oder E-Mail-Programm.
/// Der Kern prüft vorher, dass es wirklich eine Webseite oder E-Mail-Adresse ist.
#[tauri::command]
pub(crate) fn oeffne_adresse(app: tauri::AppHandle, adresse: String) -> Result<(), Fehler> {
    use tauri_plugin_opener::OpenerExt;
    if !wiki::darstellung::adresse_erlaubt(&adresse) {
        return Err(Fehler::AdresseNichtErlaubt);
    }
    app.opener().open_url(adresse, None::<&str>).map_err(|e| Fehler::BrowserFehlt { grund: e.to_string() })
}

/// Speichert die Wiki-Einstellungen eines Arbeitsbereichs und sagt es den anderen Fenstern.
#[tauri::command]
pub(crate) fn wiki_einstellungen_speichern(
    fenster: WebviewWindow,
    zustand: State<'_, Zustand>,
    id: String,
    einstellungen: Wikieinstellungen,
) -> Result<Wikieinstellungen, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let mut bereich = zustand.datenordner()?.arbeitsbereich(&id)?;
    bereich.angaben.einstellungen.wiki = einstellungen.bereinigt();
    bereich.speichere()?;
    melde(fenster.app_handle(), "arbeitsbereiche", fenster.label(), ());
    Ok(bereich.angaben.einstellungen.wiki)
}
