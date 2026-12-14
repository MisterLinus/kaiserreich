//! Fensterhülle von Kaiserreich.
//!
//! Diese Schicht bleibt bewusst dünn: Sie öffnet das Fenster und reicht
//! Anfragen der Oberfläche an den Kern weiter. Fachlogik gehört in `kern`.
//!
//! Hinweis zu Rechten: Bis der Admin-Schutz eingebaut ist (Schritt 8), gilt
//! jede Anfrage aus dem Fenster als Anfrage der Spielleitung.

use kaiserreich_kern::datenordner::{Art, Datenordner, Datenort, Eintrag, Ortsart, Umgebung, bestimme_datenort};
use kaiserreich_kern::einstellungen::{Aussehen, Design, Einstellungen, Fenster, Fenstermodus, Tastenkuerzel};
use kaiserreich_kern::hauptmenue::{Hauptmenue, Medienart, Sitzung, seite_gueltig};
use kaiserreich_kern::{AppInfo, Fehler};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// Name des Hauptfensters. Gelöste Fenster heißen `fenster-1`, `fenster-2` …
const HAUPTFENSTER: &str = "main";

/// Schalter für den eingebauten Browser. Die ersten sind die üblichen von
/// Tauri; der letzte erlaubt, dass die Menümusik ohne Klick beginnt. Alle
/// Fenster müssen dieselben Schalter haben. Dieselbe Zeile steht in
/// tauri.conf.json für das Hauptfenster.
const BROWSER_SCHALTER: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

struct Zustand {
    ort: Option<Datenort>,
    /// Verhindert, dass zwei Fenster die Einstellungen gleichzeitig schreiben.
    schreibsperre: Mutex<()>,
    /// Welche Seite ein gelöstes Fenster beim Öffnen zeigt.
    geloest: Mutex<HashMap<String, String>>,
    zaehler: AtomicU32,
    /// Darstellung des Hauptfensters und wann sie zuletzt gewechselt wurde.
    /// Gilt erst, sobald das Fenster geladen ist (siehe `bedienung`).
    modus: Mutex<(Fenstermodus, Instant)>,
}

impl Zustand {
    fn datenordner(&self) -> Result<Datenordner, Fehler> {
        let ort = self.ort.as_ref().ok_or(Fehler::KeinDatenort)?;
        Ok(Datenordner::neu(&ort.pfad))
    }

    fn merke_modus(&self, modus: Fenstermodus) {
        *self.modus.lock().unwrap_or_else(|e| e.into_inner()) = (modus, Instant::now());
    }

    /// Liest die Einstellungen, ändert sie und speichert sie wieder. Ist die
    /// Datei unlesbar oder zu neu, wird sie nicht überschrieben.
    fn aendere(&self, aenderung: impl FnOnce(&mut Einstellungen)) -> Result<Einstellungen, Fehler> {
        let daten = self.datenordner()?;
        let _sperre = self.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
        let mut einstellungen = daten.lies_einstellungen()?;
        aenderung(&mut einstellungen);
        daten.speichere_einstellungen(&einstellungen)?;
        Ok(einstellungen.bereinigt())
    }
}

/// Nachricht an alle Fenster, damit sie auf demselben Stand bleiben.
/// `von` nennt das Fenster, das die Änderung ausgelöst hat.
#[derive(Clone, Serialize)]
struct Nachricht<T: Serialize + Clone> {
    von: String,
    inhalt: T,
}

fn melde<T: Serialize + Clone>(app: &AppHandle, ereignis: &str, von: &str, inhalt: T) {
    let _ = app.emit(ereignis, Nachricht { von: von.to_string(), inhalt });
}

/// Ein Arbeitsbereich, wie ihn die Oberfläche in der Liste zeigt.
#[derive(Serialize)]
struct ArbeitsbereichZeile {
    id: Option<String>,
    name: String,
    art: Option<Art>,
    ordner: String,
    /// Gesetzt, wenn der Bereich beschädigt oder zu neu für diese App ist.
    problem: Option<String>,
}

impl From<Eintrag> for ArbeitsbereichZeile {
    fn from(eintrag: Eintrag) -> Self {
        let ordnername = eintrag.ordner.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match eintrag.ergebnis {
            Ok(bereich) => Self {
                id: Some(bereich.angaben.id.to_string()),
                name: bereich.angaben.name,
                art: Some(bereich.angaben.art),
                ordner: ordnername,
                problem: None,
            },
            Err(fehler) => Self {
                id: None,
                name: ordnername.clone(),
                art: None,
                ordner: ordnername,
                problem: Some(fehler.to_string()),
            },
        }
    }
}

