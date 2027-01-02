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
use std::sync::atomic::Ordering;
use std::sync::{Arc, MutexGuard};
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::geraete::{AlterOrdner, Ordneruebernahme, self, Angewandt, Bund, Ersetzt, Geraeteschluessel, Konflikt, Wache};
use kaiserreich_kern::ki::ordner::ist_verwaltung;
use kaiserreich_kern::krypto::{Kosten, Schluessel};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State};

use crate::fernkonten::{self as fk, Fern};
use crate::{Zustand, melde, sperre};

/// So lange Ruhe nach der letzten Änderung, bevor abgeglichen wird.
const RUHE: Duration = Duration::from_secs(30);
/// Dasselbe nach einer Änderung am Wiki, wenn der Dienst Bescheid sagt (0.6.10).
const RUHE_LIVE: Duration = Duration::from_secs(2);
/// So oft ein kurzer Blick, ob ein anderes Gerät etwas geändert hat.
const BLICK: Duration = Duration::from_secs(180);
/// So oft ein ganzer Abgleich, auch ohne bemerkte Änderung.
const GANZ: Duration = Duration::from_secs(600);
/// Länger als so her gilt ein Abgleich nicht mehr als frisch genug, um den
/// Spielern von selbst etwas zu schicken. Etwas mehr als [`GANZ`], damit ein
/// laufender Betrieb nie wartet.
const FRISCH: Duration = Duration::from_secs(15 * 60);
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
    /// Am Wiki wurde etwas geändert, nicht nur an einem Entwurf.
    eilig: bool,
    letzter_ganzer: Option<Instant>,
    nicht_vor: Option<Instant>,
    problem: Option<String>,
    laeuft: bool,
    fertig: usize,
    gesamt: usize,
    zuletzt: Option<Angewandt>,
    /// Zählt, wie oft sich der Datenordner von außen geändert hat: durch
    /// einen Abgleich, der etwas holte, oder weil einer enden musste.
    fremdes: u64,
    /// Was Abgleiche vor dem Senden taten und die Oberfläche noch nicht weiß.
    zu_melden: Option<Angewandt>,
    /// Ob seit der Anmeldung nachgesehen ist, dass nichts offen liegt.
    offenes_geprueft: bool,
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
    /// Hält Schreiben und Sperren auseinander und beendet den Abgleich.
    pub wache: Wache,
}

impl Lage {
    /// Etwas über das Netz, das dauern kann. Endet der Abgleich, etwa weil
    /// gesperrt wird, wartet niemand mehr darauf: Was noch unterwegs ist,
    /// kommt an und wird vergessen.
    fn netz<T: Send + 'static>(&self, tat: impl FnOnce(&Fern, &Dienstzugang) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
        self.wache.pruefe()?;
        let (tx, rx) = std::sync::mpsc::channel();
        let (fern, zugang) = (self.fern.clone(), self.zugang.clone());
        std::thread::spawn(move || {
            let _ = tx.send(tat(&fern, &zugang));
        });
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(r) => {
                    self.wache.pruefe()?;
                    return r;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => self.wache.pruefe()?,
                Err(e) => return Err(Fehler::Dienst { grund: e.to_string() }),
            }
        }
    }
}

/// Beendet einen laufenden Abgleich vor seiner nächsten Datei. Danach gilt
/// dieses Gerät erst nach einem neuen Abgleich wieder als auf dem Stand.
pub(crate) fn beende_abgleich(zustand: &Zustand) {
    zustand.geraetelauf.fetch_add(1, Ordering::SeqCst);
    let mut g = sperre(&zustand.geraete);
    (g.letzter_ganzer, g.letzter_blick, g.nicht_vor, g.problem) = (None, None, None, None);
    g.fremdes += 1;
    g.offenes_geprueft = false;
}

