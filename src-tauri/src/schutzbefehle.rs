//! Befehle rund um den Admin-Schutz: einrichten, anmelden, sperren.
//!
//! Die Regeln selbst stehen im Kern (`kern/src/schutz.rs`). Hier wird nur
//! festgehalten, ob gerade jemand angemeldet ist, und nach zu vielen
//! Fehlversuchen eine Wartezeit verlangt.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::schutz::{Anmeldung, Schutzstand, Zweifaktorentwurf};
use serde::Serialize;
use tauri::{AppHandle, Runtime, State};

use crate::berichtbefehle::halte_fest;
use crate::{Zustand, beginne_frisch, geraet, melde, schreibe_sitzung, sperre};

/// So viele Fehlversuche sind frei. Danach wächst die Wartezeit.
const FREIE_VERSUCHE: u32 = 5;

fn jetzt() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Was die Oberfläche über den Schutz wissen muss.
#[derive(Clone, Serialize)]
pub(crate) struct Schutzantwort {
    #[serde(flatten)]
    stand: Schutzstand,
    /// Wahr, wenn ein Schutz eingerichtet und niemand angemeldet ist.
    gesperrt: bool,
    /// Gesetzt, wenn ein Spieler angemeldet ist und nicht die Spielleitung.
    spieler: Option<crate::kontenbefehle::Spielerinfo>,
    /// Ob es Spielerkonten gibt, die sich hier anmelden können. In einer
    /// verschlüsselten Welt sind sie gesperrt nicht lesbar und zählen nicht.
    spielerkonten: bool,
    /// Gesetzt, wenn die Schutzdatei nicht lesbar ist.
    problem: Option<String>,
    /// Ob dieses Gerät „Angemeldet bleiben“ kann.
    merken_moeglich: bool,
    /// Bis wann dieses Gerät angemeldet bleibt (Sekunden seit 1970).
    merken_bis: Option<u64>,
    /// Gesperrt: der Name, für den eine gemerkte Anmeldung bereitliegt.
    /// Ein Klick auf „Anmelden“ genügt dann (Schritt 9).
    gemerkt: Option<String>,
    /// Angemeldet als Spielleitung: ihr Konto, für den Knopf mit ihrem Namen.
    spielleitung: Option<kaiserreich_kern::schutz::Spielleitungskonto>,
    /// Gesetzt, solange die Spielleitung als Spieler schaut („Spieleransicht“).
    ansicht: Option<crate::kontenbefehle::Ansichtsinfo>,
    /// Wahr am eigenen PC eines Spielers: Hier liegt sein Spielerpaket (Schritt 10).
    spielerordner: bool,
}

/// Eine gemerkte Anmeldung, die beim Start bereitliegt.
pub(crate) enum Bereit {
    Admin(Anmeldung),
    Spieler(kaiserreich_kern::konten::Spieleranmeldung),
}

