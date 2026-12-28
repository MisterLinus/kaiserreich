//! Befehle zum Lesen des Wikis eines Arbeitsbereichs. Die Regeln stehen im
//! Kern (`kern/src/wiki`). Hier wird das Verzeichnis der Artikel je
//! Arbeitsbereich vorgehalten und vor einer Antwort mit den Dateien
//! abgeglichen: sofort, wenn die App selbst etwas geschrieben hat, sonst
//! höchstens alle zwei Sekunden. Änderungen von außen erscheinen so nach
//! spätestens zwei Sekunden.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Arbeitsbereich;
use kaiserreich_kern::wiki::suche::{Suchanfrage, Suchfilter, Treffer};
use kaiserreich_kern::aufbau::Aufbau;
use kaiserreich_kern::papierkorb::Art;
use kaiserreich_kern::wiki::aufbauen::{self, Aufbaustand};
use kaiserreich_kern::wiki::unterkategorien::{self, Zusammenlegung, Zusammenrueckweg, Zusammenvorschau};
use kaiserreich_kern::leseecke::{self, LeseEcke, Leseansicht};
use kaiserreich_kern::artikel::kopf::{Historikbaum, Historikzeile, Stammbaum};
use kaiserreich_kern::wiki::historik::Historikansicht;
use kaiserreich_kern::zeit::Zeitraum;
use kaiserreich_kern::wiki::stammbaum::Baumansicht;
use kaiserreich_kern::wiki::listen::{Abfrage, Gespeicherte, Listenergebnis};
use kaiserreich_kern::wiki::verlinkung::{self, Erwaehnungen, Schlagwortplan, Setzung, Uebernahme, Verlinkung, Vorschlaege};
use kaiserreich_kern::wiki::bezuege::{self, Bezuege, Umzug};
use kaiserreich_kern::wiki::schreiben::{self, Entwurf, Formular, Gespeichert};
use kaiserreich_kern::wiki::{self, Ansicht, Bildmitte, Kurz, Liste, Listenanfrage, Uebersicht, Verzeichnis, Wiki, Wikieinstellungen, Zufallskarte};
use kaiserreich_kern::wiki::familien::{self, Familienperson, Familienplan, Familienprotokoll};
use kaiserreich_kern::wiki::zusammenfuehren::{self, Auftrag, Paar, Rueckweg, Vorschau};
use kaiserreich_kern::wiki::weltdaten::{self, Weltdatenplan, Weltuebernahme};
use kaiserreich_kern::wiki::zeitfilter::{Weltwahl, Weltzeit, ZEITFILTER_AN};
use kaiserreich_kern::kalender::{self, Kalenderregeln, Kalendervorlage};
use kaiserreich_kern::artikel::Hauptteil;
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::wiki::kiexport::KiTeil;
use kaiserreich_kern::ki::plan::Weltworte;
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::{Zustand, melde};

/// Die Verzeichnisse der Arbeitsbereiche, nach ihrem Artikelordner, und
/// die Sichten einzelner Betrachter darauf, mit dem Stand, aus dem sie entstanden.
/// Dazu, was die KI sich von den Wörtern jeder Welt merkt.
#[derive(Default)]
pub(crate) struct Verzeichnisse(pub(crate) Mutex<HashMap<PathBuf, Arc<Mutex<Verzeichnis>>>>, Mutex<HashMap<(PathBuf, String), Arc<Verzeichnis>>>, Mutex<HashMap<PathBuf, Arc<Weltworte>>>);

impl Verzeichnisse {
    /// Die Sicht des Betrachters auf das Verzeichnis (P-14). Sie wird neu
    /// gebildet, sobald sich das Verzeichnis geändert hat.
    pub(crate) fn sicht(&self, ordner: &std::path::Path, betrachter: &kaiserreich_kern::sicht::Betrachter, ganz: &Verzeichnis) -> Arc<Verzeichnis> {
        let schluessel = (ordner.to_path_buf(), format!("{betrachter:?}"));
        let mut sichten = self.1.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(s) = sichten.get(&schluessel).filter(|s| s.stand_nr() == ganz.stand_nr()) {
            return s.clone();
        }
        let neu = Arc::new(ganz.fuer(betrachter));
        sichten.insert(schluessel, neu.clone());
        neu
    }

    pub(crate) fn weltworte(&self, ordner: &std::path::Path) -> Arc<Weltworte> {
        self.2.lock().unwrap_or_else(|e| e.into_inner()).entry(ordner.to_path_buf()).or_default().clone()
    }

    pub(crate) fn vergiss_weltworte(&self) {
        self.2.lock().unwrap_or_else(|e| e.into_inner()).values().for_each(|w| w.vergiss());
    }
}

/// Gleicht das Verzeichnis des Bereichs mit den Dateien ab und ruft `f` damit auf.
fn mit_wiki<T>(zustand: &Zustand, id: &str, f: impl FnOnce(&Wiki, &Wikieinstellungen) -> Result<T, Fehler>) -> Result<T, Fehler> {
    mit_bereich(zustand, id, |w, e, _| f(w, e))
}

/// Wie [`mit_wiki`], im oben gewählten Weltjahr (Zeitfilter, Schritt 5).
/// Nur was der Leser sieht, läuft hierüber; Bearbeiten, Abgleich und
/// Prüfungen sehen immer den ganzen Artikel.
fn im_weltjahr<T>(zustand: &Zustand, id: &str, f: impl FnOnce(&Wiki, &Wikieinstellungen) -> Result<T, Fehler>) -> Result<T, Fehler> {
    bereich_wiki(zustand, id, true, false, |w, e, _| f(w, e))
}

/// Wie [`mit_wiki`], mit dem Arbeitsbereich dazu (etwa für seinen Papierkorb).
pub(crate) fn mit_bereich<T>(zustand: &Zustand, id: &str, f: impl FnOnce(&Wiki, &Wikieinstellungen, &Arbeitsbereich) -> Result<T, Fehler>) -> Result<T, Fehler> {
    bereich_wiki(zustand, id, false, false, f)
}

/// Wie [`mit_bereich`], auf einer Kopie des Verzeichnisses. Solange `f`
/// rechnet, wartet sonst niemand. Danach kann es schon ein neueres geben.
pub(crate) fn mit_kopie<T>(zustand: &Zustand, id: &str, f: impl FnOnce(&Wiki, &Wikieinstellungen, &Arbeitsbereich) -> Result<T, Fehler>) -> Result<T, Fehler> {
    bereich_wiki(zustand, id, false, true, f)
}

/// Die Weltjahr-Wahl, die ein Lesen anwendet: keine, wenn der Befehl ohne
/// Zeitfilter liest oder der Filter abgeschaltet ist (E-080).
fn anzuwendende_wahl(zeitfilter: bool, an: bool, gesetzt: &Weltwahl) -> Weltwahl {
    if zeitfilter && an { gesetzt.clone() } else { Weltwahl::default() }
}

fn bereich_wiki<T>(zustand: &Zustand, id: &str, zeitfilter: bool, als_kopie: bool, f: impl FnOnce(&Wiki, &Wikieinstellungen, &Arbeitsbereich) -> Result<T, Fehler>) -> Result<T, Fehler> {
    let bereich: Arbeitsbereich = zustand.datenordner()?.arbeitsbereich(id)?;
    let ordner = bereich.artikel_ordner();
    let eintrag = {
        let mut alle = zustand.wiki.0.lock().unwrap_or_else(|e| e.into_inner());
        alle.entry(ordner.clone()).or_insert_with(|| Arc::new(Mutex::new(Verzeichnis::neu(&ordner)))).clone()
    };
    let mut verzeichnis = eintrag.lock().unwrap_or_else(|e| e.into_inner());
    verzeichnis.aktualisiere_falls_noetig()?;
    let aufbau = bereich.aufbau()?;
    let medien = bereich.medien_ordner();
    let einst = bereich.angaben.einstellungen.wiki.clone().bereinigt();
    let betrachter = crate::sperre(&zustand.betrachter).clone();
    let wahl = anzuwendende_wahl(zeitfilter, ZEITFILTER_AN, &crate::sperre(&zustand.weltwahl));
    if !betrachter.ist_spielleiter() {
        // Alle anderen lesen nur ihre Sicht der Welt (P-14): ohne Geheimes,
        // ohne Papierkorb und ohne Dateipfade.
        let sicht = zustand.wiki.sicht(&ordner, &betrachter, &verzeichnis);
        drop(verzeichnis);
        return f(&Wiki::neu(&sicht, &aufbau, &medien).mit_einstellungen(&einst).mit_weltwahl(&wahl, &einst), &einst, &bereich);
    }
    let kopie;
    let verzeichnis: &Verzeichnis = if als_kopie {
        kopie = verzeichnis.clone();
        drop(verzeichnis);
        &kopie
    } else {
        &verzeichnis
    };
    f(&Wiki::neu(verzeichnis, &aufbau, &medien).mit_papierkorb(bereich.papierkorb()).mit_einstellungen(&einst).mit_weltwahl(&wahl, &einst), &einst, &bereich)
}

/// Was oben im Wiki als Weltjahr gewählt ist, gelesen in diesem Wiki.
#[derive(serde::Serialize)]
pub(crate) struct Weltjahr {
    wahl: Weltwahl,
    /// Die Wahl in diesem Wiki; fehlt sie, ist der Filter hier aus.
    zeit: Option<Weltzeit>,
    /// Die Gegenwart in Worten, etwa „22. Mew 1252 n.d.g.K“.
    gegenwart: Option<String>,
}

fn weltjahr_in(zustand: &Zustand, id: &str) -> Result<Weltjahr, Fehler> {
    let wahl = crate::sperre(&zustand.weltwahl).clone();
    mit_wiki(zustand, id, |w, e| {
        let zeit = w.weltzeit_aus(&wahl, e).ok().flatten();
        Ok(Weltjahr { gegenwart: w.gegenwart_in_worten(e), wahl, zeit })
    })
}

/// Das oben gewählte Weltjahr, gelesen im Wiki `id`.
#[tauri::command]
pub(crate) async fn weltjahr(zustand: State<'_, Zustand>, id: String) -> Result<Weltjahr, Fehler> {
    weltjahr_in(&zustand, &id)
}

