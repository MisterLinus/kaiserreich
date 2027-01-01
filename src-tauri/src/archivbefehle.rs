//! Das gemeinsame Archiv (Schritt 12c): die App der Spielleitung lädt das
//! Wiki als verschlossene Teile hoch, die App eines Spielers holt, was ihr
//! fehlt. Die Regeln stehen im Kern (`kern/src/spielerarchiv.rs`), der Weg
//! zum Dienst in `fernkonten.rs`.
//!
//! Seit 12d lädt die App der Spielleitung selbst hoch, kurz nach dem
//! Speichern (siehe `livebefehle.rs`); „Wiki für Spieler hochladen“ bleibt.
//! Die Spieler-App schaut nach der Anmeldung und danach alle 30 Sekunden, ob
//! es einen neuen Stand gibt, und meldet neue Artikel als „livehinweise“.

use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::geraete::Wache;
use kaiserreich_kern::spielerarchiv::Archivergebnis;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::fernkonten::{self as fk, Fern};
use crate::{Zustand, geraet, melde, sperre};

/// Neue Artikel beim Spieler (12d), für Hinweise und „Neue Inhalte verfügbar“.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Livemeldung {
    pub neuigkeiten: Vec<kaiserreich_kern::spielerpaket::Neuigkeit>,
    /// Der allererste Abgleich: Dann gibt es keinen Hinweis.
    pub erster: bool,
}

/// Wie weit ein Hochladen oder Laden ist.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct Archivlage {
    /// „hochladen“ oder „laden“, solange etwas läuft.
    pub laeuft: Option<String>,
    pub fertig: usize,
    pub gesamt: usize,
    /// Beim Laden (0.4.1): wie viele Byte schon da sind. Die Oberfläche
    /// schätzt daraus mit `fertig`/`gesamt` die ganze Größe.
    pub bytes: u64,
    /// Was beim letzten Mal schiefging.
    pub problem: Option<String>,
    /// Wann zuletzt alles da war (Spieler) oder hochgeladen wurde.
    pub zuletzt: Option<u64>,
    /// Beim Spieler (0.5.8): Für sein Konto liegt noch nichts auf dem Server,
    /// und hier ist auch noch nichts.
    pub ohne_stand: bool,
}

/// Was beim Hochladen geschah.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Hochgeladen {
    /// Konten mit neuem Stand.
    pub konten: usize,
    /// Konten, für die sich nichts geändert hat.
    pub unveraendert: usize,
    pub neue_teile: usize,
    pub bytes: u64,
    pub entfernte_teile: usize,
    /// Dateien über 4 GB, die daheim bleiben.
    pub zu_gross: Vec<String>,
    /// Konten von vor Schritt 10, die erst „Passwort zurücksetzen“ brauchen.
    pub ohne_schluessel: Vec<String>,
}

/// Ob und wie gesendet werden darf, solange mehrere Geräte im Spiel sind (0.4.9).
pub(crate) struct Freigabe<'a> {
    /// Wird vor dem Planen und noch einmal gefragt, bevor die Spieler etwas
    /// Neues bekommen: Dieselbe Fassung, sonst ist der Plan überholt.
    pub fassung: &'a dyn Fn() -> Result<Option<u64>, Fehler>,
    /// Bünde von Konten entfernen, die dieses Gerät nicht (mehr) kennt.
    pub aufraeumen: bool,
    /// Wird mitten im Senden gesperrt, schreibt es hier nichts mehr.
    pub wache: Option<Wache>,
}

impl Freigabe<'_> {
    fn schreibe<T>(&self, tat: impl FnOnce() -> Result<T, Fehler>) -> Result<T, Fehler> {
        match &self.wache {
            Some(w) => w.unter(tat).map_err(|_| Fehler::GeraeteZuerst)?,
            None => tat(),
        }
    }
}