pub(crate) fn schutzantwort(zustand: &Zustand) -> Schutzantwort {
    let spieler = crate::kontenbefehle::spielerinfo(zustand);
    let admin = sperre(&zustand.anmeldung).is_some();
    let angemeldet = admin || spieler.is_some();
    let gemerkt = if angemeldet {
        None
    } else {
        match &*sperre(&zustand.bereit) {
            Some(Bereit::Spieler(s)) => Some(s.name.clone()),
            Some(Bereit::Admin(_)) => zustand.datenordner_offen().ok().and_then(|d| d.spielleitung().ok().flatten()).map(|k| k.name),
            None => None,
        }
    };
    let spielleitung = if admin && spieler.is_none() { zustand.datenordner_offen().ok().and_then(|d| d.spielleitung().ok().flatten()) } else { None };
    let ansicht = if admin { crate::kontenbefehle::ansichtsinfo(zustand) } else { None };
    let ohne = |eingerichtet| Schutzstand { eingerichtet, zweifaktor: false, verschluesselung: false, umstellung: false, notfallcodes: 0 };
    let merken_moeglich = geraet::moeglich(zustand);
    let merken_bis = *sperre(&zustand.merken_bis);
    let offen = zustand.datenordner_offen();
    let spielerkonten = offen.as_ref().is_ok_and(|d| d.ist_geschuetzt() && d.hat_spielerkonten());
    let spielerordner = offen.as_ref().is_ok_and(|d| d.ist_spielerordner());
    match offen.and_then(|d| d.schutzstand()) {
        Ok(mut stand) => {
            if spieler.is_some() {
                // Ein Spieler erfährt nichts über den Schutz der Spielleitung.
                stand = Schutzstand { eingerichtet: true, zweifaktor: false, verschluesselung: stand.verschluesselung, umstellung: false, notfallcodes: 0 };
            }
            Schutzantwort { gesperrt: stand.eingerichtet && !angemeldet, merken_bis: merken_bis.filter(|_| stand.eingerichtet && (angemeldet || gemerkt.is_some())), stand, problem: None, merken_moeglich, spieler, spielerkonten, gemerkt, spielleitung, ansicht, spielerordner }
        }
        Err(Fehler::KeinDatenort) => Schutzantwort { stand: ohne(false), gesperrt: false, problem: None, merken_moeglich, merken_bis: None, spieler: None, spielerkonten: false, gemerkt: None, spielleitung: None, ansicht: None, spielerordner: false },
        // Im Zweifel bleibt die App zu.
        Err(fehler) => Schutzantwort { stand: ohne(true), gesperrt: true, problem: Some(fehler.to_string()), merken_moeglich, merken_bis: None, spieler: None, spielerkonten: false, gemerkt: None, spielleitung: None, ansicht: None, spielerordner: false },
    }
}

pub(crate) fn melde_schutz(app: &AppHandle, zustand: &Zustand) -> Schutzantwort {
    let antwort = schutzantwort(zustand);
    melde(app, "schutz", "app", antwort.clone());
    antwort
}

pub(crate) fn pruefe_wartezeit(zustand: &Zustand) -> Result<(), Fehler> {
    let (anzahl, zuletzt) = *sperre(&zustand.fehlversuche);
    if anzahl < FREIE_VERSUCHE {
        return Ok(());
    }
    // 30 Sekunden, dann jeweils doppelt so lang, höchstens eine Viertelstunde.
    let warten = Duration::from_secs((30u64 << (anzahl - FREIE_VERSUCHE).min(5)).min(900));
    match zuletzt.map(|z| z.elapsed()) {
        Some(vergangen) if vergangen < warten => Err(Fehler::ZuVieleVersuche { sekunden: (warten - vergangen).as_secs().max(1) }),
        _ => Ok(()),
    }
}

/// Zählt falsche Passwörter und Codes. Ein Erfolg setzt den Zähler zurück.
pub(crate) fn zaehle<T>(zustand: &Zustand, ergebnis: Result<T, Fehler>) -> Result<T, Fehler> {
    let mut versuche = sperre(&zustand.fehlversuche);
    match &ergebnis {
        Ok(_) => *versuche = (0, None),
        Err(Fehler::FalschesPasswort | Fehler::AltesPasswortFalsch | Fehler::FalscherCode | Fehler::SpielerOderPasswort) => *versuche = (versuche.0.saturating_add(1), Some(Instant::now())),
        Err(_) => {}
    }
    ergebnis
}

#[derive(Clone, Copy, Serialize)]
struct Umstellung {
    fertig: u64,
    gesamt: u64,
}

/// Stellt alle Dateien auf verschlüsselt oder offen um und meldet dabei
/// den Fortschritt. Währenddessen ruhen Speichern und Sichern.
fn stelle_um(app: &AppHandle, zustand: &Zustand, daten: &Datenordner, anmeldung: &Anmeldung, an: bool) -> Result<(), Fehler> {
    let _halt = crate::geraetebefehle::halte_alles_an(zustand);
    // Beim Warten kann gesperrt worden sein.
    angemeldet(zustand)?;
    let mut zuletzt = Instant::now() - Duration::from_secs(1);
    daten.setze_verschluesselung(anmeldung, an, &mut |fertig, gesamt| {
        if fertig == gesamt || zuletzt.elapsed() >= Duration::from_millis(120) {
            zuletzt = Instant::now();
            melde(app, "verschluesselung", "app", Umstellung { fertig, gesamt });
        }
    })
}

