//! Die Seite „KI: Zugang und Kosten“ (0.5.0, Schritt 2). Alles hier gibt es
//! nur für die angemeldete Spielleitung, in der gewöhnlichen App außerdem nur
//! in einer geschützten Welt mit Server und wenn die KI eingeschaltet ist.
//!
//! Der Schlüssel liegt am Ort aus `kiplatz.rs`, von Windows verschlossen.
//! Zurück an die Oberfläche geht er nie, nur seine letzten vier Zeichen.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use kaiserreich_kern::fehlerbericht::ohne_inhalt;
use kaiserreich_kern::ki::ablauf::{Rahmen, fuehre_aus};
use kaiserreich_kern::ki::kosten::{HOECHSTES_AUFTRAGSLIMIT, Limits, Uebersicht};
use kaiserreich_kern::ki::ordner::Kiordner;
use kaiserreich_kern::ki::preise::{self, Betrag, CENT, MODELLE, in_dollar};
use kaiserreich_kern::ki::probe::{Probezeile, probelauf};
use kaiserreich_kern::ki::{Anbieter, Ende, Kifehler, Schluessel, TESTFRAGE, profile, testfrage};
use kaiserreich_kern::{Fehler, platte};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::geraet::system;
use crate::kiverbindung::Claude;
use crate::kiplatz::{self, Fassung, Kiplatz, Schalterstand, abgewiesen};
use crate::testversion::mit_protokoll;
use crate::{Zustand, melde};

/// Bindet das Verschlossene an diesen Zweck.
const ZWECK: &[u8] = b"Kaiserreich/ki-schluessel";

const OHNE_ZAEHLER: &str = "Aufträge lassen sich gerade nicht senden: Der gemeinsame Kostenzähler auf deinem Server ist nicht angeschlossen. Es wird nichts gesendet.";

/// Warum hier nichts gesendet wird. Die gewöhnliche App sendet nur, wenn der
/// Server jeden Auftrag mitzählt. Dass er es wirklich tut, prüft der Kern
/// (`ablauf.rs`) bei jedem Auftrag noch einmal.
pub(crate) fn sendesperre(ort: &Kiplatz) -> Option<&'static str> {
    (ort.test().is_none() && ort.zaehler().is_none()).then_some(OHNE_ZAEHLER)
}

/// Die einzige Stelle, an der eine Verbindung entsteht, über die etwas
/// Bezahltes geht. Ein Test wacht darüber.
pub(crate) fn zum_senden(ort: &Kiplatz) -> Result<Claude, Fehler> {
    match sendesperre(ort) {
        Some(grund) => Err(abgewiesen(grund)),
        None => Ok(Claude::neu(hole_schluessel(&ort.schluesseldatei())?)),
    }
}

fn lege_schluessel_ab(datei: &Path, schluessel: &Schluessel) -> Result<(), Fehler> {
    let geht_nicht = |grund: String| abgewiesen(format!("Der Schlüssel wurde nicht gespeichert: {grund}"));
    let verschlossen = system::verschliesse(ZWECK, schluessel.klartext().as_bytes()).ok_or_else(|| geht_nicht("Windows konnte ihn nicht verschließen.".into()))?;
    if let Some(ordner) = datei.parent() {
        platte::create_dir_all(ordner).map_err(|e| geht_nicht(e.to_string()))?;
    }
    platte::write(datei, verschlossen).map_err(|e| geht_nicht(e.to_string()))
}

/// Der gespeicherte Schlüssel. Eine Datei, die dieses Windows-Konto nicht
/// öffnen kann, gilt als keiner.
pub(crate) fn hole_schluessel(datei: &Path) -> Result<Schluessel, Kifehler> {
    let mut klar = std::fs::read(datei).ok().and_then(|v| system::oeffne(ZWECK, &v)).ok_or(Kifehler::KeinSchluessel)?;
    let schluessel = std::str::from_utf8(&klar).ok().and_then(|s| Schluessel::neu(s).ok());
    klar.fill(0);
    schluessel.ok_or(Kifehler::KeinSchluessel)
}

#[derive(Serialize)]
pub(crate) struct Modell {
    id: &'static str,
    name: &'static str,
    /// Dollar je Million Token, zum Anzeigen.
    eingabe: String,
    ausgabe: String,
}

