//! Der Datensammler für „Kaiserreich Wrapped“ (Schritt 13, E-131).
//!
//! Zählt still mit, für Spieler unsichtbar: aktive Zeit nur bei Fenster
//! vorne, gelesene Artikel, Notizen, gespeicherte Artikel und Kalendertage.
//! Alle 5 Sekunden ein Blick auf die Fenster, jede Minute auf die Platte,
//! alle 10 Minuten (und kurz nach dem Start) verschlossen zum Dienst und von
//! dort zurück, damit andere Geräte desselben Kontos mitzählen.
//!
//! Für die Spielleitung: Einstellungen › Jahresrückblick mit allen Spielern
//! und dem Schalter, dazu die Zähler im Debug-Menü.

use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::krypto::Schluessel;
use kaiserreich_kern::sammler::{self, Ereignis, Jahreswerte, Zaehlerdatei};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Manager, State};

use crate::fernkonten::Fern;
use crate::{Zustand, sperre};

/// Wie oft nach den Fenstern geschaut wird.
const BLICK: Duration = Duration::from_secs(5);
/// Wie oft auf die Platte geschrieben wird.
const SPEICHERN: Duration = Duration::from_secs(60);
/// Wie oft mit dem Dienst abgeglichen wird.
const ABGLEICH: Duration = Duration::from_secs(10 * 60);
/// Der erste Abgleich nach dem Start.
const ERSTER_ABGLEICH: Duration = Duration::from_secs(30);
/// Mehr zählt ein einzelner Blick nie, auch wenn der PC geschlafen hat.
const HOECHSTENS_JE_BLICK: u64 = 15;

#[derive(Default)]
pub(crate) struct Sammlerlage {
    datei: Option<Zaehlerdatei>,
    geaendert: bool,
    letzter_blick: Option<Instant>,
    gespeichert: Option<Instant>,
    abgeglichen: Option<Instant>,
    gestartet: Option<Instant>,
    problem: Option<String>,
}

/// Für wen gerade gezählt wird: die Kennung des Spielerkontos oder
/// „spielleitung“. Ohne Anmeldung wird nicht gezählt.
pub(crate) fn wer(zustand: &Zustand) -> Option<String> {
    if let Some(s) = sperre(&zustand.spieler).as_ref() {
        return Some(s.konto.als_str().to_string());
    }
    sperre(&zustand.anmeldung).as_ref().map(|_| "spielleitung".to_string())
}

/// Arbeitet mit der Datei dessen, der gerade angemeldet ist.
fn mit_datei<T>(zustand: &Zustand, f: impl FnOnce(&mut Zaehlerdatei, &mut bool) -> T) -> Option<T> {
    let konto = wer(zustand)?;
    let daten = zustand.datenordner().ok()?;
    let mut l = sperre(&zustand.sammler);
    if l.datei.as_ref().is_some_and(|d| d.konto != konto) {
        // Ein anderer hat sich angemeldet: Was der vorige zählte, kommt erst auf die Platte.
        if l.geaendert
            && let Some(d) = &l.datei
        {
            let _ = daten.schreibe_zaehler(d);
        }
        l.datei = None;
        l.geaendert = false;
    }
    if l.datei.is_none() {
        l.datei = Some(daten.lies_zaehler(&konto));
    }
    let Sammlerlage { datei, geaendert, .. } = &mut *l;
    Some(f(datei.as_mut().expect("eben gelesen"), geaendert))
}

/// Zählt ein Ereignis für den, der gerade angemeldet ist.
pub(crate) fn zaehle(zustand: &Zustand, e: Ereignis) {
    let jetzt = kaiserreich_kern::nutzung::jetzt();
    mit_datei(zustand, |d, geaendert| {
        let vorher = d.mein_stand();
        d.zaehle(jetzt, &e);
        *geaendert |= d.mein_stand() != vorher;
    });
}

fn speichere(zustand: &Zustand) {
    let Ok(daten) = zustand.datenordner() else { return };
    let mut l = sperre(&zustand.sammler);
    l.gespeichert = Some(Instant::now());
    if !l.geaendert {
        return;
    }
    if let Some(d) = &l.datei {
        match daten.schreibe_zaehler(d) {
            Ok(()) => l.geaendert = false,
            Err(f) => l.problem = Some(f.to_string()),
        }
    }
}

