//! Kaiserle (0.4.6): die Spielseite, das Raten und der Haken
//! „Nicht als Rätsel verwenden“. Die Regeln stehen in `kaiserreich_kern::raetsel`.
//!
//! Die Lösung verlässt den Kern erst, wenn das Rätsel beendet ist, auch bei
//! der Spielleitung.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::{Arbeitsbereich, Datenordner};
use kaiserreich_kern::raetsel::{self, ARTEN, Einlesebericht, Ergebnisbrief, Fassung, Raetselansicht, Raetselart, Raetseljahr, Spielstand, Tippdatei, Tippstand, Vorschlag};
use kaiserreich_kern::sicht::Betrachter;
use kaiserreich_kern::kaiserleliste::{Ergebnisliste, Zeile};
use kaiserreich_kern::spiele::stand::{self, SPIELARTEN};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::fernkonten::Fern;
use crate::sammlerbefehle::{Weg, lies, weg, wer};
use crate::wikibefehle::mit_bereich;
use crate::{Zustand, sperre};

/// Lesen, Raten und Schreiben des Spielstands gehören zusammen.
static STAND: Mutex<()> = Mutex::new(());

#[derive(Debug, Serialize)]
pub(crate) struct Raetselseite {
    tag: String,
    /// Fehlt, solange noch nichts zum Spielen angekommen ist.
    raetsel: Option<Vec<Raetselansicht>>,
}

pub(crate) fn heute() -> String {
    raetsel::heute(kaiserreich_kern::nutzung::jetzt())
}

pub(crate) fn konto(zustand: &Zustand) -> Result<String, Fehler> {
    if let Some(konto) = wer(zustand) {
        return Ok(konto);
    }
    // Ohne Admin-Passwort meldet sich niemand an; dann spielt die Spielleitung (0.4.7).
    if spielt_ohne_anmeldung(&zustand.datenordner()?) { Ok("spielleitung".into()) } else { Err(Fehler::NurSpielleitung) }
}

fn spielt_ohne_anmeldung(daten: &Datenordner) -> bool {
    !daten.ist_geschuetzt() && !daten.ist_spielerordner()
}

/// Ein Spieler hat seine Fassung aus dem Abgleich. Die Spielleitung nimmt
/// die bereitgelegte; mit `frisch` wird der Plan vorher gepflegt.
pub(crate) fn fassung(zustand: &Zustand, daten: &Datenordner, id: &str, frisch: bool) -> Result<Option<Fassung>, Fehler> {
    let bereich: Arbeitsbereich = daten.arbeitsbereich(id)?;
    if !bereich.angaben.einstellungen.wiki.raetsel {
        return Ok(None);
    }
    if sperre(&zustand.spieler).is_some() {
        return Ok(bereich.raetselfassung());
    }
    let ganz = sperre(&zustand.betrachter).ist_spielleiter();
    if !frisch || !ganz {
        if let Some(f) = daten.bereitgelegte_raetsel(&bereich) {
            return Ok(Some(f));
        }
        if !ganz {
            return Ok(None);
        }
    }
    let (bestand, lage) = mit_bereich(zustand, id, |w, _, b| {
        let offen = zustand.wiki.sicht(&b.artikel_ordner(), &Betrachter::Zuschauer, w.verzeichnis);
        Ok((raetsel::bestand(w.verzeichnis, &offen, w.aufbau), b.tipplage(w.verzeichnis, &offen)?))
    })?;
    daten.bereite_raetsel_fuer(&bereich, &bestand, &lage, &heute()).map(Some)
}

fn seite(id: &str, f: Option<&Fassung>, stand: &Spielstand, tag: String) -> Raetselseite {
    Raetselseite { raetsel: f.map(|f| ARTEN.iter().map(|art| raetsel::ansicht(f, stand, id, &tag, *art)).collect()), tag }
}

