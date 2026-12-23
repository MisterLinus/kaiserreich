//! Ein nachgestellter Anbieter: Er steht an derselben Stelle wie Claude, geht
//! nie ins Netz und kostet nichts. Mit ihm lässt sich jeder Fehler zeigen.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;

use super::ablauf::{self, Rahmen};
use super::kosten::{Kostenbuch, Limits};
use super::material::bildtoken;
use super::preise::{self, Betrag, CENT, DOLLAR, MODELLE};
use super::auswertung::{ABGELEHNT, ABGESCHNITTEN, UNBRAUCHBAR};
use super::{Anbieter, Antwort, Auftrag, Ende, Form, Kifehler, Verbrauch, material, testfrage};
use crate::fehler::{Ergebnis, Fehler};

pub struct Nachgestellt {
    /// Diese Fehler kommen der Reihe nach, danach die Antwort.
    fehler: Mutex<Vec<Kifehler>>,
    /// Diese Antworten kommen der Reihe nach, danach die übliche.
    antworten: Mutex<Vec<Antwort>>,
    pub gesendet: AtomicU32,
    /// Jeder Auftrag, der zum Beantworten ankam. Daran zeigt sich in Proben,
    /// was wirklich hinausging.
    pub erhalten: Mutex<Vec<Auftrag>>,
    /// Dasselbe für das Zählen: Auch dabei verlässt der Text den PC.
    pub gezaehlt: Mutex<Vec<Auftrag>>,
    /// Hält Antworten zurück, bis zwei Aufträge zugleich unterwegs sind.
    treffen: Option<(Mutex<u32>, Condvar)>,
    /// Um so viele Prozent und so viele Token zählt es mehr, als die App
    /// schätzt. Sonst weniger.
    mehr: Option<(u64, u64)>,
    /// Jede Antwort verbraucht alles, was der Höchstpreis erlaubt.
    ausgereizt: bool,
}

impl Nachgestellt {
    pub fn neu() -> Self {
        Self::mit_fehlern(Vec::new())
    }

    pub fn mit_fehlern(mut fehler: Vec<Kifehler>) -> Self {
        fehler.reverse();
        Self { fehler: Mutex::new(fehler), antworten: Mutex::default(), gesendet: AtomicU32::new(0), erhalten: Mutex::default(), gezaehlt: Mutex::default(), treffen: None, mehr: None, ausgereizt: false }
    }

    pub fn mit_antworten(mut antworten: Vec<Antwort>) -> Self {
        antworten.reverse();
        Self { antworten: Mutex::new(antworten), ..Self::neu() }
    }

    /// Zählt `mehr` Token über der Schätzung und verbraucht alles, was dann
    /// noch erlaubt ist.
    pub fn zaehlt_mehr(self, mehr: u64) -> Self {
        Self { mehr: Some((0, mehr)), ausgereizt: true, ..self }
    }