#[derive(Deserialize)]
struct Fernstand {
    #[serde(default)]
    daten: Option<String>,
    #[serde(default = "an")]
    sammeln: bool,
}

#[derive(Deserialize)]
struct Antwort {
    #[serde(default = "an")]
    sammeln: bool,
}

fn an() -> bool {
    true
}

pub(crate) fn lies<T: for<'a> Deserialize<'a>>(status: u16, text: &str) -> Result<T, Fehler> {
    if status != 200 {
        return Err(crate::fernkonten::absage(status, text));
    }
    serde_json::from_str(text).map_err(|e| Fehler::Dienst { grund: format!("Die Antwort ist unlesbar ({e}).") })
}

/// Wie die App den Dienst erreicht und womit sie die Zähler verschließt.
pub(crate) enum Weg {
    Spieler { fern: Fern, sitzung: String },
    Spielleitung { fern: Fern, anmeldung: String },
}

pub(crate) fn weg(zustand: &Zustand) -> Option<(Weg, Schluessel, String)> {
    let daten = zustand.datenordner().ok()?;
    if let Some(s) = sperre(&zustand.spieler).clone() {
        let z = daten.spielerzugang()?;
        let sitzung = crate::geraet::sitzung(zustand, &daten)?;
        return Some((Weg::Spieler { fern: Fern::neu(&z.adresse), sitzung }, s.schluessel.clone(), s.konto.als_str().to_string()));
    }
    sperre(&zustand.anmeldung).as_ref()?;
    let zugang = daten.dienstzugang().ok().flatten()?;
    let schluessel = daten.cloudschluessel_spielleitung()?;
    Some((Weg::Spielleitung { fern: Fern::neu(&zugang.adresse), anmeldung: format!("Bearer {}", zugang.schluessel) }, schluessel, "spielleitung".into()))
}

/// Holt den eigenen verschlossenen Stand vom Dienst und den Schalter.
pub(crate) fn hole(weg: &Weg, schluessel: &Schluessel, konto: &str) -> Result<(Option<sammler::Zaehlerstand>, bool), Fehler> {
    let f: Fernstand = match weg {
        Weg::Spieler { fern, sitzung } => {
            let (s, t) = fern.rufe_roh("GET", "/spieler/zaehler", format!("Sitzung {sitzung}"), None)?;
            lies(s, &t)?
        }
        Weg::Spielleitung { fern, anmeldung } => {
            let (s, t) = fern.rufe_roh("GET", "/admin/zaehler", anmeldung.clone(), None)?;
            #[derive(Deserialize)]
            struct Alle {
                #[serde(default)]
                spielleitung: Option<String>,
                #[serde(default = "an")]
                sammeln: bool,
            }
            let a: Alle = lies(s, &t)?;
            Fernstand { daten: a.spielleitung, sammeln: a.sammeln }
        }
    };
    Ok((f.daten.as_deref().and_then(|d| sammler::oeffne(schluessel, konto, d)), f.sammeln))
}

/// Schickt den Stand verschlossen zum Dienst; gibt den Schalter zurück.
pub(crate) fn sende(weg: &Weg, schluessel: &Schluessel, konto: &str, stand: &sammler::Zaehlerstand) -> Result<bool, Fehler> {
    let daten = json!({ "daten": sammler::versiegle(schluessel, konto, stand) });
    let (s, t) = match weg {
        Weg::Spieler { fern, sitzung } => fern.rufe_roh("PUT", "/spieler/zaehler", format!("Sitzung {sitzung}"), Some(daten))?,
        Weg::Spielleitung { fern, anmeldung } => fern.rufe_roh("PUT", "/admin/zaehler/eigen", anmeldung.clone(), Some(daten))?,
    };
    Ok(lies::<Antwort>(s, &t)?.sammeln)
}

/// Gleicht eine Zählerdatei mit dem Dienst ab: holen, zusammenführen und
/// zurückschicken, was der Dienst noch nicht hat. `true`, wenn sich die
/// Datei geändert hat.
pub(crate) fn gleiche_datei_ab(weg: &Weg, schluessel: &Schluessel, d: &mut Zaehlerdatei) -> Result<bool, Fehler> {
    let (fern, sammeln) = hole(weg, schluessel, &d.konto)?;
    let vorher = d.clone();
    d.sammeln = sammeln;
    if let Some(f) = &fern {
        d.stand.fuehre_zusammen(f);
    }
    if fern.as_ref() != Some(&d.stand) && !d.stand.geraete.is_empty() {
        d.sammeln = sende(weg, schluessel, &d.konto, &d.stand)?;
        d.gesendet = d.mein_stand();
    }
    Ok(*d != vorher)
}

