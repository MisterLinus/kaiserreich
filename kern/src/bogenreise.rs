//! Charakterbögen zwischen Spielern und Spielleitung (0.6.4).
//!
//! Beide Seiten halten ihre eigene Datei und gleichen sie über den Dienst ab
//! (`dienst/src/boegen.rs`). Jeder Bogen reist verschlossen mit dem Schlüssel
//! des Kontos, dem er gehört. Vereint wird Zeile für Zeile mit
//! [`crate::bogen::vereine`], also gehen Änderungen ohne Netz nicht verloren.
//!
//! **Verdecktes.** Was nur die Spielleitung sehen darf, fällt heraus, bevor
//! der Bogen verschlossen wird. Hatte der Spieler die Zeile vorher schon,
//! geht statt ihr nur mit, dass sie weg ist. Ändert er sie zugleich, gilt die
//! Spielleitung.
//!
//! **Fremdes.** Von einem Konto nimmt die Spielleitung nur Bögen an, die hier
//! neu sind oder ihm schon gehören. Wem ein Bogen gehört, bestimmt sie allein.
//!
//! **Löschen.** Fehlt ein Bogen hier, ohne dass ihn jemand weggeworfen hat,
//! holt die App ihn neu. Wegwerfen geht immer in den Papierkorb.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::bogen::{self, Bogen, Bogenordner, Freigabe, Schreiber, Vereinbar, Vermerk, geheime, ist_verdeckt, kannte, liegt_in, mit_vorgaengern, verdeckte_kennungen, vermerke, zerlege};
use crate::cloud::Wer;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::geraete::{Wache, aus_hex};
use crate::kampagne::{self, Kampagnenordner, Sicht};
use crate::kennung::Kennung;
use crate::krypto::{self, Schluessel};
use crate::papierkorb;
use crate::regelwerk::{Regelordner, Regelwerk};
use crate::schutz::hex;
use crate::spielerwelt::{self, Blick, Weltordner, Weltsicht, Wikifigur};

/// Unter diesem Namen liegen beim Dienst die Regeln eines Kontos.
pub const REGELN: &str = "regeln";
const BASIS: &str = "cloud/boegen.json";
/// So oft beginnt ein Bogen neu, wenn die andere Seite schneller war.
const VERSUCHE: usize = 4;

// ---------- Was der Dienst kann ----------

/// Eine Zeile der Liste beim Dienst.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Zeile {
    pub fassung: u64,
    #[serde(default)]
    pub weg: bool,
    /// Ob die Spielleitung zuletzt geschrieben hat.
    #[serde(default)]
    pub spielleitung: bool,
}

/// Was der Dienst zu einem Namen hat.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Stand {
    pub fassung: u64,
    #[serde(default)]
    pub weg: bool,
    #[serde(default)]
    pub spielleitung: bool,
    #[serde(default)]
    pub daten: String,
}

/// Der Weg zum Dienst für ein Konto. In Tests ein nachgebauter.
pub trait Fach {
    fn hole(&self, name: &str) -> Ergebnis<Option<Stand>>;
    /// `daten` ist `None` für „weggeworfen“. Liefert die neue Fassung, oder
    /// `None`, wenn die andere Seite schneller war.
    fn schreibe(&self, name: &str, basis: u64, daten: Option<&str>) -> Ergebnis<Option<u64>>;
    fn hole_bild(&self, name: &str, bild: &str) -> Ergebnis<Option<String>>;
    fn schreibe_bild(&self, name: &str, bild: &str, daten: &str) -> Ergebnis<()>;
    /// Räumt alle Bilder weg, die hier nicht genannt sind (0.6.10). Falsch,
    /// wenn es nicht ging; dann bleibt alles liegen.
    fn behalte(&self, _name: &str, _fassung: u64, _bilder: &BTreeSet<String>) -> Ergebnis<bool> {
        Ok(false)
    }
}

// ---------- Was dieses Gerät zuletzt mit dem Dienst gemeinsam hatte ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gemeinsam {
    pub fassung: u64,
    /// Prüfwert dessen, was von hier dort liegt.
    pub pruef: String,
    /// Dort weggeworfen, und das ist hier schon umgesetzt.
    pub weg: bool,
    /// Ein anderes Gerät der Spielleitung hat ihn weggenommen. Der
    /// Geräteabgleich bringt es, bis dahin geschieht hier nichts.
    pub wartet: bool,
    /// Bilder, die dort liegen.
    pub bilder: BTreeSet<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Basis {
    /// Je Konto und Bogen. Die Regeln stehen unter [`REGELN`].
    pub konten: BTreeMap<String, BTreeMap<String, Gemeinsam>>,
    /// Hier ausdrücklich weggeworfen, der Dienst weiß es noch nicht.
    pub weggeworfen: BTreeSet<String>,
}

impl Datenordner {
    /// Lässt sich der Stand nicht lesen, beginnt er neu. Das löscht nichts:
    /// Ohne ihn vereint der Abgleich beide Seiten.
    pub fn bogenbasis(&self) -> Ergebnis<Basis> {
        let pfad = self.wurzel.join(BASIS);
        if !pfad.is_file() {
            return Ok(Basis::default());
        }
        match ablage::lies_bytes(&pfad) {
            Ok(b) => Ok(serde_json::from_slice(&b).unwrap_or_default()),
            Err(Fehler::NichtEntschluesselbar(_)) => Ok(Basis::default()),
            Err(f) => Err(f),
        }
    }

    pub fn speichere_bogenbasis(&self, b: &Basis) -> Ergebnis<()> {
        bogen::schreibe_verschluesselt(self, &self.wurzel.join(BASIS), &serde_json::to_string(b).expect("immer schreibbar"))
    }

    /// Merkt sich, dass jemand diesen Bogen wegwerfen wollte. Wer das ruft,
    /// hält die Schreibsperre.
    pub fn merke_weggeworfen(&self, id: &Kennung) -> Ergebnis<()> {
        let mut b = self.bogenbasis()?;
        b.weggeworfen.insert(id.to_string());
        self.speichere_bogenbasis(&b)
    }
}

// ---------- Verdecktes ----------

/// Entfernt Verdecktes, das keine eigene Zeile ist, etwa in einer Begrenzung.
pub(crate) fn ohne_inneres(w: &mut Value) {
    match w {
        Value::Array(l) => {
            l.retain(|x| !ist_verdeckt(x));
            l.iter_mut().for_each(ohne_inneres);
        }
        Value::Object(o) => {
            o.retain(|_, x| !ist_verdeckt(x));
            o.values_mut().for_each(ohne_inneres);
        }
        _ => {}
    }
}

/// Was nur die Spielleitung führt und nie über das Konto eines Spielers läuft.
const NUR_HIER: [&str; 2] = ["freigaben", "leitung"];

fn nur_hier(ort: &str) -> bool {
    ort.split('/').next().is_some_and(|w| NUR_HIER.contains(&w))
}

/// Der Bogen, wie ihn der Spieler bekommt. Was er einmal sehen konnte und
/// jetzt nicht mehr, wird ihm als weg gemeldet; was er nie sah, gar nicht.
/// `dort` ist, was zuletzt beim Dienst lag: Was der Spieler dort zu einer
/// Stelle behauptet, die er nicht kennen kann, bekommt er unverändert zurück,
/// ob es sie gibt oder nicht.
pub fn fuer_spieler(b: &Bogen, dort: Option<&Bogen>) -> Bogen {
    let stellen = zerlege(b);
    let geheim = geheime(&stellen);
    let kennungen = verdeckte_kennungen(&stellen, &geheim);
    let zu = |ort: &str| nur_hier(ort) || liegt_in(ort, &geheim);
    let mut w = serde_json::to_value(b).expect("immer schreibbar");
    let felder = w.as_object_mut().expect("ein Bogen");
    for f in ["buch", "ersetzt"].into_iter().chain(NUR_HIER) {
        felder.remove(f);
    }
    ohne_inneres(&mut w);
    let mut neu: Bogen = serde_json::from_value(w).expect("eben geschrieben");
    neu.verbraucht.retain(|v| !kennungen.contains(&v.faehigkeit) && !kennungen.contains(v.id.split('@').next().unwrap_or_default()));
    // Auch der Platz einer verdeckten Seite in der Anordnung bleibt hier (0.6.7).
    neu.bausteine.retain(|x| !kennungen.contains(&x.id));
    neu.aufstiege.iter_mut().for_each(|a| a.dazu.retain(|id| !kennungen.contains(id)));
    neu.buch = b
        .buch
        .iter()
        .filter(|(ort, v)| !nur_hier(ort) && !(v.nie && (v.weg || zu(ort))))
        .map(|(ort, v)| (ort.clone(), Vermerk { weg: v.weg || zu(ort), nie: false, ..v.clone() }))
        .collect();
    for (ort, v) in dort.iter().flat_map(|d| &d.buch) {
        neu.buch.entry(ort.clone()).or_insert_with(|| Vermerk { weg: true, nie: false, ..v.clone() });
    }
    neu.ersetzt = b
        .ersetzt
        .iter()
        .filter(|e| !e.geheim && !zu(&e.ort) && !ist_verdeckt(&e.wert))
        .cloned()
        .map(|mut e| {
            ohne_inneres(&mut e.wert);
            e
        })
        .collect();
    neu
}

