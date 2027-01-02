//! Kampagnenordner, Blogs, Lieferungen und „Kampagnen-Texte“ (0.6.9).
//!
//! Für Spieler stehen in `rollen::FUER_SPIELER` nur: eine Datei lesen, öffnen
//! und sichern, die ihre Sicht nennt, und der eigene Blog. Jeder dieser
//! Befehle prüft selbst, wem der Bogen gehört.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::sync::{Arc, Mutex};

use kaiserreich_kern::blog;
use kaiserreich_kern::bogen::{Beitrag, Beitragsbild, Bogen, Blattnotiz, Bogenordner, Bucheintrag, Schreiber as Wer};
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::kampagne::{self, Kampagne, Kampagnenordner};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::regelwerk::Regelordner;
use kaiserreich_kern::rueckgabe::{self, Umfeld, Vorschau};
use kaiserreich_kern::sicherung::Anlass;
use kaiserreich_kern::wiki::Verzeichnis;
use kaiserreich_kern::wikitexte::Schreiber;
use kaiserreich_kern::{Fehler, ablage, base64, kampagnentexte, platte, wikitexte};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::bogenbefehle::betrachter;
use crate::dienstbefehle::als_spielleitung;
use crate::kampagnenbefehle::{aendernd, forme, kaputt, kennung, nebenher, schreibend};
use crate::regelbefehle::geraetekennung;
use crate::{Zustand, melde, sperre};

fn am_ort(pfad: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Fehler {
    let pfad = pfad.into();
    move |e| kaputt(&format!("{}: {e}", pfad.display()))
}

// ---------- Kampagnenordner ----------

#[derive(Debug, Default, Serialize)]
pub(crate) struct Neue {
    dateien: Vec<NeueDatei>,
    /// Was nicht passte, mit Grund.
    abgelehnt: Vec<String>,
}

#[derive(Debug, Serialize)]
struct NeueDatei {
    name: String,
    datei: String,
    groesse: u64,
}

fn lege_ab(zustand: &Zustand, id: &str, pfade: &[PathBuf]) -> Result<Neue, Fehler> {
    let id = kennung(id)?;
    let mut aus = Neue::default();
    for p in pfade {
        let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // Vor dem Lesen: Eine riesige Datei soll den Speicher nicht füllen.
        let groesse = std::fs::metadata(p).map_or(0, |m| m.len());
        let gelegt = if groesse > kampagne::GROESSTE_ABLAGE as u64 {
            Err(kaputt("Diese Datei ist größer als 10 MB."))
        } else {
            std::fs::read(p).map_err(am_ort(p)).and_then(|b| {
                schreibend(zustand, |o, _, _| {
                    o.lies(&id)?;
                    o.lege_ablage(&id, &name, &b)
                })
            })
        };
        match gelegt {
            Ok(datei) => aus.dateien.push(NeueDatei { name, datei, groesse }),
            Err(f) => aus.abgelehnt.push(format!("{name}: {f}")),
        }
    }
    Ok(aus)
}

/// Die Bytes einer Datei. Ein Spieler bekommt nur, was seine Sicht nennt.
pub(crate) fn lies_ablage(zustand: &Zustand, id: &str, datei: &str) -> Result<Vec<u8>, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let id = kennung(id)?;
    let fehlt = || kaputt("Diese Datei ist noch nicht angekommen, oder es gibt sie nicht mehr.");
    let genannt = |daten: &Datenordner| -> Result<bool, Fehler> {
        Ok(match konto {
            Some(_) => kampagne::beigelegt(&Regelordner::neu(daten)?.lies()?).iter().any(|k| k.id == id.als_str() && k.ablage.iter().any(|a| a.datei == datei)),
            None => kampagne::ist_ablage(datei),
        })
    };
    if !genannt(&daten)? {
        return Err(fehlt());
    }
    ablage::lies_bytes(&Kampagnenordner::neu(&daten)?.dateipfad(&id, datei).ok_or_else(fehlt)?)
}

#[derive(Debug, Serialize)]
pub(crate) struct Inhalt {
    /// `bild`, `text` oder `pdf`.
    art: &'static str,
    inhalt: String,
}

fn zeige(zustand: &Zustand, id: &str, datei: &str) -> Result<Inhalt, Fehler> {
    let bytes = lies_ablage(zustand, id, datei)?;
    Ok(match datei.rsplit('.').next() {
        Some("pdf") => Inhalt { art: "pdf", inhalt: String::new() },
        Some(e @ ("jpg" | "png")) => Inhalt { art: "bild", inhalt: format!("data:image/{};base64,{}", if e == "png" { "png" } else { "jpeg" }, base64::kodiere(&bytes)) },
        _ => Inhalt { art: "text", inhalt: String::from_utf8_lossy(&bytes).into_owned() },
    })
}

/// Hier liegen Kopien, die ein anderes Programm gerade zeigt.
fn zwischenlager() -> PathBuf {
    std::env::temp_dir().join("Kaiserreich-Ansicht")
}

/// Räumt Kopien von früher weg. Was noch offen ist, bleibt bis zum nächsten Mal.
pub(crate) fn raeume_ansicht_auf() {
    for e in std::fs::read_dir(zwischenlager()).into_iter().flatten().flatten() {
        let _ = platte::remove_file(e.path());
    }
}

#[tauri::command]
pub(crate) async fn kampagne_ablage_waehlen(app: AppHandle, id: String) -> Result<Neue, Fehler> {
    nebenher(app, move |app, z| {
        als_spielleitung(z)?;
        let wahl = app.dialog().file().set_title("Dateien für den Kampagnenordner").add_filter("Bilder, PDF und Text", &["jpg", "jpeg", "png", "pdf", "txt", "md"]).blocking_pick_files();
        let pfade: Vec<PathBuf> = wahl.into_iter().flatten().filter_map(|w| w.into_path().ok()).collect();
        lege_ab(z, &id, &pfade)
    })
    .await
}

#[tauri::command]
pub(crate) async fn kampagne_ablage_zeigen(app: AppHandle, id: String, datei: String) -> Result<Inhalt, Fehler> {
    nebenher(app, move |_, z| zeige(z, &id, &datei)).await
}

/// Öffnet eine PDF-Datei mit dem Programm, das der PC dafür nimmt. Nur PDF:
/// Der Name kommt nie von außen, und anderes wird nie gestartet.
#[tauri::command]
pub(crate) async fn kampagne_ablage_oeffnen(app: AppHandle, id: String, datei: String) -> Result<(), Fehler> {
    nebenher(app, move |app, z| {
        let bytes = lies_ablage(z, &id, &datei)?;
        if !datei.ends_with(".pdf") || !bytes.starts_with(b"%PDF-") {
            return Err(kaputt("So öffnet die App nur PDF-Dateien."));
        }
        raeume_ansicht_auf();
        let ziel = zwischenlager().join(format!("{}.pdf", Kennung::neu().als_str()));
        platte::create_dir_all(&zwischenlager()).and_then(|_| platte::write(&ziel, &bytes)).map_err(am_ort(&ziel))?;
        app.opener().open_path(ziel.to_string_lossy(), None::<&str>).map_err(|e| kaputt(&format!("Die Datei lässt sich nicht öffnen: {e}")))
    })
    .await
}

