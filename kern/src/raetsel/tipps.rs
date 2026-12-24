//! Tipps aus den Artikeln (0.5.5): vier je Lösung, von vage bis eindeutig.
//!
//! Die Spielleitung liest sie als Datei ein; sie liegen verschlossen in
//! `raetseltipps.dat` neben dem Rätselplan. Weil auch die Spielleitung
//! mitspielt, nennt nichts hier Texte oder Namen, nur Anzahlen.
//!
//! Jeder Tipp kennt die Absätze, aus denen er stammt. Ist einer davon nicht
//! mehr für alle offen, gilt der Tipp nicht mehr.

use std::cell::RefCell;
use std::collections::HashMap;

use super::*;
use crate::artikel::Artikel;

pub const TIPPDATEI: &str = "raetseltipps.dat";
/// So viele Tipps gehören zu einer Lösung.
pub const TIPPZAHL: usize = 4;
const FORMATVERSION: u32 = 1;
/// Ab so vielen Artikeln mit Tipps stellt eine Art um; vorher gäbe es zu
/// viele Wiederholungen. In einer kleinen Welt müssen alle Tipps haben.
const MINDESTBESTAND: usize = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quelle {
    pub artikel: String,
    pub absatz: String,
    pub pruefsumme: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quelltipp {
    pub text: String,
    /// In der Fassung für alle leer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quellen: Vec<Quelle>,
}

/// Eine Datei zum Einlesen. Weitere Angaben darin sind erlaubt.
#[derive(Debug, Deserialize)]
pub struct Tippdatei {
    formatversion: u32,
    artikel: BTreeMap<String, Dateieintrag>,
}

#[derive(Debug, Deserialize)]
struct Dateieintrag {
    tipps: Vec<Quelltipp>,
}

impl Tippdatei {
    pub fn lies(bytes: &[u8]) -> Ergebnis<Self> {
        let nein = |grund: &str| Fehler::Raetsel { grund: grund.to_string() };
        // Die Meldung des Lesers könnte Inhalt nennen und bleibt deshalb weg.
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let d: Self = serde_json::from_slice(bytes).map_err(|_| nein("Das ist keine Datei mit Kaiserle-Tipps, oder sie ist beschädigt."))?;
        if d.formatversion != FORMATVERSION {
            return Err(nein("Diese Tippdatei braucht eine andere Version der App."));
        }
        Ok(d)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Eintrag {
    tipps: Vec<Quelltipp>,
    /// Wann eingelesen, in Millisekunden.
    zeit: u64,
}

/// Alle eingelesenen Tipps eines Arbeitsbereichs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tippvorrat {
    artikel: BTreeMap<String, Eintrag>,
}

// ---------- Quellen ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quellstand {
    Offen,
    /// Offen, aber der Text ist nicht mehr derselbe.
    Geaendert,
    /// Geheim, gelöscht oder nie da gewesen.
    Verborgen,
}

/// Der Text jedes Absatzes, Leerräume zusammengezogen. Was ohne eigene
/// Kennung folgt, gehört zum Absatz davor.
fn absatztexte(a: &Artikel) -> Vec<(String, String)> {
    let mut aus: Vec<(String, String)> = Vec::new();
    for x in &a.absaetze {
        match (&x.id, aus.last_mut()) {
            (Some(id), _) => aus.push((id.to_string(), x.text.clone())),
            (None, Some((_, t))) => {
                t.push(' ');
                t.push_str(&x.text);
            }
            (None, None) => {}
        }
    }
    aus.iter_mut().for_each(|(_, t)| *t = t.split_whitespace().collect::<Vec<_>>().join(" "));
    aus
}

fn pruefsumme(text: &str) -> String {
    use sha2::{Digest, Sha256};
    hex(&Sha256::digest(text.as_bytes()))
}

/// Schlägt Quellen im Wiki nach. `offen` ist die Sicht eines Zuschauers auf `ganz`.
pub struct Quellen<'a> {
    ganz: &'a Verzeichnis,
    offen: &'a Verzeichnis,
    gelesen: RefCell<HashMap<String, HashMap<String, String>>>,
}

impl<'a> Quellen<'a> {
    pub fn neu(ganz: &'a Verzeichnis, offen: &'a Verzeichnis) -> Self {
        Self { ganz, offen, gelesen: RefCell::default() }
    }