/// Gleicht ab, ohne den Sammler während der Netzwege aufzuhalten: Er zählt
/// an seiner Datei weiter, und was vom Dienst kam, kommt danach dazu.
pub(crate) fn gleiche_ab(zustand: &Zustand) -> Result<(), Fehler> {
    sperre(&zustand.sammler).abgeglichen = Some(Instant::now());
    let Some((weg, schluessel, konto)) = weg(zustand) else { return Ok(()) };
    let Some(mut kopie) = mit_datei(zustand, |d, _| d.clone()) else { return Ok(()) };
    if kopie.konto != konto {
        return Ok(());
    }
    gleiche_datei_ab(&weg, &schluessel, &mut kopie)?;
    mit_datei(zustand, |d, geaendert| {
        if d.konto != kopie.konto {
            return;
        }
        let vorher = d.clone();
        d.stand.fuehre_zusammen(&kopie.stand);
        d.sammeln = kopie.sammeln;
        d.gesendet = kopie.gesendet;
        *geaendert |= *d != vorher;
    });
    speichere(zustand);
    Ok(())
}

/// Ein Konto beim Dienst: Kennung, Name und der Stand, oder nichts, wenn
/// er sich nicht öffnen ließ.
pub(crate) type Kontostand = (String, String, Option<sammler::Zaehlerstand>);

/// Die Jahre eines Kontos, das neueste zuerst, für die Seite „Spieler“ (0.6.13).
pub(crate) fn jahre_von(daten: &Datenordner, konto: &str) -> Result<Vec<Jahreswerte>, Fehler> {
    let Some(zugang) = daten.dienstzugang()? else { return Ok(vec![]) };
    let (alle, _) = alle_staende(daten, &Fern::neu(&zugang.adresse), &zugang)?;
    let stand = alle.into_iter().find(|(k, _, _)| k == konto).and_then(|(_, _, z)| z).unwrap_or_default();
    Ok(stand.jahre().into_iter().rev().map(|j| stand.jahr(&j).werte(&j, 0)).collect())
}

/// Alle Stände, die beim Dienst liegen, geöffnet mit den Kontoschlüsseln
/// dieses Datenordners, und der Schalter.
pub(crate) fn alle_staende(daten: &Datenordner, fern: &Fern, zugang: &Dienstzugang) -> Result<(Vec<Kontostand>, bool), Fehler> {
    let (s, t) = fern.rufe_roh("GET", "/admin/zaehler", format!("Bearer {}", zugang.schluessel), None)?;
    let v: serde_json::Value = lies(s, &t)?;
    let mut aus = Vec::new();
    for (konto, d) in v["konten"].as_object().into_iter().flatten() {
        let Some(d) = d.as_str() else { continue };
        match Kennung::parse(konto).map_err(|_| Fehler::KontoFehlt).and_then(|k| daten.oeffne_zaehler(&k, d)) {
            Ok((z, name)) => aus.push((konto.clone(), name, Some(z))),
            Err(_) => aus.push((konto.clone(), konto.clone(), None)),
        }
    }
    Ok((aus, v["sammeln"].as_bool().unwrap_or(true)))
}

/// Ob ein Fenster der App vorne ist und nicht klein gemacht.
fn vorne(app: &AppHandle) -> bool {
    app.webview_windows().values().any(|w| w.is_focused().unwrap_or(false) && !w.is_minimized().unwrap_or(false))
}

