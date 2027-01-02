//! Fensterhülle von Kaiserreich.
//!
//! Diese Schicht bleibt bewusst dünn: Sie öffnet das Fenster und reicht
//! Anfragen der Oberfläche an den Kern weiter. Fachlogik gehört in `kern`.
//!
//! Hinweis zu Rechten: Ist ein Admin-Schutz eingerichtet, gilt eine Anfrage
//! aus dem Fenster erst nach der Anmeldung als Anfrage der Spielleitung.
//! Bis dahin gibt [`Zustand::datenordner`] nichts heraus. Nur Einstellungen,
//! Fensterplätze und die Anmeldung selbst gehen auch gesperrt.

mod ansicht;
mod archivbefehle;
mod berichtbefehle;
mod cloudbefehle;
mod feedbackbefehle;
mod geraetebefehle;
mod debugbefehle;
mod druckbefehle;
mod einrichtungsbefehle;
mod dienstbefehle;
mod fernbefehle;
mod fernkonten;
mod einspielbefehle;
mod exportbefehle;
mod kankabefehle;
mod kontenbefehle;
mod livebefehle;
mod paketbefehle;
mod postfachbefehle;
mod praesentationsbefehle;
mod rollen;
mod sammlerbefehle;
mod wikibefehle;
mod geraet;
mod grabbild;
mod medien;
mod netz;
mod raetselbefehle;
mod spielebefehle;
mod schutzbefehle;
mod testversion;
mod kiauftraege;
mod kibilder;
mod kiverwaltung;
mod kibefehle;
mod kigespraech;
mod kizaehler;
mod kiplatz;
mod kiverbindung;
mod regelbefehle;
mod bogenbefehle;
mod weltbefehle;
mod kampagnenbefehle;
mod sitzungsbefehle;
mod tagebuchbefehle;
mod bogenreisen;
mod wecker;
mod unterschriftsbefehle;
mod updatebefehle;
mod verbindung;
mod wikitextbefehle;

use kaiserreich_kern::datenordner::{
    Art, Bereichseinstellungen, Datenordner, Datenort, Eintrag, Ortsart, Umgebung, bestimme_datenort, datenordner_in, merke_datenort,
    vergiss_datenort,
};
use kaiserreich_kern::einstellungen::{Allgemein, Aussehen, Design, Einstellungen, Fenster, Fenstermodus, Startseite, Tastenkuerzel, Versuch, Versuche};
use kaiserreich_kern::fensterplatz::{Rechteck, bildschirm_fuer, fenster_unter, sichtbarer_platz};
use kaiserreich_kern::hauptmenue::{Hauptmenue, Medienart, Sitzung, Sitzungsfenster, seite_gueltig};
use kaiserreich_kern::papierkorb::Eintrag as Papierkorbeintrag;
use kaiserreich_kern::profile::{Platzbereich, Speicherplatz};
use kaiserreich_kern::schoner::Bildschirmschoner;
use kaiserreich_kern::schutz::Anmeldung;
use kaiserreich_kern::sicherung::{Anlass, Lauf, Sicherung, Sicherungseinstellung, standard_sicherungsordner};
use kaiserreich_kern::staende::Bereichsplaetze;
use kaiserreich_kern::{AppInfo, Fehler};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, Runtime, State, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_dialog::DialogExt;

/// Name des Hauptfensters. Gelöste Fenster heißen `fenster-1`, `fenster-2` …
const HAUPTFENSTER: &str = "main";

/// Schalter für den eingebauten Browser. Die ersten sind die üblichen von
/// Tauri; der letzte erlaubt, dass die Menümusik ohne Klick beginnt. Alle
/// Fenster müssen dieselben Schalter haben. Dieselbe Zeile steht in
/// tauri.conf.json für das Hauptfenster.
const BROWSER_SCHALTER: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

/// Hält eine Sperre auch dann, wenn ein anderer Faden mit ihr abgestürzt ist.
fn sperre<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

struct Zustand {
    /// Woraus sich der Datenort ergibt (Stick, gemerkter Ordner, Dokumente).
    umgebung: Umgebung,
    /// Der Datenordner. Er lässt sich im Betrieb wechseln.
    ort: RwLock<Option<Datenort>>,
    /// Verhindert, dass zwei Fenster die Einstellungen gleichzeitig schreiben.
    schreibsperre: Arc<Mutex<()>>,
    /// Die gelösten Fenster: ihre Tabs und ihr zuletzt bekannter Platz.
    geloest: Mutex<HashMap<String, Sitzungsfenster>>,
    zaehler: AtomicU32,
    /// Darstellung des Hauptfensters und wann sie zuletzt gewechselt wurde.
    /// Gilt erst, sobald das Fenster geladen ist (siehe `bedienung`).
    modus: Mutex<(Fenstermodus, Instant)>,
    /// Die Tabs des Hauptfensters, wie es sie zuletzt gemeldet hat.
    haupt_sitzung: Mutex<Option<Sitzung>>,
    /// Wahr, sobald die gelösten Fenster vom letzten Mal wieder offen sind.
    /// Bis dahin bleiben sie in der Sitzungsdatei unangetastet.
    wiederhergestellt: AtomicBool,
    /// Fenster mit ungespeicherten Änderungen. Die Zeit steht dabei, solange
    /// eine Frage vor dem Schließen dort noch nicht angekommen ist.
    ungespeichert: Mutex<HashMap<String, Option<Instant>>>,
    /// Die App soll enden, sobald in keinem Fenster mehr etwas offen ist.
    will_enden: AtomicBool,
    /// Wahr, sobald das Hauptfenster schließt. Danach wird nichts mehr gemerkt.
    endet: AtomicBool,
    geloeste_merken: AtomicBool,
    /// Namen der Fenster, das zuletzt benutzte zuerst.
    reihenfolge: Mutex<Vec<String>>,
    /// Sorgt dafür, dass immer nur eine Sicherung zugleich läuft.
    sicherungssperre: Mutex<()>,
    /// Sorgt dafür, dass immer nur eine Rück-Sicherung vom Dienst zugleich läuft.
    ruecksicherungssperre: Mutex<()>,
    /// Das gemeinsame Archiv (Schritt 12c): wie weit Hochladen oder Laden sind.
    archiv: Mutex<archivbefehle::Archivlage>,
    /// Wahr, solange die Spieler-App einen neuen Stand holt.
    archiv_laeuft: AtomicBool,
    /// Live-Inhalte (Schritt 12d): was auf das Senden wartet.
    live: Mutex<livebefehle::Livelage>,
    /// Die persönliche Cloud (Schritt 12e): wann abgeglichen wird, und dass
    /// immer nur ein Abgleich zugleich läuft.
    cloud: Mutex<cloudbefehle::Cloudlage>,
    cloudsperre: Mutex<()>,
    /// Die Charakterbögen zwischen Spielern und Spielleitung (0.6.4).
    bogenreise: Mutex<bogenreisen::Reiselage>,
    /// Bescheid vom Dienst, sobald es etwas Neues gibt (0.6.10).
    wecker: wecker::Wecker,
    reisesperre: Mutex<()>,
    /// Der Abgleich zwischen den Geräten der Spielleitung (Schritt 12f).
    geraete: Mutex<geraetebefehle::Geraetelage>,
    geraetesperre: Mutex<()>,
    /// Der Ordner „Wiki-Texte“ (0.5.5).
    wikitexte: wikitextbefehle::Textlage,
    kampagnentexte: sitzungsbefehle::Kampagnentextlage,
    /// Zählt weiter, wenn ein laufender Abgleich der Geräte enden soll:
    /// beim Sperren, beim Wechsel des Datenordners und beim Zurückspielen.
    geraetelauf: Arc<std::sync::atomic::AtomicU64>,
    /// Feedback der Spieler (Schritt 12g): Entwurf und Stand des Sendens.
    feedback: Mutex<feedbackbefehle::Feedbacklage>,
    /// Aufträge an die KI, die gerade laufen (0.5.0, Schritt 3).
    ki: kiauftraege::Laufende,
    /// Zuletzt geöffnete Bilder für die KI. Beim Sperren ist er leer.
    kibilder: kibilder::Bildspeicher,
    /// Schritt 13: der Datensammler für den Jahresrückblick.
    sammler: Mutex<sammlerbefehle::Sammlerlage>,
    /// Zusammengeführte Artikel, für Strg+Z (0.4.3): Arbeitsbereich und Rückweg.
    zusammenfuehrungen: Mutex<Vec<(String, kaiserreich_kern::wiki::zusammenfuehren::Rueckweg)>>,
    /// Gesetzt, solange die Spielleitung angemeldet ist.
    anmeldung: Mutex<Option<Anmeldung>>,
    /// Falsche Passwörter und Codes in Folge und der Zeitpunkt des letzten.
    fehlversuche: Mutex<(u32, Option<Instant>)>,
    /// Das Geheimnis einer Authenticator-App, die gerade eingerichtet wird.
    zweifaktor_entwurf: Mutex<Option<Vec<u8>>>,
    export_laeuft: AtomicBool,
    export_abbruch: AtomicBool,
    /// Bis wann dieses Gerät angemeldet bleibt (Sekunden seit 1970).
    merken_bis: Mutex<Option<u64>>,
    /// Was über Updates bekannt ist.
    update: Mutex<updatebefehle::Stand>,
    update_laeuft: AtomicBool,
    update_abbruch: AtomicBool,
    /// Die Datei, die der Nutzer zum Einspielen gewählt hat.
    einspiel_datei: Mutex<Option<(std::path::PathBuf, String)>>,
    einspielen_laeuft: AtomicBool,
    einspielen_abbruch: AtomicBool,
    /// Was das letzte Einspielen getan hat, bis die Oberfläche es gemeldet hat.
    einspiel_ergebnis: Mutex<Option<einspielbefehle::Abschluss>>,
    /// Gesetzt, solange ein Kanka-Import läuft.
    kanka_laeuft: AtomicBool,
    kanka_abbruch: AtomicBool,
    /// Die Artikelverzeichnisse der Arbeitsbereiche für das Wiki.
    wiki: wikibefehle::Verzeichnisse,
    /// Wer gerade vor der App sitzt. Bis es Spielerkonten gibt (Schritt 8),
    /// ist das immer die Spielleitung. Jeder Befehl wird daran gemessen
    /// (siehe `rollen`), und lesende Befehle bekommen für alle anderen nur
    /// deren Sicht der Welt (P-14).
    betrachter: Mutex<kaiserreich_kern::sicht::Betrachter>,
    /// Der angemeldete Spieler (Schritt 8). Ist er gesetzt, ist er auch der
    /// Betrachter; die Spielleitung ist dann nicht angemeldet.
    spieler: Mutex<Option<kaiserreich_kern::konten::Spieleranmeldung>>,
    /// Das Geheimnis einer Authenticator-App, die ein Spieler gerade einrichtet.
    spieler_entwurf: Mutex<Option<Vec<u8>>>,
    /// Schritt 12b: Konten müssen bald zum Server, und wann sie es zuletzt taten.
    abgleich_noetig: AtomicBool,
    letzter_abgleich: Mutex<Option<Instant>>,
    /// Gesetzt, wenn der Server eine neuere App verlangt (Mindestversion).
    pflicht_update: Mutex<Option<String>>,
    /// Wahr, sobald der Server wieder antwortet, während ein Spieler nur auf
    /// diesem PC angemeldet ist (0.4.9).
    server_wieder: AtomicBool,
    /// Eine geöffnete Einladung: Adresse, Code und was der Server dazu sagt.
    einladung: Mutex<Option<(String, String, fernkonten::Einladungsblick)>>,
    /// Als wen die angemeldete Spielleitung gerade schaut (Schritt 9).
    /// Gesetzt ist der Betrachter dieser Spieler, und die App verhält sich
    /// wie für ihn: Nichts lässt sich ändern.
    ansicht: Mutex<Option<kontenbefehle::Ansichtsinfo>>,
    /// Was dieser Spieler auf seinem Gerät hätte, für „Pen & Paper“ (0.6.13).
    schatten: Mutex<Option<ansicht::Schatten>>,
    /// Eine Anmeldung mit „Angemeldet bleiben“, die beim Start bereitliegt
    /// und erst mit einem Klick auf „Anmelden“ gilt (Schritt 9).
    bereit: Mutex<Option<schutzbefehle::Bereit>>,
    /// Das oben im Wiki gewählte Weltjahr (Zeitfilter, Schritt 5). Gilt für
    /// die ganze App und wird nicht gespeichert: Beim Start ist der Filter aus.
    weltwahl: Mutex<kaiserreich_kern::wiki::zeitfilter::Weltwahl>,
    /// Wann die App gestartet wurde. Daran hängt die Nutzungszeit der Sitzung.
    sitzungsbeginn: kaiserreich_kern::nutzung::Zeitpunkt,
    /// Bis wann die Nutzungszeit schon gezählt ist.
    nutzung_uhr: Mutex<Instant>,
    /// Welcher Arbeitsbereich in welchem Fenster gerade vorn ist.
    nutzung_bereiche: Mutex<HashMap<String, String>>,
    /// Wie viele Fehler die Oberfläche seit dem Start gemeldet hat.
    fehler_gemeldet: AtomicU32,
    /// Das ausführliche Protokoll des Debug-Menüs. Gilt nur für diese Sitzung.
    protokoll: AtomicBool,
    /// Wie viele Protokolleinträge diese Sitzung geschrieben hat.
    protokolliert: AtomicU32,
    /// Wahr, sobald die Verzeichnisse der Wikis nach dem Start gelesen sind.
    /// Bis dahin wartet die Sicherung beim Start, höchstens eine Minute.
    wiki_bereit: AtomicBool,
    /// Wie lange Einlesen und Startsicherung gedauert haben.
    startzeiten: Mutex<kaiserreich_kern::debug::Startzeiten>,
    /// Wo welches Bild benutzt wird, je Arbeitsbereich, mit Zeitpunkt und
    /// dem Zähler der eigenen Änderungen von damals.
    bildverwendungen: Mutex<HashMap<String, Bildstand>>,
}

/// Bildverwendungen eines Arbeitsbereichs mit Zeitpunkt und Änderungszähler.
type Bildstand = (Instant, u64, std::sync::Arc<kaiserreich_kern::wiki::bilder::Bildverwendungen>);