    /// Die Prüfsummen der offenen Absätze. Gerechnet wird mit dem ganzen
    /// Text: Verweise auf Geheimes fehlen in der offenen Fassung.
    fn summen(&self, artikel: &str) -> HashMap<String, String> {
        let (Some(o), Some(g)) = (self.offen.finde_str(artikel), self.ganz.finde_str(artikel)) else { return HashMap::new() };
        let (Ok(offen), Ok(ganz)) = (self.offen.lies(&o.kennung), self.ganz.lies(&g.kennung)) else { return HashMap::new() };
        let sichtbar: HashSet<String> = offen.absaetze.iter().filter_map(|a| a.id.as_ref()).map(ToString::to_string).collect();
        absatztexte(&ganz).into_iter().filter(|(id, _)| sichtbar.contains(id)).map(|(id, t)| (id, pruefsumme(&t))).collect()
    }

    fn stand(&self, q: &Quelle) -> Quellstand {
        let mut gelesen = self.gelesen.borrow_mut();
        let summen = gelesen.entry(q.artikel.clone()).or_insert_with(|| self.summen(&q.artikel));
        match summen.get(&q.absatz) {
            None => Quellstand::Verborgen,
            Some(s) if s.eq_ignore_ascii_case(&q.pruefsumme) => Quellstand::Offen,
            Some(_) => Quellstand::Geaendert,
        }
    }

    /// Der schlechteste Stand aller Quellen dieser Tipps.
    fn stand_aller(&self, tipps: &[Quelltipp]) -> Quellstand {
        let mut aus = Quellstand::Offen;
        for q in tipps.iter().flat_map(|t| &t.quellen) {
            match self.stand(q) {
                Quellstand::Verborgen => return Quellstand::Verborgen,
                Quellstand::Geaendert => aus = Quellstand::Geaendert,
                Quellstand::Offen => {}
            }
        }
        aus
    }

    /// Nennt einer der Tipps den Artikel beim Namen?
    fn verraet_titel(&self, kennung: &str, tipps: &[Quelltipp]) -> bool {
        let Some(a) = self.ganz.finde_str(kennung).and_then(|e| self.ganz.lies(&e.kennung).ok()) else { return true };
        let namen: Vec<String> = std::iter::once(&a.kopf.titel).chain(&a.kopf.namen).flat_map(|n| namensworte(n)).collect();
        tipps.iter().any(|t| {
            let text = grundform(&t.text);
            text.split(|c: char| !c.is_alphanumeric()).any(|w| namen.iter().any(|n| w.strip_prefix(n.as_str()).is_some_and(|rest| ["", "s", "es", "n", "en"].contains(&rest))))
        })
    }
}

/// Die Wörter eines Namens, an denen man ihn erkennt.
fn namensworte(name: &str) -> Vec<String> {
    const FUELLWORTE: [&str; 12] = ["eine", "einer", "eines", "einem", "einen", "uber", "unter", "nach", "oder", "ohne", "beim", "zwischen"];
    let form = grundform(name);
    let worte: Vec<&str> = form.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if let [einziges] = worte[..] {
        return vec![einziges.to_string()];
    }
    let fuellwort = |w: &str| FUELLWORTE.contains(&w);
    worte.into_iter().filter(|w| w.chars().count() >= 4 && !fuellwort(w)).map(str::to_string).collect()
}

// ---------- Einlesen ----------

/// Was beim Einlesen geschah, ohne einen Namen zu nennen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Einlesebericht {
    pub uebernommen: usize,
    /// Eine Quelle ist nicht mehr für alle sichtbar oder fehlt.
    pub verborgen: usize,
    /// Der Text einer Quelle ist seitdem anders.
    pub geaendert: usize,
    /// Ein Tipp nennt den Namen.
    pub titel: usize,
    /// Nicht genau vier verschiedene Tipps mit Quelle.
    pub unvollstaendig: usize,
    /// Der Artikel fehlt oder ist nicht zu raten.
    pub unbekannt: usize,
}