/// Wählt das Weltjahr für die ganze App. Ohne Text ist der Filter aus
/// („Gegenwart“). Spieler können nur zurückgehen, nie über die Gegenwart
/// hinaus. Ändert keine Datei.
#[tauri::command]
pub(crate) async fn weltjahr_setzen(zustand: State<'_, Zustand>, id: String, wahl: Weltwahl) -> Result<Weltjahr, Fehler> {
    if !ZEITFILTER_AN {
        // Abgeschaltet (E-080): Die Wahl bleibt „Gegenwart“.
        return weltjahr_in(&zustand, &id);
    }
    let wahl = Weltwahl { text: wahl.text.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()), ..wahl };
    mit_wiki(&zustand, &id, |w, e| {
        let Some(zeit) = w.weltzeit_aus(&wahl, e)? else { return Ok(()) };
        if ueber_die_gegenwart(ist_spielleitung(&zustand), zeit.anfang, w.gegenwart(e).map(|(_, heute)| heute)) {
            return Err(Fehler::Kalender("Über die Gegenwart hinaus lässt sich nicht blicken.".into()));
        }
        Ok(())
    })?;
    *crate::sperre(&zustand.weltwahl) = wahl;
    weltjahr_in(&zustand, &id)
}

/// Will ein Spieler über die Gegenwart hinaus blicken? Die Spielleitung
/// darf jedes Jahr wählen; ohne Gegenwart gibt es keine Grenze.
fn ueber_die_gegenwart(spielleitung: bool, anfang: i64, heute: Option<i64>) -> bool {
    !spielleitung && heute.is_some_and(|h| anfang > h)
}

/// Ist gerade die Spielleitung am Werk?
fn ist_spielleitung(zustand: &Zustand) -> bool {
    crate::sperre(&zustand.betrachter).ist_spielleiter()
}

/// Holt einen früheren Text („Artikel leeren“) in seinen Artikel zurück.
/// `false`, wenn der Eintrag kein früherer Text ist.
pub(crate) fn hole_text_zurueck(zustand: &Zustand, daten: &kaiserreich_kern::datenordner::Datenordner, eintrag: &str) -> Result<bool, Fehler> {
    let Some(bereich) = daten.bereich_mit_eintrag(eintrag) else { return Ok(false) };
    if bereich.papierkorb().art_von(eintrag)?.0 != Art::Text {
        return Ok(false);
    }
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(zustand, &bereich.angaben.id.to_string(), |w, _, _| w.setze_text_zurueck(eintrag))?;
    Ok(true)
}

/// Die Artikel, die gleich endgültig gelöscht werden (alle oder einer),
/// mit ihrem Arbeitsbereich. Danach werden sie in den Stammbäumen zu
/// Platzhaltern, siehe [`nach_endgueltigem_loeschen`].
pub(crate) fn vor_endgueltigem_loeschen(daten: &kaiserreich_kern::datenordner::Datenordner, nur: Option<&str>) -> Vec<(String, kaiserreich_kern::artikel::Artikel)> {
    let mut aus = Vec::new();
    for bereich in daten.bereiche().unwrap_or_default() {
        for (id, _, _, datei) in bereich.papierkorb().artikel() {
            if nur.is_none_or(|n| n == id)
                && let Ok(a) = kaiserreich_kern::artikel::Artikel::lies_datei(&datei)
            {
                aus.push((bereich.angaben.id.to_string(), a));
            }
        }
    }
    aus
}

pub(crate) fn nach_endgueltigem_loeschen(zustand: &Zustand, geloescht: Vec<(String, kaiserreich_kern::artikel::Artikel)>) {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    for (bereich, artikel) in geloescht {
        if let Err(f) = mit_bereich(zustand, &bereich, |w, _, _| w.mache_zu_platzhalter(&artikel)) {
            crate::berichtbefehle::halte_fest(zustand, kaiserreich_kern::fehlerbericht::Quelle::Kern, &format!("„{}“ ließ sich in den Stammbäumen nicht zum Platzhalter machen.", artikel.kopf.titel), &f.to_string());
        }
        if let Err(f) = mit_bereich(zustand, &bereich, |w, _, _| w.balken_ohne_artikel(&artikel)) {
            crate::berichtbefehle::halte_fest(zustand, kaiserreich_kern::fehlerbericht::Quelle::Kern, &format!("Die Balken von „{}“ konnten in den Historikbäumen den Namen nicht behalten.", artikel.kopf.titel), &f.to_string());
        }
        if let Err(f) = mit_bereich(zustand, &bereich, |w, _, _| w.vergiss_schlagworte_von(&artikel)) {
            crate::berichtbefehle::halte_fest(zustand, kaiserreich_kern::fehlerbericht::Quelle::Kern, &format!("„{}“ ließ sich nicht aus den Schlagworten der anderen Artikel nehmen.", artikel.kopf.titel), &f.to_string());
        }
    }
}

#[tauri::command]
pub(crate) async fn wiki_uebersicht(zustand: State<'_, Zustand>, id: String) -> Result<Uebersicht, Fehler> {
    // Stammbäume gehören zu den Familien. Stehen sie noch woanders (aus einer
    // älteren Fassung), ziehen sie beim Öffnen einmal um. Das schreibt nur,
    // wenn sich etwas ändert; ein Fehler dabei hält das Öffnen nicht auf.
    // Nur die Spielleitung schreibt (P-14).
    if ist_spielleitung(&zustand) {
        let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
        if let Err(f) = mit_bereich(&zustand, &id, |w, _, bereich| aufbauen::stammbaeume_zu_familien(bereich, w.verzeichnis)) {
            crate::berichtbefehle::halte_fest(&zustand, kaiserreich_kern::fehlerbericht::Quelle::Kern, "Die Stammbäume ließen sich nicht zu den Familien ziehen.", &f.to_string());
        }
    }
    mit_wiki(&zustand, &id, |w, e| Ok(w.uebersicht(e)))
}

#[tauri::command]
pub(crate) async fn wiki_liste(zustand: State<'_, Zustand>, id: String, anfrage: Listenanfrage) -> Result<Liste, Fehler> {
    im_weltjahr(&zustand, &id, |w, _| Ok(w.liste(&anfrage)))
}

