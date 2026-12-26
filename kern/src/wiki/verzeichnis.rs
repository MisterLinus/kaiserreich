//! Das Verzeichnis aller Artikel eines Arbeitsbereichs: je Artikel die
//! Angaben, die Listen, Seitenleiste und Hierarchie brauchen.
//!
//! Es wird aus den Dateien errechnet und hält sich selbst aktuell: Bei jedem
//! Abruf werden nur Dateien neu gelesen, deren Größe oder Änderungszeit sich
//! geändert hat. Es lässt sich also jederzeit verwerfen und neu aufbauen.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use jiff::Timestamp;
use serde::Serialize;

use crate::artikel::Artikel;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::sicht::Sicht;

/// Ein Artikel, in dem einem Betrachter etwas eigens freigegeben ist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Freigabeeintrag {
    pub kennung: Kennung,
    pub titel: String,
    pub typ: String,
    /// Der ganze Artikel ist geheim und ihm freigegeben.
    pub artikel: bool,
    pub absaetze: usize,
    /// Feldwerte und Beziehungen.
    pub werte: usize,
}
use crate::zeit::Weltdatum;
use super::darstellung;
use super::suche::{Suchdaten, Suchindex};
use std::sync::Arc;

/// Wo im Bild die Mitte eines Ausschnitts liegt, in Prozent von links und oben.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, serde::Deserialize)]
pub struct Bildmitte {
    pub x: f32,
    pub y: f32,
    /// Wie nah der Ausschnitt ist (0.4.8): 1 bis 4. Fehlt er, füllt das Bild
    /// den Rahmen gerade aus wie bisher.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<f32>,
}

/// Näher als vierfach zeigt nur noch Bildpunkte.
pub const HOECHSTER_ZOOM: f32 = 4.0;

fn sauberer_zoom(zoom: Option<f32>) -> Option<f32> {
    zoom.filter(|z| z.is_finite()).map(|z| (z.clamp(1.0, HOECHSTER_ZOOM) * 100.0).round() / 100.0).filter(|z| *z > 1.0)
}

/// Schreibt den Bildausschnitt in den Kopf oder entfernt ihn.
pub fn lege_bildmitte(kopf: &mut crate::artikel::Kopf, mitte: Option<Bildmitte>) {
    let Some(m) = mitte else {
        kopf.weitere.remove("bildmitte");
        return;
    };
    let rund = |w: f32| (w.clamp(0.0, 100.0) * 10.0).round() / 10.0;
    let mut wert = serde_json::json!({ "x": rund(m.x), "y": rund(m.y) });
    if let Some(z) = sauberer_zoom(m.zoom) {
        wert["zoom"] = serde_json::json!(z);
    }
    kopf.weitere.insert("bildmitte".into(), wert);
}

/// Was das Verzeichnis über einen Artikel weiß.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Eintrag {
    pub kennung: Kennung,
    pub titel: String,
    /// Kennung der Kategorie.
    pub typ: String,
    pub unter: Option<String>,
    pub uebergeordnet: Option<Kennung>,
    /// Pfad im Medienordner des Arbeitsbereichs.
    pub bild: Option<String>,
    pub bildmitte: Option<Bildmitte>,
    pub stand: Option<String>,
    /// Der ganze Artikel ist nicht für alle sichtbar.
    pub nur_spielleitung: bool,
    /// Noch kein Spieler sieht ihn, auch keiner mit einer Freigabe (0.5.8).
    pub verschlossen: bool,
    /// Welche einzelnen Spieler und Gruppen ihn sehen (0.6.3).
    pub freigabe: Option<crate::sicht::Freigabe>,
    /// Mindestens ein Abschnitt oder eine Angabe ist nur für die Spielleitung.
    pub teils_geheim: bool,
    pub geaendert: Timestamp,
    pub beginn: Option<Weltdatum>,
    pub ende: Option<Weltdatum>,
    /// Pfad der Datei im Artikelordner.
    #[serde(skip)]
    pub datei: PathBuf,
    /// Kanka-Ordner und -Nummer, wenn der Artikel aus Kanka stammt.
    #[serde(skip)]
    pub kanka: Option<(String, u64)>,
    /// Bei Karten: die Kanka-Nummer des Ortes, zu dem die Karte gehört.
    #[serde(skip)]
    pub karte_zu_ort: Option<u64>,
    /// Der Kalender der Zeitangabe.
    #[serde(skip)]
    pub kalender: Option<Kennung>,
    /// Ist selbst ein Kalender (mit Regeln im Kopf oder aus Kanka).
    #[serde(skip)]
    pub ist_kalender: bool,
    /// Trägt einen Historikbaum.
    pub ist_historik: bool,
    /// Ein Lebewesen mit Status „tot“ oder einem Todesdatum.
    #[serde(skip)]
    pub tot: bool,
    /// Gilt in jedem Weltjahr.
    #[serde(skip)]
    pub zeitlos: bool,
    /// Die Artikel, auf die der Text verweist, je Ziel einmal.
    #[serde(skip)]
    pub verweise: Vec<Verweis>,
    /// Was die Suche über den Artikel wissen muss.
    #[serde(skip)]
    pub such: Arc<Suchdaten>,
    /// Wann der Artikel angelegt wurde (bei Kanka-Artikeln dort).
    #[serde(skip)]
    pub erstellt: Timestamp,
    /// Wörter im Text, so wie der Betrachter ihn sieht (Schritt 13).
    #[serde(skip)]
    pub woerter: u32,
    /// Ein Lebewesen mit Status „lebendig“.
    #[serde(skip)]
    pub lebendig: bool,
    /// Der ganze Artikel ist einzelnen Spielern oder Gruppen freigegeben.
    #[serde(skip)]
    pub auswahl: bool,
    /// Kennungen von Artikeln, die in diesem aufgegangen sind.
    #[serde(skip)]
    pub frueher: Vec<Kennung>,
    /// Ihre Titel, in derselben Reihenfolge.
    #[serde(skip)]
    pub fruehere_titel: Vec<String>,
}

