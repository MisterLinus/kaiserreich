//! Das Gespräch mit der eigenen Figur (0.6.22), siehe
//! [`kaiserreich_kern::ki::gespraech`]. Nur für die Spielleitung, nur in einer
//! Kampagne. Jede Antwort geht durch dasselbe Kostenbuch wie die Aufträge.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::ki::ablauf::{Rahmen, fuehre_aus};
use kaiserreich_kern::ki::akte::Blick;
use kaiserreich_kern::ki::gespraech::{self, Austausch, Blatt};
use kaiserreich_kern::ki::ordner::Kiordner;
use kaiserreich_kern::ki::preise::in_dollar;
use kaiserreich_kern::ki::profile::Figurbild;
use kaiserreich_kern::ki::{Anbieter, Kifehler, Material, material};
use kaiserreich_kern::kampagne::{self, Kampagnenordner};
use kaiserreich_kern::kampagnentexte;
use kaiserreich_kern::regelwerk::Regelordner;
use kaiserreich_kern::wiki::suche::Suchanfrage;
use kaiserreich_kern::{Fehler, ablage};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::Zustand;
use crate::dienstbefehle::als_spielleitung;
use crate::kiauftraege::{abgewiesen, mit_welt};
use crate::kibefehle::{im_hintergrund, sendesperre, zum_senden};
use crate::kibilder::figurbild;
use crate::kiplatz::Kiplatz;
use crate::kiverwaltung::schreibend;
use crate::testversion::mit_protokoll;

/// So viele Artikel nimmt sie höchstens aus dem Wiki.
const ARTIKEL: usize = 6;

#[derive(Debug, Serialize)]
pub(crate) struct Figurstand {
    name: String,
    profil: String,
    modell: String,
    farbe: Option<String>,
    sprueche: BTreeMap<String, Vec<String>>,
    /// Je Lage der ganze Pfad des Bildes, das es wirklich gibt.
    bilder: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Gespraechsstand {
    /// Fehlt, solange keine eingelesen ist.
    figur: Option<Figurstand>,
    blatt: Blatt,
    /// Was das Gespräch in diesem Monat gekostet hat, in allen Kampagnen.
    im_monat: u64,
    /// Mehr kostet eine Frage nie.
    je_frage: u64,
    /// So viel ist in diesem Monat für die ganze KI noch frei.
    frei: u64,
    /// Warum gerade nichts hinausgeht.
    gesperrt: Option<&'static str>,
}

fn stand(zustand: &Zustand, ort: &Kiplatz, kampagne: &str) -> Result<Gespraechsstand, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let (ordner, k) = (Kiordner::neu(&daten)?, Kennung::parse(kampagne)?);
    let bilder = gespraech::bilderordner(&ordner);
    let figur = gespraech::figur(&ordner)?.map(|f| Figurstand {
        bilder: f.bilder.iter().map(|(l, b)| (l.clone(), bilder.join(b))).filter(|(_, p)| p.is_file()).map(|(l, p)| (l, p.to_string_lossy().into_owned())).collect(),
        name: f.name,
        profil: f.profil,
        modell: f.modell,
        farbe: f.farbe,
        sprueche: f.sprueche,
    });
    let buch = ort.kostenbuch();
    let kosten = buch.uebersicht_jetzt().map_err(Kifehler::from)?;
    let im_monat = buch.im_monat(gespraech::ZWECK).map_err(Kifehler::from)?;
    Ok(Gespraechsstand { figur, blatt: gespraech::blatt(&ordner, &k)?, im_monat, je_frage: kosten.limits.auftrag, frei: kosten.frei, gesperrt: sendesperre(ort) })
}

/// Ändert etwas und zeigt den neuen Stand.
fn aendere<T>(zustand: &Zustand, ort: &Kiplatz, kampagne: &str, tu: impl FnOnce(&Kiordner, &Kennung) -> Result<T, Fehler>) -> Result<Gespraechsstand, Fehler> {
    let k = Kennung::parse(kampagne)?;
    schreibend(zustand, |ordner| tu(ordner, &k))?;
    stand(zustand, ort, kampagne)
}

