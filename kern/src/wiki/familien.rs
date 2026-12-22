//! Familien einlesen: eine Datei im Format JSON Lines, die je Person Eltern,
//! Ehepartner und Zieheltern nennt (etwa von ChatGPT aus den Artikeln
//! erstellt). Daraus werden Linien bei den Charakteren und je Familie ein
//! Stammbaum.
//!
//! ```text
//! {"entity_id": 7026465, "name": "Alice Algavia", "familie": "Algavia", "eltern": [7011111, {"name": "Unbekannte Mutter"}], "ehepartner": [], "sicher": true, "begruendung": "…"}
//! ```
//!
//! Zahlen sind Kanka-Nummern von Artikeln. `{"name": …}` meint jemanden ohne
//! eigenen Artikel; im Stammbaum wird daraus ein Platzhalter. Linien zwischen
//! Charakteren stehen danach bei den Charakteren und gelten in jedem Baum.
//! Der Änderungszeitpunkt der Charaktere bleibt.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::Wiki;
use super::stammbaum::{PLATZHALTER, UNTER};
use super::suche::grundform;
use super::{schreiben, verlinkung};
use crate::ablage;
use crate::artikel::Artikel;
use crate::artikel::kopf::{Baumlinie, Baumperson, Beziehung, Stammbaum};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;

/// Die Kategorie der Familien.
pub const FAMILIEN: &str = "familien";
/// Der Rahmen neuer Bäume.
pub const RAHMEN: &str = "gewoehnlich-gold";

/// Abstände des Rasters, in dem neue Personen zuerst stehen.
const RASTER_X: f64 = 200.0;
const RASTER_Y: f64 = 320.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum Angabe {
    Nummer(u64),
    Name { name: String },
}

#[derive(Debug, Clone, Deserialize)]
struct Zeile {
    entity_id: u64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    familie: String,
    #[serde(default)]
    eltern: Vec<Angabe>,
    #[serde(default)]
    ehepartner: Vec<Angabe>,
    #[serde(default)]
    adoptiv_eltern: Vec<Angabe>,
    #[serde(default = "wahr")]
    sicher: bool,
    #[serde(default)]
    begruendung: String,
}

fn wahr() -> bool {
    true
}

/// Jemand, auf den eine Person verweist: ein Artikel oder nur ein Name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Bezugsperson {
    /// Die Kennung des Artikels; fehlt sie, wird im Baum ein Platzhalter daraus.
    pub kennung: Option<String>,
    pub name: String,
}

/// Eine Person aus der Datei, die es als Artikel gibt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Familienperson {
    pub kennung: String,
    pub titel: String,
    /// Der Name, wie er in der Datei steht.
    pub name: String,
    pub name_passt: bool,
    /// Die Familie aus der Datei, also der Baum, in den die Person kommt.
    pub familie: String,
    pub eltern: Vec<Bezugsperson>,
    pub ehepartner: Vec<Bezugsperson>,
    pub adoptiv_eltern: Vec<Bezugsperson>,
    pub sicher: bool,
    pub begruendung: String,
}

/// Ein Baum, der beim Einlesen entsteht oder ergänzt wird.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Baumplan {
    /// Der Name der Familie aus der Datei.
    pub familie: String,
    /// Der Familienartikel, falls es ihn gibt.
    pub artikel: Option<String>,
    /// Ein Baum dieser Familie, den es schon gibt; er wird ergänzt.
    pub vorhanden: Option<String>,
    pub personen: usize,
    pub platzhalter: usize,
}

/// Die Vorschau vor dem Einlesen.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Familienplan {
    pub personen: Vec<Familienperson>,
    /// Kanka-Nummern ohne passenden Artikel, mit dem Namen aus der Datei.
    pub ohne_artikel: Vec<(u64, String)>,
    pub fehlerhaft: Vec<String>,
    /// Nummern, die mehrfach vorkommen; es gilt die letzte Zeile.
    pub doppelt: Vec<u64>,
    pub baeume: Vec<Baumplan>,
    /// So viele Linien zwischen Charakteren kämen neu dazu.
    pub neue_linien: usize,
}