/// Ein Verweis im Text eines Artikels auf einen anderen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verweis {
    pub ziel: Kennung,
    /// Er steht nur in Abschnitten, die nicht alle sehen dürfen.
    pub geheim: bool,
}

/// Sammelt die Verweise eines Artikels. Steht ein Ziel in einem offenen und
/// einem geheimen Abschnitt, gilt der Verweis als offen.
fn verweise(artikel: &Artikel) -> Vec<Verweis> {
    let mut aus: Vec<Verweis> = Vec::new();
    for a in &artikel.absaetze {
        let geheim = a.id.as_ref().and_then(|id| artikel.kopf.absaetze.get(id)).and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle);
        for ziel in darstellung::verweisziele(&a.text) {
            let Ok(ziel) = Kennung::parse(&ziel) else { continue };
            if ziel == artikel.kopf.id {
                continue;
            }
            match aus.iter_mut().find(|v| v.ziel == ziel) {
                Some(v) => v.geheim &= geheim,
                None => aus.push(Verweis { ziel, geheim }),
            }
        }
    }
    aus
}

impl Eintrag {
    fn aus(artikel: &Artikel, datei: PathBuf) -> Self {
        let k = &artikel.kopf;
        let kanka = k.herkunft.get("kanka");
        let kanka_ordner = kanka.and_then(|w| w["ordner"].as_str()).map(str::to_string);
        let kanka_nummer = kanka.and_then(|w| w["nummer"].as_u64());
        let karte_zu_ort = match kanka_ordner.as_deref() {
            Some("maps") => k.herkunft.get("daten").and_then(|d| d["location_id"].as_u64()),
            _ => None,
        };
        let teils_geheim = k.absaetze.values().any(|a| a.sicht.as_ref().is_some_and(|s| *s != Sicht::Alle))
            || k.felder.values().any(|f| match f {
                crate::artikel::Feld::Angaben(liste) => liste.iter().any(|a| a.sicht.as_ref().is_some_and(|s| *s != Sicht::Alle)),
                crate::artikel::Feld::Einfach(_) => false,
            });
        Self {
            kennung: k.id.clone(),
            titel: k.titel.clone(),
            typ: k.typ.clone(),
            unter: k.unter.clone().filter(|u| !u.trim().is_empty()),
            uebergeordnet: k.uebergeordnet.clone(),
            bild: k.bild.clone(),
            bildmitte: bildmitte(artikel),
            stand: k.stand.clone(),
            nur_spielleitung: k.sicht != Sicht::Alle,
            verschlossen: k.sicht.nur_spielleiter(),
            freigabe: k.sicht.freigabe().filter(|f| !f.ist_leer()),
            teils_geheim,
            // Für Listen und „Kürzlich geändert“ zählt der Inhalt.
            geaendert: k.inhalt_geaendert.unwrap_or(k.geaendert),
            beginn: k.zeit.as_ref().and_then(|z| z.von),
            ende: k.zeit.as_ref().and_then(|z| z.bis),
            datei,
            kanka: kanka_ordner.zip(kanka_nummer),
            karte_zu_ort,
            kalender: k.zeit.as_ref().and_then(|z| z.kalender.clone()),
            ist_historik: k.historik.is_some(),
            ist_kalender: k.weitere.contains_key("kalender") || k.herkunft.get("daten").is_some_and(crate::kalender::ist_kanka_kalender),
            tot: ist_tot(artikel),
            zeitlos: k.zeitlos,
            verweise: verweise(artikel),
            woerter: woerter(artikel),
            lebendig: ist_lebendig(artikel),
            auswahl: matches!(k.sicht, Sicht::Auswahl { .. }),
            erstellt: k.erstellt,
            frueher: k.frueher.iter().map(|f| f.kennung.clone()).collect(),
            fruehere_titel: k.frueher.iter().map(|f| f.titel.clone()).collect(),
            such: Arc::new(Suchdaten::aus(artikel)),
        }
    }
}

/// Die Wörter im Text, ohne Markdown-Zeichen und Verweisziele.
fn woerter(artikel: &Artikel) -> u32 {
    artikel.absaetze.iter().fold(0, |n, a| n.saturating_add(absatzwoerter(&a.text)))
}