#[tauri::command]
pub(crate) async fn wiki_artikel(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Ansicht, Fehler> {
    im_weltjahr(&zustand, &id, |w, e| w.ansicht(&kennung, e))
}

/// Der KI-Export eines Artikels (0.4.5), nur für die Spielleitung.
#[derive(serde::Serialize)]
pub(crate) struct KiExport {
    /// Fehlt, wenn ohne Geheimes nichts übrig bleibt.
    text: Option<String>,
    /// Etwas Geheimes blieb draußen.
    ausgelassen: bool,
}

/// Der Artikel als Text für die Zwischenablage. Ohne `mit_geheimem` liest er
/// die Welt wie ein Zuschauer: Geheimes kommt darin nicht vor.
#[tauri::command]
pub(crate) async fn wiki_ki_export(zustand: State<'_, Zustand>, id: String, kennung: String, teil: KiTeil, mit_geheimem: bool) -> Result<KiExport, Fehler> {
    let (alles, haupt) = mit_wiki(&zustand, &id, |w, e| {
        let haupt = Hauptteil::von(&w.verzeichnis.lies(&Kennung::parse(&kennung)?)?);
        Ok((w.ki_export(&kennung, e, teil, &haupt)?, haupt))
    })?;
    if mit_geheimem {
        return Ok(KiExport { text: alles, ausgelassen: false });
    }
    let offen = mit_bereich(&zustand, &id, |w, e, b| {
        let sicht = zustand.wiki.sicht(&b.artikel_ordner(), &kaiserreich_kern::sicht::Betrachter::Zuschauer, w.verzeichnis);
        match Wiki::neu(&sicht, w.aufbau, w.medien).mit_einstellungen(e).ki_export(&kennung, e, teil, &haupt) {
            Ok(text) => Ok(text),
            Err(Fehler::ArtikelFehlt(_)) => Ok(None),
            Err(f) => Err(f),
        }
    })?;
    Ok(KiExport { ausgelassen: offen != alles, text: offen })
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
        let ergebnis = bereich_wiki(&zustand, &b, true, false, |w, _, bereich| {
            // Spitznamen und Notizen gelten nur für den, der sie vergeben hat: für die
            // Spielleitung ihre, für einen angemeldeten Spieler seine
            // (Schritt 11). In der Spieleransicht gilt keiner.
            let ecke = spitznamen_von(&zustand).and_then(|nutzer| bereich.lese_ecke(&nutzer).ok()).unwrap_or_default();
            Ok(w.suche_mit(&teil, &ecke.spitznamen, &ecke.notizen_je_artikel()))
        })?;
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

/// Die direkten Untereinträge eines Artikels aus allen Kategorien.
#[tauri::command]
pub(crate) async fn wiki_kinder(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Vec<Kurz>, Fehler> {
    im_weltjahr(&zustand, &id, |w, _| Ok(w.kinder_von(&kaiserreich_kern::kennung::Kennung::parse(&kennung)?)))
}

/// Je gewählter Kategorie oder Unter-Kategorie ein zufälliger Artikel.
#[tauri::command]
pub(crate) async fn wiki_zufall(zustand: State<'_, Zustand>, id: String, anzahl: Option<usize>) -> Result<Vec<Zufallskarte>, Fehler> {
    im_weltjahr(&zustand, &id, |w, e| Ok(w.zufall(&e.zufall, anzahl.unwrap_or(0))))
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
    let einstellungen = einstellungen.bereinigt();
    // Eine unmögliche Gegenwart wird gar nicht erst gespeichert (B-28).
    if einstellungen.gegenwart.is_some() {
        mit_wiki(&zustand, &id, |w, _| w.pruefe_gegenwart(&einstellungen))?;
    }
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let mut bereich = zustand.datenordner()?.arbeitsbereich(&id)?;
    bereich.angaben.einstellungen.wiki = einstellungen;
    bereich.speichere()?;
    melde(fenster.app_handle(), "arbeitsbereiche", fenster.label(), ());
    Ok(bereich.angaben.einstellungen.wiki)
}

// ---------- Aufbau ----------

/// Der Aufbau mit der Zahl der Artikel je Kategorie und Unter-Kategorie.
#[tauri::command]
pub(crate) async fn wiki_aufbau(zustand: State<'_, Zustand>, id: String) -> Result<Aufbaustand, Fehler> {
    mit_bereich(&zustand, &id, |w, _, b| aufbauen::aufbaustand(b, w.verzeichnis))
}

/// Übernimmt den in der App geänderten Aufbau.
#[tauri::command]
pub(crate) async fn wiki_aufbau_speichern(fenster: WebviewWindow, zustand: State<'_, Zustand>, id: String, aufbau: Aufbau, vorher: Option<Aufbau>) -> Result<Aufbaustand, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let stand = mit_bereich(&zustand, &id, |w, _, b| {
        aufbauen::uebernimm_aufbau(b, w.verzeichnis, vorher.as_ref(), aufbau)?;
        Ok(())
    });
    stand?;
    melde(fenster.app_handle(), "arbeitsbereiche", fenster.label(), ());
    mit_bereich(&zustand, &id, |w, _, b| aufbauen::aufbaustand(b, w.verzeichnis))
}

/// Benennt eine Unter-Kategorie samt ihren Artikeln um.
#[tauri::command]
pub(crate) async fn wiki_unter_umbenennen(app: tauri::AppHandle, zustand: State<'_, Zustand>, id: String, typ: String, alt: String, neu: String) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let n = mit_bereich(&zustand, &id, |w, _, b| aufbauen::benenne_unter_um(b, w.verzeichnis, &typ, &alt, &neu))?;
    // Gespeichert ist der Name ohne doppelte Leerzeichen.
    let neu = neu.split_whitespace().collect::<Vec<_>>().join(" ");
    ziehe_mit(&app, &zustand, &id, &[Umzug::neu(&typ, &alt, &typ, &neu)])?;
    Ok(n)
}

/// Gemerkte Suchen, Listen und Zufallsplätze ziehen mit (0.4.3). Für die
/// Spieler ist das keine Neuigkeit.
fn ziehe_mit(app: &tauri::AppHandle, zustand: &State<'_, Zustand>, id: &str, umzuege: &[Umzug]) -> Result<Bezuege, Fehler> {
    let b = mit_bereich(zustand, id, |w, _, b| bezuege::ziehe_mit(b, w.verzeichnis, umzuege))?;
    nach_dem_umzug(app, zustand, &b);
    Ok(b)
}

fn nach_dem_umzug(app: &tauri::AppHandle, zustand: &State<'_, Zustand>, b: &Bezuege) {
    if b.anzahl() == 0 {
        return;
    }
    if let Ok(daten) = zustand.datenordner() {
        for (kennung, ..) in &b.absaetze {
            let _ = daten.merke_leise(kennung, true, crate::geraet::jetzt());
        }
    }
    // Auch das eigene Fenster lädt neu, sonst speicherte es die alten Suchen zurück.
    melde(app, "arbeitsbereiche", "app", ());
}

/// Zieht eine Unter-Kategorie samt ihren Artikeln in eine andere Kategorie.
#[tauri::command]
pub(crate) async fn wiki_unter_verschieben(app: tauri::AppHandle, zustand: State<'_, Zustand>, id: String, von: String, unter: String, nach: String, stelle: Option<usize>) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let n = mit_bereich(&zustand, &id, |w, _, b| unterkategorien::verschiebe_unter(b, w.verzeichnis, &von, &unter, &nach, stelle))?;
    if von != nach {
        ziehe_mit(&app, &zustand, &id, &[Umzug::neu(&von, &unter, &nach, &unter)])?;
    }
    Ok(n)
}

#[tauri::command]
pub(crate) async fn wiki_zusammenlegen_vorschau(zustand: State<'_, Zustand>, id: String, auftrag: Zusammenlegung) -> Result<Zusammenvorschau, Fehler> {
    mit_bereich(&zustand, &id, |w, _, b| unterkategorien::zusammenlegen_vorschau(b, w.verzeichnis, &auftrag))
}

/// Legt zwei Unter-Kategorien zusammen. Für die Spieler ist das keine
/// Neuigkeit: Die Artikel kommen an, aber ohne Hinweis.
#[tauri::command]
pub(crate) async fn wiki_zusammenlegen(app: tauri::AppHandle, zustand: State<'_, Zustand>, id: String, auftrag: Zusammenlegung) -> Result<Zusammenrueckweg, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let mut rueck = mit_bereich(&zustand, &id, |w, _, b| unterkategorien::lege_zusammen(b, w.verzeichnis, &auftrag))?;
    merke_still(&zustand, &rueck);
    rueck.bezuege = ziehe_mit(&app, &zustand, &id, &Umzug::zusammenlegung(&rueck, &auftrag.wert_bleibt, &auftrag.wert_weg))?;
    Ok(rueck)
}

#[tauri::command]
pub(crate) async fn wiki_zusammenlegen_zurueck(app: tauri::AppHandle, zustand: State<'_, Zustand>, id: String, rueckweg: Zusammenrueckweg) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let n = mit_bereich(&zustand, &id, |w, _, b| unterkategorien::nimm_zusammenlegung_zurueck(b, w.verzeichnis, &rueckweg))?;
    merke_still(&zustand, &rueckweg);
    mit_bereich(&zustand, &id, |w, _, b| bezuege::nimm_zurueck(b, w.verzeichnis, &rueckweg.bezuege))?;
    nach_dem_umzug(&app, &zustand, &rueckweg.bezuege);
    Ok(n)
}

// ---------- Doppelartikel (0.4.3) ----------

/// Mögliche Doppel, ohne die als „kein Doppel“ abgehakten.
#[tauri::command]
pub(crate) async fn wiki_doppel(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Paar>, Fehler> {
    mit_wiki(&zustand, &id, |w, e| Ok(w.moegliche_doppel(&e.keine_doppel)))
}

#[tauri::command]
pub(crate) async fn wiki_zusammenfuehren_vorschau(zustand: State<'_, Zustand>, id: String, auftrag: Auftrag) -> Result<Vorschau, Fehler> {
    mit_bereich(&zustand, &id, |w, _, b| w.zusammenfuehren_vorschau(b, &auftrag))
}

/// Führt zwei Artikel zusammen. Liefert die Nummer für Strg+Z; der Rückweg
/// selbst bleibt hier, solange die App läuft.
#[tauri::command]
pub(crate) async fn wiki_zusammenfuehren(app: AppHandle, zustand: State<'_, Zustand>, id: String, auftrag: Auftrag) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let rueck = mit_bereich(&zustand, &id, |w, _, b| w.fuehre_zusammen(b, &auftrag))?;
    nach_dem_zusammenfuehren(&app, &zustand, &rueck);
    let mut alle = crate::sperre(&zustand.zusammenfuehrungen);
    alle.push((id, rueck));
    Ok(alle.len() - 1)
}

#[tauri::command]
pub(crate) async fn wiki_zusammenfuehren_zurueck(app: AppHandle, zustand: State<'_, Zustand>, nummer: usize) -> Result<(), Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let (id, rueck) = crate::sperre(&zustand.zusammenfuehrungen).get(nummer).cloned().ok_or(Fehler::PapierkorbFehlt)?;
    mit_bereich(&zustand, &id, |_, _, b| zusammenfuehren::nimm_zurueck(b, &rueck))?;
    nach_dem_zusammenfuehren(&app, &zustand, &rueck);
    Ok(())
}

/// Für die Spieler ist das keine Neuigkeit, und die Fenster laden die
/// gemerkten Suchen neu.
fn nach_dem_zusammenfuehren(app: &AppHandle, zustand: &State<'_, Zustand>, rueck: &Rueckweg) {
    if let Ok(daten) = zustand.datenordner() {
        for kennung in rueck.artikel().chain([rueck.weg.as_str()]) {
            let _ = daten.merke_leise(kennung, true, crate::geraet::jetzt());
        }
    }
    melde(app, "arbeitsbereiche", "app", ());
}

fn merke_still(zustand: &State<'_, Zustand>, rueck: &Zusammenrueckweg) {
    if let Ok(daten) = zustand.datenordner() {
        for a in &rueck.artikel {
            let _ = daten.merke_leise(&a.kennung, true, crate::geraet::jetzt());
        }
    }
}

/// Hängt Artikel in eine andere Kategorie oder Unter-Kategorie.
#[tauri::command]
pub(crate) async fn wiki_artikel_umhaengen(zustand: State<'_, Zustand>, id: String, kennungen: Vec<String>, typ: String, unter: Option<String>) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, b| aufbauen::verschiebe_artikel(b, w.verzeichnis, &kennungen, &typ, unter.as_deref()))
}

/// Setzt die Sichtbarkeit vieler Artikel (Mehrfachauswahl, Schritt 9) und
/// liefert die alten Werte für Strg+Z.
#[tauri::command]
pub(crate) async fn wiki_sichten_setzen(
    zustand: State<'_, Zustand>,
    id: String,
    sichten: Vec<(String, kaiserreich_kern::sicht::Sicht)>,
) -> Result<Vec<(String, kaiserreich_kern::sicht::Sicht)>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, b| aufbauen::setze_sichten(b, w.verzeichnis, &sichten))
}

// ---------- Auto-Verlinkung und Schlagworte ----------

/// Verweis-Vorschläge für die Absätze im Editor.
#[tauri::command]
pub(crate) async fn wiki_vorschlaege(zustand: State<'_, Zustand>, id: String, kennung: Option<String>, absaetze: Vec<String>) -> Result<Vorschlaege, Fehler> {
    mit_bereich(&zustand, &id, |w, _, b| Ok(w.vorschlaege(&b.verlinkung(w.verzeichnis)?, kennung.as_deref(), &absaetze)))
}

/// Ausnahmen und Umschreibliste, dazu die Titel der Ziele.
#[derive(serde::Serialize)]
pub(crate) struct Verlinkungsstand {
    #[serde(flatten)]
    verlinkung: Verlinkung,
    titel: std::collections::BTreeMap<String, String>,
}