/// Beendet einen laufenden Abgleich und lässt keinen neuen beginnen, solange
/// das Ergebnis lebt.
pub(crate) fn halte_abgleich_an(zustand: &Zustand) -> MutexGuard<'_, ()> {
    loop {
        // Bei jedem Versuch neu: Auch einer, der gerade erst beginnt, endet.
        beende_abgleich(zustand);
        match zustand.geraetesperre.try_lock() {
            Ok(g) => return g,
            Err(std::sync::TryLockError::Poisoned(g)) => return g.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

/// Hält Abgleich, Sicherung und Speichern an, solange das Ergebnis lebt: für
/// alles, was den ganzen Datenordner tauscht. Einen laufenden Abgleich
/// beendet es, statt auf ihn zu warten. Die Reihenfolge der Sperren ist
/// überall dieselbe: `geraetesperre`, `sicherungssperre`, `schreibsperre`.
/// Die `ruecksicherungssperre` kommt, wo sie dazugehört, vor allen dreien.
pub(crate) fn halte_alles_an(zustand: &Zustand) -> [MutexGuard<'_, ()>; 3] {
    let halt = [halte_abgleich_an(zustand), sperre(&zustand.sicherungssperre), sperre(&zustand.schreibsperre)];
    // Einer, der inzwischen fertig wurde, zählt auch nicht mehr.
    beende_abgleich(zustand);
    halt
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

/// Für alles, was nach einem Weg über das Netz in den Datenordner schreibt.
/// Vor allem anderen holen: Wird danach gesperrt oder gewechselt, schreibt es
/// nichts mehr.
pub(crate) fn wache(zustand: &Zustand) -> Wache {
    Wache::neu(Arc::clone(&zustand.schreibsperre), Arc::clone(&zustand.geraetelauf))
}

/// Warum es hier keinen Abgleich gibt, oder die Lage dafür.
fn lage(zustand: &Zustand) -> Result<Lage, String> {
    let wache = wache(zustand);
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
        _ => return Err("Der Abgleich braucht einen verbundenen Server (Einstellungen › Server und Geräte).".into()),
    };
    Ok(Lage { fern: Fern::neu(&zugang.adresse), daten, zugang, haupt: anmeldung.schluessel, wache })
}

/// Ein ganzer Abgleich: holen, was dort neu ist, senden, was hier neu ist.
/// Ändert ein anderes Gerät zwischendurch, beginnt er bis zu dreimal neu.
pub(crate) fn gleiche_ab_mit(l: &Lage, jetzt: u64, schritt: &mut dyn FnMut(usize, usize)) -> Result<Abgleich, Fehler> {
    let gs = Geraeteschluessel::aus(&l.haupt);
    let b = bearer(&l.zugang);
    let mut aus = Abgleich::default();
    // Warum zuletzt neu geplant wurde. Ein anderes Gerät nur, wenn der Server es sagt.
    let mut anderes_geraet = false;
    'runde: for _ in 0..4 {
        #[derive(Deserialize)]
        struct Fernbund {
            version: u64,
            bund: Option<String>,
        }
        let b2 = b.clone();
        let (s, t) = l.netz(move |f, _| f.rufe_roh("GET", "/admin/geraete/bund", b2, None))?;
        let f: Fernbund = antwort(s, &t)?;
        let fern_bund = match &f.bund {
            None => Bund::default(),
            Some(t) => gs.oeffne_bund(t).ok_or_else(|| Fehler::Dienst { grund: FREMDER_SCHLUESSEL.into() })?,
        };
        let plan = match l.daten.plane_geraeteabgleich(&gs, f.version, &fern_bund, &l.wache) {
            // Beim Planen wurde ein Arbeitsbereich umbenannt oder gelöscht.
            Err(Fehler::TeilGeaendert(_)) => {
                anderes_geraet = false;
                continue;
            }
            r => r?,
        };
        aus.zu_gross = plan.zu_gross.clone();
        aus.unlesbar = plan.unlesbar.clone();

        // Was dem Server fehlt, steht erst nach dem Fragen fest.
        let mut ids: Vec<String> = plan.hochladen.iter().map(|(_, e)| e.teil.clone()).collect::<BTreeSet<_>>().into_iter().collect();
        if !ids.is_empty() {
            ids = l.netz(move |f, z| fk::fehlende_teile(f, z, &ids))?;
        }
        let fehlende: BTreeSet<String> = ids.into_iter().collect();
        let gesamt = plan.holen.len() + plan.konflikte.len() + plan.ersetzt_fern.len() + fehlende.len();
        let mut fertig = 0;
        schritt(0, gesamt);

        // Erst holen: Dann steht hier, was dort neu ist.
        let ergebnis = l.daten.wende_geraeteplan_an(&plan, jetzt, &mut |id| {
            let id = id.to_string();
            let teil = l.netz(move |f, z| fk::hole_sicherungsteil(f, z, &id))?.ok_or(Fehler::ArchivUnvollstaendig);
            fertig += 1;
            schritt(fertig, gesamt);
            teil
        })?;
        let neu_planen = ergebnis.neu_planen;
        aus.angewandt.nimm_dazu(ergebnis);
        if neu_planen {
            // Hier steht jetzt eine Fassung, die der Plan nicht kennt.
            anderes_geraet = false;
            continue;
        }

        if !plan.aendert_fern() {
            l.daten.merke_geraeteabgleich(f.version, &plan, jetzt)?;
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
                Err(Fehler::TeilGeaendert(_)) => {
                    anderes_geraet = false;
                    continue 'runde;
                }
                r => r?,
            };
            aus.bytes += inhalt.len() as u64;
            let teil = e.teil.clone();
            l.netz(move |f, z| fk::lade_teil_hoch(f, z, &teil, &inhalt))?;
            aus.hochgeladen += 1;
            fertig += 1;
            schritt(fertig, gesamt);
        }
        l.daten.merke_unterwegs(&plan)?;
        let koerper = json!({ "basis": f.version, "teile": plan.neu.teile(), "bund": gs.versiegle_bund(&plan.neu) });
        let b2 = b.clone();
        let (s, t) = l.netz(move |f, _| f.rufe_roh("PUT", "/admin/geraete/bund", b2, Some(koerper)))?;
        if s == 409 {
            // Ein anderes Gerät war schneller, oder ein Teil fehlt: neu planen.
            anderes_geraet = serde_json::from_str::<Value>(&t).is_ok_and(|v| v["art"] == "konflikt");
            continue;
        }
        let neu: Value = antwort(s, &t)?;
        let version = neu["version"].as_u64().unwrap_or(f.version + 1);
        l.daten.merke_geraeteabgleich(version, &plan, jetzt)?;
        aus.kasten = sende_kasten(l)?;
        return Ok(aus);
    }
    let grund = if anderes_geraet { "Ein anderes Gerät gleicht gerade ab. Gleich noch einmal." } else { "Währenddessen hat sich hier noch etwas geändert. Gleiche gleich noch einmal ab." };
    Err(Fehler::Dienst { grund: grund.into() })
}