impl Tippvorrat {
    /// Übernimmt nur ganze Einträge. Wird einer zurückgehalten, bleiben
    /// frühere Tipps des Artikels, wie sie sind.
    pub fn lies_ein(&mut self, datei: Tippdatei, bestand: &Bestand, quellen: &Quellen, zeit: u64) -> Einlesebericht {
        let mut b = Einlesebericht::default();
        for (kennung, mut e) in datei.artikel {
            e.tipps.iter_mut().for_each(|t| t.text = t.text.split_whitespace().collect::<Vec<_>>().join(" "));
            let verschieden: HashSet<String> = e.tipps.iter().map(|t| grundform(&t.text)).filter(|t| !t.is_empty()).collect();
            let zaehler = if !bestand.values().any(|a| a.contains_key(&kennung)) {
                &mut b.unbekannt
            } else if e.tipps.len() != TIPPZAHL || verschieden.len() != TIPPZAHL || e.tipps.iter().any(|t| t.quellen.is_empty()) {
                &mut b.unvollstaendig
            } else {
                match quellen.stand_aller(&e.tipps) {
                    Quellstand::Verborgen => &mut b.verborgen,
                    Quellstand::Geaendert => &mut b.geaendert,
                    Quellstand::Offen if quellen.verraet_titel(&kennung, &e.tipps) => &mut b.titel,
                    Quellstand::Offen => {
                        self.artikel.insert(kennung, Eintrag { tipps: e.tipps, zeit });
                        &mut b.uebernommen
                    }
                }
            };
            *zaehler += 1;
        }
        b
    }

    /// Je Artikel gelten die zuletzt eingelesenen Tipps.
    fn vereine(&mut self, andere: Tippvorrat) {
        for (k, e) in andere.artikel {
            if self.artikel.get(&k).is_none_or(|h| h.zeit < e.zeit) {
                self.artikel.insert(k, e);
            }
        }
    }
}

// ---------- Was davon jetzt gilt ----------

/// Welche Tipps beim Pflegen des Plans gelten.
#[derive(Debug, Clone, Default)]
pub struct Tipplage {
    gueltig: BTreeMap<String, Vec<Quelltipp>>,
    geaendert: BTreeSet<String>,
    /// Quellen, die nicht mehr offen sind: Artikel und Absatz.
    verborgen: HashSet<(String, String)>,
}

impl Tipplage {
    pub fn neu(vorrat: &Tippvorrat, plan: &Raetselplan, quellen: &Quellen) -> Self {
        let mut aus = Self::default();
        for (k, e) in &vorrat.artikel {
            let stand = quellen.stand_aller(&e.tipps);
            if stand == Quellstand::Verborgen || quellen.verraet_titel(k, &e.tipps) {
                continue;
            }
            if stand == Quellstand::Geaendert {
                aus.geaendert.insert(k.clone());
            }
            aus.gueltig.insert(k.clone(), e.tipps.clone());
        }
        for q in plan.tage.values().flat_map(|t| t.values()).flat_map(|l| &l.tipps).flat_map(|t| &t.quellen) {
            if quellen.stand(q) == Quellstand::Verborgen {
                aus.verborgen.insert((q.artikel.clone(), q.absatz.clone()));
            }
        }
        aus
    }

    pub(super) fn tipps(&self, kennung: &str) -> Option<&Vec<Quelltipp>> {
        self.gueltig.get(kennung)
    }

    pub(super) fn streiche_verborgene(&self, tipps: &mut Vec<Quelltipp>) {
        if !self.verborgen.is_empty() {
            tipps.retain(|t| !t.quellen.iter().any(|q| self.verborgen.contains(&(q.artikel.clone(), q.absatz.clone()))));
        }
    }

    /// Kommen die Lösungen dieser Art schon mit Tipps aus den Artikeln?
    pub(super) fn aktiv(&self, alle: &BTreeMap<String, Kandidat>, ausgeschlossen: &BTreeSet<String>) -> bool {
        let (geeignet, mit) = self.zaehle(alle, ausgeschlossen);
        mit > 0 && mit >= geeignet.min(MINDESTBESTAND)
    }

    fn zaehle(&self, alle: &BTreeMap<String, Kandidat>, ausgeschlossen: &BTreeSet<String>) -> (usize, usize) {
        let geeignet = || alle.iter().filter(|(k, x)| x.geeignet && !ausgeschlossen.contains(*k));
        (geeignet().count(), geeignet().filter(|(k, _)| self.gueltig.contains_key(*k)).count())
    }

