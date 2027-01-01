//! Kaiserle (0.4.6): jeden Tag ein Ort und ein Charakter zum Raten.
//!
//! Die App der Spielleitung legt die Lösungen mindestens 90 Tage im Voraus
//! fest ([`Raetselplan`], `raetselplan.dat` im Arbeitsbereich). Jeder Spieler
//! bekommt mit dem normalen Abgleich eine [`Fassung`] davon (`raetsel.dat`):
//! die Tage mit ihren Hinweisen und eine Tabelle mit den Angaben aller
//! ratbaren Artikel. So haben alle dasselbe Rätsel, auch offline.
//!
//! Alle Angaben stammen aus der Sicht eines Zuschauers, also nur aus dem, was
//! wirklich alle sehen dürfen. Beide Dateien sind verschlossen, damit die
//! Lösung nicht beim Stöbern im Ordner ins Auge fällt. Ein Schutz gegen
//! jemanden, der die App zerlegt, ist das nicht.
//!
//! Der [`Spielstand`] liegt je Konto unter `.app/raetsel` auf dem Gerät. Beendete und
//! angefangene Spiele gehen verschlossen zum Dienst (`dienst/src/raetsel.rs`).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::artikel::Hauptteil;
use crate::aufbau::Aufbau;
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::krypto::{self, Schluessel};
use crate::wiki::suche::{Suchdaten, grundform, grundzeichen};
use crate::wiki::{Verzeichnis, listen};

mod tipps;
pub use tipps::{Einlesebericht, Quelltipp, TIPPDATEI, Tippdatei, Tipplage, Tippstand};
pub(crate) use tipps::vereine_tippdatei;

/// Der ganze Plan, nur bei der Spielleitung.
pub const PLANDATEI: &str = "raetselplan.dat";
/// Was ein Spieler bekommt.
pub const SPIELERDATEI: &str = "raetsel.dat";
pub const VERSUCHE: usize = 5;
/// So weit reicht der Vorrat mindestens, gezählt ab morgen.
pub const VORRAT: i64 = 90;
/// Beim Auffüllen kommt eine Woche dazu, damit nicht jeden Tag eine neue
/// Fassung an alle geht.
const AUFFUELLEN: i64 = VORRAT + 7;
/// Ab so vielen Wörtern im Haupttext kann ein Artikel Lösung sein.
pub const MINDESTWOERTER: u32 = 50;
/// In so vielen anderen Artikeln muss er vorkommen (Linus, 22.12.2026).
pub const MINDESTERWAEHNUNGEN: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Raetselart {
    Charakter,
    Ort,
}

pub const ARTEN: [Raetselart; 2] = [Raetselart::Charakter, Raetselart::Ort];
const LAENDER: &str = "Länder";

impl Raetselart {
    pub fn wort(self) -> &'static str {
        match self {
            Raetselart::Charakter => "charakter",
            Raetselart::Ort => "ort",
        }
    }

    /// Kategorie und Unter-Kategorien, aus denen geraten wird.
    pub(crate) fn auswahl(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Raetselart::Charakter => ("lebewesen", &["NPC", "Spieler Charakter", "Gottheit", "Tiefenwesen", "Drache"]),
            Raetselart::Ort => ("welt", &[LAENDER, "Orte", "Mystisches"]),
        }
    }
}

// ---------- Tage ----------

/// Der Tag in Deutschland, unabhängig von der Zeitzone des Geräts. Die
/// Sommerzeit gilt vom letzten Sonntag im März bis zum letzten Sonntag im
/// Oktober, jeweils 1 Uhr Weltzeit; so braucht auch der Dienst keine
/// Zeitzonendaten.
pub fn heute(zeit: jiff::Timestamp) -> String {
    let utc = jiff::tz::TimeZone::UTC.to_datetime(zeit);
    let umstellung = |monat: i8| {
        let letzter = jiff::civil::date(utc.year(), monat, 31);
        let zurueck = i64::from(letzter.weekday().to_sunday_zero_offset());
        letzter.saturating_sub(jiff::Span::new().days(zurueck)).at(1, 0, 0, 0)
    };
    let sommer = utc >= umstellung(3) && utc < umstellung(10);
    utc.saturating_add(jiff::Span::new().hours(if sommer { 2 } else { 1 })).date().to_string()
}

/// Der Tag `n` Tage nach `tag`. Unlesbares bleibt, wie es ist.
pub fn tag_plus(tag: &str, n: i64) -> String {
    tag.parse::<jiff::civil::Date>().map_or_else(|_| tag.to_string(), |d| d.saturating_add(jiff::Span::new().days(n)).to_string())
}

// ---------- Was über einen Artikel gilt ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Werte {
    pub titel: String,
    /// Die Unter-Kategorie.
    pub typ: String,
    /// Nur bei Orten: Stadt, Akademie und so weiter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Bei Charakteren das Volk, bei Orten das Land.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zugehoerig: Vec<String>,
    /// Wörter im Haupttext, ohne Beiträge.
    pub woerter: u32,
    /// Verschiedene Artikel, auf die der Haupttext verweist.
    pub verlinkungen: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kandidat {
    pub werte: Werte,
    pub geeignet: bool,
}

/// Alle Artikel der beiden Arten, die alle sehen dürfen.
pub type Bestand = BTreeMap<Raetselart, BTreeMap<String, Kandidat>>;