#[tauri::command]
fn app_info() -> AppInfo {
    kaiserreich_kern::app_info()
}

#[tauri::command]
fn datenort(zustand: State<'_, Zustand>) -> Result<Datenort, Fehler> {
    zustand.ort.clone().ok_or(Fehler::KeinDatenort)
}

#[tauri::command]
fn arbeitsbereiche(zustand: State<'_, Zustand>) -> Result<Vec<ArbeitsbereichZeile>, Fehler> {
    Ok(zustand.datenordner()?.arbeitsbereiche()?.into_iter().map(Into::into).collect())
}

#[tauri::command]
fn arbeitsbereich_anlegen(
    fenster: WebviewWindow,
    zustand: State<'_, Zustand>,
    name: String,
    art: Art,
) -> Result<ArbeitsbereichZeile, Fehler> {
    let bereich = zustand.datenordner()?.lege_arbeitsbereich_an(&name, art)?;
    melde(fenster.app_handle(), "arbeitsbereiche", fenster.label(), ());
    Ok(Eintrag { ordner: bereich.ordner.clone(), ergebnis: Ok(bereich) }.into())
}

/// Das Aussehen samt allem, was die Oberfläche zum Anzeigen braucht.
#[derive(Clone, Serialize)]
struct AussehenAntwort {
    aussehen: Aussehen,
    hintergrund_pfad: Option<String>,
    /// Gesetzt, wenn die Einstellungsdatei nicht lesbar war und Vorgaben gelten.
    warnung: Option<String>,
}

fn antwort(app: &AppHandle, daten: &Datenordner, aussehen: Aussehen, warnung: Option<String>) -> AussehenAntwort {
    let pfad = aussehen.hintergrund.as_deref().and_then(|name| daten.hintergrund_pfad(name));
    if pfad.is_some() {
        // Das Fenster darf nur Dateien aus dem Hintergrund-Ordner laden.
        let _ = app.asset_protocol_scope().allow_directory(daten.hintergrund_ordner(), false);
    }
    // Auch Windows erfährt das gewählte Design, etwa für Dialoge.
    let thema = match aussehen.design {
        Design::System => None,
        Design::Hell => Some(Theme::Light),
        Design::Dunkel => Some(Theme::Dark),
    };
    for fenster in app.webview_windows().values() {
        let _ = fenster.set_theme(thema);
    }
    AussehenAntwort { hintergrund_pfad: pfad.map(|p| p.to_string_lossy().into_owned()), aussehen, warnung }
}

#[tauri::command]
fn aussehen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<AussehenAntwort, Fehler> {
    let daten = zustand.datenordner()?;
    Ok(match daten.lies_einstellungen() {
        Ok(e) => antwort(&app, &daten, e.aussehen, None),
        Err(fehler) => antwort(&app, &daten, Aussehen::default(), Some(fehler.to_string())),
    })
}

/// Speichert das Aussehen. Ist die Einstellungsdatei unlesbar oder zu neu,
/// wird sie nicht überschrieben, sondern der Fehler gemeldet.
#[tauri::command]
fn aussehen_speichern(fenster: WebviewWindow, zustand: State<'_, Zustand>, aussehen: Aussehen) -> Result<AussehenAntwort, Fehler> {
    let app = fenster.app_handle();
    let einstellungen = zustand.aendere(|e| e.aussehen = aussehen)?;
    let neu = antwort(app, &zustand.datenordner()?, einstellungen.aussehen, None);
    melde(app, "aussehen", fenster.label(), neu.clone());
    Ok(neu)
}

/// Lässt den Nutzer ein Bild wählen, kopiert es in den Datenordner und
/// setzt es als Hintergrund. Die Oberfläche nennt dabei nie selbst Pfade.
#[tauri::command]
async fn hintergrund_waehlen(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> Result<Option<AussehenAntwort>, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    // Vorab prüfen, ob sich die Einstellungen überhaupt speichern ließen.
    daten.lies_einstellungen()?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Hintergrundbild wählen")
        .add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp"])
        .blocking_pick_file();
    let Some(quelle) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    let name = daten.uebernimm_hintergrund(&quelle)?;
    let einstellungen = zustand.aendere(|e| e.aussehen.hintergrund = Some(name))?;
    let neu = antwort(app, &daten, einstellungen.aussehen, None);
    melde(app, "aussehen", fenster.label(), neu.clone());
    Ok(Some(neu))
}

