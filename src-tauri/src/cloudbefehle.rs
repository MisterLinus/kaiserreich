//! Die persönliche Cloud (Schritt 12e), auf der Seite der App.
//!
//! Was in die Cloud geht und wie zusammengeführt wird, steht im Kern
//! (`cloud.rs`), der Speicher beim Dienst (`dienst/src/cloud.rs`). Hier
//! läuft der Abgleich: etwa zehn Sekunden nach einer eigenen Änderung und
//! alle 30 Sekunden ein kurzer Blick, ob ein anderes Gerät etwas geändert hat.
//!
//! Für Spieler gehen dazu die Notizen, die sie der Spielleitung freigeben,
//! verschlossen in eine eigene Freigabe. Die App der Spielleitung holt alle
//! 30 Sekunden die Freigaben und den Feed aller Konten ab.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::cloud::{self, Cloudschluessel, Privatfach, Spielernotiz, Uebernommen, Wer};
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::einstellungen::Cloudeinstellung;
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::geraete::Wache;
use kaiserreich_kern::krypto::{Kosten, Schluessel};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State};

use crate::fernkonten::{Fern, absage};
use crate::{Zustand, melde, sperre};

/// Nach der letzten eigenen Änderung so lange warten, dann abgleichen.
const RUHE: Duration = Duration::from_secs(10);
/// So oft schaut die App nach, ob ein anderes Gerät etwas geändert hat.
const TAKT: Duration = Duration::from_secs(30);
/// Nach einem Fehler so lange warten.
const NACH_FEHLER: Duration = Duration::from_secs(120);

/// Wie es um die Cloud auf diesem Gerät steht.
#[derive(Default)]
pub(crate) struct Cloudlage {
    /// Seit wann eine eigene Änderung auf den Abgleich wartet.
    offen_seit: Option<Instant>,
    letzter_blick: Option<Instant>,
    nicht_vor: Option<Instant>,
    problem: Option<String>,
    laeuft: bool,
    /// Das Ausschalten hat den Dienst noch nicht erreicht.
    aus_offen: bool,
    /// Bei der Spielleitung: wann zuletzt Feed und Freigaben kamen.
    konten_blick: Option<Instant>,
    konten_problem: Option<String>,
}

/// Was die Oberfläche über die eigene Cloud erfährt.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Cloudansicht {
    /// Ob es für dieses Konto überhaupt eine Cloud gibt (Server und Anmeldung).
    moeglich: bool,
    spielleitung: bool,
    aus: bool,
    verschluesselt: bool,
    /// Ob sich verschlüsseln lässt (bei der Spielleitung nur mit Admin-Passwort).
    verschluesselung_moeglich: bool,
    /// Ob „Nur für mich“ mit in die Cloud geht.
    private_dabei: bool,
    zuletzt: Option<u64>,
    problem: Option<String>,
    laeuft: bool,
}

/// Der Weg zum Fach beim Dienst.
enum Weg {
    Spieler { fern: Fern, sitzung: String },
    Spielleitung { fern: Fern, zugang: Dienstzugang },
}

impl Weg {
    fn ruf(&self, methode: &str, pfad: &str, koerper: Option<Value>) -> Result<(u16, String), Fehler> {
        match self {
            Weg::Spieler { fern, sitzung } => fern.rufe_roh(methode, &format!("/spieler/cloud{pfad}"), format!("Sitzung {sitzung}"), koerper),
            Weg::Spielleitung { fern, zugang } => {
                fern.rufe_roh(methode, &format!("/admin/cloud/eigene{pfad}"), format!("Bearer {}", zugang.schluessel), koerper)
            }
        }
    }

    fn json<T: DeserializeOwned>(&self, methode: &str, pfad: &str, koerper: Option<Value>) -> Result<T, Fehler> {
        let (status, text) = self.ruf(methode, pfad, koerper)?;
        lies_antwort(status, &text)
    }
}

fn lies_antwort<T: DeserializeOwned>(status: u16, text: &str) -> Result<T, Fehler> {
    if status != 200 {
        return Err(absage(status, text));
    }
    serde_json::from_str(text).map_err(|e| Fehler::Dienst { grund: format!("Die Antwort ist unlesbar ({e}).") })
}