#[derive(Serialize)]
pub(crate) struct Kistand {
    /// Warum sich gerade nichts senden lässt, siehe [`sendesperre`].
    gesperrt: Option<&'static str>,
    /// Die letzten vier Zeichen, wenn einer da ist.
    schluessel: Option<String>,
    /// Es liegt einer da, aber Windows öffnet ihn hier nicht.
    unlesbar: bool,
    modelle: Vec<Modell>,
    preisstand: &'static str,
    testfrage: &'static str,
    kosten: Uebersicht,
    /// Kennung und Name der Profile. Das Kostenbuch nennt nur die Kennung.
    profile: BTreeMap<String, String>,
    hoechstes_monatslimit: u64,
    hoechstes_auftragslimit: u64,
}

/// Lassen sich eigene Profile gerade nicht lesen, bleiben die mitgelieferten.
fn profilnamen(zustand: &Zustand) -> BTreeMap<String, String> {
    let eigene = zustand.datenordner().and_then(|d| profile::alle(Some(&Kiordner::neu(&d)?)));
    let alle = eigene.or_else(|_| profile::alle(None)).unwrap_or_default();
    alle.profile.into_iter().map(|p| (p.id, p.name)).collect()
}

fn stand_von(zustand: &Zustand, ort: &Kiplatz) -> Result<Kistand, Fehler> {
    let datei = ort.schluesseldatei();
    let buch = ort.kostenbuch();
    let schluessel = hole_schluessel(&datei).ok().map(|s| s.ende().to_owned());
    let je_million = |b: u64| in_dollar(b * 1_000_000);
    Ok(Kistand {
        gesperrt: sendesperre(ort),
        unlesbar: schluessel.is_none() && datei.exists(),
        schluessel,
        modelle: MODELLE.iter().filter_map(|(id, name)| preise::preis(id, 0).map(|p| Modell { id, name, eingabe: je_million(p.eingabe), ausgabe: je_million(p.ausgabe) })).collect(),
        preisstand: preise::STAND,
        testfrage: TESTFRAGE,
        kosten: buch.uebersicht_jetzt().map_err(Kifehler::from)?,
        profile: profilnamen(zustand),
        hoechstes_monatslimit: buch.hoechstes_monatslimit(),
        hoechstes_auftragslimit: HOECHSTES_AUFTRAGSLIMIT,
    })
}

/// Nur mit offener Welt und nur für die Spielleitung, siehe
/// [`kiplatz::pruefe`]. Zusätzlich sperrt `rollen` diese Befehle für Spieler.
pub(crate) fn darf(zustand: &Zustand) -> Result<Kiplatz, Fehler> {
    kiplatz::pruefe(zustand, Fassung::hier()?)
}

/// Ob es den Schalter hier gibt und wie er steht.
#[tauri::command]
pub(crate) fn ki_schalter(zustand: State<'_, Zustand>) -> Result<Schalterstand, Fehler> {
    Ok(kiplatz::schalterstand(&zustand, Fassung::hier()?))
}

#[tauri::command]
pub(crate) fn ki_einschalten(app: AppHandle, zustand: State<'_, Zustand>, an: bool) -> Result<Schalterstand, Fehler> {
    let stand = kiplatz::schalte(&zustand, Fassung::hier()?, an)?;
    melde(&app, "kischalter", "app", ());
    Ok(stand)
}

#[tauri::command]
pub(crate) fn ki_stand(zustand: State<'_, Zustand>) -> Result<Kistand, Fehler> {
    ohne_inhalt(|| stand_von(&zustand, &darf(&zustand)?))
}

#[tauri::command]
pub(crate) fn ki_schluessel_speichern(zustand: State<'_, Zustand>, schluessel: String) -> Result<Kistand, Fehler> {
    ohne_inhalt(|| {
        let ort = darf(&zustand)?;
        let neu = Schluessel::neu(&schluessel).map_err(abgewiesen);
        let mut eingabe = schluessel.into_bytes();
        eingabe.fill(0);
        lege_schluessel_ab(&ort.schluesseldatei(), &neu?)?;
        stand_von(&zustand, &ort)
    })
}

