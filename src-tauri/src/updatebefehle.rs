//! Befehle für Updates: nachsehen, laden, einspielen.
//!
//! Die Regeln (welche Version neuer ist, Prüfsumme, Austausch der .exe)
//! stehen im Kern (`kern/src/update.rs`). Hier wird der Ablauf gesteuert:
//! beim Start nachsehen, vor dem Einspielen sichern, danach neu starten.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kaiserreich_kern::fehlerbericht::Quelle as Fehlerquelle;
use kaiserreich_kern::sicherung::Anlass;
use kaiserreich_kern::update::{self, Angebot, Version};
use kaiserreich_kern::{APP_VERSION, Fehler};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::berichtbefehle::halte_fest;
use crate::netz::{Github, adressen};
use crate::{Zustand, melde, sicherungsstand, sperre};

/// Was die Oberfläche über Updates weiß.
#[derive(Clone, Default, Serialize)]
pub(crate) struct Stand {
    /// Die Version, die gerade läuft.
    version: String,
    /// Ob die App beim Start selbst nachsieht.
    beim_start: bool,
    /// Wann zuletzt nachgesehen wurde, in dieser Sitzung.
    geprueft: Option<String>,
    /// Eine neuere Version, falls es eine gibt.
    angebot: Option<Angebot>,
    /// Warum das letzte Nachsehen nicht geklappt hat.
    fehler: Option<String>,
    prueft: bool,
    /// Wahr, solange ein Update geladen und eingespielt wird.
    laeuft: bool,
    /// Falsch, wenn sich diese Fassung der App nicht selbst austauschen kann.
    moeglich: bool,
    /// Wahr, wenn dieser Start der erste nach einem Update ist.
    eingespielt: bool,
    /// Die Patch-Notes der Version, die gerade läuft, falls sie über ein
    /// Update kam.
    neuigkeiten: Option<Neuigkeiten>,
}

/// Die Patch-Notes einer eingespielten Version. Sie werden beim Update
/// gemerkt, damit die App sie danach auch ohne Internet zeigen kann.
#[derive(Clone, Default, Serialize, serde::Deserialize)]
pub(crate) struct Neuigkeiten {
    version: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    notizen: String,
    #[serde(default)]
    veroeffentlicht: Option<String>,
    /// Welche Version das Update eingespielt hat (0.4.3). Fehlt sie, war es
    /// eine App vor 0.4.3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    von: Option<String>,
}

fn neuigkeitendatei(zustand: &Zustand) -> Option<PathBuf> {
    zustand.datenordner_offen().ok().map(|d| d.wurzel.join(".app").join("neuigkeiten.json"))
}

/// Merkt sich die Patch-Notes der Version, die gleich eingespielt wird.
fn merke_neuigkeiten(zustand: &Zustand, angebot: &Angebot) {
    let Some(datei) = neuigkeitendatei(zustand) else { return };
    let neu = Neuigkeiten { version: angebot.version.clone(), name: angebot.name.clone(), notizen: angebot.notizen.clone(), veroeffentlicht: angebot.veroeffentlicht.clone(), von: Some(APP_VERSION.to_string()) };
    if let (Some(ordner), Ok(text)) = (datei.parent(), serde_json::to_string_pretty(&neu)) {
        let _ = kaiserreich_kern::platte::create_dir_all(ordner);
        let _ = kaiserreich_kern::platte::write(&datei, text);
    }
}

/// Die Patch-Notes dieser Version, fest in der App (Schritt 14). Ältere Apps
/// merkten sich vom Release-Text nur die ersten 6.000 Zeichen; nach dem
/// Update zeigt die App darum ihre eigene, vollständige Fassung. Zu jeder
/// Version muss `docs/patchnotes/<Version>.md` bestehen, sonst baut sie nicht.
const EIGENE_NOTIZEN: &str = include_str!(concat!("../../docs/patchnotes/", env!("CARGO_PKG_VERSION"), ".md"));