/// Nimmt an, was von einem Spieler kam. Verdecktes bleibt, wie es hier ist,
/// und der Bogen gehört weiter dem Konto. `stand` gilt, wenn es ihn hier nicht
/// (mehr) gibt.
fn nimm_an(hier: Option<&Bogen>, dort: &Bogen, konto: &str, stand: &str, s: Schreiber, jetzt: i64) -> Ergebnis<Bogen> {
    let mut dort = dort.clone();
    dort.freigaben.clear();
    dort.leitung.clear();
    dort.buch.retain(|ort, _| !nur_hier(ort));
    dort.buch.values_mut().for_each(|v| v.nie = false);
    let mut neu = match hier {
        None => dort,
        Some(h) => {
            let mut hier = h.clone();
            // Folgen vereinen sich von selbst richtig.
            let mut geheim: BTreeSet<String> = geheime(&zerlege(h)).into_iter().filter(|o| !o.ends_with("/#")).collect();
            let nie: BTreeSet<String> = h.buch.iter().filter(|(ort, v)| v.nie && !ort.ends_with("/#") && (v.weg || liegt_in(ort, &geheim))).map(|(ort, _)| ort.clone()).collect();
            geheim.extend(nie.iter().cloned());
            if !geheim.is_empty() {
                // Was der Spieler an einer verdeckten Zeile noch geändert hat,
                // gilt nicht. Der Vermerk hier wird der neuere, sonst käme
                // seine Fassung bei ihm immer wieder. Ist sie bei ihm schon
                // weg, genügt ein gemeinsamer Vermerk.
                for (ort, fremd) in dort.buch.iter().filter(|(ort, _)| liegt_in(ort, &geheim) && !liegt_in(ort, &nie)) {
                    let v = hier.buch.entry(ort.clone()).or_default();
                    let hat_noch = !fremd.weg && (&fremd.geraet, fremd.am) == (&v.geraet, v.am);
                    if fremd.weg && !kannte(v, fremd) {
                        let fremd_gilt = kannte(fremd, v) || (fremd.am, &fremd.geraet) > (v.am, &v.geraet);
                        let (neuere, aeltere) = if fremd_gilt { (fremd, &*v) } else { (&*v, fremd) };
                        *v = Vermerk { weg: v.weg, nie: v.nie, ..mit_vorgaengern(neuere.clone(), aeltere) };
                    } else if hat_noch || !kannte(v, fremd) {
                        *v = ueberbietet(v, fremd, s, jetzt);
                    }
                }
                dort.buch.retain(|ort, _| !liegt_in(ort, &geheim));
                dort.ersetzt.retain(|e| !liegt_in(&e.ort, &geheim));
                dort = ohne_orte(&dort, &geheim)?;
            }
            // Was die Spielleitung hineingelegt hat und jeder Wurf bleiben, wie
            // sie hier sind, auch wenn er sie geändert oder weggenommen hat.
            let fest: BTreeSet<String> = h
                .leitung
                .iter()
                .map(|l| format!("seiten/={}", l.id))
                .chain(h.wurfbuch.iter().map(|w| format!("wurfbuch/={}", w.id)))
                .chain((dort.zustand != h.zustand).then(|| "zustand".to_string()))
                .filter(|ort| !liegt_in(ort, &geheim))
                .collect();
            if !fest.is_empty() {
                for (ort, fremd) in dort.buch.iter().filter(|(ort, _)| liegt_in(ort, &fest)) {
                    let v = hier.buch.entry(ort.clone()).or_default();
                    if !kannte(v, fremd) {
                        *v = ueberbietet(v, fremd, s, jetzt);
                    }
                }
                dort.buch.retain(|ort, _| !liegt_in(ort, &fest));
                dort.ersetzt.retain(|e| !liegt_in(&e.ort, &fest));
                dort = ohne_orte(&dort, &fest)?;
            }
            let mut neu = bogen::vereine(&hier, &dort)?;
            // Auch eine Folge, von der er nichts wissen kann, bleibt unerwähnt.
            let zu = geheime(&zerlege(&neu));
            for (ort, _) in h.buch.iter().filter(|(ort, v)| v.nie && ort.ends_with("/#")) {
                if let Some(v) = neu.buch.get_mut(ort).filter(|v| v.weg || liegt_in(ort, &zu)) {
                    v.nie = true;
                }
            }
            neu
        }
    };
    // Ob er gefallen ist, sagt nur die Spielleitung (0.6.13).
    let stand = hier.map_or(stand, |h| h.zustand.as_str());
    // Und ein Charakter hat höchstens einen Platz und einen Wechselwunsch.
    if neu.besitzer != konto || neu.zustand != stand || neu.kampagnen.len() > 2 {
        let vorher = neu.clone();
        neu.besitzer = konto.into();
        neu.zustand = stand.into();
        neu.kampagnen.truncate(2);
        vermerke(Some(&vorher), &mut neu, s, jetzt);
    }
    Ok(neu)
}

/// Der Vermerk `v`, neuer als alles, was `fremd` und er selbst kennen.
fn ueberbietet(v: &Vermerk, fremd: &Vermerk, s: Schreiber, jetzt: i64) -> Vermerk {
    let spaetestens = v.am.max(fremd.am).max(v.kennt.values().chain(fremd.kennt.values()).copied().max().unwrap_or(0));
    let mut kennt = v.kennt.clone();
    for (g, am) in fremd.kennt.iter().map(|(g, am)| (g, *am)).chain([(&fremd.geraet, fremd.am), (&v.geraet, v.am)]) {
        let bis = kennt.entry(g.clone()).or_default();
        *bis = am.max(*bis);
    }
    kennt.retain(|g, _| !g.is_empty() && g != s.geraet);
    Vermerk { am: jetzt.max(spaetestens + 1), geraet: s.geraet.into(), von: s.wer.into(), kennt, ..v.clone() }
}

fn ohne_orte(b: &Bogen, orte: &BTreeSet<String>) -> Ergebnis<Bogen> {
    let mut stellen = zerlege(b);
    stellen.retain(|ort, _| !liegt_in(ort, orte));
    // Eine Folge ohne ihre Zeilen ist keine Liste mehr.
    let da: BTreeSet<String> = stellen.keys().cloned().collect();
    stellen.retain(|ort, _| ort.strip_suffix("/#").is_none_or(|liste| da.range(format!("{liste}/=")..).next().is_some_and(|o| o.starts_with(&format!("{liste}/=")))));
    let mut w = bogen::setze_zusammen(&stellen);
    w["formatversion"] = b.formatversion.into();
    w["id"] = b.id.als_str().into();
    let mut neu: Bogen = serde_json::from_value(w).map_err(|_| kaputt("Ein Bogen passt nicht zusammen."))?;
    (neu.buch, neu.ersetzt) = (b.buch.clone(), b.ersetzt.clone());
    Ok(neu)
}

// ---------- Die Regeln eines Spielers ----------

/// Die Regeln, wie sie ein Spieler bekommt: ohne das, was nur die
/// Spielleitung sehen darf, und ohne Einträge, die niemand wählen kann,
/// außer die Spielleitung hat sie einem seiner Charaktere gegeben. Was er
/// selbst in seinen Bogen schreibt, öffnet ihm nichts.
pub fn regeln_fuer(r: &Regelwerk, seine: &[Bogen], sieht: &dyn Fn(&str) -> bool) -> Regelwerk {
    regeln_mit(r, seine, &BTreeSet::new(), sieht)
}

