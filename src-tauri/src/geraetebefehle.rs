//! Der Abgleich zwischen den Geräten der Spielleitung (Schritt 12f).
//!
//! Die Regeln stehen im Kern (`kern/src/geraete.rs`). Hier läuft der Weg
//! zum Dienst: Bund holen, Plan machen, fehlende Teile holen und neue
//! hochladen, neuen Bund senden. Ein Faden gleicht etwa 30 Sekunden nach
//! der letzten Änderung ab, beim Start, alle drei Minuten ein Blick, ob ein
//! anderes Gerät etwas geändert hat, und alle zehn Minuten ganz.
//!
//! Dazu der Kasten für ein neues Gerät und „Von meinem anderen PC holen“.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::geraete::{self, Angewandt, Bund, Ersetzt, Geraeteschluessel, Konflikt};
use kaiserreich_kern::krypto::{Kosten, Schluessel};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State};

use crate::fernkonten::{self as fk, Fern};
use crate::{Zustand, melde, sperre};

/// So lange Ruhe nach der letzten Änderung, bevor abgeglichen wird.
const RUHE: Duration = Duration::from_secs(30);
/// So oft ein kurzer Blick, ob ein anderes Gerät etwas geändert hat.
const BLICK: Duration = Duration::from_secs(180);
/// So oft ein ganzer Abgleich, auch ohne bemerkte Änderung.
const GANZ: Duration = Duration::from_secs(600);
/// Nach einem Fehler erst wieder nach dieser Zeit.
const NACH_FEHLER: Duration = Duration::from_secs(120);

/// Wie teuer der Prüfwert des Passworts für den Kasten ist.
#[cfg(not(test))]
pub(crate) const KASTENKOSTEN: Kosten = Kosten::STARK;
#[cfg(test)]
pub(crate) const KASTENKOSTEN: Kosten = Kosten::PROBE;

const FREMDER_SCHLUESSEL: &str = "Auf dem Server liegt ein Abgleich mit einem anderen Admin-Schlüssel. Dieses Gerät wurde getrennt eingerichtet. Richte es über „Von meinem anderen PC holen“ in einem leeren Datenordner neu ein.";

/// Wie es um den Abgleich auf diesem Gerät steht.
#[derive(Default)]
pub(crate) struct Geraetelage {
    gesehen: Option<u64>,
    geaendert_seit: Option<Instant>,
    letzter_blick: Option<Instant>,
    letzter_ganzer: Option<Instant>,
    nicht_vor: Option<Instant>,
    problem: Option<String>,
    laeuft: bool,
    fertig: usize,
    gesamt: usize,
    zuletzt: Option<Angewandt>,
}

/// Was die Oberfläche erfährt.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Geraeteansicht {
    /// Ob es hier einen Abgleich geben kann.
    moeglich: bool,
    /// Warum nicht.
    grund: Option<String>,
    eingerichtet: bool,
    zuletzt: Option<u64>,
    problem: Option<String>,
    laeuft: bool,
    fertig: usize,
    gesamt: usize,
    konflikte: usize,
    ersetzt: usize,
    /// Ob ein neues Gerät mit dem Passwort an den Kasten kommt.
    kasten_passwort: bool,
    /// Mit wie vielen Notfall-Codes.
    kasten_codes: usize,
    letztes: Option<Angewandt>,
}

/// Was ein Abgleich getan hat.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct Abgleich {
    pub angewandt: Angewandt,
    pub hochgeladen: usize,
    pub bytes: u64,
    pub zu_gross: Vec<String>,
    pub unlesbar: Vec<String>,
    pub kasten: bool,
}

/// Alles, was ein Abgleich braucht.
pub(crate) struct Lage {
    pub daten: Datenordner,
    pub fern: Fern,
    pub zugang: Dienstzugang,
    pub haupt: Schluessel,
}

fn bearer(zugang: &Dienstzugang) -> String {
    format!("Bearer {}", zugang.schluessel)
}

fn antwort<T: serde::de::DeserializeOwned>(status: u16, text: &str) -> Result<T, Fehler> {
    if status != 200 {
        return Err(fk::absage(status, text));
    }
    serde_json::from_str(text).map_err(|e| Fehler::Dienst { grund: format!("Die Antwort ist unlesbar ({e}).") })
}