/// Das Fach, wie der Dienst es schickt.
#[derive(Debug, Default, Deserialize)]
struct Fach {
    #[serde(default)]
    version: u64,
    #[serde(default)]
    verschluesselt: bool,
    #[serde(default)]
    aus: bool,
    #[serde(default)]
    daten: Option<String>,
    #[serde(default)]
    stamm: Option<String>,
}

/// Wer gerade abgleicht und womit.
struct Lage {
    daten: Datenordner,
    wer: Wer,
    weg: Weg,
    bund: Cloudschluessel,
    einstellung: Cloudeinstellung,
    /// Wer inzwischen sperrt, bekommt nichts mehr in den Datenordner.
    wache: Wache,
}

fn lage(zustand: &Zustand) -> Result<Option<Lage>, Fehler> {
    let wache = crate::geraetebefehle::wache(zustand);
    let daten = zustand.datenordner()?;
    let einstellung = daten.lies_einstellungen()?.cloud;
    if let Some(a) = sperre(&zustand.spieler).clone() {
        let (Some(z), Some(sitzung)) = (daten.spielerzugang(), crate::geraet::sitzung(zustand, &daten)) else {
            return Ok(None);
        };
        let privat = daten.privatschluessel().and_then(|(p, f)| f.map(|f| (p, f)));
        let wer = Wer::Spieler(a.konto.clone());
        return Ok(Some(Lage {
            weg: Weg::Spieler { fern: Fern::neu(&z.adresse), sitzung },
            bund: Cloudschluessel { wer: wer.clone(), haupt: Some(a.schluessel.clone()), privat },
            wer,
            daten,
            einstellung,
            wache,
        }));
    }
    if sperre(&zustand.anmeldung).is_none() {
        return Ok(None);
    }
    let Some(zugang) = daten.dienstzugang()? else {
        return Ok(None);
    };
    let haupt = daten.cloudschluessel_spielleitung();
    Ok(Some(Lage {
        weg: Weg::Spielleitung { fern: Fern::neu(&zugang.adresse), zugang },
        bund: Cloudschluessel { wer: Wer::Spielleitung, haupt, privat: None },
        wer: Wer::Spielleitung,
        daten,
        einstellung,
        wache,
    }))
}

/// Was ein Abgleich getan hat.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct Abgleich {
    pub uebernommen: Uebernommen,
    pub hochgeladen: bool,
    /// Die Cloud ist für dieses Konto aus (auch, wenn ein anderes Gerät sie ausschaltete).
    pub aus: bool,
}

