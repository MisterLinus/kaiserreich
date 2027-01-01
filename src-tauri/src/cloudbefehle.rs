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
use kaiserreich_kern::fernkonto::PRUEFKOSTEN;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::einstellungen::Cloudeinstellung;
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::geraete::Wache;
use kaiserreich_kern::krypto::{Geheimtext, Kosten, Schluessel};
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
    /// Nach einer Anmeldung: Womit der Schlüssel für „Nur für mich“ in der
    /// Cloud zu öffnen ist. Bleibt hier, bis die Cloud geantwortet hat; bis
    /// dahin gleicht die App nicht ab. Nur im Speicher, nie in einer Datei.
    wartet: Option<Wartend>,
    /// Bei der Spielleitung: wann zuletzt Feed und Freigaben kamen.
    konten_blick: Option<Instant>,
    konten_problem: Option<String>,
}

#[derive(Clone)]
struct Wartend {
    konto: Kennung,
    passwort: Geheimtext,
    /// Frühere Passwörter, die noch zum Fach in der Cloud passen könnten.
    fruehere: Vec<Geheimtext>,
}

/// Was die Oberfläche über die eigene Cloud erfährt.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Cloudansicht {
    /// Ob es für dieses Konto überhaupt eine Cloud gibt (Server und Anmeldung).
    moeglich: bool,
    spielleitung: bool,
    aus: bool,
    /// Ausgeschaltet, aber der Server weiß es noch nicht.
    aus_offen: bool,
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