/// Warum es hier keinen Abgleich gibt, oder die Lage dafür.
fn lage(zustand: &Zustand) -> Result<Lage, String> {
    if sperre(&zustand.spieler).is_some() {
        return Err("Nur für die Spielleitung.".into());
    }
    let daten = zustand.datenordner_offen().map_err(|f| f.to_string())?;
    if !daten.ist_geschuetzt() {
        return Err("Der Abgleich braucht ein Admin-Passwort (Einstellungen › Sicherheit).".into());
    }
    let Some(anmeldung) = sperre(&zustand.anmeldung).clone() else {
        return Err("Erst anmelden.".into());
    };
    let zugang = match daten.dienstzugang() {
        Ok(Some(z)) => z,
        _ => return Err("Der Abgleich braucht einen verbundenen Server (Einstellungen › Server).".into()),
    };
    Ok(Lage { fern: Fern::neu(&zugang.adresse), daten, zugang, haupt: anmeldung.schluessel })
}

/// Ein ganzer Abgleich: holen, was dort neu ist, senden, was hier neu ist.
/// Ändert ein anderes Gerät zwischendurch, beginnt er bis zu dreimal neu.
pub(crate) fn gleiche_ab_mit(l: &Lage, jetzt: u64, schritt: &mut dyn FnMut(usize, usize)) -> Result<Abgleich, Fehler> {
    let gs = Geraeteschluessel::aus(&l.haupt);
    let b = bearer(&l.zugang);
    let mut aus = Abgleich::default();
    'runde: for _ in 0..4 {
        #[derive(Deserialize)]
        struct Fernbund {
            version: u64,
            bund: Option<String>,
        }
        let (s, t) = l.fern.rufe_roh("GET", "/admin/geraete/bund", b.clone(), None)?;
        let f: Fernbund = antwort(s, &t)?;
        let fern_bund = match &f.bund {
            None => Bund::default(),
            Some(t) => gs.oeffne_bund(t).ok_or_else(|| Fehler::Dienst { grund: FREMDER_SCHLUESSEL.into() })?,
        };
        let plan = l.daten.plane_geraeteabgleich(&gs, f.version, &fern_bund)?;
        aus.zu_gross = plan.zu_gross.clone();
        aus.unlesbar = plan.unlesbar.clone();

        // Was dem Server fehlt, steht erst nach dem Fragen fest.
        let mut ids: Vec<String> = plan.hochladen.iter().map(|(_, e)| e.teil.clone()).collect::<BTreeSet<_>>().into_iter().collect();
        if !ids.is_empty() {
            ids = fk::fehlende_teile(&l.fern, &l.zugang, &ids)?;
        }
        let fehlende: BTreeSet<String> = ids.into_iter().collect();
        let gesamt = plan.holen.len() + plan.konflikte.len() + plan.ersetzt_fern.len() + fehlende.len();
        let mut fertig = 0;
        schritt(0, gesamt);

        // Erst holen: Dann steht hier, was dort neu ist.
        let ergebnis = l.daten.wende_geraeteplan_an(&plan, jetzt, &mut |id| {
            let teil = fk::hole_sicherungsteil(&l.fern, &l.zugang, id)?.ok_or(Fehler::ArchivUnvollstaendig);
            fertig += 1;
            schritt(fertig, gesamt);
            teil
        })?;
        aus.angewandt.geholt.extend(ergebnis.geholt);
        aus.angewandt.geloescht.extend(ergebnis.geloescht);
        aus.angewandt.konflikte.extend(ergebnis.konflikte);
        aus.angewandt.ersetzt += ergebnis.ersetzt;

        if !plan.aendert_fern() {
            l.daten.merke_geraeteabgleich(f.version, &plan.fern, jetzt)?;
            aus.kasten = sende_kasten(l)?;
            return Ok(aus);
        }
        let mut gesendet = BTreeSet::new();
        for (rel, e) in &plan.hochladen {
            if !fehlende.contains(&e.teil) || !gesendet.insert(e.teil.clone()) {
                continue;
            }
            let inhalt = match l.daten.geraeteteil(&gs, rel, e) {
                // Gerade erst geändert: mit der neuen Fassung noch einmal planen.
                Err(Fehler::TeilGeaendert(_)) => continue 'runde,
                r => r?,
            };
            aus.bytes += inhalt.len() as u64;
            fk::lade_teil_hoch(&l.fern, &l.zugang, &e.teil, &inhalt)?;
            aus.hochgeladen += 1;
            fertig += 1;
            schritt(fertig, gesamt);
        }
        let koerper = json!({ "basis": f.version, "teile": plan.neu.teile(), "bund": gs.versiegle_bund(&plan.neu) });
        let (s, t) = l.fern.rufe_roh("PUT", "/admin/geraete/bund", b.clone(), Some(koerper))?;
        if s == 409 {
            // Ein anderes Gerät war schneller, oder ein Teil fehlt: neu planen.
            continue;
        }
        let neu: Value = antwort(s, &t)?;
        let version = neu["version"].as_u64().unwrap_or(f.version + 1);
        l.daten.merke_geraeteabgleich(version, &plan.neu, jetzt)?;
        aus.kasten = sende_kasten(l)?;
        return Ok(aus);
    }
    Err(Fehler::Dienst { grund: "Ein anderes Gerät gleicht gerade ab. Gleich noch einmal.".into() })
}