/// Lädt hoch, was sich geändert hat. `schritt` bekommt (fertig, gesamt).
pub(crate) fn lade_wiki_hoch(
    fern: &Fern,
    daten: &Datenordner,
    zugang: &Dienstzugang,
    jetzt: u64,
    freigabe: &Freigabe,
    schritt: &mut dyn FnMut(usize, usize),
) -> Result<Hochgeladen, Fehler> {
    let fassung = (freigabe.fassung)()?;
    freigabe.schreibe(|| daten.bereite_raetsel(&kaiserreich_kern::raetsel::heute(kaiserreich_kern::nutzung::jetzt())))?;
    let plan = daten.plane_spielerarchiv(jetzt, &freigabe.wache.clone().unwrap_or_default()).map_err(|f| match f {
        Fehler::Abgebrochen => Fehler::GeraeteZuerst,
        f => f,
    })?;
    let ids: Vec<String> = plan.teile.iter().map(|t| t.id.clone()).collect();
    let fehlende: std::collections::BTreeSet<String> = fk::fehlende_teile(fern, zugang, &ids)?
        .into_iter()
        .collect();
    let staende = fk::archivstaende(fern, zugang)?;
    let neue: Vec<_> = plan
        .buende
        .iter()
        .filter(|b| !b.unveraendert || staende.get(&b.konto) != Some(&b.stand))
        .collect();
    let gesamt = fehlende.len() + neue.len();
    schritt(0, gesamt);
    let mut bytes = 0u64;
    let mut fertig = 0;
    for t in plan.teile.iter().filter(|t| fehlende.contains(&t.id)) {
        let inhalt = t.verschlossen()?;
        bytes += inhalt.len() as u64;
        fk::lade_teil_hoch(fern, zugang, &t.id, &inhalt)?;
        fertig += 1;
        schritt(fertig, gesamt);
    }
    // Die Teile sind verschlossen; erst ein Bund zeigt den Spielern etwas.
    if !neue.is_empty() && (freigabe.fassung)()? != fassung {
        return Err(Fehler::GeraeteZuerst);
    }
    for b in &neue {
        fk::lade_bund_hoch(fern, zugang, &b.konto, &b.inhalt)?;
        freigabe.schreibe(|| daten.merke_spielerarchiv(b))?;
        fertig += 1;
        schritt(fertig, gesamt);
    }
    let konten: Vec<String> = plan.buende.iter().map(|b| b.konto.clone()).collect();
    let entfernte_teile = if freigabe.aufraeumen { fk::raeume_archiv_auf(fern, zugang, &konten)? } else { 0 };
    // Alles ist oben (12d): Ab hier zählt „Änderungen senden (n)“ neu, und
    // kleine Änderungen bis jetzt sind unterwegs.
    freigabe.schreibe(|| {
        daten.merke_gesendet(&plan)?;
        daten.vergiss_leise(jetzt)
    })?;
    Ok(Hochgeladen {
        konten: neue.len(),
        unveraendert: plan.buende.len() - neue.len(),
        neue_teile: fehlende.len(),
        bytes,
        entfernte_teile,
        zu_gross: plan.zu_gross,
        ohne_schluessel: plan.ohne_schluessel,
    })
}

/// Holt beim Spieler, was fehlt. `None`, wenn es nichts Neues gibt.
pub(crate) fn hole_wiki(
    fern: &Fern,
    daten: &Datenordner,
    sitzung: &str,
    jetzt: u64,
    schritt: &mut dyn FnMut(usize, usize),
    geladen: &mut dyn FnMut(u64),
) -> Result<Option<Archivergebnis>, Fehler> {
    let Some(stand) = fk::archivstand(fern, sitzung)? else {
        return Ok(None);
    };
    if daten.archivstand().as_deref() == Some(stand.as_str()) {
        return Ok(None);
    }
    let roh = fk::hole_bund(fern, sitzung)?.ok_or(Fehler::ArchivUnvollstaendig)?;
    let mut abgleich = daten.beginne_archivabgleich(&roh)?;
    let fehlende = abgleich.fehlende();
    schritt(0, fehlende.len());
    let mut bytes = 0u64;
    for (i, id) in fehlende.iter().enumerate() {
        // Fehlt ein Teil, lädt die Spielleitung gerade hoch: später weiter.
        let teil = fk::hole_teil(fern, sitzung, id)?.ok_or(Fehler::ArchivUnvollstaendig)?;
        abgleich.lege_ab(daten, id, &teil)?;
        bytes += teil.len() as u64;
        geladen(bytes);
        schritt(i + 1, fehlende.len());
    }
    abgleich.schliesse(daten, jetzt).map(Some)
}