pub(crate) fn absatzwoerter(text: &str) -> u32 {
    // Ein Verweis „[Name](artikel:kennung)“ zählt nur mit seinem Namen.
    text.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric) && !w.starts_with("](") && !w.starts_with("(artikel:")).count() as u32
}

/// Ein Lebewesen mit Status „lebendig“ (und ohne Todesdatum).
fn ist_lebendig(artikel: &Artikel) -> bool {
    let k = &artikel.kopf;
    let lebend = |w: &crate::artikel::Wert| match w {
        crate::artikel::Wert::Text(t) => t.trim().eq_ignore_ascii_case("lebendig"),
        crate::artikel::Wert::Liste(l) => l.iter().any(|t| t.trim().eq_ignore_ascii_case("lebendig")),
        _ => false,
    };
    k.typ == "lebewesen"
        && !ist_tot(artikel)
        && match k.felder.get("status") {
            Some(crate::artikel::Feld::Einfach(w)) => lebend(w),
            Some(crate::artikel::Feld::Angaben(liste)) => liste.iter().any(|a| lebend(&a.wert)),
            None => false,
        }
}

/// Ein Lebewesen gilt als tot, wenn sein Status „tot“ ist oder ein Todesdatum
/// eingetragen ist.
pub fn ist_tot(artikel: &Artikel) -> bool {
    let k = &artikel.kopf;
    if k.typ != "lebewesen" {
        return false;
    }
    let status_tot = match k.felder.get("status") {
        Some(crate::artikel::Feld::Einfach(w)) => wert_ist_tot(w),
        Some(crate::artikel::Feld::Angaben(liste)) => liste.iter().any(|a| wert_ist_tot(&a.wert)),
        None => false,
    };
    status_tot || k.zeit.as_ref().is_some_and(|z| z.bis.is_some())
}

fn wert_ist_tot(w: &crate::artikel::Wert) -> bool {
    match w {
        crate::artikel::Wert::Text(t) => t.trim().eq_ignore_ascii_case("tot"),
        crate::artikel::Wert::Liste(l) => l.iter().any(|t| t.trim().eq_ignore_ascii_case("tot")),
        _ => false,
    }
}

/// Die Bildmitte aus dem Kopf (`bildmitte: { x: 50, y: 30, zoom: 1.5 }`, x und y in Prozent).
pub fn bildmitte(artikel: &Artikel) -> Option<Bildmitte> {
    let wert = artikel.kopf.weitere.get("bildmitte")?;
    let x = wert["x"].as_f64()?;
    let y = wert["y"].as_f64()?;
    ((0.0..=100.0).contains(&x) && (0.0..=100.0).contains(&y)).then_some(Bildmitte { x: x as f32, y: y as f32, zoom: sauberer_zoom(wert["zoom"].as_f64().map(|z| z as f32)) })
}

/// Ein Name in der Form, in der Schlagworte verglichen werden.
pub(super) fn wortform(w: &str) -> String {
    let worte = w.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    worte.map(|w| super::verlinkung::stamm(&super::suche::grundform(w))).collect::<Vec<_>>().join(" ")
}

/// Steht der Name in einem dieser Texte? Beide als [`wortform`].
pub(super) fn steht_da(offen: &[String], wort: &str) -> bool {
    !wort.is_empty() && offen.iter().any(|o| format!(" {o} ").contains(&format!(" {wort} ")))
}

/// Hat die Spielleitung die Schlagworte selbst festgelegt? Listen mit
/// „abgeschlossen“ hat das Einlesen der Weltdaten festgeschrieben.
pub(super) fn selbst_gewaehlt(k: &crate::artikel::Kopf) -> bool {
    k.schlagworte_fest && !k.schlagworte.iter().any(|w| w.eq_ignore_ascii_case(super::weltdaten::ABGESCHLOSSEN))
}

/// Alles, was offen in einem Artikel steht und darum auch Schlagwort sein
/// darf, als [`wortform`]. `ziel` nennt zu einer Kennung Titel und
/// Unter-Kategorie eines Artikels, den der Betrachter kennt.
pub(super) fn offene_worte(a: &Artikel, aufbau: &crate::aufbau::Aufbau, ziel: &dyn Fn(&str) -> Option<(String, Option<String>)>) -> Vec<String> {
    let k = &a.kopf;
    let offen = |s: Option<&Sicht>| s.is_none_or(|s| *s == Sicht::Alle);
    let mut aus = vec![match &k.unter {
        Some(u) => wortform(u),
        None => aufbau.kategorie(&k.typ).map(|c| wortform(&c.name)).unwrap_or_default(),
    }];
    for x in a.absaetze.iter().filter(|x| offen(x.id.as_ref().and_then(|id| k.absaetze.get(id)).and_then(|x| x.sicht.as_ref()))) {
        aus.push(wortform(&darstellung::klartext(&x.text)));
        for (titel, unter) in darstellung::verweisziele(&x.text).iter().filter_map(|z| ziel(z)) {
            aus.push(wortform(&titel));
            aus.extend(unter.map(|u| wortform(&u)));
        }
    }
    for feld in k.felder.values() {
        let werte = match feld {
            crate::artikel::Feld::Einfach(w) => super::wert_texte(w),
            crate::artikel::Feld::Angaben(l) => l.iter().filter(|a| offen(a.sicht.as_ref())).flat_map(|a| super::wert_texte(&a.wert)).collect(),
        };
        aus.extend(werte.iter().map(|w| wortform(&ziel(w.trim()).map_or_else(|| w.clone(), |(t, _)| t))));
    }
    aus
}