/// Erneuert den Kasten auf dem Server, falls nötig.
fn sende_kasten(l: &Lage) -> Result<bool, Fehler> {
    let Some((salz, pruefwerte, inhalt, summe)) = l.daten.kasten_zum_senden(&l.haupt)? else {
        return Ok(false);
    };
    let koerper = json!({ "salz": salz, "pruefwerte": pruefwerte, "inhalt": inhalt });
    let (s, t) = l.netz(move |f, z| f.rufe_roh("PUT", "/admin/geraete/kasten", bearer(z), Some(koerper)))?;
    let _: Value = antwort(s, &t)?;
    l.daten.merke_kasten_gesendet(&summe, &l.wache)?;
    Ok(true)
}

/// Hat ein anderes Gerät seit dem letzten Abgleich etwas geändert?
fn hat_fremdes(l: &Lage) -> Result<bool, Fehler> {
    let (s, t) = l.fern.rufe_roh("GET", "/admin/geraete/stand", bearer(&l.zugang), None)?;
    let v: Value = antwort(s, &t)?;
    Ok(v["version"].as_u64().unwrap_or(0) != l.daten.geraetebasis().version || !l.daten.geraeteabgleich_eingerichtet())
}

impl Geraetelage {
    fn ist_frisch(&self, jetzt: Instant) -> bool {
        !self.laeuft && self.problem.is_none() && self.letzter_ganzer.is_some_and(|g| jetzt.duration_since(g) < FRISCH)
    }
}