#[derive(Serialize)]
pub(crate) struct Anmeldeantwort {
    schutz: Schutzantwort,
    /// Wahr, wenn dabei ein Notfall-Code verbraucht wurde.
    notfallcode_benutzt: bool,
}

/// Hält eine gelungene Anmeldung fest und schließt die Daten auf. War eine
/// Umstellung der Verschlüsselung unterbrochen, wird sie jetzt beendet.
pub(crate) fn uebernimm(app: &AppHandle, zustand: &Zustand, daten: &Datenordner, anmeldung: Anmeldung) -> Result<Anmeldeantwort, Fehler> {
    crate::kontenbefehle::vergiss_spieler(zustand);
    *sperre(&zustand.bereit) = None;
    daten.schliesse_auf(&anmeldung);
    let notfallcode_benutzt = anmeldung.notfallcode_benutzt;
    let (umstellung, an) = (anmeldung.umstellung, anmeldung.verschluesselung);
    *sperre(&zustand.anmeldung) = Some(Anmeldung { umstellung: false, ..anmeldung.clone() });
    if umstellung {
        stelle_um(app, zustand, daten, &anmeldung, an)?;
    }
    Ok(Anmeldeantwort { schutz: melde_schutz(app, zustand), notfallcode_benutzt })
}

fn angemeldet(zustand: &Zustand) -> Result<Anmeldung, Fehler> {
    sperre(&zustand.anmeldung).clone().ok_or(Fehler::Gesperrt)
}

#[tauri::command]
pub(crate) fn schutz_stand(zustand: State<'_, Zustand>) -> Schutzantwort {
    schutzantwort(&zustand)
}

#[derive(Serialize)]
pub(crate) struct Einrichtantwort {
    schutz: Schutzantwort,
    /// Die Notfall-Codes. Sie sind nur dieses eine Mal zu sehen.
    codes: Vec<String>,
}

/// Richtet den Admin-Schutz ein und meldet gleich an.
#[tauri::command]
pub(crate) async fn schutz_einrichten(app: AppHandle, zustand: State<'_, Zustand>, passwort: String) -> Result<Einrichtantwort, Fehler> {
    let daten = zustand.datenordner_offen()?;
    let (anmeldung, codes) = daten.richte_schutz_ein(&passwort)?;
    let antwort = uebernimm(&app, &zustand, &daten, anmeldung)?;
    // Schritt 12f: Mit Passwort und diesen Codes kommt ein neues Gerät an den Kasten.
    crate::geraetebefehle::merke_codes(&zustand, &codes);
    crate::geraetebefehle::merke_passwort(&zustand, &passwort, true);
    Ok(Einrichtantwort { schutz: antwort.schutz, codes })
}

/// Meldet an. Mit `merken` bleibt dieses Gerät danach 30 Tage angemeldet;
/// ohne endet ein früheres „Angemeldet bleiben“ dieses Geräts.
#[tauri::command]
pub(crate) async fn schutz_anmelden(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    passwort: String,
    code: Option<String>,
    merken: Option<bool>,
) -> Result<Anmeldeantwort, Fehler> {
    pruefe_wartezeit(&zustand)?;
    let daten = zustand.datenordner_offen()?;
    let anmeldung = zaehle(&zustand, daten.melde_an(&passwort, code.as_deref(), jetzt()))?;
    if merken == Some(true) {
        // Klappt das Merken nicht, gelingt die Anmeldung trotzdem.
        if let Err(fehler) = geraet::merke(&zustand, &daten, &anmeldung) {
            halte_fest(&zustand, kaiserreich_kern::fehlerbericht::Quelle::Kern, "„Angemeldet bleiben“ ließ sich nicht einrichten.", &fehler.to_string());
        }
    } else {
        geraet::vergiss(&zustand);
    }
    let benutzt = anmeldung.notfallcode_benutzt;
    let antwort = uebernimm(&app, &zustand, &daten, anmeldung)?;
    if benutzt && let Some(c) = &code {
        crate::geraetebefehle::vergiss_code(&zustand, c);
    }
    crate::geraetebefehle::merke_passwort(&zustand, &passwort, false);
    Ok(antwort)
}