impl Zustand {
    /// So beginnt die App.
    fn neu(umgebung: Umgebung, ort: Option<Datenort>, geloeste_merken: bool) -> Self {
        Self {
            umgebung,
            ort: RwLock::new(ort),
            schreibsperre: Default::default(),
            geloest: Mutex::new(HashMap::new()),
            zaehler: AtomicU32::new(0),
            modus: Mutex::new((Fenstermodus::Fenster, Instant::now())),
            haupt_sitzung: Mutex::new(None),
            wiederhergestellt: AtomicBool::new(false),
            ungespeichert: Mutex::new(HashMap::new()),
            will_enden: AtomicBool::new(false),
            endet: AtomicBool::new(false),
            geloeste_merken: AtomicBool::new(geloeste_merken),
            reihenfolge: Mutex::new(Vec::new()),
            sicherungssperre: Mutex::new(()),
            ruecksicherungssperre: Mutex::new(()),
            archiv: Mutex::new(Default::default()),
            archiv_laeuft: AtomicBool::new(false),
            live: Mutex::new(Default::default()),
            cloud: Mutex::new(Default::default()),
            cloudsperre: Mutex::new(()),
            bogenreise: Mutex::new(Default::default()),
            wecker: Default::default(),
            reisesperre: Mutex::new(()),
            server_wieder: AtomicBool::new(false),
            geraete: Mutex::new(Default::default()),
            geraetesperre: Mutex::new(()),
            wikitexte: Default::default(),
            kampagnentexte: Default::default(),
            geraetelauf: Default::default(),
            feedback: Mutex::new(Default::default()),
            ki: Default::default(),
            kibilder: Default::default(),
            sammler: Mutex::new(Default::default()),
            zusammenfuehrungen: Mutex::new(Vec::new()),
            anmeldung: Mutex::new(None),
            fehlversuche: Mutex::new((0, None)),
            zweifaktor_entwurf: Mutex::new(None),
            export_laeuft: AtomicBool::new(false),
            export_abbruch: AtomicBool::new(false),
            merken_bis: Mutex::new(None),
            update: Mutex::new(updatebefehle::Stand::default()),
            update_laeuft: AtomicBool::new(false),
            update_abbruch: AtomicBool::new(false),
            einspiel_datei: Mutex::new(None),
            einspielen_laeuft: AtomicBool::new(false),
            einspielen_abbruch: AtomicBool::new(false),
            einspiel_ergebnis: Mutex::new(None),
            kanka_laeuft: AtomicBool::new(false),
            kanka_abbruch: AtomicBool::new(false),
            wiki: Default::default(),
            betrachter: Mutex::new(kaiserreich_kern::sicht::Betrachter::Spielleiter),
            spieler: Mutex::new(None),
            spieler_entwurf: Mutex::new(None),
            abgleich_noetig: AtomicBool::new(true),
            letzter_abgleich: Mutex::new(None),
            pflicht_update: Mutex::new(None),
            einladung: Mutex::new(None),
            ansicht: Mutex::new(None),
            schatten: Mutex::new(None),
            bereit: Mutex::new(None),
            weltwahl: Default::default(),
            sitzungsbeginn: kaiserreich_kern::nutzung::jetzt(),
            nutzung_uhr: Mutex::new(Instant::now()),
            nutzung_bereiche: Mutex::new(HashMap::new()),
            fehler_gemeldet: AtomicU32::new(0),
            protokoll: AtomicBool::new(false),
            protokolliert: AtomicU32::new(0),
            wiki_bereit: AtomicBool::new(false),
            startzeiten: Mutex::new(Default::default()),
            bildverwendungen: Mutex::new(HashMap::new()),
        }
    }