/// Für die Rück-Sicherung: Holt die Teile, die hier noch fehlen, und
/// liefert die Liste aller Teile auf dem Server.
pub(crate) fn sichere_teile(
    fern: &Fern,
    daten: &Datenordner,
    zugang: &Dienstzugang,
    basis: &Path,
) -> Result<Vec<String>, Fehler> {
    let alle = fk::alle_teile(fern, zugang)?;
    for id in daten.fehlende_sicherungsteile(basis, &alle) {
        if let Some(b) = fk::hole_sicherungsteil(fern, zugang, &id)? {
            daten.speichere_sicherungsteil(basis, &id, &b)?;
        }
    }
    Ok(alle)
}

fn setze(zustand: &Zustand, tat: impl FnOnce(&mut Archivlage)) {
    tat(&mut sperre(&zustand.archiv));
}

/// Meldet den Fortschritt höchstens alle Viertelsekunde an die Oberfläche.
fn melder<'a>(app: &'a AppHandle, zustand: &'a Zustand) -> impl FnMut(usize, usize) + 'a {
    let mut zuletzt: Option<Instant> = None;
    move |fertig, gesamt| {
        setze(zustand, |l| (l.fertig, l.gesamt) = (fertig, gesamt));
        if fertig == gesamt || zuletzt.is_none_or(|z| z.elapsed() > Duration::from_millis(250)) {
            zuletzt = Some(Instant::now());
            melde(app, "spielerarchiv", "app", sperre(&zustand.archiv).clone());
        }
    }
}

fn spielleitung(zustand: &Zustand) -> Result<Datenordner, Fehler> {
    if sperre(&zustand.anmeldung).is_none() || sperre(&zustand.spieler).is_some() {
        return Err(Fehler::NurSpielleitung);
    }
    zustand.datenordner()
}

/// „Wiki für Spieler hochladen“ und „Änderungen senden“. Ist dieser PC nicht
/// mit den anderen Geräten abgeglichen, scheitert es mit
/// [`Fehler::GeraeteZuerst`]; nach der Rückfrage kommt der Aufruf noch einmal
/// mit `trotzdem`. Konten gehen auch dann nicht mit.
#[tauri::command]
pub(crate) async fn archiv_hochladen(app: AppHandle, trotzdem: Option<bool>) -> Result<Hochgeladen, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let begonnen = Instant::now();
        let ergebnis = lade_jetzt_hoch(&app, trotzdem == Some(true));
        crate::livebefehle::nach_dem_senden(&app, &ergebnis, begonnen);
        ergebnis
    })
    .await
    .map_err(|e| Fehler::Dienst {
        grund: e.to_string(),
    })?
}