/// Erneuert den Kasten auf dem Server, falls nötig.
fn sende_kasten(l: &Lage) -> Result<bool, Fehler> {
    let Some((salz, pruefwerte, inhalt, summe)) = l.daten.kasten_zum_senden(&l.haupt)? else {
        return Ok(false);
    };
    let (s, t) = l.fern.rufe_roh("PUT", "/admin/geraete/kasten", bearer(&l.zugang), Some(json!({ "salz": salz, "pruefwerte": pruefwerte, "inhalt": inhalt })))?;
    let _: Value = antwort(s, &t)?;
    l.daten.merke_kasten_gesendet(&summe)?;
    Ok(true)
}

/// Hat ein anderes Gerät seit dem letzten Abgleich etwas geändert?
fn hat_fremdes(l: &Lage) -> Result<bool, Fehler> {
    let (s, t) = l.fern.rufe_roh("GET", "/admin/geraete/stand", bearer(&l.zugang), None)?;
    let v: Value = antwort(s, &t)?;
    Ok(v["version"].as_u64().unwrap_or(0) != l.daten.geraetebasis().version || !l.daten.geraeteabgleich_eingerichtet())
}

/// Hat dieses Gerät in dieser Sitzung schon ganz abgeglichen? Wo kein
/// Abgleich möglich ist, etwa ohne Server, ist es immer auf dem Stand.
pub(crate) fn ist_auf_stand(zustand: &Zustand) -> bool {
    if lage(zustand).is_err() {
        return true;
    }
    let g = sperre(&zustand.geraete);
    g.letzter_ganzer.is_some() && g.problem.is_none()
}

fn ansicht(zustand: &Zustand) -> Geraeteansicht {
    let g = sperre(&zustand.geraete);
    let (moeglich, grund, daten) = match lage(zustand) {
        Ok(l) => (true, None, Some(l.daten)),
        Err(grund) => (false, Some(grund), zustand.datenordner().ok()),
    };
    let basis = daten.as_ref().map(|d| d.geraetebasis()).unwrap_or_default();
    let k = daten.as_ref().map(|d| d.kastenangaben()).unwrap_or_default();
    Geraeteansicht {
        moeglich,
        grund,
        eingerichtet: daten.as_ref().is_some_and(|d| d.geraeteabgleich_eingerichtet()),
        zuletzt: basis.zuletzt,
        problem: g.problem.clone(),
        laeuft: g.laeuft,
        fertig: g.fertig,
        gesamt: g.gesamt,
        konflikte: daten.as_ref().map(|d| d.geraetekonflikte().len()).unwrap_or(0),
        ersetzt: daten.as_ref().map(|d| d.geraete_ersetzt().len()).unwrap_or(0),
        kasten_passwort: k.passwort.is_some(),
        kasten_codes: k.gueltige_codes().len(),
        letztes: g.zuletzt.clone(),
    }
}