/// Was das Einlesen getan hat, zum Zurücknehmen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Familienprotokoll {
    /// Neue Beziehungen: bei welchem Charakter (Kennung) welche.
    pub linien: Vec<(String, Beziehung)>,
    /// Neu angelegte Stammbäume.
    pub neue_baeume: Vec<String>,
    /// Ergänzte Stammbäume mit ihrem Stand davor.
    pub ergaenzt: Vec<(String, Stammbaum)>,
}

fn kanka(nummer: u64) -> String {
    format!("kanka{nummer}")
}

impl Wiki<'_> {
    /// Die Kennung der Familien-Kategorie, falls es sie gibt.
    pub fn familienkategorie(&self) -> Option<&str> {
        self.aufbau
            .kategorien
            .iter()
            .find(|k| k.kennung == FAMILIEN)
            .or_else(|| self.aufbau.kategorien.iter().find(|k| grundform(&k.name) == grundform("Familien")))
            .map(|k| k.kennung.as_str())
    }

    fn bezugsperson(&self, a: &Angabe) -> Option<Bezugsperson> {
        match a {
            Angabe::Nummer(n) => {
                let k = kanka(*n);
                let e = self.verzeichnis.finde_str(&k);
                Some(Bezugsperson { name: e.map_or_else(|| format!("Kanka {n}"), |e| e.titel.clone()), kennung: e.map(|_| k) })
            }
            Angabe::Name { name } => {
                let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                (!name.is_empty()).then_some(Bezugsperson { kennung: None, name })
            }
        }
    }

    /// Der Familienartikel zu einem Namen aus der Datei.
    fn familienartikel(&self, name: &str) -> Option<String> {
        let gesucht = grundform(name);
        let typ = self.familienkategorie();
        self.verzeichnis
            .eintraege()
            .filter(|e| typ.is_none_or(|t| e.typ == t) && e.such.stammbaum.is_none())
            .find(|e| grundform(&e.titel) == gesucht)
            .map(|e| e.kennung.als_str().to_string())
    }

    /// Ein Baum, der aus dieser Familie entstand.
    fn baum_der_familie(&self, familie: &str) -> Option<String> {
        self.verzeichnis
            .eintraege()
            .find(|e| e.such.stammbaum.as_ref().is_some_and(|(f, _)| f.as_deref() == Some(familie)))
            .map(|e| e.kennung.als_str().to_string())
    }

    /// Die Beziehungen, die zwischen zwei Charakteren schon bestehen, als Schlüssel.
    fn bestehende_linien(&self) -> HashSet<(String, String, String)> {
        let mut alle = HashSet::new();
        for e in self.verzeichnis.eintraege() {
            for b in &e.such.beziehungen {
                alle.insert(self.linienschluessel(e.kennung.als_str(), &b.art, b.ziel.als_str()));
            }
        }
        alle
    }

    /// Ein Schlüssel, der nicht davon abhängt, von welcher Seite eine Linie gespeichert ist.
    fn linienschluessel(&self, von: &str, art: &str, nach: &str) -> (String, String, String) {
        let gegen = self.aufbau.beziehungsarten.iter().find(|a| a.kennung == art).and_then(|a| a.gegenstueck.clone());
        match gegen {
            // Eltern-Arten zählen von der Kind-Seite aus.
            Some(g) if !art.ends_with("eltern") && g.ends_with("eltern") => (nach.to_string(), g, von.to_string()),
            Some(_) => (von.to_string(), art.to_string(), nach.to_string()),
            None if nach < von => (nach.to_string(), art.to_string(), von.to_string()),
            None => (von.to_string(), art.to_string(), nach.to_string()),
        }
    }

    fn gibt_art(&self, art: &str) -> bool {
        self.aufbau.beziehungsarten.iter().any(|a| a.kennung == art)
    }

    /// Die Linien, die eine Person in die Charaktere schreibt: (Träger, Art, Ziel).
    fn linien_von(&self, p: &Familienperson) -> Vec<(String, String, String)> {
        let mut aus = Vec::new();
        for (liste, art) in [(&p.eltern, "eltern"), (&p.adoptiv_eltern, "adoptiveltern")] {
            if !self.gibt_art(art) {
                continue;
            }
            for b in liste {
                if let Some(k) = &b.kennung
                    && k != &p.kennung
                {
                    aus.push((p.kennung.clone(), art.to_string(), k.clone()));
                }
            }
        }
        if self.gibt_art("ehe") {
            for b in &p.ehepartner {
                if let Some(k) = &b.kennung
                    && k != &p.kennung
                {
                    // Eine Ehe steht nur einmal, beim Charakter mit der kleineren Kennung.
                    let (a, z) = if p.kennung < *k { (p.kennung.clone(), k.clone()) } else { (k.clone(), p.kennung.clone()) };
                    aus.push((a, "ehe".to_string(), z));
                }
            }
        }
        aus
    }

    /// Liest eine Familien-Datei und zeigt, was sie ändern würde. Ändert nichts.
    pub fn pruefe_familien(&self, text: &str) -> Familienplan {
        let mut plan = Familienplan::default();
        let mut je_nummer: BTreeMap<u64, Zeile> = BTreeMap::new();
        let mut reihenfolge = Vec::new();
        for (i, zeile) in text.lines().enumerate() {
            let zeile = zeile.trim().trim_start_matches('\u{feff}');
            if zeile.is_empty() {
                continue;
            }
            match serde_json::from_str::<Zeile>(zeile) {
                Ok(z) => {
                    let n = z.entity_id;
                    if je_nummer.insert(n, z).is_some() {
                        plan.doppelt.push(n);
                    } else {
                        reihenfolge.push(n);
                    }
                }
                Err(f) => plan.fehlerhaft.push(format!("Zeile {}: {f}", i + 1)),
            }
        }
        for n in reihenfolge {
            let z = &je_nummer[&n];
            let k = kanka(n);
            let Some(e) = self.verzeichnis.finde_str(&k) else {
                plan.ohne_artikel.push((n, z.name.clone()));
                continue;
            };
            let liste = |l: &[Angabe]| {
                let mut v: Vec<Bezugsperson> = l.iter().filter_map(|a| self.bezugsperson(a)).collect();
                let mut gesehen = HashSet::new();
                v.retain(|b| gesehen.insert(b.kennung.clone().unwrap_or_else(|| grundform(&b.name))));
                v
            };
            plan.personen.push(Familienperson {
                kennung: k,
                titel: e.titel.clone(),
                name_passt: z.name.trim().is_empty() || verlinkung::gleicher_name(&z.name, &e.titel),
                name: z.name.clone(),
                familie: z.familie.split_whitespace().collect::<Vec<_>>().join(" "),
                eltern: liste(&z.eltern),
                ehepartner: liste(&z.ehepartner),
                adoptiv_eltern: liste(&z.adoptiv_eltern),
                sicher: z.sicher,
                begruendung: z.begruendung.clone(),
            });
        }
        let bestehend = self.bestehende_linien();
        let mut neu = HashSet::new();
        for p in &plan.personen {
            for (t, art, z) in self.linien_von(p) {
                let s = self.linienschluessel(&t, &art, &z);
                if !bestehend.contains(&s) {
                    neu.insert(s);
                }
            }
        }
        plan.neue_linien = neu.len();
        plan.baeume = self.baumplaene(&plan.personen);
        plan
    }

    fn baumplaene(&self, personen: &[Familienperson]) -> Vec<Baumplan> {
        let mut familien: Vec<String> = Vec::new();
        for p in personen {
            if !p.familie.is_empty() && !familien.iter().any(|f| grundform(f) == grundform(&p.familie)) {
                familien.push(p.familie.clone());
            }
        }
        familien
            .into_iter()
            .map(|f| {
                let artikel = self.familienartikel(&f);
                let (mitglieder, platz) = baumpersonen(personen, &f);
                Baumplan {
                    vorhanden: artikel.as_deref().and_then(|a| self.baum_der_familie(a)),
                    artikel,
                    personen: mitglieder.len(),
                    platzhalter: platz.len(),
                    familie: f,
                }
            })
            .collect()
    }
}

