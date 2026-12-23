//! Wo Schlüssel und Kostenbuch der KI liegen und ob es die KI hier gibt
//! (0.5.0, Schritt 8).
//!
//! In der Testversion liegt beides neben der Testwelt. In der gewöhnlichen App
//! liegt es beim Windows-Konto in `%APPDATA%\Kaiserreich\ki`, dazu der Schalter
//! dieses Geräts. Nichts davon liegt je im Datenordner: Den lesen Sicherung,
//! Export, Abgleich, Pakete und Fehlerbericht.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use kaiserreich_kern::datenordner::{Datenordner, Umgebung};
use kaiserreich_kern::ki::Kifehler;
use kaiserreich_kern::ki::kosten::Kostenbuch;
use kaiserreich_kern::ki::zaehler::Zaehler;
use kaiserreich_kern::testwelt::Testordner;
use kaiserreich_kern::{Fehler, platte};
use serde::{Deserialize, Serialize};

use crate::dienstbefehle::als_spielleitung;
use crate::kizaehler::Dienstzaehler;
use crate::testversion::{self, nur_hier};
use crate::{Zustand, sperre};

/// Der Ordner beim Windows-Konto, neben der Merkdatei der App.
const ORDNER: &str = "ki";
const SCHALTER: &str = "schalter.json";
const FORMAT: u32 = 1;

const NICHT_HIER: &str = "Die KI gibt es nur für die angemeldete Spielleitung einer geschützten Welt mit eingerichtetem Server.";
const AUS: &str = "Die KI ist auf diesem Gerät ausgeschaltet. Du schaltest sie in den Einstellungen unter „KI: Zugang und Kosten“ ein.";
const KEIN_ORT: &str = "Windows nennt keinen Ordner für die Angaben dieser App. Ohne ihn lassen sich Schlüssel und Kosten hier nicht aufbewahren.";
const IM_DATENORDNER: &str = "Dein Datenordner enthält den Ordner, in dem die App Schlüssel und Kosten der KI aufbewahrt. So kämen sie in Sicherungen und in den Abgleich. Wähle einen anderen Datenordner, dann lässt sich die KI hier einschalten.";

pub(crate) fn abgewiesen(grund: impl Into<String>) -> Fehler {
    Kifehler::Abgewiesen(grund.into()).into()
}

/// Welche App das ist. Steht seit dem Bauen fest, nur Tests wählen selbst.
#[derive(Debug, Clone)]
pub(crate) enum Fassung {
    Test(Testordner),
    App,
}

impl Fassung {
    pub(crate) fn hier() -> Result<Self, Fehler> {
        if testversion::AN { nur_hier().map(Self::Test) } else { Ok(Self::App) }
    }
}

/// Der Ablageort. Es gibt ihn nur dort, wo er liegen darf.
#[derive(Debug, Clone)]
pub(crate) struct Kiplatz {
    pub(crate) wurzel: PathBuf,
    test: Option<Testordner>,
    /// Der gemeinsame Zähler. In der gewöhnlichen App wird ohne ihn nichts gesendet.
    zaehler: Option<Arc<dyn Zaehler>>,
}

#[derive(Serialize, Deserialize)]
struct Schalter {
    format: u32,
    an: bool,
}

impl Kiplatz {
    pub(crate) fn der_testversion(t: Testordner) -> Self {
        Self { wurzel: t.wurzel.clone(), test: Some(t), zaehler: None }
    }

    /// Lehnt ab, wenn es den Ort nicht gibt oder er im Datenordner läge, auch
    /// über eine Verknüpfung. Lässt sich das nicht klären, gilt dasselbe.
    pub(crate) fn der_app(umgebung: &Umgebung, datenordner: &Path) -> Result<Self, Fehler> {
        let platz = Self::ungeprueft(umgebung)?;
        // Auch ein einzelner Teil könnte woandershin verknüpft sein.
        for ort in [platz.wurzel.clone(), platz.schluesseldatei(), platz.kostenordner(), platz.schalterdatei()] {
            if platte::liegt_in(&ort, datenordner).unwrap_or(true) {
                return Err(abgewiesen(IM_DATENORDNER));
            }
        }
        Ok(platz)
    }

    /// Der Ort in der gewöhnlichen App, auch wenn dort nichts liegen dürfte.
    fn ungeprueft(umgebung: &Umgebung) -> Result<Self, Fehler> {
        let wurzel = umgebung.merkdatei.as_deref().and_then(Path::parent).filter(|o| o.is_absolute()).ok_or_else(|| abgewiesen(KEIN_ORT))?.join(ORDNER);
        Ok(Self { wurzel, test: None, zaehler: None })
    }