/// Ein Versuch. `None` heißt: Ein anderes Gerät war schneller, noch einmal.
fn versuch(l: &Lage, jetzt: u64) -> Result<Option<Abgleich>, Fehler> {
    let mut basis = l.daten.cloudbasis()?;
    let fach: Fach = l.weg.json("GET", "", None)?;
    // Kommt das Fach aus einem anderen Zurückspielen als der letzte gemeinsame
    // Stand oder steht es dahinter, wurde der Server zurückgesetzt oder neu
    // aufgesetzt. Dann hat kein anderes Gerät gelöscht, was dort fehlt.
    let ruecksprung = basis.zuletzt.is_some() && (fach.stamm != basis.stamm || fach.version < basis.version);
    let anders = ruecksprung || fach.version != basis.version;
    let mut einstellung = l.einstellung.clone();
    // Ein anderes Gerät hat die Cloud ausgeschaltet: Das gilt für das Konto.
    if fach.aus && anders && !basis.eingeschaltet {
        l.wache.unter(|| {
            let mut e = l.daten.lies_einstellungen()?;
            e.cloud.aus = true;
            l.daten.speichere_einstellungen(&e)?;
            l.daten.vergiss_cloudbasis();
            Ok::<_, Fehler>(())
        })??;
        return Ok(Some(Abgleich { aus: true, ..Abgleich::default() }));
    }
    // Hat ein anderes Gerät die Verschlüsselung umgestellt, gilt das hier auch,
    // außer jemand hat sie an diesem Gerät selbst umgestellt. Ein
    // zurückgesetzter Server schaltet sie nie aus.
    if fach.daten.is_some() && anders && (fach.verschluesselt || !ruecksprung) && einstellung.verschluesselt == basis.verschluesselt && fach.verschluesselt != basis.verschluesselt {
        einstellung.verschluesselt = fach.verschluesselt;
        l.wache.unter(|| {
            let mut e = l.daten.lies_einstellungen()?;
            e.cloud.verschluesselt = fach.verschluesselt;
            l.daten.speichere_einstellungen(&e)
        })??;
    }
    let verschluesseln = einstellung.verschluesselt && l.bund.haupt.is_some();
    let lokal = l.daten.cloudstand(&l.wer, &basis.stand)?;
    let entpackt = fach.daten.as_deref().and_then(|d| l.bund.entpacke(fach.verschluesselt, d));
    let gemischt = match &entpackt {
        Some(e) if anders => {
            let fern = l.bund.fern_stand(e, &basis.stand);
            let mut gemeinsam = if ruecksprung { cloud::noch_gemeinsam(&basis.stand, &fern) } else { basis.stand.clone() };
            // Ein Gerät, das noch nie abgeglichen hat, übernimmt die Einstellungen
            // aus der Cloud: Seine eigenen sind nur die Vorgaben.
            if basis.zuletzt.is_none() {
                gemeinsam.einstellungen = lokal.einstellungen.clone();
            }
            cloud::fuehre_zusammen(&gemeinsam, &lokal, &fern)
        }
        _ => lokal.clone(),
    };
    let uebernommen = if gemischt != lokal { l.wache.unter(|| l.daten.uebernimm_cloudstand(&l.wer, &gemischt, &lokal))?? } else { Uebernommen::default() };
    let soll = l.bund.sichtbar(&gemischt, verschluesseln);
    let gleich = entpackt.as_ref().is_some_and(|e| {
        l.bund.wie_hochgeladen(e) == soll
            && fach.verschluesselt == verschluesseln
            && (!l.bund.mit_privaten(verschluesseln) || !l.wer.ist_spieler() || e.fach.as_ref() == l.bund.privat.as_ref().map(|(_, f)| f))
    });
    let mut version = fach.version;
    if !gleich || fach.aus {
        let (v, daten) = l.bund.packe(&gemischt, verschluesseln)?;
        let (status, text) = l.weg.ruf("POST", "", Some(json!({ "basis": fach.version, "verschluesselt": v, "daten": daten })))?;
        if status == 409 {
            return Ok(None);
        }
        let w: Value = lies_antwort(status, &text)?;
        version = w["version"].as_u64().unwrap_or(fach.version + 1);
        basis.eingeschaltet = false;
    }
    if ruecksprung {
        // Auch die Freigabe dort ist vielleicht die von damals.
        basis.freigabe_gesendet = false;
    }
    basis.version = version;
    basis.stamm = fach.stamm;
    // Gemeinsam ist nur, was wirklich in der Cloud steht: „Nur für mich“, die
    // zu Hause blieben, zählen nicht, sonst gälten sie später als gelöscht.
    basis.stand = soll;
    basis.verschluesselt = verschluesseln;
    basis.zuletzt = Some(jetzt);
    if let (Wer::Spieler(konto), Some(haupt)) = (&l.wer, &l.bund.haupt) {
        let f = gemischt.freigegebene();
        if f != basis.freigabe || !basis.freigabe_gesendet {
            let neu = f.iter().filter(|n| !basis.freigabe.iter().any(|a| a.notiz.id == n.notiz.id)).count();
            let geaendert = f.iter().filter(|n| basis.freigabe.iter().any(|a| a.notiz.id == n.notiz.id && a != *n)).count();
            let daten = if f.is_empty() { String::new() } else { cloud::versiegle_freigabe(haupt, konto, &f) };
            l.weg.json::<Value>("POST", "/fuer-spielleitung", Some(json!({ "daten": daten, "anzahl": f.len(), "neu": neu, "geaendert": geaendert })))?;
            basis.freigabe = f;
            basis.freigabe_gesendet = true;
        }
    }
    l.wache.unter(|| l.daten.speichere_cloudbasis(&basis))??;
    Ok(Some(Abgleich { uebernommen, hochgeladen: !gleich || fach.aus, aus: false }))
}

/// Gleicht die eigene Cloud ab. `None`, wenn es keine gibt (kein Server,
/// nicht angemeldet) oder sie aus ist.
pub(crate) fn gleiche_ab(zustand: &Zustand, jetzt: u64) -> Result<Option<Abgleich>, Fehler> {
    let _eins = zustand.cloudsperre.lock().unwrap_or_else(|e| e.into_inner());
    let Some(l) = lage(zustand)? else {
        return Ok(None);
    };
    if l.einstellung.aus {
        if sperre(&zustand.cloud).aus_offen {
            melde_aus(&l)?;
            sperre(&zustand.cloud).aus_offen = false;
        }
        return Ok(None);
    }
    gleiche_ab_mit(&l, jetzt)
}