/// Geht auch, wenn die KI hier schon ausgeschaltet ist. Gibt es sie gar nicht
/// mehr, kommt kein Stand zurück.
#[tauri::command]
pub(crate) fn ki_schluessel_entfernen(zustand: State<'_, Zustand>) -> Result<Option<Kistand>, Fehler> {
    ohne_inhalt(|| {
        let fassung = Fassung::hier()?;
        let Ok(ort) = kiplatz::zugang(&zustand, fassung.clone()) else {
            entferne_schluessel(&kiplatz::zum_entfernen(&zustand, &fassung)?)?;
            return Ok(None);
        };
        entferne_schluessel(&ort.schluesseldatei())?;
        stand_von(&zustand, &ort).map(Some)
    })
}

fn entferne_schluessel(datei: &Path) -> Result<(), Fehler> {
    if datei.exists() {
        platte::remove_file(datei).map_err(|e| abgewiesen(format!("Der Schlüssel ließ sich nicht entfernen ({e}).")))?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn ki_limits_setzen(zustand: State<'_, Zustand>, limits: Limits) -> Result<Kistand, Fehler> {
    ohne_inhalt(|| {
        let ort = darf(&zustand)?;
        ort.kostenbuch().setze_limits(limits).map_err(Kifehler::from)?;
        stand_von(&zustand, &ort)
    })
}

/// Stürzt es ab, steht nur die Stelle im Fehlerbericht und hier ein fester
/// Text: Der des Absturzes könnte zitieren, woran gerade gearbeitet wurde.
pub(crate) async fn im_hintergrund<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&Kiplatz) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    let lauf = tauri::async_runtime::spawn_blocking(move || ohne_inhalt(|| tu(&darf(&app.state::<Zustand>())?)));
    lauf.await.unwrap_or_else(|_| Err(abgewiesen("Der Auftrag ist abgestürzt. Die Stelle steht im Fehlerbericht.")))
}

#[derive(Serialize)]
pub(crate) struct Verbindung {
    /// Welche der drei Modelle der Schlüssel nutzen darf.
    modelle: Vec<&'static str>,
    fehlen: Vec<&'static str>,
}

/// Fragt nur nach der Liste der Modelle. Das kostet nichts.
#[tauri::command]
pub(crate) async fn ki_verbindung_pruefen(app: AppHandle) -> Result<Verbindung, Fehler> {
    im_hintergrund(app, |ort| {
        mit_protokoll(ort.test(), "verbindung", || {
            let da = Claude::neu(hole_schluessel(&ort.schluesseldatei())?).modelle()?;
            let (modelle, fehlen): (Vec<_>, Vec<_>) = MODELLE.iter().partition(|(id, _)| da.iter().any(|d| d == id));
            let namen = |l: Vec<&(&'static str, &'static str)>| l.into_iter().map(|m| m.1).collect::<Vec<_>>();
            let v = Verbindung { modelle: namen(modelle), fehlen: namen(fehlen) };
            let angaben = format!("Nutzbar: {}", if v.modelle.is_empty() { "keines".into() } else { v.modelle.join(", ") });
            Ok((v, angaben))
        })
    })
    .await
}

#[derive(Serialize)]
pub(crate) struct Testantwort {
    text: String,
    ende: Ende,
    /// Welches Modell geantwortet hat, nicht das gerade ausgewählte.
    modell: String,
    kosten: u64,
    hoechstens: u64,
}

/// Mehr darf die Testfrage nicht kosten, auch wenn Claude ihren Text anders
/// zählt als gedacht.
const PREIS_DER_TESTFRAGE: Betrag = CENT;

fn stelle_testfrage(ort: &Kiplatz, anbieter: &dyn Anbieter, modell: &str) -> Result<Testantwort, Fehler> {
    let auftrag = testfrage(modell).ok_or_else(|| Kifehler::ModellUnbekannt(modell.into()))?;
    let rahmen = Rahmen { zweck: "Testfrage", zugesagt: Some(PREIS_DER_TESTFRAGE), deckel: None, geduldig: false, abbruch: &AtomicBool::new(false), warte: &std::thread::sleep };
    let e = fuehre_aus(anbieter, &ort.kostenbuch(), &auftrag, &rahmen)?;
    Ok(Testantwort { text: e.antwort.text, ende: e.antwort.ende, modell: e.antwort.modell, kosten: e.kosten, hoechstens: e.hoechstens })
}

