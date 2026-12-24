//! Der einzige Weg, einen Auftrag zu senden: Limits und Platz prüfen, zählen,
//! Höchstpreis ausrechnen, reservieren, senden, abrechnen. In der gewöhnlichen
//! App zählt der Server mit; jeder Schritt und was bei seinem Ausfall gilt,
//! steht in `zaehler.rs`.
//!
//! Schon zum Zählen geht der ganze Text an Claude. Was am Limit oder am Platz
//! scheitert, soll möglichst vorher scheitern.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::kosten::{Buchfehler, Kostenbuch, Limitgrund, Reservierung, monat};
use super::preise::{self, Betrag};
use super::zaehler::{Abgleichfehler, Absage, Stand, Zaehler, Zaehlerfehler, uhr_stimmt};
use super::{Anbieter, Antwort, Auftrag, Kifehler, material, reaktionen};

/// So oft wird nach einer Überlastung höchstens noch einmal gefragt.
const NOCHMAL: u32 = 2;
/// Länger wartet niemand vor dem Bildschirm.
const LAENGSTE_PAUSE: Duration = Duration::from_secs(15);
/// So oft fragt ein geduldiger Auftrag nach, ob ein Platz frei ist.
const NACHFRAGE: Duration = Duration::from_secs(1);
/// Gewartet wird in kleinen Stücken, damit ein Abbruch gleich ankommt.
const TAKT: Duration = Duration::from_millis(250);
/// So oft wird versucht, das Ende eines Auftrags ins Kostenbuch zu schreiben.
const BUCHUNGEN: u32 = 5;
/// So oft wird der Server höchstens nach derselben Zusage gefragt.
const FRAGEN: u32 = 3;

/// Unter welchen Bedingungen ein Auftrag hinausgeht.
pub struct Rahmen<'a> {
    /// Steht so im Kostenbuch: „Testfrage“, „profil:<id>“, „Messung“.
    pub zweck: &'a str,
    /// Der Höchstpreis aus der Vorschau. Darüber wird nicht gesendet.
    pub zugesagt: Option<Betrag>,
    /// Grenze für alle Einträge mit diesem Zweck zusammen.
    pub deckel: Option<Betrag>,
    /// Sind schon zwei unterwegs: warten statt absagen.
    pub geduldig: bool,
    pub abbruch: &'a AtomicBool,
    /// Wartet so lange wie verlangt. Um den Abbruch kümmert sich der Ablauf.
    pub warte: &'a dyn Fn(Duration),
}

impl Rahmen<'_> {
    /// `Err`, sobald jemand abgebrochen hat, solange noch nichts unterwegs ist.
    fn weiter(&self) -> Result<(), Kifehler> {
        if self.abbruch.load(Ordering::SeqCst) { Err(Kifehler::Abgebrochen { unterwegs: false }) } else { Ok(()) }
    }

    /// Wartet, bis die Zeit um ist oder jemand abbricht.
    fn pausiere(&self, dauer: Duration) {
        let mut rest = dauer;
        while !rest.is_zero() && self.weiter().is_ok() {
            let stueck = rest.min(TAKT);
            (self.warte)(stueck);
            rest -= stueck;
        }
    }
}

#[derive(Debug, Clone)]
pub struct Ergebnis {
    pub antwort: Antwort,
    pub kosten: Betrag,
    pub hoechstens: Betrag,
    /// Ob der Preis im Kostenbuch steht. Sonst zählt dort der Höchstpreis.
    pub gebucht: bool,
    /// So lang durfte die Antwort wirklich werden, siehe [`zuschnitt`].
    pub laengste_antwort: u64,
}

impl From<Buchfehler> for Kifehler {
    fn from(f: Buchfehler) -> Self {
        match f {
            Buchfehler::Limit(grund) => Kifehler::LimitDerApp(grund),
            Buchfehler::Datei(grund) => Kifehler::Kostenbuch(grund),
        }
    }
}