/// Fragt nach dem Ort und legt eine Kopie dorthin. Falsch, wenn abgebrochen wurde.
#[tauri::command]
pub(crate) async fn kampagne_ablage_sichern(app: AppHandle, id: String, datei: String, name: String) -> Result<bool, Fehler> {
    nebenher(app, move |app, z| {
        let bytes = lies_ablage(z, &id, &datei)?;
        let ende = datei.rsplit('.').next().unwrap_or("txt").to_string();
        let stamm = kaiserreich_kern::dateiname::dateiname(name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s));
        let wahl = app.dialog().file().set_title("Datei speichern").set_file_name(format!("{stamm}.{ende}")).add_filter("Datei", &[ende.as_str()]).blocking_save_file();
        let Some(ziel) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(false) };
        platte::write(ziel.with_extension(&ende), &bytes).map_err(am_ort(&ziel))?;
        Ok(true)
    })
    .await
}

// ---------- Blog ----------

#[derive(Debug, Default, Serialize)]
pub(crate) struct Eigene {
    /// Der Bogen, in dem ein neuer Beitrag landet. Leer ohne Platz.
    bogen: String,
    entwuerfe: Vec<Eigener>,
    beitraege: Vec<Eigener>,
}

#[derive(Debug, Serialize)]
struct Eigener {
    bogen: String,
    #[serde(flatten)]
    beitrag: Beitrag,
}

/// Nur ein Spieler hat einen Blog, und nur in eigenen Bögen.
pub(crate) fn als_spieler(zustand: &Zustand) -> Result<(Datenordner, Kennung), Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    Ok((daten, konto.ok_or_else(|| kaputt("Einen Blog haben nur Spieler."))?))
}

pub(crate) fn eigener_bogen(ordner: &Bogenordner, konto: &Kennung, bogen: &str) -> Result<Bogen, Fehler> {
    let fehlt = || kaputt("Diesen Charakter gibt es nicht.");
    let id = Kennung::parse(bogen).map_err(|_| fehlt())?;
    ordner.lies(&id).ok().filter(|b| b.besitzer == konto.als_str()).ok_or_else(fehlt)
}

/// Der Bogen, mit dem dieses Konto in der Kampagne sitzt.
fn mein_platz(daten: &Datenordner, id: &str) -> Result<String, Fehler> {
    let sichten = kampagne::beigelegt(&Regelordner::neu(daten)?.lies()?);
    Ok(sichten.iter().filter(|k| k.id == id).flat_map(|k| &k.plaetze).find(|p| p.mein).and_then(|p| p.person.as_ref()).map(|p| p.bogen.clone()).unwrap_or_default())
}

pub(crate) fn mein_blog(zustand: &Zustand, id: &str) -> Result<Eigene, Fehler> {
    let (daten, konto) = als_spieler(zustand)?;
    let ordner = Bogenordner::neu(&daten)?;
    let mut aus = Eigene { bogen: mein_platz(&daten, id)?, ..Default::default() };
    for b in ordner.alle().into_iter().filter_map(|g| g.ergebnis.ok()).filter(|b| b.besitzer == konto.als_str()) {
        let als = |x: Beitrag| Eigener { bogen: b.id.to_string(), beitrag: x };
        aus.entwuerfe.extend(ordner.blogentwuerfe(&b.id)?.into_iter().filter(|x| x.kampagne == id).map(als));
        aus.beitraege.extend(b.blog.iter().filter(|x| x.kampagne == id).cloned().map(als));
    }
    aus.beitraege.sort_by_key(|x| std::cmp::Reverse(x.beitrag.am));
    Ok(aus)
}

/// Speichert einen Entwurf oder veröffentlicht ihn. Einen veröffentlichten
/// ändert `offen` an seiner Stelle.
fn schreibe_beitrag(zustand: &Zustand, bogen: &str, beitrag: Beitrag, offen: bool) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (daten, konto) = als_spieler(zustand)?;
    let ordner = Bogenordner::neu(&daten)?;
    let da = eigener_bogen(&ordner, &konto, bogen)?;
    blog::pruefe(&beitrag)?;
    let schon = da.blog.iter().any(|x| x.id == beitrag.id);
    if !schon && mein_platz(&daten, &beitrag.kampagne)? != bogen {
        return Err(kaputt("Einen neuen Beitrag schreibst du mit dem Charakter, der in dieser Kampagne einen Platz hat."));
    }
    if beitrag.bilder.iter().any(|b| ordner.bildpfad(&da.id, &b.id).is_none()) {
        return Err(kaputt("Ein Bild dieses Beitrags fehlt. Füge es neu ein."));
    }
    let mut beitrag = Beitrag { verdeckt: false, weitere: Default::default(), ..beitrag };
    if beitrag.id.is_empty() {
        beitrag.id = Kennung::neu().to_string();
    }
    let mut entwuerfe = ordner.blogentwuerfe(&da.id)?;
    if !offen {
        match entwuerfe.iter_mut().find(|x| x.id == beitrag.id) {
            Some(x) => *x = beitrag,
            None => entwuerfe.push(beitrag),
        }
        ordner.schreibe_blogentwuerfe(&da.id, entwuerfe)?;
        return Ok(());
    }
    if beitrag.text.trim().is_empty() && beitrag.bilder.is_empty() {
        return Err(kaputt("Der Beitrag ist noch leer."));
    }
    let mut neu = da.clone();
    match neu.blog.iter_mut().find(|x| x.id == beitrag.id) {
        Some(x) => *x = Beitrag { am: x.am, ..beitrag.clone() },
        None => neu.blog.push(Beitrag { am: crate::geraet::jetzt() as i64 * 1000, ..beitrag.clone() }),
    }
    let geraet = geraetekennung(zustand)?;
    ordner.speichere(Some(&da), &neu, Wer { wer: konto.als_str(), geraet: &geraet })?;
    // Erst danach: Bricht es vorher ab, ist der Entwurf noch da.
    entwuerfe.retain(|x| x.id != beitrag.id);
    ordner.schreibe_blogentwuerfe(&da.id, entwuerfe)?;
    crate::bogenreisen::vormerken(zustand);
    Ok(())
}

fn loesche_beitrag(zustand: &Zustand, bogen: &str, id: &str, entwurf: bool) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (daten, konto) = als_spieler(zustand)?;
    let ordner = Bogenordner::neu(&daten)?;
    let da = eigener_bogen(&ordner, &konto, bogen)?;
    if entwurf {
        let mut alle = ordner.blogentwuerfe(&da.id)?;
        alle.retain(|x| x.id != id);
        return ordner.schreibe_blogentwuerfe(&da.id, alle);
    }
    let mut neu = da.clone();
    neu.blog.retain(|x| x.id != id);
    let geraet = geraetekennung(zustand)?;
    ordner.speichere(Some(&da), &neu, Wer { wer: konto.als_str(), geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(())
}

fn lege_blogbild(zustand: &Zustand, bogen: &str, roh: &[u8]) -> Result<Beitragsbild, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (daten, konto) = als_spieler(zustand)?;
    let ordner = Bogenordner::neu(&daten)?;
    let da = eigener_bogen(&ordner, &konto, bogen)?;
    let (gross, _) = crate::feedbackbefehle::verkleinere(roh)?;
    Ok(Beitragsbild { id: ordner.lege_bild(&da.id, &gross)?, ..Default::default() })
}