/// Wer in den Baum einer Familie kommt: die Personen der Familie und die
/// Charaktere, auf die sie als Eltern oder Ehepartner verweisen; dazu die
/// Namen ohne Artikel als Platzhalter.
fn baumpersonen(personen: &[Familienperson], familie: &str) -> (Vec<String>, Vec<String>) {
    let gesucht = grundform(familie);
    let mut mitglieder: Vec<String> = Vec::new();
    let mut platz: Vec<String> = Vec::new();
    for p in personen.iter().filter(|p| grundform(&p.familie) == gesucht) {
        if !mitglieder.contains(&p.kennung) {
            mitglieder.push(p.kennung.clone());
        }
        for b in p.eltern.iter().chain(&p.ehepartner).chain(&p.adoptiv_eltern) {
            match &b.kennung {
                Some(k) if !mitglieder.contains(k) => mitglieder.push(k.clone()),
                Some(_) => {}
                None if !platz.iter().any(|n| grundform(n) == grundform(&b.name)) => platz.push(b.name.clone()),
                None => {}
            }
        }
    }
    (mitglieder, platz)
}

/// Eine feste Kennung für einen Platzhalter aus seinem Namen, damit ein
/// zweites Einlesen denselben trifft.
fn platzkennung(name: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in grundform(name).bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    format!("{PLATZHALTER}{:010x}", h & 0xff_ffff_ffff)
}

