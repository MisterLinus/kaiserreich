//! Befehle für Spielerkonten (Schritt 8).
//!
//! Die Regeln stehen im Kern (`kern/src/konten.rs`). Die Spielleitung legt
//! Konten an, sperrt sie, setzt sie zurück und ordnet sie Gruppen zu. Diese
//! Befehle stehen nicht in `rollen::FUER_SPIELER` und sind damit nur für die
//! Spielleitung. Ein Spieler meldet sich an und pflegt sein eigenes Konto.
//!
//! Ist ein Spieler angemeldet, ist er der Betrachter: Jeder lesende Befehl
//! gibt ihm nur seine Sicht der Welt (Schritt 4c), und alles, was etwas
//! ändert, lehnt `rollen` ab.

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::konten::{Ansichtsziel, Eigenes, Gruppe, Kontenstand, Spieleranmeldung};
use kaiserreich_kern::schutz::Zweifaktorentwurf;
use kaiserreich_kern::sicht::Betrachter;
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::berichtbefehle::halte_fest;
use crate::fernbefehle::{self as fb, Einladungsbrief, mit_link};
use crate::schutzbefehle::{Schutzantwort, melde_schutz, pruefe_wartezeit, zaehle};
use crate::{Zustand, geraet, melde, sperre};

fn jetzt() -> u64 {
    geraet::jetzt()
}

/// Wer als Spieler angemeldet ist, für die Oberfläche.
#[derive(Clone, Serialize, PartialEq, Eq, Debug)]
pub(crate) struct Spielerinfo {
    pub konto: Kennung,
    pub name: String,
    pub anzeigename: String,
}

pub(crate) fn spielerinfo(zustand: &Zustand) -> Option<Spielerinfo> {
    sperre(&zustand.spieler).as_ref().map(|a| Spielerinfo {
        konto: a.konto.clone(),
        name: a.name.clone(),
        anzeigename: a.anzeigename.clone(),
    })
}

/// Hält einen angemeldeten Spieler fest. Ab jetzt sieht die App die Welt
/// mit seinen Augen.
pub(crate) fn uebernimm_spieler(zustand: &Zustand, anmeldung: Spieleranmeldung, altes: Option<&str>) {
    // An seinem eigenen PC öffnet erst die Anmeldung seine Daten (Schritt 10).
    if let Ok(daten) = zustand.datenordner_offen() {
        let _schreiben = sperre(&zustand.schreibsperre);
        daten.schliesse_spielerordner_auf(&anmeldung);
        // Gilt seit dem letzten Mal ein neuer Kontoschlüssel, bekommt ihn
        // jetzt alles im Ordner. Misslingt das, geht es beim nächsten Mal
        // weiter; bis dahin ersetzt die App nichts, was sie nicht lesen kann.
        if let Err(fehler) = daten.gleiche_schluessel_an(altes, &[]) {
            halte_fest(
                zustand,
                kaiserreich_kern::fehlerbericht::Quelle::Kern,
                "Alte Dateien ließen sich noch nicht auf den neuen Kontoschlüssel umstellen.",
                &fehler.to_string(),
            );
        }
    }
    zustand.server_wieder.store(false, std::sync::atomic::Ordering::SeqCst);
    *sperre(&zustand.betrachter) = anmeldung.betrachter();
    *sperre(&zustand.spieler) = Some(anmeldung);
    crate::bogenreisen::beginne_neu(zustand);
}

/// Vergisst den Spieler. Gesperrt sieht ohnehin niemand etwas.
pub(crate) fn vergiss_spieler(zustand: &Zustand) {
    *sperre(&zustand.spieler) = None;
    crate::bogenreisen::beginne_neu(zustand);
    crate::cloudbefehle::vergiss_passwort(zustand);
    *sperre(&zustand.spieler_entwurf) = None;
    *sperre(&zustand.ansicht) = None;
    crate::ansicht::raeume(zustand);
    *sperre(&zustand.betrachter) = Betrachter::Spielleiter;
}