impl From<Zaehlerfehler> for Kifehler {
    fn from(f: Zaehlerfehler) -> Self {
        match f {
            Zaehlerfehler::Abgebrochen => Kifehler::Abgebrochen { unterwegs: false },
            f => Kifehler::Zaehler(f),
        }
    }
}

impl From<Abgleichfehler> for Kifehler {
    fn from(f: Abgleichfehler) -> Self {
        match f {
            Abgleichfehler::Zaehler(f) => f.into(),
            Abgleichfehler::Buch(f) => f.into(),
        }
    }
}

/// Versucht es nach einer Überlastung noch einmal. Alles andere kommt sofort zurück.
pub(super) fn mit_geduld<T>(rahmen: &Rahmen, mut tu: impl FnMut() -> Result<T, Kifehler>) -> Result<T, Kifehler> {
    let mut versuch = 0;
    loop {
        rahmen.weiter()?;
        match tu() {
            Err(Kifehler::Ueberlastet { warten, nochmal: true }) if versuch < NOCHMAL && warten.is_none_or(|w| w <= LAENGSTE_PAUSE) => {
                rahmen.pausiere(warten.unwrap_or(Duration::from_secs(2 << versuch)));
                versuch += 1;
            }
            anderes => return anderes,
        }
    }
}

/// Geduldige warten auf einen der freien Plätze.
pub(super) fn mit_platz<T>(rahmen: &Rahmen, tu: impl Fn() -> Result<T, Buchfehler>) -> Result<T, Kifehler> {
    loop {
        rahmen.weiter()?;
        match tu() {
            Err(Buchfehler::Limit(Limitgrund::Gleichzeitig)) if rahmen.geduldig => rahmen.pausiere(NACHFRAGE),
            anderes => return Ok(anderes?),
        }
    }
}

/// Trägt das Ende eines Auftrags ein. Eine kurz gesperrte Datei hält niemanden
/// auf. Gewartet wird auch nach einem Abbruch: Er gilt dem Auftrag, nicht dem
/// Preis. `Err`: Es ging nicht, im Buch bleibt, was dasteht.
fn trage_ein(rahmen: &Rahmen, mut tu: impl FnMut() -> Result<(), Buchfehler>) -> Result<(), Buchfehler> {
    let mut ergebnis = tu();
    for _ in 1..BUCHUNGEN {
        if ergebnis.is_ok() {
            break;
        }
        (rahmen.warte)(NACHFRAGE);
        ergebnis = tu();
    }
    ergebnis
}

/// Der Zähler auf dem Server, wenn dieses Buch einen braucht. Fehlt er dann,
/// wird nichts gesendet. Still allein weiterzuzählen gibt es nicht.
fn zaehler(buch: &Kostenbuch) -> Result<Option<&dyn Zaehler>, Kifehler> {
    match buch.zaehler() {
        Some(z) => Ok(Some(z.as_ref())),
        None if buch.ist_gemeinsam() => Err(Zaehlerfehler::Fehlt.into()),
        None => Ok(None),
    }
}

/// Bevor der Text zum Zählen hinausgeht: Der Server antwortet, weiß alles von
/// diesem PC, die Uhren passen zusammen, und das gemeinsame Limit reicht.
fn gleiche_vorher_ab(buch: &Kostenbuch, zaehler: &dyn Zaehler, rahmen: &Rahmen) -> Result<Stand, Kifehler> {
    rahmen.weiter()?;
    let stand = buch.gleiche_ab(zaehler, rahmen.abbruch)?;
    if !uhr_stimmt(&stand, buch.jetzt()) {
        return Err(Zaehlerfehler::Uhr.into());
    }
    let hoechstens = rahmen.zugesagt.unwrap_or(0);
    if stand.frei < hoechstens.max(1) {
        return Err(Kifehler::LimitDerApp(Limitgrund::Gemeinsam { hoechstens, frei: stand.frei }));
    }
    Ok(stand)
}