#[derive(Clone)]
struct Stand {
    groesse: u64,
    zeit: Option<SystemTime>,
    eintrag: Option<Eintrag>,
}

/// Ein Artikel, der sich nicht lesen ließ.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Unlesbar {
    pub datei: String,
    pub grund: String,
}

#[derive(Default, Clone)]
pub struct Verzeichnis {
    ordner: PathBuf,
    dateien: HashMap<PathBuf, Stand>,
    nach_kennung: HashMap<Kennung, PathBuf>,
    /// Alte Kennungen zusammengeführter Artikel und wohin sie heute führen.
    /// Gibt es zu einer Kennung wieder einen Artikel, gilt der.
    aufgegangen: HashMap<Kennung, Kennung>,
    /// Je Ziel die Artikel, die im Text darauf verweisen, mit dem Geheimvermerk.
    rueckverweise: HashMap<Kennung, Vec<(Kennung, bool)>>,
    suchindex: Suchindex,
    unlesbar: Vec<Unlesbar>,
    /// Wann zuletzt abgeglichen wurde, mit dem Zähler der eigenen Änderungen.
    abgleich: Option<(std::time::Instant, u64)>,
    /// Zählt jede Änderung am Inhalt; daran erkennt eine Sicht, ob sie veraltet ist.
    stand_nr: u64,
    /// Nur in der Sicht eines Betrachters (siehe [`Verzeichnis::fuer`]): die
    /// Artikel, so wie er sie sehen darf. Gelesen wird dann nur von hier.
    gefiltert: Option<HashMap<Kennung, Artikel>>,
}

/// So lange gilt ein Abgleich, wenn die App seither nichts geschrieben hat.
const ABGLEICH_GILT: std::time::Duration = std::time::Duration::from_secs(2);

impl Verzeichnis {
    pub fn neu(artikel_ordner: impl Into<PathBuf>) -> Self {
        Self { ordner: artikel_ordner.into(), ..Default::default() }
    }

    pub fn ordner(&self) -> &Path {
        &self.ordner
    }

    /// Wie [`Verzeichnis::aktualisiere`], aber höchstens alle zwei Sekunden,
    /// außer die App hat seither selbst etwas geschrieben. So sieht jeder
    /// Abruf die eigenen Änderungen sofort, und fremde nach spätestens zwei
    /// Sekunden, ohne dass bei jedem Klick alle Dateien nachgesehen werden.
    pub fn aktualisiere_falls_noetig(&mut self) -> Ergebnis<()> {
        if let Some((wann, zaehler)) = self.abgleich
            && wann.elapsed() < ABGLEICH_GILT
            && zaehler == crate::ablage::aenderungen()
        {
            return Ok(());
        }
        self.aktualisiere()
    }

    /// Liest neue und geänderte Dateien ein und vergisst gelöschte.
    pub fn aktualisiere(&mut self) -> Ergebnis<()> {
        self.aktualisiere_mit(&mut |_, _| {})
    }

    /// Wie [`Verzeichnis::aktualisiere`]. `melde` bekommt immer wieder, wie
    /// viele der neu zu lesenden Artikel schon gelesen sind und wie viele es sind.
    pub fn aktualisiere_mit(&mut self, melde: &mut dyn FnMut(usize, usize)) -> Ergebnis<()> {
        let zaehler = crate::ablage::aenderungen();
        let ergebnis = self.gleiche_ab(melde);
        if ergebnis.is_ok() {
            self.abgleich = Some((std::time::Instant::now(), zaehler));
        }
        ergebnis
    }

