//! Sperren und Wechseln über den ganzen Weg, mit einer App ohne Fenster.
//! Wer eine Sperre zweimal nimmt, steht still. Deshalb hat jeder Weg hier
//! eine Zeitgrenze.

use super::*;
use kaiserreich_kern::datenordner::{Art, Datenort, Ortsart};
use kaiserreich_kern::krypto::Kosten;
use kaiserreich_kern::hauptmenue::Sitzung;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use tauri::Manager;
use tauri::test::{MockRuntime, mock_app};

const PASSWORT: &str = "Admin Passwort 1";
const GRENZE: Duration = Duration::from_secs(30);

/// Bricht ab, wenn `tu` nicht fertig wird. Der hängende Faden endet mit den
/// Tests.
fn mit_grenze(was: &str, tu: impl FnOnce() + Send + 'static) {
    let (fertig, warte) = mpsc::channel();
    let faden = std::thread::spawn(move || {
        tu();
        let _ = fertig.send(());
    });
    match warte.recv_timeout(GRENZE) {
        Err(mpsc::RecvTimeoutError::Timeout) => panic!("{was} steht still"),
        // Fertig oder gescheitert: Dann sagt der Faden selbst, woran.
        _ => faden.join().unwrap_or_else(|p| std::panic::resume_unwind(p)),
    }
}

fn ort(pfad: &Path) -> Datenort {
    Datenort { pfad: pfad.into(), art: Ortsart::Gewaehlt }
}

/// Eine geschützte Welt, die Spielleitung ist angemeldet, eine Sitzung offen.
fn angemeldete_app(pfad: &Path) -> tauri::App<MockRuntime> {
    let daten = Datenordner::neu(pfad);
    daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
    let (anmeldung, _) = daten.richte_schutz_ein_mit(PASSWORT, Kosten::PROBE, Kosten::PROBE).unwrap();
    daten.schliesse_auf(&anmeldung);
    let zustand = Zustand::neu(Default::default(), Some(ort(pfad)), true);
    *sperre(&zustand.anmeldung) = Some(anmeldung);
    let sitzung: Sitzung = serde_json::from_value(serde_json::json!({ "formatversion": 1 })).unwrap();
    *sperre(&zustand.haupt_sitzung) = Some(sitzung);
    let app = mock_app();
    assert!(app.manage(zustand));
    app
}

/// Jemand schreibt noch, während `tu` beginnt. Erst danach darf der Schlüssel weg.
fn waehrend_jemand_schreibt(zustand: &Zustand, tu: impl FnOnce()) {
    let (haelt, geschrieben) = (AtomicBool::new(false), AtomicBool::new(false));
    std::thread::scope(|s| {
        s.spawn(|| {
            let _schreiben = sperre(&zustand.schreibsperre);
            haelt.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(300));
            assert!(sperre(&zustand.anmeldung).is_some(), "die Anmeldung gilt bis zum Ende des Schreibens");
            geschrieben.store(true, Ordering::SeqCst);
        });
        while !haelt.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(5));
        }
        tu();
        assert!(geschrieben.load(Ordering::SeqCst));
    });
}

#[test]
fn sperren_steht_nicht_still() {
    mit_grenze("Sperren", || {
        let tmp = tempfile::tempdir().unwrap();
        let app = angemeldete_app(&tmp.path().join("Daten"));
        let zustand = app.state::<Zustand>();
        assert!(zustand.datenordner().is_ok());
        waehrend_jemand_schreibt(&zustand, || {
            let antwort = sperren(app.handle().clone(), app.state()).unwrap();
            assert!(antwort.gesperrt);
        });
        assert!(matches!(zustand.datenordner(), Err(Fehler::Gesperrt)));
        assert!(sperre(&zustand.haupt_sitzung).is_none(), "das Fenster beginnt frisch");
        // Danach lässt sich weiter speichern, und noch einmal sperren geht auch.
        zustand.aendere(|_| {}).unwrap();
        sperren(app.handle().clone(), app.state()).unwrap();
        // Nach der Anmeldung ist alles wieder da.
        let daten = zustand.datenordner_offen().unwrap();
        let anmeldung = daten.melde_an(PASSWORT, None, jetzt()).unwrap();
        daten.schliesse_auf(&anmeldung);
        *sperre(&zustand.anmeldung) = Some(anmeldung);
        assert_eq!(zustand.datenordner().unwrap().arbeitsbereiche().unwrap().len(), 1);
    });
}

#[test]
fn datenordner_wechseln_steht_nicht_still() {
    mit_grenze("Den Datenordner wechseln", || {
        // Der Weg merkt sich den Ort auch für Abstürze.
        let _allein = sperre(&crate::berichtbefehle::ABSTURZPROBE);
        let tmp = tempfile::tempdir().unwrap();
        let (alt, neu) = (tmp.path().join("Daten"), tmp.path().join("Neu"));
        let app = angemeldete_app(&alt);
        let zustand = app.state::<Zustand>();
        waehrend_jemand_schreibt(&zustand, || {
            crate::wechsle_datenort(app.handle(), &zustand, ort(&neu)).unwrap();
        });
        crate::berichtbefehle::merke_ort(None);
        assert_eq!(zustand.datenordner().unwrap().wurzel, neu);
        assert!(sperre(&zustand.anmeldung).is_none(), "die Anmeldung galt nur für den alten Ordner");
        zustand.aendere(|_| {}).unwrap();
        // Zurück im alten Ordner fragt die App nach dem Passwort.
        crate::wechsle_datenort(app.handle(), &zustand, ort(&alt)).unwrap();
        crate::berichtbefehle::merke_ort(None);
        assert!(matches!(zustand.datenordner(), Err(Fehler::Gesperrt)));
        zustand.aendere(|_| {}).unwrap();
    });
}