/// Gleicht ab; war ein anderes Gerät schneller, bis zu dreimal.
fn gleiche_ab_mit(l: &Lage, jetzt: u64) -> Result<Option<Abgleich>, Fehler> {
    if l.einstellung.aus {
        return Ok(None);
    }
    for _ in 0..3 {
        if let Some(a) = versuch(l, jetzt)? {
            return Ok(Some(a));
        }
    }
    Err(Fehler::Dienst { grund: "Ein anderes Gerät ändert gerade fortlaufend. Die App versucht es gleich noch einmal.".into() })
}

fn melde_aus(l: &Lage) -> Result<(), Fehler> {
    l.weg.json::<Value>("POST", "/aus", None)?;
    l.daten.vergiss_cloudbasis();
    Ok(())
}

/// Nur ein kurzer Blick: Hat ein anderes Gerät etwas geändert?
fn hat_fremdes(zustand: &Zustand) -> Result<bool, Fehler> {
    let Some(l) = lage(zustand)? else {
        return Ok(false);
    };
    if l.einstellung.aus {
        return Ok(sperre(&zustand.cloud).aus_offen);
    }
    let w: Value = l.weg.json("GET", "/stand", None)?;
    let basis = l.daten.cloudbasis()?;
    Ok(w["version"].as_u64().unwrap_or(0) != basis.version || w["stamm"].as_str() != basis.stamm.as_deref() || basis.zuletzt.is_none())
}

/// Sagt der Oberfläche, was sich durch die Cloud geändert hat.
fn melde_uebernommen(app: &AppHandle, zustand: &Zustand, u: &Uebernommen) {
    if u.einstellungen
        && let Ok(daten) = zustand.datenordner()
        && let Ok(e) = daten.lies_einstellungen()
    {
        melde(app, "aussehen", "cloud", crate::antwort(app, &daten, e.aussehen.clone(), None));
        melde(app, "tastenkuerzel", "cloud", e.tastenkuerzel.clone());
        melde(app, "hauptmenue", "cloud", crate::menue_antwort(app, &daten, e.hauptmenue.clone()));
        melde(app, "allgemein", "cloud", e.allgemein.clone());
    }
    if !u.ecken.is_empty() {
        melde(app, "leseecken", "cloud", u.ecken.clone());
    }
}

fn ansicht(zustand: &Zustand) -> Cloudansicht {
    let l = lage(zustand).ok().flatten();
    let c = sperre(&zustand.cloud);
    let zuletzt = l.as_ref().and_then(|l| l.daten.cloudbasis().ok()).and_then(|b| b.zuletzt);
    match l {
        Some(l) => Cloudansicht {
            moeglich: true,
            spielleitung: !l.wer.ist_spieler(),
            aus: l.einstellung.aus,
            verschluesselt: l.einstellung.verschluesselt,
            verschluesselung_moeglich: l.bund.haupt.is_some(),
            private_dabei: l.wer.ist_spieler() && l.bund.mit_privaten(l.einstellung.verschluesselt),
            zuletzt,
            problem: c.problem.clone(),
            laeuft: c.laeuft,
        },
        None => Cloudansicht {
            moeglich: false,
            spielleitung: false,
            aus: false,
            verschluesselt: false,
            verschluesselung_moeglich: false,
            private_dabei: false,
            zuletzt: None,
            problem: None,
            laeuft: false,
        },
    }
}

/// Gleicht jetzt ab und meldet das Ergebnis.
fn gleiche_jetzt_ab(app: &AppHandle) -> Result<Option<Abgleich>, Fehler> {
    let zustand = app.state::<Zustand>();
    {
        let mut c = sperre(&zustand.cloud);
        c.laeuft = true;
        c.offen_seit = None;
    }
    let ergebnis = gleiche_ab(&zustand, crate::geraet::jetzt());
    {
        let mut c = sperre(&zustand.cloud);
        c.laeuft = false;
        c.letzter_blick = Some(Instant::now());
        match &ergebnis {
            // Abgebrochen hat ihn das Sperren: kein Fehlschlag.
            Ok(_) | Err(Fehler::Abgebrochen) => {
                c.problem = None;
                c.nicht_vor = None;
            }
            Err(f) => {
                c.problem = Some(f.to_string());
                c.nicht_vor = Some(Instant::now() + NACH_FEHLER);
            }
        }
    }
    if let Ok(Some(a)) = &ergebnis {
        melde_uebernommen(app, &zustand, &a.uebernommen);
    }
    melde(app, "cloud", "app", ansicht(&zustand));
    ergebnis
}

