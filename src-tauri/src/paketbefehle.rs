//! Befehle für das Spielerpaket (Schritt 10).
//!
//! Die Regeln stehen im Kern (`kern/src/spielerpaket.rs`). Die Spielleitung
//! erstellt je Spieler ein Paket. Der Spieler richtet an seinem PC einen
//! Datenordner „Kaiserreich-Daten“ ein, liest das Paket ein und meldet sich
//! an. Spätere Pakete liest er angemeldet ein; sein Eigenes bleibt.

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::{Datenort, Ortsart, merke_datenort};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::spielerpaket::{self, Eingelesen, Erstellt, NeuFuerDich, Paketstand};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::schutzbefehle::{Schutzantwort, melde_schutz, pruefe_wartezeit, zaehle};
use crate::{Zustand, geraet, melde, sperre};

/// So heißt der Ordner, den ein Spieler für seine Daten anlegt.
pub(crate) const SPIELERORDNER: &str = "Kaiserreich-Daten";

fn spielleitung(zustand: &Zustand) -> Result<kaiserreich_kern::datenordner::Datenordner, Fehler> {
    if sperre(&zustand.anmeldung).is_none() || sperre(&zustand.spieler).is_some() {
        return Err(Fehler::Gesperrt);
    }
    zustand.datenordner()
}

/// Wie es um das Paket eines Kontos steht.
#[tauri::command]
pub(crate) async fn paket_stand(
    zustand: State<'_, Zustand>,
    konto: Kennung,
) -> Result<Paketstand, Fehler> {
    let daten = spielleitung(&zustand)?;
    tauri::async_runtime::spawn_blocking(move || daten.paketstand(&konto))
        .await
        .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?
}

/// Erstellt das Spielerpaket in einem Ordner, den die Spielleitung wählt.
/// Liefert nichts, wenn sie abbricht.
#[tauri::command]
pub(crate) async fn paket_erstellen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    konto: Kennung,
    ganz: Option<bool>,
) -> Result<Option<Erstellt>, Fehler> {
    let daten = spielleitung(&zustand)?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Wohin soll das Spielerpaket?")
        .blocking_pick_folder();
    let Some(ordner) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    let jetzt = geraet::jetzt();
    let ganz = ganz.unwrap_or(false);
    let erstellt = tauri::async_runtime::spawn_blocking(move || {
        daten.bereite_raetsel(&kaiserreich_kern::raetsel::heute(kaiserreich_kern::nutzung::jetzt()))?;
        daten.erstelle_spielerpaket(&konto, &ordner, ganz, jetzt)
    })
    .await
    .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))??;
    melde(&app, "konten", "app", ());
    Ok(Some(erstellt))
}

/// Beim Spieler, vor dem ersten Paket: Er wählt einen Ort, dort entsteht
/// „Kaiserreich-Daten“, und die App arbeitet ab jetzt darin.
#[tauri::command]
pub(crate) async fn spielerordner_einrichten(
    app: AppHandle,
    zustand: State<'_, Zustand>,
) -> Result<Option<Datenort>, Fehler> {
    let merkdatei = crate::pruefe_ort_aenderbar(&zustand)?;
    let wahl = app
        .dialog()
        .file()
        .set_title("Wo sollen deine Kaiserreich-Daten liegen?")
        .blocking_pick_folder();
    let Some(wahl) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    let pfad = if wahl.file_name().is_some_and(|n| n == SPIELERORDNER) {
        wahl
    } else {
        wahl.join(SPIELERORDNER)
    };
    let ziel = kaiserreich_kern::datenordner::Datenordner::neu(&pfad);
    if ziel.wurzel.join("schutz.toml").is_file()
        || ziel.wurzel.join(kaiserreich_kern::konten::DATEI).is_file()
    {
        return Err(Fehler::KeinSpielerordner(pfad));
    }
    kaiserreich_kern::platte::create_dir_all(&pfad).map_err(|quelle| Fehler::Datei {
        pfad: pfad.clone(),
        quelle,
    })?;
    let neu = crate::wechsle_datenort(
        &app,
        &zustand,
        Datenort {
            pfad,
            art: Ortsart::Gewaehlt,
        },
    )?;
    merke_datenort(&merkdatei, &neu.pfad)?;
    Ok(Some(neu))
}

