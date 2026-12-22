//! Ein nachgestellter Anbieter: Er steht an derselben Stelle wie Claude, geht
//! nie ins Netz und kostet nichts. Mit ihm lässt sich jeder Fehler zeigen.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;

use super::ablauf::fuehre_aus;
use super::kosten::{Kostenbuch, Limits};
use super::preise::{self, CENT, DOLLAR, MODELLE};
use super::{Anbieter, Antwort, Auftrag, Ende, Kifehler, Verbrauch, testfrage};
use crate::fehler::{Ergebnis, Fehler};

pub struct Nachgestellt {
    /// Diese Fehler kommen der Reihe nach, danach die Antwort.
    fehler: Mutex<Vec<Kifehler>>,
    pub gesendet: AtomicU32,
    /// Hält Antworten zurück, bis zwei Aufträge zugleich unterwegs sind.
    treffen: Option<(Mutex<u32>, Condvar)>,
}

impl Nachgestellt {
    pub fn neu() -> Self {
        Self::mit_fehlern(Vec::new())
    }

    pub fn mit_fehlern(mut fehler: Vec<Kifehler>) -> Self {
        fehler.reverse();
        Self { fehler: Mutex::new(fehler), gesendet: AtomicU32::new(0), treffen: None }
    }

    fn zu_zweit() -> Self {
        Self { treffen: Some(Default::default()), ..Self::neu() }
    }
}

impl Default for Nachgestellt {
    fn default() -> Self {
        Self::neu()
    }
}

impl Anbieter for Nachgestellt {
    fn modelle(&self) -> Result<Vec<String>, Kifehler> {
        Ok(MODELLE.iter().map(|m| m.0.to_owned()).collect())
    }

    fn zaehle(&self, auftrag: &Auftrag) -> Result<u64, Kifehler> {
        Ok(auftrag.text.len() as u64 / 3 + 1)
    }

    fn sende(&self, auftrag: &Auftrag) -> Result<Antwort, Kifehler> {
        self.gesendet.fetch_add(1, Ordering::SeqCst);
        if let Some(f) = self.fehler.lock().unwrap_or_else(|e| e.into_inner()).pop() {
            return Err(f);
        }
        if let Some((zahl, klingel)) = &self.treffen {
            let mut da = zahl.lock().unwrap_or_else(|e| e.into_inner());
            *da += 1;
            klingel.notify_all();
            // Kommt der andere nicht, endet das Warten trotzdem.
            let (_da, vorbei) = klingel.wait_timeout_while(da, Duration::from_secs(5), |da| *da < 2).unwrap_or_else(|e| e.into_inner());
            if vorbei.timed_out() {
                return Err(Kifehler::Abgerissen);
            }
        }
        Ok(Antwort {
            text: "Ein Jahr hat zwölf Monate.".into(),
            ende: Ende::Fertig,
            verbrauch: Verbrauch { eingabe: self.zaehle(auftrag)?, ausgabe: 12.min(auftrag.laengste_antwort), ..Default::default() },
        })
    }
}

/// Eine Zeile des Probelaufs, wie die Oberfläche sie zeigt.
#[derive(Debug, Clone, Serialize)]
pub struct Probezeile {
    pub was: &'static str,
    /// Was der Benutzer in diesem Fall liest.
    pub meldung: String,
    pub gut: bool,
}