/// Ändert dieser Befehl etwas, das in die Cloud gehört?
pub(crate) fn aendert_persoenliches(befehl: &str) -> bool {
    matches!(
        befehl,
        "lese_ecke_speichern" | "aussehen_speichern" | "tastenkuerzel_speichern" | "hauptmenue_speichern" | "startseite_setzen" | "hinweisdauer_setzen" | "statistikkacheln_setzen"
    )
}

/// Merkt einen Abgleich vor, etwa zehn Sekunden nach der letzten Änderung.
pub(crate) fn vormerken(zustand: &Zustand) {
    sperre(&zustand.cloud).offen_seit = Some(Instant::now());
}

/// Startet den Faden der Cloud. Läuft, bis die App endet.
pub(crate) fn starte_wache(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(std::sync::atomic::Ordering::Relaxed) {
                return;
            }
            let jetzt = Instant::now();
            let (eigene, blick, konten) = {
                let c = sperre(&zustand.cloud);
                let gesperrt = c.nicht_vor.is_some_and(|n| jetzt < n);
                let eigene = !gesperrt && c.offen_seit.is_some_and(|o| jetzt.duration_since(o) >= RUHE);
                let blick = !gesperrt && c.letzter_blick.is_none_or(|b| jetzt.duration_since(b) >= TAKT);
                let konten = c.konten_blick.is_none_or(|b| jetzt.duration_since(b) >= TAKT);
                (eigene, blick, konten)
            };
            if eigene || (blick && hat_fremdes(&zustand).unwrap_or(false)) {
                let _ = gleiche_jetzt_ab(&app);
            } else if blick {
                sperre(&zustand.cloud).letzter_blick = Some(jetzt);
            }
            if konten && ist_spielleitung_mit_server(&zustand) {
                sperre(&zustand.cloud).konten_blick = Some(jetzt);
                let _ = hole_spielerkonten(&app);
            }
        }
    });
}

// ---------- Beim Anmelden und bei neuem Passwort ----------

/// Nach einer Anmeldung mit Passwort: den Schlüssel für „Nur für mich“
/// bereitlegen. Auf einem neuen Gerät holt ihn die App aus der Cloud und
/// öffnet ihn mit dem Passwort; gibt es keinen, entsteht einer.
pub(crate) fn nach_anmeldung(zustand: &Zustand, passwort: &str, kosten: Kosten) {
    let Ok(Some(l)) = lage(zustand) else {
        return;
    };
    nach_anmeldung_mit(&l, passwort, kosten);
    // Die Freigabe für die Spielleitung neu senden: Nach einem Reset gibt es
    // einen neuen Kontoschlüssel, mit dem die alte nicht mehr aufgeht.
    if let Ok(mut b) = l.daten.cloudbasis() {
        b.freigabe_gesendet = false;
        let _ = l.wache.unter(|| l.daten.speichere_cloudbasis(&b));
    }
    vormerken(zustand);
}

/// Liefert wahr, wenn ein Schlüssel für „Nur für mich“ neu bereitliegt.
fn nach_anmeldung_mit(l: &Lage, passwort: &str, kosten: Kosten) -> bool {
    if !l.wer.ist_spieler() {
        return false;
    }
    if l.daten.privatschluessel().is_some_and(|(_, f)| f.is_some()) {
        return false;
    }
    let aus_cloud = l.weg.json::<Fach>("GET", "", None).ok().and_then(|fach| {
        let e = l.bund.entpacke(fach.verschluesselt, fach.daten.as_deref()?)?;
        let f = e.fach?;
        f.oeffne(passwort).map(|p| (p, f))
    });
    let (p, fach) = match aus_cloud {
        Some(x) => x,
        None => {
            let p = l.daten.privatschluessel().map(|(p, _)| p).unwrap_or_else(Schluessel::neu);
            let Ok(f) = Privatfach::neu(&p, passwort, kosten) else {
                return false;
            };
            (p, f)
        }
    };
    matches!(l.wache.unter(|| l.daten.speichere_privatschluessel(&p, Some(&fach))), Ok(Ok(())))
}