    pub(crate) fn mit_zaehler(self, zaehler: Arc<dyn Zaehler>) -> Self {
        Self { zaehler: Some(zaehler).filter(|_| self.test.is_none()), ..self }
    }

    pub(crate) fn zaehler(&self) -> Option<&Arc<dyn Zaehler>> {
        self.zaehler.as_ref()
    }

    pub(crate) fn schluesseldatei(&self) -> PathBuf {
        let ordner = if self.test.is_some() { self.wurzel.join("Anmeldung") } else { self.wurzel.clone() };
        ordner.join("ki-schluessel.bin")
    }

    fn kostenordner(&self) -> PathBuf {
        self.wurzel.join("KI-Kosten")
    }

    /// Mit der Obergrenze dieser Fassung, in der gewöhnlichen App samt Zähler.
    pub(crate) fn kostenbuch(&self) -> Kostenbuch {
        if self.test.is_some() { Kostenbuch::neu(&self.kostenordner()) } else { Kostenbuch::der_app(&self.kostenordner()).mit_zaehler(self.zaehler.clone()) }
    }

    /// Der Ordner der Testversion, für das Testprotokoll. Sonst keiner.
    pub(crate) fn test(&self) -> Option<&Testordner> {
        self.test.as_ref()
    }

    /// Für Messung und Probelauf.
    pub(crate) fn nur_im_test(&self) -> Result<&Testordner, Fehler> {
        self.test().ok_or_else(|| abgewiesen("Das gibt es in dieser App nicht."))
    }

    fn schalterdatei(&self) -> PathBuf {
        self.wurzel.join(SCHALTER)
    }

    /// In der Testversion immer. Fehlt die Datei oder ist sie unlesbar, ist
    /// die KI aus.
    pub(crate) fn ist_an(&self) -> bool {
        self.test.is_some() || std::fs::read(self.schalterdatei()).ok().and_then(|b| serde_json::from_slice::<Schalter>(&b).ok()).is_some_and(|s| s.format == FORMAT && s.an)
    }

    pub(crate) fn schalte(&self, an: bool) -> Result<(), Fehler> {
        let geht_nicht = |e: std::io::Error| abgewiesen(format!("Der Schalter ließ sich nicht umlegen ({e})."));
        platte::create_dir_all(&self.wurzel).map_err(geht_nicht)?;
        platte::write(self.schalterdatei(), serde_json::to_vec(&Schalter { format: FORMAT, an }).expect("immer schreibbar")).map_err(geht_nicht)
    }
}

/// Ob die KI für diese Person und diese Welt da sein darf, vom Schalter
/// abgesehen. Zusätzlich sperrt `rollen` alle Befehle der KI für Spieler.
fn bereit(zustand: &Zustand, fassung: &Fassung) -> Result<Datenordner, Fehler> {
    let daten = als_spielleitung(zustand)?;
    if matches!(fassung, Fassung::App) {
        let angemeldet = sperre(&zustand.anmeldung).is_some();
        // Ein Ordner eines Spielers gilt auch als geschützt.
        let gut = angemeldet && !daten.ist_spielerordner() && daten.ist_geschuetzt() && matches!(daten.dienstzugang(), Ok(Some(_)));
        if !gut {
            return Err(abgewiesen(NICHT_HIER));
        }
    }
    Ok(daten)
}

fn platz_in(zustand: &Zustand, fassung: Fassung, daten: &Datenordner) -> Result<Kiplatz, Fehler> {
    match fassung {
        Fassung::Test(t) => Ok(Kiplatz::der_testversion(t)),
        Fassung::App => {
            let platz = Kiplatz::der_app(&zustand.umgebung, &daten.wurzel)?;
            // `bereit` hat ihn schon gesehen. Fehlt er doch, wird nichts gesendet.
            Ok(match daten.dienstzugang() {
                Ok(Some(d)) => platz.mit_zaehler(Arc::new(Dienstzaehler::neu(&d))),
                _ => platz,
            })
        }
    }
}