/// Fragt den Server mit derselben Kennung, bis er antwortet, höchstens
/// dreimal. `Ok` heißt: Er zählt den Höchstpreis mit, und das steht auch hier
/// auf der Platte.
fn hole_zusage(buch: &Kostenbuch, zaehler: &dyn Zaehler, rahmen: &Rahmen, platz: &mut Reservierung, hoechstens: Betrag, vorher: &Stand) -> Result<(), Kifehler> {
    let mut versuch = 1;
    let zusage = loop {
        rahmen.weiter()?;
        match zaehler.reserviere(platz.id(), buch.jetzt(), hoechstens, rahmen.abbruch) {
            Err(f) if f.voruebergehend() && versuch < FRAGEN => {
                rahmen.pausiere(Duration::from_secs(1 << versuch));
                versuch += 1;
            }
            anderes => break anderes?,
        }
    };
    let stand = &zusage.stand;
    if !zusage.zugesagt {
        return Err(match zusage.grund {
            Some(Absage::Monat) => Kifehler::LimitDerApp(Limitgrund::Gemeinsam { hoechstens, frei: stand.frei }),
            _ => Zaehlerfehler::Abgelehnt.into(),
        });
    }
    if !uhr_stimmt(stand, buch.jetzt()) {
        return Err(Zaehlerfehler::Uhr.into());
    }
    // Er weiß nichts mehr von früher, sein „frei“ stimmt also nicht.
    if stand.nummer < vorher.nummer {
        return Err(Zaehlerfehler::Zurueckgesetzt.into());
    }
    // Ging eine Antwort verloren und begann inzwischen ein neuer Monat, steht
    // der Auftrag beim Server womöglich noch im alten.
    if versuch > 1 && monat(stand.jetzt) != monat(vorher.jetzt) {
        return Err(Zaehlerfehler::Abgelehnt.into());
    }
    trage_ein(rahmen, || platz.sage_zu(stand.jetzt))?;
    rahmen.weiter()
}

/// Wie lang die Antwort nach dem Zählen werden darf, und was der Auftrag dann
/// höchstens kostet. Zählt Claude mehr als geschätzt, wird sie kürzer, bis der
/// zugesagte Preis wieder reicht. Fehlte dafür mehr als ein Viertel, bräche
/// sie leicht mittendrin ab: Dann startet der Auftrag nicht.
///
/// Die eine Stelle dafür. Reserviert, gesendet und in der Akte vermerkt wird,
/// was hier herauskommt.
pub(super) fn zuschnitt(auftrag: &Auftrag, gezaehlt: u64, zugesagt: Option<Betrag>) -> Result<(u64, Betrag), Kifehler> {
    let wunsch = auftrag.laengste_antwort;
    let preis = |laenge| preise::hoechstpreis(&auftrag.modell, gezaehlt, laenge).ok_or_else(|| Kifehler::ModellUnbekannt(auftrag.modell.clone()));
    let hoechstens = preis(wunsch)?;
    let Some(zugesagt) = zugesagt.filter(|z| hoechstens > *z) else { return Ok((wunsch, hoechstens)) };
    match preise::passende_laenge(&auftrag.modell, gezaehlt, zugesagt, wunsch) {
        Some(laenge) if laenge.saturating_mul(4) >= wunsch.saturating_mul(3) => Ok((laenge, preis(laenge)?)),
        _ => Err(Kifehler::TeurerAlsZugesagt { hoechstens, zugesagt }),
    }
}

