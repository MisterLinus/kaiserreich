//! Charakterbögen zwischen Spielern und Spielleitung (0.6.4), die Seite der
//! App. Was vereint wird und was herausfällt, steht im Kern
//! (`kern/src/bogenreise.rs`), der Speicher beim Dienst
//! (`dienst/src/boegen.rs`).
//!
//! Abgeglichen wird wenige Sekunden nach einer eigenen Änderung und sonst
//! alle 30 Sekunden. Ohne Netz geht alles hier weiter und kommt später nach.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::bogenreise::{Ergebnisse, Fach, Reise, Stand, Zeile};
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::feedback::Status;
use kaiserreich_kern::geraete::Wache;
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::krypto::Schluessel;
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::wiki::Verzeichnis;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::fernkonten::{Fern, absage};
use crate::{Zustand, melde, sperre};

const RUHE: Duration = Duration::from_secs(5);
const TAKT: Duration = Duration::from_secs(30);
const NACH_FEHLER: Duration = Duration::from_secs(60);
/// Der Server kennt die Bögen noch nicht. Dann reicht ein seltener Blick.
const OHNE_BOEGEN: Duration = Duration::from_secs(600);

#[derive(Default)]
pub(crate) struct Reiselage {
    offen_seit: Option<Instant>,
    letzter_blick: Option<Instant>,
    nicht_vor: Option<Instant>,
    ansicht: Reiseansicht,
    /// Zu diesen Bögen steht schon eine Meldung über einen neuen Hinweis.
    gemeldet: BTreeSet<String>,
}

/// Was die Oberfläche über den Abgleich der Bögen erfährt.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct Reiseansicht {
    /// Ob es überhaupt einen Server dafür gibt.
    moeglich: bool,
    /// Sekunden seit 1970.
    zuletzt: Option<u64>,
    problem: Option<String>,
    /// Je Bogen, was gerade nicht geht.
    probleme: BTreeMap<String, String>,
}

/// Wer gerade abgleicht.
enum Weg {
    Spieler { sitzung: String, konto: Kennung, schluessel: Schluessel },
    Spielleitung { zugang: Dienstzugang },
}

struct Lage<'a> {
    daten: Datenordner,
    fern: Fern,
    weg: Weg,
    geraet: String,
    wache: Wache,
    /// Ob ein Konto einen Wikiartikel sieht, als `Arbeitsbereich/Kennung`.
    sieht: Box<dyn Fn(&Betrachter, &str) -> bool + 'a>,
}

/// Fragt dieselbe Sicht, die auch die Seiten zeigen. Im Zweifel: nein.
pub(crate) fn sieht(zustand: &Zustand, wer: &Betrachter, artikel: &str) -> bool {
    let Some((bereich, kennung)) = artikel.split_once('/') else { return false };
    let Ok(bereich) = zustand.datenordner().and_then(|d| d.arbeitsbereich(bereich)) else { return false };
    let ordner = bereich.artikel_ordner();
    let eintrag = sperre(&zustand.wiki.0).entry(ordner.clone()).or_insert_with(|| Arc::new(Mutex::new(Verzeichnis::neu(&ordner)))).clone();
    let mut v = sperre(&eintrag);
    v.aktualisiere_falls_noetig().is_ok() && zustand.wiki.sicht(&ordner, wer, &v).finde_str(kennung).is_some()
}

fn lage(zustand: &Zustand) -> Result<Option<Lage<'_>>, Fehler> {
    let sieht = Box::new(|wer: &Betrachter, artikel: &str| sieht(zustand, wer, artikel));
    let wache = crate::geraetebefehle::wache(zustand);
    let daten = zustand.datenordner()?;
    let geraet = crate::regelbefehle::geraetekennung(zustand)?;
    if let Some(a) = sperre(&zustand.spieler).clone() {
        let (Some(z), Some(sitzung)) = (daten.spielerzugang(), crate::geraet::sitzung(zustand, &daten)) else { return Ok(None) };
        return Ok(Some(Lage { fern: Fern::neu(&z.adresse), weg: Weg::Spieler { sitzung, konto: a.konto, schluessel: a.schluessel }, daten, geraet, wache, sieht }));
    }
    if sperre(&zustand.anmeldung).is_none() {
        return Ok(None);
    }
    let Some(zugang) = daten.dienstzugang()? else { return Ok(None) };
    Ok(Some(Lage { fern: Fern::neu(&zugang.adresse), weg: Weg::Spielleitung { zugang }, daten, geraet, wache, sieht }))
}

fn lies<T: DeserializeOwned>(status: u16, text: &str) -> Result<T, Fehler> {
    if status != 200 {
        return Err(absage(status, text));
    }
    serde_json::from_str(text).map_err(|e| Fehler::Dienst { grund: format!("Die Antwort ist unlesbar ({e}).") })
}

/// Das Fach eines Kontos beim Dienst.
struct Fern1<'a> {
    fern: &'a Fern,
    vor: String,
    anmeldung: String,
}