/// Ein Blick: zählt aktive Zeit, schreibt und gleicht ab, wenn es Zeit ist.
fn blick(app: &AppHandle) {
    let zustand = app.state::<Zustand>();
    let jetzt = Instant::now();
    let (vergangen, speichern, abgleichen) = {
        let mut l = sperre(&zustand.sammler);
        let gestartet = *l.gestartet.get_or_insert(jetzt);
        let vergangen = l.letzter_blick.map_or(0, |b| jetzt.duration_since(b).as_secs().min(HOECHSTENS_JE_BLICK));
        l.letzter_blick = Some(jetzt);
        let speichern = l.gespeichert.is_none_or(|g| jetzt.duration_since(g) >= SPEICHERN);
        let abgleichen = match l.abgeglichen {
            Some(a) => jetzt.duration_since(a) >= ABGLEICH,
            None => jetzt.duration_since(gestartet) >= ERSTER_ABGLEICH,
        };
        (vergangen, speichern, abgleichen)
    };
    if vergangen > 0 && vorne(app) {
        zaehle(&zustand, Ereignis::Aktiv(vergangen));
    }
    if speichern {
        speichere(&zustand);
    }
    if abgleichen {
        let ergebnis = gleiche_ab(&zustand);
        // Ohne Rätsel oder bei einem älteren Server gibt es hier nichts zu melden.
        let _ = crate::raetselbefehle::sende_offene(&zustand);
        let _ = crate::spielebefehle::sende_offene(&zustand);
        // Auch das nur nebenbei: Klappt es heute nicht, holt es der nächste Tag nach.
        let _ = crate::raetselbefehle::hebe_ergebnisse_auf(&zustand);
        sperre(&zustand.sammler).problem = ergebnis.err().map(|f| f.to_string());
    }
}

pub(crate) fn starte(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(BLICK);
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(std::sync::atomic::Ordering::Relaxed) {
                speichere(&zustand);
                return;
            }
            blick(&app);
        }
    });
}

/// Schreibt beim Beenden, was noch nicht auf der Platte ist.
pub(crate) fn zum_schluss(zustand: &Zustand) {
    speichere(zustand);
}

// ---------- Befehle für alle ----------

/// Ein Artikel war `sekunden` lang aktiv offen; `neu`, wenn er dabei zum
/// ersten Mal in diesem Öffnen die Lese-Schwelle von 10 Sekunden überschritt.
#[tauri::command]
pub(crate) async fn sammler_gelesen(zustand: State<'_, Zustand>, bereich: String, kennung: String, sekunden: u64, neu: bool) -> Result<(), Fehler> {
    let sekunden = sekunden.min(120);
    if sekunden == 0 && !neu {
        return Ok(());
    }
    let angaben = crate::wikibefehle::mit_bereich(&zustand, &bereich, |w, _, _| Ok(w.verzeichnis.finde_str(&kennung).map(|e| (e.titel.clone(), e.typ.clone(), e.unter.clone()))))?;
    let Some((titel, typ, unter)) = angaben else { return Ok(()) };
    if neu {
        mit_datei(&zustand, |d, geaendert| {
            d.merke_gelesen(&bereich, &kennung);
            *geaendert = true;
        });
    }
    zaehle(&zustand, Ereignis::Gelesen { bereich, kennung, titel, typ, unter, sekunden, neu });
    Ok(())
}

/// Ein zuletzt gelesener Artikel für die Schnellsuche.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Zuletzt {
    artikel: kaiserreich_kern::wiki::Kurz,
    kategorie: Option<String>,
}

/// Was man in einem Wiki zuletzt gelesen hat. Es zeigt nur, was der gerade
/// Angemeldete jetzt sehen darf.
#[tauri::command]
pub(crate) async fn sammler_zuletzt(zustand: State<'_, Zustand>, bereich: String) -> Result<Vec<Zuletzt>, Fehler> {
    let kennungen = mit_datei(&zustand, |d, _| d.zuletzt.get(&bereich).cloned()).flatten().unwrap_or_default();
    crate::wikibefehle::mit_bereich(&zustand, &bereich, |w, _, _| {
        Ok(kennungen
            .iter()
            .filter_map(|k| w.verzeichnis.finde_str(k))
            .map(|e| Zuletzt { artikel: w.kurz(e), kategorie: w.aufbau.kategorie(&e.typ).map(|c| c.name.clone()) })
            .collect())
    })
}