// ---------- Fenster und Bedienung ----------

/// Was ein Fenster beim Start über sich und die Bedienung wissen muss.
#[derive(Serialize)]
struct Bedienung {
    /// Name dieses Fensters, um eigene Nachrichten zu erkennen.
    fenstername: String,
    hauptfenster: bool,
    /// Seite, mit der ein gelöstes Fenster beginnt.
    seite: Option<String>,
    fenster: Fenster,
    tastenkuerzel: Tastenkuerzel,
}

#[tauri::command]
fn bedienung(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> Bedienung {
    let einstellungen = zustand.datenordner().and_then(|d| d.lies_einstellungen()).unwrap_or_default();
    let hauptfenster = fenster.label() == HAUPTFENSTER;
    let mut angaben = einstellungen.fenster;
    if hauptfenster {
        zustand.merke_modus(angaben.modus);
    } else {
        // Gelöste Fenster beginnen immer als gewöhnliches Fenster.
        angaben.modus = Fenstermodus::Fenster;
    }
    Bedienung {
        fenstername: fenster.label().to_string(),
        hauptfenster,
        seite: zustand.geloest.lock().unwrap_or_else(|e| e.into_inner()).get(fenster.label()).cloned(),
        fenster: angaben,
        tastenkuerzel: einstellungen.tastenkuerzel,
    }
}

/// Hält Größe und „maximiert“ fest, solange der Modus „Fenster“ gilt.
fn erfasse_groesse(fenster: &WebviewWindow, angaben: &mut Fenster) {
    if angaben.modus != Fenstermodus::Fenster || fenster.is_minimized().unwrap_or(false) {
        return;
    }
    angaben.maximiert = fenster.is_maximized().unwrap_or(false);
    if !angaben.maximiert {
        if let (Ok(groesse), Ok(faktor)) = (fenster.inner_size(), fenster.scale_factor()) {
            let logisch = groesse.to_logical::<f64>(faktor);
            angaben.breite = logisch.width.round() as u32;
            angaben.hoehe = logisch.height.round() as u32;
        }
    }
}

fn wende_modus_an(fenster: &WebviewWindow, modus: Fenstermodus, maximiert: bool) {
    // Im Vollbild gibt es keinen Rand zum Ziehen. So erreicht die Maus den
    // oberen Bildschirmrand, an dem die Fensterleiste hervorkommt.
    let _ = fenster.set_resizable(modus != Fenstermodus::Vollbild);
    match modus {
        Fenstermodus::Fenster => {
            let _ = fenster.set_fullscreen(false);
            let _ = if maximiert { fenster.maximize() } else { fenster.unmaximize() };
        }
        Fenstermodus::Randlos => {
            let _ = fenster.set_fullscreen(false);
            let _ = fenster.maximize();
        }
        Fenstermodus::Vollbild => {
            let _ = fenster.set_fullscreen(true);
        }
    }
}

/// Wechselt zwischen Fenster, Randlos und Vollbild. Für das Hauptfenster
/// wird die Wahl gespeichert, für gelöste Fenster gilt sie nur bis zum
/// Schließen.
#[tauri::command]
fn fenstermodus_setzen(fenster: WebviewWindow, zustand: State<'_, Zustand>, modus: Fenstermodus) -> Result<Fenstermodus, Fehler> {
    if fenster.label() != HAUPTFENSTER {
        wende_modus_an(&fenster, modus, false);
        return Ok(modus);
    }
    let einstellungen = zustand.aendere(|e| {
        erfasse_groesse(&fenster, &mut e.fenster);
        e.fenster.modus = modus;
    })?;
    zustand.merke_modus(modus);
    wende_modus_an(&fenster, modus, einstellungen.fenster.maximiert);
    Ok(modus)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Fensteraktion {
    Minimieren,
    Maximieren,
    Schliessen,
}

#[tauri::command]
fn fenster_aktion(fenster: WebviewWindow, aktion: Fensteraktion) {
    let _ = match aktion {
        Fensteraktion::Minimieren => fenster.minimize(),
        Fensteraktion::Maximieren if fenster.is_maximized().unwrap_or(false) => fenster.unmaximize(),
        Fensteraktion::Maximieren => fenster.maximize(),
        Fensteraktion::Schliessen => fenster.close(),
    };
}

/// Öffnet eine Seite in einem eigenen Fenster.
#[tauri::command]
async fn fenster_loesen(app: AppHandle, zustand: State<'_, Zustand>, seite: String, x: Option<f64>, y: Option<f64>) -> Result<(), Fehler> {
    if !seite_gueltig(&seite) {
        return Err(Fehler::Fenster { grund: format!("Die Seite „{seite}“ gibt es nicht.") });
    }
    let name = format!("fenster-{}", zustand.zaehler.fetch_add(1, Ordering::Relaxed) + 1);
    zustand.geloest.lock().unwrap_or_else(|e| e.into_inner()).insert(name.clone(), seite);
    let mut bauer = WebviewWindowBuilder::new(&app, &name, WebviewUrl::App("index.html".into()))
        .title("Kaiserreich")
        .inner_size(1000.0, 700.0)
        .min_inner_size(640.0, 480.0)
        .decorations(false)
        .shadow(true)
        .additional_browser_args(BROWSER_SCHALTER);
    // Wurde der Tab herausgezogen, erscheint das Fenster dort, wo er losgelassen wurde.
    if let (Some(x), Some(y)) = (x.filter(|x| x.is_finite()), y.filter(|y| y.is_finite())) {
        bauer = bauer.position(x - 120.0, y - 20.0);
    }
    if let Some(ordner) = zustand.ort.as_ref().and_then(fensterdaten) {
        bauer = bauer.data_directory(ordner);
    }
    bauer.build().map_err(|e| Fehler::Fenster { grund: e.to_string() })?;
    Ok(())
}

/// Gibt die Tabs eines gelösten Fensters an das Hauptfenster zurück und
/// schließt das gelöste Fenster.
#[tauri::command]
fn fenster_andocken(fenster: WebviewWindow, seiten: Vec<String>) {
    if fenster.label() == HAUPTFENSTER {
        return;
    }
    let app = fenster.app_handle();
    let seiten: Vec<String> = seiten.into_iter().filter(|s| seite_gueltig(s)).take(50).collect();
    melde(app, "andocken", fenster.label(), seiten);
    if let Some(haupt) = app.get_webview_window(HAUPTFENSTER) {
        let _ = haupt.unminimize();
        let _ = haupt.set_focus();
    }
    let _ = fenster.close();
}

/// Wird das Hauptfenster in „Randlos“ verkleinert oder heruntergezogen, ist
/// es ab da ein gewöhnliches Fenster. Das wird gemerkt und dem Fenster gemeldet.
fn pruefe_randlos(app: &AppHandle) {
    let (Some(zustand), Some(haupt)) = (app.try_state::<Zustand>(), app.get_webview_window(HAUPTFENSTER)) else {
        return;
    };
    let (modus, seit) = *zustand.modus.lock().unwrap_or_else(|e| e.into_inner());
    // Kurz nach einem Wechsel der Darstellung ist das Fenster noch in Bewegung.
    if modus != Fenstermodus::Randlos || seit.elapsed() < Duration::from_millis(1200) {
        return;
    }
    let ruht = |wert: tauri::Result<bool>| wert.unwrap_or(true);
    if ruht(haupt.is_maximized()) || ruht(haupt.is_minimized()) || ruht(haupt.is_fullscreen()) {
        return;
    }
    zustand.merke_modus(Fenstermodus::Fenster);
    let _ = zustand.aendere(|e| {
        e.fenster.modus = Fenstermodus::Fenster;
        e.fenster.maximiert = false;
    });
    melde(app, "fenstermodus", "app", Fenstermodus::Fenster);
}

#[tauri::command]
fn tastenkuerzel_speichern(fenster: WebviewWindow, zustand: State<'_, Zustand>, kuerzel: Tastenkuerzel) -> Result<Tastenkuerzel, Fehler> {
    let neu = zustand.aendere(|e| e.tastenkuerzel = kuerzel)?.tastenkuerzel;
    melde(fenster.app_handle(), "tastenkuerzel", fenster.label(), neu.clone());
    Ok(neu)
}

#[tauri::command]
fn seitenleiste_merken(fenster: WebviewWindow, zustand: State<'_, Zustand>, offen: bool) -> Result<(), Fehler> {
    if fenster.label() == HAUPTFENSTER {
        zustand.aendere(|e| e.fenster.seitenleiste = offen)?;
    }
    Ok(())
}

// ---------- Hauptmenü ----------

#[derive(Clone, Serialize)]
struct Hintergrund {
    /// Name des Arbeitsbereichs, zu dem der Hintergrund gehört.
    bereich: String,
    pfad: String,
    art: Medienart,
}

/// Alles, was das Hauptmenü zum Anzeigen braucht.
#[derive(Clone, Serialize)]
struct MenueAntwort {
    einstellung: Hauptmenue,
    hintergruende: Vec<Hintergrund>,
    /// Musikstücke aus dem Ordner musik/hauptmenue des Datenordners.
    musik: Vec<String>,
    /// Wo dieser Ordner liegt, damit man weiß, wohin die Musik gehört.
    musik_ordner: String,
}

fn menue_antwort(app: &AppHandle, daten: &Datenordner, einstellung: Hauptmenue) -> MenueAntwort {
    let text = |p: &std::path::Path| p.to_string_lossy().into_owned();
    let hintergruende = daten.menue_hintergruende().unwrap_or_default();
    // Das Fenster darf nur aus den Menü-Ordnern laden, sonst nichts.
    let bereich = app.asset_protocol_scope();
    for ordner in hintergruende.iter().filter_map(|h| h.pfad.parent()) {
        let _ = bereich.allow_directory(ordner, false);
    }
    let musik = daten.menue_musik();
    if !musik.is_empty() {
        let _ = bereich.allow_directory(daten.menue_musik_ordner(), false);
    }
    MenueAntwort {
        einstellung,
        hintergruende: hintergruende.into_iter().map(|h| Hintergrund { bereich: h.bereich, pfad: text(&h.pfad), art: h.art }).collect(),
        musik: musik.iter().map(|p| text(p)).collect(),
        musik_ordner: text(&daten.menue_musik_ordner()),
    }
}

#[tauri::command]
fn hauptmenue(app: AppHandle, zustand: State<'_, Zustand>) -> Result<MenueAntwort, Fehler> {
    let daten = zustand.datenordner()?;
    let einstellung = daten.lies_einstellungen().map(|e| e.hauptmenue).unwrap_or_default();
    Ok(menue_antwort(&app, &daten, einstellung))
}

#[tauri::command]
fn hauptmenue_speichern(fenster: WebviewWindow, zustand: State<'_, Zustand>, einstellung: Hauptmenue) -> Result<MenueAntwort, Fehler> {
    let app = fenster.app_handle();
    let neu = zustand.aendere(|e| e.hauptmenue = einstellung)?.hauptmenue;
    let antwort = menue_antwort(app, &zustand.datenordner()?, neu);
    melde(app, "hauptmenue", fenster.label(), antwort.clone());
    Ok(antwort)
}

/// Lässt den Nutzer Bilder oder Videos wählen und kopiert sie in den
/// Menü-Ordner des Arbeitsbereichs. Liefert, wie viele dazugekommen sind.
#[tauri::command]
async fn menue_hintergruende_hinzufuegen(fenster: WebviewWindow, zustand: State<'_, Zustand>, bereich: String) -> Result<usize, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let ziel = daten
        .arbeitsbereiche()?
        .into_iter()
        .filter_map(|e| e.ergebnis.ok())
        .find(|b| b.angaben.id.to_string() == bereich)
        .ok_or_else(|| Fehler::Fenster { grund: "Diesen Arbeitsbereich gibt es nicht (mehr).".into() })?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Hintergründe für das Hauptmenü wählen")
        .add_filter("Bilder und Videos", &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp", "mp4", "webm"])
        .blocking_pick_files()
        .unwrap_or_default();
    let mut anzahl = 0;
    for quelle in wahl.into_iter().filter_map(|w| w.into_path().ok()) {
        ziel.uebernimm_menue_hintergrund(&quelle)?;
        anzahl += 1;
    }
    if anzahl > 0 {
        let einstellung = daten.lies_einstellungen().map(|e| e.hauptmenue).unwrap_or_default();
        melde(app, "hauptmenue", "app", menue_antwort(app, &daten, einstellung));
    }
    Ok(anzahl)
}

/// Die zuletzt offenen Tabs, für „Weiter“ im Hauptmenü.
#[tauri::command]
fn sitzung(zustand: State<'_, Zustand>) -> Option<Sitzung> {
    zustand.datenordner().ok()?.lies_sitzung()
}

#[tauri::command]
fn sitzung_speichern(fenster: WebviewWindow, zustand: State<'_, Zustand>, sitzung: Sitzung) -> Result<(), Fehler> {
    if fenster.label() != HAUPTFENSTER {
        return Ok(());
    }
    zustand.datenordner()?.speichere_sitzung(&sitzung)
}

/// Im Stick-Modus bleibt auch der Zwischenspeicher der Fenster auf dem
/// Stick. Auf dem fremden PC wird nichts hinterlassen.
fn fensterdaten(ort: &Datenort) -> Option<std::path::PathBuf> {
    (ort.art == Ortsart::Stick).then(|| ort.pfad.join(".app").join("fenster"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let ort = bestimme_datenort(&Umgebung::aus_system()).ok();
            let angaben = ort
                .as_ref()
                .and_then(|o| Datenordner::neu(&o.pfad).lies_einstellungen().ok())
                .map(|e| e.fenster)
                .unwrap_or_default();

            let fenster = app.config().app.windows.first().expect("Hauptfenster fehlt in tauri.conf.json").clone();
            let mut bauer = WebviewWindowBuilder::from_config(app.handle(), &fenster)?
                .inner_size(f64::from(angaben.breite), f64::from(angaben.hoehe))
                .maximized(angaben.modus == Fenstermodus::Randlos || (angaben.modus == Fenstermodus::Fenster && angaben.maximiert))
                .fullscreen(angaben.modus == Fenstermodus::Vollbild);
            if let Some(ordner) = ort.as_ref().and_then(fensterdaten) {
                bauer = bauer.data_directory(ordner);
            }
            let haupt = bauer.build()?;
            if angaben.modus == Fenstermodus::Vollbild {
                let _ = haupt.set_resizable(false);
            }

            app.manage(Zustand { ort, schreibsperre: Mutex::new(()), geloest: Mutex::new(HashMap::new()), zaehler: AtomicU32::new(0), modus: Mutex::new((Fenstermodus::Fenster, Instant::now())) });
            Ok(())
        })
        .on_window_event(|fenster, ereignis| {
            let app = fenster.app_handle();
            match ereignis {
                // Beim Schließen des Hauptfensters dessen Größe für das nächste Mal merken.
                WindowEvent::CloseRequested { .. } if fenster.label() == HAUPTFENSTER => {
                    if let Some(haupt) = app.get_webview_window(HAUPTFENSTER) {
                        let _ = app.state::<Zustand>().aendere(|e| erfasse_groesse(&haupt, &mut e.fenster));
                    }
                }
                // Mit dem Hauptfenster endet die App, auch wenn noch gelöste Fenster offen sind.
                WindowEvent::Destroyed if fenster.label() == HAUPTFENSTER => app.exit(0),
                WindowEvent::Resized(_) if fenster.label() == HAUPTFENSTER => pruefe_randlos(app),
                WindowEvent::Destroyed => {
                    app.state::<Zustand>().geloest.lock().unwrap_or_else(|e| e.into_inner()).remove(fenster.label());
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            datenort,
            arbeitsbereiche,
            arbeitsbereich_anlegen,
            aussehen,
            aussehen_speichern,
            hintergrund_waehlen,
            bedienung,
            fenstermodus_setzen,
            fenster_aktion,
            fenster_loesen,
            fenster_andocken,
            tastenkuerzel_speichern,
            seitenleiste_merken,
            hauptmenue,
            hauptmenue_speichern,
            menue_hintergruende_hinzufuegen,
            sitzung,
            sitzung_speichern
        ])
        .run(tauri::generate_context!())
        .expect("Kaiserreich konnte nicht gestartet werden");
}

#[cfg(test)]
mod tests {
    use kaiserreich_kern::hauptmenue::seite_gueltig;

    #[test]
    fn seitennamen() {
        for gut in ["start", "einstellungen", "bereich:abcdefgh12345", "artikel:x_1-2"] {
            assert!(seite_gueltig(gut), "{gut}");
        }
        for schlecht in ["", "Start", "a b", "../x", "a?b=c", "ä", &"a".repeat(81)] {
            assert!(!seite_gueltig(schlecht), "{schlecht}");
        }
    }
}