impl Fern1<'_> {
    fn ruf(&self, methode: &str, pfad: &str, koerper: Option<Value>) -> Result<(u16, String), Fehler> {
        self.fern.rufe_roh(methode, &format!("{}{pfad}", self.vor), self.anmeldung.clone(), koerper)
    }
}

impl Fach for Fern1<'_> {
    fn hole(&self, name: &str) -> Result<Option<Stand>, Fehler> {
        match self.ruf("GET", &format!("/{name}"), None)? {
            (404, _) => Ok(None),
            (status, text) => lies(status, &text).map(Some),
        }
    }
    fn schreibe(&self, name: &str, basis: u64, daten: Option<&str>) -> Result<Option<u64>, Fehler> {
        let koerper = match daten {
            Some(d) => json!({ "basis": basis, "daten": d }),
            None => json!({ "basis": basis, "weg": true }),
        };
        match self.ruf("POST", &format!("/{name}"), Some(koerper))? {
            (409, _) => Ok(None),
            (status, text) => {
                let w: Value = lies(status, &text)?;
                w["fassung"].as_u64().map(Some).ok_or_else(|| Fehler::Dienst { grund: "Die Antwort ist unlesbar.".into() })
            }
        }
    }
    fn hole_bild(&self, name: &str, bild: &str) -> Result<Option<String>, Fehler> {
        match self.ruf("GET", &format!("/{name}/{bild}"), None)? {
            (404, _) => Ok(None),
            (status, text) => Ok(lies::<Value>(status, &text)?["daten"].as_str().map(String::from)),
        }
    }
    fn schreibe_bild(&self, name: &str, bild: &str, daten: &str) -> Result<(), Fehler> {
        let (status, text) = self.ruf("POST", &format!("/{name}/{bild}"), Some(json!({ "daten": daten })))?;
        lies::<Value>(status, &text).map(|_| ())
    }
}

type Liste = BTreeMap<String, Zeile>;

#[derive(Deserialize)]
struct Eigene {
    boegen: Liste,
}

#[derive(Deserialize)]
struct Alle {
    konten: BTreeMap<String, Liste>,
}

/// Holt eine Liste. `None`, wenn der Server die Bögen noch nicht kennt.
fn hole_liste<T: DeserializeOwned>(fern: &Fern, pfad: &str, anmeldung: &str) -> Result<Option<T>, Fehler> {
    match fern.rufe_roh("GET", pfad, anmeldung.into(), None)? {
        (404 | 405, _) => Ok(None),
        (status, text) => lies(status, &text).map(Some),
    }
}

/// Ein Abgleich. `None`, wenn es keinen Server dafür gibt.
fn gleiche_ab_mit(l: &Lage) -> Result<Option<Ergebnisse>, Fehler> {
    match &l.weg {
        Weg::Spieler { sitzung, konto, schluessel } => {
            let anmeldung = format!("Sitzung {sitzung}");
            let Some(liste) = hole_liste::<Eigene>(&l.fern, "/spieler/boegen", &anmeldung)? else { return Ok(None) };
            let fach = Fern1 { fern: &l.fern, vor: "/spieler/boegen".into(), anmeldung };
            Reise { daten: &l.daten, konto, schluessel, spielleitung: false, geraet: &l.geraet, wache: &l.wache, fach: &fach, sieht: &|_| true }.gleiche_ab(&liste.boegen).map(Some)
        }
        Weg::Spielleitung { zugang } => {
            let anmeldung = format!("Bearer {}", zugang.schluessel);
            let Some(mut alle) = hole_liste::<Alle>(&l.fern, "/admin/boegen", &anmeldung)? else { return Ok(None) };
            let mut aus = Ergebnisse::default();
            for k in l.daten.kontenstand(crate::geraet::jetzt())?.konten.into_iter().filter(|k| k.geloescht.is_none()) {
                let liste = alle.konten.remove(k.kennung.als_str()).unwrap_or_default();
                let schluessel = match l.daten.bogenschluessel(&k.kennung) {
                    Ok(s) => s,
                    Err(Fehler::Gesperrt) => return Err(Fehler::Gesperrt),
                    // Dieses Konto hat noch keinen Schlüssel. Die anderen gehen weiter.
                    Err(_) => continue,
                };
                let fach = Fern1 { fern: &l.fern, vor: format!("/admin/boegen/{}", k.kennung), anmeldung: anmeldung.clone() };
                let wer = Betrachter::Spieler { konto: k.kennung.clone(), gruppen: k.gruppen.clone() };
                let e = Reise { daten: &l.daten, konto: &k.kennung, schluessel: &schluessel, spielleitung: true, geraet: &l.geraet, wache: &l.wache, fach: &fach, sieht: &|a| (l.sieht)(&wer, a) }.gleiche_ab(&liste)?;
                aus.hier.extend(e.hier);
                aus.hochgeladen += e.hochgeladen;
                aus.regeln |= e.regeln;
                aus.probleme.extend(e.probleme);
            }
            Ok(Some(aus))
        }
    }
}