    fn ort(&self) -> Option<Datenort> {
        self.ort.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Der Datenordner ohne Prüfung der Anmeldung. Nur für das, was auch
    /// gesperrt gehen muss: Einstellungen, Fensterplätze, Sicherung beim
    /// Start und Schließen und die Anmeldung selbst.
    fn datenordner_offen(&self) -> Result<Datenordner, Fehler> {
        let ort = self.ort().ok_or(Fehler::KeinDatenort)?;
        Ok(Datenordner::neu(&ort.pfad))
    }

    /// Der Datenordner für alle Inhalte. Ist ein Admin-Schutz eingerichtet
    /// und niemand angemeldet, gibt es ihn nicht.
    fn datenordner(&self) -> Result<Datenordner, Fehler> {
        let daten = self.datenordner_offen()?;
        if daten.ist_geschuetzt() && sperre(&self.anmeldung).is_none() && sperre(&self.spieler).is_none() {
            return Err(Fehler::Gesperrt);
        }
        Ok(daten)
    }

    fn merke_modus(&self, modus: Fenstermodus) {
        *sperre(&self.modus) = (modus, Instant::now());
    }

    /// Liest die Einstellungen, ändert sie und speichert sie wieder. Ist die
    /// Datei unlesbar oder zu neu, wird sie nicht überschrieben.
    fn aendere(&self, aenderung: impl FnOnce(&mut Einstellungen)) -> Result<Einstellungen, Fehler> {
        let daten = self.datenordner_offen()?;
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

fn melde<T: Serialize + Clone, R: Runtime>(app: &AppHandle<R>, ereignis: &str, von: &str, inhalt: T) {
    let _ = app.emit(ereignis, Nachricht { von: von.to_string(), inhalt });
}

/// Ein Arbeitsbereich, wie ihn die Oberfläche in der Liste zeigt.
#[derive(Serialize)]
struct ArbeitsbereichZeile {
    id: Option<String>,
    name: String,
    art: Option<Art>,
    ordner: String,
    /// Eigene Einstellungen dieses Arbeitsbereichs.
    einstellungen: Option<Bereichseinstellungen>,
    /// Falsch, wenn der Ordner anders heißt, als es zum Namen passt.
    ordner_passt: bool,
    /// Gesetzt, wenn sich der Ordner gerade nicht umbenennen ließ.
    ordner_hinweis: Option<String>,
    /// Gesetzt, wenn der Bereich beschädigt oder zu neu für diese App ist.
    problem: Option<String>,
}

impl From<Eintrag> for ArbeitsbereichZeile {
    fn from(eintrag: Eintrag) -> Self {
        let ordnername = eintrag.ordner.file_name().unwrap_or_default().to_string_lossy().into_owned();
        match eintrag.ergebnis {
            Ok(bereich) => Self {
                ordner_passt: bereich.ordner_passt(),
                ordner_hinweis: None,
                id: Some(bereich.angaben.id.to_string()),
                name: bereich.angaben.name,
                art: Some(bereich.angaben.art),
                ordner: ordnername,
                einstellungen: Some(bereich.angaben.einstellungen),
                problem: None,
            },
            Err(fehler) => Self {
                id: None,
                name: ordnername.clone(),
                art: None,
                ordner: ordnername,
                einstellungen: None,
                ordner_passt: true,
                ordner_hinweis: None,
                problem: Some(fehler.to_string()),
            },
        }
    }
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo { ki: testversion::AN, ..kaiserreich_kern::app_info() }
}

#[tauri::command]
fn datenort(zustand: State<'_, Zustand>) -> Result<Datenort, Fehler> {
    zustand.ort().ok_or(Fehler::KeinDatenort)
}

/// Stellt die App auf einen anderen Datenordner um. Die Einstellungen
/// kommen mit, falls dort noch keine liegen. Arbeitsbereiche werden nicht
/// verschoben. Gelöste Fenster schließen, weil ihre Tabs zum alten Ordner
/// gehören.
pub(crate) fn wechsle_datenort<R: Runtime>(app: &AppHandle<R>, zustand: &Zustand, neu: Datenort) -> Result<Datenort, Fehler> {
    schutzbefehle::pruefe_ruhe(zustand)?;
    kiplatz::pruefe_datenort(&zustand.umgebung, &neu.pfad)?;
    let ziel = Datenordner::neu(&neu.pfad);
    if ziel.hat_einstellungen() {
        // Passt der Ordner nicht zu dieser App-Version, bleibt alles beim Alten.
        ziel.lies_einstellungen()?;
    } else {
        let bisher = zustand.datenordner_offen().and_then(|d| d.lies_einstellungen()).unwrap_or_default();
        ziel.speichere_einstellungen(&bisher)?;
    }
    schreibe_sitzung(app, zustand);
    // Die Anmeldung gilt nur für den alten Ordner.
    schutzbefehle::vergiss_anmeldung(zustand);
    berichtbefehle::zaehle_nutzung(zustand);
    *sperre(&zustand.merken_bis) = None;
    *zustand.ort.write().unwrap_or_else(|e| e.into_inner()) = Some(neu.clone());
    berichtbefehle::merke_ort(Some(neu.pfad.clone()));
    // Bleibt dieses Gerät für den neuen Ordner angemeldet, öffnet er sich gleich.
    schutzbefehle::melde_gemerkt_an(zustand);
    beginne_frisch(app, zustand);
    Ok(neu)
}

pub(crate) fn pruefe_ort_aenderbar(zustand: &Zustand) -> Result<std::path::PathBuf, Fehler> {
    let fest = |grund: &str| Fehler::DatenortFest { grund: grund.to_string() };
    match zustand.ort().map(|o| o.art) {
        Some(Ortsart::Stick) => Err(fest("Im Stick-Modus liegen die Daten immer neben der App.")),
        Some(Ortsart::Vorgabe) => Err(fest("Für diesen Start ist ein Testordner fest vorgegeben.")),
        _ => zustand.umgebung.merkdatei.clone().ok_or_else(|| fest("Auf diesem PC lässt sich die Wahl nicht merken.")),
    }
}

/// Lässt den Nutzer einen anderen Datenordner wählen. Liefert nichts, wenn
/// er abbricht.
#[tauri::command]
async fn datenordner_waehlen(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> Result<Option<Datenort>, Fehler> {
    let app = fenster.app_handle();
    let merkdatei = pruefe_ort_aenderbar(&zustand)?;
    let wahl = app.dialog().file().set_title("Datenordner für Kaiserreich wählen").blocking_pick_folder();
    let Some(wahl) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    let neu = Datenort { pfad: datenordner_in(&wahl), art: Ortsart::Gewaehlt };
    if zustand.ort().is_some_and(|o| o.pfad == neu.pfad) {
        return Ok(None);
    }
    let neu = wechsle_datenort(app, &zustand, neu)?;
    merke_datenort(&merkdatei, &neu.pfad)?;
    Ok(Some(neu))
}

/// Zurück zum Standardordner in den Dokumenten.
#[tauri::command]
fn datenordner_standard(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Datenort, Fehler> {
    let merkdatei = pruefe_ort_aenderbar(&zustand)?;
    let standard = bestimme_datenort(&Umgebung { merkdatei: None, ..zustand.umgebung.clone() })?;
    let neu = wechsle_datenort(&app, &zustand, standard)?;
    vergiss_datenort(&merkdatei)?;
    Ok(neu)
}

/// Ändert Name, Art und Einstellungen eines Arbeitsbereichs.
#[tauri::command]
fn arbeitsbereich_aendern(
    fenster: WebviewWindow,
    zustand: State<'_, Zustand>,
    id: String,
    name: String,
    art: Art,
    einstellungen: Bereichseinstellungen,
) -> Result<ArbeitsbereichZeile, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let aenderung = {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.aendere_arbeitsbereich(&id, &name, art, einstellungen)?
    };
    melde(app, "arbeitsbereiche", fenster.label(), ());
    // Name, Ordner und Schalter des Bereichs wirken auch auf das Hauptmenü.
    melde_menue(app, &daten);
    let bereich = aenderung.bereich;
    let mut zeile: ArbeitsbereichZeile = Eintrag { ordner: bereich.ordner.clone(), ergebnis: Ok(bereich) }.into();
    zeile.ordner_hinweis = aenderung.ordner_blieb;
    Ok(zeile)
}

/// Schickt allen Fenstern den frischen Stand des Hauptmenüs und des
/// Bildschirmschoners, etwa nachdem Hintergründe dazukamen oder verschwanden.
pub(crate) fn melde_menue(app: &AppHandle, daten: &Datenordner) {
    let e = daten.lies_einstellungen().unwrap_or_default();
    melde(app, "hauptmenue", "app", menue_antwort(app, daten, e.hauptmenue));
    melde(app, "schoner", "app", schoner_antwort(app, daten, e.bildschirmschoner));
}

/// Nennt die Einstellung einen interaktiven Hintergrund, den die Spielleitung
/// zurückgenommen hat, bleibt beim Spieler auch sein Name nicht stehen (0.6.27).
pub(crate) fn vergiss_fehlenden_hintergrund(zustand: &Zustand, daten: &Datenordner) {
    let name = daten.lies_einstellungen().map(|e| e.hauptmenue.interaktiv).unwrap_or_default();
    if !name.is_empty() && !daten.alle_menue_hintergruende().iter().any(|h| h.pfad.file_name().is_some_and(|n| n.to_string_lossy() == name.as_str())) {
        let _ = zustand.aendere(|e| e.hauptmenue.interaktiv.clear());
    }
}

/// Ein Design mit eigener Farbwelt kann beim Abgleich frei geworden oder
/// zurückgenommen sein (0.6.27).
pub(crate) fn melde_design(app: &AppHandle, daten: &Datenordner) {
    if let Ok(e) = daten.lies_einstellungen()
        && e.aussehen.weitere.contains_key("farbwelt")
    {
        melde(app, "aussehen", "app", antwort(app, daten, e.aussehen, None));
    }
}

// ---------- Papierkorb ----------

/// Verschiebt einen Arbeitsbereich in den Papierkorb. Liefert die Kennung
/// des Eintrags, mit der er sich zurückholen lässt.
#[tauri::command]
fn arbeitsbereich_loeschen(fenster: WebviewWindow, zustand: State<'_, Zustand>, id: String) -> Result<String, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let eintrag = {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.loesche_arbeitsbereich(&id)?
    };
    melde(app, "arbeitsbereiche", fenster.label(), ());
    melde(app, "papierkorb", fenster.label(), ());
    melde_menue(app, &daten);
    Ok(eintrag)
}

#[tauri::command]
fn papierkorb(zustand: State<'_, Zustand>) -> Result<Vec<Papierkorbeintrag>, Fehler> {
    zustand.datenordner()?.papierkorb()
}

fn nach_papierkorb(fenster: &WebviewWindow, daten: &Datenordner) -> Result<Vec<Papierkorbeintrag>, Fehler> {
    let app = fenster.app_handle();
    melde(app, "arbeitsbereiche", "app", ());
    melde(app, "papierkorb", fenster.label(), ());
    melde_menue(app, daten);
    daten.papierkorb()
}

#[tauri::command]
fn papierkorb_wiederherstellen(fenster: WebviewWindow, zustand: State<'_, Zustand>, id: String) -> Result<Vec<Papierkorbeintrag>, Fehler> {
    let daten = zustand.datenordner()?;
    if !wikibefehle::hole_text_zurueck(&zustand, &daten, &id)? {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.stelle_wieder_her(&id)?;
    }
    nach_papierkorb(&fenster, &daten)
}

/// Löscht einen Eintrag endgültig oder alle. Mit einem Arbeitsbereich
/// verschwindet in derselben Handlung, was die KI zu ihm abgelegt hat.
fn loesche_endgueltig(zustand: &Zustand, nur: Option<&str>) -> Result<Datenordner, Fehler> {
    let daten = zustand.datenordner()?;
    let geloescht = wikibefehle::vor_endgueltigem_loeschen(&daten, nur);
    {
        // Das Nacharbeiten nimmt die Sperre selbst.
        let _schreiben = sperre(&zustand.schreibsperre);
        match nur {
            Some(id) => daten.loesche_endgueltig(id)?,
            None => drop(daten.leere_papierkorb()?),
        }
    }
    wikibefehle::nach_endgueltigem_loeschen(zustand, geloescht);
    Ok(daten)
}

/// Das lässt sich nicht zurücknehmen.
#[tauri::command]
fn papierkorb_loeschen(fenster: WebviewWindow, zustand: State<'_, Zustand>, id: String) -> Result<Vec<Papierkorbeintrag>, Fehler> {
    nach_papierkorb(&fenster, &loesche_endgueltig(&zustand, Some(&id))?)
}

#[tauri::command]
fn papierkorb_leeren(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> Result<Vec<Papierkorbeintrag>, Fehler> {
    nach_papierkorb(&fenster, &loesche_endgueltig(&zustand, None)?)
}

/// Verschiebt einen Hintergrund des Hauptmenüs in den Papierkorb.
#[tauri::command]
fn menue_hintergrund_loeschen(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String) -> Result<String, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let eintrag = daten.loesche_menue_hintergrund(std::path::Path::new(&pfad))?;
    melde(app, "papierkorb", fenster.label(), ());
    melde_menue(app, &daten);
    Ok(eintrag)
}

// ---------- Sicherung ----------

/// Alles, was die Oberfläche über die Sicherungen wissen muss.
#[derive(Clone, Serialize)]
struct Sicherungsstand {
    einstellung: Sicherungseinstellung,
    /// Der Ordner, in den gesichert wird.
    ordner: String,
    /// Wahr, wenn das der Standardordner ist und kein selbst gewählter.
    standard: bool,
    sicherungen: Vec<Sicherung>,
    /// Gesetzt, wenn die letzte Sicherung nicht geklappt hat.
    problem: Option<String>,
}

/// Wohin gesichert wird: in den gewählten Ordner, sonst in den Standardordner.
fn sicherungsbasis(zustand: &Zustand, einstellung: &Sicherungseinstellung) -> Result<std::path::PathBuf, Fehler> {
    let ort = zustand.ort().ok_or(Fehler::KeinDatenort)?;
    // Die Testversion sichert immer in ihren eigenen Ordner.
    let gewaehlt = einstellung.ordner.clone().filter(|_| !testversion::AN);
    Ok(gewaehlt.unwrap_or_else(|| standard_sicherungsordner(&zustand.umgebung, &ort)))
}

/// Hier steht, warum die letzte Sicherung nicht geklappt hat. Die Datei
/// überdauert das Schließen der App, damit der nächste Start davon erfährt.
fn problemdatei(daten: &Datenordner) -> std::path::PathBuf {
    daten.wurzel.join(".app").join("sicherung-problem.txt")
}

fn sicherungsstand(zustand: &Zustand) -> Result<Sicherungsstand, Fehler> {
    let daten = zustand.datenordner_offen()?;
    let einstellung = daten.lies_einstellungen().map(|e| e.sicherung).unwrap_or_default();
    let basis = sicherungsbasis(zustand, &einstellung)?;
    Ok(Sicherungsstand {
        standard: einstellung.ordner.is_none(),
        sicherungen: daten.sicherungen(&basis),
        ordner: basis.to_string_lossy().into_owned(),
        problem: std::fs::read_to_string(problemdatei(&daten)).ok().filter(|t| !t.trim().is_empty()),
        einstellung,
    })
}

/// Versteckt den Ordner der Sicherungen in Windows oder zeigt ihn wieder,
/// je nach Einstellung. Einen selbst gewählten Ordner fasst die App nicht
/// an, nur ihren eigenen Unterordner darin.
fn verstecke_sicherungen(daten: &Datenordner, basis: &std::path::Path, einstellung: &kaiserreich_kern::sicherung::Sicherungseinstellung) {
    let mut ordner: Vec<std::path::PathBuf> = daten.sicherungsfach_pfad(basis).into_iter().collect();
    if einstellung.ordner.is_none() {
        ordner.push(basis.to_path_buf());
    }
    for o in ordner {
        geraet::setze_versteckt(&o, einstellung.versteckt);
    }
}

/// Legt eine Sicherung an und merkt sich, ob es geklappt hat. Gibt es noch
/// nichts zu sichern, ist das kein Fehler. Das geht auch gesperrt, denn
/// gesichert wird alles so, wie es auf der Platte liegt.
fn sichere(zustand: &Zustand, anlass: Anlass) -> Result<Option<Lauf>, Fehler> {
    let daten = zustand.datenordner_offen()?;
    let einstellung = daten.lies_einstellungen().map(|e| e.sicherung).unwrap_or_default();
    let basis = sicherungsbasis(zustand, &einstellung)?;
    let _sperre = sperre(&zustand.sicherungssperre);
    // Solange die Texte gepackt werden, schreibt niemand dazwischen.
    match daten.sichere_mit(&basis, anlass, &einstellung, Some(&zustand.schreibsperre), &[]) {
        Ok(lauf) => {
            let _ = kaiserreich_kern::platte::remove_file(problemdatei(&daten));
            verstecke_sicherungen(&daten, &basis, &einstellung);
            Ok(Some(lauf))
        }
        Err(Fehler::NichtsZuSichern) => Ok(None),
        Err(fehler) => {
            let datei = problemdatei(&daten);
            let _ = kaiserreich_kern::platte::create_dir_all(datei.parent().unwrap_or(&daten.wurzel));
            let _ = kaiserreich_kern::platte::write(&datei, fehler.to_string());
            daten.fehlerbericht().melde(kaiserreich_kern::fehlerbericht::Quelle::Kern, "Die Sicherung hat nicht geklappt.", &fehler.to_string());
            Err(fehler)
        }
    }
}

#[tauri::command]
fn sicherung(zustand: State<'_, Zustand>) -> Result<Sicherungsstand, Fehler> {
    zustand.datenordner()?;
    sicherungsstand(&zustand)
}

/// „Jetzt sichern“.
#[tauri::command]
async fn sicherung_jetzt(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Sicherungsstand, Fehler> {
    zustand.datenordner()?;
    let ergebnis = sichere(&zustand, Anlass::Hand);
    let stand = sicherungsstand(&zustand)?;
    melde(&app, "sicherung", "app", stand.clone());
    match ergebnis {
        Ok(Some(_)) => Ok(stand),
        Ok(None) => Err(Fehler::NichtsZuSichern),
        Err(fehler) => Err(fehler),
    }
}

/// Speichert, wann gesichert wird und wie viele Sicherungen bleiben. Der
/// Ordner ändert sich nur über die beiden Befehle darunter.
#[tauri::command]
fn sicherung_einstellen(app: AppHandle, zustand: State<'_, Zustand>, einstellung: Sicherungseinstellung) -> Result<Sicherungsstand, Fehler> {
    zustand.datenordner()?;
    let neu = zustand.aendere(|e| e.sicherung = Sicherungseinstellung { ordner: e.sicherung.ordner.clone(), letzte_probe: e.sicherung.letzte_probe, ..einstellung })?;
    if let Ok(daten) = zustand.datenordner() {
        let basis = sicherungsbasis(&zustand, &neu.sicherung)?;
        verstecke_sicherungen(&daten, &basis, &neu.sicherung);
    }
    let stand = sicherungsstand(&zustand)?;
    melde(&app, "sicherung", "app", stand.clone());
    Ok(stand)
}

/// Lässt den Nutzer einen Ordner für die Sicherungen wählen. Vorhandene
/// Sicherungen bleiben im alten Ordner liegen.
#[tauri::command]
async fn sicherungsordner_waehlen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Option<Sicherungsstand>, Fehler> {
    zustand.datenordner()?.lies_einstellungen()?;
    if testversion::AN {
        return Err(Fehler::Testwelt("Die Testversion sichert immer in ihren eigenen Ordner.".into()));
    }
    let wahl = app.dialog().file().set_title("Ordner für die Sicherungen wählen").blocking_pick_folder();
    let Some(wahl) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    zustand.aendere(|e| e.sicherung.ordner = Some(wahl))?;
    let stand = sicherungsstand(&zustand)?;
    melde(&app, "sicherung", "app", stand.clone());
    Ok(Some(stand))
}

#[tauri::command]
fn sicherungsordner_standard(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Sicherungsstand, Fehler> {
    zustand.datenordner()?;
    zustand.aendere(|e| e.sicherung.ordner = None)?;
    let stand = sicherungsstand(&zustand)?;
    melde(&app, "sicherung", "app", stand.clone());
    Ok(stand)
}

#[tauri::command]
fn sicherung_loeschen(app: AppHandle, zustand: State<'_, Zustand>, datei: String) -> Result<Sicherungsstand, Fehler> {
    let daten = zustand.datenordner()?;
    let einstellung = daten.lies_einstellungen().map(|e| e.sicherung).unwrap_or_default();
    daten.loesche_sicherung(&sicherungsbasis(&zustand, &einstellung)?, &datei)?;
    let stand = sicherungsstand(&zustand)?;
    melde(&app, "sicherung", "app", stand.clone());
    Ok(stand)
}

/// Nach einem großen Wechsel der Daten (anderer Ordner, Sicherung
/// zurückgespielt) beginnt die App frisch: Gelöste Fenster schließen, das
/// Hauptfenster lädt alles neu.
fn beginne_frisch<R: Runtime>(app: &AppHandle<R>, zustand: &Zustand) {
    *sperre(&zustand.haupt_sitzung) = None;
    zustand.wiederhergestellt.store(false, Ordering::Relaxed);
    let namen: Vec<String> = sperre(&zustand.geloest).drain().map(|(name, _)| name).collect();
    for name in namen {
        if let Some(fenster) = app.get_webview_window(&name) {
            let _ = fenster.close();
        }
    }
    if let (Ok(daten), Some(haupt)) = (zustand.datenordner_offen(), app.get_webview_window(HAUPTFENSTER)) {
        let neu = daten.lies_einstellungen().unwrap_or_default().fenster;
        zustand.geloeste_merken.store(neu.geloeste_merken, Ordering::Relaxed);
        let (bisher, _) = *sperre(&zustand.modus);
        if bisher != neu.modus {
            zustand.merke_modus(neu.modus);
            wende_modus_an(&haupt, neu.modus, neu.maximiert);
        }
    }
    melde(app, "datenwechsel", "app", ());
}

/// Spielt eine Sicherung zurück. Der jetzige Stand wird vorher selbst
/// gesichert. Danach beginnt die App frisch.
#[tauri::command]
async fn sicherung_zurueckspielen(app: AppHandle, zustand: State<'_, Zustand>, datei: String) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    let einstellung = daten.lies_einstellungen().map(|e| e.sicherung).unwrap_or_default();
    let basis = sicherungsbasis(&zustand, &einstellung)?;
    {
        // Ein laufender Abgleich endet; der nächste bringt den
        // zurückgespielten Stand auf alle Geräte.
        let _halt = geraetebefehle::halte_alles_an(&zustand);
        // Beim Warten kann gesperrt oder der Ordner gewechselt worden sein.
        if zustand.datenordner()?.wurzel != daten.wurzel {
            return Err(Fehler::Abgebrochen);
        }
        daten.spiele_sicherung_zurueck(&basis, &datei, &einstellung)?;
    }
    beginne_frisch(&app, &zustand);
    Ok(())
}

/// Probe-Rücksicherung: spielt eine Sicherung in einen leeren Ordner und
/// vergleicht. Am Datenordner ändert sich nichts. Merkt sich, wann.
#[tauri::command]
async fn sicherung_probe(zustand: State<'_, Zustand>, datei: String) -> Result<kaiserreich_kern::sicherung::Probe, Fehler> {
    let daten = zustand.datenordner()?;
    let einstellung = daten.lies_einstellungen().map(|e| e.sicherung).unwrap_or_default();
    let basis = sicherungsbasis(&zustand, &einstellung)?;
    let probe = {
        let _sichern = sperre(&zustand.sicherungssperre);
        daten.probiere_sicherung(&basis, &datei)?
    };
    zustand.aendere(|e| e.sicherung.letzte_probe = Some(kaiserreich_kern::artikel::kopf::jetzt()))?;
    Ok(probe)
}

// ---------- Speicherplätze je Arbeitsbereich ----------

#[tauri::command]
fn bereichsplaetze(zustand: State<'_, Zustand>) -> Result<Vec<Bereichsplaetze>, Fehler> {
    zustand.datenordner()?.bereichsplaetze()
}

#[tauri::command]
fn bereichsplatz_speichern(app: AppHandle, zustand: State<'_, Zustand>, id: String, platz: u8, name: String) -> Result<Vec<Bereichsplaetze>, Fehler> {
    let daten = zustand.datenordner()?;
    daten.arbeitsbereich(&id)?.speichere_auf_platz(platz, &name)?;
    melde(&app, "bereichsplaetze", "app", ());
    daten.bereichsplaetze()
}

#[tauri::command]
fn bereichsplatz_leeren(app: AppHandle, zustand: State<'_, Zustand>, id: String, platz: u8) -> Result<Vec<Bereichsplaetze>, Fehler> {
    let daten = zustand.datenordner()?;
    daten.arbeitsbereich(&id)?.leere_platz(platz)?;
    melde(&app, "bereichsplaetze", "app", ());
    daten.bereichsplaetze()
}

/// Lädt den Stand eines Arbeitsbereichs von einem Speicherplatz. Vorher
/// wird alles gesichert, damit sich der Schritt zurücknehmen lässt.
#[tauri::command]
async fn bereichsplatz_laden(app: AppHandle, zustand: State<'_, Zustand>, id: String, platz: u8) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    let bereich = daten.arbeitsbereich(&id)?;
    // Ein unlesbarer Platz löst weder eine Sicherung noch sonst etwas aus.
    bereich.pruefe_platz(platz)?;
    {
        let _abgleich = geraetebefehle::halte_abgleich_an(&zustand);
        sichere(&zustand, Anlass::Vorher)?;
        let _schreiben = sperre(&zustand.schreibsperre);
        zustand.datenordner()?;
        bereich.lade_von_platz(platz)?;
    }
    melde(&app, "arbeitsbereiche", "app", ());
    melde(&app, "sicherung", "app", sicherungsstand(&zustand)?);
    melde_menue(&app, &daten);
    Ok(())
}

// ---------- Bildschirmschoner ----------

/// Alles, was der Bildschirmschoner zum Anzeigen braucht.
#[derive(Clone, Serialize)]
struct SchonerAntwort {
    einstellung: Bildschirmschoner,
    /// Die eigenen Bilder und Videos aus dem Ordner bildschirmschoner.
    eigene: Vec<Hintergrund>,
}

fn schoner_antwort(app: &AppHandle, daten: &Datenordner, einstellung: Bildschirmschoner) -> SchonerAntwort {
    let _ = app;
    let bilder = daten.schoner_bilder();
    SchonerAntwort {
        einstellung,
        eigene: bilder.into_iter().map(|(pfad, art)| Hintergrund::neu(&pfad, art, true, String::new())).collect(),
    }
}

#[tauri::command]
fn schoner(app: AppHandle, zustand: State<'_, Zustand>) -> Result<SchonerAntwort, Fehler> {
    let daten = zustand.datenordner()?;
    let einstellung = daten.lies_einstellungen().map(|e| e.bildschirmschoner).unwrap_or_default();
    Ok(schoner_antwort(&app, &daten, einstellung))
}

#[tauri::command]
fn schoner_speichern(fenster: WebviewWindow, zustand: State<'_, Zustand>, einstellung: Bildschirmschoner) -> Result<SchonerAntwort, Fehler> {
    let app = fenster.app_handle();
    let neu = zustand.aendere(|e| e.bildschirmschoner = einstellung)?.bildschirmschoner;
    let antwort = schoner_antwort(app, &zustand.datenordner()?, neu);
    melde(app, "schoner", fenster.label(), antwort.clone());
    Ok(antwort)
}

/// Lässt den Nutzer eigene Bilder oder Videos für den Bildschirmschoner
/// wählen und kopiert sie in den Datenordner.
#[tauri::command]
async fn schoner_bilder_hinzufuegen(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> Result<SchonerAntwort, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Bilder für den Bildschirmschoner wählen")
        .add_filter("Bilder und Videos", &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp", "mp4", "webm"])
        .blocking_pick_files()
        .unwrap_or_default();
    for quelle in wahl.into_iter().filter_map(|w| w.into_path().ok()) {
        daten.uebernimm_schoner_bild(&quelle)?;
    }
    let einstellung = daten.lies_einstellungen().map(|e| e.bildschirmschoner).unwrap_or_default();
    let antwort = schoner_antwort(app, &daten, einstellung);
    melde(app, "schoner", fenster.label(), antwort.clone());
    Ok(antwort)
}

/// Verschiebt ein eigenes Bild des Bildschirmschoners in den Papierkorb.
#[tauri::command]
fn schoner_bild_loeschen(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String) -> Result<String, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let eintrag = daten.loesche_schoner_bild(std::path::Path::new(&pfad))?;
    melde(app, "papierkorb", fenster.label(), ());
    melde_menue(app, &daten);
    Ok(eintrag)
}

// ---------- Speicherplätze für Einstellungen ----------

#[tauri::command]
fn speicherplaetze(zustand: State<'_, Zustand>) -> Result<Vec<Speicherplatz>, Fehler> {
    Ok(zustand.datenordner()?.speicherplaetze())
}

/// Legt die jetzigen Einstellungen auf einem Speicherplatz ab.
#[tauri::command]
fn speicherplatz_speichern(zustand: State<'_, Zustand>, platz: u8, name: String) -> Result<Vec<Speicherplatz>, Fehler> {
    let daten = zustand.datenordner()?;
    // Platz und Größe des Fensters stehen sonst erst beim Schließen in der Datei.
    let _sperre = sperre(&zustand.schreibsperre);
    daten.speichere_auf_platz(platz, &name)?;
    Ok(daten.speicherplaetze())
}

#[tauri::command]
fn speicherplatz_leeren(zustand: State<'_, Zustand>, platz: u8) -> Result<Vec<Speicherplatz>, Fehler> {
    let daten = zustand.datenordner()?;
    daten.leere_platz(platz)?;
    Ok(daten.speicherplaetze())
}

/// Lädt die Einstellungen eines Speicherplatzes und bringt alle Fenster auf
/// den neuen Stand.
#[tauri::command]
fn speicherplatz_laden(fenster: WebviewWindow, zustand: State<'_, Zustand>, platz: u8, bereiche: Option<Vec<Platzbereich>>) -> Result<(), Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let neu = {
        let _sperre = sperre(&zustand.schreibsperre);
        daten.lade_von_platz(platz, bereiche.as_deref())?
    };
    zustand.geloeste_merken.store(neu.fenster.geloeste_merken, Ordering::Relaxed);
    if let Some(haupt) = app.get_webview_window(HAUPTFENSTER) {
        let (bisher, _) = *sperre(&zustand.modus);
        if bisher != neu.fenster.modus {
            zustand.merke_modus(neu.fenster.modus);
            wende_modus_an(&haupt, neu.fenster.modus, neu.fenster.maximiert);
        }
    }
    melde(app, "aussehen", "app", antwort(app, &daten, neu.aussehen, None));
    melde(app, "hauptmenue", "app", menue_antwort(app, &daten, neu.hauptmenue));
    melde(app, "tastenkuerzel", "app", neu.tastenkuerzel);
    melde(app, "bedienung", "app", neu.fenster);
    melde(app, "allgemein", "app", neu.allgemein);
    Ok(())
}

/// „Nicht stören“: Meldungen über Spieler warten, bis es wieder aus ist.
#[tauri::command]
fn nicht_stoeren_setzen(fenster: WebviewWindow, zustand: State<'_, Zustand>, an: bool) -> Result<Allgemein, Fehler> {
    let neu = zustand.aendere(|e| e.allgemein.nicht_stoeren = an)?.allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}

/// Schaltet die Rückfrage vor dem Laden eines Speicherplatzes ein oder aus.
#[tauri::command]
fn rueckfrage_laden_setzen(fenster: WebviewWindow, zustand: State<'_, Zustand>, an: bool) -> Result<Allgemein, Fehler> {
    let neu = zustand.aendere(|e| e.allgemein.rueckfrage_laden = an)?.allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}

/// Legt fest, womit die App nach dem Start beginnt.
#[tauri::command]
fn startseite_setzen(fenster: WebviewWindow, zustand: State<'_, Zustand>, startseite: Startseite) -> Result<Allgemein, Fehler> {
    let neu = zustand.aendere(|e| e.allgemein.startseite = startseite)?.allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}

/// Zeigt die Einstellungen als Liste, als Fenster oder als kleine Kacheln.
#[tauri::command]
fn einstellungsliste_setzen(fenster: WebviewWindow, zustand: State<'_, Zustand>, an: bool, klein: Option<bool>) -> Result<Allgemein, Fehler> {
    let neu = zustand.aendere(|e| (e.allgemein.einstellungsliste, e.allgemein.einstellungen_klein) = (an, klein == Some(true)))?.allgemein;
    melde(fenster.app_handle(), "allgemein", fenster.label(), neu.clone());
    Ok(neu)
}

/// Hält fest, dass der Einrichtungsassistent durchlaufen ist.
#[tauri::command]
fn einrichtung_abschliessen(zustand: State<'_, Zustand>) -> Result<Allgemein, Fehler> {
    Ok(zustand.aendere(|e| e.allgemein.eingerichtet = true)?.allgemein)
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
    let bereich = {
        let _schreiben = sperre(&zustand.schreibsperre);
        zustand.datenordner()?.lege_arbeitsbereich_an(&name, art)?
    };
    melde(fenster.app_handle(), "arbeitsbereiche", fenster.label(), ());
    Ok(Eintrag { ordner: bereich.ordner.clone(), ergebnis: Ok(bereich) }.into())
}

/// Das Aussehen samt allem, was die Oberfläche zum Anzeigen braucht.
#[derive(Clone, Serialize)]
struct AussehenAntwort {
    aussehen: Aussehen,
    hintergrund_pfad: Option<String>,
    /// Voller Pfad der gewählten eigenen Schrift, falls es sie gibt.
    schrift_pfad: Option<String>,
    /// Alle hochgeladenen Schriften.
    schriften: Vec<String>,
    /// Gesetzt, wenn die Einstellungsdatei nicht lesbar war und Vorgaben gelten.
    warnung: Option<String>,
}

fn antwort(app: &AppHandle, daten: &Datenordner, mut aussehen: Aussehen, warnung: Option<String>) -> AussehenAntwort {
    // Nimmt die Spielleitung ein Design zurück, gilt beim Spieler das, neben
    // dem es steht: beim Tiefenwald „Dunkel“ (0.6.27). Rabenschwarz ist nie frei.
    if daten.spielerzugang().is_some()
        && let Some(welt) = aussehen.weitere.get("farbwelt").and_then(|w| w.as_str())
        && daten.aussehen_frei().design.is_some_and(|frei| !frei.iter().any(|f| f == welt))
    {
        aussehen.weitere.remove("farbwelt");
    }
    let pfad = aussehen.hintergrund.as_deref().and_then(|name| daten.hintergrund_pfad(name));
    // Auch Windows erfährt das gewählte Design, etwa für Dialoge.
    let thema = match aussehen.design {
        Design::System => None,
        Design::Hell => Some(Theme::Light),
        Design::Dunkel => Some(Theme::Dark),
    };
    for fenster in app.webview_windows().values() {
        let _ = fenster.set_theme(thema);
    }
    let schrift = aussehen.eigene_schrift.as_deref().and_then(|name| daten.schrift_pfad(name));
    AussehenAntwort {
        hintergrund_pfad: pfad.map(|p| p.to_string_lossy().into_owned()),
        schrift_pfad: schrift.map(|p| p.to_string_lossy().into_owned()),
        schriften: daten.schriften(),
        aussehen,
        warnung,
    }
}

#[tauri::command]
fn aussehen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<AussehenAntwort, Fehler> {
    let daten = zustand.datenordner_offen()?;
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
    let neu = antwort(app, &zustand.datenordner_offen()?, einstellungen.aussehen, None);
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

/// Lässt den Nutzer eine Schriftdatei wählen, kopiert sie in den
/// Datenordner und setzt sie als Schrift.
#[tauri::command]
async fn schrift_hinzufuegen(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> Result<Option<AussehenAntwort>, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    daten.lies_einstellungen()?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Eigene Schrift wählen")
        .add_filter("Schriften", kaiserreich_kern::einstellungen::SCHRIFT_ENDUNGEN)
        .blocking_pick_file();
    let Some(quelle) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    let name = daten.uebernimm_schrift(&quelle)?;
    let einstellungen = zustand.aendere(|e| e.aussehen.eigene_schrift = Some(name))?;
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
    /// Tabs, mit denen ein gelöstes Fenster beginnt.
    tabs: Option<Sitzung>,
    allgemein: Allgemein,
    fenster: Fenster,
    tastenkuerzel: Tastenkuerzel,
}

#[tauri::command]
fn bedienung(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> Bedienung {
    let einstellungen = zustand.datenordner_offen().and_then(|d| d.lies_einstellungen()).unwrap_or_default();
    let hauptfenster = fenster.label() == HAUPTFENSTER;
    let mut angaben = einstellungen.fenster;
    zustand.geloeste_merken.store(angaben.geloeste_merken, Ordering::Relaxed);
    if hauptfenster {
        zustand.merke_modus(angaben.modus);
    } else {
        // Gelöste Fenster beginnen immer als gewöhnliches Fenster.
        angaben.modus = Fenstermodus::Fenster;
    }
    Bedienung {
        fenstername: fenster.label().to_string(),
        hauptfenster,
        tabs: sperre(&zustand.geloest).get(fenster.label()).map(Sitzungsfenster::tabs),
        allgemein: einstellungen.allgemein,
        fenster: angaben,
        tastenkuerzel: einstellungen.tastenkuerzel,
    }
}

/// Die Flächen aller angeschlossenen Bildschirme.
fn bildschirme(fenster: &WebviewWindow) -> Vec<Rechteck> {
    fenster
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| Rechteck { x: m.position().x, y: m.position().y, breite: m.size().width, hoehe: m.size().height })
        .collect()
}

/// Die Fläche eines Fensters auf dem Bildschirm.
fn flaeche_von(fenster: &WebviewWindow) -> Option<Rechteck> {
    let (ort, groesse) = (fenster.outer_position().ok()?, fenster.outer_size().ok()?);
    Some(Rechteck { x: ort.x, y: ort.y, breite: groesse.width, hoehe: groesse.height })
}

/// Hält fest, wo das Hauptfenster steht. Füllt es seinen Bildschirm, wird
/// ein Platz mittig auf diesem Bildschirm gemerkt, damit es beim nächsten
/// Start wieder dort erscheint.
fn erfasse_platz(fenster: &WebviewWindow, angaben: &mut Fenster) {
    if fenster.is_minimized().unwrap_or(false) {
        return;
    }
    let fuellt = angaben.modus != Fenstermodus::Fenster || fenster.is_maximized().unwrap_or(false);
    let platz = if fuellt {
        fenster.current_monitor().ok().flatten().map(|m| {
            let flaeche = Rechteck { x: m.position().x, y: m.position().y, breite: m.size().width, hoehe: m.size().height };
            let punkte = |wert: u32| (f64::from(wert) * m.scale_factor()).round() as u32;
            flaeche.mittig(punkte(angaben.breite), punkte(angaben.hoehe))
        })
    } else {
        fenster.outer_position().ok().map(|ort| (ort.x, ort.y))
    };
    if let Some((x, y)) = platz {
        angaben.x = Some(x);
        angaben.y = Some(y);
    }
}

/// Hält Platz, Größe und „maximiert“ fest. Die Größe gilt nur im Modus „Fenster“.
fn erfasse_groesse(fenster: &WebviewWindow, angaben: &mut Fenster) {
    erfasse_platz(fenster, angaben);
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

fn wende_modus_an<R: Runtime>(fenster: &WebviewWindow<R>, modus: Fenstermodus, maximiert: bool) {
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

/// Ein Fenster meldet, ob es ungespeicherte Änderungen hat.
#[tauri::command]
fn fenster_ungespeichert(fenster: WebviewWindow, zustand: State<'_, Zustand>, offen: bool) {
    let mut liste = sperre(&zustand.ungespeichert);
    if offen {
        liste.insert(fenster.label().to_string(), None);
    } else {
        liste.remove(fenster.label());
    }
}

/// Ob ein anderes Fenster als dieses noch ungespeicherte Änderungen hat.
#[tauri::command]
fn fenster_anderswo_ungespeichert(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> bool {
    sperre(&zustand.ungespeichert).keys().any(|name| name != fenster.label())
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Schliessantwort {
    /// Die Frage ist angekommen, der Mensch entscheidet noch.
    Gehoert,
    Ja,
    Nein,
}

/// Die Antwort eines Fensters auf „schliessen_bitte“.
#[tauri::command]
fn fenster_schliessfrage(fenster: WebviewWindow, zustand: State<'_, Zustand>, antwort: Schliessantwort) {
    match antwort {
        Schliessantwort::Gehoert => {
            if let Some(gefragt) = sperre(&zustand.ungespeichert).get_mut(fenster.label()) {
                *gefragt = None;
            }
        }
        Schliessantwort::Nein => {
            zustand.will_enden.store(false, Ordering::Relaxed);
            // Die App bleibt offen: Was andere Fenster schon verworfen haben, gilt dort wieder als offen.
            melde(fenster.app_handle(), "schliessen_abgebrochen", "app", ());
        }
        Schliessantwort::Ja => {
            let leer = {
                let mut liste = sperre(&zustand.ungespeichert);
                liste.remove(fenster.label());
                liste.is_empty()
            };
            if !zustand.will_enden.load(Ordering::Relaxed) {
                let _ = fenster.close();
            } else if leer && let Some(haupt) = fenster.app_handle().get_webview_window(HAUPTFENSTER) {
                let _ = haupt.close();
            }
        }
    }
}

/// So lange hat ein Fenster Zeit, die Frage vor dem Schließen anzunehmen.
/// Antwortet es nicht, hängt es, und das nächste Schließen gilt.
const ANTWORTZEIT: Duration = Duration::from_secs(3);

/// Welche Fenster vor dem Schließen von `name` gefragt werden müssen. Leer
/// heißt: Es darf schließen. Mit dem Hauptfenster endet die ganze App,
/// deshalb zählen dort alle.
fn zu_fragen(liste: &mut HashMap<String, Option<Instant>>, name: &str, jetzt: Instant) -> Vec<String> {
    let mut namen: Vec<String> = liste.keys().filter(|n| name == HAUPTFENSTER || *n == name).cloned().collect();
    namen.sort();
    if namen.iter().any(|n| liste[n].is_some_and(|seit| jetzt.duration_since(seit) > ANTWORTZEIT)) {
        return Vec::new();
    }
    for n in &namen {
        liste.entry(n.clone()).and_modify(|seit| *seit = seit.or(Some(jetzt)));
    }
    namen
}

#[tauri::command]
fn fenster_aktion(fenster: WebviewWindow, zustand: State<'_, Zustand>, aktion: Fensteraktion) {
    // Vor „Schließen“ hat das Fenster selbst schon gespeichert oder gefragt.
    if matches!(aktion, Fensteraktion::Schliessen) {
        sperre(&zustand.ungespeichert).remove(fenster.label());
    }
    let _ = match aktion {
        Fensteraktion::Minimieren => fenster.minimize(),
        Fensteraktion::Maximieren if fenster.is_maximized().unwrap_or(false) => fenster.unmaximize(),
        Fensteraktion::Maximieren => fenster.maximize(),
        Fensteraktion::Schliessen => fenster.close(),
    };
}

/// Öffnet ein gelöstes Fenster mit den gegebenen Tabs. `zeiger` ist die
/// Stelle, an der ein Tab losgelassen wurde; sonst gilt der gemerkte Platz,
/// sofern sein Bildschirm noch da ist.
fn oeffne_geloest(app: &AppHandle, zustand: &Zustand, inhalt: Sitzungsfenster, zeiger: Option<(f64, f64)>) -> Result<(), Fehler> {
    let name = format!("fenster-{}", zustand.zaehler.fetch_add(1, Ordering::Relaxed) + 1);
    let fehler = |e: tauri::Error| Fehler::Fenster { grund: e.to_string() };
    let mut bauer = WebviewWindowBuilder::new(app, &name, WebviewUrl::App("index.html".into()))
        .title(if testversion::AN { "TESTVERSION Kaiserreich" } else { "Kaiserreich" })
        .inner_size(f64::from(inhalt.breite), f64::from(inhalt.hoehe))
        .min_inner_size(640.0, 480.0)
        .decorations(false)
        .shadow(true)
        // Bilder lassen sich in den Editor ziehen; das übernimmt die Seite selbst.
        .disable_drag_drop_handler()
        .visible(false)
        .additional_browser_args(BROWSER_SCHALTER);
    if let Some((x, y)) = zeiger {
        bauer = bauer.position(x - 120.0, y - 20.0);
    }
    if let Some(ordner) = testversion::fensterdaten().or_else(|| zustand.ort().as_ref().and_then(fensterdaten)) {
        bauer = bauer.data_directory(ordner);
    }
    sperre(&zustand.geloest).insert(name.clone(), inhalt.clone());
    let fenster = bauer.build().map_err(|e| {
        sperre(&zustand.geloest).remove(&name);
        fehler(e)
    })?;
    if let (None, Some(x), Some(y)) = (zeiger, inhalt.x, inhalt.y) {
        let gemerkt = Rechteck { x, y, breite: inhalt.breite, hoehe: inhalt.hoehe };
        if let Some((x, y)) = sichtbarer_platz(&gemerkt, &bildschirme(&fenster)) {
            let _ = fenster.set_position(PhysicalPosition::new(x, y));
        }
    }
    if inhalt.maximiert {
        let _ = fenster.maximize();
    }
    let _ = fenster.show();
    Ok(())
}

/// Die gelösten Fenster, wie sie jetzt sind: Tabs aus ihrer letzten Meldung,
/// Platz und Größe frisch abgelesen.
fn aktuelle_fenster<R: Runtime>(app: &AppHandle<R>, zustand: &Zustand) -> Vec<Sitzungsfenster> {
    let mut geloest = sperre(&zustand.geloest);
    let mut namen: Vec<String> = geloest.keys().cloned().collect();
    let nummer = |name: &String| name.rsplit('-').next().and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
    namen.sort_by_key(nummer);
    let mut liste = Vec::new();
    for name in namen {
        let Some(eintrag) = geloest.get_mut(&name) else { continue };
        if let Some(fenster) = app.get_webview_window(&name) {
            if !fenster.is_minimized().unwrap_or(false) {
                eintrag.maximiert = fenster.is_maximized().unwrap_or(false);
                if !eintrag.maximiert {
                    if let Ok(ort) = fenster.outer_position() {
                        eintrag.x = Some(ort.x);
                        eintrag.y = Some(ort.y);
                    }
                    if let (Ok(groesse), Ok(faktor)) = (fenster.inner_size(), fenster.scale_factor()) {
                        let logisch = groesse.to_logical::<f64>(faktor);
                        eintrag.breite = logisch.width.round() as u32;
                        eintrag.hoehe = logisch.height.round() as u32;
                    }
                }
            }
        }
        liste.push(eintrag.clone());
    }
    liste
}

/// Schreibt die Sitzung: die Tabs des Hauptfensters und die gelösten Fenster.
/// Solange die Fenster vom letzten Mal noch nicht wieder offen sind, bleiben
/// sie in der Datei, wie sie waren.
fn schreibe_sitzung<R: Runtime>(app: &AppHandle<R>, zustand: &Zustand) {
    let Some(mut sitzung) = sperre(&zustand.haupt_sitzung).clone() else {
        return;
    };
    let Ok(daten) = zustand.datenordner_offen() else {
        return;
    };
    sitzung.fenster = if !zustand.geloeste_merken.load(Ordering::Relaxed) {
        Vec::new()
    } else if zustand.wiederhergestellt.load(Ordering::Relaxed) {
        aktuelle_fenster(app, zustand)
    } else {
        daten.lies_sitzung().map(|s| s.fenster).unwrap_or_default()
    };
    let _ = daten.speichere_sitzung(&sitzung);
}

/// Öffnet die gelösten Fenster vom letzten Mal wieder. Das Hauptfenster ruft
/// das einmal auf, sobald die Arbeitsfläche betreten wird.
#[tauri::command]
async fn fenster_wiederherstellen(fenster: WebviewWindow, zustand: State<'_, Zustand>) -> Result<usize, Fehler> {
    if fenster.label() != HAUPTFENSTER || zustand.wiederhergestellt.swap(true, Ordering::Relaxed) {
        return Ok(0);
    }
    if !zustand.geloeste_merken.load(Ordering::Relaxed) {
        return Ok(0);
    }
    let app = fenster.app_handle();
    let gemerkt = zustand.datenordner()?.lies_sitzung().map(|s| s.fenster).unwrap_or_default();
    let mut anzahl = 0;
    for inhalt in gemerkt {
        if oeffne_geloest(app, &zustand, inhalt, None).is_ok() {
            anzahl += 1;
        }
    }
    // Das Hauptfenster bleibt vorn.
    let _ = fenster.set_focus();
    Ok(anzahl)
}

/// Ob sich die App gelöste Fenster über einen Neustart merkt.
#[tauri::command]
fn fenster_merken(app: AppHandle, zustand: State<'_, Zustand>, geloeste: bool) -> Result<bool, Fehler> {
    zustand.aendere(|e| e.fenster.geloeste_merken = geloeste)?;
    zustand.geloeste_merken.store(geloeste, Ordering::Relaxed);
    schreibe_sitzung(&app, &zustand);
    Ok(geloeste)
}

/// Wohin ein Tab gewandert ist, der aus einem Fenster gezogen wurde.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
enum Tabziel {
    /// In ein neues, eigenes Fenster.
    Neu,
    /// In ein anderes Fenster der App, über dem er losgelassen wurde.
    Fenster,
}

#[derive(Clone, Serialize)]
struct Tabgabe {
    /// Name des Fensters, das den Tab bekommt.
    an: String,
    seite: String,
}

/// Öffnet eine Seite in einem eigenen Fenster. Wurde der Tab über einem
/// anderen Fenster der App losgelassen, wandert er stattdessen dorthin.
#[tauri::command]
async fn fenster_loesen(fenster: WebviewWindow, zustand: State<'_, Zustand>, seite: String, x: Option<f64>, y: Option<f64>) -> Result<Tabziel, Fehler> {
    if !seite_gueltig(&seite) {
        return Err(Fehler::Fenster { grund: format!("Die Seite „{seite}“ gibt es nicht.") });
    }
    let app = fenster.app_handle();
    let zeiger = x.filter(|x| x.is_finite()).zip(y.filter(|y| y.is_finite()));
    if let Some((x, y)) = zeiger {
        // Die Oberfläche misst in Punkten ihres Bildschirms, Windows in Bildpunkten.
        let faktor = fenster.scale_factor().unwrap_or(1.0);
        let reihenfolge = sperre(&zustand.reihenfolge).clone();
        let stelle = |name: &str| reihenfolge.iter().position(|n| n == name).unwrap_or(usize::MAX);
        let mut andere: Vec<(String, Rechteck)> = app
            .webview_windows()
            .iter()
            .filter(|(name, f)| name.as_str() != fenster.label() && !f.is_minimized().unwrap_or(false))
            .filter_map(|(name, f)| flaeche_von(f).map(|flaeche| (name.clone(), flaeche)))
            .collect();
        andere.sort_by_key(|(name, _)| stelle(name));
        if let Some(ziel) = fenster_unter((x * faktor).round() as i64, (y * faktor).round() as i64, &andere) {
            melde(app, "tabgabe", fenster.label(), Tabgabe { an: ziel.to_string(), seite });
            if let Some(zielfenster) = app.get_webview_window(ziel) {
                let _ = zielfenster.set_focus();
            }
            return Ok(Tabziel::Fenster);
        }
    }
    oeffne_geloest(app, &zustand, Sitzungsfenster::mit_seite(&seite), zeiger)?;
    Ok(Tabziel::Neu)
}

/// Gibt die Tabs eines gelösten Fensters an das Hauptfenster zurück und
/// schließt das gelöste Fenster.
#[tauri::command]
fn fenster_andocken(fenster: WebviewWindow, seiten: Vec<String>) {
    if fenster.label() == HAUPTFENSTER {
        return;
    }
    let app = fenster.app_handle();
    sperre(&app.state::<Zustand>().ungespeichert).remove(fenster.label());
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
    let (modus, seit) = *sperre(&zustand.modus);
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

/// Was in der Testansicht festgehalten ist. Nur für die Spielleitung.
#[tauri::command]
fn versuche_laden(zustand: State<'_, Zustand>) -> Result<Versuche, Fehler> {
    Ok(zustand.datenordner()?.lies_einstellungen()?.versuche)
}

#[tauri::command]
fn versuch_speichern(zustand: State<'_, Zustand>, id: String, versuch: Versuch) -> Result<Versuche, Fehler> {
    Ok(zustand
        .aendere(|e| {
            e.versuche.insert(id, versuch);
        })?
        .versuche)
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
    pfad: String,
    art: Medienart,
    /// Ausgeschaltete Hintergründe zeigt das Menü nicht.
    an: bool,
    /// Frei gewählt, etwa der Name einer Kampagne. Leer: keine.
    markierung: String,
    /// Die bewegten Effekte zu diesem Bild, falls es welche gibt.
    effekte: Vec<kaiserreich_kern::effekte::Effekt>,
    /// Bei einem Video: das Bild für den Sparmodus.
    standbild: Option<String>,
    /// Bei einem Video: seine Fassung in 4K (0.5.3).
    vierk: Option<String>,
    /// Ob Spieler dieses Video bekommen (0.5.3).
    spieler: bool,
    /// Größe der Datei in Byte, bei einem Video.
    groesse: Option<u64>,
    /// Die lange Fassung, wenn sie hier liegt (0.5.4).
    lang: Option<kaiserreich_kern::hauptmenue::Langfassung>,
    /// Beim Spieler: wie groß die lange Fassung ist, die er laden kann.
    lang_angebot: Option<u64>,
    /// Ob er sie haben will; geladen ist sie erst mit `lang`.
    lang_gewuenscht: bool,
}

impl Hintergrund {
    fn neu(pfad: &std::path::Path, art: Medienart, an: bool, markierung: String) -> Self {
        Self { pfad: pfad.to_string_lossy().into_owned(), art, an, markierung, effekte: kaiserreich_kern::effekte::lies(pfad), standbild: None, vierk: None, spieler: false, groesse: None, lang: None, lang_angebot: None, lang_gewuenscht: false }
    }

    fn aus(h: kaiserreich_kern::hauptmenue::Menuehintergrund) -> Self {
        let text = |p: &std::path::PathBuf| p.to_string_lossy().into_owned();
        let groesse = (h.art == Medienart::Video).then(|| std::fs::metadata(&h.pfad).map(|m| m.len()).ok()).flatten();
        Self { standbild: h.standbild.as_ref().map(text), vierk: h.vierk.as_ref().map(text), spieler: h.spieler, groesse, ..Self::neu(&h.pfad, h.art, h.an, h.markierung) }
    }
}

/// Speichert die Effekte zu einem Hintergrundbild und sagt allen Fenstern Bescheid.
#[tauri::command]
fn effekte_speichern(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String, effekte: Vec<kaiserreich_kern::effekte::Effekt>) -> Result<Vec<kaiserreich_kern::effekte::Effekt>, Fehler> {
    let daten = zustand.datenordner()?;
    let gespeichert = {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.speichere_effekte(std::path::Path::new(&pfad), effekte)?
    };
    melde_menue(fenster.app_handle(), &daten);
    Ok(gespeichert)
}

/// Alles, was das Hauptmenü zum Anzeigen braucht.
#[derive(Clone, Serialize)]
struct MenueAntwort {
    einstellung: Hauptmenue,
    /// Was das Menü zeigt: eingeschaltet und passend zur gewählten Markierung.
    hintergruende: Vec<Hintergrund>,
    /// Alle Hintergründe in ihrer Reihenfolge, für die Verwaltung.
    alle: Vec<Hintergrund>,
    /// Wo die Hintergründe liegen.
    ordner: String,
    /// Musikstücke aus dem Ordner musik/hauptmenue des Datenordners.
    musik: Vec<String>,
    /// Wo dieser Ordner liegt, damit man weiß, wohin die Musik gehört.
    musik_ordner: String,
}

fn menue_antwort(app: &AppHandle, daten: &Datenordner, einstellung: Hauptmenue) -> MenueAntwort {
    let text = |p: &std::path::Path| p.to_string_lossy().into_owned();
    let _ = app;
    let angebote = daten.langfassungen_im_angebot();
    let alle: Vec<Hintergrund> = daten
        .alle_menue_hintergruende()
        .into_iter()
        .map(|h| {
            let lang = daten.lang_zu(&h.pfad);
            let angebot = h.pfad.file_name().and_then(|n| angebote.get(n.to_string_lossy().as_ref())).copied();
            Hintergrund { lang, lang_angebot: angebot.map(|a| a.0), lang_gewuenscht: angebot.is_some_and(|a| a.1), ..Hintergrund::aus(h) }
        })
        .collect();
    let mit_lang: Vec<String> = alle.iter().filter(|h| h.an && h.lang.is_some()).filter_map(|h| std::path::Path::new(&h.pfad).file_name()).map(|n| n.to_string_lossy().into_owned()).collect();
    let einstellung = einstellung.uebernimm_lang(mit_lang.iter().map(String::as_str));
    let filter = kaiserreich_kern::dateiname::vergleichsform(&kaiserreich_kern::hauptmenue::markierung(&einstellung.markierung));
    let hintergruende =
        alle.iter().filter(|h| h.an && (filter.is_empty() || kaiserreich_kern::dateiname::vergleichsform(&h.markierung) == filter)).cloned().collect();
    let musik = daten.menue_musik();
    MenueAntwort {
        einstellung,
        hintergruende,
        alle,
        ordner: text(&daten.menue_ordner()),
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
/// Ordner der Hintergründe, mit der angegebenen Markierung. Liefert, wie
/// viele dazugekommen sind.
#[tauri::command]
async fn menue_hintergruende_hinzufuegen(fenster: WebviewWindow, zustand: State<'_, Zustand>, markierung: Option<String>) -> Result<usize, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Hintergründe für das Hauptmenü wählen")
        .add_filter("Bilder und Videos", &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp", "mp4", "webm"])
        .blocking_pick_files()
        .unwrap_or_default();
    let mut anzahl = 0;
    for quelle in wahl.into_iter().filter_map(|w| w.into_path().ok()) {
        let _schreiben = sperre(&zustand.schreibsperre);
        // Erst die Sperre, dann das Bild: So reist es nie, bevor es jemand freigibt (0.6.27).
        if let Ok(welt) = kaiserreich_kern::spielerwelt::Weltordner::neu(&daten) {
            let da = welt.lies()?;
            let neu = kaiserreich_kern::aussehensfreigaben::sperre_neuen(&da, &daten.menue_zielname(&quelle));
            welt.speichere(&da, &neu, kaiserreich_kern::bogen::Schreiber { wer: "spielleitung", geraet: &regelbefehle::geraetekennung(&zustand)? })?;
        }
        daten.uebernimm_menue_hintergrund(&quelle, markierung.as_deref().unwrap_or_default())?;
        anzahl += 1;
    }
    if anzahl > 0 {
        bogenreisen::vormerken(&zustand);
        melde_menue(app, &daten);
    }
    Ok(anzahl)
}

/// Lässt den Nutzer das Standbild zu einem Video wählen. Liefert, ob er eins gewählt hat.
#[tauri::command]
async fn menue_standbild_waehlen(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String) -> Result<bool, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Standbild für das Video wählen")
        .add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "avif", "gif", "bmp"])
        .blocking_pick_file();
    let Some(quelle) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(false) };
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.setze_standbild(std::path::Path::new(&pfad), &quelle)?;
    }
    melde_menue(app, &daten);
    Ok(true)
}

#[tauri::command]
fn menue_standbild_entfernen(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.entferne_standbild(std::path::Path::new(&pfad))?;
    }
    melde_menue(fenster.app_handle(), &daten);
    Ok(())
}

/// Lässt den Nutzer die 4K-Fassung eines Videos wählen. Liefert, ob er eine gewählt hat.
#[tauri::command]
async fn menue_vierk_waehlen(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String) -> Result<bool, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let wahl = app.dialog().file().set_title("4K-Fassung des Videos wählen").add_filter("Videos", &["mp4", "webm"]).blocking_pick_file();
    let Some(quelle) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(false) };
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.setze_vierk(std::path::Path::new(&pfad), &quelle)?;
    }
    melde_menue(app, &daten);
    Ok(true)
}

#[tauri::command]
fn menue_vierk_entfernen(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.entferne_vierk(std::path::Path::new(&pfad))?;
    }
    melde_menue(fenster.app_handle(), &daten);
    Ok(())
}

/// Lässt den Nutzer den Ordner mit der langen Fassung eines Videos wählen
/// (0.5.4). Liefert, ob er einen gewählt hat.
#[tauri::command]
async fn menue_lang_waehlen(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String) -> Result<bool, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    let wahl = app.dialog().file().set_title("Ordner mit der interaktiven Fassung wählen (darin film.mp4)").blocking_pick_folder();
    let Some(quelle) = wahl.and_then(|w| w.into_path().ok()) else { return Ok(false) };
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.setze_lang(std::path::Path::new(&pfad), &quelle)?;
    }
    melde_menue(app, &daten);
    Ok(true)
}

#[tauri::command]
fn menue_lang_entfernen(fenster: WebviewWindow, zustand: State<'_, Zustand>, pfad: String) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.entferne_lang(std::path::Path::new(&pfad))?;
    }
    melde_menue(fenster.app_handle(), &daten);
    Ok(())
}