/// Schreibt die Familien ein: Linien zu den Charakteren, Bäume je Familie.
/// Neue Bäume kommen unter „Stammbäume“ in der Familien-Kategorie.
pub fn uebernimm_familien(wiki: &Wiki, personen: &[Familienperson]) -> Ergebnis<Familienprotokoll> {
    let mut protokoll = Familienprotokoll::default();
    // 1. Linien zwischen Charakteren, gesammelt je Träger.
    let mut bestehend = wiki.bestehende_linien();
    let mut je_traeger: BTreeMap<String, Vec<Beziehung>> = BTreeMap::new();
    for p in personen {
        for (t, art, z) in wiki.linien_von(p) {
            let s = wiki.linienschluessel(&t, &art, &z);
            if !bestehend.insert(s) {
                continue;
            }
            let ziel = Kennung::parse(&z)?;
            je_traeger.entry(t).or_default().push(Beziehung { art, ziel, name: None, zeit: None, sicht: None });
        }
    }
    for (traeger, neu) in je_traeger {
        let Some(datei) = Kennung::parse(&traeger).ok().and_then(|k| wiki.verzeichnis.datei(&k)) else { continue };
        let mut a = Artikel::lies_datei(&datei)?;
        a.kopf.beziehungen.extend(neu.iter().cloned());
        // Der Änderungszeitpunkt bleibt: das Einlesen ist keine Bearbeitung.
        ablage::schreibe_atomar(&datei, a.schreibe()?.as_bytes())?;
        protokoll.linien.extend(neu.into_iter().map(|b| (traeger.clone(), b)));
    }

    // 2. Bäume je Familie.
    let typ = wiki.familienkategorie().ok_or_else(|| Fehler::AufbauUngueltig("Es gibt keine Kategorie „Familien“.".into()))?.to_string();
    for plan in wiki.baumplaene(personen) {
        let (mitglieder, platz) = baumpersonen(personen, &plan.familie);
        let mut linien = Vec::new();
        for p in personen.iter().filter(|p| grundform(&p.familie) == grundform(&plan.familie)) {
            for (liste, art) in [(&p.eltern, "eltern"), (&p.adoptiv_eltern, "adoptiveltern"), (&p.ehepartner, "ehe")] {
                if !wiki.gibt_art(art) {
                    continue;
                }
                for b in liste.iter().filter(|b| b.kennung.is_none()) {
                    let l = Baumlinie { von: p.kennung.clone(), art: art.to_string(), nach: platzkennung(&b.name), name: None, sicht: None };
                    if !linien.contains(&l) {
                        linien.push(l);
                    }
                }
            }
        }
        let neue_personen = |vorher: &[Baumperson]| -> Vec<Baumperson> {
            let da: HashSet<&str> = vorher.iter().map(|p| p.id.as_str()).collect();
            let unten = vorher.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
            let start = if vorher.is_empty() { 0.0 } else { unten + RASTER_Y };
            mitglieder
                .iter()
                .map(|k| (k.clone(), None))
                .chain(platz.iter().map(|n| (platzkennung(n), Some(n.clone()))))
                .filter(|(id, _)| !da.contains(id.as_str()))
                .enumerate()
                .map(|(i, (id, name))| Baumperson { id, name, rahmen: None, sicht: None, x: (i % 8) as f64 * RASTER_X, y: start + (i / 8) as f64 * RASTER_Y })
                .collect()
        };
        match &plan.vorhanden {
            Some(baum) => {
                let Some(datei) = Kennung::parse(baum).ok().and_then(|k| wiki.verzeichnis.datei(&k)) else { continue };
                let mut a = Artikel::lies_datei(&datei)?;
                let Some(alt) = a.kopf.stammbaum.clone() else { continue };
                let mut neu = alt.clone();
                neu.personen.extend(neue_personen(&alt.personen));
                for l in linien {
                    if !neu.linien.iter().any(|x| x.von == l.von && x.art == l.art && x.nach == l.nach) {
                        neu.linien.push(l);
                    }
                }
                if neu != alt {
                    a.kopf.stammbaum = Some(neu);
                    ablage::schreibe_atomar(&datei, a.schreibe()?.as_bytes())?;
                    protokoll.ergaenzt.push((baum.clone(), alt));
                }
            }
            None => {
                let familie = plan.artikel.as_deref().and_then(|k| Kennung::parse(k).ok());
                let bild = plan.artikel.as_deref().and_then(|k| wiki.verzeichnis.finde_str(k)).and_then(|e| e.bild.clone());
                let baum = Stammbaum { rahmen: RAHMEN.to_string(), familie, personen: neue_personen(&[]), linien, ..Default::default() };
                let k = schreiben::lege_an_mit(wiki.verzeichnis, wiki.aufbau, &format!("Stammbaum {}", plan.familie), &typ, Some(UNTER), None, |kopf| {
                    kopf.stammbaum = Some(baum);
                    kopf.bild = bild;
                })?;
                protokoll.neue_baeume.push(k.als_str().to_string());
            }
        }
    }
    Ok(protokoll)
}