#[tauri::command]
pub(crate) async fn blog_stand(app: AppHandle, kampagne: String) -> Result<Eigene, Fehler> {
    nebenher(app, move |_, z| mein_blog(z, &kampagne)).await
}

#[tauri::command]
pub(crate) async fn blog_beitrag_speichern(app: AppHandle, bogen: String, beitrag: Beitrag, offen: bool) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        schreibe_beitrag(z, &bogen, beitrag, offen)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

#[tauri::command]
pub(crate) async fn blog_beitrag_loeschen(app: AppHandle, bogen: String, id: String, entwurf: bool) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        loesche_beitrag(z, &bogen, &id, entwurf)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

#[tauri::command]
pub(crate) async fn blog_bild_waehlen(app: AppHandle, bogen: String) -> Result<Option<Beitragsbild>, Fehler> {
    nebenher(app, move |app, z| {
        als_spieler(z)?;
        let wahl = app.dialog().file().set_title("Bild für den Blog").add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).blocking_pick_file();
        let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(None) };
        if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > 40 * 1024 * 1024) {
            return Err(kaputt("Das Bild ist zu groß (mehr als 40 MB)."));
        }
        crate::ansicht::darf_aendern(z)?;
        lege_blogbild(z, &bogen, &ablage::lies_bytes(&pfad)?).map(Some)
    })
    .await
}

// ---------- Einträge in einem Buch der Kampagne (0.6.12) ----------

/// Was in einem Buch steht: beim Spieler seine eigenen Einträge, bei der
/// Spielleitung die aller Charaktere der Kampagne, zum Mitlesen.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Buchstand {
    /// Der Bogen, mit dem dieses Konto schreibt. Leer bei der Spielleitung und ohne Platz.
    bogen: String,
    eintraege: Vec<Bucheintrag>,
    /// Bei der Spielleitung: wem ein Eintrag gehört, Kennung des Eintrags und Name des Charakters.
    von: BTreeMap<String, String>,
}

pub(crate) fn buchstand(zustand: &Zustand, kampagne: &str, werkzeug: &str) -> Result<Buchstand, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let ordner = Bogenordner::neu(&daten)?;
    let buch = format!("{kampagne}/{werkzeug}");
    let mut aus = Buchstand::default();
    if konto.is_some() {
        aus.bogen = mein_platz(&daten, kampagne)?;
    }
    for b in ordner.alle().into_iter().filter_map(|g| g.ergebnis.ok()).filter(|b| konto.as_ref().is_none_or(|k| b.besitzer == k.als_str())) {
        for e in b.bucheintraege.iter().filter(|e| e.buch == buch) {
            aus.von.insert(e.id.clone(), b.name.clone());
            aus.eintraege.push(e.clone());
        }
    }
    aus.eintraege.sort_by_key(|e| e.am);
    Ok(aus)
}

// ---------- Zeichnen und Schreiben auf einem Blatt (0.6.17) ----------

/// Was auf einem Blatt steht: beim Spieler seine eigenen Notizen, bei der
/// Spielleitung die aller Charaktere, zum Mitlesen.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Blattstand {
    /// Der Bogen, mit dem dieses Konto schreibt. Leer bei der Spielleitung und ohne Platz.
    bogen: String,
    notizen: Vec<Blattnotiz>,
    /// Bei der Spielleitung: Kennung der Notiz und Name des Charakters.
    von: BTreeMap<String, String>,
}

pub(crate) fn blattstand(zustand: &Zustand, kampagne: &str, datei: &str) -> Result<Blattstand, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let blatt = format!("{kampagne}/{datei}");
    let mut aus = Blattstand::default();
    if konto.is_some() {
        aus.bogen = mein_platz(&daten, kampagne)?;
    }
    for b in Bogenordner::neu(&daten)?.alle().into_iter().filter_map(|g| g.ergebnis.ok()).filter(|b| konto.as_ref().is_none_or(|k| b.besitzer == k.als_str())) {
        for n in b.blattnotizen.iter().filter(|n| n.blatt == blatt) {
            if konto.is_none() {
                aus.von.insert(n.id.clone(), b.name.clone());
            }
            aus.notizen.push(n.clone());
        }
    }
    aus.notizen.sort_by_key(|n| n.am);
    Ok(aus)
}

/// So viele Notizen trägt ein Bogen höchstens, und so viele Zeichen haben sie
/// zusammen: Der ganze Bogen muss noch zum Dienst passen.
const BLATT_HOECHSTENS: usize = if cfg!(test) { 40 } else { 2000 };
const BLATT_ZEICHEN: usize = 1_500_000;