/// Als wen die Spielleitung gerade schaut, für das Band „Spieleransicht“.
#[derive(Clone, Serialize, PartialEq, Eq, Debug)]
pub(crate) struct Ansichtsinfo {
    /// „ich“ (Spielleitung ausgeschaltet), „konto“ oder „gruppe“.
    pub art: &'static str,
    pub kennung: Option<Kennung>,
    pub name: String,
}

pub(crate) fn ansichtsinfo(zustand: &Zustand) -> Option<Ansichtsinfo> {
    sperre(&zustand.ansicht).clone()
}

/// Spielleitung ausschalten oder das Wiki als ein Spieler oder eine Gruppe
/// ansehen; `None` schaltet die Spielleitung wieder ein, ohne Passwort.
/// Nur die angemeldete Spielleitung kommt hierher, kein Spieler.
#[tauri::command]
pub(crate) fn ansicht_als(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    ziel: Option<Ansichtsziel>,
) -> Result<Schutzantwort, Fehler> {
    if sperre(&zustand.anmeldung).is_none() || sperre(&zustand.spieler).is_some() {
        return Err(Fehler::Gesperrt);
    }
    match ziel {
        None => {
            *sperre(&zustand.ansicht) = None;
            crate::ansicht::raeume(&zustand);
            crate::sitzungsbefehle::raeume_ansicht_auf();
            *sperre(&zustand.betrachter) = Betrachter::Spielleiter;
        }
        Some(ziel) => {
            let daten = mit_schutz(&zustand)?;
            let (betrachter, name) = daten.betrachter_als(&ziel)?;
            let (art, kennung) = match ziel {
                Ansichtsziel::Ich => ("ich", None),
                Ansichtsziel::Konto(k) => ("konto", Some(k)),
                Ansichtsziel::Gruppe(g) => ("gruppe", Some(g)),
            };
            crate::ansicht::raeume(&zustand);
            *sperre(&zustand.ansicht) = Some(Ansichtsinfo { art, kennung, name });
            *sperre(&zustand.betrachter) = betrachter;
            // Baute dazwischen noch jemand für den vorigen Spieler, ist auch das weg.
            crate::ansicht::raeume(&zustand);
        }
    }
    Ok(melde_schutz(&app, &zustand))
}

/// Spielername und Anzeigename der Spielleitung (Schritt 9).
#[tauri::command]
pub(crate) fn spielleitung_benennen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    name: String,
    anzeigename: String,
) -> Result<Kontenstand, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let daten = mit_schutz(&zustand)?;
    daten.benenne_spielleitung(&name, &anzeigename)?;
    melde_konten(&app);
    melde_schutz(&app, &zustand);
    daten.kontenstand(jetzt())
}

/// Die Gruppen, in denen die Spielleitung als Spieler steht.
#[tauri::command]
pub(crate) fn spielleitung_gruppen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    gruppen: Vec<Kennung>,
) -> Result<Kontenstand, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let daten = mit_schutz(&zustand)?;
    daten.spielleitungskennung()?;
    daten.setze_spielleitungsgruppen(&gruppen)?;
    melde_konten(&app);
    daten.kontenstand(jetzt())
}

/// Der angemeldete Spieler. Für die Spielleitung gibt es hier nichts.
fn angemeldeter(zustand: &Zustand) -> Result<Spieleranmeldung, Fehler> {
    sperre(&zustand.spieler).clone().ok_or(Fehler::Gesperrt)
}

/// Spielerkonten gibt es nur mit Admin-Schutz: Ohne ihn wäre jeder Spieler
/// zugleich Admin.
fn mit_schutz(zustand: &Zustand) -> Result<Datenordner, Fehler> {
    let daten = zustand.datenordner()?;
    if !daten.ist_geschuetzt() {
        return Err(Fehler::SchutzFehlt);
    }
    Ok(daten)
}