/// Lädt hoch, was sich geändert hat; für den Knopf und für das
/// automatische Senden (12d).
pub(crate) fn lade_jetzt_hoch(app: &AppHandle, trotzdem: bool) -> Result<Hochgeladen, Fehler> {
    {
        let zustand = app.state::<Zustand>();
        let wache = crate::geraetebefehle::wache(&zustand);
        let daten = spielleitung(&zustand)?;
        let zugang = daten.dienstzugang()?.ok_or(Fehler::DienstFehlt)?;
        // Was hier noch wartet, geht zuerst zu den eigenen Geräten.
        let auf_stand = crate::geraetebefehle::bringe_auf_stand(&zustand);
        if let (Err(Fehler::GeraeteZuerst), false) = (&auf_stand, trotzdem) {
            return Err(Fehler::GeraeteZuerst);
        }
        // Mit `trotzdem` auf dem Stand: ein gewöhnliches Senden.
        let trotzdem = trotzdem && auf_stand.is_err();
        let freigabe = Freigabe {
            fassung: &|| if trotzdem { Ok(None) } else { crate::geraetebefehle::bringe_auf_stand(&zustand) },
            aufraeumen: !trotzdem,
            wache: Some(wache),
        };
        // Nicht zugleich mit der Rück-Sicherung: Die soll einen ganzen Stand sehen.
        let _sperre = sperre(&zustand.ruecksicherungssperre);
        setze(&zustand, |l| {
            *l = Archivlage {
                laeuft: Some("hochladen".into()),
                zuletzt: l.zuletzt,
                ..Default::default()
            }
        });
        let hoch = || {
            lade_wiki_hoch(
                &Fern::neu(&zugang.adresse),
                &daten,
                &zugang,
                geraet::jetzt(),
                &freigabe,
                &mut melder(app, &zustand),
            )
        };
        let mut ergebnis = hoch();
        // Brachte der Abgleich dabei etwas Neues mit, gleich noch einmal planen.
        if matches!(ergebnis, Err(Fehler::GeraeteZuerst)) && crate::geraetebefehle::ist_auf_stand(&zustand) && spielleitung(&zustand).is_ok() {
            ergebnis = hoch();
        }
        setze(&zustand, |l| {
            l.laeuft = None;
            l.problem = ergebnis.as_ref().err().filter(|f| !matches!(f, Fehler::GeraeteZuerst)).map(|f| f.to_string());
            if ergebnis.is_ok() {
                l.zuletzt = Some(geraet::jetzt());
            }
        });
        melde(
            app,
            "spielerarchiv",
            "app",
            sperre(&zustand.archiv).clone(),
        );
        ergebnis
    }
}

/// Zählt, wie viele Artikel seit dem letzten Senden anders sind (12d,
/// „Erst nach Klick auf Senden“). Lädt nichts hoch.
pub(crate) fn zaehle_offene(app: &AppHandle) -> Result<Option<usize>, Fehler> {
    let zustand = app.state::<Zustand>();
    // Vor allem anderen: Wird danach gesperrt, schreibt das Zählen nichts mehr.
    let wache = crate::geraetebefehle::wache(&zustand);
    let daten = spielleitung(&zustand)?;
    if daten.dienstzugang()?.is_none() {
        return Ok(None);
    }
    let _sperre = sperre(&zustand.ruecksicherungssperre);
    let plan = daten.plane_spielerarchiv(geraet::jetzt(), &wache)?;
    Ok(daten.offene_aenderungen(&plan))
}

/// Für welche Konten schon ein Wiki auf dem Server liegt (0.5.8). `None`
/// ohne Server.
#[tauri::command]
pub(crate) async fn archiv_konten(app: AppHandle) -> Result<Option<Vec<String>>, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(zugang) = spielleitung(&app.state::<Zustand>())?.dienstzugang()? else {
            return Ok(None);
        };
        Ok(Some(fk::archivstaende(&Fern::neu(&zugang.adresse), &zugang)?.into_keys().collect()))
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// Wie weit Hochladen oder Laden sind.
#[tauri::command]
pub(crate) fn archiv_lage(zustand: tauri::State<'_, Zustand>) -> Archivlage {
    sperre(&zustand.archiv).clone()
}