/// Legt beim Start die Anmeldung mit dem Merkzettel dieses Geräts bereit,
/// falls er noch gilt. Die App bleibt trotzdem gesperrt, bis jemand auf
/// „Anmelden“ klickt: Der Anmeldebildschirm kommt immer zuerst (Schritt 9).
/// Eine unterbrochene Umstellung der Verschlüsselung wartet dagegen auf die
/// gewöhnliche Anmeldung, die ihren Fortschritt zeigen kann.
pub(crate) fn melde_gemerkt_an(zustand: &Zustand) {
    *sperre(&zustand.bereit) = None;
    let Some(anmeldung) = geraet::versuche(zustand) else {
        crate::kontenbefehle::melde_spieler_gemerkt_an(zustand);
        return;
    };
    crate::kontenbefehle::vergiss_spieler(zustand);
    if anmeldung.umstellung {
        *sperre(&zustand.merken_bis) = None;
        return;
    }
    *sperre(&zustand.bereit) = Some(Bereit::Admin(anmeldung));
}

/// Ob ein Name zur Spielleitung gehört. Ein leerer Name gehört ihr auch:
/// So meldet sie sich an wie vor Schritt 9, nur mit ihrem Passwort.
#[tauri::command]
pub(crate) fn schutz_ist_spielleitung(zustand: State<'_, Zustand>, name: String) -> Result<bool, Fehler> {
    let daten = zustand.datenordner_offen()?;
    Ok(name.trim().is_empty() || daten.ist_spielleitungsname(&name))
}

/// „Anmelden“ mit der gemerkten Anmeldung, ohne Passwort.
#[tauri::command]
pub(crate) async fn schutz_gemerkt_anmelden(app: AppHandle) -> Result<Anmeldeantwort, Fehler> {
    let geht_nicht = |e: tauri::Error| Fehler::Dienst { grund: e.to_string() };
    tauri::async_runtime::spawn_blocking(move || gemerkt_anmelden(&app, &tauri::Manager::state::<Zustand>(&app))).await.map_err(geht_nicht)?
}

fn gemerkt_anmelden(app: &AppHandle, zustand: &Zustand) -> Result<Anmeldeantwort, Fehler> {
    let spieler = matches!(&*sperre(&zustand.bereit), Some(Bereit::Spieler(_)));
    if spieler && let Some(fehler) = crate::fernbefehle::zu_alt(zustand) {
        return Err(fehler);
    }
    let bereit = sperre(&zustand.bereit).take().ok_or(Fehler::Gesperrt)?;
    let daten = zustand.datenordner_offen()?;
    match bereit {
        Bereit::Admin(anmeldung) => uebernimm(app, zustand, &daten, anmeldung),
        Bereit::Spieler(anmeldung) => {
            vergiss_anmeldung(zustand);
            crate::kontenbefehle::uebernimm_spieler(zustand, anmeldung, None);
            Ok(Anmeldeantwort { schutz: melde_schutz(app, zustand), notfallcode_benutzt: false })
        }
    }
}

/// Beendet „Angemeldet bleiben“ für diesen Datenordner und damit für dieses
/// Gerät. Die anderen Geräte haben ihre eigene Schutzdatei.
#[tauri::command]
pub(crate) fn schutz_merken_beenden(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Schutzantwort, Fehler> {
    zustand.datenordner()?.vergiss_gemerkte()?;
    geraet::vergiss(&zustand);
    Ok(melde_schutz(&app, &zustand))
}

/// Passwort vergessen: Ein Notfall-Code setzt ein neues Passwort.
#[tauri::command]
pub(crate) async fn schutz_passwort_vergessen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    notfallcode: String,
    code: Option<String>,
    neues: String,
) -> Result<Anmeldeantwort, Fehler> {
    pruefe_wartezeit(&zustand)?;
    let daten = zustand.datenordner_offen()?;
    let anmeldung = zaehle(&zustand, daten.setze_passwort_zurueck(&notfallcode, code.as_deref(), &neues, jetzt()))?;
    geraet::vergiss(&zustand);
    let antwort = uebernimm(&app, &zustand, &daten, anmeldung)?;
    crate::geraetebefehle::vergiss_code(&zustand, &notfallcode);
    crate::geraetebefehle::merke_passwort(&zustand, &neues, true);
    Ok(antwort)
}