/// Übernimmt Reihenfolge, an und aus und die Markierungen der Hintergründe.
#[tauri::command]
fn menue_hintergruende_ordnen(
    fenster: WebviewWindow,
    zustand: State<'_, Zustand>,
    liste: Vec<kaiserreich_kern::hauptmenue::Listeneintrag>,
) -> Result<MenueAntwort, Fehler> {
    let app = fenster.app_handle();
    let daten = zustand.datenordner()?;
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.ordne_menue_hintergruende(liste)?;
    }
    melde_menue(app, &daten);
    let einstellung = daten.lies_einstellungen().map(|e| e.hauptmenue).unwrap_or_default();
    Ok(menue_antwort(app, &daten, einstellung))
}

/// Die zuletzt offenen Tabs, für „Weiter“ im Hauptmenü.
#[tauri::command]
fn sitzung(zustand: State<'_, Zustand>) -> Option<Sitzung> {
    zustand.datenordner().ok()?.lies_sitzung()
}

#[tauri::command]
fn sitzung_speichern(fenster: WebviewWindow, zustand: State<'_, Zustand>, sitzung: Sitzung) -> Result<(), Fehler> {
    let Some(sitzung) = sitzung.bereinigt() else {
        return Ok(());
    };
    if fenster.label() == HAUPTFENSTER {
        *sperre(&zustand.haupt_sitzung) = Some(sitzung);
    } else if let Some(eintrag) = sperre(&zustand.geloest).get_mut(fenster.label()) {
        *eintrag = eintrag.clone().mit_tabs(sitzung);
    }
    schreibe_sitzung(fenster.app_handle(), &zustand);
    Ok(())
}