/// `offen` ist die Sicht eines Zuschauers auf `ganz`.
pub fn bestand(ganz: &Verzeichnis, offen: &Verzeichnis, aufbau: &Aufbau) -> Bestand {
    let mut aus = Bestand::new();
    for art in ARTEN {
        let (typ, unter) = art.auswahl();
        let Some(kategorie) = aufbau.kategorie(typ) else { continue };
        // Unter-Kategorien können umbenannt sein.
        let unter: Vec<String> = unter.iter().map(|u| kategorie.unter_heute(u).to_string()).collect();
        let offenes_feld = |f: &str| !kategorie.felder.iter().any(|d| d.kennung == f && d.geheim);
        let mut alle = BTreeMap::new();
        for e in offen.eintraege().filter(|e| e.typ == typ && e.unter.as_ref().is_some_and(|u| unter.contains(u))) {
            let Some((woerter, mut ziele)) = haupttext(ganz, offen, &e.kennung) else { continue };
            ziele.remove(e.kennung.als_str());
            let werte_von = |such: &Suchdaten, feld: &str| -> Vec<String> {
                such.angaben.iter().filter(|a| a.feld == feld && !a.geheim && offenes_feld(feld)).map(|a| a.wert.trim().to_string()).filter(|w| !w.is_empty()).collect()
            };
            let zugehoerig = match art {
                Raetselart::Charakter => {
                    let mut v: Vec<String> = werte_von(&e.such, "volk").iter().filter_map(|k| offen.finde_str(k)).map(|v| v.titel.clone()).collect();
                    v.sort();
                    v.dedup();
                    v
                }
                Raetselart::Ort => land(offen, e, kategorie.unter_heute(LAENDER)).into_iter().collect(),
            };
            let erwaehnt: HashSet<&Kennung> = offen.rueckverweise(&e.kennung).iter().map(|(k, _)| k).filter(|k| **k != e.kennung).collect();
            let werte = Werte {
                titel: e.titel.clone(),
                typ: e.unter.clone().unwrap_or_default(),
                art: if art == Raetselart::Ort { werte_von(&e.such, "art").into_iter().next() } else { None },
                status: werte_von(&e.such, "status").into_iter().next(),
                zugehoerig,
                woerter,
                verlinkungen: ziele.len() as u32,
            };
            alle.insert(e.kennung.als_str().to_string(), Kandidat { geeignet: woerter >= MINDESTWOERTER && erwaehnt.len() >= MINDESTERWAEHNUNGEN, werte });
        }
        aus.insert(art, alle);
    }
    aus
}

/// Wörter und Verweisziele im Haupttext, wie ihn alle sehen, ohne Listen und
/// Beiträge.
pub(crate) fn haupttext(ganz: &Verzeichnis, offen: &Verzeichnis, kennung: &Kennung) -> Option<(u32, BTreeSet<String>)> {
    let (artikel, voll) = (offen.lies(kennung).ok()?, ganz.lies(kennung).ok()?);
    let haupt = Hauptteil::von(&voll).teile(&artikel);
    let (mut woerter, mut ziele) = (0u32, BTreeSet::new());
    for (a, _) in artikel.absaetze.iter().zip(haupt).filter(|(a, h)| *h && !listen::ist_liste(&a.text)) {
        woerter = woerter.saturating_add(crate::wiki::verzeichnis::absatzwoerter(&a.text));
        ziele.extend(verweisziele(&a.text));
    }
    Some((woerter, ziele))
}

fn verweisziele(text: &str) -> Vec<String> {
    text.split("](artikel:").skip(1).filter_map(|r| r.split([')', '#', ' ']).next()).filter(|k| !k.is_empty()).map(str::to_string).collect()
}

/// Das Land, in dem ein Ort liegt, über seine Oberartikel. Ein Land selbst
/// hat keines.
fn land(offen: &Verzeichnis, e: &crate::wiki::Eintrag, laender: &str) -> Option<String> {
    if e.unter.as_deref() == Some(laender) {
        return None;
    }
    let mut gesehen = HashSet::new();
    let mut k = e.uebergeordnet.clone();
    while let Some(o) = k.filter(|k| gesehen.insert(k.clone())).and_then(|k| offen.finde(&k)) {
        if o.typ == "welt" && o.unter.as_deref() == Some(laender) {
            return Some(o.titel.clone());
        }
        k = o.uebergeordnet.clone();
    }
    None
}

// ---------- Der Plan der Spielleitung ----------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Loesung {
    pub kennung: String,
    /// Beim Festlegen eingefroren, damit die Hinweise bei allen gleich sind.
    pub werte: Werte,
    /// Tipps aus dem Artikel (0.5.5). Ohne sie gelten die Hinweise aus den
    /// Angaben, wie bei jeder älteren App.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tipps: Vec<Quelltipp>,
}

/// Die Rätsel eines Tages. Fehlt eine Art, entfällt sie an dem Tag.
pub type Tag = BTreeMap<Raetselart, Loesung>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Raetselplan {
    /// Damit verschließen die Apps ihre Ergebnisse (Hex).
    schluessel: String,
    pub tage: BTreeMap<String, Tag>,
    /// Was in dieser Runde schon dran war.
    #[serde(default)]
    runde: BTreeMap<Raetselart, BTreeSet<String>>,
    #[serde(default)]
    pub ausgeschlossen: BTreeSet<String>,
    /// Wann der Haken zuletzt gesetzt oder entfernt wurde (Millisekunden),
    /// damit zwei Geräte ihre Haken vereinen können.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    hakenzeit: BTreeMap<String, u64>,
}

impl Default for Raetselplan {
    fn default() -> Self {
        Self { schluessel: hex(&krypto::zufall::<32>()), tage: BTreeMap::new(), runde: BTreeMap::new(), ausgeschlossen: BTreeSet::new(), hakenzeit: BTreeMap::new() }
    }
}

pub(crate) fn wuerfle(n: usize) -> usize {
    (u64::from_le_bytes(krypto::zufall::<8>()) % n.max(1) as u64) as usize
}

impl Raetselplan {
    /// Setzt oder entfernt „Nicht als Rätsel verwenden“. Wahr, wenn sich etwas änderte.
    fn setze_haken(&mut self, kennung: &str, aus: bool, zeit: u64) -> bool {
        let geaendert = if aus { self.ausgeschlossen.insert(kennung.to_string()) } else { self.ausgeschlossen.remove(kennung) };
        if geaendert {
            self.hakenzeit.insert(kennung.to_string(), zeit);
        }
        geaendert
    }

