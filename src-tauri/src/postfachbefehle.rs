//! Das Postfach der Spielleitung und die Kommentare der Spieler (0.5.3).
//! Die Regeln stehen im Kern (`kern/src/postfach.rs`, `kern/src/kommentare.rs`).
//!
//! - **Spielleitung:** Feedback, freigegebene Notizen und Kommentare an einem
//!   Ort. Feedback und Kommentare holt die Wache aus `feedbackbefehle.rs` ab,
//!   die Notizen kommen mit der Cloud der Spieler (`cloudbefehle.rs`).
//! - **Spieler:** Ein Kommentar kommt verschlossen in denselben Ausgang wie
//!   das Feedback und in die eigene Lese-Ecke. Sichtbar für andere wird er
//!   erst, wenn das Wiki ihn freigegeben zurückbringt.

use kaiserreich_kern::Fehler;
use kaiserreich_kern::bogenhinweise::Bogenhinweis;
use kaiserreich_kern::datenordner::{Arbeitsbereich, Datenordner};
use kaiserreich_kern::feedback::{self, Eingang, Status};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::kommentare::{self, Eigener, Kommentar, Schritt, Sendung, Stand};
use kaiserreich_kern::konten::Spieleranmeldung;
use kaiserreich_kern::postfach::{Postnotiz, Timestamp};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::wikibefehle::mit_bereich;
use crate::{Zustand, sperre};

const KONTO_WEG: &str = "Ein gelöschtes Konto";

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Notizpost {
    #[serde(flatten)]
    notiz: Postnotiz,
    name: String,
    /// Der Titel des Artikels; fehlt bei freien Notizen und gelöschten Artikeln.
    titel: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Kommentarpost {
    bereich: String,
    #[serde(flatten)]
    kommentar: Kommentar,
    titel: Option<String>,
    /// Das Konto gibt es nicht mehr: Sein Kommentar erscheint bei niemandem.
    konto_weg: bool,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Postfach {
    feedback: Vec<Eingang>,
    notizen: Vec<Notizpost>,
    kommentare: Vec<Kommentarpost>,
    /// Hinweise zu den Bögen der Spieler (0.6.4).
    boegen: Vec<Bogenpost>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Bogenpost {
    #[serde(flatten)]
    hinweis: Bogenhinweis,
    name: String,
}

/// Ein Kommentar unter einem Artikel, wie der Betrachter ihn sieht.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Artikelkommentar {
    pub id: String,
    pub name: String,
    pub text: String,
    pub zeit: u64,
    pub fassung: u32,
    pub eigen: bool,
    pub stand: Stand,
    /// Die Fassung, die andere noch sehen, wenn es eine andere als `text` ist.
    pub sichtbar: Option<String>,
}

/// Die Titel zu diesen Artikeln eines Arbeitsbereichs, soweit es sie gibt.
fn titel(zustand: &Zustand, bereich: &str, artikel: &str) -> Option<String> {
    let k = Kennung::parse(artikel).ok()?;
    mit_bereich(zustand, bereich, |w, _, _| Ok(w.verzeichnis.finde(w.verzeichnis.echt(&k)).map(|e| e.titel.clone()))).ok().flatten()
}

fn postfach(zustand: &Zustand) -> Result<Postfach, Fehler> {
    let daten = zustand.datenordner()?;
    let namen = daten.kommentarnamen();
    let notizen = daten
        .postnotizen()
        .into_iter()
        .map(|n| Notizpost { name: namen.get(&n.konto).cloned().unwrap_or_else(|| KONTO_WEG.into()), titel: titel(zustand, &n.notiz.bereich, &n.notiz.notiz.artikel), notiz: n })
        .collect();
    let mut kommentare = Vec::new();
    for b in daten.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
        let bereich = b.angaben.id.als_str().to_string();
        for mut k in b.kommentare() {
            let name = namen.get(&k.konto).cloned();
            let konto_weg = name.is_none();
            if let Some(n) = name {
                k.name = n;
            }
            kommentare.push(Kommentarpost { titel: titel(zustand, &bereich, &k.artikel), bereich: bereich.clone(), kommentar: k, konto_weg });
        }
    }
    let boegen = daten.bogenhinweise().into_iter().map(|h| Bogenpost { name: namen.get(&h.konto).cloned().unwrap_or_else(|| KONTO_WEG.into()), hinweis: h }).collect();
    Ok(Postfach { feedback: daten.feedback_eingaenge(), notizen, kommentare, boegen })
}

#[tauri::command]
pub(crate) async fn postfach_liste(zustand: State<'_, Zustand>) -> Result<Postfach, Fehler> {
    postfach(&zustand)
}

/// Schaut sofort nach Neuem: Feedback, Kommentare und Notizen.
#[tauri::command]
pub(crate) async fn postfach_abholen(app: AppHandle) -> Result<Postfach, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::feedbackbefehle::hole_jetzt(&app)?;
        crate::cloudbefehle::hole_spielerkonten(&app)?;
        postfach(&app.state::<Zustand>())
    })
    .await
    .map_err(|e| Fehler::Feedback(format!("Das Abholen ging nicht ({e}).")))?
}