/// Die eigenen meistgelesenen Artikel eines Wikis für den Baustein „Oft
/// besucht“ (0.5.7), auch hier nur, was man jetzt sehen darf.
#[tauri::command]
pub(crate) async fn sammler_oft(zustand: State<'_, Zustand>, bereich: String) -> Result<Vec<Zuletzt>, Fehler> {
    let kennungen: Vec<String> = mit_datei(&zustand, |d, _| {
        let meist = d.stand.alles().werte("alle", usize::MAX).meistgelesen;
        meist.into_iter().filter(|g| g.bereich == bereich).map(|g| g.kennung).collect()
    })
    .unwrap_or_default();
    crate::wikibefehle::mit_bereich(&zustand, &bereich, |w, _, _| {
        Ok(kennungen
            .iter()
            .filter_map(|k| w.verzeichnis.finde_str(k))
            .take(sammler::ZULETZT_MAX)
            .map(|e| Zuletzt { artikel: w.kurz(e), kategorie: w.aufbau.kategorie(&e.typ).map(|c| c.name.clone()) })
            .collect())
    })
}

/// Der Kalender wurde geöffnet.
#[tauri::command]
pub(crate) fn sammler_kalender(zustand: State<'_, Zustand>) {
    zaehle(&zustand, Ereignis::Kalender);
}

/// Für die Statistik-Seite: die eigenen meistgelesenen Artikel eines
/// Bereichs und die eigene aktive Zeit.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct Eigenes {
    pub meistgelesen: Vec<sammler::Gelesen>,
    pub sekunden_gesamt: u64,
    pub sekunden_jahr: u64,
    pub sekunden_heute: u64,
    pub laengste_streak: usize,
}

pub(crate) fn eigenes(zustand: &Zustand, bereich: &str) -> Eigenes {
    let jetzt = kaiserreich_kern::nutzung::jetzt();
    let (tag, jahr) = sammler::tag_und_jahr(jetzt);
    mit_datei(zustand, |d, _| {
        let alles = d.stand.alles();
        let im_jahr = d.stand.jahr(&jahr);
        let mut meist = alles.werte("alle", usize::MAX).meistgelesen;
        meist.retain(|g| g.bereich == bereich);
        meist.truncate(kaiserreich_kern::wiki::statistik::RANGLISTE);
        let w = im_jahr.werte(&jahr, 0);
        Eigenes {
            meistgelesen: meist,
            sekunden_gesamt: alles.tage.values().map(|t| t.sekunden).sum(),
            sekunden_jahr: w.sekunden,
            sekunden_heute: im_jahr.tage.get(&tag).map_or(0, |t| t.sekunden),
            laengste_streak: w.laengste_streak,
        }
    })
    .unwrap_or_default()
}

// ---------- Für die Spielleitung ----------

fn nur_spielleitung(zustand: &Zustand) -> Result<Datenordner, Fehler> {
    if sperre(&zustand.anmeldung).is_none() || sperre(&zustand.spieler).is_some() {
        return Err(Fehler::NurSpielleitung);
    }
    zustand.datenordner()
}

/// Ein Konto im Jahresrückblick.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Teilnehmer {
    pub konto: String,
    pub name: String,
    pub werte: Jahreswerte,
    pub entdeckt: usize,
    /// Anteil am ganzen Wiki, in Prozent.
    pub anteil: f64,
    /// Plätze in den drei Wertungen, ab 1.
    pub platz_stunden: usize,
    pub platz_gelesen: usize,
    pub platz_entdeckt: usize,
    pub spielleitung: bool,
    /// Kaiserle (0.4.6).
    pub raetsel: Option<kaiserreich_kern::raetsel::Raetseljahr>,
    /// Ließ sich nicht öffnen (Konto gelöscht oder Schlüssel fehlt).
    pub unlesbar: bool,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Rueckblick {
    pub jahr: String,
    pub jahre: Vec<String>,
    pub sammeln: bool,
    pub artikel_im_wiki: usize,
    pub teilnehmer: Vec<Teilnehmer>,
    pub problem: Option<String>,
}

fn platz<T: PartialOrd>(alle: &[T], mein: &T) -> usize {
    1 + alle.iter().filter(|x| *x > mein).count()
}

/// Wie viele Artikel es im ganzen Wiki gibt, über alle Arbeitsbereiche.
fn artikel_im_wiki(zustand: &Zustand) -> usize {
    let Ok(daten) = zustand.datenordner() else { return 0 };
    let bereiche = daten.arbeitsbereiche().unwrap_or_default();
    bereiche
        .into_iter()
        .filter_map(|e| e.ergebnis.ok())
        .filter_map(|b| crate::wikibefehle::mit_bereich(zustand, b.angaben.id.als_str(), |w, _, _| Ok(w.verzeichnis.anzahl())).ok())
        .sum()
}