    fn gleiche_ab(&mut self, melde: &mut dyn FnMut(usize, usize)) -> Ergebnis<()> {
        if self.gefiltert.is_some() {
            // Eine Sicht wird nicht nachgelesen, sondern neu gebildet.
            return Ok(());
        }
        let mut gefunden = Vec::new();
        if self.ordner.is_dir() {
            sammle(&self.ordner, &mut gefunden)?;
        }
        let mut neu: HashMap<PathBuf, Stand> = HashMap::with_capacity(gefunden.len());
        let mut unlesbar = Vec::new();
        let mut zu_lesen = Vec::new();
        let vorher = self.dateien.len();
        for (pfad, groesse, zeit) in gefunden {
            let relativ = pfad.strip_prefix(&self.ordner).unwrap_or(&pfad).to_path_buf();
            if let Some(alt) = self.dateien.remove(&relativ)
                && alt.groesse == groesse
                && alt.zeit == zeit
                && zeit.is_some()
            {
                if alt.eintrag.is_none() {
                    unlesbar.extend(self.unlesbar.iter().find(|u| Path::new(&u.datei) == relativ).cloned());
                }
                neu.insert(relativ, alt);
                continue;
            }
            zu_lesen.push((pfad, relativ, groesse, zeit));
        }
        // Neue und geänderte Dateien werden auf mehreren Kernen gelesen; das
        // erste Einlesen eines großen Bereichs geht so deutlich schneller.
        // Zwei Kerne bleiben frei, damit das Fenster flüssig bleibt.
        let kerne = std::thread::available_parallelism().map_or(1, |n| n.get()).saturating_sub(2).clamp(1, 8);
        let stueck = zu_lesen.len().div_ceil(kerne).max(1);
        let gesamt = zu_lesen.len();
        let fertig = std::sync::atomic::AtomicUsize::new(0);
        let gelesen: Vec<_> = std::thread::scope(|s| {
            let fertig = &fertig;
            let faeden: Vec<_> = zu_lesen
                .chunks(stueck)
                .map(|teil| {
                    s.spawn(move || {
                        teil.iter()
                            .map(|(pfad, ..)| {
                                let a = Artikel::lies_datei(pfad);
                                fertig.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                a
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            if gesamt > 0 {
                melde(0, gesamt);
                while !faeden.iter().all(|f| f.is_finished()) {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    melde(fertig.load(std::sync::atomic::Ordering::Relaxed), gesamt);
                }
                melde(gesamt, gesamt);
            }
            faeden.into_iter().flat_map(|f| f.join().expect("Lesen eines Artikels ist abgestürzt")).collect()
        });
        let zu_lesen_leer = zu_lesen.is_empty();
        for ((_, relativ, groesse, zeit), ergebnis) in zu_lesen.into_iter().zip(gelesen) {
            let eintrag = match ergebnis {
                Ok(a) => Some(Eintrag::aus(&a, relativ.clone())),
                Err(e) => {
                    unlesbar.push(Unlesbar { datei: relativ.to_string_lossy().replace('\\', "/"), grund: e.to_string() });
                    None
                }
            };
            neu.insert(relativ, Stand { groesse, zeit, eintrag });
        }
        // Etwas hat sich geändert, wenn Dateien neu gelesen wurden oder fehlen.
        let geaendert = !zu_lesen_leer || neu.len() != vorher || self.nach_kennung.is_empty();
        self.dateien = neu;
        self.unlesbar = unlesbar;
        // Tragen mehrere Dateien eine Kennung, gilt die mit der neuesten
        // Änderung, bei gleicher Zeit der erste Pfad.
        let mut eintraege: Vec<(&PathBuf, &Eintrag)> = self.dateien.iter().filter_map(|(p, s)| s.eintrag.as_ref().map(|e| (p, e))).collect();
        eintraege.sort_by(|(p, a), (q, b)| a.geaendert.cmp(&b.geaendert).then_with(|| q.cmp(p)));
        self.nach_kennung = eintraege.into_iter().map(|(p, e)| (e.kennung.clone(), p.clone())).collect();
        self.baue_aufgegangene();
        if !geaendert {
            // Nichts neu gelesen und nichts fort: Verweise und Suchindex stimmen noch.
            return Ok(());
        }
        self.stand_nr += 1;
        self.baue_verweise_und_suche();
        Ok(())
    }

    fn baue_aufgegangene(&mut self) {
        self.aufgegangen = self
            .dateien
            .values()
            .filter_map(|s| s.eintrag.as_ref())
            .flat_map(|e| e.frueher.iter().map(|f| (f, &e.kennung)))
            .filter(|(f, _)| !self.nach_kennung.contains_key(*f))
            .map(|(f, k)| (f.clone(), k.clone()))
            .collect();
    }

    /// Die Kennung, unter der ein Artikel heute steht: die eines
    /// zusammengeführten Artikels führt zu dem, in dem er aufging.
    pub fn echt<'k>(&'k self, kennung: &'k Kennung) -> &'k Kennung {
        self.aufgegangen.get(kennung).unwrap_or(kennung)
    }

    /// Das Verzeichnis der Verweise entsteht nach jeder Änderung ganz neu aus
    /// den Einträgen; es braucht keine eigene Datei und kann nie veralten.
    fn baue_verweise_und_suche(&mut self) {
        let mut rueck: HashMap<Kennung, Vec<(Kennung, bool)>> = HashMap::new();
        for e in self.dateien.values().filter_map(|s| s.eintrag.as_ref()) {
            for v in &e.verweise {
                let ziel = self.echt(&v.ziel);
                if *ziel == e.kennung {
                    continue;
                }
                // Alte und heutige Kennung im selben Text zählen einmal.
                let von = rueck.entry(ziel.clone()).or_default();
                match von.iter_mut().find(|(k, _)| *k == e.kennung) {
                    Some((_, geheim)) => *geheim &= v.geheim,
                    None => von.push((e.kennung.clone(), v.geheim)),
                }
            }
        }
        self.rueckverweise = rueck;
        self.suchindex = Suchindex::aus(self.dateien.values().filter_map(|s| s.eintrag.as_ref()));
    }

    /// Zählt jede Änderung am Inhalt des Verzeichnisses.
    pub fn stand_nr(&self) -> u64 {
        self.stand_nr
    }

    /// Ist dies die Sicht eines Betrachters?
    pub fn ist_sicht(&self) -> bool {
        self.gefiltert.is_some()
    }

    /// Alle Artikel ganz, mit ihrem Pfad: der Stoff, aus dem die Sicht eines
    /// Betrachters entsteht. Tragen mehrere Dateien eine Kennung, zählt für
    /// Spieler die engste Sichtbarkeit aller.
    fn auswahl_fuer(&self, betrachter: &crate::sicht::Betrachter) -> Vec<(PathBuf, Artikel)> {
        let mut weitere: HashMap<&Kennung, Vec<&PathBuf>> = HashMap::new();
        if !betrachter.ist_spielleiter() && !self.ist_sicht() {
            for (pfad, e) in self.dateien.iter().filter_map(|(p, s)| s.eintrag.as_ref().map(|e| (p, e))) {
                if self.nach_kennung.get(&e.kennung) != Some(pfad) {
                    weitere.entry(&e.kennung).or_default().push(pfad);
                }
            }
        }
        let mut aus = Vec::new();
        for (kennung, pfad) in &self.nach_kennung {
            let Ok(mut a) = self.lies(kennung) else { continue };
            for andere in weitere.get(kennung).into_iter().flatten() {
                match Artikel::lies_datei(&self.ordner.join(andere)) {
                    Ok(b) => a.verenge_nach(&b),
                    Err(_) => a.kopf.sicht = Sicht::Spielleiter,
                }
            }
            aus.push((pfad.clone(), a));
        }
        aus
    }

    /// Der Sichtfilter für alles (P-14): das Verzeichnis, so wie der
    /// Betrachter die Welt sehen darf. Artikel, die er nicht sieht, fehlen
    /// ganz; die übrigen sind nach [`Artikel::fuer_im`] gefiltert, und alles,
    /// was daraus errechnet wird (Verweise, Suche, Kalender, Listen), kennt nur
    /// noch das Gefilterte. Die Spielleitung bekommt eine Kopie des Ganzen.
    ///
    /// Die Sicht liest nichts mehr von der Platte nach und gibt keine
    /// Dateipfade heraus; schreiben lässt sich über sie nichts.
    pub fn fuer(&self, betrachter: &crate::sicht::Betrachter) -> Verzeichnis {
        let roh = self.auswahl_fuer(betrachter);
        let sichtbar: std::collections::HashSet<String> =
            roh.iter().filter(|(_, a)| betrachter.darf_sehen(&a.kopf.sicht)).map(|(_, a)| a.kopf.id.als_str().to_string()).collect();
        let alle: std::collections::HashSet<String> = roh.iter().map(|(_, a)| a.kopf.id.als_str().to_string()).collect();
        // Ein Verweis auf einen aufgegangenen Artikel gilt nur dem, der ihn sehen durfte.
        let mut aufgegangen: HashMap<String, bool> = HashMap::new();
        for (_, a) in &roh {
            for f in a.kopf.frueher.iter().filter(|f| !alle.contains(f.kennung.als_str())) {
                let sieht = sichtbar.contains(a.kopf.id.als_str()) && f.sicht.as_ref().is_none_or(|s| betrachter.darf_sehen(s));
                aufgegangen.insert(f.kennung.als_str().to_string(), sieht);
            }
        }
        // Was im Papierkorb liegt, ist für Spieler wie geheim. In welchen
        // Feldern Artikel stehen, sagt der Aufbau neben dem Artikelordner.
        let bereich = if betrachter.ist_spielleiter() { None } else { self.ordner.parent() };
        let korb = bereich.map(crate::papierkorb::Papierkorb::neu);
        let mut im_korb: std::collections::HashSet<String> = korb.iter().flat_map(|k| k.eintraege()).filter_map(|e| e.artikel).collect();
        let mut korbnamen: Vec<String> = Vec::new();
        for (_, kennung, name, datei) in korb.iter().flat_map(|k| k.artikel()) {
            let kopf = Artikel::lies_datei(&datei).ok().map(|a| a.kopf);
            im_korb.extend(kennung.or_else(|| kopf.as_ref().map(|k| k.id.to_string())));
            korbnamen.push(name);
            korbnamen.extend(kopf.into_iter().flat_map(|k| std::iter::once(k.titel).chain(k.namen)));
        }
        let aufbau = bereich
            .and_then(|b| crate::ablage::lies_text(&b.join(crate::aufbau::DATEI)).ok())
            .and_then(|t| crate::aufbau::Aufbau::aus_toml(&t).ok())
            .unwrap_or_default();
        let verweisfeld = |typ: Option<&str>, feld: &str| {
            let mut kategorien = aufbau.kategorien.iter().filter(|k| typ.is_none_or(|t| k.kennung == t));
            kategorien.any(|k| k.felder.iter().any(|f| f.kennung == feld && f.art == crate::aufbau::Feldart::Verweis))
        };
        let sicht = |k: &str| if sichtbar.contains(k) { Some(true) } else if alle.contains(k) { Some(false) } else { aufgegangen.get(k).copied().or_else(|| im_korb.contains(k).then_some(false)) };
        // Schlagworte zeigen nur, was der Betrachter kennt (0.4.8). Selbst
        // festgelegte bleiben, automatische müssen offen dastehen (0.4.9).
        // Beim Einlesen der Weltdaten festgeschriebene nennen keinen Artikel,
        // der geheim ist oder im Papierkorb liegt.
        let ziele: HashMap<String, (String, Option<String>)> =
            roh.iter().filter(|(_, a)| sichtbar.contains(a.kopf.id.als_str())).map(|(_, a)| (a.kopf.id.to_string(), (a.kopf.titel.clone(), a.kopf.unter.clone()))).collect();
        let ziel = |k: &str| ziele.get(k).cloned();
        let mut geheime_namen: std::collections::HashSet<String> = Default::default();
        if !betrachter.ist_spielleiter() {
            let offene_titel: std::collections::HashSet<String> = ziele.values().map(|(t, _)| wortform(t)).collect();
            geheime_namen.extend(korbnamen.iter().map(|n| wortform(n)).filter(|n| !offene_titel.contains(n)));
            geheime_namen.extend(roh.iter().filter(|(_, a)| !sichtbar.contains(a.kopf.id.als_str())).flat_map(|(_, a)| std::iter::once(&a.kopf.titel).chain(&a.kopf.namen)).map(|n| wortform(n)));
            geheime_namen.extend(roh.iter().flat_map(|(_, a)| &a.kopf.frueher).filter(|f| aufgegangen.get(f.kennung.als_str()) == Some(&false)).map(|f| wortform(&f.titel)));
        }
        let mut aus = Verzeichnis { ordner: self.ordner.clone(), stand_nr: self.stand_nr, gefiltert: Some(HashMap::new()), ..Default::default() };
        for (pfad, artikel) in roh {
            let Some(mut gefiltert) = artikel.fuer_welt(betrachter, &sicht, &verweisfeld) else { continue };
            if !betrachter.ist_spielleiter() && !gefiltert.kopf.schlagworte.is_empty() {
                let k = &gefiltert.kopf;
                let selbst = selbst_gewaehlt(k);
                let offen = if selbst { Vec::new() } else { offene_worte(&gefiltert, &aufbau, &ziel) };
                let darf = |w: &String| {
                    let t = w.trim();
                    if t.eq_ignore_ascii_case(super::weltdaten::ABGESCHLOSSEN) {
                        return true;
                    }
                    // Die Kennung eines Artikels, den er nicht sieht oder den
                    // es nicht mehr gibt, ist nie ein Wort.
                    let wie_kennung = !selbst && t.contains(|c: char| c.is_ascii_digit()) && Kennung::parse(t).is_ok();
                    if sicht(t).map_or(wie_kennung, |s| !s) {
                        return false;
                    }
                    let form = wortform(w);
                    selbst || steht_da(&offen, &form) || k.schlagworte_fest && !geheime_namen.contains(&form)
                };
                let bleibt: Vec<String> = k.schlagworte.iter().filter(|w| darf(w)).cloned().collect();
                gefiltert.kopf.schlagworte = bleibt;
            }
            let mut eintrag = Eintrag::aus(&gefiltert, pfad.clone());
            // Interne Angaben, die nie die Oberfläche erreichen, aus dem Ganzen.
            if let Some(ganz) = self.finde(&artikel.kopf.id) {
                eintrag.kanka = ganz.kanka.clone();
                eintrag.karte_zu_ort = ganz.karte_zu_ort;
            }
            aus.nach_kennung.insert(gefiltert.kopf.id.clone(), pfad.clone());
            aus.dateien.insert(pfad, Stand { groesse: 0, zeit: None, eintrag: Some(eintrag) });
            if let Some(m) = aus.gefiltert.as_mut() {
                m.insert(gefiltert.kopf.id.clone(), gefiltert);
            }
        }
        aus.baue_aufgegangene();
        aus.baue_verweise_und_suche();
        aus
    }

    /// Jeder Artikel so, wie ihn der Betrachter sehen darf, mit seinem Pfad
    /// im Artikelordner. Daraus entsteht das Spielerpaket (Schritt 10).
    pub fn fassungen(&self, betrachter: &crate::sicht::Betrachter) -> Vec<(PathBuf, Artikel)> {
        let sicht = self.fuer(betrachter);
        let Some(artikel) = &sicht.gefiltert else { return Vec::new() };
        let mut aus: Vec<(PathBuf, Artikel)> = sicht.nach_kennung.iter().filter_map(|(k, p)| artikel.get(k).map(|a| (p.clone(), a.clone()))).collect();
        aus.sort_by(|a, b| a.0.cmp(&b.0));
        aus
    }

    /// Was einem Betrachter außer dem Offenen eigens freigegeben ist
    /// (Schritt 9): geheime Artikel, Absätze und Feldwerte, die er trotzdem
    /// sieht, je Artikel. Für die Übersicht „Was sieht …“ der Spielleitung.
    pub fn freigaben_fuer(&self, betrachter: &crate::sicht::Betrachter) -> Vec<Freigabeeintrag> {
        let frei = |s: &Sicht| matches!(s, Sicht::Auswahl { .. }) && betrachter.darf_sehen(s);
        let mut aus = Vec::new();
        for (_, a) in self.auswahl_fuer(betrachter) {
            if !betrachter.darf_sehen(&a.kopf.sicht) {
                continue;
            }
            let artikel = frei(&a.kopf.sicht);
            let absaetze = a.kopf.absaetze.values().filter(|x| x.sicht.as_ref().is_some_and(frei)).count();
            let werte = a
                .kopf
                .felder
                .values()
                .map(|f| match f {
                    crate::artikel::kopf::Feld::Angaben(l) => l.iter().filter(|x| x.sicht.as_ref().is_some_and(frei)).count(),
                    crate::artikel::kopf::Feld::Einfach(_) => 0,
                })
                .sum::<usize>()
                + a.kopf.beziehungen.iter().filter(|b| b.sicht.as_ref().is_some_and(frei)).count();
            if artikel || absaetze > 0 || werte > 0 {
                aus.push(Freigabeeintrag { kennung: a.kopf.id.clone(), titel: a.kopf.titel.clone(), typ: a.kopf.typ.clone(), artikel, absaetze, werte });
            }
        }
        aus.sort_by_key(|e| e.titel.to_lowercase());
        aus
    }

    /// Alle lesbaren Artikel, in keiner festen Reihenfolge.
    pub fn eintraege(&self) -> impl Iterator<Item = &Eintrag> {
        self.dateien.values().filter_map(|s| s.eintrag.as_ref())
    }

    pub fn finde(&self, kennung: &Kennung) -> Option<&Eintrag> {
        self.dateien.get(self.nach_kennung.get(self.echt(kennung))?)?.eintrag.as_ref()
    }

    pub fn finde_str(&self, kennung: &str) -> Option<&Eintrag> {
        self.finde(&Kennung::parse(kennung).ok()?)
    }

    /// Die Artikel, die im Text auf diesen verweisen, mit dem Geheimvermerk.
    pub fn rueckverweise(&self, kennung: &Kennung) -> &[(Kennung, bool)] {
        self.rueckverweise.get(self.echt(kennung)).map_or(&[], Vec::as_slice)
    }

    /// Der Index aller Wörter für die Suche.
    pub fn suchindex(&self) -> &Suchindex {
        &self.suchindex
    }

    pub fn anzahl(&self) -> usize {
        self.nach_kennung.len()
    }

    pub fn unlesbar(&self) -> &[Unlesbar] {
        &self.unlesbar
    }

    /// Kennungen, die mehr als eine Datei tragen, mit den Dateien (relativ,
    /// sortiert). Die App zeigt von ihnen nur eine.
    pub fn doppelte_kennungen(&self) -> Vec<(Kennung, Vec<String>)> {
        let mut nach: HashMap<&Kennung, Vec<String>> = HashMap::new();
        for (pfad, stand) in &self.dateien {
            if let Some(e) = &stand.eintrag {
                nach.entry(&e.kennung).or_default().push(pfad.to_string_lossy().replace('\\', "/"));
            }
        }
        let mut aus: Vec<(Kennung, Vec<String>)> = nach
            .into_iter()
            .filter(|(_, d)| d.len() > 1)
            .map(|(k, mut d)| {
                d.sort();
                (k.clone(), d)
            })
            .collect();
        aus.sort_by(|a, b| a.0.cmp(&b.0));
        aus
    }

    /// Der volle Pfad der Datei eines Artikels. In der Sicht eines
    /// Betrachters gibt es keine Pfade: Wer dort liest, bekommt nur das
    /// Gefilterte, und schreiben lässt sich darüber nichts.
    pub fn datei(&self, kennung: &Kennung) -> Option<PathBuf> {
        if self.gefiltert.is_some() {
            return None;
        }
        self.nach_kennung.get(self.echt(kennung)).map(|p| self.ordner.join(p))
    }

    /// Liest einen Artikel ganz, in der Sicht eines Betrachters so, wie er
    /// ihn sehen darf.
    pub fn lies(&self, kennung: &Kennung) -> Ergebnis<Artikel> {
        if let Some(m) = &self.gefiltert {
            return m.get(self.echt(kennung)).cloned().ok_or_else(|| Fehler::ArtikelFehlt(kennung.als_str().to_string()));
        }
        let datei = self.datei(kennung).ok_or_else(|| Fehler::ArtikelFehlt(kennung.als_str().to_string()))?;
        Artikel::lies_datei(&datei)
    }
}

fn sammle(ordner: &Path, aus: &mut Vec<(PathBuf, u64, Option<SystemTime>)>) -> Ergebnis<()> {
    for e in fs::read_dir(ordner).map_err(Fehler::datei(ordner))? {
        let e = e.map_err(Fehler::datei(ordner))?;
        let pfad = e.path();
        let art = e.file_type().map_err(Fehler::datei(&pfad))?;
        if art.is_dir() {
            sammle(&pfad, aus)?;
        } else if art.is_file() && pfad.extension().is_some_and(|x| x.eq_ignore_ascii_case("md")) {
            let meta = e.metadata().map_err(Fehler::datei(&pfad))?;
            aus.push((pfad, meta.len(), meta.modified().ok()));
        }
    }
    Ok(())
}