    pub fn stand(&self, bestand: &Bestand, plan: &Raetselplan) -> Vec<Tippstand> {
        let leer = BTreeMap::new();
        ARTEN
            .iter()
            .map(|art| {
                let alle = bestand.get(art).unwrap_or(&leer);
                let (geeignet, vollstaendig) = self.zaehle(alle, &plan.ausgeschlossen);
                let geaendert = self.geaendert.iter().filter(|k| alle.get(*k).is_some_and(|x| x.geeignet) && !plan.ausgeschlossen.contains(*k)).count();
                Tippstand { art: *art, geeignet, vollstaendig, geaendert, aktiv: self.aktiv(alle, &plan.ausgeschlossen) }
            })
            .collect()
    }

    /// Für den Ordner „Wiki-Texte“: Braucht dieser Artikel noch Tipps?
    pub(crate) fn wort(&self, kennung: &str) -> &'static str {
        if self.geaendert.contains(kennung) {
            "geaendert"
        } else if self.gueltig.contains_key(kennung) {
            "vollstaendig"
        } else {
            "fehlt"
        }
    }
}

/// Anzahlen für die Einstellungen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tippstand {
    pub art: Raetselart,
    /// So viele Artikel können Lösung sein.
    pub geeignet: usize,
    pub vollstaendig: usize,
    /// Mit Tipps, deren Absatz sich seitdem geändert hat.
    pub geaendert: usize,
    /// Neue Rätsel dieser Art kommen mit Tipps aus den Artikeln.
    pub aktiv: bool,
}

impl Arbeitsbereich {
    fn tippvorrat(&self) -> Ergebnis<Tippvorrat> {
        let pfad = self.ordner.join(TIPPDATEI);
        if !pfad.exists() {
            return Ok(Tippvorrat::default());
        }
        oeffne_datei(&ablage::lies_bytes(&pfad)?, TIPPDATEI).ok_or_else(|| Fehler::EinstellungUnlesbar { pfad, grund: "Die Datei mit den Tipps ist beschädigt.".into() })
    }

    pub fn tipplage(&self, ganz: &Verzeichnis, offen: &Verzeichnis) -> Ergebnis<Tipplage> {
        Ok(Tipplage::neu(&self.tippvorrat()?, &self.raetselplan()?, &Quellen::neu(ganz, offen)))
    }

    /// Liest Dateien mit Tipps ein und zählt, was übernommen wurde.
    pub fn lies_tipps_ein(&self, dateien: Vec<Tippdatei>, bestand: &Bestand, ganz: &Verzeichnis, offen: &Verzeichnis) -> Ergebnis<Einlesebericht> {
        let _sperre = PFLEGE.lock().unwrap_or_else(|e| e.into_inner());
        let mut vorrat = self.tippvorrat()?;
        let (quellen, zeit) = (Quellen::neu(ganz, offen), jetzt_ms());
        let mut summe = Einlesebericht::default();
        for d in dateien {
            let b = vorrat.lies_ein(d, bestand, &quellen, zeit);
            summe.uebernommen += b.uebernommen;
            summe.verborgen += b.verborgen;
            summe.geaendert += b.geaendert;
            summe.titel += b.titel;
            summe.unvollstaendig += b.unvollstaendig;
            summe.unbekannt += b.unbekannt;
        }
        if summe.uebernommen > 0 {
            ablage::schreibe_atomar(&self.ordner.join(TIPPDATEI), &verschliesse(&vorrat, TIPPDATEI))?;
        }
        Ok(summe)
    }
}

/// Zwei Geräte haben verschiedene Tipps eingelesen: Je Artikel gilt das
/// Neuere. Falsch, wenn eine der Dateien nicht lesbar ist.
pub(crate) fn vereine_tippdatei(pfad: &std::path::Path, fremd: &[u8]) -> Ergebnis<bool> {
    let _sperre = PFLEGE.lock().unwrap_or_else(|e| e.into_inner());
    let lies = |b: &[u8]| oeffne_datei::<Tippvorrat>(b, TIPPDATEI);
    let (Some(hier), Some(dort)) = (ablage::lies_bytes(pfad).ok().and_then(|b| lies(&b)), lies(fremd)) else {
        return Ok(false);
    };
    let mut neu = hier.clone();
    neu.vereine(dort);
    if neu != hier {
        ablage::schreibe_atomar(pfad, &verschliesse(&neu, TIPPDATEI))?;
    }
    Ok(true)
}

#[cfg(test)]
#[path = "tipps_tests.rs"]
mod tests;
