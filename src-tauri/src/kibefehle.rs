//! Die Seite „KI: Zugang und Kosten“ (0.5.0, Schritt 2). Alles hier gibt es
//! nur in der Testversion und nur für die angemeldete Spielleitung.
//!
//! Der Schlüssel liegt neben der Testwelt in `Anmeldung/ki-schluessel.bin`,
//! von Windows verschlossen. Zurück an die Oberfläche geht er nie, nur seine
//! letzten vier Zeichen.

use std::path::{Path, PathBuf};

use kaiserreich_kern::ki::ablauf::fuehre_aus;
use kaiserreich_kern::ki::kosten::{HOECHSTES_AUFTRAGSLIMIT, HOECHSTES_MONATSLIMIT, Kostenbuch, Limits, Uebersicht};
use kaiserreich_kern::ki::preise::{self, MODELLE, in_dollar};
use kaiserreich_kern::ki::probe::{Probezeile, probelauf};
use kaiserreich_kern::ki::{Anbieter, Ende, Kifehler, Schluessel, TESTFRAGE, testfrage};
use kaiserreich_kern::testwelt::Testordner;
use kaiserreich_kern::{Fehler, platte};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::geraet::system;
use crate::kiverbindung::Claude;
use crate::testversion::{mit_protokoll, nur_hier};
use crate::{Zustand, dienstbefehle};

/// Bindet das Verschlossene an diesen Zweck.
const ZWECK: &[u8] = b"Kaiserreich/ki-schluessel";

fn schluesseldatei(t: &Testordner) -> PathBuf {
    t.wurzel.join("Anmeldung").join("ki-schluessel.bin")
}

pub(crate) fn kostenbuch(t: &Testordner) -> Kostenbuch {
    Kostenbuch::neu(&t.wurzel.join("KI-Kosten"))
}

fn lege_schluessel_ab(datei: &Path, schluessel: &Schluessel) -> Result<(), Fehler> {
    let geht_nicht = |grund: String| Fehler::Testwelt(format!("Der Schlüssel wurde nicht gespeichert: {grund}"));
    let verschlossen = system::verschliesse(ZWECK, schluessel.klartext().as_bytes()).ok_or_else(|| geht_nicht("Windows konnte ihn nicht verschließen.".into()))?;
    if let Some(ordner) = datei.parent() {
        platte::create_dir_all(ordner).map_err(|e| geht_nicht(e.to_string()))?;
    }
    platte::write(datei, verschlossen).map_err(|e| geht_nicht(e.to_string()))
}

/// Der gespeicherte Schlüssel. Eine Datei, die dieses Windows-Konto nicht
/// öffnen kann, gilt als keiner.
fn hole_schluessel(datei: &Path) -> Result<Schluessel, Kifehler> {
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
    /// Die letzten vier Zeichen, wenn einer da ist.
    schluessel: Option<String>,
    /// Es liegt einer da, aber Windows öffnet ihn hier nicht.
    unlesbar: bool,
    modelle: Vec<Modell>,
    preisstand: &'static str,
    testfrage: &'static str,
    kosten: Uebersicht,
    hoechstes_monatslimit: u64,
    hoechstes_auftragslimit: u64,
}

fn stand_von(t: &Testordner) -> Result<Kistand, Fehler> {
    let datei = schluesseldatei(t);
    let schluessel = hole_schluessel(&datei).ok().map(|s| s.ende().to_owned());
    let je_million = |b: u64| in_dollar(b * 1_000_000);
    Ok(Kistand {
        unlesbar: schluessel.is_none() && datei.exists(),
        schluessel,
        modelle: MODELLE.iter().filter_map(|(id, name)| preise::preis(id, 0).map(|p| Modell { id, name, eingabe: je_million(p.eingabe), ausgabe: je_million(p.ausgabe) })).collect(),
        preisstand: preise::STAND,
        testfrage: TESTFRAGE,
        kosten: kostenbuch(t).uebersicht_jetzt().map_err(Kifehler::from)?,
        hoechstes_monatslimit: HOECHSTES_MONATSLIMIT,
        hoechstes_auftragslimit: HOECHSTES_AUFTRAGSLIMIT,
    })
}