#[tauri::command]
pub(crate) async fn schutz_passwort_aendern(app: AppHandle, zustand: State<'_, Zustand>, altes: String, neues: String) -> Result<(), Fehler> {
    pruefe_wartezeit(&zustand)?;
    let daten = zustand.datenordner()?;
    zaehle(&zustand, daten.aendere_passwort(&altes, &neues))?;
    // Mit dem neuen Passwort meldet sich jedes Gerät einmal neu an.
    geraet::vergiss(&zustand);
    crate::geraetebefehle::merke_passwort(&zustand, &neues, true);
    melde_schutz(&app, &zustand);
    Ok(())
}

/// Beginnt das Einrichten der Authenticator-App: liefert QR-Code und
/// Geheimnis. Eingeschaltet wird sie erst mit dem ersten richtigen Code.
#[tauri::command]
pub(crate) async fn schutz_zweifaktor_beginnen(zustand: State<'_, Zustand>) -> Result<Zweifaktorentwurf, Fehler> {
    let (geheimnis, entwurf) = zustand.datenordner()?.beginne_zweifaktor()?;
    *sperre(&zustand.zweifaktor_entwurf) = Some(geheimnis);
    Ok(entwurf)
}

#[tauri::command]
pub(crate) async fn schutz_zweifaktor_bestaetigen(app: AppHandle, zustand: State<'_, Zustand>, code: String) -> Result<Schutzantwort, Fehler> {
    let daten = zustand.datenordner()?;
    let anmeldung = angemeldet(&zustand)?;
    let geheimnis = sperre(&zustand.zweifaktor_entwurf).clone().ok_or(Fehler::FalscherCode)?;
    daten.bestaetige_zweifaktor(&anmeldung.schluessel, &geheimnis, &code, jetzt())?;
    *sperre(&zustand.zweifaktor_entwurf) = None;
    geraet::vergiss(&zustand);
    Ok(melde_schutz(&app, &zustand))
}

/// Prüft vor einem heiklen Schritt noch einmal das Passwort.
pub(crate) fn mit_passwort(zustand: &Zustand, passwort: &str) -> Result<Datenordner, Fehler> {
    pruefe_wartezeit(zustand)?;
    let daten = zustand.datenordner()?;
    zaehle(zustand, daten.pruefe_admin_passwort(passwort))?;
    Ok(daten)
}

#[tauri::command]
pub(crate) async fn schutz_zweifaktor_entfernen(app: AppHandle, zustand: State<'_, Zustand>, passwort: String) -> Result<Schutzantwort, Fehler> {
    mit_passwort(&zustand, &passwort)?.entferne_zweifaktor()?;
    Ok(melde_schutz(&app, &zustand))
}

/// Ersetzt alle Notfall-Codes durch neue und zeigt sie einmal.
#[tauri::command]
pub(crate) async fn schutz_notfallcodes_erneuern(app: AppHandle, zustand: State<'_, Zustand>, passwort: String) -> Result<Vec<String>, Fehler> {
    let daten = mit_passwort(&zustand, &passwort)?;
    let codes = daten.erneuere_notfallcodes(&angemeldet(&zustand)?.schluessel)?;
    crate::geraetebefehle::merke_codes(&zustand, &codes);
    // Die Codes gelten erst mit einem Prüfwert des Passworts dazu.
    crate::geraetebefehle::merke_passwort(&zustand, &passwort, false);
    melde_schutz(&app, &zustand);
    Ok(codes)
}

/// Schaltet die Verschlüsselung der Daten ein oder aus.
#[tauri::command]
pub(crate) async fn schutz_verschluesselung(app: AppHandle, zustand: State<'_, Zustand>, an: bool, passwort: String) -> Result<Schutzantwort, Fehler> {
    let daten = mit_passwort(&zustand, &passwort)?;
    let anmeldung = angemeldet(&zustand)?;
    if zustand.export_laeuft.load(Ordering::Relaxed) {
        return Err(Fehler::ExportLaeuft);
    }
    let ergebnis = stelle_um(&app, &zustand, &daten, &anmeldung, an);
    if let Some(gemerkt) = sperre(&zustand.anmeldung).as_mut() {
        gemerkt.verschluesselung = an;
    }
    let antwort = melde_schutz(&app, &zustand);
    ergebnis.map(|()| antwort)
}