    /// Übernimmt die Haken eines anderen Geräts: Je Artikel gilt die letzte
    /// Änderung; ist sie auf beiden Seiten unbekannt, bleibt jeder Haken.
    fn vereine_haken(&mut self, andere: &Raetselplan) {
        let alle: BTreeSet<String> = andere.ausgeschlossen.iter().chain(andere.hakenzeit.keys()).cloned().collect();
        for k in alle {
            let zeit = |p: &Raetselplan| p.hakenzeit.get(&k).copied().unwrap_or(0);
            let (hier, dort) = (zeit(self), zeit(andere));
            if dort > hier {
                self.hakenzeit.insert(k.clone(), dort);
                if andere.ausgeschlossen.contains(&k) { self.ausgeschlossen.insert(k) } else { self.ausgeschlossen.remove(&k) };
            } else if (hier, dort) == (0, 0) {
                self.ausgeschlossen.insert(k);
            }
        }
    }

    /// Bringt den Plan auf den Stand des Bestands und füllt den Vorrat auf.
    /// Festgelegte Tage bleiben, solange ihr Artikel für alle sichtbar ist.
    /// Hat eine Art Tipps aus den Artikeln, wird nur noch Lösung, was welche
    /// hat. Das Rätsel von heute bekommt nie neue.
    pub fn pflege(&mut self, bestand: &Bestand, lage: &Tipplage, heute: &str) {
        let leer = BTreeMap::new();
        for l in self.tage.values_mut().flat_map(|t| t.values_mut()) {
            lage.streiche_verborgene(&mut l.tipps);
        }
        // Vergangene Tage nennen nichts, was inzwischen geheim ist.
        for (_, t) in self.tage.range_mut(..heute.to_string()) {
            for (art, l) in t.iter_mut().filter(|(_, l)| l.werte != Werte::default()) {
                if !bestand.get(art).is_some_and(|a| a.contains_key(&l.kennung)) {
                    l.werte = Werte::default();
                    l.tipps.clear();
                }
            }
        }
        for art in ARTEN {
            let alle = bestand.get(&art).unwrap_or(&leer);
            let mit_tipps = lage.aktiv(alle, &self.ausgeschlossen);
            let betroffen: Vec<String> = self.tage.range(heute.to_string()..).map(|(t, _)| t.clone()).collect();
            for tag in betroffen {
                let ist_heute = tag == heute;
                let Some(l) = self.tage.get_mut(&tag).and_then(|t| t.get_mut(&art)) else {
                    // Was heute entfiel, bleibt so; ein künftiger Tag bekommt noch etwas.
                    if !ist_heute {
                        self.setze_neu(&tag, art, alle, lage);
                    }
                    continue;
                };
                match alle.get(&l.kennung) {
                    Some(k) => {
                        // Was inzwischen niemand mehr sehen soll, verrät auch der Hinweis nicht.
                        let w = &mut l.werte;
                        w.status = w.status.take().filter(|_| k.werte.status.is_some());
                        w.art = w.art.take().filter(|_| k.werte.art.is_some());
                        w.zugehoerig.retain(|z| k.werte.zugehoerig.contains(z));
                        w.titel.clone_from(&k.werte.titel);
                        if ist_heute {
                            continue;
                        }
                        let tipps = lage.tipps(&l.kennung).filter(|_| mit_tipps);
                        l.tipps = tipps.cloned().unwrap_or_default();
                        if self.ausgeschlossen.contains(&l.kennung) {
                            self.setze_neu(&tag, art, alle, lage);
                        } else if mit_tipps && tipps.is_none() {
                            // Er kommt wieder in Frage, sobald er Tipps hat.
                            let kennung = l.kennung.clone();
                            self.runde.entry(art).or_default().remove(&kennung);
                            self.setze_neu(&tag, art, alle, lage);
                        }
                    }
                    None if ist_heute => {
                        self.tage.get_mut(&tag).expect("eben gelesen").remove(&art);
                    }
                    None => self.setze_neu(&tag, art, alle, lage),
                }
            }
        }
        let letzter = self.tage.keys().next_back().cloned().unwrap_or_default();
        if letzter < tag_plus(heute, VORRAT) {
            for n in 0..=AUFFUELLEN {
                let tag = tag_plus(heute, n);
                if self.tage.contains_key(&tag) {
                    continue;
                }
                self.tage.insert(tag.clone(), Tag::new());
                for art in ARTEN {
                    self.setze_neu(&tag, art, bestand.get(&art).unwrap_or(&leer), lage);
                }
            }
            // Vergangenes braucht seine Angaben nicht mehr.
            let alt = tag_plus(heute, -14);
            for (_, t) in self.tage.range_mut(..alt) {
                t.values_mut().for_each(|l| l.werte = Werte::default());
            }
            for (_, t) in self.tage.range_mut(..heute.to_string()) {
                t.values_mut().for_each(|l| l.tipps.clear());
            }
        }
    }

    /// Lost eine neue Lösung für einen Tag aus. Wiederholt wird erst, wenn
    /// alle geeigneten dran waren, und dann nicht gleich die letzten.
    fn setze_neu(&mut self, tag: &str, art: Raetselart, alle: &BTreeMap<String, Kandidat>, lage: &Tipplage) {
        let mit_tipps = lage.aktiv(alle, &self.ausgeschlossen);
        let taugt = |k: &str, x: &Kandidat| x.geeignet && !self.ausgeschlossen.contains(k) && (!mit_tipps || lage.tipps(k).is_some());
        let geeignet: Vec<&String> = alle.iter().filter(|(k, x)| taugt(k, x)).map(|(k, _)| k).collect();
        let runde = self.runde.entry(art).or_default();
        let mut frei: Vec<&String> = geeignet.iter().copied().filter(|k| !runde.contains(*k)).collect();
        if frei.is_empty() {
            runde.clear();
            frei.clone_from(&geeignet);
        }
        let zuletzt: HashSet<&str> = self.tage.range(..tag.to_string()).rev().filter_map(|(_, t)| t.get(&art)).map(|l| l.kennung.as_str()).take(geeignet.len() / 4).collect();
        if frei.iter().any(|k| !zuletzt.contains(k.as_str())) {
            frei.retain(|k| !zuletzt.contains(k.as_str()));
        }
        let gewaehlt = (!frei.is_empty()).then(|| frei[wuerfle(frei.len())].clone());
        let Some(t) = self.tage.get_mut(tag) else { return };
        match gewaehlt {
            Some(k) => {
                self.runde.entry(art).or_default().insert(k.clone());
                let tipps = lage.tipps(&k).filter(|_| mit_tipps).cloned().unwrap_or_default();
                t.insert(art, Loesung { werte: alle[&k].werte.clone(), tipps, kennung: k });
            }
            None => {
                t.remove(&art);
            }
        }
    }