/// Ein gewähltes Paket, bevor es eingelesen ist.
#[derive(Serialize)]
pub(crate) struct Paketwahl {
    pfad: String,
    anzeigename: String,
    name: String,
}

/// Lässt den Spieler seine Paketdatei wählen und sagt, wem sie gehört.
#[tauri::command]
pub(crate) async fn spielerpaket_oeffnen(app: AppHandle) -> Result<Option<Paketwahl>, Fehler> {
    let wahl = app
        .dialog()
        .file()
        .set_title("Dein Spielerpaket wählen")
        .add_filter("Spielerpaket", &[spielerpaket::ENDUNG])
        .blocking_pick_file();
    let Some(pfad) = wahl.and_then(|w| w.into_path().ok()) else {
        return Ok(None);
    };
    let (anzeigename, name) = spielerpaket::paket_fuer(&pfad)?;
    Ok(Some(Paketwahl {
        pfad: pfad.to_string_lossy().into_owned(),
        anzeigename,
        name,
    }))
}

#[derive(Serialize)]
pub(crate) struct Einleseantwort {
    eingelesen: Eingelesen,
    schutz: Schutzantwort,
    /// Wahr, wenn der Spieler danach noch selbst anmelden muss, etwa weil
    /// noch ein Code der Authenticator-App fehlt.
    anmelden: bool,
}

/// Liest ein Spielerpaket ein. Beim ersten Mal (und nach einem Zwangs-Reset)
/// mit dem Startkennwort; `neues` ist dann das eigene Passwort, und der
/// Spieler ist danach gleich angemeldet. Spätere Pakete liest er angemeldet
/// ohne Passwort ein.
#[tauri::command]
pub(crate) async fn spielerpaket_einlesen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    pfad: String,
    passwort: Option<String>,
    neues: Option<String>,
) -> Result<Einleseantwort, Fehler> {
    pruefe_wartezeit(&zustand)?;
    if sperre(&zustand.anmeldung).is_some() {
        return Err(Fehler::KeinSpielerordner(
            zustand.datenordner_offen()?.wurzel,
        ));
    }
    let daten = zustand.datenordner_offen()?;
    let angemeldet = sperre(&zustand.spieler).is_some();
    let jetzt = geraet::jetzt();
    let (d, p, pw) = (
        daten.clone(),
        std::path::PathBuf::from(&pfad),
        passwort.clone(),
    );
    let eingelesen = tauri::async_runtime::spawn_blocking(move || {
        d.lies_spielerpaket_ein(&p, pw.as_deref(), jetzt)
    })
    .await
    .map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
    let eingelesen = zaehle(&zustand, eingelesen)?;
    melde(&app, "arbeitsbereiche", "app", ());
    let mut anmelden = false;
    if !angemeldet || neues.is_some() {
        // Gleich anmelden: mit dem Startkennwort und dem neuen Passwort,
        // oder mit dem eigenen Passwort.
        let start = passwort.unwrap_or_default();
        match daten.melde_spieler_an(&eingelesen.name, &start, None, neues.as_deref(), jetzt) {
            Ok(a) => {
                crate::kontenbefehle::nach_anmeldung(&app, &zustand, &daten, a, false, None);
            }
            Err(_) => anmelden = true,
        }
    }
    Ok(Einleseantwort {
        eingelesen,
        schutz: melde_schutz(&app, &zustand),
        anmelden,
    })
}

/// „Neu für dich“: was das letzte Paket neu oder geändert brachte.
#[tauri::command]
pub(crate) async fn spieler_zuwachs(
    zustand: State<'_, Zustand>,
) -> Result<NeuFuerDich, Fehler> {
    let daten = zustand.datenordner()?;
    Ok(if daten.ist_spielerordner() {
        daten.neu_fuer_dich()
    } else {
        NeuFuerDich::default()
    })
}
