//! Der einzige Weg, einen Auftrag zu senden: zählen, Höchstpreis ausrechnen,
//! reservieren, senden, abrechnen.

use std::time::Duration;

use jiff::Timestamp;

use super::kosten::{Buchfehler, Kostenbuch};
use super::preise::{self, Betrag};
use super::{Anbieter, Antwort, Auftrag, Kifehler};

/// So oft wird nach einer Überlastung höchstens noch einmal gefragt.
const NOCHMAL: u32 = 2;
/// Länger wartet niemand vor dem Bildschirm.
const LAENGSTE_PAUSE: Duration = Duration::from_secs(15);

#[derive(Debug, Clone)]
pub struct Ergebnis {
    pub antwort: Antwort,
    pub kosten: Betrag,
    pub hoechstens: Betrag,
}

impl From<Buchfehler> for Kifehler {
    fn from(f: Buchfehler) -> Self {
        match f {
            Buchfehler::Limit(grund) => Kifehler::LimitDerApp(grund),
            Buchfehler::Datei(grund) => Kifehler::Kostenbuch(grund),
        }
    }
}

/// Versucht es nach einer Überlastung noch einmal. Alles andere kommt sofort zurück.
fn mit_geduld<T>(warte: &dyn Fn(Duration), mut tu: impl FnMut() -> Result<T, Kifehler>) -> Result<T, Kifehler> {
    let mut versuch = 0;
    loop {
        match tu() {
            Err(Kifehler::Ueberlastet { warten, nochmal: true }) if versuch < NOCHMAL && warten.is_none_or(|w| w <= LAENGSTE_PAUSE) => {
                warte(warten.unwrap_or(Duration::from_secs(2 << versuch)));
                versuch += 1;
            }
            anderes => return anderes,
        }
    }
}

pub fn fuehre_aus(anbieter: &dyn Anbieter, buch: &Kostenbuch, zweck: &str, auftrag: &Auftrag, warte: &dyn Fn(Duration)) -> Result<Ergebnis, Kifehler> {
    let unbekannt = || Kifehler::ModellUnbekannt(auftrag.modell.clone());
    preise::preis(&auftrag.modell, 0).ok_or_else(unbekannt)?;
    let gezaehlt = mit_geduld(warte, || anbieter.zaehle(auftrag))?;
    let hoechstens = preise::hoechstpreis(&auftrag.modell, gezaehlt, auftrag.laengste_antwort).ok_or_else(unbekannt)?;
    let platz = buch.reserviere(Timestamp::now(), zweck, &auftrag.modell, hoechstens)?;
    match mit_geduld(warte, || anbieter.sende(auftrag)) {
        Ok(antwort) => {
            let kosten = preise::kosten(&auftrag.modell, &antwort.verbrauch).ok_or_else(unbekannt)?;
            platz.fertig(kosten)?;
            Ok(Ergebnis { antwort, kosten, hoechstens })
        }
        // `platz` geht hier verloren, also zählt der Höchstpreis.
        Err(Kifehler::Abgerissen) => Err(Kifehler::Abgerissen),
        Err(fehler) => {
            platz.frei()?;
            Err(fehler)
        }
    }
}