/// Die Gesamtansicht aller Spieler und der Spielleitung für ein Jahr.
#[tauri::command]
pub(crate) async fn jahresrueckblick(app: AppHandle, jahr: Option<String>) -> Result<Rueckblick, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let daten = nur_spielleitung(&zustand)?;
        let mut problem = gleiche_ab(&zustand).err().map(|f| f.to_string());
        let jetzt_jahr = sammler::tag_und_jahr(kaiserreich_kern::nutzung::jetzt()).1;
        let jahr = jahr.filter(|j| j.len() == 4 && j.bytes().all(|b| b.is_ascii_digit())).unwrap_or(jetzt_jahr);
        let gesamt = artikel_im_wiki(&zustand);
        let mut roh: Vec<(String, String, Option<sammler::Zaehlerstand>, bool)> = Vec::new();
        let (eigen, sammeln) = mit_datei(&zustand, |d, _| (d.stand.clone(), d.sammeln)).unwrap_or((Default::default(), true));
        roh.push(("spielleitung".into(), "Spielleitung".into(), Some(eigen), true));
        let mut raetsel = std::collections::BTreeMap::new();
        if let Ok(Some(zugang)) = daten.dienstzugang() {
            // Ein Server vor 0.4.6 kennt den Weg nicht; dann fehlt nur die Spalte.
            raetsel = crate::raetselbefehle::jahreswerte(&daten, &Fern::neu(&zugang.adresse), &format!("Bearer {}", zugang.schluessel), &jahr).unwrap_or_default();
            match alle_staende(&daten, &Fern::neu(&zugang.adresse), &zugang) {
                Ok((liste, _)) => roh.extend(liste.into_iter().map(|(k, n, z)| (k, n, z, false))),
                Err(f) => problem = Some(f.to_string()),
            }
        }
        let mut jahre: std::collections::BTreeSet<String> = roh.iter().filter_map(|r| r.2.as_ref()).flat_map(|z| z.jahre()).collect();
        jahre.insert(jahr.clone());
        let mut teilnehmer: Vec<Teilnehmer> = roh
            .into_iter()
            .map(|(konto, name, z, sl)| {
                let j = z.as_ref().map(|z| z.jahr(&jahr)).unwrap_or_default();
                let entdeckt = j.entdeckt().len();
                Teilnehmer {
                    raetsel: raetsel.remove(&konto),
                    konto,
                    name,
                    werte: j.werte(&jahr, 5),
                    entdeckt,
                    anteil: if gesamt > 0 { (entdeckt as f64 * 1000.0 / gesamt as f64).round() / 10.0 } else { 0.0 },
                    platz_stunden: 0,
                    platz_gelesen: 0,
                    platz_entdeckt: 0,
                    spielleitung: sl,
                    unlesbar: z.is_none(),
                }
            })
            .collect();
        let stunden: Vec<u64> = teilnehmer.iter().map(|t| t.werte.sekunden).collect();
        let gelesen: Vec<usize> = teilnehmer.iter().map(|t| t.werte.gelesene_artikel).collect();
        let entdeckt: Vec<usize> = teilnehmer.iter().map(|t| t.entdeckt).collect();
        for t in &mut teilnehmer {
            t.platz_stunden = platz(&stunden, &t.werte.sekunden);
            t.platz_gelesen = platz(&gelesen, &t.werte.gelesene_artikel);
            t.platz_entdeckt = platz(&entdeckt, &t.entdeckt);
        }
        teilnehmer.sort_by(|a, b| a.platz_stunden.cmp(&b.platz_stunden).then_with(|| a.name.cmp(&b.name)));
        Ok(Rueckblick { jahr, jahre: jahre.into_iter().rev().collect(), sammeln, artikel_im_wiki: gesamt, teilnehmer, problem })
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// Schaltet das Sammeln für alle ein oder aus. Die Apps der Spieler erfahren
/// es beim nächsten Abgleich (spätestens nach 10 Minuten).
#[tauri::command]
pub(crate) async fn jahresrueckblick_sammeln(app: AppHandle, an: bool) -> Result<bool, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let daten = nur_spielleitung(&zustand)?;
        let zugang = daten.dienstzugang()?.ok_or(Fehler::DienstFehlt)?;
        let (s, t) = Fern::neu(&zugang.adresse).rufe_roh("PUT", "/admin/zaehler/sammeln", format!("Bearer {}", zugang.schluessel), Some(json!({ "aus": !an })))?;
        let _: serde_json::Value = lies(s, &t)?;
        mit_datei(&zustand, |d, geaendert| {
            d.sammeln = an;
            *geaendert = true;
        });
        speichere(&zustand);
        Ok(an)
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// Die eigenen Zähler im Debug-Menü, zum Prüfen, dass richtig gezählt wird.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Zaehleransicht {
    pub konto: String,
    pub geraet: String,
    pub geraete: usize,
    pub sammeln: bool,
    pub stand: u64,
    pub gesendet: u64,
    pub problem: Option<String>,
    pub jahre: Vec<Jahreswerte>,
    /// Die letzten 14 Tage: Tag, aktive Sekunden, Lesungen, Notizen, Gespeichert, Kalender.
    pub tage: Vec<(String, sammler::Tag)>,
}