fn melde_konten(app: &AppHandle) {
    // Der Server erfährt jede Änderung an Konten bald (Schritt 12b).
    use tauri::Manager;
    app.state::<Zustand>()
        .abgleich_noetig
        .store(true, std::sync::atomic::Ordering::SeqCst);
    melde(app, "konten", "app", ());
}

// ---------- Spielleitung ----------

#[tauri::command]
pub(crate) fn konten_stand(zustand: State<'_, Zustand>) -> Result<Kontenstand, Fehler> {
    let daten = zustand.datenordner()?;
    // Die Spielleitung bekommt einmal eine Kennung, damit man auch ihr
    // etwas freigeben kann (Schritt 9).
    if daten.ist_geschuetzt() {
        daten.spielleitungskennung()?;
    }
    daten.kontenstand(jetzt())
}

#[tauri::command]
pub(crate) async fn konto_anlegen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    name: String,
    anzeigename: String,
    gruppen: Vec<Kennung>,
) -> Result<Einladungsbrief, Fehler> {
    let brief = {
        let _schreiben = sperre(&zustand.schreibsperre);
        mit_schutz(&zustand)?.lege_konto_an(&name, &anzeigename, &gruppen, jetzt())?
    };
    melde_konten(&app);
    Ok(mit_link(&app, brief))
}

#[tauri::command]
pub(crate) fn konto_aendern(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    konto: Kennung,
    anzeigename: String,
    gruppen: Vec<Kennung>,
) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    zustand
        .datenordner()?
        .aendere_konto(&konto, &anzeigename, &gruppen)?;
    melde_konten(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn konto_sperren(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    konto: Kennung,
    gesperrt: bool,
) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    zustand.datenordner()?.sperre_konto(&konto, gesperrt)?;
    melde_konten(&app);
    Ok(())
}

/// Zwangs-Reset: neues Startkennwort, Zwei-Faktor und Rückhol-Codes fallen weg.
#[tauri::command]
pub(crate) async fn konto_zuruecksetzen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    konto: Kennung,
) -> Result<Einladungsbrief, Fehler> {
    let brief = {
        let _schreiben = sperre(&zustand.schreibsperre);
        zustand.datenordner()?.setze_konto_zurueck(&konto, jetzt())?
    };
    melde_konten(&app);
    Ok(mit_link(&app, brief))
}

#[tauri::command]
pub(crate) fn konto_loeschen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    konto: Kennung,
) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    zustand.datenordner()?.loesche_konto(&konto, jetzt())?;
    melde_konten(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn konto_wiederherstellen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    konto: Kennung,
) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    zustand.datenordner()?.stelle_konto_wieder_her(&konto)?;
    melde_konten(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn konto_endgueltig_loeschen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    konto: Kennung,
) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    zustand.datenordner()?.loesche_konto_endgueltig(&konto)?;
    melde_konten(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn gruppe_anlegen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    name: String,
) -> Result<Gruppe, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let gruppe = mit_schutz(&zustand)?.lege_gruppe_an(&name)?;
    melde_konten(&app);
    Ok(gruppe)
}

#[tauri::command]
pub(crate) fn gruppe_umbenennen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    gruppe: Kennung,
    name: String,
) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    zustand.datenordner()?.benenne_gruppe_um(&gruppe, &name)?;
    melde_konten(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn gruppe_loeschen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    gruppe: Kennung,
) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    zustand.datenordner()?.loesche_gruppe(&gruppe)?;
    melde_konten(&app);
    Ok(())
}

// ---------- Spieler ----------

#[derive(Serialize)]
pub(crate) struct Spielerantwort {
    schutz: Schutzantwort,
    /// Wahr, wenn dabei ein Rückhol-Code verbraucht wurde.
    rueckholcode_benutzt: bool,
}