/// Wie [`regeln_fuer`], dazu was seine Kampagnen freigeben (0.6.8).
fn regeln_mit(r: &Regelwerk, seine: &[Bogen], frei: &BTreeSet<String>, sieht: &dyn Fn(&str) -> bool) -> Regelwerk {
    let mut gegeben: BTreeSet<String> = seine
        .iter()
        .flat_map(|b| {
            let steht = kennungen_in(&fuer_spieler(b, None));
            b.freigaben.iter().map(|f| f.id.clone()).filter(move |id| steht.contains(id))
        })
        .collect();
    gegeben.extend(frei.iter().cloned());
    // Bringt das Gegebene einen eigenen Vorrat mit, gehört der dazu (0.6.7).
    let mit: Vec<String> = r.eintraege.iter().filter(|e| gegeben.contains(&e.id)).flat_map(|e| &e.wirkungen).filter(|w| r.eintrag(&w.ziel).is_some_and(|z| z.liste == "vorrat")).map(|w| w.ziel.clone()).collect();
    gegeben.extend(mit);
    // Was ein Volk von selbst mitbringt, braucht auch der Spieler zum Rechnen
    // (0.6.21), aber nur, wenn er das Volk kennen darf.
    let gebracht: Vec<String> = seine
        .iter()
        .flat_map(|b| crate::rechner::gebracht(r, b))
        .filter(|(_, von)| r.eintrag(von).is_some_and(|v| v.ist_offen() || !v.verdeckt && gegeben.contains(von)))
        .map(|(id, _)| id)
        .collect();
    gegeben.extend(gebracht);
    let mut neu = Regelwerk { eintraege: vec![], verlauf: vec![], ersetzt: vec![], buch: BTreeMap::new(), ..r.clone() };
    neu.verlauf = r.fassung().map(|f| crate::regelwerk::Fassung { notiz: String::new(), ..f.clone() }).into_iter().collect();
    // Was nur zu einem Volk gehört, das er nicht kennt, kennt er auch nicht (0.6.19).
    let fremd: BTreeSet<&str> = r.eintraege.iter().filter(|e| e.liste == "volk" && !(e.ist_offen() || !e.verdeckt && gegeben.contains(&e.id))).map(|e| e.id.as_str()).collect();
    let gehoert_fremden = |e: &crate::regelwerk::Eintrag| !e.bezug.is_empty() && e.bezug.iter().all(|b| fremd.contains(b.as_str()));
    let sichtbar = |e: &&crate::regelwerk::Eintrag| !e.verdeckt && (e.ist_offen() && !gehoert_fremden(e) || gegeben.contains(&e.id));
    let da: BTreeSet<&str> = r.eintraege.iter().filter(sichtbar).map(|e| e.id.as_str()).collect();
    for e in r.eintraege.iter().filter(sichtbar) {
        let mut w = serde_json::to_value(e).expect("immer schreibbar");
        ohne_inneres(&mut w);
        let mut e: crate::regelwerk::Eintrag = serde_json::from_value(w).expect("eben geschrieben");
        // Notizen für die Pflege der Regeln, nicht für Spieler.
        (e.gegenlesen, e.offen) = (false, vec![]);
        // Was diese App nicht kennt, kann sie auch nicht prüfen (0.6.21).
        e.weitere = Default::default();
        e.schliesst_aus.retain(|id| da.contains(id.as_str()));
        e.bezug.retain(|id| !fremd.contains(id.as_str()));
        e.ohne_fremde(&|id| r.eintrag(id).is_some() && !da.contains(id));
        // Einen Artikel, den er nicht sieht, nennt ihm niemand.
        if !e.artikel.is_empty() && !sieht(&e.artikel) {
            e.artikel.clear();
        }
        neu.eintraege.push(e);
    }
    neu
}

/// Hält fest, was die Spielleitung einem Charakter gibt, obwohl es niemand
/// wählen kann. Zählt nur, was sie jetzt selbst hinzufügt; gehörte der Bogen
/// bisher ihr, zählt alles darin.
pub fn gib_frei(r: &Regelwerk, gelesen: Option<&Bogen>, neu: &mut Bogen) {
    let vorher = gelesen.filter(|g| !matches!(g.besitzer.as_str(), "" | "spielleitung")).map(kennungen_in).unwrap_or_default();
    let jetzt = kennungen_in(neu);
    for e in r.eintraege.iter().filter(|e| !e.verdeckt && !e.ist_offen() && jetzt.contains(&e.id) && !vorher.contains(&e.id)) {
        if !neu.freigaben.iter().any(|f| f.id == e.id) {
            neu.freigaben.push(Freigabe { id: e.id.clone(), ..Default::default() });
        }
    }
}

/// Merkt sich, welche Seiten die Spielleitung hineinlegt (0.6.5). Wie bei
/// [`gib_frei`] zählt nur, was sie jetzt selbst dazutut.
pub fn merke_leitung(gelesen: Option<&Bogen>, neu: &mut Bogen) {
    let vorher: BTreeSet<&str> = gelesen.filter(|g| !matches!(g.besitzer.as_str(), "" | "spielleitung")).into_iter().flat_map(|g| &g.seiten).map(|s| s.id.as_str()).collect();
    let dazu: Vec<String> = neu.seiten.iter().filter(|s| s.von == "spielleitung" && !vorher.contains(s.id.as_str()) && !neu.leitung.iter().any(|l| l.id == s.id)).map(|s| s.id.clone()).collect();
    // Ob er einen Artikel sieht, klärt sich erst danach. Bis dahin: nein.
    neu.seiten.iter_mut().filter(|s| s.geheim || (s.art == "artikel" && dazu.contains(&s.id))).for_each(|s| s.verdeckt = true);
    neu.leitung.extend(dazu.into_iter().map(|id| Freigabe { id, ..Default::default() }));
    // Was weg ist, kommt vielleicht mit „Rückgängig“ wieder und bleibt gemerkt.
}

/// Was ein Spieler nur lesen darf, bleibt beim Speichern, wie es war.
pub fn bewahre(da: &Bogen, neu: &mut Bogen) {
    neu.wurfbuch.retain(|w| !da.wurfbuch.iter().any(|d| d.id == w.id));
    neu.wurfbuch.splice(0..0, da.wurfbuch.iter().cloned());
    for (i, s) in da.seiten.iter().enumerate().filter(|(_, s)| s.von == "spielleitung") {
        match neu.seiten.iter_mut().find(|n| n.id == s.id) {
            // In einen anderen Ordner legen darf er sie auch nicht: Sonst
            // läge sie bei der Spielleitung woanders als bei ihm.
            Some(n) => *n = s.clone(),
            None => neu.seiten.insert(i.min(neu.seiten.len()), s.clone()),
        }
    }
    neu.seiten.iter_mut().filter(|s| s.von == "spielleitung" && !da.seiten.iter().any(|d| d.id == s.id)).for_each(|s| s.von.clear());
}

/// Setzt, was der Spieler nicht sehen darf: noch nicht Übergebenes und
/// Verweise auf Artikel, die er nicht sieht (0.6.5). `None`, wenn alles stimmt.
pub fn mit_sicht(b: &Bogen, sieht: &dyn Fn(&str) -> bool) -> Option<Bogen> {
    let mut neu = b.clone();
    for s in neu.seiten.iter_mut().filter(|s| s.art == "artikel" || s.von == "spielleitung") {
        s.verdeckt = s.geheim || (s.art == "artikel" && !sieht(&s.ziel));
    }
    (neu != *b).then_some(neu)
}

/// Was schon auf dem Bogen steht, bleibt für ihn sichtbar, auch wenn es ab
/// jetzt sonst niemand mehr sieht (0.6.5).
pub(crate) fn behalte(ids: &[String], b: &mut Bogen) {
    let steht = kennungen_in(b);
    for id in ids.iter().filter(|id| steht.contains(*id)) {
        if !b.freigaben.iter().any(|f| f.id == *id) {
            b.freigaben.push(Freigabe { id: id.clone(), ..Default::default() });
        }
    }
}

/// Die Einträge der Regeln, auf die ein Bogen verweist.
pub(crate) fn kennungen_in(b: &Bogen) -> BTreeSet<String> {
    fn nimm(w: &Value, aus: &mut BTreeSet<String>) {
        match w {
            // Freie Wahlen heißen etwa `vorteil:klettern`.
            Value::String(s) => drop(aus.insert(s.rsplit(':').next().unwrap_or_default().into())),
            Value::Array(l) => l.iter().for_each(|x| nimm(x, aus)),
            _ => {}
        }
    }
    fn sammle(w: &Value, aus: &mut BTreeSet<String>) {
        match w {
            Value::Array(l) => l.iter().for_each(|x| sammle(x, aus)),
            Value::Object(o) => {
                for (k, x) in o.iter().filter(|(k, _)| *k != "buch" && *k != "ersetzt") {
                    if k == "vorlage" || k == "gewaehlt" { nimm(x, aus) } else { sammle(x, aus) }
                }
            }
            _ => {}
        }
    }
    let mut aus = BTreeSet::new();
    sammle(&serde_json::to_value(b).expect("immer schreibbar"), &mut aus);
    aus
}

/// Alles, was neben den eigenen Bögen zu einem Konto reist.
struct Paket {
    regeln: Regelwerk,
    kampagnen: Vec<Sicht>,
    welt: Weltsicht,
    weltdateien: BTreeMap<String, Vec<u8>>,
}

/// Was dieses Konto von Regeln, Kampagnen und Mitspielern bekommt. `None`,
/// solange es keine Regeln gibt. Schreibt nichts.
fn paket(daten: &Datenordner, konto: &Kennung, sieht: &dyn Fn(&str) -> bool, todestag: &dyn Fn(&str) -> String, figur: &dyn Fn(&str) -> Option<Wikifigur>) -> Ergebnis<Option<Paket>> {
    let r = Regelordner::neu(daten)?.lies()?;
    if r.eintraege.is_empty() {
        return Ok(None);
    }
    let seine: Vec<Bogen> = Bogenordner::neu(daten)?.alle().into_iter().filter_map(|g| g.ergebnis.ok()).filter(|b| b.besitzer == konto.als_str()).collect();
    let kampagnen = Kampagnenordner::neu(daten)?.sichten(konto.als_str(), &r, sieht)?;
    let mut frei: BTreeSet<String> = kampagnen.iter().flat_map(|k| k.freigaben.iter().cloned()).collect();
    frei.extend(kampagnen.iter().flat_map(|k| kampagne::bringt_mit(k, &r, &seine)));
    let mut soll = regeln_mit(&r, &seine, &frei, sieht);
    kampagne::lege_bei(&mut soll, &kampagnen);
    // Friedhöfe und Profile aller Spieler, wie er sie sehen darf (0.6.13).
    let boegen: Vec<Bogen> = Bogenordner::neu(daten)?.alle().into_iter().filter_map(|g| g.ergebnis.ok()).collect();
    let (welt, weltdateien) = Weltordner::neu(daten)?.sicht_mit_dateien(&Blick { konto: konto.als_str(), sieht: sieht, todestag, figur }, &spielerwelt::konten(daten)?, &boegen, &r)?;
    spielerwelt::lege_bei(&mut soll, &welt);
    Ok(Some(Paket { regeln: soll, kampagnen, welt, weltdateien }))
}