/// Liest die Figur ein. Ein beigelegtes Blatt gilt nur, wo noch keines steht.
fn lies_ein(zustand: &Zustand, ort: &Kiplatz, kampagne: &str, pfad: &Path) -> Result<Gespraechsstand, Fehler> {
    als_spielleitung(zustand)?;
    if std::fs::metadata(pfad).map_or(0, |m| m.len()) > gespraech::DATEI_HOECHSTENS {
        return abgewiesen("Diese Datei ist zu groß (mehr als 60 MB).");
    }
    let da = gespraech::lies_datei(&ablage::lies_bytes(pfad)?)?;
    let mut bilder = BTreeMap::new();
    for (name, roh) in &da.bilder {
        let Some(fertig) = figurbild(roh, &Figurbild::Portraet) else { return abgewiesen(format!("Das Bild „{name}“ in der Datei lässt sich nicht öffnen.")) };
        bilder.insert(name.clone(), fertig);
    }
    aendere(zustand, ort, kampagne, |ordner, k| {
        let hier = gespraech::blatt(ordner, k)?;
        gespraech::setze(ordner, da.figur, &bilder)?;
        match da.blatt.filter(|_| hier.text.is_empty()) {
            Some(text) => gespraech::setze_blatt(ordner, k, &text).map(drop),
            None => Ok(()),
        }
    })
}

/// Die Unterlagen genau dieser Kampagne, wie sie auch „Für KI“ schreibt.
fn unterlagen(zustand: &Zustand, k: &Kennung) -> Result<Vec<Material>, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let kampagne = gespraech::ohne_umrisse(&Kampagnenordner::neu(&daten)?.lies(k)?);
    Ok(gespraech::unterlagen(&kampagnentexte::texte(&[kampagne], &kampagne::boegen(&daten)?, &Regelordner::neu(&daten)?.lies()?)))
}

/// Die Artikel, die am besten zu den Wörtern der Frage passen.
fn aus_dem_wiki(zustand: &Zustand, welt: &str, frage: &str) -> Result<Vec<Material>, Fehler> {
    als_spielleitung(zustand)?;
    mit_welt(zustand, welt, |welt, _| {
        let mut punkte: HashMap<String, usize> = HashMap::new();
        for wort in gespraech::suchwoerter(frage) {
            for (i, t) in welt.voll.suche(&Suchanfrage { text: wort, anzahl: 8, ..Default::default() }).treffer.into_iter().enumerate() {
                *punkte.entry(t.artikel.kennung).or_default() += if t.im_titel { 20 } else { 8 } - i;
            }
        }
        let mut beste: Vec<(String, usize)> = punkte.into_iter().collect();
        beste.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut aus = vec![];
        for (id, _) in beste.into_iter().take(ARTIKEL) {
            if let Some(g) = material::sammle(welt, &Kennung::parse(&id)?, Blick::Alles, None)? {
                aus.push(material::material(&g, Blick::Alles, false));
            }
        }
        Ok(aus)
    })
}