#[tauri::command]
pub(crate) fn postfach_notiz_status(app: AppHandle, zustand: State<'_, Zustand>, konto: String, notiz: String, geaendert: Timestamp, status: Status) -> Result<(), Fehler> {
    let _schreiben = crate::sperre(&zustand.schreibsperre);
    zustand.datenordner()?.setze_notizstatus(&konto, &notiz, geaendert, status)?;
    crate::feedbackbefehle::melde_zahl(&app, &zustand);
    Ok(())
}

/// Wie weit die Spielleitung mit einem Hinweis zu einem Bogen ist (0.6.4).
#[tauri::command]
pub(crate) fn postfach_bogen_status(app: AppHandle, zustand: State<'_, Zustand>, id: String, status: Status) -> Result<(), Fehler> {
    {
        let _schreiben = crate::sperre(&zustand.schreibsperre);
        crate::dienstbefehle::als_spielleitung(&zustand)?.setze_hinweisstatus(&Kennung::parse(&id)?, status)?;
    }
    crate::feedbackbefehle::melde_zahl(&app, &zustand);
    Ok(())
}

/// „Passt so“: Dieser Punkt meldet sich erst wieder, wenn sich sein Wert ändert.
#[tauri::command]
pub(crate) fn postfach_bogen_passt(app: AppHandle, zustand: State<'_, Zustand>, id: String, schluessel: String, passt: bool) -> Result<(), Fehler> {
    {
        let _schreiben = crate::sperre(&zustand.schreibsperre);
        crate::dienstbefehle::als_spielleitung(&zustand)?.hake_hinweis_ab(&Kennung::parse(&id)?, &schluessel, passt)?;
    }
    crate::feedbackbefehle::melde_zahl(&app, &zustand);
    Ok(())
}

/// Freigeben, verdeckt lassen, zurückziehen, löschen oder nur gelesen.
#[tauri::command]
pub(crate) fn postfach_kommentar(app: AppHandle, zustand: State<'_, Zustand>, bereich: String, kommentar: String, fassung: u32, schritt: Schritt) -> Result<(), Fehler> {
    // Die Wache holt im Hintergrund neue Fassungen und schreibt dieselbe Datei.
    let _schreiben = crate::sperre(&zustand.schreibsperre);
    zustand.datenordner()?.arbeitsbereich(&bereich)?.entscheide_kommentar(&kommentar, fassung, schritt)?;
    crate::feedbackbefehle::melde_zahl(&app, &zustand);
    Ok(())
}

// ---------- Unter dem Artikel ----------

/// Was ein Spieler sieht: Freigegebenes, dazu seine eigenen, auch wartende.
pub(crate) fn beim_spieler(gezeigt: Vec<kommentare::Gezeigt>, eigene: &[Eigener], name: &str) -> Vec<Artikelkommentar> {
    let mut aus = Vec::new();
    let mut drin: Vec<&str> = Vec::new();
    for g in &gezeigt {
        let eigener = eigene.iter().find(|e| e.id == g.id);
        drin.push(&g.id);
        match eigener {
            Some(e) if e.weg => {}
            Some(e) if e.fassung > g.fassung => aus.push(wartend(e, &g.name, Some(g.text.clone()))),
            _ => aus.push(Artikelkommentar { id: g.id.clone(), name: g.name.clone(), text: g.text.clone(), zeit: g.zeit, fassung: g.fassung, eigen: g.eigen, stand: Stand::Freigegeben, sichtbar: None }),
        }
    }
    aus.extend(eigene.iter().filter(|e| !e.weg && !drin.contains(&e.id.as_str())).map(|e| wartend(e, name, None)));
    aus.sort_by(|a, b| a.zeit.cmp(&b.zeit).then_with(|| a.id.cmp(&b.id)));
    aus
}