fn verlinkungsstand(w: &Wiki, b: &Arbeitsbereich) -> Result<Verlinkungsstand, Fehler> {
    let verlinkung = b.verlinkung(w.verzeichnis)?;
    let titel = verlinkung.umleitungen.iter().filter_map(|u| w.verzeichnis.finde_str(&u.ziel).map(|e| (u.ziel.clone(), e.titel.clone()))).collect();
    Ok(Verlinkungsstand { verlinkung, titel })
}

#[tauri::command]
pub(crate) async fn wiki_verlinkung(zustand: State<'_, Zustand>, id: String) -> Result<Verlinkungsstand, Fehler> {
    mit_bereich(&zustand, &id, |w, _, b| verlinkungsstand(w, b))
}

// ---------- Stammbäume ----------

#[tauri::command]
pub(crate) async fn wiki_stammbaum(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Baumansicht, Fehler> {
    mit_wiki(&zustand, &id, |w, _| w.stammbaum(&kennung))
}

/// Speichert Anordnung, Standardrahmen und Platzhalter eines Baumes.
#[tauri::command]
pub(crate) async fn wiki_stammbaum_speichern(zustand: State<'_, Zustand>, id: String, kennung: String, baum: Stammbaum) -> Result<(), Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.speichere_stammbaum(&kennung, baum))
}

#[tauri::command]
pub(crate) async fn wiki_stammbaum_anlegen(zustand: State<'_, Zustand>, id: String, titel: String, rahmen: String, familie: Option<String>) -> Result<String, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    // Stammbäume gehören zu den Familien; stehen sie noch woanders, ziehen sie vorher um.
    mit_bereich(&zustand, &id, |w, _, bereich| aufbauen::stammbaeume_zu_familien(bereich, w.verzeichnis))?;
    mit_wiki(&zustand, &id, |w, _| Ok(w.lege_stammbaum_an(&titel, &rahmen, familie.as_deref())?.als_str().to_string()))
}

/// Knüpft eine Linie: `nach` ist für `von` die `art`.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn wiki_linie_knuepfen(
    zustand: State<'_, Zustand>,
    id: String,
    baum: String,
    von: String,
    art: String,
    nach: String,
    name: Option<String>,
    geheim: bool,
    freigabe: Option<kaiserreich_kern::sicht::Freigabe>,
) -> Result<(), Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.knuepfe_frei(&baum, &von, &art, &nach, name.as_deref(), geheim, freigabe.as_ref()))
}

/// Knüpft eine neue Linie. Gibt es sie schon, bleibt sie, wie sie ist.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn wiki_linie_neu_knuepfen(
    zustand: State<'_, Zustand>,
    id: String,
    baum: String,
    von: String,
    art: String,
    nach: String,
    name: Option<String>,
    geheim: bool,
    freigabe: Option<kaiserreich_kern::sicht::Freigabe>,
    zeit: Option<kaiserreich_kern::zeit::Zeitraum>,
) -> Result<(), Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.knuepfe_neu(&baum, &von, &art, &nach, name.as_deref(), geheim, freigabe.as_ref(), zeit))
}

/// Löst eine Linie. Liefert, ob es sie gab und ob sie geheim war.
#[tauri::command]
pub(crate) async fn wiki_linie_loesen(zustand: State<'_, Zustand>, id: String, baum: String, von: String, art: String, nach: String, name: Option<String>) -> Result<Option<bool>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.loese(&baum, &von, &art, &nach, name.as_deref()))
}

#[tauri::command]
pub(crate) async fn wiki_rahmen_setzen(zustand: State<'_, Zustand>, id: String, kennung: String, rahmen: Option<String>) -> Result<(), Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.setze_rahmen(&kennung, rahmen.as_deref()))
}

#[tauri::command]
pub(crate) async fn wiki_platzhalter_umwandeln(zustand: State<'_, Zustand>, id: String, baum: String, platz: String, typ: String, unter: Option<String>) -> Result<String, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| Ok(w.wandle_platzhalter(&baum, &platz, &typ, unter.as_deref())?.als_str().to_string()))
}

// ---------- Historikbäume (Schritt 6) ----------

#[tauri::command]
pub(crate) async fn wiki_historikbaum(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Historikansicht, Fehler> {
    mit_wiki(&zustand, &id, |w, einst| w.historikbaum(&kennung, einst))
}

#[tauri::command]
pub(crate) async fn wiki_historikbaum_speichern(zustand: State<'_, Zustand>, id: String, kennung: String, baum: Historikbaum) -> Result<(), Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.speichere_historikbaum(&kennung, baum))
}

/// Sorgt für die Unter-Kategorie „Historikbäume“ und liefert Kategorie und
/// Unter-Kategorie, damit die Oberfläche sie öffnen kann.
#[tauri::command]
pub(crate) async fn wiki_historik_ort(zustand: State<'_, Zustand>, id: String) -> Result<Option<(String, String)>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let kategorie = mit_wiki(&zustand, &id, |w, _| Ok(w.historik_kategorie()))?;
    if let Some(k) = kategorie {
        mit_bereich(&zustand, &id, |_, _, bereich| aufbauen::historik_unter(bereich, &k))?;
    }
    mit_wiki(&zustand, &id, |w, _| Ok(w.historik_ort()))
}

#[tauri::command]
pub(crate) async fn wiki_historikbaum_anlegen(zustand: State<'_, Zustand>, id: String, titel: String) -> Result<String, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let kategorie = mit_wiki(&zustand, &id, |w, _| Ok(w.historik_kategorie()))?;
    if let Some(k) = kategorie {
        mit_bereich(&zustand, &id, |_, _, bereich| aufbauen::historik_unter(bereich, &k))?;
    }
    mit_wiki(&zustand, &id, |w, _| Ok(w.lege_historikbaum_an(&titel)?.als_str().to_string()))
}

/// Eine neue Zeile für einen Artikel, mit seiner Zeit. Schreibt nichts.
/// Liest eine Zeitangabe im Kalender eines Historikbaums zu Tagen.
#[tauri::command]
pub(crate) async fn wiki_historik_tage(zustand: State<'_, Zustand>, id: String, kalender: Option<String>, text: String) -> Result<(i64, i64), Fehler> {
    mit_wiki(&zustand, &id, |w, einst| w.historik_tage(kalender.as_deref(), &text, einst))
}

#[tauri::command]
pub(crate) async fn wiki_historikzeile(zustand: State<'_, Zustand>, id: String, artikel: String) -> Result<Historikzeile, Fehler> {
    mit_wiki(&zustand, &id, |w, _| w.historikzeile(&artikel))
}

/// Gibt einem Artikel die Zeit eines verschobenen Balkens. Liefert die alte Zeit.
#[tauri::command]
pub(crate) async fn wiki_artikelzeit_aus_tagen(zustand: State<'_, Zustand>, id: String, kennung: String, von: Option<i64>, bis: Option<i64>) -> Result<Option<Zeitraum>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.setze_artikelzeit_aus_tagen(&kennung, von, bis))
}

/// Schreibt die Zeit eines Artikels zurück (für „Rückgängig“).
#[tauri::command]
pub(crate) async fn wiki_artikelzeit_setzen(zustand: State<'_, Zustand>, id: String, kennung: String, zeit: Option<Zeitraum>) -> Result<(), Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.setze_artikelzeit(&kennung, zeit))
}

/// Liest Base64 (ohne Zeilenumbrüche).
fn base64_lesen(text: &str) -> Option<Vec<u8>> {
    let wert = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let roh = text.trim().trim_end_matches('=').as_bytes();
    let mut aus = Vec::with_capacity(roh.len() * 3 / 4);
    for stueck in roh.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in stueck.iter().enumerate() {
            n |= wert(c)? << (18 - 6 * i);
        }
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        aus.extend_from_slice(&bytes[..stueck.len().saturating_sub(1)]);
    }
    Some(aus)
}

/// Speichert ein Bild des Baumes (PNG, als Base64) an einem Ort nach Wahl.
/// Liefert den Pfad, oder nichts, wenn der Nutzer abbricht.
#[tauri::command]
pub(crate) async fn bild_speichern(app: AppHandle, name: String, daten: String) -> Result<Option<String>, Fehler> {
    let bytes = base64_lesen(&daten).ok_or_else(|| Fehler::KeinBild(PathBuf::from(&name)))?;
    let wahl = app.dialog().file().set_title("Bild speichern").set_file_name(&name).add_filter("PNG-Bild", &["png"]).blocking_save_file();
    let Some(ziel) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    kaiserreich_kern::platte::write(&ziel, bytes).map_err(|quelle| Fehler::Datei { pfad: ziel.clone(), quelle })?;
    Ok(Some(ziel.to_string_lossy().into_owned()))
}

/// Speichert eine Kopie eines Bildes aus den Medien des Arbeitsbereichs an
/// einem Ort nach Wahl. Bilder außerhalb seiner Medien gibt es nicht heraus.
/// Liefert den Pfad, oder nichts, wenn der Nutzer abbricht.
#[tauri::command]
pub(crate) async fn wiki_bild_sichern(app: AppHandle, zustand: State<'_, Zustand>, id: String, pfad: String) -> Result<Option<String>, Fehler> {
    let medien = zustand.datenordner()?.arbeitsbereich(&id)?.medien_ordner();
    let quelle = PathBuf::from(&pfad);
    let echt = quelle.canonicalize().map_err(|q| Fehler::Datei { pfad: quelle.clone(), quelle: q })?;
    let erlaubt = medien.canonicalize().is_ok_and(|m| echt.starts_with(m));
    if !erlaubt || !echt.is_file() {
        return Err(Fehler::KeinBild(quelle));
    }
    let name = echt.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Bild".into());
    let endung = echt.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut dialog = app.dialog().file().set_title("Bild speichern").set_file_name(&name);
    if !endung.is_empty() {
        dialog = dialog.add_filter("Bild", &[endung.as_str()]);
    }
    let Some(ziel) = dialog.blocking_save_file().and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    // Entschlüsselt: Draußen soll ein ganz normales Bild liegen.
    let bytes = kaiserreich_kern::ablage::lies_bytes(&echt)?;
    kaiserreich_kern::platte::write(&ziel, bytes).map_err(|quelle| Fehler::Datei { pfad: ziel.clone(), quelle })?;
    Ok(Some(ziel.to_string_lossy().into_owned()))
}