/// Nimmt die Linien zurück und setzt ergänzte Bäume auf ihren alten Stand.
/// Neu angelegte Bäume wirft die Oberfläche in den Papierkorb.
pub fn nimm_familien_zurueck(wiki: &Wiki, protokoll: &Familienprotokoll) -> Ergebnis<usize> {
    let mut je_traeger: HashMap<&str, Vec<&Beziehung>> = HashMap::new();
    for (t, b) in &protokoll.linien {
        je_traeger.entry(t.as_str()).or_default().push(b);
    }
    let mut anzahl = 0;
    for (traeger, weg) in je_traeger {
        let Some(datei) = Kennung::parse(traeger).ok().and_then(|k| wiki.verzeichnis.datei(&k)) else { continue };
        let mut a = Artikel::lies_datei(&datei)?;
        let vorher = a.kopf.beziehungen.len();
        a.kopf.beziehungen.retain(|b| !weg.iter().any(|w| w.art == b.art && w.ziel == b.ziel && w.name == b.name));
        if a.kopf.beziehungen.len() != vorher {
            anzahl += vorher - a.kopf.beziehungen.len();
            ablage::schreibe_atomar(&datei, a.schreibe()?.as_bytes())?;
        }
    }
    for (baum, alt) in &protokoll.ergaenzt {
        let Some(datei) = Kennung::parse(baum).ok().and_then(|k| wiki.verzeichnis.datei(&k)) else { continue };
        let mut a = Artikel::lies_datei(&datei)?;
        a.kopf.stammbaum = Some(alt.clone());
        ablage::schreibe_atomar(&datei, a.schreibe()?.as_bytes())?;
    }
    Ok(anzahl)
}