/// Spielt alles einmal durch, in einem eigenen Kostenbuch neben dem echten.
/// Kein Schlüssel, kein Netz, keine Kosten.
pub fn probelauf(ordner: &std::path::Path) -> Ergebnis<Vec<Probezeile>> {
    let krumm = |e: std::io::Error| Fehler::Testwelt(format!("Der Probelauf konnte nicht aufräumen ({e})."));
    if ordner.exists() {
        crate::platte::remove_dir_all(ordner).map_err(krumm)?;
    }
    let ohne_warten = |_: Duration| {};
    let auftrag = testfrage(MODELLE[0].0).expect("das erste Modell hat einen Preis");
    let ausgegeben = |b: &Kostenbuch| b.uebersicht(Timestamp::now()).map(|u| u.verbraucht).unwrap_or(u64::MAX);
    let mut zeilen = Vec::new();

    let buch = Kostenbuch::neu(&ordner.join("antwort"));
    let e = fuehre_aus(&Nachgestellt::neu(), &buch, "Probelauf", &auftrag, &ohne_warten);
    zeilen.push(match e {
        Ok(e) => Probezeile { was: "Antwort", gut: e.kosten <= e.hoechstens && ausgegeben(&buch) == e.kosten, meldung: format!("„{}“ Reserviert {}, gekostet {}.", e.antwort.text, preise::in_dollar(e.hoechstens), preise::in_dollar(e.kosten)) },
        Err(f) => Probezeile { was: "Antwort", meldung: f.to_string(), gut: false },
    });

    let ueberlastet = || Kifehler::Ueberlastet { warten: None, nochmal: true };
    // Fall, Fehler des Anbieters, erwartete Sendungen, ob der Höchstpreis stehen bleibt.
    let faelle = [
        ("Kein Schlüssel", vec![Kifehler::KeinSchluessel], 1, false),
        ("Schlüssel ungültig", vec![Kifehler::SchluesselUngueltig], 1, false),
        ("Kein Internet", vec![Kifehler::KeinInternet], 1, false),
        ("Guthaben leer", vec![Kifehler::GuthabenLeer], 1, false),
        ("Limit bei Anthropic", vec![Kifehler::LimitBeiAnthropic], 1, false),
        ("Dauerhaft überlastet", vec![ueberlastet(), ueberlastet(), ueberlastet()], 3, false),
        ("Verbindung reißt ab", vec![Kifehler::Abgerissen], 1, true),
    ];
    for (i, (was, fehler, sendungen, zaehlt)) in faelle.into_iter().enumerate() {
        let buch = Kostenbuch::neu(&ordner.join(format!("fall-{i}")));
        let erwartet = fehler[0].clone();
        let anbieter = Nachgestellt::mit_fehlern(fehler);
        let e = fuehre_aus(&anbieter, &buch, "Probelauf", &auftrag, &ohne_warten);
        let stimmt = anbieter.gesendet.load(Ordering::SeqCst) == sendungen && (ausgegeben(&buch) > 0) == zaehlt;
        zeilen.push(match e {
            Err(f) => Probezeile { was, gut: f == erwartet && stimmt, meldung: f.to_string() },
            Ok(_) => Probezeile { was, gut: false, meldung: "Es kam unerwartet eine Antwort.".into() },
        });
    }
    let buch = Kostenbuch::neu(&ordner.join("kurz-ueberlastet"));
    let e = fuehre_aus(&Nachgestellt::mit_fehlern(vec![ueberlastet(), ueberlastet()]), &buch, "Probelauf", &auftrag, &ohne_warten);
    zeilen.push(Probezeile { was: "Kurz überlastet", gut: e.is_ok(), meldung: e.map_or_else(|f| f.to_string(), |_| "Beim dritten Versuch kam die Antwort.".into()) });

    // Limits.
    let hoechstens = preise::hoechstpreis(&auftrag.modell, Nachgestellt::neu().zaehle(&auftrag).unwrap_or(0), auftrag.laengste_antwort).expect("Preis bekannt");
    let mit_limit = |name: &str, limits: Limits| {
        let buch = Kostenbuch::neu(&ordner.join(name));
        buch.setze_limits(limits).map(|()| buch).map_err(|e| Fehler::Testwelt(Kifehler::from(e).to_string()))
    };
    for (was, name, limits) in [
        ("Limit je Auftrag erreicht", "limit-auftrag", Limits { monat: DOLLAR, auftrag: hoechstens - 1 }),
        ("Monatslimit erreicht", "limit-monat", Limits { monat: hoechstens - 1, auftrag: 10 * CENT }),
    ] {
        let buch = mit_limit(name, limits)?;
        let anbieter = Nachgestellt::neu();
        let e = fuehre_aus(&anbieter, &buch, "Probelauf", &auftrag, &ohne_warten);
        let gut = matches!(e, Err(Kifehler::LimitDerApp(_))) && anbieter.gesendet.load(Ordering::SeqCst) == 0;
        zeilen.push(Probezeile { was, gut, meldung: e.map_or_else(|f| f.to_string(), |_| "Der Auftrag lief trotzdem.".into()) });
    }

    // Zwei zugleich: Beide passen, beide laufen wirklich nebeneinander.
    let buch = mit_limit("zwei", Limits { monat: 2 * hoechstens, auftrag: 10 * CENT })?;
    let anbieter = Nachgestellt::zu_zweit();
    let beide = zugleich(&anbieter, &buch, &auftrag);
    zeilen.push(Probezeile { was: "Zwei zugleich", gut: beide == 2, meldung: format!("{beide} von 2 Aufträgen liefen nebeneinander und passten zusammen ins Limit.") });
    // Zwei zugleich, aber nur für einen ist Platz.
    let buch = mit_limit("nur-einer", Limits { monat: hoechstens + hoechstens / 2, auftrag: 10 * CENT })?;
    let offen = buch.reserviere(Timestamp::now(), "Probelauf", &auftrag.modell, hoechstens).map_err(|e| Fehler::Testwelt(Kifehler::from(e).to_string()))?;
    let zweiter = fuehre_aus(&Nachgestellt::neu(), &buch, "Probelauf", &auftrag, &ohne_warten);
    let gut = matches!(zweiter, Err(Kifehler::LimitDerApp(_)));
    drop(offen);
    zeilen.push(Probezeile { was: "Zwei zugleich, Platz für einen", gut, meldung: zweiter.map_or_else(|f| f.to_string(), |_| "Der zweite lief trotzdem.".into()) });

    crate::platte::remove_dir_all(ordner).map_err(krumm)?;
    Ok(zeilen)
}

fn zugleich(anbieter: &Nachgestellt, buch: &Kostenbuch, auftrag: &Auftrag) -> usize {
    std::thread::scope(|s| {
        let laeufe: Vec<_> = (0..2).map(|_| s.spawn(|| fuehre_aus(anbieter, buch, "Probelauf", auftrag, &|_| {}).is_ok())).collect();
        laeufe.into_iter().filter_map(|l| l.join().ok()).filter(|ok| *ok).count()
    })
}