/// Gleicht jetzt ab, wenn es geht, und meldet Fortschritt und Ergebnis.
fn gleiche_jetzt_ab(app: &AppHandle) -> Result<Option<Abgleich>, Fehler> {
    let zustand = app.state::<Zustand>();
    let Ok(l) = lage(&zustand) else {
        return Ok(None);
    };
    let _eins = sperre(&zustand.geraetesperre);
    {
        let mut g = sperre(&zustand.geraete);
        g.laeuft = true;
        g.geaendert_seit = None;
        (g.fertig, g.gesamt) = (0, 0);
    }
    melde(app, "geraete", "app", ansicht(&zustand));
    let mut zuletzt: Option<Instant> = None;
    let ergebnis = gleiche_ab_mit(&l, crate::geraet::jetzt(), &mut |fertig, gesamt| {
        {
            let mut g = sperre(&zustand.geraete);
            (g.fertig, g.gesamt) = (fertig, gesamt);
        }
        if fertig == gesamt || zuletzt.is_none_or(|z| z.elapsed() > Duration::from_millis(300)) {
            zuletzt = Some(Instant::now());
            melde(app, "geraete", "app", ansicht(&zustand));
        }
    });
    // Was während des Abgleichs gespeichert wurde, kommt mit dem nächsten.
    let abweichung = ergebnis.is_ok() && l.daten.geraete_abweichung(&Geraeteschluessel::aus(&l.haupt)).unwrap_or(false);
    {
        let mut g = sperre(&zustand.geraete);
        let jetzt = Instant::now();
        g.laeuft = false;
        if abweichung {
            g.geaendert_seit = Some(jetzt);
        }
        g.letzter_blick = Some(jetzt);
        // Was der Abgleich selbst schrieb, ist keine neue Änderung.
        g.gesehen = Some(kaiserreich_kern::ablage::aenderungen());
        match &ergebnis {
            Ok(a) => {
                g.letzter_ganzer = Some(jetzt);
                g.problem = None;
                g.nicht_vor = None;
                g.zuletzt = Some(a.angewandt.clone());
            }
            Err(f) => {
                g.problem = Some(f.to_string());
                g.nicht_vor = Some(jetzt + NACH_FEHLER);
            }
        }
    }
    if let Ok(a) = &ergebnis {
        let x = &a.angewandt;
        if !x.geholt.is_empty() || !x.geloescht.is_empty() {
            melde(app, "arbeitsbereiche", "app", ());
        }
        if !x.konflikte.is_empty() || x.ersetzt > 0 {
            melde(app, "geraetekonflikte", "app", x.clone());
        }
    }
    melde(app, "geraete", "app", ansicht(&zustand));
    ergebnis.map(Some)
}

/// Startet den Faden des Abgleichs. Läuft, bis die App endet.
pub(crate) fn starte_wache(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(std::sync::atomic::Ordering::Relaxed) {
                return;
            }
            let Ok(l) = lage(&zustand) else {
                continue;
            };
            let jetzt = Instant::now();
            let zaehler = kaiserreich_kern::ablage::aenderungen();
            let (abgleichen, blick) = {
                let mut g = sperre(&zustand.geraete);
                if g.gesehen.is_some_and(|s| s != zaehler) {
                    g.geaendert_seit = Some(jetzt);
                }
                g.gesehen = Some(zaehler);
                let gesperrt = g.nicht_vor.is_some_and(|n| jetzt < n);
                let ruhig = g.geaendert_seit.is_some_and(|o| jetzt.duration_since(o) >= RUHE);
                let ganz = g.letzter_ganzer.is_none_or(|b| jetzt.duration_since(b) >= GANZ);
                let blick = g.letzter_blick.is_none_or(|b| jetzt.duration_since(b) >= BLICK);
                (!gesperrt && (ruhig || ganz), !gesperrt && blick)
            };
            if abgleichen {
                let _ = gleiche_jetzt_ab(&app);
            } else if blick {
                sperre(&zustand.geraete).letzter_blick = Some(jetzt);
                if hat_fremdes(&l).unwrap_or(false) {
                    let _ = gleiche_jetzt_ab(&app);
                }
            }
        }
    });
}