/// Wo eine Datei liegt, die eine Kampagne in dieser Sicht nennt.
fn kampagnendatei(ordner: &Kampagnenordner, boegen: &Bogenordner, k: &Sicht, name: &str) -> Option<PathBuf> {
    let von = |p: &kampagne::Person| (p.bild == name).then(|| boegen.bildpfad(&Kennung::parse(&p.bogen).ok()?, name)).flatten();
    ordner.dateipfad(&Kennung::parse(&k.id).ok()?, name).or_else(|| k.plaetze.iter().filter_map(|p| p.person.as_ref()).find_map(von)).or_else(|| {
        // Ein Bild aus einem Blog liegt bei dem Bogen, in dem der Beitrag steht.
        let b = k.blogs.iter().flat_map(|b| &b.beitraege).find(|b| b.bilder.iter().any(|x| x == name))?;
        boegen.bildpfad(&Kennung::parse(&b.bogen).ok()?, name)
    })
}

/// „Ansehen als …“ (0.6.13): baut in einem leeren Datenordner auf, was dieses
/// Konto auf seinem Gerät hätte. Es ist derselbe Inhalt, der auch zu ihm
/// reist, aus denselben Funktionen; Verborgenes kommt also gar nicht erst
/// dorthin. Am echten Datenordner ändert das nichts.
pub fn baue_ansicht(quelle: &Datenordner, konto: &Kennung, sieht: &dyn Fn(&str) -> bool, todestag: &dyn Fn(&str) -> String, figur: &dyn Fn(&str) -> Option<Wikifigur>, ziel: &Datenordner) -> Ergebnis<()> {
    let (dort, hier) = (Bogenordner::neu(quelle)?, Bogenordner::neu(ziel)?);
    for b in dort.alle().into_iter().filter_map(|g| g.ergebnis.ok()).filter(|b| b.besitzer == konto.als_str()) {
        let b = fuer_spieler(&mit_sicht(&b, sieht).unwrap_or(b), None);
        bogen::schreibe_verschluesselt(ziel, &hier.pfad(&b.id), &b.als_text())?;
        for name in bildnamen(&b) {
            if let Some(pfad) = dort.bildpfad(&b.id, &name) {
                hier.schreibe_bild(&b.id, &name, &ablage::lies_bytes(&pfad)?)?;
            }
        }
        for a in &b.anhaenge {
            if let Some(pfad) = dort.anhangpfad(&b.id, &a.datei) {
                hier.schreibe_bild(&b.id, &a.datei, &ablage::lies_bytes(&pfad)?)?;
            }
        }
    }
    let Some(p) = paket(quelle, konto, sieht, todestag, figur)? else { return Ok(()) };
    bogen::schreibe_verschluesselt(ziel, &Regelordner::neu(ziel)?.pfad(), &p.regeln.text())?;
    let (ordner, neu) = (Kampagnenordner::neu(quelle)?, Kampagnenordner::neu(ziel)?);
    for k in &p.kampagnen {
        let Ok(id) = Kennung::parse(&k.id) else { continue };
        for name in k.dateien().into_iter().filter(|n| kampagne::kurzname(n).is_some()) {
            if let Some(pfad) = kampagnendatei(&ordner, &dort, k, &name) {
                neu.schreibe_datei(&id, &name, &ablage::lies_bytes(&pfad)?)?;
            }
        }
        for a in &k.ablage {
            if let Some(pfad) = ordner.dateipfad(&id, &a.datei) {
                neu.schreibe_datei(&id, &a.datei, &ablage::lies_bytes(&pfad)?)?;
            }
        }
        for a in &k.anhaenge {
            if let Some(pfad) = Kennung::parse(&a.bogen).ok().and_then(|b| dort.anhangpfad(&b, &a.datei)) {
                neu.schreibe_datei(&id, &a.datei, &ablage::lies_bytes(&pfad)?)?;
            }
        }
    }
    let welt = Weltordner::neu(ziel)?;
    for (name, bytes) in &p.weltdateien {
        welt.schreibe_reisedatei(name, bytes)?;
    }
    Ok(())
}

// ---------- Der Abgleich ----------

fn kaputt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

/// Wer hier abgleicht, für genau ein Konto.
pub struct Reise<'a> {
    pub daten: &'a Datenordner,
    pub konto: &'a Kennung,
    pub schluessel: &'a Schluessel,
    /// Ob das die App der Spielleitung ist.
    pub spielleitung: bool,
    pub geraet: &'a str,
    pub wache: &'a Wache,
    pub fach: &'a dyn Fach,
    /// Ob dieses Konto einen Wikiartikel sieht, als `Arbeitsbereich/Kennung`
    /// (0.6.5). Beim Spieler fragt niemand danach.
    pub sieht: &'a dyn Fn(&str) -> bool,
    /// Das Todesdatum aus einem Artikel, wie dieses Konto ihn sieht (0.6.13).
    pub todestag: &'a dyn Fn(&str) -> String,
    /// Siehe [`Blick::figur`].
    pub figur: &'a dyn Fn(&str) -> Option<Wikifigur>,
}

/// Was ein Abgleich getan hat.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Ergebnisse {
    /// Bögen, die sich hier geändert haben.
    pub hier: BTreeSet<String>,
    pub hochgeladen: usize,
    pub regeln: bool,
    /// Plätze in Kampagnen wurden vergeben oder frei (0.6.8).
    pub kampagnen: bool,
    /// Was sich nicht abgleichen ließ, je Bogen ein Satz. Die übrigen gehen weiter.
    pub probleme: BTreeMap<String, String>,
}

impl Ergebnisse {
    pub fn etwas(&self) -> bool {
        !self.hier.is_empty() || self.hochgeladen > 0 || self.regeln
    }
}

fn pruefwert(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))
}

pub(crate) fn bildnamen(b: &Bogen) -> BTreeSet<String> {
    [&b.bild].into_iter().chain(b.gegenstaende.iter().map(|g| &g.bild)).chain(b.begleiter.iter().map(|x| &x.bild)).chain(b.blog.iter().flat_map(|x| &x.bilder).map(|x| &x.id)).filter(|n| !n.is_empty()).cloned().collect()
}

/// So viele Dateien nimmt der Dienst je Fach an, mit etwas Luft.
const DATEIEN_JE_KONTO: usize = 190;

/// Mehr PDFs je Bogen reisen nicht. Anlegen lässt die App nur fünf; kommen
/// auf zwei Geräten zugleich welche dazu, sind es kurz mehr.
const ANHAENGE: usize = 10;

/// Die Stücke einer PDF-Datei, wie sie beim Dienst heißen (0.6.26).
fn stuecke_von(datei: &str, groesse: i64) -> Vec<String> {
    kampagne::ablagename(datei).filter(|_| datei.ends_with(".pdf")).map_or(vec![], |kurz| (0..kampagne::stuecke(groesse)).map(|i| format!("{kurz}-{i}")).collect())
}

fn anhangstuecke(b: &Bogen) -> BTreeSet<String> {
    b.anhaenge.iter().take(ANHAENGE).flat_map(|a| stuecke_von(&a.datei, a.groesse)).collect()
}

/// Fehler, nach denen es bei keinem Bogen weitergeht.
fn haelt_auf(f: &Fehler) -> bool {
    matches!(f, Fehler::ServerWeg { .. } | Fehler::Abgebrochen | Fehler::Gesperrt | Fehler::NurSpielleitung)
}