fn gleiche_ab(zustand: &Zustand) -> Result<Option<Ergebnisse>, Fehler> {
    let _eins = sperre(&zustand.reisesperre);
    lage(zustand)?.map_or(Ok(None), |l| gleiche_ab_mit(&l))
}

fn jetzt_abgleichen(app: &AppHandle) {
    let zustand = app.state::<Zustand>();
    sperre(&zustand.bogenreise).offen_seit = None;
    let ergebnis = gleiche_ab(&zustand);
    let (vorher, nachher) = {
        let mut r = sperre(&zustand.bogenreise);
        let vorher = r.ansicht.clone();
        r.letzter_blick = Some(Instant::now());
        r.nicht_vor = None;
        match &ergebnis {
            Ok(Some(e)) => r.ansicht = Reiseansicht { moeglich: true, zuletzt: Some(crate::geraet::jetzt()), problem: None, probleme: e.probleme.clone() },
            Ok(None) => {
                r.ansicht = Reiseansicht::default();
                r.nicht_vor = Some(Instant::now() + OHNE_BOEGEN);
            }
            // Gesperrt oder abgemeldet: kein Fehlschlag.
            Err(Fehler::Abgebrochen | Fehler::Gesperrt) => {}
            Err(f) => {
                r.ansicht.moeglich = true;
                r.ansicht.problem = Some(f.to_string());
                r.nicht_vor = Some(Instant::now() + NACH_FEHLER);
            }
        }
        (vorher, r.ansicht.clone())
    };
    if let Ok(Some(e)) = &ergebnis {
        if !e.hier.is_empty() {
            crate::bogenbefehle::melde_neu(app);
        }
        if e.etwas() {
            melde_hinweise(app, &zustand);
        }
        if e.regeln && sperre(&zustand.spieler).is_some() {
            crate::regelbefehle::melde_neu(app);
        }
    }
    if vorher != nachher {
        melde(app, "bogenreise", "app", nachher);
    }
}

/// Sagt der Spielleitung einmal, dass an einem Bogen etwas nicht passt, und
/// dann erst wieder, wenn sie den Hinweis gelesen hat und ein neuer dazukam.
fn melde_hinweise(app: &AppHandle, zustand: &Zustand) {
    if sperre(&zustand.spieler).is_some() {
        return;
    }
    let Ok(daten) = zustand.datenordner() else { return };
    let neu: BTreeMap<String, String> = daten.bogenhinweise().into_iter().filter(|h| h.status == Status::Neu).map(|h| (h.id, h.charakter)).collect();
    let bisher = std::mem::replace(&mut sperre(&zustand.bogenreise).gemeldet, neu.keys().cloned().collect());
    let namen: Vec<&String> = neu.iter().filter(|(id, _)| !bisher.contains(*id)).map(|(_, n)| n).collect();
    melde(app, "feedback", "app", json!({ "namen": [], "kommentare": [], "boegen": namen, "neu": daten.post_neu() }));
}

/// Merkt einen Abgleich vor, wenige Sekunden nach der letzten Änderung.
pub(crate) fn vormerken(zustand: &Zustand) {
    let mut r = sperre(&zustand.bogenreise);
    r.offen_seit = Some(Instant::now());
}

/// Nach An- oder Abmelden beginnt die Lage neu.
pub(crate) fn beginne_neu(zustand: &Zustand) {
    *sperre(&zustand.bogenreise) = Reiselage::default();
}

pub(crate) fn starte_wache(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(std::sync::atomic::Ordering::Relaxed) {
                return;
            }
            let faellig = {
                let (r, jetzt) = (sperre(&zustand.bogenreise), Instant::now());
                r.nicht_vor.is_none_or(|n| jetzt >= n) && (r.offen_seit.is_some_and(|o| jetzt.duration_since(o) >= RUHE) || r.letzter_blick.is_none_or(|b| jetzt.duration_since(b) >= TAKT))
            };
            if faellig {
                let angemeldet = sperre(&zustand.spieler).is_some() || sperre(&zustand.anmeldung).is_some();
                if angemeldet {
                    jetzt_abgleichen(&app);
                }
            }
        }
    });
}

#[tauri::command]
pub(crate) fn bogenreise_stand(zustand: tauri::State<'_, Zustand>) -> Reiseansicht {
    sperre(&zustand.bogenreise).ansicht.clone()
}

/// „Jetzt abgleichen“.
#[tauri::command]
pub(crate) async fn bogenreise_jetzt(app: AppHandle) -> Result<Reiseansicht, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        jetzt_abgleichen(&app);
        sperre(&app.state::<Zustand>().bogenreise).ansicht.clone()
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })
}

#[cfg(test)]
#[path = "bogenreisen_tests.rs"]
mod tests;