/// Nach einem neuen Passwort: Das Fach für „Nur für mich“ öffnet ab jetzt
/// das neue.
pub(crate) fn neues_passwort(zustand: &Zustand, passwort: &str, kosten: Kosten) {
    let Ok(daten) = zustand.datenordner() else {
        return;
    };
    if sperre(&zustand.spieler).is_none() {
        return;
    }
    let p = daten.privatschluessel().map(|(p, _)| p).unwrap_or_else(Schluessel::neu);
    if let Ok(f) = Privatfach::neu(&p, passwort, kosten)
        && daten.speichere_privatschluessel(&p, Some(&f)).is_ok()
    {
        vormerken(zustand);
    }
}

// ---------- Die Spielleitung sieht die Spieler ----------

fn ist_spielleitung_mit_server(zustand: &Zustand) -> bool {
    sperre(&zustand.anmeldung).is_some()
        && sperre(&zustand.spieler).is_none()
        && zustand.datenordner().ok().and_then(|d| d.dienstzugang().ok().flatten()).is_some()
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Freigabe {
    geaendert: u64,
    #[serde(default)]
    anzahl: u32,
    daten: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Kontoblick {
    #[serde(default)]
    aus: bool,
    #[serde(default)]
    verschluesselt: bool,
    #[serde(default)]
    geaendert: Option<u64>,
    #[serde(default)]
    groesse: u64,
    #[serde(default)]
    feed: Vec<Feedzeile>,
    #[serde(default)]
    freigabe: Option<Freigabe>,
}

/// Eine Zeile des Feeds, ohne Inhalt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Feedzeile {
    pub zeit: u64,
    pub art: String,
    #[serde(default)]
    pub anzahl: u32,
}

/// Was die Spielleitung über die Cloud eines Kontos weiß.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Spielercloud {
    pub aus: bool,
    pub verschluesselt: bool,
    pub geaendert: Option<u64>,
    pub groesse: u64,
    pub feed: Vec<Feedzeile>,
    /// Die freigegebenen Notizen, schon geöffnet.
    pub notizen: Vec<Spielernotiz>,
    /// Stand der Freigabe, damit nur Neues geöffnet wird.
    #[serde(default)]
    pub freigabe_von: Option<u64>,
    /// Die Freigabe ließ sich nicht öffnen.
    #[serde(default)]
    pub unlesbar: bool,
}

fn gespeicherte(daten: &Datenordner) -> BTreeMap<String, Spielercloud> {
    daten
        .spielerkonten_cloud()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(k, v)| serde_json::from_value(v).ok().map(|s| (k, s)))
        .collect()
}

/// Holt Feed und freigegebene Notizen aller Konten. Meldet, wenn sich etwas tat.
pub(crate) fn hole_spielerkonten(app: &AppHandle) -> Result<BTreeMap<String, Spielercloud>, Fehler> {
    let zustand = app.state::<Zustand>();
    let ergebnis = hole_spielerkonten_mit(&zustand);
    let mut c = sperre(&zustand.cloud);
    match &ergebnis {
        Ok((_, true)) => {
            c.konten_problem = None;
            drop(c);
            melde(app, "cloudkonten", "app", ergebnis.as_ref().map(|(k, _)| k.clone()).unwrap_or_default());
        }
        Ok(_) => c.konten_problem = None,
        Err(f) => c.konten_problem = Some(f.to_string()),
    }
    ergebnis.map(|(k, _)| k)
}

fn hole_spielerkonten_mit(zustand: &Zustand) -> Result<(BTreeMap<String, Spielercloud>, bool), Fehler> {
    if sperre(&zustand.anmeldung).is_none() || sperre(&zustand.spieler).is_some() {
        return Err(Fehler::NurSpielleitung);
    }
    let wache = crate::geraetebefehle::wache(zustand);
    let daten = zustand.datenordner()?;
    let Some(zugang) = daten.dienstzugang()? else {
        return Ok((BTreeMap::new(), false));
    };
    hole_spielerkonten_fuer(&daten, &Fern::neu(&zugang.adresse), &zugang, &wache)
}