/// Nur in der Testversion, nur mit offener Welt, nur für die Spielleitung.
/// Zusätzlich sperrt `rollen` diese Befehle für Spieler.
fn darf(zustand: &Zustand) -> Result<Testordner, Fehler> {
    let t = nur_hier()?;
    dienstbefehle::als_spielleitung(zustand)?;
    Ok(t)
}

#[tauri::command]
pub(crate) fn ki_stand(zustand: State<'_, Zustand>) -> Result<Kistand, Fehler> {
    stand_von(&darf(&zustand)?)
}

#[tauri::command]
pub(crate) fn ki_schluessel_speichern(zustand: State<'_, Zustand>, schluessel: String) -> Result<Kistand, Fehler> {
    let t = darf(&zustand)?;
    let neu = Schluessel::neu(&schluessel).map_err(|grund| Fehler::Testwelt(grund.into()));
    let mut eingabe = schluessel.into_bytes();
    eingabe.fill(0);
    lege_schluessel_ab(&schluesseldatei(&t), &neu?)?;
    stand_von(&t)
}

#[tauri::command]
pub(crate) fn ki_schluessel_entfernen(zustand: State<'_, Zustand>) -> Result<Kistand, Fehler> {
    let t = darf(&zustand)?;
    entferne_schluessel(&schluesseldatei(&t))?;
    stand_von(&t)
}