fn wartend(e: &Eigener, name: &str, sichtbar: Option<String>) -> Artikelkommentar {
    let sichtbar = sichtbar.filter(|s| *s != e.text);
    Artikelkommentar { id: e.id.clone(), name: name.into(), text: e.text.clone(), zeit: e.zeit, fassung: e.fassung, eigen: true, stand: Stand::Wartet, sichtbar }
}

fn eigene_zu(b: &Arbeitsbereich, nutzer: &str, gehoert: &dyn Fn(&str) -> bool) -> Result<Vec<Eigener>, Fehler> {
    Ok(b.lese_ecke(nutzer)?.kommentare.into_iter().filter(|e| gehoert(&e.artikel)).collect())
}

fn nutzer(a: &Spieleranmeldung) -> String {
    format!("spieler-{}", a.konto.als_str())
}

/// Die Kommentare unter einem Artikel.
fn zu_artikel(zustand: &Zustand, id: &str, kennung: &str) -> Result<Vec<Artikelkommentar>, Fehler> {
    let k = Kennung::parse(kennung)?;
    let spieler = sperre(&zustand.spieler).clone();
    let betrachter = sperre(&zustand.betrachter).clone();
    let namen = if spieler.is_none() { zustand.datenordner()?.kommentarnamen() } else { Default::default() };
    mit_bereich(zustand, id, |w, _, b| {
        let echt = w.verzeichnis.echt(&k).clone();
        if w.verzeichnis.finde(&echt).is_none() {
            return Ok(Vec::new());
        }
        let gehoert = |a: &str| Kennung::parse(a).is_ok_and(|a| *w.verzeichnis.echt(&a) == echt);
        if let Some(a) = &spieler {
            return Ok(beim_spieler(b.gezeigte_kommentare(&echt), &eigene_zu(b, &nutzer(a), &gehoert)?, &a.anzeigename));
        }
        if !betrachter.ist_spielleiter() {
            // Die Spieleransicht zeigt, was dieser Spieler bekäme.
            let konto = match &betrachter {
                kaiserreich_kern::sicht::Betrachter::Spieler { konto, .. } => Some(konto.als_str()),
                _ => None,
            };
            let je = b.freigegebene_kommentare(konto, &namen, &|a| gehoert(a).then(|| echt.als_str().to_string()));
            return Ok(beim_spieler(je.into_values().flatten().collect(), &[], ""));
        }
        Ok(b.kommentare()
            .into_iter()
            .filter(|c| gehoert(&c.artikel))
            .filter_map(|c| {
                let name = namen.get(&c.konto)?.clone();
                let sichtbar = c.freigabe.map(|f| f.text).filter(|t| *t != c.text);
                Some(Artikelkommentar { id: c.id, name, text: c.text, zeit: c.zeit, fassung: c.fassung, eigen: false, stand: c.stand, sichtbar })
            })
            .collect())
    })
}

#[tauri::command]
pub(crate) async fn artikel_kommentare(zustand: State<'_, Zustand>, id: String, kennung: String) -> Result<Vec<Artikelkommentar>, Fehler> {
    zu_artikel(&zustand, &id, &kennung)
}

/// Ein eigener Kommentar, den die Spielleitung freigegeben hat.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Eigenfreigabe {
    pub bereich: String,
    pub artikel: String,
    pub titel: String,
    pub id: String,
    pub fassung: u32,
}

/// Welche eigenen Kommentare freigegeben sind. Bei der Spielleitung keine.
#[tauri::command]
pub(crate) async fn kommentar_freigaben(zustand: State<'_, Zustand>) -> Result<Vec<Eigenfreigabe>, Fehler> {
    let Some(a) = sperre(&zustand.spieler).clone() else { return Ok(Vec::new()) };
    let mut aus = Vec::new();
    for b in zustand.datenordner()?.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
        let bereich = b.angaben.id.als_str().to_string();
        let Ok(eigene) = eigene_zu(&b, &nutzer(&a), &|_| true) else { continue };
        // Ohne eigene Kommentare braucht es das Wiki dafür nicht.
        if eigene.iter().all(|e| e.weg) {
            continue;
        }
        let gefunden = mit_bereich(&zustand, &bereich, |w, _, b| {
            Ok(eigene
                .iter()
                .filter(|e| !e.weg)
                .filter_map(|e| {
                    let echt = w.verzeichnis.echt(&Kennung::parse(&e.artikel).ok()?).clone();
                    let titel = w.verzeichnis.finde(&echt)?.titel.clone();
                    let g = b.gezeigte_kommentare(&echt).into_iter().find(|g| g.id == e.id && g.fassung >= e.fassung)?;
                    Some(Eigenfreigabe { bereich: bereich.clone(), artikel: echt.als_str().to_string(), titel, id: g.id, fassung: g.fassung })
                })
                .collect::<Vec<_>>())
        });
        aus.extend(gefunden.unwrap_or_default());
    }
    Ok(aus)
}

