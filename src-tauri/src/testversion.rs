//! Die Testversion von 0.5.0 (Schritt 1): eine eigene App neben der
//! gewöhnlichen, die nur an einer Kopie der Welt arbeitet.
//!
//! Drei Sperren schützen die echte Welt und die Spieler: Zugänge kommen
//! nicht mit in die Kopie (`kern/src/testwelt.rs`), Verbindungen führen
//! nur zu Claude (`verbindung.rs`, seit Schritt 2), und geschrieben wird nur im eigenen
//! Ordner (`kern/src/platte.rs`). Kopiert wird immer in einem frischen Start,
//! bevor eine Welt offen ist.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use kaiserreich_kern::datenordner::{Datenort, Ortsart, Umgebung, bestimme_datenort};
use kaiserreich_kern::testlaeufe::{Ausgang, Lauf as Testlauf, Laufbuch};
use kaiserreich_kern::testwelt::{ANFANG, Auftrag, Protokoll, TESTWELT, Testordner};
use kaiserreich_kern::{APP_VERSION, Fehler, platte};
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::{Zustand, melde};

/// Ob das hier die Testversion ist. Steht seit dem Bauen fest.
pub(crate) const AN: bool = cfg!(feature = "testversion");
/// Welcher Schritt von 0.5.0 gerade geprüft wird.
pub(crate) const SCHRITT: u32 = 2;

static ABBRUCH: AtomicBool = AtomicBool::new(false);
static LAEUFT: AtomicBool = AtomicBool::new(false);

fn ordner() -> Option<Testordner> {
    std::env::current_exe().ok()?.parent().map(Testordner::neu)
}

/// Das Allererste beim Start. Die Testversion sperrt sich in ihren Ordner
/// ein. Ein Zwischenstand von 0.5.0 ohne diese Sperre startet gar nicht, denn
/// er öffnete die echte Welt.
pub(crate) fn sperre_ein() {
    let gut = if AN { ordner().is_some_and(|o| platte::begrenze(&o.wurzel).is_ok()) } else { !APP_VERSION.contains("-test") };
    if !gut {
        eprintln!("Dieser Zwischenstand startet nur als Testversion in einem eigenen Ordner.");
        std::process::exit(1);
    }
}

/// Alles, was die App sonst beim Windows-Konto ablegt, liegt hier im Ordner
/// der Testversion. Die gemerkte Wahl der echten App spielt keine Rolle.
fn umgebung_in(t: &Testordner) -> Umgebung {
    Umgebung { vorgabe: Some(t.testwelt()), exe_ordner: None, merkdatei: Some(t.wurzel.join("Anmeldung").join("datenort.toml")), dokumente: None }
}

/// Die Testwelt, wenn sie vollständig ist und kein Auftrag wartet.
fn ort_in(t: &Testordner) -> Option<Datenort> {
    (t.auftrag().is_none() && t.herkunft(TESTWELT).is_some()).then(|| Datenort { pfad: t.testwelt(), art: Ortsart::Vorgabe })
}

/// Womit die App startet: in der Testversion mit der Testwelt, sonst wie immer.
pub(crate) fn umgebung_und_ort() -> (Umgebung, Option<Datenort>) {
    if AN {
        let t = ordner().expect("`sperre_ein` hat den Ordner schon gefunden");
        let _ = t.raeume_auf();
        // Was beim letzten Mal mitten im Lauf endete, bekommt seinen Vermerk.
        let _ = Laufbuch::neu(&t.wurzel).raeume_auf();
        let _ = crate::kibefehle::kostenbuch(&t).raeume_auf();
        return (umgebung_in(&t), ort_in(&t));
    }
    let umgebung = Umgebung::aus_system();
    let ort = bestimme_datenort(&umgebung).ok();
    (umgebung, ort)
}

/// Der Zwischenspeicher der Fenster liegt neben der Testwelt, nicht darin.
pub(crate) fn fensterdaten() -> Option<PathBuf> {
    AN.then(ordner).flatten().map(|t| t.wurzel.join("Fensterdaten"))
}

/// Wo die echte Welt liegt, nach der gemerkten Wahl der gewöhnlichen App.
fn echte_welt(system: &Umgebung) -> Option<PathBuf> {
    let ohne_vorgabe = Umgebung { vorgabe: None, exe_ordner: None, ..system.clone() };
    bestimme_datenort(&ohne_vorgabe).ok().map(|o| o.pfad).filter(|p| p.join("kaiserreich.toml").is_file())
}