#[tauri::command]
pub(crate) fn zaehler_ansicht(zustand: State<'_, Zustand>) -> Result<Option<Zaehleransicht>, Fehler> {
    nur_spielleitung(&zustand)?;
    let problem = sperre(&zustand.sammler).problem.clone();
    Ok(mit_datei(&zustand, |d, _| {
        let jahre: Vec<Jahreswerte> = d.stand.jahre().into_iter().rev().map(|j| d.stand.jahr(&j).werte(&j, 10)).collect();
        let alles = d.stand.alles();
        Zaehleransicht {
            konto: d.konto.clone(),
            geraet: d.ich.clone(),
            geraete: d.stand.geraete.len(),
            sammeln: d.sammeln,
            stand: d.mein_stand(),
            gesendet: d.gesendet,
            problem,
            jahre,
            tage: alles.tage.into_iter().rev().take(14).collect(),
        }
    }))
}

// ---------- Wiki-Statistiken (Schritt 13) ----------

/// Die Statistik eines Arbeitsbereichs, wie der Betrachter ihn sieht, mit
/// dem, was der Sammler über ihn weiß (meistgelesen, eigene Zeit).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Statistikseite {
    #[serde(flatten)]
    pub statistik: kaiserreich_kern::wiki::statistik::Statistik,
    pub eigenes: Eigenes,
    pub spielleitung: bool,
}

#[tauri::command]
pub(crate) async fn wiki_statistik(app: AppHandle, id: String) -> Result<Statistikseite, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let sl = sperre(&zustand.betrachter).ist_spielleiter();
        let statistik = crate::wikibefehle::mit_bereich(&zustand, &id, |w, einst, _| Ok(w.statistik(sl, w.standardkalender(einst).as_ref())))?;
        Ok(Statistikseite { statistik, eigenes: eigenes(&zustand, &id), spielleitung: sl })
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// Die Artikel hinter einer Zahl der Statistik.
#[tauri::command]
pub(crate) async fn wiki_statistik_liste(app: AppHandle, id: String, auswahl: kaiserreich_kern::wiki::statistik::Auswahl) -> Result<Vec<kaiserreich_kern::wiki::Kurz>, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        if auswahl.nur_werkstatt() && !sperre(&zustand.betrachter).ist_spielleiter() {
            return Err(Fehler::NurSpielleitung);
        }
        crate::wikibefehle::mit_bereich(&zustand, &id, |w, einst, _| Ok(w.statistik_liste(&auswahl, w.standardkalender(einst).as_ref())))
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

/// Die Statistik als kurzer Text, etwa zum Einfügen bei einer KI.
#[tauri::command]
pub(crate) async fn wiki_statistik_text(app: AppHandle, id: String) -> Result<String, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let sl = sperre(&zustand.betrachter).ist_spielleiter();
        let name = zustand.datenordner()?.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()).find(|b| b.angaben.id.als_str() == id).map(|b| b.angaben.name).unwrap_or_default();
        crate::wikibefehle::mit_bereich(&zustand, &id, |w, einst, _| Ok(w.statistik(sl, w.standardkalender(einst).as_ref()).als_markdown(&name)))
    })
    .await
    .map_err(|e| Fehler::Dienst { grund: e.to_string() })?
}

#[cfg(test)]
#[path = "sammler_tests.rs"]
mod tests;