/// Die Rätsel von heute, so weit sie schon gelöst sind.
#[tauri::command]
pub(crate) async fn raetsel_seite(zustand: State<'_, Zustand>, id: String) -> Result<Raetselseite, Fehler> {
    let (konto, daten, tag) = (konto(&zustand)?, zustand.datenordner()?, heute());
    let f = fassung(&zustand, &daten, &id, true)?;
    let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
    let mut stand = daten.lies_raetselstand(&konto);
    if let Some(f) = &f
        && f.tage.contains_key(&tag)
        && stand.merke_ohne(&id, f, &tag)
    {
        daten.schreibe_raetselstand(&konto, &stand)?;
    }
    Ok(seite(&id, f.as_ref(), &stand, tag))
}

/// Das Bild zur Lösung, wie es auf der Kachel des Artikels steht (0.6.7).
#[derive(Debug, Serialize)]
pub(crate) struct Loesungsbild {
    bild: String,
    mitte: Option<kaiserreich_kern::wiki::Bildmitte>,
}

/// Gibt es erst, wenn dieses Rätsel beendet ist, und nur, wenn der Leser den
/// Artikel sieht. Vorher erfährt auch die Spielleitung nicht, ob es eines gibt.
#[tauri::command]
pub(crate) async fn raetsel_aufloesung(zustand: State<'_, Zustand>, id: String, tag: String, art: Raetselart) -> Result<Option<Loesungsbild>, Fehler> {
    let (konto, daten) = (konto(&zustand)?, zustand.datenordner()?);
    let Some(f) = fassung(&zustand, &daten, &id, false)? else { return Ok(None) };
    let stand = {
        let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
        daten.lies_raetselstand(&konto)
    };
    let Some(l) = raetsel::ansicht(&f, &stand, &id, &tag, art).loesung else { return Ok(None) };
    mit_bereich(&zustand, &id, |w, _, _| {
        let k = w.verzeichnis.finde_str(&l.kennung).map(|e| w.kurz(e));
        Ok(k.and_then(|k| Some(Loesungsbild { bild: k.bild?, mitte: k.bildmitte })))
    })
}

/// Ein Tipp. `tag` ist der Tag, den die Seite zeigt: Nach Mitternacht zählt
/// ein Tipp nicht versehentlich für das neue Rätsel.
#[tauri::command]
pub(crate) async fn raetsel_raten(zustand: State<'_, Zustand>, id: String, tag: String, art: Raetselart, kennung: String) -> Result<Raetselseite, Fehler> {
    let (konto, daten) = (konto(&zustand)?, zustand.datenordner()?);
    if tag != heute() {
        return Err(Fehler::Raetsel { grund: "Inzwischen ist ein neuer Tag, und es gibt neue Rätsel.".into() });
    }
    let Some(f) = fassung(&zustand, &daten, &id, false)? else {
        return Err(Fehler::Raetsel { grund: "Hier gibt es gerade keine Rätsel.".into() });
    };
    let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
    let mut stand = daten.lies_raetselstand(&konto);
    stand.rate(&id, &f, &tag, art, &kennung)?;
    daten.schreibe_raetselstand(&konto, &stand)?;
    Ok(seite(&id, Some(&f), &stand, tag))
}

/// Artikel zum Vervollständigen der Eingabe, nur solche, die der Leser sieht.
#[tauri::command]
pub(crate) async fn raetsel_vorschlaege(zustand: State<'_, Zustand>, id: String, art: Raetselart, text: String) -> Result<Vec<Vorschlag>, Fehler> {
    let daten = zustand.datenordner()?;
    let Some(f) = fassung(&zustand, &daten, &id, false)? else { return Ok(Vec::new()) };
    mit_bereich(&zustand, &id, |w, _, _| Ok(f.vorschlaege(art, &text, |k| w.verzeichnis.finde_str(k).is_some())))
}

#[derive(Debug, Serialize)]
pub(crate) struct Ausgeschlossen {
    kennung: String,
    titel: String,
}

fn ausschluss(zustand: &Zustand, daten: &Datenordner, id: &str) -> Result<Vec<Ausgeschlossen>, Fehler> {
    let plan = daten.arbeitsbereich(id)?.raetselplan()?;
    mit_bereich(zustand, id, |w, _, _| {
        // Was im Papierkorb liegt, bleibt gemerkt, steht aber nicht in der Liste.
        let mut v: Vec<_> = plan.ausgeschlossen.iter().filter_map(|k| w.verzeichnis.finde_str(k)).map(|e| Ausgeschlossen { kennung: e.kennung.als_str().into(), titel: e.titel.clone() }).collect();
        v.sort_by(|a, b| kaiserreich_kern::wiki::vergleich(&a.titel, &b.titel));
        Ok(v)
    })
}