    /// Dasselbe, aber um so viel Prozent der Schätzung.
    pub fn zaehlt_prozent_mehr(self, prozent: u64) -> Self {
        Self { mehr: Some((prozent, 0)), ausgereizt: true, ..self }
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

fn offen<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Grob drei Byte je Token, über alles, was hinausgeht. Bilder zählen nach ihrer Größe.
fn laenge(a: &Auftrag) -> u64 {
    let material: usize = a.material.iter().map(|m| serde_json::to_string(m).map_or(0, |t| t.len())).sum();
    (a.anweisung.len() + a.text.len() + material) as u64 / 3 + 1 + bildtoken(&a.bilder)
}

impl Anbieter for Nachgestellt {
    fn modelle(&self) -> Result<Vec<String>, Kifehler> {
        Ok(MODELLE.iter().map(|m| m.0.to_owned()).collect())
    }

    fn zaehle(&self, auftrag: &Auftrag) -> Result<u64, Kifehler> {
        offen(&self.gezaehlt).push(auftrag.clone());
        Ok(self.zaehlung(auftrag))
    }

    fn sende(&self, auftrag: &Auftrag, abbruch: &AtomicBool) -> Result<Antwort, Kifehler> {
        self.gesendet.fetch_add(1, Ordering::SeqCst);
        offen(&self.erhalten).push(auftrag.clone());
        if let Some(f) = offen(&self.fehler).pop() {
            return Err(f);
        }
        if abbruch.load(Ordering::SeqCst) {
            return Err(Kifehler::Abgebrochen { unterwegs: true });
        }
        if let Some((zahl, klingel)) = &self.treffen {
            let mut da = offen(zahl);
            *da += 1;
            klingel.notify_all();
            // Kommt der andere nicht, endet das Warten trotzdem.
            let (_da, vorbei) = klingel.wait_timeout_while(da, Duration::from_secs(5), |da| *da < 2).unwrap_or_else(|e| e.into_inner());
            if vorbei.timed_out() {
                return Err(Kifehler::Abgerissen);
            }
        }
        if let Some(a) = offen(&self.antworten).pop() {
            return Ok(self.reize_aus(auftrag, a));
        }
        // Eine verlangte Form lässt sich nicht erraten.
        Ok(self.reize_aus(auftrag, if auftrag.form.is_some() { antwort(auftrag, "", Ende::FormVerfehlt) } else { antwort(auftrag, "Ein Jahr hat zwölf Monate.", Ende::Fertig) }))
    }
}

impl Nachgestellt {
    fn zaehlung(&self, auftrag: &Auftrag) -> u64 {
        let Some((prozent, token)) = self.mehr else { return laenge(auftrag) };
        let geschaetzt = material::geschaetzt(auftrag);
        geschaetzt + (geschaetzt * prozent).div_ceil(100) + token
    }

    fn reize_aus(&self, auftrag: &Auftrag, a: Antwort) -> Antwort {
        if !self.ausgereizt {
            return a;
        }
        let verbrauch = Verbrauch { zwischenspeicher_geschrieben: preise::mit_puffer(self.zaehlung(auftrag)), ausgabe: auftrag.laengste_antwort, ..Default::default() };
        Antwort { verbrauch, ..a }
    }
}

fn antwort(auftrag: &Auftrag, text: &str, ende: Ende) -> Antwort {
    let verbrauch = Verbrauch { eingabe: laenge(auftrag), ausgabe: 12.min(auftrag.laengste_antwort), ..Default::default() };
    Antwort { text: text.into(), ende, modell: auftrag.modell.clone(), grund: None, verbrauch }
}

/// Eine Zeile des Probelaufs, wie die Oberfläche sie zeigt.
#[derive(Debug, Clone, Serialize)]
pub struct Probezeile {
    pub was: &'static str,
    /// Was der Benutzer in diesem Fall liest.
    pub meldung: String,
    pub gut: bool,
}

/// Ein Auftrag des Probelaufs: ohne Warten und ohne Abbruch.
fn fuehre_aus(anbieter: &Nachgestellt, buch: &Kostenbuch, auftrag: &Auftrag) -> Result<ablauf::Ergebnis, Kifehler> {
    fuehre_aus_mit(anbieter, buch, auftrag, None, false)
}

fn fuehre_aus_mit(anbieter: &Nachgestellt, buch: &Kostenbuch, auftrag: &Auftrag, zugesagt: Option<Betrag>, abgebrochen: bool) -> Result<ablauf::Ergebnis, Kifehler> {
    ablauf::fuehre_aus(anbieter, buch, auftrag, &Rahmen { zweck: "Probelauf", zugesagt, deckel: None, geduldig: false, abbruch: &AtomicBool::new(abgebrochen), warte: &|_| {} })
}

/// Spielt alles einmal durch, in einem eigenen Kostenbuch neben dem echten.
/// Kein Schlüssel, kein Netz, keine Kosten.
pub fn probelauf(ordner: &std::path::Path) -> Ergebnis<Vec<Probezeile>> {
    let krumm = |e: std::io::Error| Fehler::Testwelt(format!("Der Probelauf konnte nicht aufräumen ({e})."));
    if ordner.exists() {
        crate::platte::remove_dir_all(ordner).map_err(krumm)?;
    }
    let auftrag = testfrage(MODELLE[0].0).expect("das erste Modell hat einen Preis");
    let ausgegeben = |b: &Kostenbuch| b.uebersicht(Timestamp::now()).map(|u| u.verbraucht).unwrap_or(u64::MAX);
    let mut zeilen = Vec::new();

    let buch = Kostenbuch::neu(&ordner.join("antwort"));
    let e = fuehre_aus(&Nachgestellt::neu(), &buch, &auftrag);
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
        ("Unterwegs abgebrochen", vec![Kifehler::Abgebrochen { unterwegs: true }], 1, true),
    ];
    for (i, (was, fehler, sendungen, zaehlt)) in faelle.into_iter().enumerate() {
        let buch = Kostenbuch::neu(&ordner.join(format!("fall-{i}")));
        let erwartet = fehler[0].clone();
        let anbieter = Nachgestellt::mit_fehlern(fehler);
        let e = fuehre_aus(&anbieter, &buch, &auftrag);
        let stimmt = anbieter.gesendet.load(Ordering::SeqCst) == sendungen && (ausgegeben(&buch) > 0) == zaehlt;
        zeilen.push(match e {
            Err(f) => Probezeile { was, gut: f == erwartet && stimmt, meldung: f.to_string() },
            Ok(_) => Probezeile { was, gut: false, meldung: "Es kam unerwartet eine Antwort.".into() },
        });
    }
    let buch = Kostenbuch::neu(&ordner.join("kurz-ueberlastet"));
    let e = fuehre_aus(&Nachgestellt::mit_fehlern(vec![ueberlastet(), ueberlastet()]), &buch, &auftrag);
    zeilen.push(Probezeile { was: "Kurz überlastet", gut: e.is_ok(), meldung: e.map_or_else(|f| f.to_string(), |_| "Beim dritten Versuch kam die Antwort.".into()) });

    // Antworten, mit denen sich nichts anfangen lässt. Bezahlt sind sie trotzdem.
    let mit_form = Auftrag { form: Some(Form { name: "probe", schema: serde_json::json!({ "type": "object" }) }), ..auftrag.clone() };
    for (was, name, auftrag, anbieter, ende, satz) in [
        ("Form verfehlt", "form", &mit_form, Nachgestellt::neu(), Ende::FormVerfehlt, UNBRAUCHBAR),
        ("Abgelehnt", "abgelehnt", &auftrag, Nachgestellt::mit_antworten(vec![antwort(&auftrag, "", Ende::Abgelehnt)]), Ende::Abgelehnt, ABGELEHNT),
        ("Abgeschnitten", "abgeschnitten", &auftrag, Nachgestellt::mit_antworten(vec![antwort(&auftrag, "Ein Jahr hat", Ende::Abgeschnitten)]), Ende::Abgeschnitten, ABGESCHNITTEN),
    ] {
        let buch = Kostenbuch::neu(&ordner.join(name));
        zeilen.push(match fuehre_aus(&anbieter, &buch, auftrag) {
            Ok(e) => Probezeile { was, gut: e.antwort.ende == ende && e.kosten > 0 && ausgegeben(&buch) == e.kosten, meldung: format!("{satz} Gekostet {}.", preise::in_dollar(e.kosten)) },
            Err(f) => Probezeile { was, gut: false, meldung: f.to_string() },
        });
    }

    let hoechstens = preise::hoechstpreis(&auftrag.modell, Nachgestellt::neu().zaehle(&auftrag).unwrap_or(0), auftrag.laengste_antwort).expect("Preis bekannt");

    // Was schon vor dem Senden endet, kostet nichts.
    for (was, name, zugesagt, abgebrochen, erwartet) in [
        ("Vor dem Senden abgebrochen", "abbruch", None, true, Kifehler::Abgebrochen { unterwegs: false }),
        ("Viel teurer als zugesagt", "zusage", Some(hoechstens / 2), false, Kifehler::TeurerAlsZugesagt { hoechstens, zugesagt: hoechstens / 2 }),
    ] {
        let (buch, anbieter) = (Kostenbuch::neu(&ordner.join(name)), Nachgestellt::neu());
        let e = fuehre_aus_mit(&anbieter, &buch, &auftrag, zugesagt, abgebrochen);
        let nichts = anbieter.gesendet.load(Ordering::SeqCst) == 0 && ausgegeben(&buch) == 0;
        zeilen.push(match e {
            Err(f) => Probezeile { was, gut: f == erwartet && nichts, meldung: f.to_string() },
            Ok(_) => Probezeile { was, gut: false, meldung: "Der Auftrag lief trotzdem.".into() },
        });
    }

    // Etwas teurer: Die Antwort darf kürzer werden, der zugesagte Preis hält.
    let (buch, zugesagt) = (Kostenbuch::neu(&ordner.join("gekuerzt")), hoechstens - hoechstens / 10);
    zeilen.push(match fuehre_aus_mit(&Nachgestellt::neu(), &buch, &auftrag, Some(zugesagt), false) {
        Ok(e) => Probezeile {
            was: "Etwas teurer als zugesagt",
            gut: e.laengste_antwort < auftrag.laengste_antwort && e.hoechstens <= zugesagt && ausgegeben(&buch) == e.kosten,
            meldung: format!("Die Antwort durfte kürzer werden. Zugesagt {}, reserviert {}.", preise::in_dollar(zugesagt), preise::in_dollar(e.hoechstens)),
        },
        Err(f) => Probezeile { was: "Etwas teurer als zugesagt", gut: false, meldung: f.to_string() },
    });

    // Limits.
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
        let e = fuehre_aus(&anbieter, &buch, &auftrag);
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
    let offen = buch.reserviere(Timestamp::now(), "Probelauf", &auftrag.modell, hoechstens, None).map_err(|e| Fehler::Testwelt(Kifehler::from(e).to_string()))?;
    let zweiter = fuehre_aus(&Nachgestellt::neu(), &buch, &auftrag);
    let gut = matches!(zweiter, Err(Kifehler::LimitDerApp(_)));
    drop(offen);
    zeilen.push(Probezeile { was: "Zwei zugleich, Platz für einen", gut, meldung: zweiter.map_or_else(|f| f.to_string(), |_| "Der zweite lief trotzdem.".into()) });

    crate::platte::remove_dir_all(ordner).map_err(krumm)?;
    Ok(zeilen)
}

fn zugleich(anbieter: &Nachgestellt, buch: &Kostenbuch, auftrag: &Auftrag) -> usize {
    std::thread::scope(|s| {
        let laeufe: Vec<_> = (0..2).map(|_| s.spawn(|| fuehre_aus(anbieter, buch, auftrag).is_ok())).collect();
        laeufe.into_iter().filter_map(|l| l.join().ok()).filter(|ok| *ok).count()
    })
}