/// Setzt eigene Notizen auf ein Blatt und nimmt andere weg.
fn schreibe_blatt(zustand: &Zustand, bogen: &str, blatt: &str, setze: Vec<Blattnotiz>, weg: &[String]) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (daten, konto) = als_spieler(zustand)?;
    let ordner = Bogenordner::neu(&daten)?;
    let da = eigener_bogen(&ordner, &konto, bogen)?;
    if !setze.is_empty() {
        let kampagne = blatt.split('/').next().unwrap_or_default();
        if mein_platz(&daten, kampagne)? != bogen {
            return Err(kaputt("Auf dieses Blatt schreibst du mit dem Charakter, der in der Kampagne einen Platz hat."));
        }
        let ist_blatt = |k: &kampagne::Sicht| k.id == kampagne && k.ablage.iter().any(|d| d.beschreibbar && format!("{}/{}", k.id, d.id) == blatt);
        if !kampagne::beigelegt(&Regelordner::neu(&daten)?.lies()?).iter().any(ist_blatt) {
            return Err(kaputt("Auf diesem Blatt kannst du nicht (mehr) schreiben."));
        }
    }
    if setze.iter().any(|n| Kennung::parse(&n.id).is_err() || n.striche.len() > 200_000 || n.text.chars().count() > 4000 || n.farbe.len() > 20) {
        return Err(kaputt("Das ist zu viel für eine Notiz auf dem Blatt."));
    }
    let mut neu = da.clone();
    neu.blattnotizen.retain(|n| n.blatt != blatt || !weg.contains(&n.id));
    for n in setze {
        let n = Blattnotiz { blatt: blatt.into(), verdeckt: false, weitere: Default::default(), ..n };
        match neu.blattnotizen.iter_mut().find(|x| x.id == n.id) {
            Some(x) if x.blatt == blatt => *x = Blattnotiz { am: x.am, ..n },
            Some(_) => return Err(kaputt("Diese Notiz gehört auf ein anderes Blatt.")),
            None => neu.blattnotizen.push(Blattnotiz { am: crate::geraet::jetzt() as i64 * 1000, ..n }),
        }
    }
    let zeichen: usize = neu.blattnotizen.iter().map(|n| n.striche.len() + n.text.len()).sum();
    if neu.blattnotizen.len() > da.blattnotizen.len().max(BLATT_HOECHSTENS) || (zeichen > BLATT_ZEICHEN && zeichen > da.blattnotizen.iter().map(|n| n.striche.len() + n.text.len()).sum()) {
        return Err(kaputt("Auf den Blättern dieses Charakters ist kein Platz mehr. Radiere erst etwas weg."));
    }
    let geraet = geraetekennung(zustand)?;
    ordner.speichere(Some(&da), &neu, Wer { wer: konto.als_str(), geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(())
}

#[tauri::command]
pub(crate) async fn blatt_stand(app: AppHandle, kampagne: String, datei: String) -> Result<Blattstand, Fehler> {
    nebenher(app, move |_, z| blattstand(z, &kampagne, &datei)).await
}

#[tauri::command]
pub(crate) async fn blatt_speichern(app: AppHandle, bogen: String, blatt: String, setze: Vec<Blattnotiz>, weg: Vec<String>) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        schreibe_blatt(z, &bogen, &blatt, setze, &weg)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

/// So viele Einträge trägt ein Charakter höchstens in allen Büchern zusammen.
const BUCH_HOECHSTENS: usize = if cfg!(test) { 40 } else { 5000 };

/// Legt einen Eintrag an oder ändert ihn. Schreiben darf nur, wem der Bogen gehört.
fn schreibe_bucheintrag(zustand: &Zustand, bogen: &str, eintrag: Bucheintrag) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (daten, konto) = als_spieler(zustand)?;
    let ordner = Bogenordner::neu(&daten)?;
    let da = eigener_bogen(&ordner, &konto, bogen)?;
    let kampagne = eintrag.buch.split('/').next().unwrap_or_default().to_string();
    let schon = da.bucheintraege.iter().any(|x| x.id == eintrag.id && !eintrag.id.is_empty());
    if !schon && mein_platz(&daten, &kampagne)? != bogen {
        return Err(kaputt("In dieses Buch schreibst du mit dem Charakter, der in der Kampagne einen Platz hat."));
    }
    // Geschrieben wird nur in ein Buch, das es für diesen Spieler auch gibt (0.6.13).
    let ist_buch = |k: &kampagne::Sicht| k.id == kampagne && k.werkzeuge.iter().any(|w| w.art == "buch" && format!("{}/{}", k.id, w.id) == eintrag.buch);
    if !kampagne::beigelegt(&Regelordner::neu(&daten)?.lies()?).iter().any(ist_buch) {
        return Err(kaputt("Dieses Buch gibt es nicht mehr."));
    }
    if !schon && da.bucheintraege.len() >= BUCH_HOECHSTENS {
        return Err(kaputt("In den Büchern dieses Charakters ist kein Platz mehr."));
    }
    let zu_lang = eintrag.name.chars().count() > 400 || eintrag.felder.len() > 60 || eintrag.versuche.len() > 2000 || eintrag.felder.iter().any(|f| f.wert.chars().count() > 20_000);
    if zu_lang {
        return Err(kaputt("Der Eintrag ist zu lang."));
    }
    let mut eintrag = Bucheintrag { verdeckt: false, weitere: Default::default(), ..eintrag };
    if eintrag.id.is_empty() {
        eintrag.id = Kennung::neu().to_string();
    }
    let mut neu = da.clone();
    match neu.bucheintraege.iter_mut().find(|x| x.id == eintrag.id) {
        Some(x) => *x = Bucheintrag { am: x.am, ..eintrag },
        None => neu.bucheintraege.push(Bucheintrag { am: crate::geraet::jetzt() as i64 * 1000, ..eintrag }),
    }
    let geraet = geraetekennung(zustand)?;
    ordner.speichere(Some(&da), &neu, Wer { wer: konto.als_str(), geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(())
}

fn loesche_bucheintrag(zustand: &Zustand, bogen: &str, id: &str) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (daten, konto) = als_spieler(zustand)?;
    let ordner = Bogenordner::neu(&daten)?;
    let da = eigener_bogen(&ordner, &konto, bogen)?;
    let mut neu = da.clone();
    neu.bucheintraege.retain(|x| x.id != id);
    let geraet = geraetekennung(zustand)?;
    ordner.speichere(Some(&da), &neu, Wer { wer: konto.als_str(), geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(())
}

#[tauri::command]
pub(crate) async fn buch_stand(app: AppHandle, kampagne: String, werkzeug: String) -> Result<Buchstand, Fehler> {
    nebenher(app, move |_, z| buchstand(z, &kampagne, &werkzeug)).await
}

#[tauri::command]
pub(crate) async fn buch_eintrag_speichern(app: AppHandle, bogen: String, eintrag: Bucheintrag) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        schreibe_bucheintrag(z, &bogen, eintrag)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

/// Eine Kennung für einen Eintrag ohne eigene: aus Register und Titel, damit
/// dieselbe Datei beim zweiten Einlesen nichts verdoppelt.
fn eintragskennung(e: &Bucheintrag) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in e.register.bytes().chain([0]).chain(e.name.bytes()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("ein{h:016x}")
}

/// Hängt Einträge aus einer Datei an einen Bogen (0.6.12). Liefert den neuen
/// Bogen, wie viele dazukamen und wie viele es schon gab. Was schon da ist,
/// bleibt unverändert.
pub(crate) fn haenge_bucheintraege_an(b: &Bogen, buch: &str, eintraege: Vec<Bucheintrag>, jetzt: i64) -> Result<(Bogen, usize, usize), Fehler> {
    let mut neu = b.clone();
    let (mut dazu, mut schon) = (0, 0);
    for (i, e) in eintraege.into_iter().enumerate() {
        let hoechstens = if e.register == crate::tagebuchbefehle::EINTRAG { crate::tagebuchbefehle::ZEICHEN } else { 20_000 };
        let zu_lang = e.name.chars().count() > 400 || e.felder.len() > 60 || e.versuche.len() > 2000 || e.felder.iter().any(|f| f.wert.chars().count() > hoechstens);
        if zu_lang {
            return Err(kaputt("Ein Eintrag der Datei ist zu lang."));
        }
        let id = if e.id.trim().is_empty() { eintragskennung(&e) } else { e.id.trim().to_string() };
        if neu.bucheintraege.iter().any(|x| x.id == id) {
            schon += 1;
            continue;
        }
        // Die Reihenfolge der Datei bleibt: Jeder bekommt seinen eigenen Zeitpunkt.
        neu.bucheintraege.push(Bucheintrag { id, buch: buch.to_string(), am: if e.am > 0 { e.am } else { jetzt + i as i64 }, verdeckt: false, weitere: Default::default(), ..e });
        dazu += 1;
    }
    if neu.bucheintraege.len() > 5000 {
        return Err(kaputt("So viele Einträge fasst ein Buch nicht."));
    }
    // Ein zu großer Bogen hielte den Abgleich aller Charaktere auf.
    if dazu > 0 && crate::tagebuchbefehle::groesse(&neu) > crate::tagebuchbefehle::BOGEN_BYTES {
        return Err(kaputt("Mit diesen Einträgen wäre der Bogen zu groß zum Abgleichen. Übernommen ist nichts. Nimm weniger Einträge auf einmal."));
    }
    Ok((neu, dazu, schon))
}

fn uebernimm_bucheintraege(zustand: &Zustand, kampagne: &str, werkzeug: &str, bogen: &str, eintraege: Vec<Bucheintrag>) -> Result<(usize, usize), Fehler> {
    let daten = als_spielleitung(zustand)?;
    let k = Kampagnenordner::neu(&daten)?.lies(&kennung(kampagne)?)?;
    let buch = k.werkzeuge.iter().find(|w| w.id == werkzeug && w.art == "buch").ok_or_else(|| kaputt("Dieses Buch gibt es in der Kampagne nicht."))?;
    if !k.plaetze.iter().any(|p| p.bogen == bogen) {
        return Err(kaputt("Dieser Charakter hat in der Kampagne keinen Platz."));
    }
    if eintraege.iter().any(|e| !buch.register.iter().any(|r| r.id == e.register)) {
        return Err(kaputt("Ein Eintrag gehört in ein Register, das dieses Buch nicht hat."));
    }
    let ordner = Bogenordner::neu(&daten)?;
    let id = Kennung::parse(bogen).map_err(|_| kaputt("Diesen Charakter gibt es nicht."))?;
    let buch = format!("{kampagne}/{werkzeug}");
    let jetzt = crate::geraet::jetzt() as i64 * 1000;
    // Erst nachsehen, ob überhaupt etwas dazukäme: Nur dann braucht es die Sicherung.
    if haenge_bucheintraege_an(&ordner.lies(&id)?, &buch, eintraege.clone(), jetzt)?.1 > 0 {
        // Ohne frische Sicherung wird nichts übernommen. Sie nimmt die
        // Schreibsperre selbst, deshalb vor der eigenen.
        crate::sichere(zustand, Anlass::Import)?;
    }
    let _schreiben = sperre(&zustand.schreibsperre);
    let da = ordner.lies(&id)?;
    let (neu, dazu, schon) = haenge_bucheintraege_an(&da, &buch, eintraege, jetzt)?;
    if dazu > 0 {
        let geraet = geraetekennung(zustand)?;
        ordner.speichere(Some(&da), &neu, Wer { wer: "spielleitung", geraet: &geraet })?;
        crate::bogenreisen::vormerken(zustand);
    }
    Ok((dazu, schon))
}

/// Liest Einträge für ein Buch aus einer Datei. Gespeichert wird nichts.
#[tauri::command]
pub(crate) async fn buch_eintraege_einlesen(app: AppHandle) -> Result<Option<Vec<Bucheintrag>>, Fehler> {
    nebenher(app, move |app, z| {
        als_spielleitung(z)?;
        let Some(pfad) = app.dialog().file().set_title("Einträge für dieses Buch auswählen").add_filter("Einträge", &["json"]).blocking_pick_file().and_then(|w| w.into_path().ok()) else { return Ok(None) };
        if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > 40 * 1024 * 1024) {
            return Err(kaputt("Die Datei ist zu groß (mehr als 40 MB)."));
        }
        let wert: serde_json::Value = serde_json::from_slice(&ablage::lies_bytes(&pfad)?).map_err(|_| kaputt("Das ist keine Datei mit Einträgen: Sie lässt sich nicht lesen."))?;
        let liste = wert.get("bucheintraege").cloned().unwrap_or(wert);
        serde_json::from_value(liste).map(Some).map_err(|_| kaputt("Das ist keine Datei mit Einträgen: Darin steht keine Liste von Einträgen."))
    })
    .await
}

/// Hängt sie an den Bogen eines Charakters der Kampagne. Nur die Spielleitung.
#[tauri::command]
pub(crate) async fn buch_eintraege_uebernehmen(app: AppHandle, kampagne: String, werkzeug: String, bogen: String, eintraege: Vec<Bucheintrag>) -> Result<(usize, usize), Fehler> {
    aendernd(app, move |app, z| {
        let aus = uebernimm_bucheintraege(z, &kampagne, &werkzeug, &bogen, eintraege)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(aus)
    })
    .await
}

#[tauri::command]
pub(crate) async fn buch_eintrag_loeschen(app: AppHandle, bogen: String, id: String) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        loesche_bucheintrag(z, &bogen, &id)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

// ---------- Eine Lieferung einlesen ----------

#[derive(Debug, Serialize)]
pub(crate) struct Gelesen {
    ordner: String,
    /// Die Kampagne, in die es ginge. Leer: Es entsteht eine neue.
    kampagne: String,
    vorschau: Vorschau,
}

/// Findet einen Artikel nach Kennung oder Titel, als `Arbeitsbereich/Kennung`.
pub(crate) fn artikelsuche(zustand: &Zustand, daten: &Datenordner) -> Result<impl Fn(&str, &str) -> Option<String>, Fehler> {
    let mut welten: Vec<(String, Arc<Mutex<Verzeichnis>>)> = vec![];
    for b in daten.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
        let o = b.artikel_ordner();
        let v = sperre(&zustand.wiki.0).entry(o.clone()).or_insert_with(|| Arc::new(Mutex::new(Verzeichnis::neu(&o)))).clone();
        sperre(&v).aktualisiere_falls_noetig()?;
        welten.push((b.angaben.id.to_string(), v));
    }
    Ok(move |kennung: &str, titel: &str| {
        welten.iter().find_map(|(id, v)| {
            let v = sperre(v);
            let gleich = |e: &&kaiserreich_kern::wiki::Eintrag| !titel.is_empty() && e.titel.to_lowercase() == titel.to_lowercase();
            v.finde_str(kennung).or_else(|| v.eintraege().find(gleich)).map(|e| format!("{id}/{}", e.kennung))
        })
    })
}

fn lies_lieferung(zustand: &Zustand, daten: &Datenordner, ordner: &Path) -> Result<rueckgabe::Lieferung, Fehler> {
    let artikel = artikelsuche(zustand, daten)?;
    rueckgabe::lies(ordner, &Umfeld { regeln: &Regelordner::neu(daten)?.lies()?, artikel: &artikel })
}

/// Die Kampagne zur Lieferung: die genannte, sonst die mit derselben Kennung.
fn ziel(o: &Kampagnenordner, id: &str, l: &rueckgabe::Lieferung) -> Result<Option<Kampagne>, Fehler> {
    if !id.is_empty() {
        return o.lies(&kennung(id)?).map(Some);
    }
    let mut treffer = o.alle().into_iter().filter_map(|(_, k)| k.ok()).filter(|k| !l.kennung().is_empty() && (k.kennung == l.kennung() || k.id.als_str() == l.kennung()));
    let erste = treffer.next();
    if treffer.next().is_some() {
        return Err(kaputt("Zu dieser Lieferung gibt es mehrere Kampagnen. Öffne die richtige und lies die Lieferung dort unter „Für KI“ ein."));
    }
    Ok(erste)
}

fn sieh_nach(zustand: &Zustand, id: &str, ordner: &Path) -> Result<Gelesen, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let l = lies_lieferung(zustand, &daten, ordner)?;
    let k = ziel(&Kampagnenordner::neu(&daten)?, id, &l)?;
    let kampagne = k.as_ref().map(|k| k.id.to_string()).unwrap_or_default();
    // Der Stand, den das Projekt gelesen hat: Damit fällt auf, welche Stelle
    // sich seither in der App geändert hat.
    let damals: Option<Kampagne> = staende(zustand, &daten).and_then(|o| std::fs::read(o.join(format!("{}.json", l.fassung()))).ok()).filter(|_| !l.fassung().is_empty() && l.fassung().chars().all(|c| c.is_ascii_hexdigit())).and_then(|b| serde_json::from_slice(&b).ok());
    let vorschau = l.vorschau_seit(&k.unwrap_or_else(|| Kampagne::neu("")), damals.as_ref());
    Ok(Gelesen { ordner: ordner.to_string_lossy().into_owned(), kampagne, vorschau })
}