    /// Was alle bekommen: die Tage und die Angaben aller Artikel, die Lösung
    /// sein können oder es bald sind.
    pub fn fassung(&self, bestand: &Bestand) -> Fassung {
        let mut artikel = BTreeMap::new();
        for (art, alle) in bestand {
            let geplant: HashSet<&str> = self.tage.values().filter_map(|t| t.get(art)).map(|l| l.kennung.as_str()).collect();
            let ratbar = alle.iter().filter(|(k, x)| geplant.contains(k.as_str()) || x.geeignet && !self.ausgeschlossen.contains(*k));
            artikel.insert(*art, ratbar.map(|(k, x)| (k.clone(), x.werte.clone())).collect());
        }
        let mut tage = self.tage.clone();
        // Woher ein Tipp stammt, geht nur die Spielleitung etwas an.
        tage.values_mut().flat_map(|t| t.values_mut()).flat_map(|l| &mut l.tipps).for_each(|t| t.quellen.clear());
        Fassung { schluessel: self.schluessel.clone(), tage, artikel }
    }
}

// ---------- Was jede App zum Spielen braucht ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fassung {
    schluessel: String,
    pub tage: BTreeMap<String, Tag>,
    pub artikel: BTreeMap<Raetselart, BTreeMap<String, Werte>>,
}

impl Fassung {
    pub fn vorrat_bis(&self) -> Option<&str> {
        self.tage.keys().next_back().map(String::as_str)
    }

    fn loesung(&self, tag: &str, art: Raetselart) -> Option<&Loesung> {
        self.tage.get(tag)?.get(&art)
    }

    /// Titel zum Vervollständigen. `sieht` prüft, ob der Leser den Artikel hat.
    pub fn vorschlaege(&self, art: Raetselart, text: &str, sieht: impl Fn(&str) -> bool) -> Vec<Vorschlag> {
        let gesucht = grundform(text.trim());
        if gesucht.is_empty() {
            return Vec::new();
        }
        let mut aus: Vec<(u8, Vorschlag)> = self
            .artikel
            .get(&art)
            .into_iter()
            .flatten()
            .filter_map(|(k, w)| {
                let titel = grundform(&w.titel);
                let rang = if titel.starts_with(&gesucht) {
                    0
                } else if titel.split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(&gesucht)) {
                    1
                } else if titel.contains(&gesucht) {
                    2
                } else {
                    return None;
                };
                sieht(k).then(|| (rang, Vorschlag { kennung: k.clone(), titel: w.titel.clone(), typ: w.typ.clone() }))
            })
            .collect();
        aus.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| crate::wiki::vergleich(&a.1.titel, &b.1.titel)));
        aus.truncate(12);
        aus.into_iter().map(|(_, v)| v).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vorschlag {
    pub kennung: String,
    pub titel: String,
    pub typ: String,
}

/// Verschließt eine der beiden Dateien. Der Schlüssel steckt in der App.
pub(crate) fn verschliesse<T: Serialize>(inhalt: &T, datei: &str) -> Vec<u8> {
    krypto::versiegle_stetig(&dateischluessel(), &serde_json::to_vec(inhalt).expect("immer schreibbar"), datei.as_bytes())
}

pub(crate) fn oeffne_datei<T: serde::de::DeserializeOwned>(bytes: &[u8], datei: &str) -> Option<T> {
    serde_json::from_slice(&krypto::entsiegle(&dateischluessel(), bytes, datei.as_bytes())?).ok()
}

fn dateischluessel() -> Schluessel {
    Schluessel::aus(b"Kaiserreich-dle, bitte nicht hin").expect("32 Bytes")
}

impl Fassung {
    pub fn als_datei(&self) -> Vec<u8> {
        verschliesse(self, SPIELERDATEI)
    }
}

impl Arbeitsbereich {
    /// Fehlt die Datei, beginnt ein neuer Plan. Eine unlesbare wird nie
    /// überschrieben.
    pub fn raetselplan(&self) -> Ergebnis<Raetselplan> {
        let pfad = self.ordner.join(PLANDATEI);
        if !pfad.exists() {
            return Ok(Raetselplan::default());
        }
        oeffne_datei(&ablage::lies_bytes(&pfad)?, PLANDATEI).ok_or_else(|| Fehler::EinstellungUnlesbar { pfad, grund: "Der Rätselplan ist beschädigt.".into() })
    }

    pub fn speichere_raetselplan(&self, plan: &Raetselplan) -> Ergebnis<()> {
        ablage::schreibe_atomar(&self.ordner.join(PLANDATEI), &verschliesse(plan, PLANDATEI))
    }

    /// Pflegt den Plan und speichert ihn, wenn sich etwas änderte.
    pub fn pflege_raetsel(&self, bestand: &Bestand, lage: &Tipplage, heute: &str) -> Ergebnis<Raetselplan> {
        let alt = self.raetselplan()?;
        let mut neu = alt.clone();
        neu.pflege(bestand, lage, heute);
        if neu != alt {
            self.speichere_raetselplan(&neu)?;
        }
        Ok(neu)
    }

    /// Beim Spieler: die Fassung aus dem letzten Abgleich.
    pub fn raetselfassung(&self) -> Option<Fassung> {
        oeffne_datei(&ablage::lies_bytes(&self.ordner.join(SPIELERDATEI)).ok()?, SPIELERDATEI)
    }
}

// ---------- Spielen ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tipp {
    pub kennung: String,
    pub titel: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Spiel {
    pub tipps: Vec<Tipp>,
    #[serde(default)]
    pub geloest: bool,
    #[serde(default)]
    pub fertig: bool,
    /// Der Dienst hat genau diesen Stand.
    #[serde(default)]
    pub gesendet: bool,
}