pub fn fuehre_aus(anbieter: &dyn Anbieter, buch: &Kostenbuch, auftrag: &Auftrag, rahmen: &Rahmen) -> Result<Ergebnis, Kifehler> {
    let unbekannt = || Kifehler::ModellUnbekannt(auftrag.modell.clone());
    preise::preis(&auftrag.modell, 0).ok_or_else(unbekannt)?;
    // Der genaue Preis steht erst nach dem Zählen fest, bis dahin gilt der zugesagte.
    mit_platz(rahmen, || buch.pruefe(buch.jetzt(), rahmen.zweck, rahmen.zugesagt.unwrap_or(0), rahmen.deckel))?;
    let gemeinsam = match zaehler(buch)? {
        Some(z) => Some((z, gleiche_vorher_ab(buch, z, rahmen)?)),
        None => None,
    };
    let gezaehlt = mit_geduld(rahmen, || anbieter.zaehle(auftrag))?;
    // Eine kleine Anfrage voller Form verriete nichts über die großen Aufträge.
    if rahmen.zweck != reaktionen::ZWECK {
        material::merke_zaehlung(buch, auftrag, gezaehlt);
    }
    let (laengste_antwort, hoechstens) = zuschnitt(auftrag, gezaehlt, rahmen.zugesagt)?;
    // Ab hier gilt nur noch der zugeschnittene Auftrag.
    let auftrag = &Auftrag { laengste_antwort, ..auftrag.clone() };
    let mut platz = mit_platz(rahmen, || buch.reserviere(buch.jetzt(), rahmen.zweck, &auftrag.modell, hoechstens, rahmen.deckel))?;
    let zusage = gemeinsam.as_ref().map_or(Ok(()), |(z, vorher)| hole_zusage(buch, *z, rahmen, &mut platz, hoechstens, vorher));
    let ergebnis = match zusage.and_then(|()| mit_geduld(rahmen, || anbieter.sende(auftrag, rahmen.abbruch))) {
        Ok(antwort) => {
            // Hat ein anderes Modell geantwortet, ist sein Preis ungewiss.
            let kosten = Some(&antwort).filter(|a| a.modell == auftrag.modell).and_then(|a| preise::kosten(&a.modell, &a.verbrauch)).unwrap_or(hoechstens);
            // Die Antwort ist bezahlt. Sie geht nicht verloren, nur weil das Buch klemmt.
            let gebucht = trage_ein(rahmen, || platz.fertig(kosten)).is_ok();
            Ok(Ergebnis { antwort, kosten: if gebucht { kosten } else { hoechstens }, hoechstens, gebucht, laengste_antwort })
        }
        // `platz` geht hier verloren, also zählt der Höchstpreis.
        Err(fehler @ (Kifehler::Abgerissen | Kifehler::Abgebrochen { unterwegs: true })) => Err(fehler),
        // Vor der Zusage kostet auch ein Eintrag nichts, der offen bleibt.
        Err(fehler) => Err(if trage_ein(rahmen, || platz.frei()).is_ok() || platz.ist_kostenlos() { fehler } else { Kifehler::Ungebucht(Box::new(fehler)) }),
    };
    // Erst wenn ihn hier niemand mehr hält, lässt sich sein Ende melden.
    drop(platz);
    if let Some((z, _)) = gemeinsam {
        z.anstossen();
    }
    ergebnis
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::super::preise::{CENT, DOLLAR};
    use super::super::probe::Nachgestellt;
    use super::super::testfrage;
    use super::*;
    use jiff::Timestamp;

    fn rahmen<'a>(abbruch: &'a AtomicBool, warte: &'a dyn Fn(Duration)) -> Rahmen<'a> {
        Rahmen { zweck: "Test", zugesagt: None, deckel: None, geduldig: true, abbruch, warte }
    }

    fn auftrag() -> Auftrag {
        testfrage("claude-sonnet-5-6").unwrap()
    }

    /// Bis zu einem Viertel kürzer geht, ein Token weniger nicht mehr.
    #[test]
    fn teurer_als_zugesagt_sendet_nichts() {
        let tmp = tempfile::tempdir().unwrap();
        let (buch, anbieter, nein) = (Kostenbuch::neu(tmp.path()), Nachgestellt::neu(), AtomicBool::new(false));
        let gezaehlt = anbieter.zaehle(&auftrag()).unwrap();
        let bis = |laenge| preise::hoechstpreis("claude-sonnet-5-6", gezaehlt, laenge).unwrap();
        let (hoechstens, grenze) = (bis(900), bis(675));
        assert_eq!(auftrag().laengste_antwort, 900);
        let mit = |zugesagt| fuehre_aus(&anbieter, &buch, &auftrag(), &Rahmen { zugesagt: Some(zugesagt), ..rahmen(&nein, &|_| {}) });
        let fehler = mit(grenze - 1).unwrap_err();
        assert_eq!(fehler, Kifehler::TeurerAlsZugesagt { hoechstens, zugesagt: grenze - 1 });
        assert!(fehler.to_string().starts_with("Der Auftrag wäre teurer als angezeigt (bis zu 0,"), "{fehler}");
        assert_eq!(anbieter.gesendet.load(Ordering::SeqCst), 0);
        assert!(buch.uebersicht_jetzt().unwrap().eintraege.is_empty(), "auch reserviert wird nichts");
        for (zugesagt, laenge) in [(grenze, 675), (hoechstens - 1, 899), (hoechstens, 900), (hoechstens + CENT, 900)] {
            let e = mit(zugesagt).unwrap();
            assert_eq!((e.laengste_antwort, e.hoechstens), (laenge, bis(laenge)));
            assert!(e.hoechstens <= zugesagt);
            assert_eq!(anbieter.erhalten.lock().unwrap().last().unwrap().laengste_antwort, laenge, "gesendet wird dieselbe Länge");
            assert_eq!(buch.uebersicht_jetzt().unwrap().eintraege[0].hoechstens, e.hoechstens, "reserviert auch");
        }
    }

    /// Haiku wird ab 100 000 Token fünfmal so teuer. Zählt Claude knapp
    /// darüber, reicht kein Kürzen.
    #[test]
    fn zuschnitt_kennt_die_preisstufe_und_kleine_zahlen() {
        let mit = |modell: &str, laengste_antwort| Auftrag { modell: modell.into(), laengste_antwort, ..auftrag() };
        let haiku = mit("claude-haiku-5-5", 32_000);
        let zugesagt = preise::hoechstpreis("claude-haiku-5-5", 90_000, 32_000).unwrap();
        assert!(zuschnitt(&haiku, 90_500, Some(zugesagt)).is_ok());
        assert!(matches!(zuschnitt(&haiku, 91_000, Some(zugesagt)), Err(Kifehler::TeurerAlsZugesagt { .. })));
        // Nicht einmal die Eingabe passt, oder die Antwort wäre leer.
        for zugesagt in [0, 1, preise::hoechstpreis("claude-opus-5-6", 1000, 0).unwrap()] {
            assert!(matches!(zuschnitt(&mit("claude-opus-5-6", 1), 1000, Some(zugesagt)), Err(Kifehler::TeurerAlsZugesagt { .. })));
        }
        assert_eq!(zuschnitt(&haiku, u64::MAX, None).unwrap().0, 32_000);
        assert_eq!(zuschnitt(&mit("gibt-es-nicht", 1), 1, Some(1)), Err(Kifehler::ModellUnbekannt("gibt-es-nicht".into())));
    }

    #[test]
    fn zwei_unterwegs_der_dritte_wartet() {
        let tmp = tempfile::tempdir().unwrap();
        let (buch, anbieter, nein) = (Kostenbuch::neu(tmp.path()), Nachgestellt::neu(), AtomicBool::new(false));
        let platz = || Cell::new(Some(buch.reserviere(Timestamp::now(), "x", "claude-sonnet-5-6", CENT, None).unwrap()));
        let (_erster, zweiter, gewartet) = (platz(), platz(), Cell::new(Duration::ZERO));
        let warte = |d: Duration| {
            assert_eq!(anbieter.gesendet.load(Ordering::SeqCst), 0);
            gewartet.set(gewartet.get() + d);
            if gewartet.get() == 3 * NACHFRAGE {
                zweiter.take().unwrap().frei().unwrap();
            }
        };
        fuehre_aus(&anbieter, &buch, &auftrag(), &rahmen(&nein, &warte)).unwrap();
        assert_eq!((gewartet.get(), anbieter.gesendet.load(Ordering::SeqCst)), (3 * NACHFRAGE, 1));

        // Wer nicht geduldig ist, bekommt gleich eine Absage.
        let _voll = platz();
        let e = fuehre_aus(&anbieter, &buch, &auftrag(), &Rahmen { geduldig: false, ..rahmen(&nein, &|_| panic!("wartet nicht")) });
        assert_eq!(e.unwrap_err(), Kifehler::LimitDerApp(Limitgrund::Gleichzeitig));

        // Auch beim Warten lässt sich abbrechen, ohne Kosten.
        let ja = AtomicBool::new(false);
        let e = fuehre_aus(&anbieter, &buch, &auftrag(), &rahmen(&ja, &|_| ja.store(true, Ordering::SeqCst)));
        assert_eq!(e.unwrap_err(), Kifehler::Abgebrochen { unterwegs: false });
        assert_eq!(anbieter.gesendet.load(Ordering::SeqCst), 1);
    }

    /// Eine Pause endet mit dem Abbruch, das Warten auf das Kostenbuch nicht.
    #[test]
    fn nach_dem_abbruch_wartet_nur_noch_das_kostenbuch() {
        let tmp = tempfile::tempdir().unwrap();
        let (buch, ja, pausen) = (Kostenbuch::neu(tmp.path()), AtomicBool::new(false), std::cell::RefCell::new(Vec::new()));
        let anbieter = Nachgestellt::mit_fehlern(vec![Kifehler::Ueberlastet { warten: None, nochmal: true }]);
        let warte = |d: Duration| {
            pausen.borrow_mut().push(d);
            ja.store(true, Ordering::SeqCst);
        };
        crate::ablage::scheitere_nach(Some(1));
        let e = fuehre_aus(&anbieter, &buch, &auftrag(), &rahmen(&ja, &warte)).unwrap_err();
        crate::ablage::scheitere_nach(None);
        assert_eq!(*pausen.borrow(), [TAKT, NACHFRAGE, NACHFRAGE, NACHFRAGE, NACHFRAGE]);
        assert_eq!(e.to_string(), "Abgebrochen, bevor Claude den Auftrag bearbeitet hat. Die Kosten ließen sich nicht festhalten, vorsichtshalber zählt der Höchstpreis.");
    }

    /// Bricht beim Zählen oder beim Senden ab, antwortet sonst mit einem
    /// anderen Modell.
    struct Stoerer<'a> {
        beim_zaehlen: bool,
        beim_senden: bool,
        abbruch: &'a AtomicBool,
    }

    impl Anbieter for Stoerer<'_> {
        fn modelle(&self) -> Result<Vec<String>, Kifehler> {
            Ok(Vec::new())
        }
        fn zaehle(&self, _: &Auftrag) -> Result<u64, Kifehler> {
            self.abbruch.store(self.beim_zaehlen, Ordering::SeqCst);
            Ok(30)
        }
        fn sende(&self, auftrag: &Auftrag, _: &AtomicBool) -> Result<Antwort, Kifehler> {
            assert!(!self.beim_zaehlen, "nach dem Abbruch wird nicht gesendet");
            if self.beim_senden {
                return Err(Kifehler::Abgebrochen { unterwegs: true });
            }
            Nachgestellt::neu().sende(auftrag, self.abbruch).map(|a| Antwort { modell: "ein-anderes".into(), ..a })
        }
    }

    #[test]
    fn abbruch_und_fremdes_modell_im_kostenbuch() {
        for (beim_zaehlen, beim_senden, hoechstpreis) in [(true, false, false), (false, true, true), (false, false, true)] {
            let tmp = tempfile::tempdir().unwrap();
            let (buch, abbruch) = (Kostenbuch::neu(tmp.path()), AtomicBool::new(false));
            let e = fuehre_aus(&Stoerer { beim_zaehlen, beim_senden, abbruch: &abbruch }, &buch, &auftrag(), &rahmen(&abbruch, &|_| {}));
            let u = buch.uebersicht_jetzt().unwrap();
            match e {
                Ok(e) => assert_eq!((e.kosten, u.verbraucht), (e.hoechstens, e.hoechstens)),
                Err(f) => assert_eq!(f, Kifehler::Abgebrochen { unterwegs: beim_senden }),
            }
            assert_eq!((u.verbraucht > 0, u.reserviert), (hoechstpreis, 0));
            assert!(u.verbraucht < DOLLAR);
        }
    }
}