fn uebernimm(zustand: &Zustand, id: &str, ordner: &Path, an: &[String]) -> Result<String, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let l = lies_lieferung(zustand, &daten, ordner)?;
    // Ohne frische Sicherung wird nichts übernommen.
    crate::sichere(zustand, Anlass::Import)?;
    schreibend(zustand, |o, _, s| {
        let da = ziel(o, id, &l)?;
        let k = da.clone().unwrap_or_else(|| Kampagne::neu(if l.name().is_empty() { "Neue Kampagne" } else { l.name() }));
        let lege = |art: &str, pfad: &Path| {
            let roh = std::fs::read(pfad).map_err(am_ort(pfad))?;
            o.lege_datei(&k.id, &if art == "schrift" { roh } else { forme(&roh, art)? })
        };
        let neu = l.uebernimm(&k, an, &lege)?;
        Ok(o.speichere(da.as_ref(), &neu, s)?.id.to_string())
    })
}

#[tauri::command]
pub(crate) async fn rueckgabe_lesen(app: AppHandle, id: String) -> Result<Option<Gelesen>, Fehler> {
    nebenher(app, move |app, z| {
        als_spielleitung(z)?;
        let wahl = app.dialog().file().set_title("Ordner „Rueckgabe“ auswählen").blocking_pick_folder();
        let Some(ordner) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(None) };
        sieh_nach(z, &id, &ordner).map(Some)
    })
    .await
}