/// Was jemand auf diesem Gerät gespielt hat, je Arbeitsbereich, Tag und Art.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Spielstand {
    #[serde(default)]
    pub spiele: BTreeMap<String, BTreeMap<String, BTreeMap<Raetselart, Spiel>>>,
    /// Tage, an denen es nichts zu spielen gab: Sie reißen keine Serie.
    #[serde(default)]
    pub ohne: BTreeMap<String, BTreeMap<Raetselart, BTreeSet<String>>>,
    /// Bis zu welchem Tag dieses Gerät mit dem Dienst abgeglichen ist, je
    /// Arbeitsbereich.
    #[serde(default)]
    pub abgeglichen: BTreeMap<String, String>,
}

impl Spielstand {
    pub fn spiel(&self, bereich: &str, tag: &str, art: Raetselart) -> Option<&Spiel> {
        self.spiele.get(bereich)?.get(tag)?.get(&art)
    }

    /// Ein Tipp für heute. Ungültige und doppelte Tipps kosten nichts.
    pub fn rate(&mut self, bereich: &str, fassung: &Fassung, tag: &str, art: Raetselart, kennung: &str) -> Ergebnis<()> {
        let nein = |grund: &str| Err(Fehler::Raetsel { grund: grund.to_string() });
        let Some(loesung) = fassung.loesung(tag, art) else { return nein("Dieses Rätsel gibt es heute nicht.") };
        let Some(werte) = fassung.artikel.get(&art).and_then(|a| a.get(kennung)) else { return nein("Diesen Artikel gibt es hier nicht zu raten.") };
        let spiel = self.spiele.entry(bereich.into()).or_default().entry(tag.into()).or_default().entry(art).or_default();
        if spiel.fertig {
            return nein("Dieses Rätsel hast du heute schon beendet.");
        }
        if spiel.tipps.iter().any(|t| t.kennung == kennung) {
            return nein("Das hast du schon geraten.");
        }
        spiel.tipps.push(Tipp { kennung: kennung.into(), titel: werte.titel.clone() });
        spiel.geloest = loesung.kennung == kennung;
        spiel.fertig = spiel.geloest || spiel.tipps.len() >= VERSUCHE;
        spiel.gesendet = false;
        Ok(())
    }

    /// Übernimmt, was ein anderes Gerät weiter gespielt hat.
    pub fn uebernimm(&mut self, bereich: &str, tag: &str, art: Raetselart, fremd: &Ergebnisbrief) {
        let meins = self.spiele.entry(bereich.into()).or_default().entry(tag.into()).or_default().entry(art).or_default();
        // Fertiges beim Dienst gilt immer: Er behält das erste Ergebnis.
        // Bei gleich vielen Tipps ebenso: So gilt der eigene als gesendet.
        if fremd.fertig || !meins.fertig && fremd.tipps.len() >= meins.tipps.len() {
            *meins = Spiel { tipps: fremd.tipps.clone(), geloest: fremd.geloest, fertig: fremd.fertig, gesendet: true };
        }
    }

    /// Merkt, dass es für einen Tag nichts zu spielen gibt.
    pub fn merke_ohne(&mut self, bereich: &str, fassung: &Fassung, tag: &str) -> bool {
        let mut neu = false;
        for art in ARTEN {
            if fassung.loesung(tag, art).is_none() && !self.spiel(bereich, tag, art).is_some_and(|s| s.fertig) {
                neu |= self.ohne.entry(bereich.into()).or_default().entry(art).or_default().insert(tag.into());
            }
        }
        neu
    }

    pub fn statistik(&self, bereich: &str, fassung: &Fassung, heute: &str, art: Raetselart) -> Statistik {
        let leer = BTreeMap::new();
        let fertig: BTreeMap<&str, &Spiel> =
            self.spiele.get(bereich).unwrap_or(&leer).iter().filter_map(|(t, a)| Some((t.as_str(), a.get(&art).filter(|s| s.fertig)?))).collect();
        let ohne = self.ohne.get(bereich).and_then(|o| o.get(&art));
        let entfaellt = |tag: &str| ohne.is_some_and(|o| o.contains(tag)) || fassung.tage.get(tag).is_some_and(|t| !t.contains_key(&art));
        werte_aus(fertig.iter().map(|(t, s)| (*t, s.geloest.then_some(s.tipps.len()))), heute, entfaellt)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Statistik {
    pub gespielt: u32,
    pub geloest: u32,
    /// Wie oft mit 1, 2, … Versuchen gelöst.
    pub verteilung: [u32; VERSUCHE],
    pub serie: u32,
    pub laengste: u32,
}

/// `spiele` nach Tag aufsteigend, mit der Zahl der Versuche oder `None`,
/// wenn nicht gelöst.
pub(crate) fn werte_aus<'a>(spiele: impl Iterator<Item = (&'a str, Option<usize>)>, heute: &str, entfaellt: impl Fn(&str) -> bool) -> Statistik {
    let mut s = Statistik::default();
    let mut davor: Option<String> = None;
    // Von einem Tag zum nächsten zählt jeder Tag dazwischen, an dem es ein Rätsel gab.
    let luecke = |von: &str, bis: &str| {
        let mut t = tag_plus(von, 1);
        while t.as_str() < bis {
            if !entfaellt(&t) {
                return true;
            }
            t = tag_plus(&t, 1);
        }
        false
    };
    for (tag, versuche) in spiele {
        s.gespielt += 1;
        if davor.as_deref().is_some_and(|d| luecke(d, tag)) {
            s.serie = 0;
        }
        match versuche {
            Some(n) => {
                s.geloest += 1;
                s.verteilung[n.clamp(1, VERSUCHE) - 1] += 1;
                s.serie += 1;
                s.laengste = s.laengste.max(s.serie);
            }
            None => s.serie = 0,
        }
        davor = Some(tag.to_string());
    }
    // Der heutige Tag ist noch nicht vorbei.
    if davor.is_some_and(|d| luecke(&d, heute)) {
        s.serie = 0;
    }
    s
}