/// Legt eine neue Fassung in den Ausgang und merkt sie in der Lese-Ecke.
/// Zuerst der Ausgang: Was der Spieler als wartend sieht, ist auch unterwegs.
pub(crate) fn lege_bereit(daten: &Datenordner, b: &Arbeitsbereich, a: &Spieleranmeldung, eigener: Eigener, jetzt: u64) -> Result<(), Fehler> {
    let s = Sendung {
        bereich: b.angaben.id.als_str().to_string(),
        artikel: eigener.artikel.clone(),
        id: eigener.id.clone(),
        fassung: eigener.fassung,
        text: eigener.text.clone(),
        weg: eigener.weg,
    };
    let id = feedback::neue_kennung();
    daten.lege_feedback_bereit(&id, &kommentare::versiegle(&a.schluessel, &a.konto, &id, &s, jetzt))?;
    b.merke_eigenen_kommentar(&nutzer(a), eigener, jetzt)
}

fn aendere(app: &AppHandle, id: &str, kennung: &str, kommentar: Option<String>, text: Option<String>) -> Result<Vec<Artikelkommentar>, Fehler> {
    let zustand = app.state::<Zustand>();
    let a = sperre(&zustand.spieler).clone().ok_or_else(|| Fehler::Feedback("Kommentare schreibst du mit einem Spielerkonto.".into()))?;
    let text = text.map(|t| kommentare::pruefe_text(&t)).transpose()?;
    let daten = zustand.datenordner()?;
    {
        let _schreiben = zustand.schreibsperre.lock().unwrap_or_else(|e| e.into_inner());
        let bisher = zu_artikel(&zustand, id, kennung)?;
        let vorher = match &kommentar {
            Some(k) => Some(bisher.iter().find(|x| x.id == *k && x.eigen).ok_or_else(|| Fehler::Feedback("Diesen Kommentar gibt es nicht mehr.".into()))?),
            None => None,
        };
        mit_bereich(&zustand, id, |w, _, b| {
            let k = Kennung::parse(kennung)?;
            let echt = w.verzeichnis.echt(&k);
            if w.verzeichnis.finde(echt).is_none() {
                return Err(Fehler::ArtikelFehlt(kennung.to_string()));
            }
            let jetzt = crate::geraet::jetzt();
            let eigener = Eigener {
                id: vorher.map_or_else(feedback::neue_kennung, |v| v.id.clone()),
                artikel: echt.als_str().to_string(),
                text: text.clone().unwrap_or_default(),
                fassung: vorher.map_or(1, |v| v.fassung.saturating_add(1)),
                zeit: jetzt,
                weg: text.is_none(),
            };
            lege_bereit(&daten, b, &a, eigener, jetzt)
        })?;
    }
    // Ohne Netz wartet er im Ausgang; die Wache schickt ihn später.
    let _ = crate::feedbackbefehle::sende_jetzt(&zustand);
    zu_artikel(&zustand, id, kennung)
}

/// Schreibt einen Kommentar oder ändert einen eigenen.
#[tauri::command]
pub(crate) async fn kommentar_schreiben(app: AppHandle, id: String, kennung: String, kommentar: Option<String>, text: String) -> Result<Vec<Artikelkommentar>, Fehler> {
    tauri::async_runtime::spawn_blocking(move || aendere(&app, &id, &kennung, kommentar, Some(text)))
        .await
        .map_err(|e| Fehler::Feedback(format!("Der Kommentar ließ sich nicht schicken ({e}).")))?
}

/// Löscht einen eigenen Kommentar, ohne Freigabe.
#[tauri::command]
pub(crate) async fn kommentar_loeschen(app: AppHandle, id: String, kennung: String, kommentar: String) -> Result<Vec<Artikelkommentar>, Fehler> {
    tauri::async_runtime::spawn_blocking(move || aendere(&app, &id, &kennung, Some(kommentar), None))
        .await
        .map_err(|e| Fehler::Feedback(format!("Der Kommentar ließ sich nicht löschen ({e}).")))?
}

#[cfg(test)]
#[path = "postfach_tests.rs"]
mod tests;
