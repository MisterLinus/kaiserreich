//! Befehle für den Fehlerbericht und die Nutzungszeit. Beides bleibt auf
//! diesem Gerät. Die Regeln stehen im Kern (`kern/src/fehlerbericht.rs` und
//! `kern/src/nutzung.rs`).

use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::fehlerbericht::{Eintrag, Quelle, ist_ohne_inhalt};
use kaiserreich_kern::nutzung::{self, Sitzungszeit};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::{Zustand, melde, sperre};

// ---------- Fehlerbericht ----------

/// So viele Meldungen nimmt die App je Start aus der Oberfläche an. Schützt
/// davor, dass ein Fehler in einer Schleife die Platte beschäftigt.
const MELDUNGEN_JE_START: u32 = 200;

/// Der Datenordner, wie ihn die Absturzmeldung kennt. Sie läuft außerhalb
/// des gewöhnlichen Zustands, deshalb steht er hier eigens.
static ABSTURZ_ORT: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Wer in einem Test den Ort für Abstürze setzt, hält das hier.
#[cfg(test)]
pub(crate) static ABSTURZPROBE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Merkt sich, wohin ein Absturz zu schreiben ist.
pub(crate) fn merke_ort(ort: Option<PathBuf>) {
    *ABSTURZ_ORT.write().unwrap_or_else(|e| e.into_inner()) = ort;
}

/// Sorgt dafür, dass ein Absturz im Fehlerbericht landet, bevor die App endet.
pub(crate) fn richte_absturzmeldung_ein() {
    let bisher = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let ort = ABSTURZ_ORT.read().map(|o| o.clone()).unwrap_or(None);
        let wo = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        // Hier zitiert Rust, woran es gerade war. Dann zählt nur die Stelle.
        if ist_ohne_inhalt() {
            if let Some(ort) = ort {
                Datenordner::neu(ort).fehlerbericht().melde(Quelle::Absturz, "Ein Auftrag an die KI ist abgestürzt.", &format!("Stelle: {wo}"));
            }
            return;
        }
        if let Some(ort) = ort {
            let was = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
            let faden = std::thread::current().name().unwrap_or("ohne Namen").to_string();
            Datenordner::neu(ort).fehlerbericht().melde(Quelle::Absturz, &format!("Die App ist abgestürzt: {was}"), &format!("Stelle: {wo}\nFaden: {faden}"));
        }
        bisher(info);
    }));
}

/// Die App, damit ein festgehaltener Fehler gleich alle Fenster erreicht.
static APP: OnceLock<AppHandle> = OnceLock::new();

/// Merkt sich die App für die Meldung neuer Fehler.
pub(crate) fn merke_app(app: &AppHandle) {
    let _ = APP.set(app.clone());
}

/// Hält einen Fehler aus Kern oder Hülle fest. Geht auch gesperrt. Die
/// Fenster erfahren davon und können unten rechts darauf hinweisen.
pub(crate) fn halte_fest(zustand: &Zustand, quelle: Quelle, meldung: &str, details: &str) {
    if let Ok(daten) = zustand.datenordner_offen() {
        daten.fehlerbericht().melde(quelle, meldung, details);
        if let Some(app) = APP.get() {
            melde(app, "fehlerbericht", "app", ());
        }
    }
}

#[derive(Serialize)]
pub(crate) struct Berichtstand {
    eintraege: Vec<Eintrag>,
    /// Wo die Datei des Berichts liegt.
    datei: String,
    /// Abstürze, seit der Bericht zuletzt angesehen wurde.
    neue_abstuerze: usize,
    /// Bis wann der Bericht zuvor angesehen war. Neuere Einträge sind neu.
    gesehen_bis: Option<String>,
}

fn berichtstand(zustand: &Zustand) -> Result<Berichtstand, Fehler> {
    let bericht = zustand.datenordner_offen()?.fehlerbericht();
    Ok(Berichtstand {
        eintraege: bericht.lies(),
        datei: bericht.datei().to_string_lossy().into_owned(),
        neue_abstuerze: bericht.neue_abstuerze(),
        gesehen_bis: bericht.gesehen_bis().map(|z| z.to_string()),
    })
}

#[tauri::command]
pub(crate) fn fehlerbericht(zustand: State<'_, Zustand>) -> Result<Berichtstand, Fehler> {
    berichtstand(&zustand)
}