/// Sendet die feste Testfrage. Etwas anderes nimmt der Befehl nicht an.
#[tauri::command]
pub(crate) async fn ki_testfrage(app: AppHandle, modell: String) -> Result<Testantwort, Fehler> {
    im_hintergrund(app, move |ort| {
        mit_protokoll(ort.test(), "testfrage", || {
            let claude = zum_senden(ort)?;
            let a = stelle_testfrage(ort, &claude, &modell)?;
            let name = MODELLE.iter().find(|m| m.0 == a.modell).map_or(a.modell.as_str(), |m| m.1);
            let angaben = format!("{name}, {}", in_dollar(a.kosten));
            Ok((a, angaben))
        })
    })
    .await
}

/// Der nachgestellte Anbieter spielt alles einmal durch. Nur in der Testversion.
#[tauri::command]
pub(crate) async fn ki_probelauf(app: AppHandle) -> Result<Vec<Probezeile>, Fehler> {
    im_hintergrund(app, |ort| {
        let t = ort.nur_im_test()?;
        mit_protokoll(t, "probelauf", || {
            let zeilen = probelauf(&t.wurzel.join("KI-Probelauf"))?;
            let angaben = format!("{} von {} wie erwartet", zeilen.iter().filter(|z| z.gut).count(), zeilen.len());
            Ok((zeilen, angaben))
        })
    })
    .await
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::kiverbindung::tests::erfunden;
    use kaiserreich_kern::ki::Antwort;
    use kaiserreich_kern::ki::probe::Nachgestellt;
    use kaiserreich_kern::datenordner::{Art, Datenordner};
    use kaiserreich_kern::testlaeufe::{Ausgang, Laufbuch};
    use kaiserreich_kern::testwelt::{Auftrag, Testordner};
    use std::path::PathBuf;

    /// Legt einen erfundenen Schlüssel an den Ort und nennt ihn.
    #[cfg(all(windows, not(feature = "testversion")))]
    pub(crate) fn lege_erfundenen_ab(ort: &Kiplatz) -> String {
        lege_schluessel_ab(&ort.schluesseldatei(), &Schluessel::neu(&erfunden()).unwrap()).unwrap();
        assert_eq!(hole_schluessel(&ort.schluesseldatei()).unwrap().klartext(), erfunden());
        erfunden()
    }

    fn dateien(ordner: &Path) -> Vec<PathBuf> {
        let mut alle = Vec::new();
        for e in std::fs::read_dir(ordner).unwrap().flatten() {
            if e.path().is_dir() { alle.extend(dateien(&e.path())) } else { alle.push(e.path()) }
        }
        alle
    }

    /// Als gewöhnlicher Text und so, wie Windows Text oft ablegt.
    fn enthaelt(datei: &Path, wort: &str) -> bool {
        let inhalt = std::fs::read(datei).unwrap();
        let breit: Vec<u8> = wort.encode_utf16().flat_map(u16::to_le_bytes).collect();
        [wort.as_bytes(), &breit].iter().any(|w| inhalt.windows(w.len()).any(|f| f == *w))
    }

    #[cfg(windows)]
    #[test]
    fn der_schluessel_liegt_verschlossen_neben_der_testwelt() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        std::fs::create_dir_all(&t.wurzel).unwrap();
        Datenordner::neu(&echt).lege_arbeitsbereich_an("Probe", Art::Welt).unwrap();
        let nie = AtomicBool::new(false);
        t.fuehre_aus(Auftrag::Auffrischen, &echt, &nie, &mut |_, _, _| {}).unwrap();

        let ort = Kiplatz::der_testversion(t.clone());
        let datei = ort.schluesseldatei();
        assert_eq!(datei, t.wurzel.join("Anmeldung").join("ki-schluessel.bin"), "wo ihn auch die vorige Testversion hat");
        assert!(matches!(hole_schluessel(&datei), Err(Kifehler::KeinSchluessel)));
        lege_schluessel_ab(&datei, &Schluessel::neu(&erfunden()).unwrap()).unwrap();
        // Alles, was dabei auf die Platte kommt: Kosten, Protokolle, Stand.
        let laeuft = mit_protokoll(&t, "testfrage", || stelle_testfrage(&ort, &Nachgestellt::neu(), MODELLE[0].0).map(|a| (a, String::new())));
        assert_eq!(laeuft.unwrap().ende, Ende::Fertig);
        let scheitert = mit_protokoll(&t, "testfrage", || stelle_testfrage(&ort, &Nachgestellt::mit_fehlern(vec![Kifehler::SchluesselUngueltig]), MODELLE[0].0).map(|a| (a, String::new())));
        assert!(scheitert.is_err());
        // Ohne Datenordner, damit nichts Eigenes hineinspielt.
        let ohne = Zustand::neu(Default::default(), None, false);
        let stand = serde_json::to_string(&stand_von(&ohne, &ort).unwrap()).unwrap();
        assert!(stand.contains("\"WXYZ\"") && !stand.contains("sk-ant"));
        let namen = stand_von(&ohne, &ort).unwrap().profile;
        assert_eq!((namen.len(), namen["entwicklungsassistent"].as_str()), (4, "Entwicklungsassistent"), "für die Liste der Kosten");
        for ordner in [t.testwelt(), t.wurzel.join("Anfang")] {
            assert!(!datei.starts_with(&ordner), "Sicherung, Abgleich und Export lesen nur die Testwelt");
        }
        for d in dateien(tmp.path()) {
            assert!(!enthaelt(&d, "sk-ant-") && !enthaelt(&d, &erfunden()[20..40]), "{}", d.display());
        }

        // Beides überlebt er, und das Kostenbuch auch.
        let ausgegeben = |ort: &Kiplatz| stand_von(&ohne, ort).unwrap().kosten.verbraucht;
        let vorher = ausgegeben(&ort);
        assert!(vorher > 0);
        for auftrag in [Auftrag::Zuruecksetzen, Auftrag::Auffrischen] {
            t.fuehre_aus(auftrag, &echt, &nie, &mut |_, _, _| {}).unwrap();
            assert_eq!(hole_schluessel(&datei).unwrap().klartext(), erfunden());
            assert_eq!(ausgegeben(&ort), vorher);
        }

        // Für einen anderen Zweck öffnet Windows ihn nicht.
        assert!(system::oeffne(b"etwas anderes", &std::fs::read(&datei).unwrap()).is_none());
        std::fs::write(&datei, b"fremd").unwrap();
        assert!(stand_von(&ohne, &ort).unwrap().unlesbar);
        entferne_schluessel(&datei).unwrap();
        assert!(!datei.exists() && stand_von(&ohne, &ort).unwrap().schluessel.is_none());
        entferne_schluessel(&datei).unwrap();
    }

    #[test]
    fn die_testantwort_nennt_wer_geantwortet_hat() {
        let tmp = tempfile::tempdir().unwrap();
        let antwort = Antwort { text: "Zwölf.".into(), ende: Ende::Fertig, modell: "claude-haiku-5-5".into(), grund: None, verbrauch: Default::default() };
        let a = stelle_testfrage(&Kiplatz::der_testversion(Testordner::neu(tmp.path())), &Nachgestellt::mit_antworten(vec![antwort]), "claude-sonnet-5-6").unwrap();
        assert_eq!((a.modell.as_str(), a.text.as_str()), ("claude-haiku-5-5", "Zwölf."));
        assert_eq!(a.kosten, a.hoechstens, "ein fremder Preis ist ungewiss");
    }

    #[test]
    fn das_protokoll_nennt_grund_und_limit() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Testordner::neu(tmp.path());
        let ort = Kiplatz::der_testversion(t.clone());
        ort.kostenbuch().setze_limits(Limits { monat: 1000, auftrag: HOECHSTES_AUFTRAGSLIMIT }).unwrap();
        let e = mit_protokoll(&t, "testfrage", || stelle_testfrage(&ort, &Nachgestellt::neu(), MODELLE[0].0).map(|a| (a, String::new())));
        assert!(matches!(e, Err(Fehler::Ki(Kifehler::LimitDerApp(_)))));
        let l = &Laufbuch::neu(&t.wurzel).laeufe(crate::testversion::SCHRITT).unwrap()[0];
        assert_eq!((l.was.as_str(), l.ausgang), ("testfrage", Ausgang::Gescheitert));
        assert!(l.angaben.contains("Monatslimit"), "{}", l.angaben);
    }
}