#[tauri::command]
pub(crate) async fn rueckgabe_uebernehmen(app: AppHandle, id: String, ordner: String, an: Vec<String>) -> Result<String, Fehler> {
    aendernd(app, move |_, z| {
        let neu = uebernimm(z, &id, Path::new(&ordner), &an)?;
        // Kam sie aus dem Eingang, ist sie damit abgehakt.
        if let Ok((daten, p)) = im_eingang(z, &ordner) {
            let _ = hake_ab(z, &daten, &p);
        }
        Ok(neu)
    })
    .await
}

/// Eine Lieferung aus dem Eingang ansehen (0.6.12), ohne Ordner-Auswahl.
#[tauri::command]
pub(crate) async fn rueckgabe_ansehen(app: AppHandle, id: String, ordner: String) -> Result<Gelesen, Fehler> {
    nebenher(app, move |_, z| {
        let (_, p) = im_eingang(z, &ordner)?;
        sieh_nach(z, &id, &p)
    })
    .await
}

/// Eine Lieferung aus dem Eingang abhaken, ohne etwas zu übernehmen.
#[tauri::command]
pub(crate) async fn rueckgabe_abhaken(app: AppHandle, ordner: String) -> Result<Kampagnentextstand, Fehler> {
    nebenher(app, move |_, z| {
        let (daten, p) = im_eingang(z, &ordner)?;
        hake_ab(z, &daten, &p)?;
        textstand(z)
    })
    .await
}

// ---------- „Kampagnen-Texte“ ----------

/// Der Merkzettel beim Windows-Konto: welche Kampagnen, und wohin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Zettel {
    datenordner: PathBuf,
    ordner: PathBuf,
    kampagnen: Vec<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Kampagnentextlage(Mutex<Arbeit>);

#[derive(Debug, Default)]
struct Arbeit {
    schreiber: Option<Schreiber>,
    zaehler: Option<u64>,
    problem: Option<String>,
    /// Was zuletzt im Eingang lag (0.6.12), und wann zuletzt nachgesehen wurde.
    eingang: Vec<Eingang>,
    takt: u32,
}

/// Eine Lieferung, die ein Kampagnenprojekt in den Eingang gelegt hat.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Eingang {
    ordner: String,
    name: String,
    #[serde(skip)]
    abdruck: String,
}

/// Name, Größe und Zeit jeder Datei: Ändert das Projekt etwas, ist es eine
/// neue Lieferung.
fn abdruck(ordner: &Path) -> String {
    fn geh(o: &Path, tiefe: u8, aus: &mut Vec<String>) {
        let Ok(l) = std::fs::read_dir(o) else { return };
        for e in l.flatten() {
            let (p, Ok(m)) = (e.path(), e.metadata()) else { continue };
            if m.is_dir() {
                if tiefe < 4 {
                    geh(&p, tiefe + 1, aus);
                }
            } else {
                let zeit = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
                aus.push(format!("{}|{}|{zeit}", p.display(), m.len()));
            }
        }
    }
    let mut aus = vec![];
    geh(ordner, 0, &mut aus);
    aus.sort();
    aus.join("\n")
}

/// Hier hebt die App auf, wie eine Kampagne aussah, als sie den Stand schrieb.
fn staende(zustand: &Zustand, daten: &Datenordner) -> Option<PathBuf> {
    zetteldatei(zustand, daten).ok().map(|d| d.with_extension("staende"))
}

/// Merkt sich den Stand jeder Kampagne unter seinem Fingerabdruck. Es bleiben
/// die neuesten sechzig.
fn merke_staende(ordner: &Path, kampagnen: &[Kampagne]) {
    if platte::create_dir_all(ordner).is_err() {
        return;
    }
    for k in kampagnen {
        let datei = ordner.join(format!("{}.json", kampagnentexte::fassung(k)));
        if !datei.is_file() {
            let _ = platte::write(&datei, serde_json::to_vec(k).unwrap_or_default());
        }
    }
    let mut alle: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(ordner).into_iter().flatten().flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    alle.sort();
    let zu_viel = alle.len().saturating_sub(60);
    for (_, p) in alle.into_iter().take(zu_viel) {
        let _ = platte::remove_file(&p);
    }
}