/// Die Oberfläche meldet einen Fehler, den sie selbst bemerkt hat.
#[tauri::command]
pub(crate) fn fehler_melden(app: AppHandle, zustand: State<'_, Zustand>, meldung: String, details: Option<String>) {
    if zustand.fehler_gemeldet.fetch_add(1, Ordering::Relaxed) >= MELDUNGEN_JE_START {
        return;
    }
    halte_fest(&zustand, Quelle::Oberflaeche, &meldung, details.as_deref().unwrap_or_default());
    melde(&app, "fehlerbericht", "app", ());
}

/// Merkt sich, dass der Bericht angesehen wurde. Der Stand nennt noch, bis
/// wann er zuvor angesehen war, damit Neues markiert bleibt.
#[tauri::command]
pub(crate) fn fehlerbericht_gesehen(zustand: State<'_, Zustand>) -> Result<Berichtstand, Fehler> {
    let vorher = berichtstand(&zustand)?;
    zustand.datenordner_offen()?.fehlerbericht().merke_gesehen();
    Ok(Berichtstand { neue_abstuerze: 0, ..vorher })
}

#[tauri::command]
pub(crate) fn fehlerbericht_leeren(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Berichtstand, Fehler> {
    zustand.datenordner()?.fehlerbericht().leere()?;
    melde(&app, "fehlerbericht", "app", ());
    berichtstand(&zustand)
}

/// Der ganze Bericht als Text, zum Kopieren.
#[tauri::command]
pub(crate) fn fehlerbericht_text(zustand: State<'_, Zustand>) -> Result<String, Fehler> {
    Ok(zustand.datenordner_offen()?.fehlerbericht().als_text())
}

/// Speichert den Bericht als Textdatei an einen Ort nach Wahl. Liefert den
/// Pfad, oder nichts, wenn der Nutzer abbricht.
#[tauri::command]
pub(crate) async fn fehlerbericht_speichern(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Option<String>, Fehler> {
    let bericht = zustand.datenordner_offen()?.fehlerbericht();
    let wahl = app.dialog().file().set_title("Fehlerbericht speichern").set_file_name("Kaiserreich-Fehlerbericht.txt").add_filter("Text", &["txt"]).blocking_save_file();
    let Some(ziel) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    bericht.speichere_als(&ziel)?;
    Ok(Some(ziel.to_string_lossy().into_owned()))
}

// ---------- Nutzungszeit ----------

/// So oft wird die Nutzungszeit fortgeschrieben.
const TAKT: Duration = Duration::from_secs(60);

/// Zählt die Zeit seit dem letzten Mal dazu. Der Arbeitsbereich ist der des
/// Fensters, das zuletzt vorn war.
pub(crate) fn zaehle_nutzung(zustand: &Zustand) {
    let sekunden = {
        let mut uhr = sperre(&zustand.nutzung_uhr);
        let vergangen = uhr.elapsed();
        // War der PC zwischendurch im Ruhezustand, zählt die Zeit dazwischen nicht.
        if vergangen > TAKT * 3 {
            *uhr = Instant::now();
            TAKT.as_secs()
        } else {
            let sekunden = vergangen.as_secs();
            *uhr += Duration::from_secs(sekunden);
            sekunden
        }
    };
    if sekunden == 0 {
        return;
    }
    let vorn = sperre(&zustand.reihenfolge).first().cloned().unwrap_or_else(|| crate::HAUPTFENSTER.to_string());
    let bereich = sperre(&zustand.nutzung_bereiche).get(&vorn).cloned();
    if let Ok(daten) = zustand.datenordner_offen() {
        let jetzt = nutzung::jetzt();
        if let Err(fehler) = daten.zaehle_nutzung(zustand.sitzungsbeginn, &nutzung::tag_von(jetzt), sekunden, bereich.as_deref()) {
            halte_fest(zustand, Quelle::Kern, "Die Nutzungszeit ließ sich nicht speichern.", &fehler.to_string());
        }
    }
}

/// Schreibt die Nutzungszeit nebenher fort, solange die App läuft.
pub(crate) fn miss_nutzung(app: &AppHandle) {
    let griff = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(TAKT);
            let zustand = griff.state::<Zustand>();
            if zustand.endet.load(Ordering::Relaxed) {
                return;
            }
            zaehle_nutzung(&zustand);
        }
    });
}