fn entferne_schluessel(datei: &Path) -> Result<(), Fehler> {
    if datei.exists() {
        platte::remove_file(datei).map_err(|e| Fehler::Testwelt(format!("Der Schlüssel ließ sich nicht entfernen ({e}).")))?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn ki_limits_setzen(zustand: State<'_, Zustand>, limits: Limits) -> Result<Kistand, Fehler> {
    let t = darf(&zustand)?;
    kostenbuch(&t).setze_limits(limits).map_err(Kifehler::from)?;
    stand_von(&t)
}

async fn im_hintergrund<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&Testordner) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    tauri::async_runtime::spawn_blocking(move || tu(&darf(&app.state::<Zustand>())?)).await.unwrap_or_else(|e| Err(Fehler::Testwelt(format!("Der Auftrag ist abgestürzt ({e})."))))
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
    im_hintergrund(app, |t| {
        mit_protokoll(t, "verbindung", || {
            let da = Claude::neu(hole_schluessel(&schluesseldatei(t))?).modelle()?;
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
    kosten: u64,
    hoechstens: u64,
}

fn stelle_testfrage(t: &Testordner, anbieter: &dyn Anbieter, modell: &str) -> Result<Testantwort, Fehler> {
    let auftrag = testfrage(modell).ok_or_else(|| Kifehler::ModellUnbekannt(modell.into()))?;
    let e = fuehre_aus(anbieter, &kostenbuch(t), "Testfrage", &auftrag, &std::thread::sleep)?;
    Ok(Testantwort { text: e.antwort.text, ende: e.antwort.ende, kosten: e.kosten, hoechstens: e.hoechstens })
}

/// Sendet die feste Testfrage. Etwas anderes nimmt der Befehl nicht an.
#[tauri::command]
pub(crate) async fn ki_testfrage(app: AppHandle, modell: String) -> Result<Testantwort, Fehler> {
    im_hintergrund(app, move |t| {
        mit_protokoll(t, "testfrage", || {
            let claude = Claude::neu(hole_schluessel(&schluesseldatei(t))?);
            let a = stelle_testfrage(t, &claude, &modell)?;
            let name = MODELLE.iter().find(|m| m.0 == modell).map_or(modell.as_str(), |m| m.1);
            let angaben = format!("{name}, {}", in_dollar(a.kosten));
            Ok((a, angaben))
        })
    })
    .await
}

/// Der nachgestellte Anbieter spielt alles einmal durch.
#[tauri::command]
pub(crate) async fn ki_probelauf(app: AppHandle) -> Result<Vec<Probezeile>, Fehler> {
    im_hintergrund(app, |t| {
        mit_protokoll(t, "probelauf", || {
            let zeilen = probelauf(&t.wurzel.join("KI-Probelauf"))?;
            let angaben = format!("{} von {} wie erwartet", zeilen.iter().filter(|z| z.gut).count(), zeilen.len());
            Ok((zeilen, angaben))
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kiverbindung::tests::erfunden;
    use kaiserreich_kern::ki::probe::Nachgestellt;
    use kaiserreich_kern::datenordner::{Art, Datenordner};
    use kaiserreich_kern::testlaeufe::{Ausgang, Laufbuch};
    use kaiserreich_kern::testwelt::Auftrag;
    use std::sync::atomic::AtomicBool;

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

        let datei = schluesseldatei(&t);
        assert!(matches!(hole_schluessel(&datei), Err(Kifehler::KeinSchluessel)));
        lege_schluessel_ab(&datei, &Schluessel::neu(&erfunden()).unwrap()).unwrap();
        // Alles, was dabei auf die Platte kommt: Kosten, Protokolle, Stand.
        let laeuft = mit_protokoll(&t, "testfrage", || stelle_testfrage(&t, &Nachgestellt::neu(), MODELLE[0].0).map(|a| (a, String::new())));
        assert_eq!(laeuft.unwrap().ende, Ende::Fertig);
        let scheitert = mit_protokoll(&t, "testfrage", || stelle_testfrage(&t, &Nachgestellt::mit_fehlern(vec![Kifehler::SchluesselUngueltig]), MODELLE[0].0).map(|a| (a, String::new())));
        assert!(scheitert.is_err());
        let stand = serde_json::to_string(&stand_von(&t).unwrap()).unwrap();
        assert!(stand.contains("\"WXYZ\"") && !stand.contains("sk-ant"));
        for ordner in [t.testwelt(), t.wurzel.join("Anfang")] {
            assert!(!datei.starts_with(&ordner), "Sicherung, Abgleich und Export lesen nur die Testwelt");
        }
        for d in dateien(tmp.path()) {
            assert!(!enthaelt(&d, "sk-ant-") && !enthaelt(&d, &erfunden()[20..40]), "{}", d.display());
        }

        // Beides überlebt er, und das Kostenbuch auch.
        let ausgegeben = |t: &Testordner| stand_von(t).unwrap().kosten.verbraucht;
        let vorher = ausgegeben(&t);
        assert!(vorher > 0);
        for auftrag in [Auftrag::Zuruecksetzen, Auftrag::Auffrischen] {
            t.fuehre_aus(auftrag, &echt, &nie, &mut |_, _, _| {}).unwrap();
            assert_eq!(hole_schluessel(&datei).unwrap().klartext(), erfunden());
            assert_eq!(ausgegeben(&t), vorher);
        }

        // Für einen anderen Zweck öffnet Windows ihn nicht.
        assert!(system::oeffne(b"etwas anderes", &std::fs::read(&datei).unwrap()).is_none());
        std::fs::write(&datei, b"fremd").unwrap();
        assert!(stand_von(&t).unwrap().unlesbar);
        entferne_schluessel(&datei).unwrap();
        assert!(!datei.exists() && stand_von(&t).unwrap().schluessel.is_none());
        entferne_schluessel(&datei).unwrap();
    }

    #[test]
    fn das_protokoll_nennt_grund_und_limit() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Testordner::neu(tmp.path());
        kostenbuch(&t).setze_limits(Limits { monat: 1000, auftrag: HOECHSTES_AUFTRAGSLIMIT }).unwrap();
        let e = mit_protokoll(&t, "testfrage", || stelle_testfrage(&t, &Nachgestellt::neu(), MODELLE[0].0).map(|a| (a, String::new())));
        assert!(matches!(e, Err(Fehler::Ki(Kifehler::LimitDerApp(_)))));
        let l = &Laufbuch::neu(&t.wurzel).laeufe(crate::testversion::SCHRITT).unwrap()[0];
        assert_eq!((l.was.as_str(), l.ausgang), ("testfrage", Ausgang::Gescheitert));
        assert!(l.angaben.contains("Monatslimit"), "{}", l.angaben);
    }
}