fn hole_spielerkonten_fuer(daten: &Datenordner, fern: &Fern, zugang: &Dienstzugang, wache: &Wache) -> Result<(BTreeMap<String, Spielercloud>, bool), Fehler> {
    let (status, text) = fern.rufe_roh("GET", "/admin/cloud/uebersicht", format!("Bearer {}", zugang.schluessel), None)?;
    let w: Value = lies_antwort(status, &text)?;
    let fern: BTreeMap<String, Kontoblick> = serde_json::from_value(w["konten"].clone()).unwrap_or_default();
    let alt = gespeicherte(daten);
    let mut neu = BTreeMap::new();
    for (k, b) in fern {
        let vorher = alt.get(&k);
        let (notizen, freigabe_von, unlesbar) = match &b.freigabe {
            None => (Vec::new(), None, false),
            Some(f) if vorher.is_some_and(|v| v.freigabe_von == Some(f.geaendert) && !v.unlesbar) => {
                (vorher.map(|v| v.notizen.clone()).unwrap_or_default(), Some(f.geaendert), false)
            }
            Some(f) => match Kennung::parse(&k).map_err(|_| Fehler::KontoFehlt).and_then(|kennung| daten.oeffne_freigabe(&kennung, &f.daten)) {
                Ok(n) => (n, Some(f.geaendert), false),
                Err(_) => (vorher.map(|v| v.notizen.clone()).unwrap_or_default(), Some(f.geaendert), f.anzahl > 0),
            },
        };
        neu.insert(
            k,
            Spielercloud { aus: b.aus, verschluesselt: b.verschluesselt, geaendert: b.geaendert, groesse: b.groesse, feed: b.feed, notizen, freigabe_von, unlesbar },
        );
    }
    let geaendert = neu != alt;
    if geaendert {
        let werte = neu.iter().map(|(k, v)| (k.clone(), serde_json::to_value(v).unwrap_or(Value::Null))).collect();
        wache.unter(|| daten.speichere_spielerkonten_cloud(&werte))??;
    }
    Ok((neu, geaendert))
}

// ---------- Befehle ----------

/// Wie es um die eigene Cloud steht.
#[tauri::command]
pub(crate) fn cloud_stand(zustand: State<'_, Zustand>) -> Cloudansicht {
    ansicht(&zustand)
}

/// Schaltet die Cloud an oder aus und die Verschlüsselung um.
#[tauri::command]
pub(crate) async fn cloud_einstellen(app: AppHandle, aus: bool, verschluesselt: bool) -> Result<Cloudansicht, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let l = lage(&zustand)?.ok_or(Fehler::DienstFehlt)?;
        if verschluesselt && l.bund.haupt.is_none() {
            return Err(Fehler::Gesperrt);
        }
        let war_aus = l.einstellung.aus;
        let mut e = l.daten.lies_einstellungen()?;
        e.cloud = Cloudeinstellung { aus, verschluesselt };
        l.daten.speichere_einstellungen(&e)?;
        if aus && !war_aus {
            // Sofort beim Dienst löschen; geht das gerade nicht, später.
            if melde_aus(&l).is_err() {
                sperre(&zustand.cloud).aus_offen = true;
            }
        } else if !aus {
            if war_aus {
                let mut b = l.daten.cloudbasis()?;
                b.eingeschaltet = true;
                l.daten.speichere_cloudbasis(&b)?;
            }
            sperre(&zustand.cloud).aus_offen = false;
            let _ = gleiche_jetzt_ab(&app);
        }
        melde(&app, "cloud", "app", ansicht(&zustand));
        Ok(ansicht(&zustand))
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// „Jetzt abgleichen“.
#[tauri::command]
pub(crate) async fn cloud_abgleichen(app: AppHandle) -> Result<Cloudansicht, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        gleiche_jetzt_ab(&app)?;
        Ok(ansicht(&app.state::<Zustand>()))
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// Was die Spielleitung über die Cloud der Spieler weiß: Feed und
/// freigegebene Notizen. `holen` fragt gleich beim Dienst nach.
#[tauri::command]
pub(crate) async fn cloud_konten(app: AppHandle, holen: bool) -> Result<Cloudkonten, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let daten = zustand.datenordner()?;
        let konten = if holen { hole_spielerkonten(&app).unwrap_or_else(|_| gespeicherte(&daten)) } else { gespeicherte(&daten) };
        Ok(Cloudkonten { konten, problem: sperre(&zustand.cloud).konten_problem.clone() })
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Cloudkonten {
    konten: BTreeMap<String, Spielercloud>,
    problem: Option<String>,
}

#[cfg(test)]
#[path = "cloud_tests.rs"]
mod tests;