/// Ein Fenster meldet, welcher Arbeitsbereich in ihm gerade vorn ist.
#[tauri::command]
pub(crate) fn nutzung_bereich_setzen(fenster: WebviewWindow, zustand: State<'_, Zustand>, id: Option<String>) {
    // Erst abrechnen, was bis eben galt.
    zaehle_nutzung(&zustand);
    let mut bereiche = sperre(&zustand.nutzung_bereiche);
    match id.filter(|id| !id.is_empty() && id.len() <= 64) {
        Some(id) => bereiche.insert(fenster.label().to_string(), id),
        None => bereiche.remove(fenster.label()),
    };
}

#[derive(Serialize)]
struct Tageszeit {
    tag: String,
    sekunden: u64,
}

#[derive(Serialize)]
struct Bereichszeit {
    id: String,
    /// Fehlt, wenn es den Arbeitsbereich nicht mehr gibt.
    name: Option<String>,
    sekunden: u64,
}

#[derive(Serialize)]
pub(crate) struct Nutzungsstand {
    gesamt: u64,
    heute: u64,
    /// Seit dem Start der App.
    sitzung: u64,
    /// Der erste Tag, für den etwas gezählt ist.
    seit: Option<String>,
    /// Die letzten Tage mit Nutzung, der neueste zuerst.
    tage: Vec<Tageszeit>,
    bereiche: Vec<Bereichszeit>,
    /// Die letzten Sitzungen, die neueste zuerst.
    sitzungen: Vec<Sitzungszeit>,
}

#[tauri::command]
pub(crate) fn nutzung(zustand: State<'_, Zustand>) -> Result<Nutzungsstand, Fehler> {
    let daten = zustand.datenordner()?;
    zaehle_nutzung(&zustand);
    let n = daten.lies_nutzung()?;
    let namen: std::collections::HashMap<String, String> = daten.arbeitsbereiche().unwrap_or_default().into_iter().filter_map(|e| e.ergebnis.ok()).map(|b| (b.angaben.id.to_string(), b.angaben.name)).collect();
    let mut bereiche: Vec<Bereichszeit> = n.bereiche.iter().map(|(id, sekunden)| Bereichszeit { name: namen.get(id).cloned(), id: id.clone(), sekunden: *sekunden }).collect();
    bereiche.sort_by(|a, b| b.sekunden.cmp(&a.sekunden));
    Ok(Nutzungsstand {
        gesamt: n.gesamt_sekunden,
        heute: n.sekunden_am(&nutzung::tag_von(nutzung::jetzt())),
        sitzung: n.sekunden_der_sitzung(zustand.sitzungsbeginn),
        seit: n.tage.keys().next().cloned(),
        tage: n.tage.iter().rev().take(14).map(|(tag, sekunden)| Tageszeit { tag: tag.clone(), sekunden: *sekunden }).collect(),
        bereiche,
        sitzungen: n.sitzungen.iter().rev().take(10).cloned().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaiserreich_kern::fehlerbericht::ohne_inhalt;

    #[test]
    fn absturz_mit_weltinhalt_nennt_nur_die_stelle() {
        let _allein = sperre(&ABSTURZPROBE);
        let tmp = tempfile::tempdir().unwrap();
        merke_ort(Some(tmp.path().into()));
        richte_absturzmeldung_ein();
        // Rust zitiert hier, was im Fehler steckt.
        let absatz = "Süßwäldchen birgt das Quarzgeheimnis.";
        let stuerze = move || Err::<(), _>(absatz).unwrap();
        assert!(std::thread::spawn(move || ohne_inhalt(stuerze)).join().is_err());
        let bericht = Datenordner::neu(tmp.path()).fehlerbericht();
        let datei = std::fs::read_to_string(bericht.datei()).unwrap();
        let eintrag = bericht.lies().into_iter().find(|e| e.meldung == "Ein Auftrag an die KI ist abgestürzt.").unwrap();
        // Die Gegenprobe: Ohne den Schutz stünde der Absatz da.
        assert!(std::thread::spawn(stuerze).join().is_err());
        let ungeschuetzt = std::fs::read_to_string(bericht.datei()).unwrap();
        merke_ort(None);
        drop(std::panic::take_hook());

        assert!(!datei.contains("Quarzgeheimnis") && !datei.contains("Süßw"), "{datei}");
        let stelle = eintrag.details.strip_prefix("Stelle: ").unwrap();
        assert!(stelle.contains("berichtbefehle.rs:") && stelle.rsplit(':').next().unwrap().parse::<u32>().is_ok(), "{stelle}");
        assert!(ungeschuetzt.contains("Quarzgeheimnis"), "{ungeschuetzt}");
    }
}