#[derive(Serialize)]
pub(crate) struct Kopie {
    vom: String,
    dateien: usize,
    bytes: u64,
}

#[derive(Serialize)]
pub(crate) struct Teststand {
    schritt: u32,
    version: String,
    /// Der Ordner der Testversion, in den allein sie schreibt.
    ordner: String,
    /// Die echte Welt, aus der gelesen wird.
    quelle: Option<String>,
    auftrag: Option<Auftrag>,
    testwelt: Option<Kopie>,
    anfang: Option<Kopie>,
    /// Ob die Testwelt gerade offen ist.
    offen: bool,
}

fn stand_von(t: &Testordner, quelle: Option<PathBuf>, offen: bool) -> Teststand {
    let kopie = |name| t.herkunft(name).map(|h| Kopie { vom: h.vom.to_string(), dateien: h.dateien.len(), bytes: h.bytes() });
    Teststand {
        schritt: SCHRITT,
        version: APP_VERSION.into(),
        ordner: t.wurzel.display().to_string(),
        quelle: quelle.map(|q| q.display().to_string()),
        auftrag: t.auftrag(),
        testwelt: kopie(TESTWELT),
        anfang: kopie(ANFANG),
        offen,
    }
}

pub(crate) fn nur_hier() -> Result<Testordner, Fehler> {
    AN.then(ordner).flatten().ok_or_else(|| Fehler::Testwelt("Das gibt es nur in der Testversion.".into()))
}

/// Liefert nichts, wenn das die gewöhnliche App ist.
#[tauri::command]
pub(crate) fn testversion_stand(zustand: State<'_, Zustand>) -> Option<Teststand> {
    let t = nur_hier().ok()?;
    Some(stand_von(&t, echte_welt(&Umgebung::aus_system()), zustand.ort().is_some()))
}

/// Merkt vor, was beim nächsten Start mit der Testwelt geschieht, und startet
/// neu. Ohne Auftrag geht es mit der vorhandenen Testwelt weiter.
#[tauri::command]
pub(crate) fn testwelt_neustart(app: AppHandle, auftrag: Option<Auftrag>) -> Result<(), Fehler> {
    nur_hier()?.beauftrage(auftrag)?;
    let exe = std::env::current_exe().map_err(|e| Fehler::Testwelt(format!("Die App findet ihre eigene Datei nicht ({e}).")))?;
    crate::starte_neu(&app, &exe);
    Ok(())
}

#[derive(Clone, Serialize)]
struct Lauf {
    was: &'static str,
    fertig: u64,
    gesamt: u64,
}

/// Hält einen Lauf im Testprotokoll fest, vom Beginn bis zum Ausgang. Lässt
/// sich das Protokoll nicht schreiben, läuft er trotzdem.
pub(crate) fn mit_protokoll<T>(t: &Testordner, was: &str, tu: impl FnOnce() -> Result<(T, String), Fehler>) -> Result<T, Fehler> {
    let buch = Laufbuch::neu(&t.wurzel);
    let id = buch.beginne(SCHRITT, was).ok();
    let ergebnis = tu();
    let (ausgang, angaben) = match &ergebnis {
        Ok((_, angaben)) => (Ausgang::Fertig, angaben.clone()),
        Err(Fehler::Abgebrochen) => (Ausgang::Abgebrochen, String::new()),
        Err(f) => (Ausgang::Gescheitert, f.to_string()),
    };
    if let Some(id) = id {
        let _ = buch.beende(&id, ausgang, &angaben);
    }
    ergebnis.map(|(wert, _)| wert)
}