/// Hat dieses Gerät seit der Anmeldung ganz abgeglichen, und ist das nicht zu
/// lange her? Wo kein Abgleich möglich ist, etwa ohne Server, ist es immer
/// auf dem Stand.
pub(crate) fn ist_auf_stand(zustand: &Zustand) -> bool {
    lage(zustand).is_err() || sperre(&zustand.geraete).ist_frisch(Instant::now())
}

/// Ist dieses Gerät auf dem Stand der anderen (0.4.9)? Nur, wenn
/// es auf dem Stand ist und der Server das bestätigt; sonst
/// [`Fehler::GeraeteZuerst`]. Liefert, wie oft sich der Datenordner bis jetzt
/// von außen geändert hat: Ist das beim Senden mehr, passt das Geplante nicht
/// mehr. `None`, wo es keinen Abgleich gibt.
pub(crate) fn pruefe_auf_stand(zustand: &Zustand) -> Result<Option<u64>, Fehler> {
    let Ok(l) = lage(zustand) else {
        // Inzwischen gesperrt ist etwas anderes als „kein Abgleich möglich“.
        return if sperre(&zustand.anmeldung).is_some() { Ok(None) } else { Err(Fehler::GeraeteZuerst) };
    };
    let fremdes = {
        let g = sperre(&zustand.geraete);
        if !g.ist_frisch(Instant::now()) {
            return Err(Fehler::GeraeteZuerst);
        }
        g.fremdes
    };
    if hat_fremdes(&l)? {
        // Der Faden des Abgleichs holt das gleich.
        sperre(&zustand.geraete).letzter_ganzer = None;
        return Err(Fehler::GeraeteZuerst);
    }
    l.wache.pruefe().map_err(|_| Fehler::GeraeteZuerst)?;
    Ok(Some(fremdes))
}