pub(crate) fn nach_anmeldung(
    app: &AppHandle,
    zustand: &Zustand,
    daten: &Datenordner,
    anmeldung: Spieleranmeldung,
    merken: bool,
    altes: Option<&str>,
) -> Spielerantwort {
    let rueckholcode_benutzt = anmeldung.rueckholcode_benutzt;
    // Wer als Spieler hereinkommt, tritt an die Stelle jeder Anmeldung davor.
    crate::schutzbefehle::vergiss_anmeldung(zustand);
    geraet::vergiss(zustand);
    if merken && let Err(fehler) = geraet::merke_spieler(zustand, daten, &anmeldung) {
        halte_fest(
            zustand,
            kaiserreich_kern::fehlerbericht::Quelle::Kern,
            "„Angemeldet bleiben“ ließ sich nicht einrichten.",
            &fehler.to_string(),
        );
    }
    uebernimm_spieler(zustand, anmeldung, altes);
    Spielerantwort {
        schutz: melde_schutz(app, zustand),
        rueckholcode_benutzt,
    }
}

/// Meldet einen Spieler an. Beim ersten Mal (oder nach einem Reset) ist
/// `passwort` das Startkennwort, und `neues` wird sein eigenes Passwort.
#[tauri::command]
pub(crate) async fn spieler_anmelden(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    name: String,
    passwort: String,
    code: Option<String>,
    neues: Option<String>,
    merken: Option<bool>,
) -> Result<Spielerantwort, Fehler> {
    pruefe_wartezeit(&zustand)?;
    let daten = zustand.datenordner_offen()?;
    // Gehört der Ordner zu einem Server, prüft der die Anmeldung (Schritt 12b).
    if neues.is_none()
        && let Some(e) = fb::melde_ueber_server_an(
            &app,
            &zustand,
            &daten,
            &name,
            &passwort,
            code.as_deref(),
            merken == Some(true),
        )
    {
        return zaehle(&zustand, e);
    }
    let ohne_server = || Fehler::ServerWeg { grund: "Dein eigenes Passwort lässt sich nur mit dem Server wählen.".into() };
    let mit_server = daten.spielerzugang().is_some();
    if mit_server && neues.is_some() {
        return Err(ohne_server());
    }
    let anmeldung = zaehle(
        &zustand,
        daten.melde_spieler_an(&name, &passwort, code.as_deref(), neues.as_deref(), jetzt()),
    )
    .map_err(|f| if mit_server && matches!(f, Fehler::NeuesPasswortNoetig) { ohne_server() } else { f })?;
    Ok(nach_anmeldung(
        &app,
        &zustand,
        &daten,
        anmeldung,
        merken == Some(true),
        None,
    ))
}

/// Passwort vergessen: Ein Rückhol-Code setzt ein neues Passwort.
#[tauri::command]
pub(crate) async fn spieler_passwort_vergessen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    name: String,
    rueckholcode: String,
    code: Option<String>,
    neues: String,
) -> Result<Spielerantwort, Fehler> {
    pruefe_wartezeit(&zustand)?;
    let daten = zustand.datenordner_offen()?;
    if let Some(e) = fb::hole_ueber_server_zurueck(
        &app,
        &zustand,
        &daten,
        &name,
        &rueckholcode,
        code.as_deref(),
        &neues,
    ) {
        return zaehle(&zustand, e);
    }
    let anmeldung = zaehle(
        &zustand,
        daten.spieler_passwort_vergessen(&name, &rueckholcode, code.as_deref(), &neues, jetzt()),
    )?;
    Ok(nach_anmeldung(&app, &zustand, &daten, anmeldung, false, None))
}

/// Legt beim Start die gemerkte Anmeldung eines Spielers bereit, falls
/// sie gilt. Sie gilt erst nach einem Klick auf „Anmelden“ (Schritt 9).
pub(crate) fn melde_spieler_gemerkt_an(zustand: &Zustand) {
    if let Some(anmeldung) = geraet::versuche_spieler(zustand) {
        *sperre(&zustand.bereit) = Some(crate::schutzbefehle::Bereit::Spieler(anmeldung));
    }
}