/// Holt beim angemeldeten Spieler den neuen Stand, falls es einen gibt.
/// Läuft schon ein Abgleich, tut es nichts.
pub(crate) fn gleiche_wiki_ab(app: &AppHandle) -> Result<Option<Archivergebnis>, Fehler> {
    let zustand = app.state::<Zustand>();
    let Some((daten, fern, sitzung, _)) = crate::fernbefehle::mit_server(&zustand) else {
        return Ok(None);
    };
    if zustand
        .archiv_laeuft
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Ok(None);
    }
    setze(&zustand, |l| {
        l.laeuft = Some("laden".into());
        (l.fertig, l.gesamt, l.bytes) = (0, 0, 0);
    });
    let ergebnis = hole_wiki(
        &fern,
        &daten,
        &sitzung,
        geraet::jetzt(),
        &mut melder(app, &zustand),
        &mut |b| setze(&zustand, |l| l.bytes = b),
    );
    setze(&zustand, |l| {
        l.laeuft = None;
        l.problem = match &ergebnis {
            // Ohne Netz läuft die App mit dem letzten Stand weiter.
            Err(Fehler::ServerWeg { .. }) | Ok(_) => None,
            Err(f) => Some(f.to_string()),
        };
        if ergebnis.is_ok() {
            l.zuletzt = Some(geraet::jetzt());
            l.ohne_stand = daten.archivstand().is_none();
        }
    });
    zustand.archiv_laeuft.store(false, Ordering::SeqCst);
    if let Ok(Some(e)) = &ergebnis {
        melde(app, "arbeitsbereiche", "app", ());
        // Hintergründe und Musik kommen mit dem Abgleich; das Menü soll sie
        // ohne Neustart zeigen (0.4.7).
        crate::vergiss_fehlenden_hintergrund(&zustand, &daten);
        crate::melde_menue(app, &daten);
        crate::melde_design(app, &daten);
        // Neue oder sichtbar geänderte Artikel: Die Oberfläche entscheidet,
        // ob sie „Neue Inhalte verfügbar“ oder einzelne Hinweise zeigt.
        if !e.neuigkeiten.is_empty() {
            melde(
                app,
                "livehinweise",
                "app",
                Livemeldung {
                    neuigkeiten: e.neuigkeiten.clone(),
                    erster: e.erster,
                },
            );
        }
    }
    melde(app, "spielerarchiv", "app", sperre(&zustand.archiv).clone());
    ergebnis
}

/// Im Hintergrund, damit die Oberfläche frei bleibt.
pub(crate) fn gleiche_wiki_ab_im_hintergrund(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let _ = gleiche_wiki_ab(&app);
    });
}

/// Der Spieler will die lange Fassung eines Hintergrunds haben oder nicht mehr
/// (0.5.4). Lädt oder entfernt sie gleich und kehrt erst danach zurück.
#[tauri::command]
pub(crate) async fn spieler_langfassung(app: AppHandle, video: String, an: bool) -> Result<(), Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let daten = match crate::fernbefehle::mit_server(&zustand) {
            Some((daten, ..)) => daten,
            // Ohne Server verschwindet sie beim nächsten Abgleich.
            None if !an && sperre(&zustand.spieler).is_some() => zustand.datenordner()?,
            None => return Err(Fehler::ServerWeg { grund: "nicht angemeldet".into() }),
        };
        // Läuft gerade ein Abgleich, wartet der Wunsch auf dessen Ende.
        while zustand.archiv_laeuft.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(300));
        }
        daten.wuensche_langfassung(&video, an)?;
        let ergebnis = gleiche_wiki_ab(&app).map(|_| ());
        crate::melde_menue(&app, &daten);
        ergebnis
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// „Jetzt abgleichen“ beim Spieler.
#[tauri::command]
pub(crate) async fn spieler_archiv_abgleichen(
    app: AppHandle,
) -> Result<Option<Archivergebnis>, Fehler> {
    tauri::async_runtime::spawn_blocking(move || gleiche_wiki_ab(&app))
        .await
        .map_err(|e| Fehler::Dienst {
            grund: e.to_string(),
        })?
}

#[cfg(test)]
#[path = "archiv_tests.rs"]
pub(crate) mod tests;