/// Vor allem, was dieses Gerät den Spielern schickt: Erst bekommen die eigenen
/// Geräte, was hier noch wartet, dann die Spieler. Sonst wüsste ein anderes
/// Gerät nichts davon und schickte später wieder seinen älteren Stand. Gleicht
/// dafür selbst ab, wenn es nötig ist, und liefert dasselbe wie
/// [`pruefe_auf_stand`]. Nicht aufrufen, während eine der Sperren von
/// [`halte_alles_an`] gehalten wird.
pub(crate) fn bringe_auf_stand(zustand: &Zustand) -> Result<Option<u64>, Fehler> {
    let laeuft_wie_immer = {
        let g = sperre(&zustand.geraete);
        g.laeuft && g.problem.is_none() && g.letzter_ganzer.is_some_and(|z| z.elapsed() < FRISCH)
    };
    if laeuft_wie_immer {
        // Ein gewöhnlicher Abgleich zwischendurch: sein Ende abwarten.
        drop(sperre(&zustand.geraetesperre));
    }
    let Some(fassung) = pruefe_auf_stand(zustand)? else {
        return Ok(None);
    };
    let l = lage(zustand).map_err(|_| Fehler::GeraeteZuerst)?;
    if !l.daten.wartet_auf_geraete(&Geraeteschluessel::aus(&l.haupt), &l.wache).map_err(|_| Fehler::GeraeteZuerst)? {
        return Ok(Some(fassung));
    }
    let ergebnis = laufe_ab(zustand, &mut || {});
    let mut g = sperre(&zustand.geraete);
    // Der Faden des Abgleichs sagt es der Oberfläche.
    let neu = g.zu_melden.get_or_insert_default();
    let Ok(Some(a)) = ergebnis else {
        return Err(Fehler::GeraeteZuerst);
    };
    neu.nimm_dazu(a.angewandt);
    Ok(Some(g.fremdes))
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

/// Ein ganzer Abgleich samt Buchführung. `fortschritt` heißt: Der Stand hat
/// sich geändert. `None`, wenn es keinen gibt oder er von außen beendet wurde.
fn laufe_ab(zustand: &Zustand, fortschritt: &mut dyn FnMut()) -> Result<Option<Abgleich>, Fehler> {
    let _eins = sperre(&zustand.geraetesperre);
    // Erst jetzt: Beim Warten kann gesperrt oder der Ordner gewechselt worden sein.
    let Ok(l) = lage(zustand) else {
        return Ok(None);
    };
    {
        let mut g = sperre(&zustand.geraete);
        g.laeuft = true;
        g.geaendert_seit = None;
        (g.fertig, g.gesamt) = (0, 0);
    }
    fortschritt();
    if !sperre(&zustand.geraete).offenes_geprueft {
        // Eine frühere Version kann beim Sperren etwas offen liegen gelassen haben.
        let fertig = matches!(l.daten.verschluessle_offene(&l.wache), Ok((_, true)));
        sperre(&zustand.geraete).offenes_geprueft = fertig && l.wache.pruefe().is_ok();
    }
    let mut zuletzt: Option<Instant> = None;
    let ergebnis = gleiche_ab_mit(&l, crate::geraet::jetzt(), &mut |fertig, gesamt| {
        {
            let mut g = sperre(&zustand.geraete);
            (g.fertig, g.gesamt) = (fertig, gesamt);
        }
        if fertig == gesamt || zuletzt.is_none_or(|z| z.elapsed() > Duration::from_millis(300)) {
            zuletzt = Some(Instant::now());
            fortschritt();
        }
    });
    // Was während des Abgleichs gespeichert wurde, kommt mit dem nächsten.
    let abweichung = ergebnis.is_ok() && l.daten.geraete_abweichung(&Geraeteschluessel::aus(&l.haupt), &l.wache).unwrap_or(false);
    {
        let mut g = sperre(&zustand.geraete);
        let jetzt = Instant::now();
        g.laeuft = false;
        // Wurde er von außen beendet, sagt er nichts über den Stand jetzt.
        let gilt = l.wache.pruefe().is_ok();
        if abweichung {
            g.geaendert_seit = Some(jetzt);
        }
        if gilt {
            g.letzter_blick = Some(jetzt);
            // Was der Abgleich selbst schrieb, ist keine neue Änderung.
            g.gesehen = Some(kaiserreich_kern::ablage::aenderungen());
        }
        // Auch ein abgebrochener kann schon etwas geholt haben.
        if !matches!(&ergebnis, Ok(a) if nur_ki(&a.angewandt)) {
            g.fremdes += 1;
        }
        match &ergebnis {
            _ if !gilt => {}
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
        if !gilt {
            return Ok(None);
        }
    }
    ergebnis.map(Some)
}

/// Gleicht jetzt ab, wenn es geht, und meldet Fortschritt und Ergebnis.
fn gleiche_jetzt_ab(app: &AppHandle) -> Result<Option<Abgleich>, Fehler> {
    let zustand = app.state::<Zustand>();
    let ergebnis = laufe_ab(&zustand, &mut || melde(app, "geraete", "app", ansicht(&zustand)));
    if let Ok(Some(a)) = &ergebnis {
        nach_dem_abgleich(app, &a.angewandt);
    } else {
        melde(app, "geraete", "app", ansicht(&zustand));
    }
    ergebnis
}

/// Gehört das zu den Charakterbögen? Bis 0.6.4 sieht sie nur die Spielleitung.
fn aus_boegen(rel: &str) -> bool {
    rel.split('/').next() == Some(kaiserreich_kern::bogen::ORDNER)
}

/// Kam etwas, das die Spieler betreffen kann? Die Merklisten des
/// Spielerarchivs zählen nicht: Sie ändern sich mit jedem Senden, und zwei
/// offene Geräte schickten einander sonst ohne Ende an. Auch die Verwaltung der
/// KI sieht nie ein Spieler.
fn betrifft_spieler(x: &Angewandt) -> bool {
    x.geholt.iter().chain(&x.geloescht).any(|rel| rel.split('/').next() != Some(kaiserreich_kern::spielerpaket::ORDNER) && !ist_verwaltung(rel) && !kaiserreich_kern::regelwerk::ist_regelwerk(rel) && !aus_boegen(rel))
}

/// Kamen nur Dateien der KI? Ein Senden, das gerade läuft, ist davon nicht veraltet.
fn nur_ki(x: &Angewandt) -> bool {
    x.konflikte.is_empty() && x.ersetzt == 0 && x.geholt.iter().chain(&x.geloescht).all(|rel| ist_verwaltung(rel))
}

/// Sagt der Oberfläche, was ein Abgleich getan hat, und schickt hinaus, was
/// auf ihn gewartet hat.
fn nach_dem_abgleich(app: &AppHandle, x: &Angewandt) {
    let zustand = app.state::<Zustand>();
    let neues = !x.geholt.is_empty() || !x.geloescht.is_empty() || !x.umgezogen.is_empty();
    if neues {
        melde(app, "arbeitsbereiche", "app", ());
        crate::feedbackbefehle::melde_zahl(app, &zustand);
    }
    if x.geholt.iter().any(|rel| kaiserreich_kern::regelwerk::ist_regelwerk(rel)) {
        crate::regelbefehle::melde_neu(app);
    }
    if x.geholt.iter().chain(&x.geloescht).any(|rel| aus_boegen(rel)) {
        crate::bogenbefehle::melde_neu(app);
    }
    if !x.konflikte.is_empty() || x.ersetzt > 0 || !x.nachzuegler.is_empty() {
        melde(app, "geraetekonflikte", "app", x.clone());
    }
    melde(app, "geraete", "app", ansicht(&zustand));
    if betrifft_spieler(x) {
        // Sandte dieses Gerät gerade noch den Stand davor, berichtigt es das gleich.
        zustand.abgleich_noetig.store(true, Ordering::SeqCst);
        crate::livebefehle::vormerken(&zustand);
    }
    crate::livebefehle::nach_dem_abgleich(&zustand);
    let app = app.clone();
    std::thread::spawn(move || crate::fernbefehle::gleiche_ab_falls_noetig(&app));
}

/// Startet den Faden des Abgleichs. Läuft, bis die App endet.
/// Beim Dienst gibt es etwas Neues: gleich nachsehen statt nach drei Minuten.
pub(crate) fn sieh_nach(zustand: &Zustand) {
    sperre(&zustand.geraete).letzter_blick = None;
}

/// Das Wiki wurde geändert: Die anderen PCs sollen es gleich haben.
pub(crate) fn eile(zustand: &Zustand) {
    sperre(&zustand.geraete).eilig = true;
}

pub(crate) fn starte_wache(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(std::sync::atomic::Ordering::Relaxed) {
                return;
            }
            let Ok(l) = lage(&zustand) else {
                continue;
            };
            let zu_melden = sperre(&zustand.geraete).zu_melden.take();
            if let Some(x) = zu_melden {
                if sperre(&zustand.geraete).problem.is_some() {
                    melde(&app, "geraete", "app", ansicht(&zustand));
                } else {
                    nach_dem_abgleich(&app, &x);
                }
            }
            let jetzt = Instant::now();
            let zaehler = kaiserreich_kern::ablage::aenderungen();
            let (abgleichen, blick) = {
                let mut g = sperre(&zustand.geraete);
                if g.gesehen.is_some_and(|s| s != zaehler) {
                    g.geaendert_seit = Some(jetzt);
                }
                g.gesehen = Some(zaehler);
                let gesperrt = g.nicht_vor.is_some_and(|n| jetzt < n);
                let ruhig = g.geaendert_seit.is_some_and(|o| jetzt.duration_since(o) >= if g.eilig && zustand.wecker.ist_live() { RUHE_LIVE } else { RUHE });
                if ruhig {
                    g.eilig = false;
                }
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
            let _ = kaiserreich_kern::platte::remove_file(daten.wurzel.join(kaiserreich_kern::schutz::DATEI));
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
            let mut hier = kaiserreich_kern::ablage::lies_text(&daten.wurzel.join(daten.konfliktpfad(&k))).unwrap_or_default();
            // Gilt bis zur Wahl die engere Sichtbarkeit, zeigt die Ansicht die
            // eigene Fassung: So steht sie nach „Diese behalten“ wieder da.
            if k.verengt.as_deref() == Some(hier.as_str()) && let Some(eigene) = &k.hier {
                hier = eigene.clone();
            }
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
    let schreiben = sperre(&zustand.schreibsperre);
    let daten = zustand.datenordner()?;
    if daten.loese_geraetekonflikt(&id, text.as_deref())?.is_some() {
        drop(schreiben);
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
    let _schreiben = sperre(&zustand.schreibsperre);
    let daten = zustand.datenordner()?;
    if daten.stelle_ersetzt_wieder_her(&id)?.is_some() {
        daten.vergiss_ersetzt(&id)?;
        melde(&app, "arbeitsbereiche", "app", ());
    }
    melde(&app, "geraete", "app", ansicht(&zustand));
    Ok(())
}

/// Ordner mit Artikeln, die kein Arbeitsbereich zeigt (0.5.2).
#[tauri::command(async)]
pub(crate) fn alte_ordner(zustand: State<'_, Zustand>) -> Result<Vec<AlterOrdner>, Fehler> {
    zustand.datenordner()?.verwaiste_ordner()
}

/// Was beim Übernehmen geschähe. Ändert nichts.
#[tauri::command(async)]
pub(crate) fn alter_ordner_vorschau(zustand: State<'_, Zustand>, ordner: String, bereich: String) -> Result<Ordneruebernahme, Fehler> {
    zustand.datenordner()?.uebernimm_alten_ordner(&ordner, &bereich, None)
}

/// Übernimmt einen alten Ordner, nach einer Sicherung.
#[tauri::command(async)]
pub(crate) fn alter_ordner_uebernehmen(app: AppHandle, zustand: State<'_, Zustand>, ordner: String, bereich: String) -> Result<Ordneruebernahme, Fehler> {
    let u = {
        let _abgleich = halte_abgleich_an(&zustand);
        crate::sichere(&zustand, kaiserreich_kern::sicherung::Anlass::Vorher)?;
        let _schreiben = sperre(&zustand.schreibsperre);
        zustand.datenordner()?.uebernimm_alten_ordner(&ordner, &bereich, Some(crate::geraet::jetzt()))?
    };
    melde(&app, "arbeitsbereiche", "app", ());
    melde(&app, "geraete", "app", ansicht(&zustand));
    Ok(u)
}

#[tauri::command]
pub(crate) fn geraete_ersetzt_vergessen(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    zustand.datenordner()?.vergiss_ersetzt(&id)?;
    melde(&app, "geraete", "app", ansicht(&zustand));
    Ok(())
}

#[cfg(test)]
#[path = "geraete_tests.rs"]
pub(crate) mod tests;