/// Stellt eine Frage. `welt` steht nur da, wenn sie auch ins Wiki sehen soll.
fn frage(zustand: &Zustand, ort: &Kiplatz, anbieter: &dyn Anbieter, kampagne: &str, text: &str, welt: Option<&str>) -> Result<(Gespraechsstand, String), Fehler> {
    let k = Kennung::parse(kampagne)?;
    let ordner = Kiordner::neu(&als_spielleitung(zustand)?)?;
    let Some(figur) = gespraech::figur(&ordner)? else { return abgewiesen("Es ist noch keine Figur eingelesen.") };
    let Some(platz) = zustand.ki.beginne_gespraech() else { return abgewiesen("Die letzte Frage ist noch nicht beantwortet.") };
    let wiki = welt.map(|w| aus_dem_wiki(zustand, w, text)).transpose()?;
    let auftrag = gespraech::plane(&figur, &gespraech::blatt(&ordner, &k)?, unterlagen(zustand, &k)?, wiki, text)?;
    let buch = ort.kostenbuch();
    let limit = buch.uebersicht_jetzt().map_err(Kifehler::from)?.limits.auftrag;
    let rahmen = Rahmen { zweck: gespraech::ZWECK, zugesagt: Some(limit), deckel: None, geduldig: false, abbruch: platz.abbruch(), warte: &std::thread::sleep };
    let e = fuehre_aus(anbieter, &buch, &auftrag, &rahmen).map_err(|f| match f {
        // Der Rat aus den Aufträgen, in die Vorschau zu sehen, hilft hier nicht.
        Kifehler::TeurerAlsZugesagt { hoechstens, zugesagt } => Kifehler::Abgewiesen(format!("Diese Frage könnte bis zu {} kosten, erlaubt sind {} je Auftrag. Sie ging nicht hinaus. Das Limit änderst du in den Einstellungen unter „KI“.", in_dollar(hoechstens), in_dollar(zugesagt))),
        f => f,
    })?;
    let (antwort, lage, belegt) = gespraech::werte_aus(&figur, &e.antwort)?;
    let neu = Austausch { wiki: welt.is_some(), kosten: e.kosten, ..Austausch::jetzt(text, antwort, lage, belegt) };
    let stand = aendere(zustand, ort, kampagne, |ordner, k| gespraech::merke(ordner, k, neu))?;
    Ok((stand, in_dollar(e.kosten)))
}

#[tauri::command]
pub(crate) async fn ki_gespraech(app: AppHandle, kampagne: String) -> Result<Gespraechsstand, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| stand(&hier.state::<Zustand>(), ort, &kampagne)).await
}

/// Fragt nach der Datei. `None`, wenn die Spielleitung abbricht.
#[tauri::command]
pub(crate) async fn ki_gespraech_einlesen(app: AppHandle, kampagne: String) -> Result<Option<Gespraechsstand>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| {
        let zustand = hier.state::<Zustand>();
        als_spielleitung(&zustand)?;
        let wahl = hier.dialog().file().set_title("Gesprächsfigur einlesen").add_filter("Figur", &["zip"]).blocking_pick_file();
        wahl.and_then(|w| w.into_path().ok()).map(|pfad| lies_ein(&zustand, ort, &kampagne, &pfad)).transpose()
    })
    .await
}

#[tauri::command]
pub(crate) async fn ki_gespraech_figur(app: AppHandle, kampagne: String, name: String, profil: String, modell: String) -> Result<Gespraechsstand, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| aendere(&hier.state::<Zustand>(), ort, &kampagne, |o, _| gespraech::aendere(o, &name, &profil, &modell))).await
}

#[tauri::command]
pub(crate) async fn ki_gespraech_blatt(app: AppHandle, kampagne: String, text: String) -> Result<Gespraechsstand, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| aendere(&hier.state::<Zustand>(), ort, &kampagne, |o, k| gespraech::setze_blatt(o, k, &text))).await
}

#[tauri::command]
pub(crate) async fn ki_gespraech_fragen(app: AppHandle, kampagne: String, text: String, welt: Option<String>) -> Result<Gespraechsstand, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| {
        mit_protokoll(ort.test(), "gespraech", || {
            let claude = zum_senden(ort)?;
            frage(&hier.state::<Zustand>(), ort, &claude, &kampagne, &text, welt.as_deref())
        })
    })
    .await
}

#[tauri::command]
pub(crate) async fn ki_gespraech_urteil(app: AppHandle, kampagne: String, id: String, urteil: String) -> Result<Gespraechsstand, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| aendere(&hier.state::<Zustand>(), ort, &kampagne, |o, k| gespraech::beurteile(o, k, &id, &urteil))).await
}

#[tauri::command]
pub(crate) async fn ki_gespraech_vergessen(app: AppHandle, kampagne: String) -> Result<Gespraechsstand, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |ort| aendere(&hier.state::<Zustand>(), ort, &kampagne, gespraech::vergiss)).await
}

#[cfg(test)]
#[path = "kigespraech_tests.rs"]
mod tests;