impl Lage {
    /// Ob dieses Konto die Cloud ausgeschaltet hat, ohne dass der Dienst es weiß.
    fn aus_offen(&self) -> bool {
        self.einstellung.aus && self.einstellung.aus_offen.as_deref() == Some(self.wer.nutzer().as_str())
    }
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

/// Ein Versuch. `None` heißt: Ein anderes Gerät oder ein Speichern hier war
/// schneller, noch einmal.
fn versuch(l: &Lage, jetzt: u64) -> Result<Option<Abgleich>, Fehler> {
    let mut basis = l.daten.cloudbasis()?;
    let fach: Fach = l.weg.json("GET", "", None)?;
    let mut einstellung = l.einstellung.clone();
    // Ein anderes Gerät hat die Cloud ausgeschaltet: Das gilt für das Konto.
    if fach.aus && fach.version != basis.version && !basis.eingeschaltet {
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
    // außer jemand hat sie an diesem Gerät selbst umgestellt.
    if fach.daten.is_some() && fach.version != basis.version && einstellung.verschluesselt == basis.verschluesselt && fach.verschluesselt != basis.verschluesselt {
        einstellung.verschluesselt = fach.verschluesselt;
        l.wache.unter(|| {
            let mut e = l.daten.lies_einstellungen()?;
            e.cloud.verschluesselt = fach.verschluesselt;
            l.daten.speichere_einstellungen(&e)
        })??;
    }
    let verschluesseln = einstellung.verschluesselt && l.bund.haupt.is_some();
    let entpackt = fach.daten.as_deref().and_then(|d| l.bund.entpacke(fach.verschluesselt, d));
    // Mit dem Kontoschlüssel von vor einem Zwangs-Reset verschlossen: erst
    // aufheben, dann mit einem alten Schlüssel versuchen.
    let mut zurueck = false;
    if entpackt.is_none()
        && let (Wer::Spieler(konto), Some(d)) = (&l.wer, &fach.daten)
    {
        zurueck = l.wache.unter(|| {
            l.daten.hebe_cloudfach_auf(konto, fach.version, d)?;
            l.daten.gleiche_schluessel_an(None, &[])
        })??.zurueck > 0;
    }
    // Das Fach in der Cloud gilt für alle Geräte, außer es ist überholt:
    // Dann ersetzt dieses Gerät es, und zwar einmal.
    let mut bund = l.bund.clone();
    let mut private_warten = false;
    let mut ueberholt = l.daten.ueberholte_faecher();
    if let (Some(e), Some((p, eigenes))) = (&entpackt, &l.bund.privat)
        && let Some(dort) = e.fach.as_ref().filter(|f| *f != eigenes && !ueberholt.contains(&f.siegel))
    {
        if e.private.is_some() {
            // Derselbe Schlüssel in einem anderen Fach.
            l.wache.unter(|| l.daten.speichere_privatschluessel(p, Some(dort), &ueberholt))??;
            bund.privat = Some((p.clone(), dort.clone()));
        } else {
            bund.privat = None;
            private_warten = verschluesseln;
        }
    }
    let ist_spieler = l.wer.ist_spieler();
    let mit_privaten = ist_spieler && bund.mit_privaten(verschluesseln);
    let lokal = l.daten.cloudstand(&l.wer, &basis.stand)?;
    // Auch ohne neue Fassung: Ein Gerät, das „Nur für mich“ erst jetzt öffnen
    // kann, kennt sie noch nicht.
    let ungesehen = entpackt.as_ref().and_then(|e| e.private.as_ref()).is_some_and(|p| *p != basis.stand.private());
    let gemischt = match &entpackt {
        Some(e) if fach.version != basis.version || ungesehen => {
            let mut gemeinsam = basis.stand.clone();
            // Ist nicht sicher, dass die Cloud den Stand von hier kannte, gilt
            // dort nichts als gelöscht: Dann wird nur vereint.
            if ist_spieler && !basis.ist_vorgaenger_von(e, fach.version) {
                gemeinsam = gemeinsam.ohne_private();
            }
            let fern = bund.fern_stand(e, &gemeinsam);
            // Ein Gerät, das noch nie abgeglichen hat, übernimmt die Einstellungen
            // aus der Cloud: Seine eigenen sind nur die Vorgaben.
            if basis.zuletzt.is_none() {
                gemeinsam.einstellungen = lokal.einstellungen.clone();
            }
            cloud::fuehre_zusammen(&gemeinsam, &lokal, &fern)
        }
        _ => lokal.clone(),
    };
    let mut uebernommen = Uebernommen::default();
    if gemischt != lokal {
        // Hat jemand gerade gespeichert, beginnt der Versuch neu.
        match l.wache.unter(|| l.daten.uebernimm_cloudstand(&l.wer, &gemischt, &lokal))?? {
            Some(u) => uebernommen = u,
            None => return Ok(None),
        }
    }
    if zurueck {
        uebernommen.ecken = gemischt.ecken.keys().cloned().collect();
    }
    let soll = bund.sichtbar(&gemischt, verschluesseln);
    let gleich = entpackt.as_ref().is_some_and(|e| {
        bund.wie_hochgeladen(e) == soll
            && fach.verschluesselt == verschluesseln
            && (!mit_privaten || (e.fach.as_ref() == bund.privat.as_ref().map(|(_, f)| f) && e.privatteil.as_ref().is_some_and(|t| !t.folge.is_empty())))
    });
    let teil = entpackt.as_ref().and_then(|e| e.privatteil.as_ref());
    let mut folge = teil.map(|t| t.folge.clone()).unwrap_or_default();
    let mut version = fach.version;
    if !gleich || fach.aus {
        // „Nur für mich“ aus der Cloud, die hier niemand öffnen kann: Sie
        // gehen ungeöffnet wieder mit, oder ihre Kopie bleibt auf dem PC.
        let gelesen = entpackt.as_ref().is_some_and(|e| e.private.is_some());
        if let (Some(t), false, false, Wer::Spieler(konto), Some(d)) = (teil, gelesen, bund.reicht_weiter(verschluesseln), &l.wer, &fach.daten)
            && !l.daten.hat_kopie_von(&bund, konto, t)
        {
            l.wache.unter(|| l.daten.hebe_cloudfach_auf(konto, fach.version, d))??;
        }
        let neue = cloud::neue_folge(&basis.folge, if gelesen { &folge } else { &[] });
        let (v, daten, f) = bund.packe_mit(&gemischt, verschluesseln, teil, neue)?;
        folge = f;
        let (status, text) = l.weg.ruf("POST", "", Some(json!({ "basis": fach.version, "verschluesselt": v, "daten": daten })))?;
        if status == 409 {
            return Ok(None);
        }
        let w: Value = lies_antwort(status, &text)?;
        version = w["version"].as_u64().unwrap_or(fach.version + 1);
        basis.eingeschaltet = false;
        if mit_privaten
            && let (Some((p, eigenes)), Some(t)) = (&bund.privat, teil)
            && t.fach != *eigenes
        {
            ueberholt.retain(|s| *s != t.fach.siegel);
            l.wache.unter(|| l.daten.speichere_privatschluessel(p, Some(eigenes), &ueberholt))??;
        }
    }
    basis.version = version;
    // Gemeinsam ist nur, was wirklich in der Cloud steht. Gingen „Nur für
    // mich“ nicht mit, gilt für sie weiter der Stand, zu dem die Folge gehört.
    if mit_privaten {
        basis.stand = soll;
        basis.folge = folge;
        basis.fach = bund.privat.as_ref().map(|(_, f)| f.siegel.clone());
    } else {
        basis.stand = if ist_spieler { soll.mit_privaten(&basis.stand.private()) } else { soll };
        basis.fach = None;
    }
    basis.private_warten = private_warten;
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
    let Some(mut l) = lage(zustand)? else {
        return Ok(None);
    };
    if l.einstellung.aus {
        if l.aus_offen() {
            melde_aus(&l)?;
        }
        return Ok(None);
    }
    if loese_wartendes(zustand, &l, PRUEFKOSTEN)? {
        l = match lage(zustand)? {
            Some(l) => l,
            None => return Ok(None),
        };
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

/// Lässt den Dienst das Fach löschen. Erst danach gilt der Wunsch als erfüllt.
fn melde_aus(l: &Lage) -> Result<(), Fehler> {
    l.weg.json::<Value>("POST", "/aus", None)?;
    l.wache.unter(|| {
        l.daten.vergiss_cloudbasis();
        let mut e = l.daten.lies_einstellungen()?;
        e.cloud.aus_offen = None;
        l.daten.speichere_einstellungen(&e)
    })?
}

/// Nur ein kurzer Blick: Hat ein anderes Gerät etwas geändert?
fn hat_fremdes(zustand: &Zustand) -> Result<bool, Fehler> {
    let Some(l) = lage(zustand)? else {
        return Ok(false);
    };
    if l.einstellung.aus {
        return Ok(l.aus_offen());
    }
    if sperre(&zustand.cloud).wartet.is_some() {
        return Ok(true);
    }
    let w: Value = l.weg.json("GET", "/stand", None)?;
    let basis = l.daten.cloudbasis()?;
    Ok(w["version"].as_u64().unwrap_or(0) != basis.version || basis.zuletzt.is_none())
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
    let basis = l.as_ref().and_then(|l| l.daten.cloudbasis().ok()).unwrap_or_default();
    match l {
        Some(l) => Cloudansicht {
            moeglich: true,
            spielleitung: !l.wer.ist_spieler(),
            aus: l.einstellung.aus,
            aus_offen: l.aus_offen(),
            verschluesselt: l.einstellung.verschluesselt,
            verschluesselung_moeglich: l.bund.haupt.is_some(),
            private_dabei: l.wer.ist_spieler() && l.bund.mit_privaten(l.einstellung.verschluesselt) && !basis.private_warten,
            zuletzt: basis.zuletzt,
            problem: c.problem.clone(),
            laeuft: c.laeuft,
        },
        None => Cloudansicht {
            moeglich: false,
            spielleitung: false,
            aus: false,
            aus_offen: false,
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
        "lese_ecke_speichern" | "kommentar_schreiben" | "kommentar_loeschen" | "aussehen_speichern" | "tastenkuerzel_speichern" | "hauptmenue_speichern" | "startseite_setzen" | "hinweisdauer_setzen" | "statistikkacheln_setzen" | "bogenplaetze_setzen" | "bogenstern_setzen"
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

/// Merkt sich nach einer Anmeldung das Passwort, bis die Cloud geantwortet
/// hat. `altes` ist das Passwort von vor einem Zwangs-Reset.
pub(crate) fn merke_passwort(zustand: &Zustand, konto: &Kennung, passwort: &str, altes: Option<&str>) {
    sperre(&zustand.cloud).wartet = Some(Wartend {
        konto: konto.clone(),
        passwort: Geheimtext::neu(passwort),
        fruehere: altes.filter(|a| !a.trim().is_empty()).map(Geheimtext::neu).into_iter().collect(),
    });
}

pub(crate) fn vergiss_passwort(zustand: &Zustand) {
    sperre(&zustand.cloud).wartet = None;
}

/// Legt mit dem wartenden Passwort den Schlüssel für „Nur für mich“ bereit.
/// Antwortet die Cloud nicht, wartet es weiter. Wahr, wenn etwas geschah.
fn loese_wartendes(zustand: &Zustand, l: &Lage, kosten: Kosten) -> Result<bool, Fehler> {
    let Some(w) = sperre(&zustand.cloud).wartet.clone() else {
        return Ok(false);
    };
    if l.wer == Wer::Spieler(w.konto) {
        nach_anmeldung_mit(l, w.passwort.als_str(), &w.fruehere, kosten)?;
        // Die Freigabe für die Spielleitung neu senden: Nach einem Reset gibt es
        // einen neuen Kontoschlüssel, mit dem die alte nicht mehr aufgeht.
        let mut b = l.daten.cloudbasis()?;
        b.freigabe_gesendet = false;
        l.wache.unter(|| l.daten.speichere_cloudbasis(&b))??;
    }
    vergiss_passwort(zustand);
    Ok(true)
}

/// Legt den Schlüssel für „Nur für mich“ bereit. Öffnet das Passwort das Fach
/// in der Cloud, gilt es auch hier, selbst wenn dieses Gerät schon ein
/// passendes hat: So einigen sich alle auf eines. Öffnet es das nicht, ist es
/// überholt, und das von hier tritt an seine Stelle; fehlt eines, entsteht es.
/// Antwortet die Cloud nicht, ist das ein Fehler und
/// kein „es gibt keinen“: Dann ändert sich nichts. Liefert wahr, wenn ein
/// Schlüssel oder sein Fach neu bereitliegt.
fn nach_anmeldung_mit(l: &Lage, passwort: &str, fruehere: &[Geheimtext], kosten: Kosten) -> Result<bool, Fehler> {
    if !l.wer.ist_spieler() {
        return Ok(false);
    }
    let hier = l.daten.privatschluessel();
    let antwort: Fach = l.weg.json("GET", "", None)?;
    let dort: Option<Privatfach> = antwort.daten.as_deref().and_then(|d| l.bund.entpacke(antwort.verschluesselt, d)).and_then(|e| e.fach);
    if let Some(f) = &dort
        && let Some(p) = f.oeffne(passwort)
    {
        if hier.is_some_and(|(q, g)| q.ist_gleich(&p) && g.as_ref() == Some(f)) {
            return Ok(false);
        }
        l.wache.unter(|| l.daten.speichere_privatschluessel(&p, Some(f), &[]))??;
        return Ok(true);
    }
    // Das Fach in der Cloud passt nicht zum Passwort. Den Schlüssel darin
    // behalten, wenn ein früheres Passwort es öffnet.
    let (hier, eigenes) = hier.map_or((None, None), |(p, f)| (Some(p), f));
    let passt = eigenes.as_ref().is_some_and(|f| f.oeffne(passwort).is_some_and(|x| hier.as_ref().is_some_and(|p| p.ist_gleich(&x))));
    if passt && dort.is_none() {
        return Ok(false);
    }
    let aus_cloud = dort.as_ref().and_then(|f| fruehere.iter().find_map(|a| f.oeffne(a.als_str())));
    let behalten = passt && aus_cloud.as_ref().is_none_or(|p| hier.as_ref().is_some_and(|h| h.ist_gleich(p)));
    let p = aus_cloud.or(hier).unwrap_or_else(Schluessel::neu);
    let mut ueberholt = l.daten.ueberholte_faecher();
    ueberholt.extend(dort.map(|f| f.siegel));
    let fach = match eigenes {
        Some(f) if behalten => f,
        altes => {
            ueberholt.extend(altes.filter(|_| !passt).map(|f| f.siegel));
            Privatfach::neu(&p, passwort, kosten)?
        }
    };
    ueberholt.sort();
    ueberholt.dedup();
    l.wache.unter(|| l.daten.speichere_privatschluessel(&p, Some(&fach), &ueberholt))??;
    Ok(!behalten)
}

/// Nach einem neuen Passwort: Das Fach für „Nur für mich“ öffnet ab jetzt
/// das neue. Der nächste Abgleich fragt damit die Cloud; fehlt der Schlüssel
/// hier noch, holt er ihn dort.
pub(crate) fn neues_passwort(zustand: &Zustand, altes: &str, neues: &str, kosten: Kosten) {
    let Ok(daten) = zustand.datenordner() else {
        return;
    };
    let Some(konto) = sperre(&zustand.spieler).as_ref().map(|a| a.konto.clone()) else {
        return;
    };
    let wartet = sperre(&zustand.cloud).wartet.take();
    // Gleich hier ablegen, falls die App vor dem nächsten Abgleich endet.
    if wartet.is_none()
        && let Some((p, f)) = daten.privatschluessel()
        && let Ok(neu) = Privatfach::neu(&p, neues, kosten)
    {
        let mut ueberholt = daten.ueberholte_faecher();
        ueberholt.extend(f.map(|f| f.siegel));
        let _ = daten.speichere_privatschluessel(&p, Some(&neu), &ueberholt);
    }
    let mut fruehere = wartet.map(|w| w.fruehere).unwrap_or_default();
    fruehere.insert(0, Geheimtext::neu(altes));
    sperre(&zustand.cloud).wartet = Some(Wartend { konto, passwort: Geheimtext::neu(neues), fruehere });
    vormerken(zustand);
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
            crate::feedbackbefehle::melde_zahl(app, &zustand);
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

/// Merkt sich die Einstellung. Der Wunsch „aus“ steht in der Datei, bevor
/// der Dienst davon erfährt: So holt die App ihn auch nach einem Neustart nach.
fn stelle_ein(l: &Lage, aus: bool, verschluesselt: bool) -> Result<(), Fehler> {
    // Unter der Schreibsperre: Speichert gleichzeitig ein anderes Fenster seine
    // Einstellungen, geht sonst eines von beiden verloren.
    let neu_aus = l.wache.unter(|| {
        let mut e = l.daten.lies_einstellungen()?;
        let neu_aus = aus && !e.cloud.aus;
        let aus_offen = if neu_aus { Some(l.wer.nutzer()) } else { e.cloud.aus_offen.take().filter(|_| aus) };
        e.cloud = Cloudeinstellung { aus, verschluesselt, aus_offen };
        l.daten.speichere_einstellungen(&e)?;
        Ok::<_, Fehler>(neu_aus)
    })??;
    if neu_aus {
        // Sofort beim Dienst löschen; geht das gerade nicht, später.
        let _ = melde_aus(l);
    }
    Ok(())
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
        stelle_ein(&l, aus, verschluesselt)?;
        if !aus {
            if war_aus {
                l.wache.unter(|| {
                    let mut b = l.daten.cloudbasis()?;
                    b.eingeschaltet = true;
                    l.daten.speichere_cloudbasis(&b)
                })??;
            }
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
pub(crate) mod tests;