/// Wessen Lese-Ecke: die der Spielleitung oder die des angemeldeten
/// Spielers (Schritt 10). Jeder hat seine eigene Datei.
/// Wessen Spitznamen die Suche kennt: die der Spielleitung, die eines
/// angemeldeten Spielers oder, in der Spieleransicht, keine.
fn spitznamen_von(zustand: &Zustand) -> Option<String> {
    let spieler = crate::sperre(&zustand.spieler).as_ref().map(|a| a.konto.als_str().to_string());
    spitznamen_nutzer(ist_spielleitung(zustand), spieler.as_deref())
}

fn spitznamen_nutzer(spielleitung: bool, spieler: Option<&str>) -> Option<String> {
    match spieler {
        Some(konto) => Some(lese_nutzer(Some(konto))),
        None if spielleitung => Some(lese_nutzer(None)),
        None => None,
    }
}

fn lesender(zustand: &Zustand) -> String {
    lese_nutzer(crate::sperre(&zustand.spieler).as_ref().map(|a| a.konto.als_str()))
}

/// Wessen Lese-Ecke: die eines angemeldeten Spielers oder die der Spielleitung.
fn lese_nutzer(spieler: Option<&str>) -> String {
    match spieler {
        Some(konto) => format!("spieler-{konto}"),
        None => leseecke::ADMIN.to_string(),
    }
}

/// Die Lese-Ecke zum Anzeigen, mit den Präsentationen und den Ordnern, die
/// die Spielleitung teilt (0.6.5). In der Spieleransicht rechnet der Kern
/// aus, was dieser Spieler bekäme.
fn vollansicht(w: &Wiki, b: &Arbeitsbereich, ecke: LeseEcke, betrachter: &kaiserreich_kern::sicht::Betrachter, ist_spieler: bool) -> Leseansicht {
    let geteilt = if ist_spieler {
        b.angekommene_ordner()
    } else if betrachter.ist_spielleiter() {
        Vec::new()
    } else {
        b.geteilte_ordner(betrachter, &|k| w.verzeichnis.finde_str(k).map(|e| e.kennung.als_str().to_string()))
    };
    w.mit_geteilten(w.leseansicht(ecke), geteilt).mit_praesentationen(b, betrachter)
}

/// Die Lese-Ecke des Arbeitsbereichs.
#[tauri::command]
pub(crate) async fn lese_ecke(zustand: State<'_, Zustand>, id: String) -> Result<Leseansicht, Fehler> {
    let nutzer = lesender(&zustand);
    let ist_spieler = crate::sperre(&zustand.spieler).is_some();
    let betrachter = crate::sperre(&zustand.betrachter).clone();
    mit_bereich(&zustand, &id, |w, _, b| Ok(vollansicht(w, b, b.lese_ecke(&nutzer)?, &betrachter, ist_spieler)))
}

#[tauri::command]
pub(crate) async fn lese_ecke_speichern(fenster: tauri::WebviewWindow, zustand: State<'_, Zustand>, id: String, ecke: LeseEcke, vorher: Option<LeseEcke>) -> Result<Leseansicht, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let nutzer = lesender(&zustand);
    let ist_spieler = crate::sperre(&zustand.spieler).is_some();
    let betrachter = crate::sperre(&zustand.betrachter).clone();
    let (ansicht, neu) = mit_bereich(&zustand, &id, |w, _, b| {
        let alt = b.lese_ecke(&nutzer).unwrap_or_default();
        let gespeichert = match &vorher {
            Some(v) => b.aendere_lese_ecke(&nutzer, v, ecke)?,
            None => b.speichere_lese_ecke(&nutzer, ecke)?,
        };
        let neu = kaiserreich_kern::sammler::neu_in_lese_ecke(&alt, &gespeichert);
        Ok((vollansicht(w, b, gespeichert, &betrachter, ist_spieler), neu))
    })?;
    // Schritt 13: Neue Notizen und gespeicherte Artikel für den Jahresrückblick.
    for _ in 0..neu.0 {
        crate::sammlerbefehle::zaehle(&zustand, kaiserreich_kern::sammler::Ereignis::Notiz);
    }
    for _ in 0..neu.1 {
        crate::sammlerbefehle::zaehle(&zustand, kaiserreich_kern::sammler::Ereignis::Gespeichert);
    }
    // Andere Fenster zeigen sonst weiter den alten Stand.
    crate::melde(tauri::Manager::app_handle(&fenster), "leseecken", fenster.label(), vec![id]);
    Ok(ansicht)
}

/// Ein Arbeitsbereich in der großen Lese-Ecke.
#[derive(serde::Serialize)]
pub(crate) struct Bereichsecke {
    id: String,
    name: String,
    ecke: Leseansicht,
}

/// Die große Lese-Ecke: die Lese-Ecken aller Arbeitsbereiche.
#[tauri::command]
pub(crate) async fn grosse_lese_ecke(zustand: State<'_, Zustand>) -> Result<Vec<Bereichsecke>, Fehler> {
    let alle = zustand.datenordner()?.arbeitsbereiche()?;
    let mut aus = Vec::new();
    for b in alle.into_iter().filter_map(|e| e.ergebnis.ok()) {
        let id = b.angaben.id.als_str().to_string();
        let nutzer = lesender(&zustand);
        let ist_spieler = crate::sperre(&zustand.spieler).is_some();
        let betrachter = crate::sperre(&zustand.betrachter).clone();
        let ecke = mit_bereich(&zustand, &id, |w, _, b| Ok(vollansicht(w, b, b.lese_ecke(&nutzer)?, &betrachter, ist_spieler)))?;
        aus.push(Bereichsecke { id, name: b.angaben.name.clone(), ecke });
    }
    Ok(aus)
}

/// Wertet eine lebende Liste aus.
#[tauri::command]
pub(crate) async fn wiki_lebende_liste(zustand: State<'_, Zustand>, id: String, abfrage: Abfrage) -> Result<Listenergebnis, Fehler> {
    im_weltjahr(&zustand, &id, |w, _| Ok(w.lebende_liste(&abfrage)))
}

/// Der Absatz, der eine Liste in einen Artikel einbettet.
#[tauri::command]
pub(crate) fn wiki_listenblock(abfrage: Abfrage) -> Result<String, Fehler> {
    abfrage.als_block()
}

/// Liest den Absatz einer eingebetteten Liste wieder als Abfrage.
#[tauri::command]
pub(crate) fn wiki_listenabfrage(text: String) -> Result<Abfrage, Fehler> {
    Abfrage::lies(&text)
}

/// Die gespeicherten Listen des Arbeitsbereichs.
#[tauri::command]
pub(crate) async fn wiki_listen(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Gespeicherte>, Fehler> {
    mit_bereich(&zustand, &id, |_, _, b| b.listen())
}

#[tauri::command]
pub(crate) async fn wiki_listen_speichern(zustand: State<'_, Zustand>, id: String, listen: Vec<Gespeicherte>) -> Result<Vec<Gespeicherte>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |_, _, b| b.speichere_listen(&listen))
}

#[tauri::command]
pub(crate) async fn wiki_verlinkung_speichern(zustand: State<'_, Zustand>, id: String, verlinkung: Verlinkung) -> Result<Verlinkungsstand, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, b| {
        b.speichere_verlinkung(&verlinkung)?;
        verlinkungsstand(w, b)
    })
}