/// Was nie Lösung sein soll. Nur für die Spielleitung.
#[tauri::command]
pub(crate) async fn raetsel_ausschluss(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Ausgeschlossen>, Fehler> {
    ausschluss(&zustand, &zustand.datenordner()?, &id)
}

/// Setzt oder entfernt den Haken an einem Artikel. Nur für die Spielleitung.
#[tauri::command]
pub(crate) async fn raetsel_ausschliessen(zustand: State<'_, Zustand>, id: String, kennung: String, aus: bool) -> Result<Vec<Ausgeschlossen>, Fehler> {
    let daten = zustand.datenordner()?;
    daten.schliesse_raetsel_aus(&daten.arbeitsbereich(&id)?, &kennung, aus)?;
    ausschluss(&zustand, &daten, &id)
}

// ---------- Tipps aus den Artikeln (0.5.5) ----------
//
// Auch die Spielleitung spielt mit: Nichts hiervon nennt der Oberfläche einen
// Tipp, eine Lösung oder den Namen eines Artikels, dem Tipps fehlen.

/// Größer ist keine Tippdatei.
const GROESSTE_TIPPDATEI: u64 = 20 * 1024 * 1024;

fn nicht_moeglich(was: &str) -> impl FnOnce(std::io::Error) -> Fehler {
    move |e| Fehler::Raetsel { grund: format!("{was}: {e}") }
}

fn tippstand(zustand: &Zustand, id: &str) -> Result<Vec<Tippstand>, Fehler> {
    mit_bereich(zustand, id, |w, _, b| {
        let offen = zustand.wiki.sicht(&b.artikel_ordner(), &Betrachter::Zuschauer, w.verzeichnis);
        Ok(b.tipplage(w.verzeichnis, &offen)?.stand(&raetsel::bestand(w.verzeichnis, &offen, w.aufbau), &b.raetselplan()?))
    })
}

/// Wie viele Artikel Tipps haben. Nur für die Spielleitung.
#[tauri::command]
pub(crate) async fn raetsel_tippstand(zustand: State<'_, Zustand>, id: String) -> Result<Vec<Tippstand>, Fehler> {
    tippstand(&zustand, &id)
}

#[derive(Debug, Serialize)]
pub(crate) struct Eingelesen {
    bericht: Einlesebericht,
    stand: Vec<Tippstand>,
}

fn lies_tipps(zustand: &Zustand, id: &str, pfade: &[PathBuf]) -> Result<Eingelesen, Fehler> {
    let mut dateien = Vec::new();
    for pfad in pfade {
        if std::fs::metadata(pfad).is_ok_and(|m| m.len() > GROESSTE_TIPPDATEI) {
            return Err(Fehler::Raetsel { grund: "Diese Datei ist zu groß für Kaiserle-Tipps.".into() });
        }
        dateien.push(Tippdatei::lies(&std::fs::read(pfad).map_err(nicht_moeglich("Die Datei lässt sich nicht lesen"))?)?);
    }
    let bericht = mit_bereich(zustand, id, |w, _, b| {
        let offen = zustand.wiki.sicht(&b.artikel_ordner(), &Betrachter::Zuschauer, w.verzeichnis);
        b.lies_tipps_ein(dateien, &raetsel::bestand(w.verzeichnis, &offen, w.aufbau), w.verzeichnis, &offen)
    })?;
    // Die Rätsel ab morgen stellen gleich um, nicht erst mit der nächsten Spielseite.
    fassung(zustand, &zustand.datenordner()?, id, true)?;
    Ok(Eingelesen { bericht, stand: tippstand(zustand, id)? })
}

/// Lässt Dateien mit Tipps wählen und liest sie ein. `None`, wenn die
/// Spielleitung abbricht.
#[tauri::command]
pub(crate) async fn raetsel_tipps_einlesen(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<Option<Eingelesen>, Fehler> {
    let wahl = app.dialog().file().set_title("Kaiserle-Tipps einlesen").add_filter("Kaiserle-Tipps (.json)", &["json"]).blocking_pick_files();
    let pfade: Vec<PathBuf> = wahl.into_iter().flatten().filter_map(|w| w.into_path().ok()).collect();
    if pfade.is_empty() { Ok(None) } else { lies_tipps(&zustand, &id, &pfade).map(Some) }
}

// ---------- Ergebnisse über den Dienst ----------

/// So viele Tage nimmt der Dienst nachträglich an.
pub(crate) const NACHFRIST: i64 = 7;
/// So weit blickt ein neues Gerät zurück.
pub(crate) const RUECKBLICK: i64 = 364;
/// So viele Rätsel stehen in einer Anfrage.
const JE_ANFRAGE: usize = 100;

#[derive(Debug, Deserialize)]
pub(crate) struct Eigenes {
    pub(crate) daten: String,
    #[serde(default)]
    pub(crate) fertig: bool,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Auskunft {
    pub(crate) fach: String,
    pub(crate) tag: String,
    pub(crate) eigenes: Option<Eigenes>,
    pub(crate) andere: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Deserialize)]
struct Auskuenfte {
    raetsel: Vec<Auskunft>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Mitspieler {
    /// Für den Weg zum Profil (0.6.13).
    konto: String,
    name: String,
    geloest: bool,
    versuche: usize,
}

/// Wer ein Rätsel von heute beendet hat, außer einem selbst.
pub(crate) type Mitspielende = BTreeMap<Raetselart, Vec<Mitspieler>>;

pub(crate) fn frage(weg: &Weg, fragen: Vec<serde_json::Value>) -> Result<Vec<Auskunft>, Fehler> {
    let mut aus = Vec::new();
    for teil in fragen.chunks(JE_ANFRAGE) {
        let koerper = Some(json!({ "fragen": teil }));
        let (s, t) = match weg {
            Weg::Spieler { fern, sitzung } => fern.rufe_roh("POST", "/spieler/raetsel", format!("Sitzung {sitzung}"), koerper)?,
            Weg::Spielleitung { fern, anmeldung } => fern.rufe_roh("POST", "/admin/raetsel", anmeldung.clone(), koerper)?,
        };
        aus.extend(lies::<Auskuenfte>(s, &t)?.raetsel);
    }
    Ok(aus)
}

/// Gleicht die Spiele eines Arbeitsbereichs mit dem Dienst ab: Erst kommt,
/// was ein anderes Gerät gespielt hat, dann geht, was der Dienst nicht hat.
fn gleiche_ab(weg: &Weg, daten: &Datenordner, konto: &str, name: &str, bereich: &str, f: &Fassung, heute: &str) -> Result<Mitspielende, Fehler> {
    let arten: BTreeMap<String, Raetselart> = ARTEN.iter().map(|a| (raetsel::fach(bereich, *a), *a)).collect();
    let seit = daten.lies_raetselstand(konto).abgeglichen.get(bereich).map(|t| raetsel::tag_plus(t, -NACHFRIST));
    let fruehestens = raetsel::tag_plus(heute, -RUECKBLICK);
    let mut tag = seit.filter(|t| *t > fruehestens).unwrap_or(fruehestens).min(raetsel::tag_plus(heute, -NACHFRIST));
    let mut fragen = Vec::new();
    while tag.as_str() <= heute {
        fragen.extend(arten.keys().map(|fach| json!({ "fach": fach, "tag": tag })));
        tag = raetsel::tag_plus(&tag, 1);
    }
    let erste = frage(weg, fragen)?;

    let zuletzt = raetsel::tag_plus(heute, -NACHFRIST);
    let neue: Vec<_> = {
        let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
        let mut stand = daten.lies_raetselstand(konto);
        uebernimm(&mut stand, bereich, f, &arten, &erste);
        stand.abgeglichen.insert(bereich.into(), heute.into());
        daten.schreibe_raetselstand(konto, &stand)?;
        erste
            .iter()
            .filter(|a| a.tag >= zuletzt && !a.eigenes.as_ref().is_some_and(|e| e.fertig))
            .filter_map(|a| {
                let art = *arten.get(&a.fach)?;
                let s = stand.spiel(bereich, &a.tag, art).filter(|s| !s.gesendet && !s.tipps.is_empty())?;
                let brief = Ergebnisbrief { name: name.into(), tipps: s.tipps.clone(), geloest: s.geloest, fertig: s.fertig };
                let neu = f.verschliesse_ergebnis(bereich, &a.tag, art, &brief)?;
                Some(json!({ "fach": a.fach, "tag": a.tag, "neu": { "daten": neu, "fertig": s.fertig }, "davor": a.eigenes.as_ref().map(|e| &e.daten) }))
            })
            .collect()
    };
    let zweite = if neue.is_empty() { Vec::new() } else { frage(weg, neue)? };
    if !zweite.is_empty() {
        let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
        let mut stand = daten.lies_raetselstand(konto);
        uebernimm(&mut stand, bereich, f, &arten, &zweite);
        daten.schreibe_raetselstand(konto, &stand)?;
    }

    let mut aus = Mitspielende::new();
    for a in erste.iter().chain(&zweite).filter(|a| a.tag == heute) {
        let (Some(art), Some(andere)) = (arten.get(&a.fach), &a.andere) else { continue };
        let mut leute: Vec<_> = andere.iter().filter_map(|(k, d)| Some((k, f.oeffne_ergebnis(bereich, heute, *art, d)?))).map(|(k, b)| Mitspieler { konto: k.clone(), name: b.name, geloest: b.geloest, versuche: b.tipps.len() }).collect();
        leute.sort_by(|a, b| (!a.geloest, a.versuche).cmp(&(!b.geloest, b.versuche)).then_with(|| kaiserreich_kern::wiki::vergleich(&a.name, &b.name)));
        aus.insert(*art, leute);
    }
    Ok(aus)
}

fn uebernimm(stand: &mut Spielstand, bereich: &str, f: &Fassung, arten: &BTreeMap<String, Raetselart>, auskuenfte: &[Auskunft]) {
    for a in auskuenfte {
        let (Some(art), Some(e)) = (arten.get(&a.fach), &a.eigenes) else { continue };
        if let Some(b) = f.oeffne_ergebnis(bereich, &a.tag, *art, &e.daten) {
            stand.uebernimm(bereich, &a.tag, *art, &b);
        }
    }
}

/// Wie der angemeldete Mensch in den Ergebnissen heißt.
pub(crate) fn anzeigename(zustand: &Zustand) -> String {
    match sperre(&zustand.spieler).as_ref() {
        Some(s) if s.anzeigename.trim().is_empty() => s.name.clone(),
        Some(s) => s.anzeigename.clone(),
        None => name_der_spielleitung(zustand.datenordner().ok().as_ref()),
    }
}

/// Der Anzeigename aus den Einstellungen, ohne einen „Spielleitung“ (0.4.7).
pub(crate) fn name_der_spielleitung(daten: Option<&Datenordner>) -> String {
    daten.and_then(|d| d.spielleitung().ok().flatten()).map(|s| s.anzeigename).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Spielleitung".into())
}

#[derive(Debug, Serialize)]
pub(crate) struct Abgeglichen {
    seite: Raetselseite,
    /// Fehlt, wenn es keinen Server gibt.
    andere: Option<Mitspielende>,
}

/// Gleicht mit dem Dienst ab und liefert, wer heute schon fertig ist. Der
/// Dienst nennt die anderen erst, wenn das eigene Rätsel beendet ist.
#[tauri::command]
pub(crate) async fn raetsel_abgleichen(app: AppHandle, id: String) -> Result<Abgeglichen, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let (konto, daten, tag) = (konto(&zustand)?, zustand.datenordner()?, heute());
        let f = fassung(&zustand, &daten, &id, false)?;
        let andere = match (&f, weg(&zustand)) {
            (Some(f), Some((weg, _, k))) if k == konto => Some(gleiche_ab(&weg, &daten, &konto, &anzeigename(&zustand), &id, f, &tag)?),
            _ => None,
        };
        let _sperre = STAND.lock().unwrap_or_else(|e| e.into_inner());
        Ok(Abgeglichen { seite: seite(&id, f.as_ref(), &daten.lies_raetselstand(&konto), tag), andere })
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// Schickt nach, was offline gespielt wurde, auch ohne offene Spielseite.
pub(crate) fn sende_offene(zustand: &Zustand) -> Result<(), Fehler> {
    let (Some(konto), Ok(daten)) = (wer(zustand), zustand.datenordner()) else { return Ok(()) };
    let tag = heute();
    let zuletzt = raetsel::tag_plus(&tag, -NACHFRIST);
    for (id, tage) in daten.lies_raetselstand(&konto).spiele {
        if !tage.range(zuletzt.clone()..).any(|(_, a)| a.values().any(|s| !s.gesendet && !s.tipps.is_empty())) {
            continue;
        }
        let (Ok(Some(f)), Some((weg, _, k))) = (fassung(zustand, &daten, &id, false), weg(zustand)) else { continue };
        if k == konto {
            gleiche_ab(&weg, &daten, &konto, &anzeigename(zustand), &id, &f, &tag)?;
        }
    }
    Ok(())
}

// ---------- Jahresrückblick ----------

#[derive(Debug, Deserialize)]
struct Jahresantwort {
    /// Fach, Tag, Konto.
    faecher: BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>>,
}

/// Die Rätselwerte aller Konten für ein Jahr, über alle Arbeitsbereiche.
pub(crate) fn jahreswerte(daten: &Datenordner, fern: &Fern, anmeldung: &str, jahr: &str) -> Result<BTreeMap<String, Raetseljahr>, Fehler> {
    let bereiche: Vec<(String, Fassung)> =
        daten.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()).filter_map(|b| Some((b.angaben.id.als_str().to_string(), daten.bereitgelegte_raetsel(&b)?))).collect();
    let faecher: Vec<String> = bereiche.iter().flat_map(|(id, _)| ARTEN.map(|a| raetsel::fach(id, a))).collect();
    if faecher.is_empty() {
        return Ok(BTreeMap::new());
    }
    let (s, t) = fern.rufe_roh("POST", "/admin/raetsel/jahr", anmeldung.to_string(), Some(json!({ "faecher": faecher, "jahr": jahr })))?;
    let antwort: Jahresantwort = lies(s, &t)?;
    let mut aus: BTreeMap<String, Raetseljahr> = BTreeMap::new();
    for (id, f) in &bereiche {
        let mut spiele: BTreeMap<String, BTreeMap<(Raetselart, String), Ergebnisbrief>> = BTreeMap::new();
        for art in ARTEN {
            for (tag, konten) in antwort.faecher.get(&raetsel::fach(id, art)).into_iter().flatten() {
                for (konto, d) in konten {
                    if let Some(b) = f.oeffne_ergebnis(id, tag, art, d) {
                        spiele.entry(konto.clone()).or_default().insert((art, tag.clone()), b);
                    }
                }
            }
        }
        for (konto, s) in spiele {
            aus.entry(konto).or_default().dazu(&raetsel::raetseljahr(&s, f, jahr, &heute()));
        }
    }
    Ok(aus)
}

/// Öffnet ein Ergebnis: gelöst und Züge, bei den Spielen seit 0.6.24 die Punkte.
type Leser<'a> = Box<dyn Fn(&str, &str) -> Option<(bool, u32)> + 'a>;

/// Hebt die Ergebnisse vergangener Tage im Datenordner auf (0.6.13), für die
/// Ranglisten (0.6.24). Nur wer, wann, ob gelöst und mit wie vielen Zügen oder
/// Punkten: Was jemand getippt hat und die Lösung stehen nicht darin. Der
/// heutige Tag bleibt draußen, auch die Spielleitung spielt mit.
pub(crate) fn hebe_ergebnisse_auf(zustand: &Zustand) -> Result<usize, Fehler> {
    let daten = crate::dienstbefehle::als_spielleitung(zustand)?;
    let Some(zugang) = daten.dienstzugang()? else { return Ok(0) };
    let da = daten.kaiserle_ergebnisse()?;
    let heute = heute();
    if da.bis == heute {
        return Ok(0);
    }
    let Some(neu) = hole_ergebnisse(&daten, &Fern::neu(&zugang.adresse), &format!("Bearer {}", zugang.schluessel), &da, &heute)? else { return Ok(0) };
    let dazu = neu.zeilen.len() - da.zeilen.len();
    let _schreiben = sperre(&zustand.schreibsperre);
    daten.speichere_kaiserle_ergebnisse(&neu)?;
    Ok(dazu)
}

/// Aus welchen Jahren noch etwas fehlen kann: beim ersten Mal auch aus dem
/// vorigen, danach nur, solange dort noch etwas nachkommen konnte (0.6.24),
/// also bis eine Woche nach dem Jahreswechsel.
fn offene_jahre(bis: &str, heute: &str) -> Vec<String> {
    let jahr = |t: &str| t.get(..4).and_then(|j| j.parse::<i32>().ok());
    let dieses = jahr(heute).unwrap_or(0);
    let seit = jahr(&raetsel::tag_plus(bis, -NACHFRIST - 1)).unwrap_or(0);
    [dieses - 1, dieses].into_iter().filter(|j| *j >= seit).map(|j| j.to_string()).collect()
}

pub(crate) fn hole_ergebnisse(daten: &Datenordner, fern: &Fern, anmeldung: &str, da: &Ergebnisliste, heute: &str) -> Result<Option<Ergebnisliste>, Fehler> {
    let bereiche: Vec<_> = daten
        .arbeitsbereiche()?
        .into_iter()
        .filter_map(|e| e.ergebnis.ok())
        .map(|b| (b.angaben.id.to_string(), daten.bereitgelegte_raetsel(&b), daten.bereitgelegte_spiele(&b)))
        .collect();
    // Fach, Arbeitsbereich, Art.
    let mut quellen: Vec<(String, &str, &str, Leser)> = Vec::new();
    for (id, kaiserle, spiele) in &bereiche {
        if let Some(f) = kaiserle {
            for art in ARTEN {
                let oeffne: Leser = Box::new(move |tag, d| f.oeffne_ergebnis(id, tag, art, d).map(|b| (b.geloest, b.tipps.len() as u32)));
                quellen.push((raetsel::fach(id, art), id, art.wort(), oeffne));
            }
        }
        if let Some(f) = spiele {
            for art in SPIELARTEN {
                let oeffne: Leser = Box::new(move |tag, d| f.oeffne_brief(id, tag, art, d).map(|b| (b.spiel.geloest, b.spiel.punkte)));
                quellen.push((stand::fach(id, art), id, art.wort(), oeffne));
            }
        }
    }
    if quellen.is_empty() {
        return Ok(None);
    }
    let faecher: Vec<&String> = quellen.iter().map(|q| &q.0).collect();
    let mut neu = da.clone();
    for j in offene_jahre(&da.bis, heute) {
        let (s, t) = fern.rufe_roh("POST", "/admin/raetsel/jahr", anmeldung.to_string(), Some(json!({ "faecher": faecher, "jahr": j })))?;
        let antwort: Jahresantwort = lies(s, &t)?;
        let mut zeilen = Vec::new();
        for (fach, id, art, oeffne) in &quellen {
            for (tag, konten) in antwort.faecher.get(fach).into_iter().flatten().filter(|(tag, _)| tag.as_str() < heute) {
                zeilen.extend(konten.iter().filter_map(|(konto, d)| {
                    let (geloest, zuege) = oeffne(tag, d)?;
                    Some(Zeile { bereich: id.to_string(), art: art.to_string(), tag: tag.clone(), konto: konto.clone(), geloest, zuege })
                }));
            }
        }
        neu.lege_dazu(zeilen);
    }
    neu.bis = heute.into();
    Ok(Some(neu))
}

#[cfg(test)]
#[path = "raetsel_tests.rs"]
mod tests;