// ---------- Ansicht ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Angabe {
    pub name: &'static str,
    pub wert: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Vergleich {
    Gleich,
    /// Zum Teil: ein gemeinsames Volk, oder derselbe Typ mit anderer Art.
    Teilweise,
    Anders,
    /// Die Lösung hat mehr oder weniger.
    Mehr,
    Weniger,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vergleichswert {
    pub name: &'static str,
    /// Der Wert des geratenen Artikels.
    pub wert: String,
    pub ergebnis: Vergleich,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tippansicht {
    pub titel: String,
    pub richtig: bool,
    pub vergleich: Vec<Vergleichswert>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lage {
    Offen,
    Geloest,
    Verloren,
    /// Heute gibt es dieses Rätsel nicht.
    Entfaellt,
    /// Der Vorrat ist leer: Es fehlt ein Abgleich.
    Leer,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Raetselansicht {
    pub art: Raetselart,
    pub lage: Lage,
    pub versuche: usize,
    pub hinweise: Vec<Angabe>,
    /// Die schon freigeschalteten Tipps aus dem Artikel (0.5.5).
    pub aus_artikel: Vec<String>,
    /// So viele Hinweise kommen noch.
    pub weitere: usize,
    pub tipps: Vec<Tippansicht>,
    /// Erst, wenn das Rätsel beendet ist.
    pub loesung: Option<Tipp>,
    pub statistik: Statistik,
}

const OHNE: &str = "keine Angabe";

fn typ_text(w: &Werte) -> String {
    w.art.as_ref().map_or_else(|| w.typ.clone(), |a| format!("{}, {a}", w.typ))
}

fn zugehoerig_text(w: &Werte) -> String {
    if w.zugehoerig.is_empty() { OHNE.into() } else { w.zugehoerig.join(", ") }
}

fn zugehoerig_name(art: Raetselart) -> &'static str {
    match art {
        Raetselart::Charakter => "Volk",
        Raetselart::Ort => "Land",
    }
}

/// Was von Anfang an dasteht, und was jeder Fehler freischaltet.
fn hinweise(art: Raetselart, w: &Werte) -> (Vec<Angabe>, Vec<Angabe>) {
    let a = |name, wert| Angabe { name, wert };
    let anfang = w.titel.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    (
        vec![a("Wörter", w.woerter.to_string()), a("Verlinkungen", w.verlinkungen.to_string())],
        vec![
            a("Status", w.status.clone().unwrap_or_else(|| OHNE.into())),
            a("Typ", typ_text(w)),
            a(zugehoerig_name(art), zugehoerig_text(w)),
            a("Anfangsbuchstabe", anfang),
        ],
    )
}

fn vergleiche(art: Raetselart, tipp: &Werte, l: &Werte) -> Vec<Vergleichswert> {
    use Vergleich::*;
    let gleich = |a: &str, b: &str| a.chars().map(grundzeichen).eq(b.chars().map(grundzeichen));
    let zahl = |t: u32, l: u32| match l.cmp(&t) {
        std::cmp::Ordering::Equal => Gleich,
        std::cmp::Ordering::Greater => Mehr,
        std::cmp::Ordering::Less => Weniger,
    };
    let status = match (&tipp.status, &l.status) {
        (None, None) => Gleich,
        (Some(a), Some(b)) if gleich(a, b) => Gleich,
        _ => Anders,
    };
    let typ = if !gleich(&tipp.typ, &l.typ) {
        Anders
    } else if gleich(tipp.art.as_deref().unwrap_or(""), l.art.as_deref().unwrap_or("")) {
        Gleich
    } else {
        Teilweise
    };
    let (a, b): (BTreeSet<_>, BTreeSet<_>) = (tipp.zugehoerig.iter().collect(), l.zugehoerig.iter().collect());
    let zugehoerig = if a == b {
        Gleich
    } else if a.is_disjoint(&b) {
        Anders
    } else {
        Teilweise
    };
    let v = |name, wert, ergebnis| Vergleichswert { name, wert, ergebnis };
    vec![
        v("Status", tipp.status.clone().unwrap_or_else(|| OHNE.into()), status),
        v("Typ", typ_text(tipp), typ),
        v(zugehoerig_name(art), zugehoerig_text(tipp), zugehoerig),
        v("Wörter", tipp.woerter.to_string(), zahl(tipp.woerter, l.woerter)),
        v("Verlinkungen", tipp.verlinkungen.to_string(), zahl(tipp.verlinkungen, l.verlinkungen)),
    ]
}

pub fn ansicht(fassung: &Fassung, stand: &Spielstand, bereich: &str, tag: &str, art: Raetselart) -> Raetselansicht {
    let statistik = stand.statistik(bereich, fassung, tag, art);
    let mut a = Raetselansicht { art, lage: Lage::Leer, versuche: VERSUCHE, hinweise: vec![], aus_artikel: vec![], weitere: 0, tipps: vec![], loesung: None, statistik };
    let spiel = stand.spiel(bereich, tag, art);
    let Some(l) = fassung.loesung(tag, art) else {
        if fassung.tage.contains_key(tag) {
            a.lage = Lage::Entfaellt;
        }
        return a;
    };
    let leer = Spiel::default();
    let spiel = spiel.unwrap_or(&leer);
    let (offen, mehr) = hinweise(art, &l.werte);
    let fehler = spiel.tipps.iter().filter(|t| t.kennung != l.kennung).count();
    // Mit Tipps aus dem Artikel fallen die Hinweise aus den Angaben weg.
    let anzahl = if l.tipps.is_empty() { mehr.len() } else { l.tipps.len() };
    let frei = if spiel.fertig { anzahl } else { fehler.min(anzahl) };
    a.weitere = anzahl - frei;
    a.aus_artikel = l.tipps.iter().take(frei).map(|t| t.text.clone()).collect();
    a.hinweise = offen.into_iter().chain(mehr.into_iter().take(if l.tipps.is_empty() { frei } else { 0 })).collect();
    let bekannt = fassung.artikel.get(&art);
    a.tipps = spiel
        .tipps
        .iter()
        .map(|t| {
            let richtig = t.kennung == l.kennung;
            let werte = if richtig { Some(&l.werte) } else { bekannt.and_then(|b| b.get(&t.kennung)) };
            Tippansicht { titel: t.titel.clone(), richtig, vergleich: werte.map(|w| vergleiche(art, w, &l.werte)).unwrap_or_default() }
        })
        .collect();
    a.lage = match (spiel.fertig, spiel.geloest) {
        (false, _) => Lage::Offen,
        (true, true) => Lage::Geloest,
        (true, false) => Lage::Verloren,
    };
    a.loesung = spiel.fertig.then(|| Tipp { kennung: l.kennung.clone(), titel: l.werte.titel.clone() });
    a
}

// ---------- Ergebnisse über den Dienst ----------

/// Was die App über ein Spiel verschlossen zum Dienst schickt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ergebnisbrief {
    pub name: String,
    pub tipps: Vec<Tipp>,
    pub geloest: bool,
    pub fertig: bool,
}

/// Unter diesem Namen kennt der Dienst ein Rätsel. Er verrät weder Ort noch
/// Charakter, nur den Arbeitsbereich und die Art.
pub fn fach(bereich: &str, art: Raetselart) -> String {
    format!("{bereich}-{}", art.wort())
}

impl Fassung {
    fn ergebnisschluessel(&self) -> Option<Schluessel> {
        Schluessel::aus(&aus_hex(&self.schluessel)?)
    }

    pub fn verschliesse_ergebnis(&self, bereich: &str, tag: &str, art: Raetselart, brief: &Ergebnisbrief) -> Option<String> {
        let klar = serde_json::to_vec(brief).ok()?;
        Some(hex(&krypto::versiegle(&self.ergebnisschluessel()?, &klar, &zweck(bereich, tag, art))))
    }

    pub fn oeffne_ergebnis(&self, bereich: &str, tag: &str, art: Raetselart, daten: &str) -> Option<Ergebnisbrief> {
        serde_json::from_slice(&krypto::entsiegle(&self.ergebnisschluessel()?, &aus_hex(daten)?, &zweck(bereich, tag, art))?).ok()
    }
}

fn zweck(bereich: &str, tag: &str, art: Raetselart) -> Vec<u8> {
    format!("kaiserreich-raetsel\0{bereich}\0{tag}\0{}", art.wort()).into_bytes()
}

pub(crate) fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub(crate) fn aus_hex(t: &str) -> Option<Vec<u8>> {
    if !t.len().is_multiple_of(2) {
        return None;
    }
    (0..t.len()).step_by(2).map(|i| u8::from_str_radix(t.get(i..i + 2)?, 16).ok()).collect()
}

/// Die Werte einer Person für den Jahresrückblick.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Raetseljahr {
    pub gespielt: u32,
    pub geloest: u32,
    /// Durchschnittliche Versuche der gelösten Rätsel.
    pub versuche: Option<f64>,
    pub laengste: u32,
}

impl Raetseljahr {
    /// Rechnet einen weiteren Arbeitsbereich dazu.
    pub fn dazu(&mut self, mehr: &Raetseljahr) {
        let summe = |j: &Raetseljahr| j.versuche.unwrap_or(0.0) * f64::from(j.geloest);
        let versuche = summe(self) + summe(mehr);
        self.gespielt += mehr.gespielt;
        self.geloest += mehr.geloest;
        self.laengste = self.laengste.max(mehr.laengste);
        self.versuche = (self.geloest > 0).then(|| versuche / f64::from(self.geloest));
    }
}

/// Rechnet die Ergebnisse eines Jahres zusammen, beide Arten gemeinsam. Die
/// längste Serie ist die bessere der beiden.
pub fn raetseljahr(spiele: &BTreeMap<(Raetselart, String), Ergebnisbrief>, fassung: &Fassung, jahr: &str, heute: &str) -> Raetseljahr {
    let mut aus = Raetseljahr::default();
    let mut versuche = 0u32;
    for art in ARTEN {
        let meine = spiele.iter().filter(|((a, t), b)| *a == art && b.fertig && t.starts_with(jahr)).map(|((_, t), b)| (t.as_str(), b.geloest.then_some(b.tipps.len())));
        let s = werte_aus(meine, heute, |t| fassung.tage.get(t).is_none_or(|x| !x.contains_key(&art)));
        aus.gespielt += s.gespielt;
        aus.geloest += s.geloest;
        aus.laengste = aus.laengste.max(s.laengste);
        versuche += s.verteilung.iter().zip(1u32..).map(|(n, v)| n * v).sum::<u32>();
    }
    aus.versuche = (aus.geloest > 0).then(|| f64::from(versuche) / f64::from(aus.geloest));
    aus
}

// ---------- Auf diesem Gerät ----------

/// Zwei Fäden pflegen einen Plan nie zugleich.
/// Zwei Geräte haben den Plan verschieden geändert: Einer gilt, die Haken
/// kommen von beiden. Falsch, wenn einer der Pläne nicht lesbar ist; dann
/// bleibt die Datei, wie sie ist.
pub(crate) fn vereine_plandatei(pfad: &std::path::Path, fremd: &[u8], hier_gilt: bool) -> Ergebnis<bool> {
    let _sperre = PFLEGE.lock().unwrap_or_else(|e| e.into_inner());
    let lies = |b: &[u8]| oeffne_datei::<Raetselplan>(b, PLANDATEI);
    let (Some(hier), Some(dort)) = (ablage::lies_bytes(pfad).ok().and_then(|b| lies(&b)), lies(fremd)) else {
        return Ok(false);
    };
    let (mut neu, andere) = if hier_gilt { (hier.clone(), &dort) } else { (dort.clone(), &hier) };
    neu.vereine_haken(andere);
    if neu != hier {
        ablage::schreibe_atomar(pfad, &verschliesse(&neu, PLANDATEI))?;
    }
    Ok(true)
}

fn jetzt_ms() -> u64 {
    jiff::Timestamp::now().as_millisecond().max(1) as u64
}

impl Arbeitsbereich {
    /// Ein Artikel geht in einem anderen auf: Sein Haken „Nicht als Rätsel
    /// verwenden“ gilt danach für den bleibenden. Liefert, ob der den Haken
    /// dabei neu bekam; `None`, wenn es nichts zu tun gab.
    pub(crate) fn ziehe_raetselhaken_um(&self, weg: &str, bleibt: &str) -> Ergebnis<Option<bool>> {
        let _sperre = PFLEGE.lock().unwrap_or_else(|e| e.into_inner());
        let mut plan = self.raetselplan()?;
        if !plan.ausgeschlossen.contains(weg) {
            return Ok(None);
        }
        plan.setze_haken(weg, false, jetzt_ms());
        let neu = plan.setze_haken(bleibt, true, jetzt_ms());
        self.speichere_raetselplan(&plan)?;
        Ok(Some(neu))
    }

    pub(crate) fn nimm_raetselhaken_zurueck(&self, weg: &str, bleibt: &str, war_neu: bool) -> Ergebnis<()> {
        let _sperre = PFLEGE.lock().unwrap_or_else(|e| e.into_inner());
        let mut plan = self.raetselplan()?;
        plan.setze_haken(weg, true, jetzt_ms());
        if war_neu {
            plan.setze_haken(bleibt, false, jetzt_ms());
        }
        self.speichere_raetselplan(&plan)
    }
}

static PFLEGE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Die Spiele neben Kaiserle richten sich nach dessen Plan (0.6.24).
pub(crate) fn sperre_pflege() -> std::sync::MutexGuard<'static, ()> {
    PFLEGE.lock().unwrap_or_else(|e| e.into_inner())
}