/// Der Prüflauf: alle unverlinkten Nennungen im Wiki.
#[tauri::command]
pub(crate) async fn wiki_unverlinkte(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Erwaehnungen>, Fehler> {
    mit_bereich(&zustand, &id, |w, _, b| Ok(w.unverlinkte(&b.verlinkung(w.verzeichnis)?)))
}

/// Setzt bestätigte Verweise.
#[tauri::command]
pub(crate) async fn wiki_verlinken(zustand: State<'_, Zustand>, id: String, setzungen: Vec<Setzung>) -> Result<verlinkung::Gesetzt, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, _| verlinkung::verlinke_mit_wechsel(w.verzeichnis, &setzungen))
}

/// Nimmt gesetzte Verweise absatzweise zurück oder setzt sie wieder (0.6.11).
/// Ein inzwischen geänderter Absatz bleibt, wie er ist.
#[tauri::command]
pub(crate) async fn wiki_verweise_wechseln(zustand: State<'_, Zustand>, id: String, wechsel: Vec<verlinkung::Absatzwechsel>, zurueck: bool) -> Result<verlinkung::Gewechselt, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, _| verlinkung::wechsle_absaetze(w.verzeichnis, &wechsel, zurueck))
}

/// Nimmt gesetzte Verweise zurück (Rückgängig).
#[tauri::command]
pub(crate) async fn wiki_entlinken(zustand: State<'_, Zustand>, id: String, setzungen: Vec<Setzung>) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, _| verlinkung::entlinke(w.verzeichnis, &setzungen))
}

/// Lässt Schlagwort-Dateien (JSON Lines) wählen und zeigt, was sie ändern
/// würden. Ändert nichts. Liefert null, wenn der Nutzer abbricht.
#[tauri::command]
pub(crate) async fn wiki_schlagworte_pruefen(app: tauri::AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<Schlagwortplan>, Fehler> {
    use tauri_plugin_dialog::DialogExt;
    let Some(wahl) = app.dialog().file().set_title("Schlagwort-Dateien wählen").add_filter("Schlagworte (.jsonl)", &["jsonl", "json", "txt"]).blocking_pick_files() else {
        return Ok(None);
    };
    let mut dateien = Vec::new();
    for pfad in wahl.into_iter().filter_map(|w| w.into_path().ok()) {
        let name = pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let inhalt = std::fs::read(&pfad).map_err(|quelle| Fehler::Datei { pfad: pfad.clone(), quelle })?;
        dateien.push((name, String::from_utf8_lossy(&inhalt).trim_start_matches('\u{feff}').to_string()));
    }
    mit_bereich(&zustand, &id, |w, _, _| Ok(Some(w.pruefe_schlagworte(&dateien))))
}

/// Schlagworte festgeschrieben übernehmen, oder mit `zurueck` den alten Stand.
#[tauri::command]
pub(crate) async fn wiki_schlagworte_uebernehmen(zustand: State<'_, Zustand>, id: String, liste: Vec<Uebernahme>, zurueck: bool) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, _| verlinkung::uebernimm_schlagworte(w.verzeichnis, &liste, zurueck))
}

/// Lässt eine Familien-Datei (JSON Lines) wählen und zeigt, was sie ändern
/// würde. Ändert nichts. Liefert null, wenn der Nutzer abbricht.
#[tauri::command]
pub(crate) async fn wiki_familien_pruefen(app: tauri::AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<Familienplan>, Fehler> {
    let Some(pfad) = app
        .dialog()
        .file()
        .set_title("Familien-Datei wählen")
        .add_filter("Familien (.jsonl)", &["jsonl", "json", "txt"])
        .blocking_pick_file()
        .and_then(|w| w.into_path().ok())
    else {
        return Ok(None);
    };
    let inhalt = std::fs::read(&pfad).map_err(|quelle| Fehler::Datei { pfad: pfad.clone(), quelle })?;
    let text = String::from_utf8_lossy(&inhalt).into_owned();
    mit_bereich(&zustand, &id, |w, _, _| Ok(Some(w.pruefe_familien(&text))))
}

/// Schreibt die Familien ein: Linien bei den Charakteren und je Familie ein
/// Stammbaum unter Familien › Stammbäume. Liefert, was geschah, zum Zurücknehmen.
#[tauri::command]
pub(crate) async fn wiki_familien_uebernehmen(zustand: State<'_, Zustand>, id: String, personen: Vec<Familienperson>) -> Result<Familienprotokoll, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, bereich| aufbauen::stammbaeume_zu_familien(bereich, w.verzeichnis))?;
    mit_bereich(&zustand, &id, |w, _, _| familien::uebernimm_familien(w, &personen))
}

/// Nimmt ein Familien-Einlesen zurück. Neue Bäume wirft die Oberfläche selbst in den Papierkorb.
#[tauri::command]
pub(crate) async fn wiki_familien_zuruecknehmen(zustand: State<'_, Zustand>, id: String, protokoll: Familienprotokoll) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, _| familien::nimm_familien_zurueck(w, &protokoll))
}

/// Lässt eine Weltdaten-Datei (Markdown) wählen und zeigt, was sie ändern
/// würde. Ändert nichts. Liefert null, wenn der Nutzer abbricht.
#[tauri::command]
pub(crate) async fn wiki_weltdaten_pruefen(app: tauri::AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<Weltdatenplan>, Fehler> {
    let Some(pfad) = app.dialog().file().set_title("Weltdaten wählen").add_filter("Weltdaten (.md)", &["md", "markdown", "txt"]).blocking_pick_file().and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    let inhalt = std::fs::read(&pfad).map_err(|quelle| Fehler::Datei { pfad: pfad.clone(), quelle })?;
    let text = String::from_utf8_lossy(&inhalt).trim_start_matches('\u{feff}').to_string();
    mit_bereich(&zustand, &id, |w, _, _| Ok(Some(w.pruefe_weltdaten(&text))))
}

/// Schreibt Stände und das Schlagwort „abgeschlossen“ in die Artikel, oder
/// mit `zurueck` den alten Stand. Neue Stände kommen zuvor in den Aufbau.
#[tauri::command]
pub(crate) async fn wiki_weltdaten_uebernehmen(zustand: State<'_, Zustand>, id: String, liste: Vec<Weltuebernahme>, staende: Vec<String>, zurueck: bool) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    if !zurueck && !staende.is_empty() {
        let bereich: Arbeitsbereich = zustand.datenordner()?.arbeitsbereich(&id)?;
        let mut aufbau = bereich.aufbau()?;
        let vorher = aufbau.staende.len();
        for st in staende.iter().map(|x| x.trim()).filter(|x| !x.is_empty()) {
            if !aufbau.staende.iter().any(|a| a == st) {
                aufbau.staende.push(st.to_string());
            }
        }
        if aufbau.staende.len() != vorher {
            bereich.speichere_aufbau(&aufbau)?;
        }
    }
    mit_bereich(&zustand, &id, |w, _, _| weltdaten::uebernimm_weltdaten(w.verzeichnis, &liste, zurueck))
}

/// Schlagworte für alle Artikel, die keine festgeschriebenen haben.
#[tauri::command]
pub(crate) async fn wiki_schlagworte_erzeugen(zustand: State<'_, Zustand>, id: String) -> Result<usize, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_bereich(&zustand, &id, |w, _, _| w.erzeuge_schlagworte())
}

/// Erzeugt die automatischen Schlagworte aller Wikis einmal je Datenordner und
/// Gerät neu (0.4.8). Festgelegte bleiben. `true`, wenn nichts mehr zu tun ist.
/// Nur mit angemeldeter Spielleitung aufrufen.
pub(crate) fn erneuere_schlagworte_einmal(zustand: &Zustand) -> Result<bool, Fehler> {
    let daten = zustand.datenordner()?;
    let merker = daten.wurzel.join(".app").join("schlagworte-0.4.8.txt");
    if merker.is_file() {
        return Ok(true);
    }
    // Weder ein Geräteabgleich noch ein Speichern darf dazwischenkommen. Und
    // erst nach einem ganzen Abgleich: Auf einem veralteten Gerät entstünden
    // sonst Konflikte mit neueren Fassungen des anderen.
    let _abgleich = crate::sperre(&zustand.geraetesperre);
    if !crate::geraetebefehle::ist_auf_stand(zustand) {
        return Ok(false);
    }
    let _schreiben = crate::sperre(&zustand.schreibsperre);
    // Wer beim Warten auf „ansehen als …“ wechselt, bekommt die gefilterte
    // Sicht, in der sich nichts schreiben lässt: Dann zählt der Lauf nicht.
    let spielleitung = || crate::dienstbefehle::als_spielleitung(zustand).is_ok();
    if !spielleitung() {
        return Ok(false);
    }
    for eintrag in daten.arbeitsbereiche()? {
        let Ok(bereich) = eintrag.ergebnis else { continue };
        if bereich.artikel_ordner().is_dir() {
            mit_bereich(zustand, bereich.angaben.id.als_str(), |w, _, _| w.erzeuge_schlagworte())?;
        }
    }
    if !spielleitung() {
        return Ok(false);
    }
    kaiserreich_kern::ablage::schreibe_atomar(&merker, b"Die automatischen Schlagworte sind neu erzeugt.\n")?;
    Ok(true)
}

// ---------- Schreiben ----------

/// Ein Artikel als Entwurf für den Editor.
#[tauri::command]
pub(crate) async fn wiki_entwurf(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Entwurf, Fehler> {
    mit_wiki(&zustand, &id, |w, _| w.entwurf(&kennung))
}

/// Wo das Bild eines Entwurfs liegt, damit der Editor es zeigen kann (0.5.1).
/// Der Entwurf selbst nennt es so, wie es in der Datei steht.
#[tauri::command]
pub(crate) async fn wiki_bildpfad(zustand: State<'_, Zustand>, id: String, bild: String) -> Result<Option<String>, Fehler> {
    mit_wiki(&zustand, &id, |w, _| Ok(w.bildpfad(&Some(bild.clone()))))
}

/// Welche Fassung eines Artikels gerade auf der Platte liegt.
#[tauri::command]
pub(crate) async fn wiki_basis(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Option<String>, Fehler> {
    mit_wiki(&zustand, &id, |w, _| schreiben::aktuelle_basis(w.verzeichnis, &kennung))
}

/// Markdown-Absätze als HTML, für die Vorschau im Editor.
#[tauri::command]
pub(crate) async fn wiki_vorschau(zustand: State<'_, Zustand>, id: String, texte: Vec<String>) -> Result<Vec<String>, Fehler> {
    mit_wiki(&zustand, &id, |w, _| Ok(w.vorschau(&texte)))
}

/// Die Felder einer Kategorie für das Kopf-Formular, mit vorhandenen Werten.
#[tauri::command]
pub(crate) async fn wiki_formular(zustand: State<'_, Zustand>, id: String, typ: String) -> Result<Formular, Fehler> {
    mit_wiki(&zustand, &id, |w, _| Ok(w.formular(&typ)))
}

/// Rechnet einen Entwurf durch, ohne ihn zu schreiben (0.6.10).
#[tauri::command]
pub(crate) async fn wiki_entwurf_proben(zustand: State<'_, Zustand>, id: String, entwurf: Entwurf) -> Result<Entwurf, Fehler> {
    mit_wiki(&zustand, &id, |w, _| w.probiere(&entwurf))
}

/// Speichert einen Entwurf. Hat sich die Datei inzwischen geändert, nur mit `erzwingen`.
#[tauri::command]
pub(crate) async fn wiki_speichern(zustand: State<'_, Zustand>, id: String, entwurf: Entwurf, erzwingen: bool, leise: Option<bool>) -> Result<Gespeichert, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let (gespeichert, vorher, nachher) = mit_wiki(&zustand, &id, |w, _| {
        let k = Kennung::parse(&entwurf.kennung)?;
        let lies = |v: Option<std::path::PathBuf>| v.and_then(|p| kaiserreich_kern::ablage::lies_text(&p).ok());
        let vorher = lies(w.verzeichnis.datei(&k));
        let g = w.speichere(&entwurf, erzwingen)?;
        // Zieht der Artikel um, kennt das Verzeichnis seinen neuen Platz noch nicht.
        let nachher = lies(w.verzeichnis.datei(&k)).unwrap_or_default();
        Ok((g, vorher, nachher))
    })?;
    // Was davor im Artikel stand, wird still aufgehoben (0.6.13). Klappt das
    // nicht, ist der Artikel trotzdem gespeichert.
    if let (Ok(daten), Some(vorher)) = (zustand.datenordner(), vorher) {
        let _ = daten.hebe_fassung_auf(&id, &gespeichert.kennung, &vorher, &nachher, "", crate::geraet::jetzt());
    }
    // „Kleine Änderung, kein Hinweis“ (Schritt 12d): Die Spieler bekommen sie
    // trotzdem, nur ohne Hinweis. Ein normales Speichern hebt das auf.
    if let Ok(daten) = zustand.datenordner() {
        let _ = daten.merke_leise(&gespeichert.kennung, leise.unwrap_or(false), crate::geraet::jetzt());
    }
    Ok(gespeichert)
}

/// „Kleine Änderung, kein Hinweis“ an- oder abgehakt, ohne neu zu speichern
/// (Schritt 12d+): gilt sofort für das, was schon gespeichert ist.
#[tauri::command]
pub(crate) async fn wiki_leise_merken(zustand: State<'_, Zustand>, kennung: String, leise: bool) -> Result<(), Fehler> {
    zustand.datenordner()?.merke_leise(&kennung, leise, crate::geraet::jetzt())
}

/// Legt einen neuen Artikel an und liefert seine Kennung.
#[tauri::command]
pub(crate) async fn wiki_anlegen(
    zustand: State<'_, Zustand>,
    id: String,
    titel: String,
    typ: String,
    unter: Option<String>,
    uebergeordnet: Option<String>,
) -> Result<String, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| {
        schreiben::lege_an(w.verzeichnis, w.aufbau, &titel, &typ, unter.as_deref(), uebergeordnet.as_deref()).map(|k| k.als_str().to_string())
    })
}

/// Legt einen Artikel in den Papierkorb des Arbeitsbereichs. Liefert den
/// Eintrag im Papierkorb, mit dem er sich zurückholen lässt.
#[tauri::command]
pub(crate) async fn wiki_loeschen(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<String, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.wirf_artikel_weg(&kennung))
}