/// Wo der Schlüssel dieses PCs liegt, wenn es hier keine KI mehr gibt, etwa
/// weil Server oder Admin-Schutz entfernt sind: nur zum Entfernen, nur für
/// die Spielleitung und nur, solange einer da ist.
pub(crate) fn zum_entfernen(zustand: &Zustand, fassung: &Fassung) -> Result<PathBuf, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let darf = matches!(fassung, Fassung::App) && !daten.ist_spielerordner() && (!daten.ist_geschuetzt() || sperre(&zustand.anmeldung).is_some());
    let datei = Kiplatz::ungeprueft(&zustand.umgebung)?.schluesseldatei();
    if darf && datei.exists() { Ok(datei) } else { Err(abgewiesen(NICHT_HIER)) }
}

/// Der Ablageort, auch wenn die KI ausgeschaltet ist: für den Schalter und
/// zum Entfernen des Schlüssels.
pub(crate) fn zugang(zustand: &Zustand, fassung: Fassung) -> Result<Kiplatz, Fehler> {
    let daten = bereit(zustand, &fassung)?;
    platz_in(zustand, fassung, &daten)
}

/// Der Ablageort, wenn die KI hier benutzt werden darf.
pub(crate) fn pruefe(zustand: &Zustand, fassung: Fassung) -> Result<Kiplatz, Fehler> {
    let platz = zugang(zustand, fassung)?;
    if platz.ist_an() { Ok(platz) } else { Err(abgewiesen(AUS)) }
}

/// Vor dem Wechsel des Datenordners: Liegt der Ordner der KI schon da und käme
/// er damit in den Datenordner, gingen Schlüssel und Kosten in jede Sicherung.
pub(crate) fn pruefe_datenort(umgebung: &Umgebung, neu: &Path) -> Result<(), Fehler> {
    let da = umgebung.merkdatei.as_deref().and_then(Path::parent).is_some_and(|o| o.join(ORDNER).exists());
    if da && Kiplatz::der_app(umgebung, neu).is_err() {
        return Err(abgewiesen("In diesem Ordner liegen Schlüssel und Kosten der KI. Sie kämen sonst in Sicherungen und in den Abgleich. Wähle einen anderen."));
    }
    Ok(())
}

/// Beim Start der gewöhnlichen App: Was im Kostenbuch noch als laufend
/// dasteht, hat ein Absturz hinterlassen.
pub(crate) fn raeume_auf(umgebung: &Umgebung, datenordner: Option<&Path>) {
    let platz = datenordner.and_then(|d| Kiplatz::der_app(umgebung, d).ok());
    if let Some(p) = platz {
        let _ = p.kostenbuch().raeume_auf();
    }
}

/// Was die Einstellungen über den Schalter wissen.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Schalterstand {
    /// Nur für die Spielleitung einer geschützten Welt mit Server, und nie in
    /// der Testversion: Dort ist die KI immer an.
    sichtbar: bool,
    an: bool,
    /// Ob auf diesem PC ein Schlüssel liegt. Ist der Schalter nicht sichtbar,
    /// bleibt davon nur der Knopf zum Entfernen, siehe [`zum_entfernen`].
    schluessel: bool,
    /// Warum sich der Schalter nicht umlegen lässt.
    hindernis: Option<String>,
}

pub(crate) fn schalterstand(zustand: &Zustand, fassung: Fassung) -> Schalterstand {
    let mut stand = Schalterstand { sichtbar: false, an: false, schluessel: false, hindernis: None };
    if !matches!(fassung, Fassung::App) {
        return stand;
    }
    stand.schluessel = zum_entfernen(zustand, &fassung).is_ok();
    let Ok(daten) = bereit(zustand, &fassung) else { return stand };
    stand.sichtbar = true;
    match platz_in(zustand, fassung, &daten) {
        Ok(p) => stand.an = p.ist_an(),
        Err(f) => stand.hindernis = Some(f.to_string()),
    }
    stand
}

/// Ausschalten geht erst, wenn kein Auftrag mehr läuft: Sein Ergebnis ist
/// bezahlt und wäre sonst nirgends mehr zu sehen.
pub(crate) fn schalte(zustand: &Zustand, fassung: Fassung, an: bool) -> Result<Schalterstand, Fehler> {
    let platz = zugang(zustand, fassung.clone())?;
    if platz.test().is_some() {
        return Err(abgewiesen("In der Testversion ist die KI immer eingeschaltet."));
    }
    if !an && zustand.ki.laeuft_etwas() {
        return Err(abgewiesen("Es läuft noch ein Auftrag. Warte, bis er fertig ist, oder brich ihn ab. Dann lässt sich die KI ausschalten."));
    }
    platz.schalte(an)?;
    Ok(schalterstand(zustand, fassung))
}

#[cfg(test)]
#[path = "kiplatz_tests.rs"]
mod tests;