/// Entfernt den Admin-Schutz. Geht nur, wenn nichts mehr verschlüsselt ist.
#[tauri::command]
pub(crate) async fn schutz_entfernen(app: AppHandle, zustand: State<'_, Zustand>, passwort: String) -> Result<Schutzantwort, Fehler> {
    pruefe_ruhe(&zustand)?;
    {
        let _halt = crate::geraetebefehle::halte_alles_an(&zustand);
        mit_passwort(&zustand, &passwort)?.entferne_schutz(&passwort)?;
    }
    geraet::vergiss(&zustand);
    vergiss_anmeldung(&zustand);
    Ok(melde_schutz(&app, &zustand))
}

/// Läuft gerade etwas, das Dateien schreibt, darf der Schlüssel nicht
/// verschwinden: Sonst schriebe es mitten im Lauf unverschlüsselt weiter.
pub(crate) fn pruefe_ruhe(zustand: &Zustand) -> Result<(), Fehler> {
    let laeuft = [
        (&zustand.kanka_laeuft, "der Kanka-Import"),
        (&zustand.einspielen_laeuft, "das Einspielen"),
        (&zustand.export_laeuft, "der Export"),
        (&zustand.update_laeuft, "das Update"),
    ];
    match laeuft.iter().find(|(an, _)| an.load(Ordering::Relaxed)) {
        Some((_, was)) => Err(Fehler::NochBeschaeftigt((*was).to_string())),
        None => Ok(()),
    }
}

/// Lässt Schlüssel und Anmeldung fallen, ohne Fenster anzufassen. Ein
/// laufender Abgleich zwischen den Geräten endet vor seiner nächsten Datei;
/// auf das, was er gerade holt, wartet hier niemand. Wer gerade eine Datei
/// schreibt, schreibt sie noch mit dem Schlüssel zu Ende. Nicht aufrufen,
/// während die `schreibsperre` gehalten wird.
pub(crate) fn vergiss_anmeldung(zustand: &Zustand) {
    zustand.export_abbruch.store(true, Ordering::Relaxed);
    crate::geraetebefehle::beende_abgleich(zustand);
    let _schreiben = sperre(&zustand.schreibsperre);
    if let Ok(daten) = zustand.datenordner_offen() {
        daten.schliesse_ab();
        daten.schliesse_spielerordner_ab();
    }
    *sperre(&zustand.anmeldung) = None;
    *sperre(&zustand.zweifaktor_entwurf) = None;
    *sperre(&zustand.bereit) = None;
    zustand.kibilder.vergiss();
    zustand.wiki.vergiss_weltworte();
    crate::kontenbefehle::vergiss_spieler(zustand);
    crate::sitzungsbefehle::raeume_ansicht_auf();
    // Einer, der dazwischen noch mit der alten Anmeldung begann, endet auch.
    crate::geraetebefehle::beende_abgleich(zustand);
}

/// Sperrt die App: Der Schlüssel wird vergessen, gelöste Fenster schließen,
/// das Hauptfenster zeigt die Anmeldung.
#[tauri::command]
pub(crate) fn sperren<R: Runtime>(app: AppHandle<R>, zustand: State<'_, Zustand>) -> Result<Schutzantwort, Fehler> {
    let daten = zustand.datenordner_offen()?;
    if !daten.ist_geschuetzt() {
        return Err(Fehler::SchutzFehlt);
    }
    pruefe_ruhe(&zustand)?;
    schreibe_sitzung(&app, &zustand);
    // Wer von Hand sperrt, will beim nächsten Mal nach dem Passwort gefragt werden.
    geraet::vergiss(&zustand);
    crate::fernbefehle::beende_sitzung(&zustand);
    vergiss_anmeldung(&zustand);
    beginne_frisch(&app, &zustand);
    Ok(schutzantwort(&zustand))
}

#[cfg(test)]
#[path = "schutz_tests.rs"]
mod tests;