/// Tag und Uhrzeit (Weltzeit) aus Sekunden seit 1970, für die Liste der Änderungen.
fn zeitstempel(sekunden: u64) -> String {
    let (tage, rest) = ((sekunden / 86_400) as i64, sekunden % 86_400);
    let z = tage + 719_468;
    let (aera, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (tag, monat) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let jahr = yoe + aera * 400 + i64::from(monat <= 2);
    format!("{jahr:04}-{monat:02}-{tag:02} {:02}:{:02} UTC", rest / 3_600, rest % 3_600 / 60)
}

const GEAENDERT: &str = "geaendert.txt";

/// Die Liste „geändert seit“: je Datei des Standes, wann die App sie zuletzt
/// neu geschrieben hat, das Neueste zuerst. Verglichen wird mit dem, was auf
/// der Platte liegt.
fn geaendert_liste(ordner: &Path, texte: &BTreeMap<String, String>, jetzt: u64) -> String {
    let alt = std::fs::read_to_string(ordner.join(GEAENDERT)).unwrap_or_default();
    let mut zeiten: BTreeMap<String, String> = alt.lines().filter_map(|l| l.split_once("  ")).filter(|(z, d)| z.ends_with("UTC") && texte.contains_key(*d)).map(|(z, d)| (d.to_string(), z.to_string())).collect();
    for (rel, text) in texte {
        if std::fs::read(ordner.join(rel)).ok().as_deref() != Some(text.as_bytes()) {
            zeiten.insert(rel.clone(), zeitstempel(jetzt));
        }
    }
    let mut zeilen: Vec<(String, String)> = zeiten.into_iter().map(|(d, z)| (z, d)).collect();
    zeilen.sort_by(|a, b| b.cmp(a));
    let mut aus = String::from("# Wann die App welche Datei zuletzt geändert hat, das Neueste zuerst. Nur zum Lesen.\n# Alle Zeiten sind Weltzeit (UTC), nicht die Ortszeit dieses PCs.\n");
    zeilen.iter().for_each(|(z, d)| aus.push_str(&format!("{z}  {d}\n")));
    aus
}

/// Legt die Bilder jeder Kampagne als Kopie in ihren Ordner `bilder/` und
/// räumt dort weg, was nicht mehr dazugehört. Die Originale bleiben unberührt.
fn kopiere_bilder(ordner: &Path, texte: &BTreeMap<String, String>, quellen: &BTreeMap<String, PathBuf>) {
    for (rel, text) in texte.iter().filter(|(r, _)| r.ends_with("/bilder.yaml")) {
        let ziel = ordner.join(rel).with_file_name("bilder");
        let soll: Vec<&str> = text.lines().filter_map(|l| l.trim().trim_start_matches("- ").strip_prefix("datei:")).map(|d| d.trim().trim_matches(['\'', '"'])).collect();
        if platte::create_dir_all(&ziel).is_err() {
            continue;
        }
        for d in &soll {
            let (Some(q), z) = (quellen.get(*d), ziel.join(d)) else { continue };
            let gleich = std::fs::metadata(q).ok().zip(std::fs::metadata(&z).ok()).is_some_and(|(a, b)| a.len() == b.len());
            if !gleich {
                let _ = platte::copy(q, &z);
            }
        }
        for e in std::fs::read_dir(&ziel).into_iter().flatten().flatten() {
            if !soll.iter().any(|d| e.file_name().to_string_lossy() == *d) {
                let _ = platte::remove_file(&e.path());
            }
        }
    }
}

fn erledigt_datei(zustand: &Zustand, daten: &Datenordner) -> Option<PathBuf> {
    zetteldatei(zustand, daten).ok().map(|d| d.with_extension("eingang.json"))
}

fn erledigte(zustand: &Zustand, daten: &Datenordner) -> BTreeMap<String, String> {
    erledigt_datei(zustand, daten).and_then(|d| std::fs::read(d).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Lieferungen im Eingang, die noch niemand angesehen und abgehakt hat. Im
/// Eingang selbst schreibt die App nie.
fn eingang(zustand: &Zustand, daten: &Datenordner, texte: &Path) -> Vec<Eingang> {
    eingang_in(texte, &erledigte(zustand, daten))
}

fn eingang_in(texte: &Path, fertig: &BTreeMap<String, String>) -> Vec<Eingang> {
    let Ok(l) = std::fs::read_dir(texte.join(kampagnentexte::EINGANG)) else { return vec![] };
    let mut aus: Vec<Eingang> = l
        .flatten()
        .map(|e| e.path())
        .filter(|p| ["kampagne.yaml", "fraktionen.yaml", "gestaltung.yaml", "quests.yaml"].iter().any(|f| p.join(f).is_file()))
        .map(|p| Eingang { name: p.file_name().unwrap_or_default().to_string_lossy().into_owned(), abdruck: abdruck(&p), ordner: p.to_string_lossy().into_owned() })
        .filter(|e| fertig.get(&e.name) != Some(&e.abdruck))
        .collect();
    aus.sort_by(|a, b| a.name.cmp(&b.name));
    aus
}

/// Hakt eine Lieferung ab: Sie wird erst wieder gemeldet, wenn das Projekt
/// sie ändert.
fn hake_ab(zustand: &Zustand, daten: &Datenordner, ordner: &Path) -> Result<(), Fehler> {
    let Some(datei) = erledigt_datei(zustand, daten) else { return Ok(()) };
    let mut fertig = erledigte(zustand, daten);
    fertig.insert(ordner.file_name().unwrap_or_default().to_string_lossy().into_owned(), abdruck(ordner));
    if let Some(o) = datei.parent() {
        platte::create_dir_all(o).map_err(am_ort(o))?;
    }
    platte::write(&datei, serde_json::to_vec(&fertig).unwrap_or_default()).map_err(am_ort(&datei))?;
    sperre(&zustand.kampagnentexte.0).eingang.retain(|e| Path::new(&e.ordner) != ordner);
    Ok(())
}

/// Der Ordner muss im Eingang liegen: Nur dort sieht die App von selbst nach.
fn im_eingang(zustand: &Zustand, ordner: &str) -> Result<(Datenordner, PathBuf), Fehler> {
    let daten = als_spielleitung(zustand)?;
    let texte = zettel(zustand, &daten).map_or_else(|| kampagnentexte::ordner_neben(&daten.wurzel), |z| Ok(z.ordner))?;
    let (wurzel, p) = (texte.join(kampagnentexte::EINGANG).canonicalize().map_err(am_ort(&texte))?, Path::new(ordner).canonicalize().map_err(am_ort(Path::new(ordner)))?);
    if p.parent() != Some(wurzel.as_path()) {
        return Err(kaputt("Dieser Ordner liegt nicht im Eingang."));
    }
    Ok((daten, p))
}

#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Kampagnentextstand {
    kampagnen: Vec<String>,
    ordner: String,
    cloud: bool,
    problem: Option<String>,
    /// Neue Lieferungen im Eingang.
    eingang: Vec<Eingang>,
}

fn zetteldatei(zustand: &Zustand, daten: &Datenordner) -> Result<PathBuf, Fehler> {
    let ordner = zustand.umgebung.merkdatei.as_deref().and_then(Path::parent).ok_or_else(|| kaputt("Auf diesem Gerät gibt es keinen Platz, um sich den Schalter zu merken."))?;
    Ok(ordner.join("kampagnentexte").join(format!("{}.json", wikitexte::merkname(&daten.wurzel))))
}

fn zettel(zustand: &Zustand, daten: &Datenordner) -> Option<Zettel> {
    serde_json::from_slice(&std::fs::read(zetteldatei(zustand, daten).ok()?).ok()?).ok()
}

fn ziehe_nach(zustand: &Zustand, daten: &Datenordner, zettel: &Zettel, a: &mut Arbeit) -> Result<(), Fehler> {
    // Ein abgezogener Stick ist keine Welt ohne Kampagnen.
    if daten.kennung().is_none() {
        return Err(kaputt("Der Datenordner ist gerade nicht erreichbar. Die Kampagnen-Texte bleiben, wie sie sind."));
    }
    let zaehler = ablage::aenderungen();
    if a.schreiber.as_ref().is_none_or(|s| s.ordner() != zettel.ordner) {
        a.schreiber = Some(Schreiber::neu(&zettel.ordner, &daten.wurzel).mit(kampagnentexte::BEIGABEN));
    }
    let mut kampagnen = vec![];
    for (id, k) in Kampagnenordner::neu(daten)?.alle() {
        if zettel.kampagnen.iter().any(|x| x == id.als_str()) {
            // Ist eine gerade unlesbar, bleibt der ganze Ordner, wie er ist.
            kampagnen.push(k?);
        }
    }
    let ablage = Kampagnenordner::neu(daten)?;
    let quellen = std::cell::RefCell::new(BTreeMap::new());
    let mut texte: BTreeMap<String, String> = kampagnentexte::texte_mit_bildern(&kampagnen, &kampagne::boegen(daten)?, &Regelordner::neu(daten)?.lies()?, &|k, d| {
        let p = ablage.dateipfad(&k.id, d)?;
        quellen.borrow_mut().insert(d.to_string(), p);
        Some(PathBuf::from("bilder").join(d))
    });
    let quellen = quellen.into_inner();
    if als_spielleitung(zustand).is_ok_and(|d| d.wurzel == daten.wurzel) {
        let liste = geaendert_liste(&zettel.ordner, &texte, crate::geraet::jetzt());
        texte.insert(GEAENDERT.into(), liste);
        a.schreiber.as_mut().expect("eben gesetzt").gleiche_ab(&texte, &Default::default())?;
        kopiere_bilder(&zettel.ordner, &texte, &quellen);
        if let Some(o) = staende(zustand, daten) {
            merke_staende(&o, &kampagnen);
        }
        a.zaehler = Some(zaehler);
    }
    Ok(())
}

/// Sieht nach, ob sich etwas änderte. Wahr, wenn die Anzeige neu muss.
fn runde(zustand: &Zustand) -> bool {
    let Ok(daten) = als_spielleitung(zustand) else { return false };
    let Some(z) = zettel(zustand, &daten) else { return false };
    let mut a = sperre(&zustand.kampagnentexte.0);
    // Alle zehn Sekunden in den Eingang sehen.
    a.takt = a.takt.wrapping_add(1);
    let mut neu = false;
    if a.takt % 5 == 1 {
        let da = eingang(zustand, &daten, &z.ordner);
        neu = da != a.eingang;
        a.eingang = da;
    }
    if a.zaehler == Some(ablage::aenderungen()) {
        return neu;
    }
    let problem = match ziehe_nach(zustand, &daten, &z, &mut a) {
        Ok(()) | Err(Fehler::Gesperrt) => None,
        Err(f) => {
            // Bis zur nächsten Änderung genügt ein Versuch.
            a.zaehler = Some(ablage::aenderungen());
            Some(f.to_string())
        }
    };
    std::mem::replace(&mut a.problem, problem.clone()) != problem || neu
}

pub(crate) fn starte_wache(app: AppHandle) {
    std::thread::spawn(move || {
        raeume_ansicht_auf();
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(Ordering::Relaxed) {
                return;
            }
            if runde(&zustand) {
                melde(&app, "kampagnentexte", "app", ());
            }
        }
    });
}

fn textstand(zustand: &Zustand) -> Result<Kampagnentextstand, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let z = zettel(zustand, &daten);
    let ordner = z.as_ref().map_or_else(|| kampagnentexte::ordner_neben(&daten.wurzel), |z| Ok(z.ordner.clone()))?;
    Ok(Kampagnentextstand {
        cloud: wikitexte::in_einer_cloud(&ordner),
        ordner: ordner.to_string_lossy().into_owned(),
        problem: z.as_ref().and_then(|_| sperre(&zustand.kampagnentexte.0).problem.clone()),
        eingang: if z.is_some() { eingang(zustand, &daten, &ordner) } else { vec![] },
        kampagnen: z.map(|z| z.kampagnen).unwrap_or_default(),
    })
}