#[tauri::command]
pub(crate) fn spieler_konto(zustand: State<'_, Zustand>) -> Result<Eigenes, Fehler> {
    let a = angemeldeter(&zustand)?;
    zustand.datenordner()?.eigenes_konto(&a.konto)
}

#[tauri::command]
pub(crate) async fn spieler_passwort_aendern(
    zustand: State<'_, Zustand>,
    altes: String,
    neues: String,
) -> Result<(), Fehler> {
    pruefe_wartezeit(&zustand)?;
    let a = angemeldeter(&zustand)?;
    fb::pruefe_sitzung(&zustand)?;
    if let Some(e) = fb::passwort_ueber_server(&zustand, &altes, &neues) {
        zaehle(&zustand, e)?;
        geraet::vergiss(&zustand);
        return Ok(());
    }
    zaehle(
        &zustand,
        zustand
            .datenordner()?
            .aendere_spielerpasswort(&a.konto, &altes, &neues),
    )?;
    geraet::vergiss(&zustand);
    Ok(())
}

#[tauri::command]
pub(crate) fn spieler_email(zustand: State<'_, Zustand>, email: String) -> Result<Eigenes, Fehler> {
    let a = angemeldeter(&zustand)?;
    fb::pruefe_sitzung(&zustand)?;
    let daten = zustand.datenordner()?;
    if let Some(e) = fb::email_ueber_server(&zustand, &email) {
        e?;
    }
    daten.setze_spieler_email(&a.konto, &email)?;
    daten.eigenes_konto(&a.konto)
}

#[tauri::command]
pub(crate) async fn spieler_zweifaktor_beginnen(
    zustand: State<'_, Zustand>,
) -> Result<Zweifaktorentwurf, Fehler> {
    let a = angemeldeter(&zustand)?;
    fb::pruefe_sitzung(&zustand)?;
    let (geheimnis, entwurf) = zustand
        .datenordner()?
        .beginne_spieler_zweifaktor(&a.konto)?;
    *sperre(&zustand.spieler_entwurf) = Some(geheimnis);
    Ok(entwurf)
}

/// Schaltet die Authenticator-App ein und liefert die Rückhol-Codes, einmal.
#[tauri::command]
pub(crate) async fn spieler_zweifaktor_bestaetigen(
    zustand: State<'_, Zustand>,
    code: String,
) -> Result<Vec<String>, Fehler> {
    let a = angemeldeter(&zustand)?;
    fb::pruefe_sitzung(&zustand)?;
    let geheimnis = sperre(&zustand.spieler_entwurf)
        .clone()
        .ok_or(Fehler::FalscherCode)?;
    let codes = match fb::zweifaktor_ueber_server(&zustand, &geheimnis, &code) {
        Some(e) => e?,
        None => zustand.datenordner()?.bestaetige_spieler_zweifaktor(
            &a.konto,
            &a.schluessel,
            &geheimnis,
            &code,
            jetzt(),
        )?,
    };
    *sperre(&zustand.spieler_entwurf) = None;
    geraet::vergiss(&zustand);
    Ok(codes)
}

#[tauri::command]
pub(crate) async fn spieler_zweifaktor_entfernen(
    zustand: State<'_, Zustand>,
    passwort: String,
) -> Result<Eigenes, Fehler> {
    pruefe_wartezeit(&zustand)?;
    let a = angemeldeter(&zustand)?;
    fb::pruefe_sitzung(&zustand)?;
    if let Some(e) = fb::zweifaktor_weg_ueber_server(&zustand, &passwort) {
        return zaehle(&zustand, e);
    }
    let daten = zustand.datenordner()?;
    zaehle(
        &zustand,
        daten.entferne_spieler_zweifaktor(&a.konto, &passwort),
    )?;
    daten.eigenes_konto(&a.konto)
}