/// Frühere Patch-Notes, die neueste zuerst. Nicht jede Version wird
/// veröffentlicht (E-155); wer mehrere überspringt, sieht nach dem Update
/// alle. Jede neue Version trägt hier ihre Vorgängerin ein, ein Test achtet darauf.
const FRUEHERE_NOTIZEN: &[(&str, &str)] = &[("0.6.28", include_str!("../../docs/patchnotes/0.6.28.md")), ("0.6.27", include_str!("../../docs/patchnotes/0.6.27.md")), ("0.6.26", include_str!("../../docs/patchnotes/0.6.26.md")), ("0.6.25", include_str!("../../docs/patchnotes/0.6.25.md")), ("0.6.24", include_str!("../../docs/patchnotes/0.6.24.md")), ("0.6.23", include_str!("../../docs/patchnotes/0.6.23.md")), ("0.6.22", include_str!("../../docs/patchnotes/0.6.22.md")), ("0.6.21", include_str!("../../docs/patchnotes/0.6.21.md")), ("0.6.20", include_str!("../../docs/patchnotes/0.6.20.md")), ("0.6.19", include_str!("../../docs/patchnotes/0.6.19.md")), ("0.6.18", include_str!("../../docs/patchnotes/0.6.18.md")), ("0.6.17", include_str!("../../docs/patchnotes/0.6.17.md")), ("0.6.16", include_str!("../../docs/patchnotes/0.6.16.md")), ("0.6.15", include_str!("../../docs/patchnotes/0.6.15.md")), ("0.6.14", include_str!("../../docs/patchnotes/0.6.14.md")), ("0.6.13", include_str!("../../docs/patchnotes/0.6.13.md")), ("0.6.12", include_str!("../../docs/patchnotes/0.6.12.md")), ("0.6.11", include_str!("../../docs/patchnotes/0.6.11.md")), ("0.6.10", include_str!("../../docs/patchnotes/0.6.10.md")), ("0.6.9", include_str!("../../docs/patchnotes/0.6.9.md")), ("0.6.8", include_str!("../../docs/patchnotes/0.6.8.md")), ("0.6.7", include_str!("../../docs/patchnotes/0.6.7.md")), ("0.6.6", include_str!("../../docs/patchnotes/0.6.6.md")), ("0.6.5", include_str!("../../docs/patchnotes/0.6.5.md")), ("0.6.4", include_str!("../../docs/patchnotes/0.6.4.md")), ("0.6.3", include_str!("../../docs/patchnotes/0.6.3.md")), ("0.6.2", include_str!("../../docs/patchnotes/0.6.2.md")), ("0.6.1", include_str!("../../docs/patchnotes/0.6.1.md")), ("0.6.0", include_str!("../../docs/patchnotes/0.6.0.md")), ("0.5.9", include_str!("../../docs/patchnotes/0.5.9.md")), ("0.5.8", include_str!("../../docs/patchnotes/0.5.8.md")), ("0.5.7", include_str!("../../docs/patchnotes/0.5.7.md")), ("0.5.6", include_str!("../../docs/patchnotes/0.5.6.md")), ("0.5.5", include_str!("../../docs/patchnotes/0.5.5.md")), ("0.5.4", include_str!("../../docs/patchnotes/0.5.4.md")), ("0.5.3", include_str!("../../docs/patchnotes/0.5.3.md")), ("0.5.2", include_str!("../../docs/patchnotes/0.5.2.md")), ("0.5.1", include_str!("../../docs/patchnotes/0.5.1.md")), ("0.5.0", include_str!("../../docs/patchnotes/0.5.0.md")), ("0.4.9", include_str!("../../docs/patchnotes/0.4.9.md")), ("0.4.8", include_str!("../../docs/patchnotes/0.4.8.md")), ("0.4.7", include_str!("../../docs/patchnotes/0.4.7.md")), ("0.4.6", include_str!("../../docs/patchnotes/0.4.6.md")), ("0.4.5", include_str!("../../docs/patchnotes/0.4.5.md")), ("0.4.4", include_str!("../../docs/patchnotes/0.4.4.md")), ("0.4.3", include_str!("../../docs/patchnotes/0.4.3.md")), ("0.4.2", include_str!("../../docs/patchnotes/0.4.2.md")), ("0.4.1", include_str!("../../docs/patchnotes/0.4.1.md")), ("0.4.0", include_str!("../../docs/patchnotes/0.4.0.md")), ("0.3.1", include_str!("../../docs/patchnotes/0.3.1.md")), ("0.3.0", include_str!("../../docs/patchnotes/0.3.0.md")), ("0.2.0", include_str!("../../docs/patchnotes/0.2.0.md")), ("0.1.0", include_str!("../../docs/patchnotes/0.1.0.md"))];