/// Führt den Auftrag aus und vermerkt, was er an den Dateien geändert hat.
fn fuehre_aus_mit_protokoll(t: &Testordner, quelle: Option<PathBuf>, auftrag: Auftrag, melde: &mut dyn FnMut(&'static str, u64, u64)) -> Result<(), Fehler> {
    let alt = t.herkunft(ANFANG);
    let was = match auftrag {
        Auftrag::Zuruecksetzen => "zuruecksetzen",
        Auftrag::Auffrischen if t.herkunft(TESTWELT).is_none() => "anlegen",
        Auftrag::Auffrischen => "auffrischen",
    };
    mit_protokoll(t, was, || {
        let abweichungen = if auftrag == Auftrag::Zuruecksetzen { t.abweichungen().ok() } else { None };
        fuehre_aus(t, quelle, auftrag, melde)?;
        let neu = t.herkunft(ANFANG);
        let angaben = match (auftrag, alt, neu) {
            (Auftrag::Zuruecksetzen, ..) => abweichungen.map(|n| format!("Geänderte Dateien zurückgeholt: {n}")).unwrap_or_default(),
            (_, Some(alt), Some(neu)) => {
                let (dazu, anders, weg) = neu.seit(&alt);
                format!("Dateien aus der echten Welt: {dazu} neu, {anders} geändert, {weg} entfernt")
            }
            (_, _, Some(neu)) => format!("{} Dateien kopiert", neu.dateien.len()),
            _ => String::new(),
        };
        Ok(((), angaben))
    })
}

fn fuehre_aus(t: &Testordner, quelle: Option<PathBuf>, auftrag: Auftrag, melde: &mut dyn FnMut(&'static str, u64, u64)) -> Result<(), Fehler> {
    let quelle = match (quelle, auftrag) {
        (Some(q), _) => q,
        (None, Auftrag::Zuruecksetzen) => PathBuf::new(),
        (None, Auftrag::Auffrischen) => return Err(Fehler::Testwelt("Die echte Welt wurde nicht gefunden. Öffne einmal die normale App und versuche es dann noch einmal.".into())),
    };
    t.fuehre_aus(auftrag, Path::new(&quelle), &ABBRUCH, melde)
}

/// Kopiert. Geht nur, solange keine Welt offen ist.
#[tauri::command]
pub(crate) async fn testwelt_ausfuehren(app: AppHandle, zustand: State<'_, Zustand>, auftrag: Auftrag) -> Result<(), Fehler> {
    let t = nur_hier()?;
    if zustand.ort().is_some() {
        return Err(Fehler::Testwelt("Die Testwelt ist gerade offen.".into()));
    }
    if LAEUFT.swap(true, Ordering::SeqCst) {
        return Err(Fehler::Testwelt("Es wird schon kopiert.".into()));
    }
    ABBRUCH.store(false, Ordering::Relaxed);
    let ergebnis = tauri::async_runtime::spawn_blocking(move || {
        // Tausende kleine Dateien sollen das Fenster nicht mit Meldungen fluten.
        let mut zuletzt = std::time::Instant::now();
        fuehre_aus_mit_protokoll(&t, echte_welt(&Umgebung::aus_system()), auftrag, &mut |was, fertig, gesamt| {
            if fertig == 0 || fertig == gesamt || zuletzt.elapsed().as_millis() > 100 {
                zuletzt = std::time::Instant::now();
                melde(&app, "testweltlauf", "app", Lauf { was, fertig, gesamt });
            }
        })
    })
    .await;
    LAEUFT.store(false, Ordering::SeqCst);
    ergebnis.unwrap_or_else(|e| Err(Fehler::Testwelt(format!("Das Kopieren ist abgestürzt ({e})."))))
}

#[tauri::command]
pub(crate) fn testwelt_abbrechen() {
    ABBRUCH.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub(crate) fn testprotokoll() -> Result<Protokoll, Fehler> {
    nur_hier()?.protokoll(SCHRITT)
}

#[tauri::command]
pub(crate) fn testprotokoll_speichern(protokoll: Protokoll) -> Result<(), Fehler> {
    nur_hier()?.speichere_protokoll(SCHRITT, &protokoll)
}

/// Was in diesem Schritt wirklich gelaufen ist, das Neueste zuerst.
#[tauri::command]
pub(crate) fn testlaeufe() -> Result<Vec<Testlauf>, Fehler> {
    Laufbuch::neu(&nur_hier()?.wurzel).laeufe(SCHRITT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaiserreich_kern::datenordner::{Art, Datenordner};
    use kaiserreich_kern::sicherung::standard_sicherungsordner;

    #[test]
    fn testwelt_ist_erst_offen_wenn_sie_ganz_ist() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        std::fs::create_dir_all(&t.wurzel).unwrap();
        Datenordner::neu(&echt).lege_arbeitsbereich_an("Probe", Art::Welt).unwrap();
        // So merkt sich die gewöhnliche App ihren Ordner.
        let merk = tmp.path().join("datenort.toml");
        kaiserreich_kern::datenordner::merke_datenort(&merk, &echt).unwrap();
        let system = Umgebung { vorgabe: Some("X:/egal".into()), exe_ordner: None, merkdatei: Some(merk), dokumente: None };
        assert_eq!(echte_welt(&system), Some(echt.clone()));

        assert_eq!(ort_in(&t), None);
        assert!(fuehre_aus_mit_protokoll(&t, None, Auftrag::Auffrischen, &mut |_, _, _| {}).is_err());
        ABBRUCH.store(true, Ordering::Relaxed);
        assert!(fuehre_aus_mit_protokoll(&t, echte_welt(&system), Auftrag::Auffrischen, &mut |_, _, _| {}).is_err());
        ABBRUCH.store(false, Ordering::Relaxed);
        fuehre_aus_mit_protokoll(&t, echte_welt(&system), Auftrag::Auffrischen, &mut |_, _, _| {}).unwrap();
        std::fs::write(echt.join("Probe/neu.md"), "neu").unwrap();
        fuehre_aus_mit_protokoll(&t, echte_welt(&system), Auftrag::Auffrischen, &mut |_, _, _| {}).unwrap();
        let laeufe: Vec<_> = Laufbuch::neu(&t.wurzel).laeufe(SCHRITT).unwrap().into_iter().rev().map(|l| (l.was, l.ausgang)).collect();
        let soll = [("anlegen", Ausgang::Gescheitert), ("anlegen", Ausgang::Abgebrochen), ("anlegen", Ausgang::Fertig), ("auffrischen", Ausgang::Fertig)];
        assert_eq!(laeufe, soll.map(|(w, a)| (w.to_string(), a)));
        assert_eq!(Laufbuch::neu(&t.wurzel).laeufe(SCHRITT).unwrap()[0].angaben, "Dateien aus der echten Welt: 1 neu, 0 geändert, 0 entfernt");
        let ort = ort_in(&t).unwrap();
        assert_eq!(ort.pfad, t.testwelt());

        // Sicherungen und Anmeldung der Testversion bleiben in ihrem Ordner.
        let u = umgebung_in(&t);
        assert!(standard_sicherungsordner(&u, &ort).starts_with(&t.wurzel));
        assert!(u.merkdatei.unwrap().starts_with(&t.wurzel));

        t.beauftrage(Some(Auftrag::Zuruecksetzen)).unwrap();
        assert_eq!(ort_in(&t), None, "mit Auftrag bleibt sie zu");
        let s = stand_von(&t, Some(echt), false);
        assert!(s.testwelt.is_some_and(|k| k.dateien > 0 && k.bytes > 0) && s.anfang.is_some());
        fuehre_aus(&t, None, Auftrag::Zuruecksetzen, &mut |_, _, _| {}).unwrap();
        assert!(ort_in(&t).is_some());
    }

    /// Nur mit dem Schalter `testversion`: Ein Server auf diesem PC zählt mit,
    /// ob ihn jemand erreicht. `npm run testversion` lässt diese Probe laufen.
    #[cfg(feature = "testversion")]
    #[test]
    fn nichts_geht_hinaus() {
        use std::net::TcpListener;
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        server.set_nonblocking(true).unwrap();
        let adresse = format!("http://{}", server.local_addr().unwrap());

        // GitHub, also Suche und Download von Updates.
        use kaiserreich_kern::update::Quelle;
        let github = crate::netz::Github::neu(&crate::netz::Adressen { neueste: format!("{adresse}/latest"), dateien: format!("{adresse}/"), probe: true });
        assert!(github.neueste().is_err());
        assert!(github.lade(&format!("{adresse}/x.exe"), &mut Vec::new(), &mut |_| true).is_err());

        // Der Server der Spieler, des Geräteabgleichs und der Live-Folge.
        let fern = crate::fernkonten::Fern::probe(&adresse, APP_VERSION);
        for (art, pfad) in [("GET", "/geraete/salz"), ("POST", "/geraete/kasten"), ("GET", "/stand"), ("POST", "/feedback")] {
            assert!(fern.rufe_offen(art, pfad, None).is_err(), "{pfad}");
        }

        // Auch ein von Hand hineinkopierter Zugang hilft nicht.
        assert!(crate::dienstbefehle::probe_verbindung(&adresse).is_err());
        assert!(crate::dienstbefehle::probe_verbindung("https://localhost").unwrap_err().to_string().contains("verbindet sich nur mit Claude"));
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(server.accept().is_err(), "niemand hat angeklopft");
    }
}