// ---------- Kasten: bei Anmeldung, neuem Passwort und Notfall-Codes ----------

/// Nach einer Anmeldung oder einem neuen Passwort, im Hintergrund: Der
/// Prüfwert für den Kasten ist teuer.
pub(crate) fn merke_passwort(zustand: &Zustand, passwort: &str, immer: bool) {
    let Ok(daten) = zustand.datenordner_offen() else {
        return;
    };
    if sperre(&zustand.spieler).is_some() || !daten.ist_geschuetzt() {
        return;
    }
    let passwort = passwort.to_string();
    std::thread::spawn(move || {
        let _ = daten.merke_passwort_fuer_kasten(&passwort, KASTENKOSTEN, immer);
    });
}

pub(crate) fn merke_codes(zustand: &Zustand, codes: &[String]) {
    if let Ok(daten) = zustand.datenordner_offen() {
        let _ = daten.merke_codes_fuer_kasten(codes);
    }
}

pub(crate) fn vergiss_code(zustand: &Zustand, code: &str) {
    if let Ok(daten) = zustand.datenordner_offen() {
        let _ = daten.vergiss_code_fuer_kasten(code);
    }
}

// ---------- Ein neues Gerät ----------

/// Holt den Kasten vom Server: mit Passwort oder Notfall-Code.
pub(crate) fn hole_kasten(fern: &Fern, eingabe: &str, kosten: Kosten) -> Result<String, Fehler> {
    let (s, t) = fern.rufe_offen("GET", "/geraete/salz", None)?;
    if s == 404 {
        return Err(Fehler::Dienst { grund: "Auf diesem Server hat noch kein Gerät den Abgleich eingerichtet. Starte ihn erst auf deinem anderen PC.".into() });
    }
    let v: Value = antwort(s, &t)?;
    let salz = kaiserreich_kern::geraete::aus_hex(v["salz"].as_str().unwrap_or("")).unwrap_or_default();
    let pruefwerte = vec![geraete::pruefwert_passwort(eingabe, &salz, kosten)?, geraete::pruefwert_code(eingabe, &salz)];
    let (s, t) = fern.rufe_offen("POST", "/geraete/kasten", Some(json!({ "pruefwerte": pruefwerte })))?;
    match s {
        401 => Err(Fehler::Dienst { grund: "Passwort oder Notfall-Code stimmen nicht.".into() }),
        429 => Err(Fehler::ZuVieleVersuche { sekunden: 600 }),
        _ => {
            let v: Value = antwort(s, &t)?;
            Ok(v["inhalt"].as_str().unwrap_or("").to_string())
        }
    }
}

/// „Von meinem anderen PC holen“: Kasten holen, Schutzdatei ablegen,
/// anmelden (mit Passwort, oder mit Notfall-Code und neuem Passwort),
/// Zugang übernehmen. Das Wiki kommt danach mit dem Abgleich.
#[tauri::command]
pub(crate) async fn geraete_einrichten(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    adresse: String,
    eingabe: String,
    code: Option<String>,
    neues: Option<String>,
) -> Result<crate::schutzbefehle::Anmeldeantwort, Fehler> {
    crate::schutzbefehle::pruefe_wartezeit(&zustand)?;
    let daten = zustand.datenordner_offen()?;
    let adresse = kaiserreich_kern::dienstzugang::pruefe_adresse(&adresse)?;
    let fern = Fern::neu(&adresse);
    let (eingabe2, kosten) = (eingabe.clone(), KASTENKOSTEN);
    let inhalt = tauri::async_runtime::spawn_blocking(move || hole_kasten(&fern, &eingabe2, kosten))
        .await
        .map_err(|e| Fehler::Dienst { grund: e.to_string() })??;
    let versiegelt = daten.richte_aus_kasten_ein(&inhalt)?;
    let code = code.filter(|c| !c.trim().is_empty());
    let jetzt = crate::geraet::jetzt();
    let anmeldung = match &neues {
        Some(neues) => crate::schutzbefehle::zaehle(&zustand, daten.setze_passwort_zurueck(&eingabe, code.as_deref(), neues, jetzt)),
        None => crate::schutzbefehle::zaehle(&zustand, daten.melde_an(&eingabe, code.as_deref(), jetzt)),
    };
    let anmeldung = match anmeldung {
        Ok(a) => a,
        Err(f) => {
            // Ohne Anmeldung bleibt der Ordner, wie er war.
            let _ = std::fs::remove_file(daten.wurzel.join(kaiserreich_kern::schutz::DATEI));
            return Err(f);
        }
    };
    daten.uebernimm_zugang_aus_kasten(&anmeldung.schluessel, &versiegelt)?;
    let antwort = crate::schutzbefehle::uebernimm(&app, &zustand, &daten, anmeldung)?;
    match &neues {
        Some(n) => {
            vergiss_code(&zustand, &eingabe);
            merke_passwort(&zustand, n, true);
        }
        None => merke_passwort(&zustand, &eingabe, false),
    }
    // Gleich den ersten Abgleich: Er holt das ganze Wiki.
    sperre(&zustand.geraete).letzter_ganzer = None;
    Ok(antwort)
}