/// Im Stick-Modus bleibt auch der Zwischenspeicher der Fenster auf dem
/// Stick. Auf dem fremden PC wird nichts hinterlassen.
fn fensterdaten(ort: &Datenort) -> Option<std::path::PathBuf> {
    (ort.art == Ortsart::Stick).then(|| ort.pfad.join(".app").join("fenster"))
}

/// Was vor jedem Ende der App festgehalten wird: Fenstergröße, offene Tabs
/// und die Nutzungszeit. Danach wird nichts mehr gemerkt.
fn merke_vor_dem_ende(app: &AppHandle, zustand: &Zustand) {
    if let Some(haupt) = app.get_webview_window(HAUPTFENSTER) {
        let _ = zustand.aendere(|e| erfasse_groesse(&haupt, &mut e.fenster));
    }
    schreibe_sitzung(app, zustand);
    berichtbefehle::zaehle_nutzung(zustand);
    sammlerbefehle::zum_schluss(zustand);
    zustand.endet.store(true, Ordering::Relaxed);
    zustand.export_abbruch.store(true, Ordering::Relaxed);
}

/// Beendet die App und startet die .exe an dieser Stelle neu. Gebraucht
/// nach einem Update. Gesichert wurde kurz davor schon.
fn starte_neu(app: &AppHandle, exe: &std::path::Path) {
    let zustand = app.state::<Zustand>();
    merke_vor_dem_ende(app, &zustand);
    drop(sperre(&zustand.sicherungssperre));
    let _ = std::process::Command::new(exe).args(std::env::args_os().skip(1)).spawn();
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    testversion::sperre_ein();
    berichtbefehle::richte_absturzmeldung_ein();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Nur aus der Hülle genutzt, für Verweise nach außen; die Oberfläche hat keine eigenen Rechte daran.
        .plugin(tauri_plugin_opener::init())
        // Bilder, Videos und Musik aus dem Datenordner, bei Bedarf entschlüsselt.
        .register_asynchronous_uri_scheme_protocol("medien", |umfeld, anfrage, antworter| {
            let app = umfeld.app_handle().clone();
            std::thread::spawn(move || antworter.respond(medien::beantworte(&app.state::<Zustand>(), &anfrage)));
        })
        .setup(|app| {
            let (umgebung, ort) = testversion::umgebung_und_ort();
            berichtbefehle::merke_ort(ort.as_ref().map(|o| o.pfad.clone()));
            berichtbefehle::merke_app(app.handle());
            let angaben = ort
                .as_ref()
                .and_then(|o| Datenordner::neu(&o.pfad).lies_einstellungen().ok())
                .map(|e| e.fenster)
                .unwrap_or_default();

            let fenster = app.config().app.windows.first().expect("Hauptfenster fehlt in tauri.conf.json").clone();
            // Das Fenster entsteht unsichtbar, rückt auf seinen Bildschirm von
            // zuletzt und zeigt sich erst dann.
            let mut bauer = WebviewWindowBuilder::from_config(app.handle(), &fenster)?
                .inner_size(f64::from(angaben.breite), f64::from(angaben.hoehe))
                .visible(false);
            if let Some(ordner) = testversion::fensterdaten().or_else(|| ort.as_ref().and_then(fensterdaten)) {
                bauer = bauer.data_directory(ordner);
            }
            if testversion::AN {
                bauer = bauer.title("TESTVERSION Kaiserreich");
            }
            let haupt = bauer.build()?;
            if let (Some(x), Some(y)) = (angaben.x, angaben.y) {
                // Ist der Bildschirm von zuletzt nicht mehr da, bleibt das Fenster
                // mittig auf dem Hauptbildschirm.
                let gemerkt = Rechteck { x, y, breite: angaben.breite, hoehe: angaben.hoehe };
                if bildschirm_fuer(&gemerkt, &bildschirme(&haupt)).is_some() {
                    let _ = haupt.set_position(PhysicalPosition::new(x, y));
                }
            }
            wende_modus_an(&haupt, angaben.modus, angaben.maximiert);
            let _ = haupt.show();
            let _ = haupt.set_focus();

            app.manage(Zustand::neu(umgebung, ort, angaben.geloeste_merken));
            {
                let zustand = app.state::<Zustand>();
                // Bleibt dieses Gerät angemeldet, ist die App offen, bevor das Fenster fragt.
                schutzbefehle::melde_gemerkt_an(&zustand);
                updatebefehle::raeume_beim_start_auf(&zustand);
            }
            berichtbefehle::miss_nutzung(app.handle());
            updatebefehle::pruefe_beim_start(app.handle());
            dienstbefehle::starte_taegliche_ruecksicherung(app.handle().clone());
            fernbefehle::starte_wache(app.handle().clone());
            livebefehle::starte_sender(app.handle().clone());
            cloudbefehle::starte_wache(app.handle().clone());
            bogenreisen::starte_wache(app.handle().clone());
            wecker::starte(app.handle().clone());
            geraetebefehle::starte_wache(app.handle().clone());
            feedbackbefehle::starte_wache(app.handle().clone());
            wikitextbefehle::starte_wache(app.handle().clone());
            sitzungsbefehle::starte_wache(app.handle().clone());
            sammlerbefehle::starte(app.handle().clone());
            kizaehler::starte_nachmelden(app.handle().clone());

            // Die Sicherung beim Start läuft nebenher, damit das Fenster sofort
            // da ist. Sie wartet, bis die Wikis gelesen sind (höchstens eine
            // Minute), damit sich beides nicht gegenseitig ausbremst.
            let griff = app.handle().clone();
            std::thread::spawn(move || {
                let zustand = griff.state::<Zustand>();
                let an = zustand.datenordner_offen().and_then(|d| d.lies_einstellungen()).map(|e| e.sicherung.beim_start).unwrap_or(true);
                if an {
                    let warten = Instant::now();
                    while !zustand.wiki_bereit.load(Ordering::Relaxed) && warten.elapsed() < Duration::from_secs(60) {
                        std::thread::sleep(Duration::from_millis(250));
                    }
                    let beginn = Instant::now();
                    let _ = sichere(&zustand, Anlass::Start);
                    sperre(&zustand.startzeiten).sicherung_ms = Some(beginn.elapsed().as_millis() as u64);
                    if let Ok(stand) = sicherungsstand(&zustand) {
                        melde(&griff, "sicherung", "app", stand);
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|fenster, ereignis| {
            let app = fenster.app_handle();
            // Ist etwas ungespeichert, fragt erst das Fenster nach (0.4.7).
            if let WindowEvent::CloseRequested { api, .. } = ereignis {
                let zustand = app.state::<Zustand>();
                if !zustand.endet.load(Ordering::Relaxed) {
                    let fragen = zu_fragen(&mut sperre(&zustand.ungespeichert), fenster.label(), Instant::now());
                    if !fragen.is_empty() {
                        api.prevent_close();
                        zustand.will_enden.store(fenster.label() == HAUPTFENSTER, Ordering::Relaxed);
                        if let Some(erstes) = app.get_webview_window(&fragen[0]) {
                            let _ = erstes.unminimize();
                            let _ = erstes.set_focus();
                        }
                        melde(app, "schliessen_bitte", "app", fragen);
                        return;
                    }
                }
            }
            match ereignis {
                // Beim Schließen des Hauptfensters Platz und Größe aller Fenster
                // für das nächste Mal merken.
                WindowEvent::CloseRequested { .. } if fenster.label() == HAUPTFENSTER => {
                    let zustand = app.state::<Zustand>();
                    // Läuft gerade ein Update, schließt es die App gleich selbst.
                    if zustand.endet.load(Ordering::Relaxed) {
                        return;
                    }
                    merke_vor_dem_ende(app, &zustand);
                    // Die Fenster verschwinden sofort, alles Weitere läuft noch zu Ende.
                    for offen in app.webview_windows().values() {
                        let _ = offen.hide();
                    }
                    let an = zustand.datenordner_offen().and_then(|d| d.lies_einstellungen()).map(|e| e.sicherung.beim_schliessen).unwrap_or(true);
                    if an {
                        let _ = sichere(&zustand, Anlass::Schliessen);
                    }
                    // Läuft noch eine Sicherung vom Start oder von Hand, endet die
                    // App erst, wenn sie fertig ist. Sonst bliebe eine halbe zurück.
                    drop(sperre(&zustand.sicherungssperre));
                }
                WindowEvent::Focused(true) => {
                    let zustand = app.state::<Zustand>();
                    let mut reihenfolge = sperre(&zustand.reihenfolge);
                    reihenfolge.retain(|name| name != fenster.label());
                    reihenfolge.insert(0, fenster.label().to_string());
                }
                // Mit dem Hauptfenster endet die App, auch wenn noch gelöste Fenster offen sind.
                WindowEvent::Destroyed if fenster.label() == HAUPTFENSTER => app.exit(0),
                WindowEvent::Resized(_) if fenster.label() == HAUPTFENSTER => pruefe_randlos(app),
                WindowEvent::Destroyed => {
                    let zustand = app.state::<Zustand>();
                    sperre(&zustand.ungespeichert).remove(fenster.label());
                    sperre(&zustand.reihenfolge).retain(|name| name != fenster.label());
                    // Ein von Hand geschlossenes Fenster kommt beim nächsten Start
                    // nicht wieder. Endet die ganze App, bleibt alles gemerkt.
                    if !zustand.endet.load(Ordering::Relaxed) && sperre(&zustand.geloest).remove(fenster.label()).is_some() {
                        schreibe_sitzung(app, &zustand);
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(mit_rollen(tauri::generate_handler![
            testversion::testversion_stand,
            testversion::testwelt_neustart,
            testversion::testwelt_ausfuehren,
            testversion::testwelt_abbrechen,
            testversion::testprotokoll,
            testversion::testprotokoll_speichern,
            testversion::testlaeufe,
            kibefehle::ki_stand,
            kibefehle::ki_schluessel_speichern,
            kibefehle::ki_schluessel_entfernen,
            kibefehle::ki_limits_setzen,
            kibefehle::ki_verbindung_pruefen,
            kibefehle::ki_testfrage,
            kibefehle::ki_probelauf,
            kibefehle::ki_schalter,
            kibefehle::ki_einschalten,
            kizaehler::ki_zaehler,
            kizaehler::ki_gemeinsames_limit,
            kigespraech::ki_gespraech,
            kigespraech::ki_gespraech_einlesen,
            kigespraech::ki_gespraech_figur,
            kigespraech::ki_gespraech_blatt,
            kigespraech::ki_gespraech_fragen,
            kigespraech::ki_gespraech_urteil,
            kigespraech::ki_gespraech_merken,
            kigespraech::ki_gespraech_vergessen,
            kigespraech::ki_gespraech_waehlen,
            kigespraech::ki_gespraech_loeschen,
            kiauftraege::ki_vorschau,
            kiauftraege::ki_starten,
            kiauftraege::blickwinkel::ki_blickwinkel_vorschau,
            kiauftraege::blickwinkel::ki_blickwinkel_einholen,
            kiauftraege::blickwinkel::ki_blickwinkel,
            kiauftraege::ki_abbrechen,
            kiauftraege::ki_auftraege,
            kiauftraege::ki_akte,
            kiauftraege::ki_annehmen,
            kiauftraege::ki_zuruecknehmen,
            kiauftraege::ki_bescheid,
            kiauftraege::ki_protokoll,
            kiauftraege::ki_messen,
            kiauftraege::ki_messstand,
            kiverwaltung::ki_uebersicht,
            kiverwaltung::ki_entscheidungen,
            kiverwaltung::ki_entscheidung_speichern,
            kiverwaltung::ki_pruefstand,
            kiverwaltung::ki_profile,
            kiverwaltung::ki_profil_speichern,
            kiverwaltung::ki_profil_entfernen,
            kiverwaltung::ki_profil_aus_datei,
            kiverwaltung::ki_vorlagen,
            kiverwaltung::ki_vorlage_speichern,
            kiverwaltung::ki_vorlage_entfernen,
            kibilder::ki_artikelbilder,
            kibilder::ki_bildangaben,
            kibilder::ki_bild_annehmen,
            kibilder::ki_bildangabe_entfernen,
            kibilder::ki_bildangaben_beiseitelegen,
            kibilder::ki_figurbild_waehlen,
            kibilder::ki_figurbild_entfernen,
            kibilder::ki_figurdatei_waehlen,
            kibilder::ki_figurdatei_einlesen,
            kiverwaltung::ki_reaktionen,
            kiverwaltung::ki_reaktionen_setzen,
            dienstbefehle::dienst_stand,
            fernbefehle::konto_einladen,
            fernbefehle::dienst_konten,
            fernbefehle::dienst_konten_abgleichen,
            fernbefehle::dienst_konto_loeschen,
            fernbefehle::dienst_pflicht,
            fernbefehle::dienst_mail,
            fernbefehle::dienst_mail_speichern,
            fernbefehle::dienst_mail_probe,
            fernbefehle::spieler_server,
            fernbefehle::spieler_einladung_pruefen,
            fernbefehle::spieler_einladung_annehmen,
            fernbefehle::spieler_reset_anfordern,
            fernbefehle::spieler_reset,
            fernbefehle::spieler_geraete,
            fernbefehle::spieler_geraet_umbenennen,
            fernbefehle::spieler_geraete_abmelden,
            fernbefehle::spieler_lage,
            fernbefehle::spieler_alte_daten_oeffnen,
            fernbefehle::pflichtversion,
            archivbefehle::archiv_hochladen,
            archivbefehle::archiv_lage,
            archivbefehle::archiv_konten,
            archivbefehle::spieler_archiv_abgleichen,
            archivbefehle::spieler_langfassung,
            livebefehle::live_stand,
            wecker::live_verbunden,
            livebefehle::live_einstellen,
            cloudbefehle::cloud_stand,
            cloudbefehle::cloud_einstellen,
            cloudbefehle::cloud_abgleichen,
            cloudbefehle::cloud_konten,
            geraetebefehle::geraete_stand,
            geraetebefehle::geraete_abgleichen,
            geraetebefehle::geraete_einrichten,
            geraetebefehle::geraete_konflikte,
            geraetebefehle::geraete_konflikt_loesen,
            geraetebefehle::geraete_ersetzt,
            geraetebefehle::geraete_ersetzt_zurueck,
            geraetebefehle::geraete_ersetzt_vergessen,
            geraetebefehle::alte_ordner,
            geraetebefehle::alter_ordner_vorschau,
            geraetebefehle::alter_ordner_uebernehmen,
            feedbackbefehle::feedback_bildschirmfoto,
            feedbackbefehle::feedback_bild_einfuegen,
            feedbackbefehle::feedback_bild_entfernen,
            feedbackbefehle::feedback_entwurf_verwerfen,
            feedbackbefehle::feedback_senden,
            feedbackbefehle::feedback_ausgang_stand,
            feedbackbefehle::feedback_liste,
            feedbackbefehle::feedback_abholen,
            feedbackbefehle::feedback_bild,
            feedbackbefehle::feedback_status,
            feedbackbefehle::feedback_loeschen,
            postfachbefehle::postfach_liste,
            postfachbefehle::postfach_abholen,
            postfachbefehle::postfach_notiz_status,
            postfachbefehle::postfach_kommentar,
            postfachbefehle::postfach_bogen_status,
            postfachbefehle::postfach_bogen_passt,
            postfachbefehle::artikel_kommentare,
            postfachbefehle::kommentar_freigaben,
            postfachbefehle::kommentar_schreiben,
            postfachbefehle::kommentar_loeschen,
            livebefehle::hinweisdauer_setzen,
            livebefehle::statistikkacheln_setzen,
            livebefehle::bogenplaetze_setzen,
            livebefehle::bogenstern_setzen,
            druckbefehle::bogen_als_pdf,
            updatebefehle::app_versionsnotizen,
            updatebefehle::app_patchnotes,
            dienstbefehle::dienst_einrichten,
            dienstbefehle::dienst_entfernen,
            dienstbefehle::dienst_ruecksichern,
            dienstbefehle::dienst_zurueckspielen,
            app_info,
            datenort,
            datenordner_waehlen,
            datenordner_standard,
            arbeitsbereiche,
            arbeitsbereich_anlegen,
            arbeitsbereich_aendern,
            arbeitsbereich_loeschen,
            papierkorb,
            papierkorb_wiederherstellen,
            papierkorb_loeschen,
            papierkorb_leeren,
            menue_hintergrund_loeschen,
            sicherung,
            sicherung_jetzt,
            sicherung_einstellen,
            sicherungsordner_waehlen,
            sicherungsordner_standard,
            sicherung_loeschen,
            sicherung_zurueckspielen,
            bereichsplaetze,
            bereichsplatz_speichern,
            bereichsplatz_leeren,
            bereichsplatz_laden,
            schoner,
            schoner_speichern,
            schoner_bilder_hinzufuegen,
            schoner_bild_loeschen,
            einrichtung_abschliessen,
            einrichtungsbefehle::einrichtung_stand,
            einrichtungsbefehle::einrichtung_fortschritt,
            einrichtungsbefehle::einrichtung_anpassen,
            rueckfrage_laden_setzen,
            nicht_stoeren_setzen,
            debugbefehle::debug_system,
            debugbefehle::debug_bericht_vorschau,
            debugbefehle::debug_bericht_speichern,
            debugbefehle::debug_pruefen,
            debugbefehle::debug_suchindex_neu,
            debugbefehle::debug_vorschaubilder_neu,
            debugbefehle::debug_ordner_oeffnen,
            debugbefehle::protokoll_setzen,
            debugbefehle::protokoll_stand,
            debugbefehle::protokoll_melden,
            debugbefehle::fehlerhinweis_setzen,
            startseite_setzen,
            einstellungsliste_setzen,
            schutzbefehle::schutz_stand,
            schutzbefehle::schutz_einrichten,
            schutzbefehle::schutz_anmelden,
            kontenbefehle::konten_stand,
            kontenbefehle::konto_anlegen,
            kontenbefehle::konto_aendern,
            kontenbefehle::konto_sperren,
            kontenbefehle::konto_zuruecksetzen,
            kontenbefehle::konto_loeschen,
            kontenbefehle::konto_wiederherstellen,
            kontenbefehle::konto_endgueltig_loeschen,
            kontenbefehle::gruppe_anlegen,
            kontenbefehle::gruppe_umbenennen,
            kontenbefehle::gruppe_loeschen,
            kontenbefehle::spieler_anmelden,
            kontenbefehle::spieler_passwort_vergessen,
            kontenbefehle::spieler_konto,
            kontenbefehle::spieler_passwort_aendern,
            kontenbefehle::spieler_email,
            kontenbefehle::spieler_zweifaktor_beginnen,
            kontenbefehle::spieler_zweifaktor_bestaetigen,
            kontenbefehle::spieler_zweifaktor_entfernen,
            kontenbefehle::spielleitung_benennen,
            kontenbefehle::spielleitung_gruppen,
            kontenbefehle::ansicht_als,
            wikibefehle::wiki_freigaben_fuer,
            wikibefehle::wiki_sichten_setzen,
            schutzbefehle::schutz_ist_spielleitung,
            schutzbefehle::schutz_gemerkt_anmelden,
            schutzbefehle::schutz_passwort_vergessen,
            schutzbefehle::schutz_passwort_aendern,
            schutzbefehle::schutz_zweifaktor_beginnen,
            schutzbefehle::schutz_zweifaktor_bestaetigen,
            schutzbefehle::schutz_zweifaktor_entfernen,
            schutzbefehle::schutz_notfallcodes_erneuern,
            schutzbefehle::schutz_verschluesselung,
            schutzbefehle::schutz_entfernen,
            schutzbefehle::sperren,
            exportbefehle::export_stand,
            exportbefehle::export_ordner_waehlen,
            exportbefehle::export_starten,
            exportbefehle::export_abbrechen,
            einspielbefehle::einspielen_waehlen,
            einspielbefehle::einspielen_starten,
            einspielbefehle::einspielen_abbrechen,
            einspielbefehle::einspielen_ergebnis,
            kankabefehle::kanka_stand,
            kankabefehle::kanka_aufbau_waehlen,
            kankabefehle::kanka_zuordnung_waehlen,
            kankabefehle::kanka_import_starten,
            kankabefehle::kanka_abbrechen,
            kankabefehle::kanka_pruefliste,
            kankabefehle::kanka_vergleich,
            kankabefehle::kanka_entscheiden,
            kankabefehle::kanka_abgleich,
            kankabefehle::kanka_abgleich_entscheiden,
            kankabefehle::kanka_zuruecknehmen,
            kankabefehle::kanka_umzugsnachweis,
            kankabefehle::kanka_umzugsnachweis_speichern,
            debugbefehle::taeusche_offen,
            debugbefehle::tausch_loesen,
            kankabefehle::kanka_bericht,
            wikibefehle::wiki_uebersicht,
            wikibefehle::oeffne_adresse,
            wikibefehle::wiki_suche,
            wikibefehle::wiki_suchfilter,
            wikibefehle::wiki_liste,
            wikibefehle::wiki_artikel,
            wikibefehle::wiki_ki_export,
            wikibefehle::wiki_zuletzt,
            wikibefehle::wiki_kinder,
            wikibefehle::wiki_bild_sichern,
            wikibefehle::wiki_zufall,
            wikibefehle::wiki_bildmitte,
            wikibefehle::wiki_aufbau,
            wikibefehle::wiki_aufbau_speichern,
            wikibefehle::wiki_unter_umbenennen,
            wikibefehle::wiki_unter_verschieben,
            wikibefehle::wiki_zusammenlegen_vorschau,
            wikibefehle::wiki_zusammenlegen,
            wikibefehle::wiki_zusammenlegen_zurueck,
            wikibefehle::wiki_doppel,
            wikibefehle::wiki_zusammenfuehren_vorschau,
            wikibefehle::wiki_zusammenfuehren,
            wikibefehle::wiki_zusammenfuehren_zurueck,
            wikibefehle::wiki_artikel_umhaengen,
            wikibefehle::wiki_vorschlaege,
            wikibefehle::wiki_verlinkung,
            wikibefehle::wiki_verlinkung_speichern,
            wikibefehle::wiki_unverlinkte,
            wikibefehle::wiki_verlinken,
            wikibefehle::wiki_entlinken,
            wikibefehle::wiki_verweise_wechseln,
            wikibefehle::wiki_schlagworte_erzeugen,
            wikibefehle::wiki_schlagworte_pruefen,
            wikibefehle::wiki_schlagworte_uebernehmen,
            wikibefehle::wiki_familien_pruefen,
            wikibefehle::wiki_familien_uebernehmen,
            wikibefehle::wiki_familien_zuruecknehmen,
            wikibefehle::wiki_weltdaten_pruefen,
            wikibefehle::wiki_weltdaten_uebernehmen,
            wikibefehle::wiki_lebende_liste,
            wikibefehle::lese_ecke,
            paketbefehle::paket_stand,
            paketbefehle::paket_erstellen,
            paketbefehle::spielerordner_einrichten,
            paketbefehle::spielerpaket_oeffnen,
            paketbefehle::spielerpaket_einlesen,
            paketbefehle::spieler_zuwachs,
            wikibefehle::wiki_stammbaum,
            wikibefehle::wiki_stammbaum_speichern,
            wikibefehle::wiki_stammbaum_anlegen,
            wikibefehle::wiki_historikbaum,
            wikibefehle::wiki_historikbaum_speichern,
            wikibefehle::wiki_historikbaum_anlegen,
            wikibefehle::wiki_historik_ort,
            wikibefehle::wiki_historikzeile,
            wikibefehle::wiki_historik_tage,
            wikibefehle::wiki_artikelzeit_aus_tagen,
            wikibefehle::wiki_artikelzeit_setzen,
            wikibefehle::wiki_linie_knuepfen,
            wikibefehle::wiki_linie_neu_knuepfen,
            wikibefehle::wiki_linie_loesen,
            wikibefehle::wiki_rahmen_setzen,
            wikibefehle::wiki_platzhalter_umwandeln,
            wikibefehle::bild_speichern,
            praesentationsbefehle::praesentationen,
            praesentationsbefehle::praesentation,
            praesentationsbefehle::praesentationen_zu_artikel,
            praesentationsbefehle::praesentation_beilegen,
            praesentationsbefehle::praesentation_als_pdf,
            praesentationsbefehle::praesentationsordnung_speichern,
            praesentationsbefehle::praesentation_ablegen,
            praesentationsbefehle::praesentationen_waehlen,
            praesentationsbefehle::praesentation_speichern,
            praesentationsbefehle::praesentation_aendern,
            praesentationsbefehle::praesentation_wegwerfen,
            wikibefehle::lese_ecke_speichern,
            wikibefehle::grosse_lese_ecke,
            wikibefehle::wiki_listenblock,
            wikibefehle::wiki_listenabfrage,
            wikibefehle::wiki_listen,
            wikibefehle::wiki_listen_speichern,
            wikibefehle::wiki_entwurf,
            wikibefehle::wiki_entwurf_proben,
            wikibefehle::entwuerfe_liste,
            wikibefehle::wiki_basis,
            wikibefehle::wiki_bildpfad,
            wikibefehle::wiki_formular,
            wikibefehle::wiki_vorschau,
            wikibefehle::wiki_speichern,
            wikibefehle::wiki_leise_merken,
            wikibefehle::wiki_anlegen,
            wikibefehle::wiki_loeschen,
            wikibefehle::wiki_loeschen_viele,
            wikibefehle::wiki_leeren,
            wikibefehle::wiki_text_sichern,
            wikibefehle::wiki_zufallsdatum,
            wikibefehle::wiki_kalender,
            wikibefehle::wiki_kalenderblatt,
            wikibefehle::wiki_vorwaermen,
            wikibefehle::wiki_bildverwendungen,
            wikibefehle::wiki_bilddoppel,
            wikibefehle::wiki_bilddoppel_wegraeumen,
            wikibefehle::wiki_bildstellen,
            wikibefehle::entwurf_merken,
            wikibefehle::entwurf_holen,
            wikibefehle::entwurf_beiseitelegen,
            wikibefehle::entwurf_vergessen,
            sicherung_probe,
            wikibefehle::wiki_kalenderdatum,
            wikibefehle::wiki_festtermine,
            wikibefehle::wiki_kalender_speichern,
            wikibefehle::wiki_kalender_neu,
            wikibefehle::wiki_kalender_aus_datei,
            wikibefehle::wiki_bild_ablegen,
            wikibefehle::wiki_bild_waehlen,
            wikibefehle::wiki_bilder,
            wikibefehle::wiki_einstellungen_speichern,
            schutzbefehle::schutz_merken_beenden,
            updatebefehle::update_stand,
            updatebefehle::update_pruefen,
            updatebefehle::update_einstellen,
            updatebefehle::update_einspielen,
            updatebefehle::update_abbrechen,
            berichtbefehle::fehlerbericht,
            berichtbefehle::fehler_melden,
            berichtbefehle::fehlerbericht_gesehen,
            berichtbefehle::fehlerbericht_leeren,
            berichtbefehle::fehlerbericht_text,
            berichtbefehle::fehlerbericht_speichern,
            berichtbefehle::nutzung,
            sammlerbefehle::sammler_gelesen,
            sammlerbefehle::sammler_kalender,
            sammlerbefehle::sammler_zuletzt,
            sammlerbefehle::sammler_oft,
            sammlerbefehle::jahresrueckblick,
            sammlerbefehle::jahresrueckblick_sammeln,
            sammlerbefehle::zaehler_ansicht,
            raetselbefehle::raetsel_seite,
            raetselbefehle::raetsel_raten,
            raetselbefehle::raetsel_aufloesung,
            raetselbefehle::raetsel_abgleichen,
            raetselbefehle::raetsel_vorschlaege,
            raetselbefehle::raetsel_ausschluss,
            raetselbefehle::raetsel_ausschliessen,
            raetselbefehle::raetsel_tippstand,
            raetselbefehle::raetsel_tipps_einlesen,
            spielebefehle::spiele_seite,
            spielebefehle::spiele_hoeher,
            spielebefehle::spiele_hoeher_antworten,
            spielebefehle::spiele_raten,
            spielebefehle::spiele_raten_antworten,
            spielebefehle::spiele_namen,
            spielebefehle::spiele_kartenbild,
            spielebefehle::spiele_ratebild,
            spielebefehle::spiele_zeitstrahl,
            spielebefehle::spiele_zeitstrahl_beginnen,
            spielebefehle::spiele_zeitstrahl_legen,
            spielebefehle::spiele_blind,
            spielebefehle::spiele_blind_zahl,
            spielebefehle::spiele_blind_beginnen,
            spielebefehle::spiele_blind_code,
            spielebefehle::spiele_blind_setzen,
            spielebefehle::spiele_blind_abbrechen,
            spielebefehle::spiele_blind_loeschen,
            spielebefehle::spiele_rangliste,
            spielebefehle::spiele_wettlauf,
            spielebefehle::spiele_wettlauf_schritt,
            spielebefehle::spiele_jahr,
            spielebefehle::spiele_jahr_schaetzen,
            spielebefehle::spiele_vierer,
            spielebefehle::spiele_vierer_pruefen,
            spielebefehle::spiele_vorrat,
            spielebefehle::spiele_raetsel_einlesen,
            spielebefehle::spiele_abgleichen,
            regelbefehle::regelwerk_stand,
            regelbefehle::regelwerk_oeffentlich,
            regelbefehle::regelwerk_artikel,
            regelbefehle::regelwerk_entwurf_speichern,
            regelbefehle::regelwerk_pruefen,
            regelbefehle::regelwerk_uebernehmen,
            regelbefehle::regelwerk_einlesen,
            regelbefehle::regelwerk_fassung_holen,
            regelbefehle::regelwerk_verdraengt_erledigen,
            regelbefehle::regelwerk_rechnen,
            regelbefehle::regelwerk_muster,
            regelbefehle::regelwerk_datei_sichern,
            regelbefehle::boegen_vergleichen,
            kampagnenbefehle::kampagnen_stand,
            kampagnenbefehle::kampagne_datei,
            kampagnenbefehle::kampagne_bitte,
            kampagnenbefehle::kampagne_anlegen,
            kampagnenbefehle::kampagne_speichern,
            kampagnenbefehle::kampagne_regeln_einlesen,
            kampagnenbefehle::kampagne_werkzeuge_einlesen,
            kampagnenbefehle::kampagne_regeln_pruefen,
            kampagnenbefehle::kampagne_lage,
            kampagnenbefehle::kampagne_kartensicht,
            kampagnenbefehle::kampagne_reise,
            kampagnenbefehle::kampagne_ziele,
            kampagnenbefehle::kampagne_tage_verschieben,
            kampagnenbefehle::kampagne_wegwerfen,
            kampagnenbefehle::kampagne_platz_setzen,
            kampagnenbefehle::kampagne_wechselvorschau,
            kampagnenbefehle::kampagne_abschlussvorschau,
            kampagnenbefehle::kampagne_abschliessen,
            kampagnenbefehle::kampagne_wieder_oeffnen,
            kampagnenbefehle::beute_verteilen,
            kampagnenbefehle::beute_zuruecknehmen,
            kampagnenbefehle::beute_pruefen,
            kampagnenbefehle::kampagne_datei_waehlen,
            sitzungsbefehle::kampagne_ablage_waehlen,
            sitzungsbefehle::kampagne_ablage_zeigen,
            sitzungsbefehle::kampagne_ablage_oeffnen,
            sitzungsbefehle::kampagne_ablage_sichern,
            sitzungsbefehle::blog_stand,
            sitzungsbefehle::blog_beitrag_speichern,
            sitzungsbefehle::blatt_stand,
            sitzungsbefehle::blatt_speichern,
            sitzungsbefehle::buch_stand,
            tagebuchbefehle::tagebuch_stand,
            tagebuchbefehle::tagebuch_datum,
            tagebuchbefehle::tagebuch_speichern,
            tagebuchbefehle::tagebuch_loeschen,
            tagebuchbefehle::tagebuch_entscheiden,
            tagebuchbefehle::tagebuch_entwurf,
            sitzungsbefehle::buch_eintrag_speichern,
            sitzungsbefehle::buch_eintraege_einlesen,
            sitzungsbefehle::buch_eintraege_uebernehmen,
            sitzungsbefehle::buch_eintrag_loeschen,
            sitzungsbefehle::blog_beitrag_loeschen,
            sitzungsbefehle::blog_bild_waehlen,
            sitzungsbefehle::rueckgabe_lesen,
            sitzungsbefehle::rueckgabe_uebernehmen,
            sitzungsbefehle::rueckgabe_ansehen,
            sitzungsbefehle::rueckgabe_abhaken,
            unterschriftsbefehle::unterschriften_eigene,
            unterschriftsbefehle::unterschrift_abgeben,
            unterschriftsbefehle::unterschrift_vorlage,
            unterschriftsbefehle::unterschrift_vorlage_zurueck,
            unterschriftsbefehle::kampagne_paket_sichern,
            unterschriftsbefehle::kampagne_paket_lesen,
            unterschriftsbefehle::kampagne_paket_einlesen,
            sitzungsbefehle::kampagnentexte_stand,
            sitzungsbefehle::kampagnentexte_schalten,
            bogenbefehle::boegen_liste,
            bogenbefehle::bogen_lesen,
            bogenbefehle::bogen_anlegen,
            bogenbefehle::bogen_alten_lesen,
            bogenbefehle::bogen_bei_level,
            bogenbefehle::bogen_alten_anlegen,
            bogenbefehle::bogen_excel_vergleichen,
            bogenbefehle::bogen_excel_auffrischen,
            bogenbefehle::bogen_kacheln_lesen,
            bogenbefehle::bogen_kacheln_sichern,
            bogenbefehle::bogen_speichern,
            bogenbefehle::bogen_kopieren,
            bogenbefehle::bogen_wegwerfen,
            bogenbefehle::bogen_auf_null,
            bogenbefehle::bogen_bild_waehlen,
            bogenbefehle::bogen_pdf_waehlen,
            bogenbefehle::bogen_pdf_pfad,
            bogenbefehle::bogen_bild,
            bogenbefehle::bogen_pruefen,
            bogenbefehle::bogen_wunsch,
            bogenbefehle::bogen_wunsch_abbrechen,
            bogenbefehle::bogen_wunsch_anwenden,
            bogenbefehle::bogen_aufstieg,
            bogenbefehle::bogen_zauber_teilen,
            bogenbefehle::bogen_verlauf,
            bogenbefehle::bogen_umhaengen,
            weltbefehle::welt_stand,
            weltbefehle::welt_bild,
            weltbefehle::welt_fest,
            weltbefehle::fest_kopievorschau,
            weltbefehle::fest_kopieren,
            weltbefehle::bogen_lebenslauf,
            weltbefehle::welt_blume,
            weltbefehle::welt_profil,
            weltbefehle::charakter_stand,
            weltbefehle::charakter_festhalten,
            weltbefehle::charakter_feste,
            weltbefehle::welt_akten,
            weltbefehle::welt_akten_speichern,
            weltbefehle::welt_bild_waehlen,
            weltbefehle::welt_bilder_waehlen,
            weltbefehle::welt_rahmen_waehlen,
            weltbefehle::welt_verborgen,
            weltbefehle::welt_liste_einlesen,
            weltbefehle::spieler_uebersicht,
            weltbefehle::fassungen_umfang,
            bogenreisen::bogenreise_stand,
            bogenreisen::bogenreise_jetzt,
            wikitextbefehle::wikitexte_stand,
            wikitextbefehle::wikitexte_einschalten,
            wikitextbefehle::wikitexte_ausschalten,
            wikitextbefehle::ki_zusammenstellung,
            wikitextbefehle::ki_zusammenstellung_sichern,
            sammlerbefehle::wiki_statistik,
            sammlerbefehle::wiki_statistik_liste,
            sammlerbefehle::wiki_statistik_text,
            berichtbefehle::nutzung_bereich_setzen,
            speicherplaetze,
            speicherplatz_speichern,
            speicherplatz_leeren,
            speicherplatz_laden,
            fenster_wiederherstellen,
            fenster_merken,
            aussehen,
            aussehen_speichern,
            hintergrund_waehlen,
            schrift_hinzufuegen,
            bedienung,
            fenstermodus_setzen,
            fenster_aktion,
            fenster_ungespeichert,
            fenster_anderswo_ungespeichert,
            fenster_schliessfrage,
            fenster_loesen,
            fenster_andocken,
            tastenkuerzel_speichern,
            versuche_laden,
            versuch_speichern,
            seitenleiste_merken,
            hauptmenue,
            hauptmenue_speichern,
            weltbefehle::aussehen_frei,
            menue_hintergruende_hinzufuegen,
            menue_hintergruende_ordnen,
            menue_standbild_waehlen,
            menue_standbild_entfernen,
            menue_vierk_waehlen,
            menue_vierk_entfernen,
            menue_lang_waehlen,
            menue_lang_entfernen,
            effekte_speichern,
            sitzung,
            sitzung_speichern,
            wikibefehle::weltjahr,
            wikibefehle::weltjahr_setzen
        ]))
        .run(tauri::generate_context!())
        .expect("Kaiserreich konnte nicht gestartet werden");
}

/// Lässt jeden Befehl erst durch, wenn der Betrachter ihn aufrufen darf
/// (siehe `rollen`). Sonst antwortet der Kern mit „Das darf nur die
/// Spielleitung.“, ohne den Befehl auszuführen.
fn mit_rollen<R: tauri::Runtime>(befehle: impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static) -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
    move |invoke: tauri::ipc::Invoke<R>| {
        let erlaubt = {
            let webview = invoke.message.webview();
            let zustand = webview.state::<Zustand>();
            let betrachter = sperre(&zustand.betrachter);
            let befehl = invoke.message.command();
            let darf = rollen::darf(&betrachter, befehl);
            // In der Spieleransicht ändert niemand etwas an Bögen und Kampagnen (0.6.13).
            if rollen::AENDERT_BOEGEN.contains(&befehl) && sperre(&zustand.ansicht).is_some() {
                invoke.resolver.reject(Fehler::Regelwerk { grund: ansicht::NUR_ANSEHEN.into() });
                return true;
            }
            // Schritt 12d: Was das Wiki ändern kann, geht bald zu den Spielern.
            if darf && betrachter.ist_spielleiter() && livebefehle::aendert_wiki(befehl) {
                livebefehle::vormerken(&zustand);
            }
            // Schritt 12e: Was dem Konto gehört, geht bald in seine Cloud.
            if darf && cloudbefehle::aendert_persoenliches(befehl) {
                cloudbefehle::vormerken(&zustand);
            }
            darf
        };
        if !erlaubt {
            invoke.resolver.reject(Fehler::NurSpielleitung);
            return true;
        }
        befehle(invoke)
    }
}

#[cfg(test)]
mod tests {
    use super::{ANTWORTZEIT, HAUPTFENSTER, zu_fragen};
    use kaiserreich_kern::hauptmenue::seite_gueltig;
    use std::collections::HashMap;
    use std::time::{Duration, Instant};

    #[test]
    fn vor_dem_schliessen_wird_gefragt() {
        let jetzt = Instant::now();
        let mut liste = HashMap::from([("fenster-1".to_string(), None)]);
        assert!(zu_fragen(&mut liste, "fenster-2", jetzt).is_empty(), "nur das eigene Fenster zählt");
        assert_eq!(zu_fragen(&mut liste, HAUPTFENSTER, jetzt), ["fenster-1"], "mit dem Hauptfenster endet alles");
        // Noch einmal gedrückt, die Frage ist noch unterwegs: weiter warten.
        assert_eq!(zu_fragen(&mut liste, HAUPTFENSTER, jetzt + Duration::from_secs(1)), ["fenster-1"]);
        // Ein hängendes Fenster hält die App nicht für immer offen.
        assert!(zu_fragen(&mut liste, HAUPTFENSTER, jetzt + ANTWORTZEIT + Duration::from_secs(1)).is_empty());
        // Hat es die Frage angenommen, darf der Mensch sich Zeit lassen.
        liste.insert("fenster-1".into(), None);
        assert_eq!(zu_fragen(&mut liste, "fenster-1", jetzt + Duration::from_secs(60)), ["fenster-1"]);
    }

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