/// Legt mehrere Artikel in den Papierkorb (Mehrfachauswahl). Liefert die
/// Einträge im Papierkorb, in derselben Reihenfolge. Klappt einer nicht,
/// bleiben die schon gelöschten im Papierkorb und die Meldung nennt ihn.
#[tauri::command]
pub(crate) async fn wiki_loeschen_viele(zustand: State<'_, Zustand>, id: String, kennungen: Vec<String>) -> Result<Vec<String>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.wirf_viele_weg(&kennungen))
}

/// „Artikel leeren“: nimmt den Haupttext, Beiträge und alle Angaben bleiben.
/// Liefert den Eintrag im Papierkorb mit dem früheren Text, `null`, wenn es
/// keinen Haupttext gab.
#[tauri::command]
pub(crate) async fn wiki_leeren(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Option<String>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.leere_text(&kennung))
}

/// Legt den Haupttext, wie er im Wiki steht, in den Papierkorb, ohne den
/// Artikel zu ändern (0.6.11). `null`, wenn es keinen Haupttext gibt.
#[tauri::command]
pub(crate) async fn wiki_text_sichern(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Option<String>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.sichere_text(&kennung))
}

/// Ein zufälliger Tag im Jahr nach den Monaten des Kalenders, so geschrieben,
/// wie man ihn eintippt. `nicht_vor` ist etwa die Geburt beim Tod.
#[tauri::command]
pub(crate) async fn wiki_zufallsdatum(
    zustand: State<'_, Zustand>,
    id: String,
    kalender: String,
    jahr: String,
    nicht_vor: Option<String>,
    nicht_nach: Option<String>,
) -> Result<String, Fehler> {
    mit_wiki(&zustand, &id, |w, _| {
        // Jahr und Untergrenze dürfen auch mit Monatsnamen kommen („3. Demes 788“).
        let kal = Kennung::parse(&kalender).ok();
        let jahr = w.lies_datum(&Some(jahr), kal.as_ref())?.ok_or_else(|| Fehler::UngueltigesDatum("Es fehlt ein Jahr.".into()))?;
        let nicht_vor = w.lies_datum(&nicht_vor, kal.as_ref())?;
        let nicht_nach = w.lies_datum(&nicht_nach, kal.as_ref())?;
        w.zufallsdatum(&kalender, jahr, nicht_vor, nicht_nach).map(|d| schreiben::datum_als_eingabe(&d))
    })
}

/// Legt ein eingefügtes oder hineingezogenes Bild im Medienordner ab. Der
/// Inhalt kommt roh, Bereich und Dateiname in den Kopfzeilen `bereich` und
/// `name` (URL-kodiert). Liefert den Pfad für den Text.
#[tauri::command]
pub(crate) async fn wiki_bild_ablegen(zustand: State<'_, Zustand>, request: Request<'_>) -> Result<String, Fehler> {
    let kopf = |n: &str| {
        let roh = request.headers().get(n).and_then(|v| v.to_str().ok()).unwrap_or_default();
        entkodiere(roh)
    };
    let (id, name) = (kopf("bereich"), kopf("name"));
    let InvokeBody::Raw(daten) = request.body() else {
        return Err(Fehler::KeinBild(PathBuf::from(name)));
    };
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let bereich = zustand.datenordner()?.arbeitsbereich(&id)?;
    schreiben::lege_bild_ab(&bereich.medien_ordner(), &name, daten)
}

/// Lässt ein Bild wählen und legt es im Medienordner ab.
#[tauri::command]
pub(crate) async fn wiki_bild_waehlen(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<String>, Fehler> {
    let bereich = zustand.datenordner()?.arbeitsbereich(&id)?;
    let wahl = app.dialog().file().set_title("Bild einfügen").add_filter("Bilder", schreiben::BILDENDUNGEN).blocking_pick_file();
    let Some(quelle) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    let daten = kaiserreich_kern::ablage::lies_bytes(&quelle)?;
    let name = quelle.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    schreiben::lege_bild_ab(&bereich.medien_ordner(), &name, &daten).map(Some)
}

/// Macht `encodeURIComponent` rückgängig.
pub(crate) fn entkodiere(text: &str) -> String {
    let b = text.as_bytes();
    let mut aus = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match (b[i], b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(z)) => {
                aus.push(z);
                i += 3;
            }
            (z, _) => {
                aus.push(z);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&aus).into_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn kopfzeilen_werden_entkodiert() {
        assert_eq!(super::entkodiere("Karte%3A%20N%C3%B6rdlich.png"), "Karte: Nördlich.png");
        assert_eq!(super::entkodiere("100%"), "100%");
    }

    #[test]
    fn abgeschalteter_zeitfilter_wendet_keine_wahl_an() {
        use super::{Weltwahl, anzuwendende_wahl};
        let gesetzt = Weltwahl { text: Some("1205".into()), blass: true, ausblenden: true };
        assert_eq!(anzuwendende_wahl(true, false, &gesetzt).text, None);
        assert_eq!(anzuwendende_wahl(false, true, &gesetzt).text, None);
        assert_eq!(anzuwendende_wahl(true, true, &gesetzt).text.as_deref(), Some("1205"));
    }

    #[test]
    fn spieler_blicken_nicht_ueber_die_gegenwart_hinaus() {
        use super::ueber_die_gegenwart;
        // Spieler: bis einschließlich des heutigen Tages, nicht danach.
        assert!(!ueber_die_gegenwart(false, 100, Some(100)));
        assert!(!ueber_die_gegenwart(false, 20, Some(100)));
        assert!(ueber_die_gegenwart(false, 101, Some(100)));
        // Die Spielleitung darf jedes Jahr wählen; ohne Gegenwart keine Grenze.
        assert!(!ueber_die_gegenwart(true, 101, Some(100)));
        assert!(!ueber_die_gegenwart(false, 101, None));
    }

    #[test]
    fn spitznamen_gelten_nur_fuer_ihren_besitzer() {
        // Schritt 11: Ein Spieler findet seine eigenen Spitznamen, die
        // Spielleitung ihre, die Spieleransicht keine.
        use super::spitznamen_nutzer;
        assert_eq!(spitznamen_nutzer(false, Some("konto00001")).as_deref(), Some("spieler-konto00001"));
        assert_eq!(spitznamen_nutzer(true, None).as_deref(), Some(kaiserreich_kern::leseecke::ADMIN));
        assert_eq!(spitznamen_nutzer(false, None), None, "Spieleransicht: keine Spitznamen");
    }

    #[test]
    fn base64_wird_gelesen() {
        assert_eq!(super::base64_lesen("S2Fpc2VycmVpY2g=").unwrap(), b"Kaiserreich");
        assert_eq!(super::base64_lesen("TWFu").unwrap(), b"Man");
        assert_eq!(super::base64_lesen("TWE=").unwrap(), b"Ma");
        assert!(super::base64_lesen("T!E=").is_none());
    }
}

/// Name und Regeln eines Kalenders zum Bearbeiten.
#[tauri::command]
pub(crate) async fn wiki_kalender(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<wiki::kalender::Kalenderbearbeitung, Fehler> {
    mit_wiki(&zustand, &id, |w, _| w.kalenderbearbeitung(&kennung))
}

/// Jahre eines Kalenders für die Jahres- und Monatsansicht. Ohne
/// `spielleitung` fehlen geheime Monde, Feste und Artikel.
#[tauri::command]
pub(crate) async fn wiki_kalenderblatt(
    zustand: State<'_, Zustand>,
    id: String,
    kennung: String,
    ab: Option<i64>,
    jahre: i64,
    termine: bool,
    spielleitung: bool,
) -> Result<wiki::kalender::Kalenderblatt, Fehler> {
    mit_wiki(&zustand, &id, |w, e| w.kalenderblatt(&kennung, ab, jahre, termine, spielleitung, e))
}

/// Liest ein eingetipptes Datum eines Kalenders für „Zum Datum springen“.
#[tauri::command]
pub(crate) async fn wiki_kalenderdatum(zustand: State<'_, Zustand>, id: String, kennung: String, text: String) -> Result<(i64, u16, u16), Fehler> {
    mit_wiki(&zustand, &id, |w, _| w.kalenderdatum(&kennung, &text))
}

/// Wann die Feste dieser noch nicht gespeicherten Regeln wieder sind (0.5.8).
#[tauri::command]
pub(crate) async fn wiki_festtermine(zustand: State<'_, Zustand>, id: String, kennung: String, regeln: Kalenderregeln) -> Result<Vec<wiki::kalender::Festtermin>, Fehler> {
    mit_wiki(&zustand, &id, |w, e| w.festtermine(&kennung, &regeln, e))
}

/// Speichert einen Kalender. Passen danach Daten in Artikeln nicht mehr,
/// kommt erst die Liste zurück; mit `erzwingen` wird trotzdem gespeichert.
#[tauri::command]
pub(crate) async fn wiki_kalender_speichern(
    zustand: State<'_, Zustand>,
    id: String,
    kennung: String,
    name: String,
    regeln: Kalenderregeln,
    erzwingen: bool,
) -> Result<wiki::kalender::Kalenderspeicherung, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, _| w.speichere_kalender(&kennung, &name, &regeln, erzwingen))
}