/// Die letzte veröffentlichte Version, die beim Update noch nicht notierte,
/// woher es kam.
const OHNE_HERKUNFT: &str = "0.4.1";

/// Der eigene Text, dahinter die Notizen aller Versionen nach `von`.
fn mit_uebersprungenen(eigene_version: &str, eigene: &str, fruehere: &[(&str, &str)], von: &str) -> String {
    let Some(von) = Version::lies(von) else { return eigene.to_string() };
    let dazu: Vec<_> = fruehere.iter().filter(|(v, _)| Version::lies(v).is_some_and(|v| v > von)).collect();
    if dazu.is_empty() || eigene.trim().is_empty() {
        return eigene.to_string();
    }
    let mut text = format!("# Version {eigene_version}\n\n{}", eigene.trim());
    for (v, notizen) in dazu {
        text.push_str(&format!("\n\n# Version {v}\n\n{}", notizen.trim()));
    }
    text
}

/// Die gemerkten Patch-Notes, sofern sie zur laufenden Version gehören.
fn lies_neuigkeiten(zustand: &Zustand) -> Option<Neuigkeiten> {
    let text = std::fs::read_to_string(neuigkeitendatei(zustand)?).ok()?;
    let neu: Neuigkeiten = serde_json::from_str(&text).ok()?;
    let von = neu.von.clone().unwrap_or_else(|| OHNE_HERKUNFT.to_string());
    vollstaendig(neu, &mit_uebersprungenen(APP_VERSION, EIGENE_NOTIZEN, FRUEHERE_NOTIZEN, &von))
}

/// Gehören die gemerkten Notizen zu dieser Version, gilt der eigene Text.
fn vollstaendig(mut neu: Neuigkeiten, eigene: &str) -> Option<Neuigkeiten> {
    if neu.version != APP_VERSION {
        return None;
    }
    let eigene = eigene.replace('\r', "");
    if !eigene.trim().is_empty() {
        neu.notizen = eigene.trim().to_string();
    }
    (!neu.notizen.trim().is_empty()).then_some(neu)
}

/// Die Neuerungen der laufenden App-Version, auch für Spieler: Sie stehen
/// in „Neu für dich“ (Schritt 12d). `None`, wenn diese Version nicht über ein
/// Update kam.
#[tauri::command]
pub(crate) fn app_versionsnotizen(zustand: State<'_, Zustand>) -> Option<Neuigkeiten> {
    lies_neuigkeiten(&zustand)
}

/// Eine Version mit ihren Patch-Notes.
#[derive(Serialize)]
pub(crate) struct Versionstext {
    version: String,
    notizen: String,
}

/// Die Patch-Notes aller Versionen, die laufende zuerst (0.6.29). Sie stecken
/// in der App und brauchen kein Internet.
fn alle_notizen() -> Vec<Versionstext> {
    let laufend = APP_VERSION.split('-').next().unwrap_or(APP_VERSION);
    std::iter::once(&(laufend, EIGENE_NOTIZEN))
        .chain(FRUEHERE_NOTIZEN)
        .map(|(v, n)| Versionstext { version: v.to_string(), notizen: n.replace('\r', "").trim().to_string() })
        .collect()
}

#[tauri::command]
pub(crate) fn app_patchnotes() -> Vec<Versionstext> {
    alle_notizen()
}

/// Fortschritt beim Einspielen.
#[derive(Clone, Default, Serialize)]
struct Lauf {
    /// `sicherung`, `laden` oder `austausch`.
    phase: &'static str,
    fertig: u64,
    gesamt: u64,
    laeuft: bool,
    fehler: Option<String>,
    abgebrochen: bool,
}

fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

fn stand(zustand: &Zustand) -> Stand {
    let mut stand = sperre(&zustand.update).clone();
    stand.version = APP_VERSION.to_string();
    stand.beim_start = zustand.datenordner_offen().and_then(|d| d.lies_einstellungen()).map(|e| e.updates.beim_start).unwrap_or(true);
    stand.laeuft = zustand.update_laeuft.load(Ordering::Relaxed);
    // Die Entwicklerfassung tauscht sich nicht selbst aus.
    stand.moeglich = !cfg!(debug_assertions) && exe().is_some();
    stand.neuigkeiten = lies_neuigkeiten(zustand);
    stand
}

fn melde_stand(app: &AppHandle, zustand: &Zustand) -> Stand {
    let stand = stand(zustand);
    melde(app, "update", "app", stand.clone());
    stand
}

/// Räumt beim Start die Reste eines Updates weg und merkt sich, ob gerade
/// eines eingespielt wurde. Die vorherige .exe lässt sich erst löschen,
/// wenn die alte App ganz beendet ist; deshalb wird es ein paar Mal versucht.
pub(crate) fn raeume_beim_start_auf(zustand: &Zustand) {
    let Some(exe) = exe() else { return };
    if !update::altplatz(&exe).is_file() {
        update::raeume_auf(&exe);
        return;
    }
    sperre(&zustand.update).eingespielt = true;
    std::thread::spawn(move || {
        for _ in 0..40 {
            if update::raeume_auf(&exe) || !update::altplatz(&exe).exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

/// Fragt GitHub nach der neuesten Version und hält das Ergebnis fest.
fn pruefe(app: &AppHandle, zustand: &Zustand) -> Stand {
    {
        let mut merk = sperre(&zustand.update);
        if merk.prueft {
            drop(merk);
            return stand(zustand);
        }
        merk.prueft = true;
    }
    melde_stand(app, zustand);
    let woher = adressen();
    let ergebnis = update::suche(&Github::neu(&woher), APP_VERSION, &woher.dateien);
    {
        let mut merk = sperre(&zustand.update);
        merk.prueft = false;
        merk.geprueft = Some(kaiserreich_kern::nutzung::jetzt().to_string());
        match ergebnis {
            Ok(angebot) => {
                merk.angebot = angebot;
                merk.fehler = None;
            }
            Err(fehler) => {
                // Kein Netz ist kein Fehler der App und kommt nicht in den Bericht.
                if !matches!(fehler, Fehler::Netz { .. }) {
                    halte_fest(zustand, Fehlerquelle::Kern, "Die Suche nach einem Update hat nicht geklappt.", &fehler.to_string());
                }
                merk.fehler = Some(fehler.to_string());
            }
        }
    }
    melde_stand(app, zustand)
}

/// Sieht beim Start nach einer neueren Version, falls das eingeschaltet ist.
pub(crate) fn pruefe_beim_start(app: &AppHandle) {
    if crate::testversion::AN {
        return;
    }
    let griff = app.clone();
    std::thread::spawn(move || {
        let zustand = griff.state::<Zustand>();
        let an = zustand.datenordner_offen().and_then(|d| d.lies_einstellungen()).map(|e| e.updates.beim_start).unwrap_or(true);
        if an {
            pruefe(&griff, &zustand);
        }
    });
}

#[tauri::command]
pub(crate) fn update_stand(zustand: State<'_, Zustand>) -> Stand {
    stand(&zustand)
}

/// „Jetzt nach Updates suchen“.
#[tauri::command]
pub(crate) async fn update_pruefen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Stand, Fehler> {
    if crate::testversion::AN {
        return Err(Fehler::Testwelt("Die Testversion sucht nicht nach Updates. Eine neue legt Claude in ihren Ordner.".into()));
    }
    Ok(pruefe(&app, &zustand))
}

/// Schaltet die Suche beim Start ein oder aus.
#[tauri::command]
pub(crate) fn update_einstellen(app: AppHandle, zustand: State<'_, Zustand>, beim_start: bool) -> Result<Stand, Fehler> {
    zustand.aendere(|e| e.updates.beim_start = beim_start)?;
    Ok(melde_stand(&app, &zustand))
}

/// Die einzelnen Schritte eines Updates. Liefert die Adresse der .exe, die
/// danach zu starten ist.
fn spiele_ein(app: &AppHandle, zustand: &Zustand, angebot: &Angebot) -> Result<PathBuf, Fehler> {
    let exe = exe().ok_or_else(|| Fehler::Update { grund: "Die App findet ihre eigene Datei nicht.".into() })?;
    let schritt = |phase: &'static str, fertig: u64, gesamt: u64| melde(app, "updatelauf", "app", Lauf { phase, fertig, gesamt, laeuft: true, ..Default::default() });

    // Vor jedem Update wird gesichert. Klappt das nicht, gibt es kein Update.
    schritt("sicherung", 0, 0);
    match crate::sichere(zustand, Anlass::Update) {
        Ok(_) | Err(Fehler::KeinDatenort) => {}
        Err(fehler) => return Err(Fehler::Update { grund: format!("Die Sicherung davor hat nicht geklappt, deshalb wurde nichts verändert. {fehler}") }),
    }
    if let Ok(stand) = sicherungsstand(zustand) {
        melde(app, "sicherung", "app", stand);
    }
    if zustand.update_abbruch.load(Ordering::Relaxed) {
        return Err(Fehler::Abgebrochen);
    }

    let woher = adressen();
    let mut zuletzt = Instant::now() - Duration::from_secs(1);
    let neu = update::lade(&Github::neu(&woher), angebot, &exe, &zustand.update_abbruch, &mut |fertig, gesamt| {
        if fertig == gesamt || zuletzt.elapsed() >= Duration::from_millis(150) {
            zuletzt = Instant::now();
            schritt("laden", fertig, gesamt);
        }
    })?;

    schritt("austausch", 0, 0);
    merke_neuigkeiten(zustand, angebot);
    update::tausche(&exe, &neu).inspect_err(|_| {
        let _ = kaiserreich_kern::platte::remove_file(&neu);
    })?;
    Ok(exe)
}

/// Lädt die angebotene Version, spielt sie ein und startet die App neu. Der
/// Befehl kehrt sofort zurück; der Fortschritt kommt über „updatelauf“.
#[tauri::command]
pub(crate) async fn update_einspielen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<(), Fehler> {
    // Das geht auch gesperrt (0.4.8): Verlangt die Spielleitung eine neuere
    // Version, kommt ein Spieler sonst nie an der Anmeldung vorbei. Geladen
    // wird nur die geprüfte .exe, und die Sicherung davor nimmt die Daten so,
    // wie sie auf der Platte liegen.
    if cfg!(debug_assertions) {
        return Err(Fehler::Update { grund: "Die Entwicklerfassung tauscht sich nicht selbst aus.".into() });
    }
    let angebot = sperre(&zustand.update).angebot.clone().ok_or_else(|| Fehler::Update { grund: "Es liegt keine neuere Version vor.".into() })?;
    if zustand.export_laeuft.load(Ordering::Relaxed) {
        return Err(Fehler::ExportLaeuft);
    }
    if zustand.einspielen_laeuft.load(Ordering::Relaxed) {
        return Err(Fehler::EinspielenLaeuft);
    }
    if zustand.update_laeuft.swap(true, Ordering::Relaxed) {
        return Err(Fehler::UpdateLaeuft);
    }
    zustand.update_abbruch.store(false, Ordering::Relaxed);
    melde_stand(&app, &zustand);

    let griff = app.clone();
    std::thread::spawn(move || {
        let zustand = griff.state::<Zustand>();
        let ergebnis = spiele_ein(&griff, &zustand, &angebot);
        match ergebnis {
            Ok(exe) => {
                melde(&griff, "updatelauf", "app", Lauf { phase: "austausch", laeuft: true, fertig: 1, gesamt: 1, ..Default::default() });
                crate::starte_neu(&griff, &exe);
            }
            Err(fehler) => {
                zustand.update_laeuft.store(false, Ordering::Relaxed);
                let ende = if matches!(fehler, Fehler::Abgebrochen) {
                    Lauf { abgebrochen: true, ..Default::default() }
                } else {
                    halte_fest(&zustand, Fehlerquelle::Kern, &format!("Das Update auf Version {} hat nicht geklappt.", angebot.version), &fehler.to_string());
                    Lauf { fehler: Some(fehler.to_string()), ..Default::default() }
                };
                melde(&griff, "updatelauf", "app", ende);
                melde_stand(&griff, &zustand);
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub(crate) fn update_abbrechen(zustand: State<'_, Zustand>) {
    zustand.update_abbruch.store(true, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gemerkt(version: &str, notizen: &str) -> Neuigkeiten {
        Neuigkeiten { version: version.into(), name: format!("Version {version}"), notizen: notizen.into(), veroeffentlicht: None, von: None }
    }

    #[test]
    fn nach_dem_update_gilt_der_volle_eigene_text() {
        let abgeschnitten = gemerkt(APP_VERSION, "## Neu\n- Erster Punkt");
        let voll = vollstaendig(abgeschnitten, "## Neu\r\n- Erster Punkt\r\n- Zweiter Punkt\r\n").expect("gehört zu dieser Version");
        assert_eq!(voll.notizen, "## Neu\n- Erster Punkt\n- Zweiter Punkt");
        assert!(vollstaendig(gemerkt("0.0.1", "alt"), "neu").is_none(), "fremde Version");
        assert_eq!(vollstaendig(gemerkt(APP_VERSION, "vom Release"), "").unwrap().notizen, "vom Release");
    }

    #[test]
    fn uebersprungene_versionen_stehen_mit_dabei() {
        let fruehere = [("0.4.4", "## Neu\n- vier"), ("0.4.3", "## Neu\n- drei"), ("0.4.2", "## Neu\n- zwei")];
        let text = mit_uebersprungenen("0.4.5", "## Neu\n- fünf", &fruehere, "0.4.2");
        assert_eq!(text, "# Version 0.4.5\n\n## Neu\n- fünf\n\n# Version 0.4.4\n\n## Neu\n- vier\n\n# Version 0.4.3\n\n## Neu\n- drei");
        assert_eq!(mit_uebersprungenen("0.4.5", "eigene", &fruehere, "0.4.4"), "eigene", "nichts übersprungen, keine Überschrift");
        assert_eq!(mit_uebersprungenen("0.4.5", "eigene", &fruehere, "Unsinn"), "eigene");
    }

    /// Jede Datei muss eingetragen sein, sonst fehlt sie Spielern,
    /// die Versionen überspringen.
    #[test]
    fn alle_frueheren_notizen_sind_eingetragen() {
        let ordner = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/patchnotes");
        let eigene = Version::lies(APP_VERSION.split('-').next().unwrap()).unwrap();
        let mut soll: Vec<Version> = std::fs::read_dir(ordner)
            .unwrap()
            .filter_map(|d| Version::lies(d.unwrap().path().file_stem()?.to_str()?))
            .filter(|v| *v < eigene)
            .collect();
        soll.sort_by(|a, b| b.cmp(a));
        let ist: Vec<Version> = FRUEHERE_NOTIZEN.iter().map(|(v, _)| Version::lies(v).unwrap()).filter(|v| *v < eigene).collect();
        assert_eq!(ist, soll);
        // Die Seite „Patch-Notes“: die laufende zuerst, keine Testversion, keine leer.
        let alle = alle_notizen();
        assert_eq!(alle.len(), ist.len() + 1);
        assert!(alle[0].notizen == EIGENE_NOTIZEN.replace('\r', "").trim() && alle.last().unwrap().version == "0.1.0");
        assert!(alle.iter().all(|v| !v.version.contains("test") && !v.notizen.is_empty()));
    }

    #[test]
    fn die_eingebauten_notizen_passen_zur_version() {
        assert!(EIGENE_NOTIZEN.contains("## Neu"));
        assert!(!EIGENE_NOTIZEN.contains("<!--"), "Die App zeigt HTML als Text.");
    }
}