impl Datenordner {
    fn fassungspfad(&self, bereich: &Arbeitsbereich) -> PathBuf {
        self.wurzel.join(".app").join("raetsel").join(format!("fassung-{}.dat", bereich.angaben.id))
    }

    /// Pflegt die Pläne aller Arbeitsbereiche mit eingeschaltetem Spiel. Vor
    /// jedem Senden nötig, damit nichts inzwischen Geheimes hinausgeht. Ein
    /// Fehler hält das Senden nicht auf; der Bereich hat dann kein Rätsel.
    pub fn bereite_raetsel(&self, heute: &str) -> Ergebnis<()> {
        for b in self.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()) {
            let machen = || -> Ergebnis<Option<_>> {
                if !b.angaben.einstellungen.wiki.raetsel {
                    return Ok(None);
                }
                let mut v = Verzeichnis::neu(b.artikel_ordner());
                v.aktualisiere()?;
                let offen = v.fuer(&crate::sicht::Betrachter::Zuschauer);
                let aufbau = b.aufbau()?;
                self.bereite_raetsel_fuer(&b, &bestand(&v, &offen, &aufbau), &b.tipplage(&v, &offen)?, heute)?;
                Ok(Some((v, offen, aufbau)))
            };
            let Ok(Some((v, offen, aufbau))) = machen() else {
                let _ = crate::platte::remove_file(self.fassungspfad(&b));
                self.raeume_spielefassung(&b);
                continue;
            };
            // Die übrigen Spiele (0.6.24). Ihr Fehler nimmt Kaiserle nichts.
            let medien = b.medien_ordner();
            let wiki = crate::wiki::Wiki::neu(&v, &aufbau, &medien).mit_einstellungen(&b.angaben.einstellungen.wiki);
            let welt = crate::spiele::tages::Welt::neu(&v, &offen, &aufbau, &medien, &b.angaben.einstellungen.wiki);
            if self.bereite_spiele_fuer(&b, &crate::spiele::stoff(&wiki, &offen, &aufbau), Some(&welt), heute).is_err() {
                self.raeume_spielefassung(&b);
            }
        }
        Ok(())
    }

    /// Pflegt den Plan eines Arbeitsbereichs und legt die Fassung bereit, die
    /// Spieler bekommen und mit der auch die Spielleitung spielt.
    pub fn bereite_raetsel_fuer(&self, bereich: &Arbeitsbereich, bestand: &Bestand, lage: &Tipplage, heute: &str) -> Ergebnis<Fassung> {
        let _sperre = PFLEGE.lock().unwrap_or_else(|e| e.into_inner());
        let fassung = bereich.pflege_raetsel(bestand, lage, heute)?.fassung(bestand);
        let (pfad, bytes) = (self.fassungspfad(bereich), fassung.als_datei());
        if ablage::lies_bytes(&pfad).ok().as_deref() != Some(bytes.as_slice()) {
            if let Some(o) = pfad.parent() {
                crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
            }
            ablage::schreibe_atomar(&pfad, &bytes)?;
        }
        Ok(fassung)
    }

    /// Die bereitgelegte Fassung für das Paket eines Spielers.
    pub(crate) fn raetselfassung_bytes(&self, bereich: &Arbeitsbereich) -> Option<Vec<u8>> {
        if !bereich.angaben.einstellungen.wiki.raetsel {
            return None;
        }
        ablage::lies_bytes(&self.fassungspfad(bereich)).ok()
    }

    /// Dieselbe Fassung zum Spielen, ohne den Plan neu zu pflegen.
    pub fn bereitgelegte_raetsel(&self, bereich: &Arbeitsbereich) -> Option<Fassung> {
        oeffne_datei(&self.raetselfassung_bytes(bereich)?, SPIELERDATEI)
    }

    /// Ändert den Haken „Nicht als Rätsel verwenden“ und meldet, was gilt.
    pub fn schliesse_raetsel_aus(&self, bereich: &Arbeitsbereich, kennung: &str, aus: bool) -> Ergebnis<()> {
        let _sperre = PFLEGE.lock().unwrap_or_else(|e| e.into_inner());
        let mut plan = bereich.raetselplan()?;
        if plan.setze_haken(kennung, aus, jetzt_ms()) { bereich.speichere_raetselplan(&plan) } else { Ok(()) }
    }

    fn raetselstandpfad(&self, konto: &str) -> PathBuf {
        self.wurzel.join(".app").join("raetsel").join(format!("{konto}.json"))
    }

    pub fn lies_raetselstand(&self, konto: &str) -> Spielstand {
        ablage::lies_bytes(&self.raetselstandpfad(konto)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn schreibe_raetselstand(&self, konto: &str, stand: &Spielstand) -> Ergebnis<()> {
        let pfad = self.raetselstandpfad(konto);
        if let Some(o) = pfad.parent() {
            crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
        }
        ablage::schreibe_atomar(&pfad, &serde_json::to_vec(stand).expect("immer schreibbar"))
    }
}

#[cfg(test)]
mod tests;