/// Legt einen neuen Kalender an und liefert seine Kennung.
#[tauri::command]
pub(crate) async fn wiki_kalender_neu(zustand: State<'_, Zustand>, id: String, name: String) -> Result<String, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    mit_wiki(&zustand, &id, |w, einst| Ok(w.neuer_kalender(&name, einst)?.als_str().to_string()))
}

/// Lässt eine Kalender-Datei (YAML) wählen und liefert den Abschnitt zu
/// diesem Kalender. Ändert nichts. Null, wenn der Nutzer abbricht.
#[tauri::command]
pub(crate) async fn wiki_kalender_aus_datei(app: tauri::AppHandle, kennung: String, titel: String) -> Result<Option<Kalendervorlage>, Fehler> {
    let Some(pfad) = app
        .dialog()
        .file()
        .set_title("Kalender-Datei wählen")
        .add_filter("Kalender (.yaml)", &["yaml", "yml", "txt"])
        .blocking_pick_file()
        .and_then(|w| w.into_path().ok())
    else {
        return Ok(None);
    };
    let inhalt = std::fs::read(&pfad).map_err(|quelle| Fehler::Datei { pfad: pfad.clone(), quelle })?;
    match kalender::aus_datei(&String::from_utf8_lossy(&inhalt), &kennung, &titel).map_err(Fehler::Kalender)? {
        Some(v) => Ok(Some(v)),
        None => Err(Fehler::Kalender(format!("In der Datei steht kein Abschnitt zu „{titel}“."))),
    }
}

// ---------- Einlesen nach dem Start ----------

/// Wie weit das Einlesen der Wikis ist. `gesamt` 0 heißt: fertig.
#[derive(Clone, serde::Serialize, Default)]
struct Ladestand {
    fertig: usize,
    gesamt: usize,
}

/// Liest nach dem Start die Verzeichnisse aller Arbeitsbereiche ein und
/// meldet dabei, wie weit es ist (Nachricht „wikiladen“). Danach darf die
/// Sicherung beim Start beginnen. Ein zweiter Aufruf liest nur Geändertes.
#[tauri::command]
pub(crate) async fn wiki_vorwaermen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<usize, Fehler> {
    let beginn = std::time::Instant::now();
    let ergebnis = (|| -> Result<usize, Fehler> {
        let daten = zustand.datenordner()?;
        let mut zuletzt = std::time::Instant::now() - std::time::Duration::from_secs(1);
        let mut gelesen = 0;
        for bereich in daten.bereiche()? {
            let ordner = bereich.artikel_ordner();
            let eintrag = {
                let mut alle = zustand.wiki.0.lock().unwrap_or_else(|e| e.into_inner());
                alle.entry(ordner.clone()).or_insert_with(|| Arc::new(Mutex::new(Verzeichnis::neu(&ordner)))).clone()
            };
            let mut verzeichnis = eintrag.lock().unwrap_or_else(|e| e.into_inner());
            verzeichnis.aktualisiere_mit(&mut |fertig, gesamt| {
                if fertig == 0 || fertig == gesamt || zuletzt.elapsed() >= std::time::Duration::from_millis(150) {
                    zuletzt = std::time::Instant::now();
                    melde(&app, "wikiladen", "app", Ladestand { fertig, gesamt });
                }
            })?;
            gelesen += verzeichnis.anzahl();
        }
        Ok(gelesen)
    })();
    melde(&app, "wikiladen", "app", Ladestand::default());
    if let Ok(anzahl) = &ergebnis {
        let mut zeiten = crate::sperre(&zustand.startzeiten);
        if zeiten.wiki_ms.is_none() {
            zeiten.wiki_ms = Some(beginn.elapsed().as_millis() as u64);
            zeiten.wiki_artikel = Some(*anzahl);
        }
    }
    zustand.wiki_bereit.store(true, std::sync::atomic::Ordering::Relaxed);
    ergebnis
}

// ---------- Bildverwendungen ----------

/// Wo welches Bild benutzt wird. Das Ergebnis bleibt eine Minute gültig,
/// solange die App nichts schreibt.
fn bildverwendungen_von(zustand: &Zustand, id: &str) -> Result<Arc<kaiserreich_kern::wiki::bilder::Bildverwendungen>, Fehler> {
    let zaehler = kaiserreich_kern::ablage::aenderungen();
    if let Some((wann, z, b)) = crate::sperre(&zustand.bildverwendungen).get(id)
        && *z == zaehler
        && wann.elapsed() < std::time::Duration::from_secs(60)
    {
        return Ok(b.clone());
    }
    let neu = Arc::new(mit_bereich(zustand, id, |w, _, b| w.bildverwendungen(&b.ordner))?);
    crate::sperre(&zustand.bildverwendungen).insert(id.to_string(), (std::time::Instant::now(), zaehler, neu.clone()));
    Ok(neu)
}

#[tauri::command]
pub(crate) async fn wiki_bildverwendungen(zustand: State<'_, Zustand>, id: String) -> Result<kaiserreich_kern::wiki::bilder::Bildverwendungen, Fehler> {
    Ok((*bildverwendungen_von(&zustand, &id)?).clone())
}

/// Bilder, die es doppelt gibt und die nirgends benutzt werden (0.4.3). Liest nur.
#[tauri::command]
pub(crate) async fn wiki_bilddoppel(zustand: State<'_, Zustand>, id: String) -> Result<Vec<kaiserreich_kern::wiki::bilddoppel::Bilddoppel>, Fehler> {
    let daten = zustand.datenordner()?;
    mit_bereich(&zustand, &id, |w, _, b| w.bilddoppel(b, Some(&daten.wurzel)))
}

/// Legt die gezeigten Bilddoppel in den Papierkorb, zusammen als ein
/// Eintrag. Liefert ihn und die Zahl der Bilder.
#[tauri::command]
pub(crate) async fn wiki_bilddoppel_wegraeumen(zustand: State<'_, Zustand>, id: String, bilder: Vec<String>) -> Result<Option<(String, usize)>, Fehler> {
    let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
    let daten = zustand.datenordner()?;
    mit_bereich(&zustand, &id, |w, _, b| w.raeume_bilddoppel(b, Some(&daten.wurzel), &bilder))
}

/// Wo dieses eine Bild benutzt wird.
#[tauri::command]
pub(crate) async fn wiki_bildstellen(zustand: State<'_, Zustand>, id: String, bild: String) -> Result<Vec<kaiserreich_kern::wiki::bilder::Stelle>, Fehler> {
    Ok(bildverwendungen_von(&zustand, &id)?.von(&bild))
}

// ---------- Rettungsentwürfe des Editors ----------

/// Hält den ungespeicherten Stand des Editors fest, verschlüsselt, wenn die Welt es ist.
#[tauri::command]
pub(crate) async fn entwurf_merken(zustand: State<'_, Zustand>, id: String, kennung: String, inhalt: String) -> Result<(), Fehler> {
    zustand.datenordner()?.merke_entwurf(&id, &kennung, &inhalt)
}

#[tauri::command]
pub(crate) async fn entwurf_holen(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Option<String>, Fehler> {
    zustand.datenordner()?.entwurf_von(&id, &kennung)
}

/// Ein angefangener Artikel für die Liste „Angefangen“.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub(crate) struct Angefangen {
    kennung: String,
    titel: String,
    /// Sekunden seit 1970.
    am: u64,
}

/// Artikel mit einem Entwurf, der noch nicht mit „Fertig“ im Wiki steht
/// (0.6.10). Entwürfe gelöschter Artikel bleiben liegen, erscheinen aber nicht.
#[tauri::command]
pub(crate) async fn entwuerfe_liste(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Angefangen>, Fehler> {
    let liste = zustand.datenordner()?.entwuerfe_in(&id)?;
    mit_wiki(&zustand, &id, |w, _| {
        Ok(liste.iter().filter_map(|(kennung, am)| w.verzeichnis.finde_str(kennung).map(|z| Angefangen { kennung: kennung.clone(), titel: z.titel.clone(), am: *am })).collect())
    })
}

/// Legt eine beschädigte Rettungsdatei beiseite und liefert ihren neuen Ort.
#[tauri::command]
pub(crate) async fn entwurf_beiseitelegen(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Option<String>, Fehler> {
    let ziel = zustand.datenordner()?.lege_entwurf_beiseite(&id, &kennung)?;
    Ok(ziel.map(|z| z.to_string_lossy().into_owned()))
}

#[tauri::command]
pub(crate) async fn entwurf_vergessen(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<(), Fehler> {
    zustand.datenordner()?.vergiss_entwurf(&id, &kennung)
}

/// „Was sieht …“ (Schritt 9): Was einem Spieler oder einer Gruppe in diesem
/// Wiki eigens freigegeben ist. Nur für die Spielleitung.
#[tauri::command]
pub(crate) fn wiki_freigaben_fuer(
    zustand: State<'_, Zustand>,
    id: String,
    ziel: kaiserreich_kern::konten::Ansichtsziel,
) -> Result<Vec<kaiserreich_kern::wiki::verzeichnis::Freigabeeintrag>, Fehler> {
    let (betrachter, _) = zustand.datenordner()?.betrachter_als(&ziel)?;
    mit_wiki(&zustand, &id, |w, _| Ok(w.verzeichnis.freigaben_fuer(&betrachter)))
}