/// Liefert, ob beim Ausschalten eigene Dateien im Ordner liegen blieben.
fn schalte(zustand: &Zustand, id: &str, an: bool) -> Result<bool, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let datei = zetteldatei(zustand, &daten)?;
    let mut a = sperre(&zustand.kampagnentexte.0);
    let da = zettel(zustand, &daten);
    let mut neu = match da.clone() {
        Some(z) => z,
        None => Zettel { datenordner: daten.wurzel.clone(), ordner: kampagnentexte::ordner_neben(&daten.wurzel)?, kampagnen: vec![] },
    };
    neu.kampagnen.retain(|x| x != id);
    if an {
        neu.kampagnen.push(kennung(id)?.to_string());
    }
    let merke = |z: &Zettel| {
        let text = serde_json::to_vec_pretty(z).expect("immer schreibbar");
        platte::create_dir_all(datei.parent().expect("liegt in einem Ordner")).and_then(|_| platte::write(&datei, text)).map_err(am_ort(&datei))
    };
    *a = Arbeit::default();
    if neu.kampagnen.is_empty() {
        let uebrig = Schreiber::neu(&neu.ordner, &daten.wurzel).mit(kampagnentexte::BEIGABEN).entferne()?;
        if da.is_some() {
            platte::remove_file(&datei).map_err(am_ort(&datei))?;
        }
        return Ok(uebrig);
    }
    merke(&neu)?;
    if let Err(f) = ziehe_nach(zustand, &daten, &neu, &mut a) {
        // Nichts angelegt: Dann bleibt auch der Schalter, wie er war.
        if a.schreiber.as_ref().is_none_or(|s| !s.angelegt()) {
            let _ = da.map_or_else(|| platte::remove_file(&datei).map_err(am_ort(&datei)), |z| merke(&z));
            return Err(f);
        }
        a.problem = Some(f.to_string());
    }
    Ok(false)
}

#[tauri::command]
pub(crate) async fn kampagnentexte_stand(app: AppHandle) -> Result<Kampagnentextstand, Fehler> {
    nebenher(app, |_, z| textstand(z)).await
}

/// Danach liegt auch Geheimes offen auf der Platte. Deshalb braucht das
/// Einschalten noch einmal das Passwort.
#[tauri::command]
pub(crate) async fn kampagnentexte_schalten(app: AppHandle, id: String, an: bool, passwort: Option<String>) -> Result<(Kampagnentextstand, bool), Fehler> {
    nebenher(app, move |_, z| {
        if an && als_spielleitung(z)?.ist_geschuetzt() {
            crate::schutzbefehle::mit_passwort(z, passwort.as_deref().unwrap_or_default())?;
        }
        let eigene = schalte(z, &id, an)?;
        Ok((textstand(z)?, eigene))
    })
    .await
}

#[cfg(test)]
#[path = "sitzungs_tests.rs"]
pub(crate) mod tests;