// ---------- Befehle ----------

#[tauri::command]
pub(crate) fn geraete_stand(zustand: State<'_, Zustand>) -> Geraeteansicht {
    ansicht(&zustand)
}

#[tauri::command]
pub(crate) async fn geraete_abgleichen(app: AppHandle) -> Result<Geraeteansicht, Fehler> {
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        sperre(&a.state::<Zustand>().geraete).nicht_vor = None;
        gleiche_jetzt_ab(&a)
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })??;
    Ok(ansicht(&app.state::<Zustand>()))
}

#[tauri::command]
pub(crate) fn geraete_konflikte(zustand: State<'_, Zustand>) -> Result<Vec<Konfliktansicht>, Fehler> {
    let daten = zustand.datenordner()?;
    Ok(daten
        .geraetekonflikte()
        .into_iter()
        .map(|k| {
            let hier = kaiserreich_kern::ablage::lies_text(&daten.wurzel.join(&k.pfad)).unwrap_or_default();
            Konfliktansicht { konflikt: k, hier }
        })
        .collect())
}

#[derive(Serialize)]
pub(crate) struct Konfliktansicht {
    #[serde(flatten)]
    konflikt: Konflikt,
    /// Die Fassung dieses Geräts, wie sie jetzt ist.
    hier: String,
}

/// Löst einen Konflikt. `text`: die Fassung, die gelten soll; ohne bleibt
/// die dieses Geräts.
#[tauri::command]
pub(crate) fn geraete_konflikt_loesen(app: AppHandle, zustand: State<'_, Zustand>, id: String, text: Option<String>) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    if daten.loese_geraetekonflikt(&id, text.as_deref())?.is_some() && text.is_some() {
        melde(&app, "arbeitsbereiche", "app", ());
    }
    melde(&app, "geraete", "app", ansicht(&zustand));
    Ok(())
}

#[tauri::command]
pub(crate) fn geraete_ersetzt(zustand: State<'_, Zustand>) -> Result<Vec<Ersetzt>, Fehler> {
    Ok(zustand.datenordner()?.geraete_ersetzt())
}

#[tauri::command]
pub(crate) fn geraete_ersetzt_zurueck(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<(), Fehler> {
    let daten = zustand.datenordner()?;
    if daten.stelle_ersetzt_wieder_her(&id)?.is_some() {
        daten.vergiss_ersetzt(&id)?;
        melde(&app, "arbeitsbereiche", "app", ());
    }
    melde(&app, "geraete", "app", ansicht(&zustand));
    Ok(())
}

#[tauri::command]
pub(crate) fn geraete_ersetzt_vergessen(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<(), Fehler> {
    zustand.datenordner()?.vergiss_ersetzt(&id)?;
    melde(&app, "geraete", "app", ansicht(&zustand));
    Ok(())
}

#[cfg(test)]
#[path = "geraete_tests.rs"]
mod tests;