impl Reise<'_> {
    fn zweck(&self, was: &str) -> Vec<u8> {
        Wer::Spieler(self.konto.clone()).zweck(&format!("bogen-{was}"))
    }

    fn schliesse(&self, was: &str, klar: &[u8]) -> String {
        hex(&krypto::versiegle(self.schluessel, klar, &self.zweck(was)))
    }

    fn oeffne(&self, was: &str, daten: &str) -> Option<Vec<u8>> {
        krypto::entsiegle(self.schluessel, &aus_hex(daten)?, &self.zweck(was))
    }

    fn schreiber(&self) -> Schreiber<'_> {
        Schreiber { wer: if self.spielleitung { "spielleitung" } else { self.konto.als_str() }, geraet: self.geraet }
    }

    /// Gleicht alle Bögen dieses Kontos ab. `liste` ist, was der Dienst hat.
    pub fn gleiche_ab(&self, liste: &BTreeMap<String, Zeile>) -> Ergebnis<Ergebnisse> {
        let ordner = Bogenordner::neu(self.daten)?;
        let mut aus = Ergebnisse::default();
        if self.spielleitung {
            aus.hier.extend(self.pruefe_sicht(&ordner)?);
        }
        let mut namen: BTreeSet<Kennung> = liste.keys().filter(|n| *n != REGELN).filter_map(|n| Kennung::parse(n).ok()).collect();
        namen.extend(ordner.alle().into_iter().filter(|g| g.ergebnis.as_ref().is_ok_and(|b| b.besitzer == self.konto.als_str())).map(|g| g.kennung));
        let mut welt = None;
        let regeln = if self.spielleitung { self.sende_regeln(liste.get(REGELN), &mut welt) } else { self.hole_regeln(liste.get(REGELN)) };
        match regeln {
            Ok(neu) => aus.regeln = neu,
            Err(f) if haelt_auf(&f) => return Err(f),
            Err(f) => drop(aus.probleme.insert(REGELN.into(), f.to_string())),
        }
        for id in namen {
            match self.bogen(&ordner, &id, liste.get(id.als_str()).cloned(), &mut aus) {
                Ok(()) => {}
                Err(f) if haelt_auf(&f) => return Err(f),
                Err(f) => drop(aus.probleme.insert(id.to_string(), f.to_string())),
            }
        }
        if let Some((welt, dateien)) = &welt {
            match self.sende_feste(&ordner, welt, dateien) {
                Err(f) if haelt_auf(&f) => return Err(f),
                Err(f) => drop(aus.probleme.entry(REGELN.into()).or_insert(f.to_string())),
                Ok(()) => {}
            }
        }
        Ok(aus)
    }

    fn gemeinsam(&self, name: &str) -> Ergebnis<Gemeinsam> {
        Ok(self.daten.bogenbasis()?.konten.get(self.konto.als_str()).and_then(|k| k.get(name)).cloned().unwrap_or_default())
    }

    /// Schreibt den gemeinsamen Stand. Läuft unter der Schreibsperre.
    fn merke(&self, name: &str, g: Gemeinsam) -> Ergebnis<()> {
        let mut b = self.daten.bogenbasis()?;
        if g.weg {
            b.weggeworfen.remove(name);
        }
        b.konten.entry(self.konto.to_string()).or_default().insert(name.into(), g);
        self.daten.speichere_bogenbasis(&b)
    }

    fn lokal(&self, ordner: &Bogenordner, id: &Kennung) -> Ergebnis<Option<Bogen>> {
        if ordner.pfad(id).is_file() { ordner.lies(id).map(Some) } else { Ok(None) }
    }

    /// Steht zu diesem Bogen ein Grab, bleibt der Charakter gefallen, auch wenn
    /// sein Bogen hier fehlt und ihn der Spieler neu hochlädt.
    fn stand_am_grab(&self, id: &Kennung) -> Ergebnis<String> {
        let grab = Weltordner::neu(self.daten)?.lies()?.akten.into_iter().find(|a| a.bogen == id.als_str() && a.stand == spielerwelt::GEFALLEN);
        Ok(grab.map(|a| a.stand).unwrap_or_default())
    }

    fn ist_weggeworfen(&self, id: &Kennung) -> Ergebnis<bool> {
        let herkunft = format!("{}/{}", bogen::ORDNER, id.als_str());
        Ok(self.daten.bogenbasis()?.weggeworfen.contains(id.als_str())
            || papierkorb::Papierkorb::neu(&self.daten.wurzel).eintraege().iter().any(|e| e.herkunft == herkunft))
    }

    /// Bevor etwas hinausgeht: Hat ein angehefteter Artikel seine Freigabe
    /// verloren oder bekommen, ändert sich, was der Spieler davon sieht.
    fn pruefe_sicht(&self, ordner: &Bogenordner) -> Ergebnis<BTreeSet<String>> {
        let mut aus = BTreeSet::new();
        for g in ordner.alle() {
            if !g.ergebnis.is_ok_and(|b| b.besitzer == self.konto.als_str() && mit_sicht(&b, self.sieht).is_some()) {
                continue;
            }
            self.wache.unter(|| {
                let da = ordner.lies(&g.kennung)?;
                if let Some(neu) = mit_sicht(&da, self.sieht) {
                    ordner.speichere(Some(&da), &neu, self.schreiber())?;
                    aus.insert(g.kennung.to_string());
                }
                Ok::<_, Fehler>(())
            })??;
        }
        Ok(aus)
    }

    fn bogen(&self, ordner: &Bogenordner, id: &Kennung, zeile: Option<Zeile>, aus: &mut Ergebnisse) -> Ergebnis<()> {
        let mut zeile = zeile;
        for _ in 0..VERSUCHE {
            if self.versuch(ordner, id, zeile.as_ref(), aus)? {
                return Ok(());
            }
            zeile = self.fach.hole(id.als_str())?.map(|s| Zeile { fassung: s.fassung, weg: s.weg, spielleitung: s.spielleitung });
        }
        Err(kaputt("Dieser Charakter wird gerade fortlaufend geändert. Die App versucht es gleich noch einmal."))
    }

    /// Ein Versuch. Falsch heißt: Die andere Seite war schneller.
    fn versuch(&self, ordner: &Bogenordner, id: &Kennung, zeile: Option<&Zeile>, aus: &mut Ergebnisse) -> Ergebnis<bool> {
        let name = id.als_str();
        let basis = self.gemeinsam(name)?;
        let lokal = self.lokal(ordner, id)?;
        // Hier, aber gehört einem anderen: Umgehängt, oder jemand schiebt
        // einen Bogen mit fremder Kennung unter.
        let fremd = lokal.as_ref().is_some_and(|b| b.besitzer != self.konto.als_str());
        if fremd && !self.spielleitung {
            return Ok(true);
        }
        match (zeile, &lokal) {
            (None, None) => Ok(true),
            (None, Some(_)) if fremd => Ok(true),
            (Some(z), _) if z.weg => {
                if basis.weg && basis.fassung == z.fassung {
                    return match lokal {
                        Some(_) if !fremd && !basis.wartet => self.lade_hoch(ordner, id, z.fassung, None, Gemeinsam::default(), aus),
                        Some(_) => Ok(true),
                        None if basis.wartet => {
                            self.wache.unter(|| self.merke(name, Gemeinsam { wartet: false, ..basis }))??;
                            Ok(true)
                        }
                        None => Ok(true),
                    };
                }
                // Wer gefallen oder im Ruhestand ist, gehört ins Archiv. Wirft ihn
                // der Spieler weg, kommt er wieder.
                if self.spielleitung && !z.spielleitung && !fremd && lokal.as_ref().is_some_and(|b| !b.zustand.is_empty()) {
                    return self.lade_hoch(ordner, id, z.fassung, None, Gemeinsam::default(), aus);
                }
                let wartet = self.spielleitung && z.spielleitung && lokal.is_some() && !fremd;
                self.wache.unter(|| {
                    if lokal.is_some() && !fremd && !wartet {
                        ordner.wirf_weg(id)?;
                        aus.hier.insert(name.into());
                    }
                    self.merke(name, Gemeinsam { fassung: z.fassung, weg: true, wartet, ..Default::default() })
                })??;
                Ok(true)
            }
            (Some(z), _) if fremd => self.nimm_weg(name, z.fassung),
            (Some(z), None) if basis.fassung > 0 && !basis.weg && self.ist_weggeworfen(id)? => self.nimm_weg(name, z.fassung),
            (Some(z), Some(b)) if z.fassung == basis.fassung && pruefwert(&fuer_spieler(b, None).als_text()) == basis.pruef => {
                self.bilder(ordner, id, &fuer_spieler(b, None), basis, aus)?;
                Ok(true)
            }
            (Some(_), _) => {
                let Some(stand) = self.fach.hole(name)? else { return Ok(false) };
                if stand.weg {
                    return Ok(false);
                }
                let dort = match self.oeffne(name, &stand.daten) {
                    Some(klar) => Some(Bogen::lies(&klar, &ordner.pfad(id))?),
                    // Nach einem neuen Kontoschlüssel schreibt die Spielleitung ihre Fassung neu.
                    None if self.spielleitung && lokal.is_some() => None,
                    None => return Err(kaputt("Dieser Charakter lässt sich hier noch nicht öffnen. Die Spielleitung muss ihn erst neu schicken.")),
                };
                if dort.as_ref().is_some_and(|d| d.id != *id) {
                    return Err(kaputt("Unter diesem Namen liegt ein anderer Charakter."));
                }
                self.lade_hoch(ordner, id, stand.fassung, dort, basis, aus)
            }
            (None, Some(_)) => self.lade_hoch(ordner, id, 0, None, Gemeinsam::default(), aus),
        }
    }

    fn nimm_weg(&self, name: &str, fassung: u64) -> Ergebnis<bool> {
        self.wache.pruefe()?;
        let Some(neu) = self.fach.schreibe(name, fassung, None)? else { return Ok(false) };
        self.wache.unter(|| self.merke(name, Gemeinsam { fassung: neu, weg: true, ..Default::default() }))??;
        Ok(true)
    }

    /// Vereint, was dort liegt, mit dem hier und schickt das Ergebnis, wenn es
    /// sich von dem dort unterscheidet.
    fn lade_hoch(&self, ordner: &Bogenordner, id: &Kennung, fassung: u64, dort: Option<Bogen>, basis: Gemeinsam, aus: &mut Ergebnisse) -> Ergebnis<bool> {
        let name = id.als_str();
        let (jetzt_da, geaendert) = self.wache.unter(|| {
            // Unter der Sperre neu gelesen: Vielleicht hat gerade jemand gespeichert.
            let hier = self.lokal(ordner, id)?;
            let Some(d) = &dort else { return Ok((hier, false)) };
            let jetzt = jiff::Timestamp::now().as_millisecond();
            let neu = if self.spielleitung {
                if hier.as_ref().is_some_and(|h| h.besitzer != self.konto.als_str()) {
                    return Ok((None, false));
                }
                nimm_an(hier.as_ref(), d, self.konto.als_str(), &self.stand_am_grab(id)?, self.schreiber(), jetzt)?
            } else {
                match &hier {
                    Some(h) => bogen::vereine(h, d)?,
                    None => d.clone(),
                }
            };
            let geaendert = hier.as_ref() != Some(&neu);
            if geaendert {
                ordner.schreibe(&ordner.pfad(id), &neu)?;
                // Im Verlauf steht, wer es war: der Spieler, von dem es kam.
                let _ = ordner.vermerke_verlauf(hier.as_ref(), &neu, Schreiber { wer: self.konto.als_str(), geraet: self.geraet }, jetzt);
            }
            Ok::<_, Fehler>((Some(neu), geaendert))
        })??;
        if geaendert {
            aus.hier.insert(name.into());
        }
        let Some(hier) = jetzt_da else { return Ok(false) };
        let soll = fuer_spieler(&hier, dort.as_ref());
        let mut fassung = fassung;
        if dort.as_ref() != Some(&soll) {
            let Some(neu) = self.fach.schreibe(name, fassung, Some(&self.schliesse(name, soll.als_text().as_bytes())))? else { return Ok(false) };
            fassung = neu;
            aus.hochgeladen += 1;
        }
        let g = Gemeinsam { fassung, pruef: pruefwert(&fuer_spieler(&hier, None).als_text()), weg: false, wartet: false, bilder: if basis.weg { BTreeSet::new() } else { basis.bilder } };
        self.wache.unter(|| self.merke(name, g.clone()))??;
        self.bilder(ordner, id, &soll, g, aus)?;
        Ok(true)
    }

    fn bilder(&self, ordner: &Bogenordner, id: &Kennung, b: &Bogen, basis: Gemeinsam, aus: &mut Ergebnisse) -> Ergebnis<()> {
        let mut g = basis.clone();
        for bild in bildnamen(b) {
            let Some(kurz) = bild.strip_suffix(".jpg").filter(|k| k.strip_prefix("bild-").is_some_and(|k| Kennung::parse(k).is_ok())) else { continue };
            let zweck = format!("{}/{kurz}", id.als_str());
            match ordner.bildpfad(id, &bild) {
                Some(pfad) if !g.bilder.contains(kurz) => {
                    self.wache.pruefe()?;
                    self.fach.schreibe_bild(id.als_str(), kurz, &self.schliesse(&zweck, &ablage::lies_bytes(&pfad)?))?;
                    g.bilder.insert(kurz.into());
                }
                Some(_) => {}
                None => {
                    let Some(klar) = self.fach.hole_bild(id.als_str(), kurz)?.and_then(|d| self.oeffne(&zweck, &d)) else { continue };
                    // Nur ein JPEG. Etwas anderes legt die App nicht ab.
                    if !klar.starts_with(&[0xFF, 0xD8, 0xFF]) {
                        continue;
                    }
                    self.wache.unter(|| if ordner.pfad(id).is_file() { ordner.schreibe_bild(id, &bild, &klar) } else { Ok(()) })??;
                    g.bilder.insert(kurz.into());
                    aus.hier.insert(id.to_string());
                }
            }
        }
        let fertig = self.anhaenge(ordner, id, b, &mut g, aus);
        // Auch nach einem Abbruch gilt, was schon oben ist.
        if g != basis {
            self.wache.unter(|| self.merke(id.als_str(), g))??;
        }
        fertig
    }

    /// Die PDFs des Charakters, in Stücken (0.6.26).
    fn anhaenge(&self, ordner: &Bogenordner, id: &Kennung, b: &Bogen, g: &mut Gemeinsam, aus: &mut Ergebnisse) -> Ergebnis<()> {
        let soll = anhangstuecke(b);
        let alt = |n: &String| n.starts_with("datei-") && !soll.contains(n);
        if self.spielleitung {
            // Gelöschte gehen vom Server. Auch solche, die dieser PC nie hatte:
            // Ihre Zeile steht im Buch als gelöscht, und gemerkt wird, dass
            // dafür schon geräumt ist.
            let weg: BTreeSet<String> = b.buch.iter().filter(|(_, v)| v.weg).filter_map(|(ort, _)| ort.strip_prefix("anhaenge/=")).filter_map(|rest| rest.split('/').next()).map(|x| format!("weg:{x}")).collect();
            if g.bilder.iter().any(alt) || weg.iter().any(|w| !g.bilder.contains(w)) {
                let bleibt: BTreeSet<String> = g.bilder.iter().filter(|n| !alt(n) && !n.starts_with("weg:")).cloned().chain(soll.iter().cloned()).chain(bildnamen(b).iter().filter_map(|n| n.strip_suffix(".jpg").map(String::from))).collect();
                if self.fach.behalte(id.als_str(), g.fassung, &bleibt)? {
                    g.bilder.retain(|n| !alt(n));
                    g.bilder.extend(weg.iter().cloned());
                }
            }
            // Kommt eines zurück, wird beim nächsten Löschen wieder geräumt.
            g.bilder.retain(|n| !n.starts_with("weg:") || weg.contains(n));
        } else {
            // Kommt es mit Strg+Z zurück, muss es noch einmal hinauf.
            g.bilder.retain(|n| !alt(n));
        }
        for a in b.anhaenge.iter().take(ANHAENGE) {
            let stuecke = stuecke_von(&a.datei, a.groesse);
            if let Some(pfad) = ordner.anhangpfad(id, &a.datei) {
                if stuecke.iter().all(|n| g.bilder.contains(n)) {
                    continue;
                }
                let bytes = ablage::lies_bytes(&pfad)?;
                for (name, teil) in stuecke.into_iter().zip(bytes.chunks(kampagne::STUECK)) {
                    if g.bilder.contains(&name) {
                        continue;
                    }
                    self.wache.pruefe()?;
                    self.fach.schreibe_bild(id.als_str(), &name, &self.schliesse(&format!("{}/{name}", id.als_str()), teil))?;
                    g.bilder.insert(name);
                }
            } else if let Some(ganz) = self.hole_stuecke(id.als_str(), &stuecke, a.groesse)? {
                self.wache.unter(|| if ordner.pfad(id).is_file() { ordner.schreibe_bild(id, &a.datei, &ganz) } else { Ok(()) })??;
                g.bilder.extend(stuecke);
                aus.hier.insert(id.to_string());
            }
        }
        Ok(())
    }

    /// Eine PDF-Datei aus ihren Stücken, erst wenn alle da sind.
    fn hole_stuecke(&self, fach: &str, stuecke: &[String], groesse: i64) -> Ergebnis<Option<Vec<u8>>> {
        let mut ganz = vec![];
        for name in stuecke {
            let Some(teil) = self.fach.hole_bild(fach, name)?.and_then(|d| self.oeffne(&format!("{fach}/{name}"), &d)) else { return Ok(None) };
            ganz.extend(teil);
        }
        Ok((ganz.len() as i64 == groesse && ganz.starts_with(b"%PDF-")).then_some(ganz))
    }

    // ---------- Regeln ----------

    fn sende_regeln(&self, zeile: Option<&Zeile>, fuer_feste: &mut Option<(Weltsicht, BTreeMap<String, Vec<u8>>)>) -> Ergebnis<bool> {
        let Some(Paket { regeln: mut soll, mut kampagnen, welt, weltdateien }) = paket(self.daten, self.konto, self.sieht, self.todestag, self.figur)? else { return Ok(false) };
        let (welt, weltdateien) = &*fuer_feste.insert((welt, weltdateien));
        let basis = self.gemeinsam(REGELN)?;
        let mut pruef = pruefwert(&soll.text());
        let mut fassung = zeile.map_or(0, |z| z.fassung);
        if zeile.is_some() && basis.fassung == fassung && basis.pruef == pruef {
            self.sende_dateien(&kampagnen, welt, weltdateien, basis)?;
            return Ok(false);
        }
        let dort = match zeile {
            Some(_) => self.fach.hole(REGELN)?.and_then(|s| self.oeffne(REGELN, &s.daten)).and_then(|k| Regelwerk::aus_bytes(&k, &Regelordner::neu(self.daten).ok()?.pfad()).ok()),
            None => None,
        };
        // Was sich hier gerade nicht lesen lässt, hat niemand zurückgezogen: Davon
        // behält der Spieler seinen letzten Stand (0.6.15). Alles andere reist wie
        // sonst, auch was ihm jemand entzogen hat.
        let mut behalten = vec![];
        if let Some(d) = &dort {
            for alt in Kampagnenordner::neu(self.daten)?.unlesbar_statt_zurueckgezogen(kampagne::beigelegt(d))? {
                behalten.push(format!("„{}“", alt.name));
                // Freigegebenes, das er nur über diese Kampagne oder diesen Bogen kennt.
                let ganz = Regelordner::neu(self.daten)?.lies()?;
                let fehlt: Vec<_> = d.eintraege.iter().filter(|e| soll.eintrag(&e.id).is_none() && ganz.eintrag(&e.id).is_some_and(|x| !x.verdeckt)).cloned().collect();
                soll.eintraege.extend(fehlt);
                match kampagnen.iter_mut().find(|k| k.id == alt.id) {
                    Some(k) => *k = alt,
                    None => kampagnen.push(alt),
                }
            }
        }
        if !behalten.is_empty() {
            kampagne::lege_bei(&mut soll, &kampagnen);
            // Nie als erledigt merken: Der nächste Abgleich sieht wieder nach.
            pruef.clear();
        }
        let text = soll.text();
        let am = |r: &Regelwerk| r.fassung().map_or(0, |f| f.am);
        // Ein anderes Gerät der Spielleitung kennt schon neuere Regeln.
        if dort.as_ref().is_some_and(|d| am(d) > am(&soll)) {
            return Ok(false);
        }
        let neu = dort.as_ref() != Some(&soll);
        if neu {
            // War ein anderes Gerät schneller, kommt es beim nächsten Mal dran.
            let Some(f) = self.fach.schreibe(REGELN, fassung, Some(&self.schliesse(REGELN, text.as_bytes())))? else { return Ok(false) };
            fassung = f;
        }
        // Lässt sich nicht öffnen, was dort liegt, gilt das auch für die Bilder.
        let bilder = if dort.is_some() { basis.bilder } else { BTreeSet::new() };
        let g = Gemeinsam { fassung, pruef, bilder, ..Default::default() };
        self.wache.unter(|| self.merke(REGELN, g.clone()))??;
        self.sende_dateien(&kampagnen, welt, weltdateien, g)?;
        if !behalten.is_empty() {
            return Err(kaputt(&format!("In {} lässt sich gerade eine Datei nicht lesen. Dieser Spieler behält davon seinen letzten Stand. Alles andere ist bei ihm angekommen.", behalten.join(" und "))));
        }
        Ok(neu)
    }

    /// Die festen Fassungen seiner Charaktere (0.6.26), je im Fach ihres
    /// Bogens. Dort ist Platz, und mit dem Bogen verschwinden auch sie.
    fn sende_feste(&self, ordner: &Bogenordner, welt: &Weltsicht, dateien: &BTreeMap<String, Vec<u8>>) -> Ergebnis<()> {
        let feste = welt.spieler.iter().filter(|s| s.mein).flat_map(|s| &s.feste);
        let mut je: BTreeMap<&str, Vec<&spielerwelt::Festzeile>> = BTreeMap::new();
        feste.for_each(|f| je.entry(f.bogen.as_str()).or_default().push(f));
        for (id, seine) in je {
            let basis = self.gemeinsam(id)?;
            // Erst muss der Bogen selbst dort liegen.
            if basis.fassung == 0 || basis.weg {
                continue;
            }
            let mut g = basis.clone();
            let soll: BTreeSet<String> = seine.iter().flat_map(|f| f.namen()).collect();
            // Nur alte Fassungen gehen weg. Bilder bleiben: Ob der Spieler eines
            // davon noch am Bogen hat, weiß diese App vielleicht noch nicht.
            let alt = |b: &String| b.starts_with("fest-") && !soll.contains(b);
            if g.bilder.iter().any(alt) {
                let da = self.lokal(ordner, &Kennung::parse(id)?)?;
                let bleibt: BTreeSet<String> = g.bilder.iter().filter(|b| !alt(b)).cloned().chain(soll.iter().cloned()).chain(da.iter().flat_map(bildnamen).filter_map(|b| b.strip_suffix(".jpg").map(String::from))).chain(da.iter().flat_map(anhangstuecke)).collect();
                if self.fach.behalte(id, g.fassung, &bleibt)? {
                    g.bilder.retain(|b| !alt(b));
                }
            }
            let mut fehler = None;
            'alle: for f in seine {
                let bilder = f.bilder.iter().filter_map(|b| Some((b.strip_suffix(".jpg")?.to_string(), dateien.get(b)?.as_slice())));
                let stuecke = f.namen().into_iter().filter(|n| n.starts_with("fest-")).zip(dateien.get(&f.datei).map_or(&[][..], |d| d).chunks(kampagne::STUECK));
                for (name, teil) in bilder.chain(stuecke) {
                    if g.bilder.contains(&name) {
                        continue;
                    }
                    self.wache.pruefe()?;
                    match self.fach.schreibe_bild(id, &name, &self.schliesse(&format!("{id}/{name}"), teil)) {
                        Ok(()) => drop(g.bilder.insert(name)),
                        Err(f) if haelt_auf(&f) => return Err(f),
                        Err(f) => {
                            fehler = Some(f);
                            break 'alle;
                        }
                    }
                }
            }
            if g != basis {
                self.wache.unter(|| self.merke(id, g))??;
            }
            if let Some(f) = fehler {
                return Err(f);
            }
        }
        Ok(())
    }

    /// Holt beim Spieler, was von seinen festen Fassungen noch fehlt.
    fn hole_feste(&self, ordner: &Weltordner, feste: &[spielerwelt::Festzeile]) -> Ergebnis<bool> {
        let mut neu = false;
        for f in feste {
            let hole = |name: &str| Ok::<_, Fehler>(self.fach.hole_bild(&f.bogen, name)?.and_then(|d| self.oeffne(&format!("{}/{name}", f.bogen), &d)));
            if ordner.reisedatei(&f.datei).is_none() {
                let mut ganz = vec![];
                for name in f.namen().iter().filter(|n| n.starts_with("fest-")) {
                    let Some(teil) = hole(name)? else { break };
                    ganz.extend(teil);
                }
                if ganz.is_empty() || ganz.len() != f.groesse {
                    continue;
                }
                neu |= self.wache.unter(|| ordner.schreibe_reisedatei(&f.datei, &ganz))?.is_ok();
            }
            for b in f.bilder.iter().filter(|b| ordner.reisedatei(b).is_none()) {
                let Some(klar) = b.strip_suffix(".jpg").map(hole).transpose()?.flatten() else { continue };
                neu |= self.wache.unter(|| ordner.schreibe_reisedatei(b, &klar))?.is_ok();
            }
        }
        Ok(neu)
    }

    /// Bilder und Schriften der Kampagnen, dazu die Bilder der Mitspieler.
    /// Sie liegen beim Dienst neben den Regeln dieses Kontos.
    fn sende_dateien(&self, kampagnen: &[Sicht], welt: &Weltsicht, weltdateien: &BTreeMap<String, Vec<u8>>, basis: Gemeinsam) -> Ergebnis<()> {
        let mut g = basis.clone();
        let mut fehler = None;
        let (ordner, boegen) = (Kampagnenordner::neu(self.daten)?, Bogenordner::neu(self.daten)?);
        // Was niemand mehr nennt, geht zuerst vom Server (0.6.10, zuerst seit
        // 0.6.15): Sonst hielte Altes den Platz besetzt, den Neues braucht. Der
        // Dienst räumt nur, wenn dort noch genau diese Fassung liegt.
        let mut soll: BTreeSet<String> = kampagnen
            .iter()
            .flat_map(|k| {
                let stuecke = k.ablage.iter().filter_map(|a| kampagne::ablagename(&a.datei).map(|n| (n, a.groesse))).flat_map(|(n, g)| (0..kampagne::stuecke(g)).map(move |i| format!("{n}-{i}")));
                k.dateien().iter().filter_map(|n| kampagne::kurzname(n)).map(String::from).chain(stuecke).collect::<Vec<_>>()
            })
            .chain(welt.dateien.iter().flat_map(|a| a.stuecke()))
            .collect();
        // PDFs der Mitspieler nehmen nur, was danach noch frei ist (0.6.26): Was
        // die Spielleitung freigibt, geht vor.
        let mut geteilte: BTreeMap<&str, &kampagne::Anhangsicht> = BTreeMap::new();
        let mut ohne_platz = false;
        for a in kampagnen.iter().flat_map(|k| &k.anhaenge) {
            let stuecke = stuecke_von(&a.datei, a.groesse);
            if geteilte.contains_key(a.datei.as_str()) || stuecke.is_empty() {
                continue;
            }
            if soll.len() + stuecke.len() > DATEIEN_JE_KONTO {
                ohne_platz = true;
                continue;
            }
            soll.extend(stuecke);
            geteilte.insert(&a.datei, a);
        }
        if g.bilder.iter().any(|b| !soll.contains(b)) && self.fach.behalte(REGELN, g.fassung, &soll)? {
            g.bilder.retain(|b| soll.contains(b));
        }
        for k in kampagnen {
            for name in k.dateien() {
                let Some(kurz) = kampagne::kurzname(&name).filter(|kurz| !g.bilder.contains(*kurz)) else { continue };
                let Some(pfad) = kampagnendatei(&ordner, &boegen, k, &name) else { continue };
                self.wache.pruefe()?;
                self.fach.schreibe_bild(REGELN, kurz, &self.schliesse(&format!("{REGELN}/{kurz}"), &ablage::lies_bytes(&pfad)?))?;
                g.bilder.insert(kurz.into());
            }
        }
        // Bilder und feste Fassungen der Spielerwelt (0.6.13).
        'welt: for a in &welt.dateien {
            let Some(bytes) = weltdateien.get(&a.name) else { continue };
            for (name, teil) in a.stuecke().into_iter().zip(bytes.chunks(kampagne::STUECK)) {
                if g.bilder.contains(&name) {
                    continue;
                }
                self.wache.pruefe()?;
                match self.fach.schreibe_bild(REGELN, &name, &self.schliesse(&format!("{REGELN}/{name}"), teil)) {
                    Ok(()) => drop(g.bilder.insert(name)),
                    Err(f) if haelt_auf(&f) => return Err(f),
                    // Passt eins nicht mehr, gilt trotzdem, was schon oben ist.
                    Err(f) => {
                        fehler = Some(f);
                        break 'welt;
                    }
                }
            }
        }
        // Zuletzt der Kampagnenordner, in Stücken (0.6.9). Passt etwas nicht
        // mehr auf den Server, ist alles andere trotzdem angekommen.
        'alle: for k in kampagnen {
            let Ok(id) = Kennung::parse(&k.id) else { continue };
            for a in &k.ablage {
                let Some((kurz, pfad)) = kampagne::ablagename(&a.datei).zip(ordner.dateipfad(&id, &a.datei)) else { continue };
                let offen = |i: usize, g: &Gemeinsam| !g.bilder.contains(&format!("{kurz}-{i}"));
                if (0..kampagne::stuecke(a.groesse)).all(|i| !offen(i, &g)) {
                    continue;
                }
                let bytes = ablage::lies_bytes(&pfad)?;
                for (i, teil) in bytes.chunks(kampagne::STUECK).enumerate().filter(|(i, _)| offen(*i, &g)).collect::<Vec<_>>() {
                    self.wache.pruefe()?;
                    let name = format!("{kurz}-{i}");
                    match self.fach.schreibe_bild(REGELN, &name, &self.schliesse(&format!("{REGELN}/{name}"), teil)) {
                        Ok(()) => g.bilder.insert(name),
                        Err(f) if haelt_auf(&f) => return Err(f),
                        Err(f) => {
                            fehler = Some(f);
                            break 'alle;
                        }
                    };
                }
            }
        }
        'pdfs: for a in geteilte.values().filter(|_| fehler.is_none()) {
            let stuecke = stuecke_von(&a.datei, a.groesse);
            if stuecke.iter().all(|n| g.bilder.contains(n)) {
                continue;
            }
            let Some(pfad) = Kennung::parse(&a.bogen).ok().and_then(|id| boegen.anhangpfad(&id, &a.datei)) else { continue };
            let bytes = ablage::lies_bytes(&pfad)?;
            for (name, teil) in stuecke.into_iter().zip(bytes.chunks(kampagne::STUECK)) {
                if g.bilder.contains(&name) {
                    continue;
                }
                self.wache.pruefe()?;
                match self.fach.schreibe_bild(REGELN, &name, &self.schliesse(&format!("{REGELN}/{name}"), teil)) {
                    Ok(()) => drop(g.bilder.insert(name)),
                    Err(f) if haelt_auf(&f) => return Err(f),
                    Err(f) => {
                        fehler = Some(f);
                        break 'pdfs;
                    }
                }
            }
        }
        if g != basis {
            self.wache.unter(|| self.merke(REGELN, g))??;
        }
        if ohne_platz && fehler.is_none() {
            return Err(kaputt("Nicht alle PDFs, die Mitspieler teilen, passen für diesen Spieler auf den Server. Alles andere ist bei ihm angekommen."));
        }
        fehler.map_or(Ok(()), Err)
    }

    /// Holt beim Spieler, was seinen Kampagnen noch fehlt.
    fn hole_dateien(&self) -> Ergebnis<bool> {
        let ordner = Kampagnenordner::neu(self.daten)?;
        let mut neu = false;
        let regeln = Regelordner::neu(self.daten)?.lies()?;
        let sichten = kampagne::beigelegt(&regeln);
        let (weltordner, welt) = (Weltordner::neu(self.daten)?, spielerwelt::beigelegt(&regeln));
        let feste: Vec<spielerwelt::Festzeile> = welt.spieler.iter().filter(|s| s.mein).flat_map(|s| s.feste.clone()).collect();
        let bleibt: BTreeSet<&str> = welt.dateien.iter().map(|a| a.name.as_str()).chain(feste.iter().flat_map(|f| f.bilder.iter().chain([&f.datei])).map(String::as_str)).collect();
        neu |= self.wache.unter(|| weltordner.raeume_reisedateien(&bleibt))?;
        for a in welt.dateien.iter().filter(|a| weltordner.reisedatei(&a.name).is_none()) {
            let mut ganz = vec![];
            for name in a.stuecke() {
                let Some(teil) = self.fach.hole_bild(REGELN, &name)?.and_then(|d| self.oeffne(&format!("{REGELN}/{name}"), &d)) else { break };
                ganz.extend(teil);
            }
            if !ganz.is_empty() && ganz.len() == a.groesse {
                neu |= self.wache.unter(|| weltordner.schreibe_reisedatei(&a.name, &ganz))?.is_ok();
            }
        }
        neu |= self.hole_feste(&weltordner, &feste)?;
        for id in ordner.mit_dateien() {
            let bleibt = sichten.iter().filter(|k| k.id == id.als_str()).flat_map(|k| k.ablage.iter().map(|a| &a.datei).chain(k.anhaenge.iter().map(|a| &a.datei))).map(String::as_str).collect();
            neu |= self.wache.unter(|| ordner.raeume_ablage(&id, &bleibt))?;
        }
        for k in sichten {
            let Ok(id) = Kennung::parse(&k.id) else { continue };
            for name in k.dateien() {
                let Some(kurz) = kampagne::kurzname(&name).filter(|_| ordner.dateipfad(&id, &name).is_none()) else { continue };
                let Some(klar) = self.fach.hole_bild(REGELN, kurz)?.and_then(|d| self.oeffne(&format!("{REGELN}/{kurz}"), &d)) else { continue };
                // Etwas, das weder Bild noch Schrift ist, legt die App nicht ab.
                neu |= self.wache.unter(|| ordner.schreibe_datei(&id, &name, &klar))?.is_ok();
            }
            for a in k.anhaenge.iter().filter(|a| ordner.dateipfad(&id, &a.datei).is_none()) {
                let Some(ganz) = self.hole_stuecke(REGELN, &stuecke_von(&a.datei, a.groesse), a.groesse)? else { continue };
                neu |= self.wache.unter(|| ordner.schreibe_datei(&id, &a.datei, &ganz))?.is_ok();
            }
            for a in &k.ablage {
                let Some(kurz) = kampagne::ablagename(&a.datei).filter(|_| ordner.dateipfad(&id, &a.datei).is_none()) else { continue };
                let mut ganz = vec![];
                for i in 0..kampagne::stuecke(a.groesse) {
                    let name = format!("{kurz}-{i}");
                    let Some(teil) = self.fach.hole_bild(REGELN, &name)?.and_then(|d| self.oeffne(&format!("{REGELN}/{name}"), &d)) else { break };
                    ganz.extend(teil);
                }
                // Erst wenn alle Stücke da sind.
                if ganz.len() as i64 == a.groesse {
                    neu |= self.wache.unter(|| ordner.schreibe_datei(&id, &a.datei, &ganz))?.is_ok();
                }
            }
        }
        Ok(neu)
    }

    fn hole_regeln(&self, zeile: Option<&Zeile>) -> Ergebnis<bool> {
        let Some(z) = zeile else { return Ok(false) };
        let ordner = Regelordner::neu(self.daten)?;
        if self.gemeinsam(REGELN)?.fassung == z.fassung && ordner.pfad().is_file() {
            return self.hole_dateien();
        }
        let Some(stand) = self.fach.hole(REGELN)? else { return Ok(false) };
        let klar = self.oeffne(REGELN, &stand.daten).ok_or_else(|| kaputt("Die Regeln lassen sich hier noch nicht öffnen. Die Spielleitung muss sie erst neu schicken."))?;
        let r = Regelwerk::aus_bytes(&klar, &ordner.pfad())?;
        self.wache.unter(|| {
            bogen::schreibe_verschluesselt(self.daten, &ordner.pfad(), &r.text())?;
            self.merke(REGELN, Gemeinsam { fassung: stand.fassung, ..Default::default() })
        })??;
        self.hole_dateien()?;
        Ok(true)
    }
}

#[cfg(test)]
#[path = "bogenreise_tests.rs"]
mod tests;
