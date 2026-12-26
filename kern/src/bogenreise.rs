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

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::bogen::{self, Bogen, Bogenordner, Freigabe, Schreiber, Vereinbar, Vermerk, geheime, ist_verdeckt, kannte, liegt_in, mit_vorgaengern, verdeckte_kennungen, vermerke, zerlege};
use crate::cloud::Wer;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::geraete::{Wache, aus_hex};
use crate::kennung::Kennung;
use crate::krypto::{self, Schluessel};
use crate::papierkorb;
use crate::regelwerk::{Regelordner, Regelwerk};
use crate::schutz::hex;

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
fn ohne_inneres(w: &mut Value) {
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
/// und der Bogen gehört weiter dem Konto.
fn nimm_an(hier: Option<&Bogen>, dort: &Bogen, konto: &str, s: Schreiber, jetzt: i64) -> Ergebnis<Bogen> {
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
    if neu.besitzer != konto {
        let vorher = neu.clone();
        neu.besitzer = konto.into();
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
    let mut gegeben: BTreeSet<String> = seine
        .iter()
        .flat_map(|b| {
            let steht = kennungen_in(&fuer_spieler(b, None));
            b.freigaben.iter().map(|f| f.id.clone()).filter(move |id| steht.contains(id))
        })
        .collect();
    // Bringt das Gegebene einen eigenen Vorrat mit, gehört der dazu (0.6.7).
    let mit: Vec<String> = r.eintraege.iter().filter(|e| gegeben.contains(&e.id)).flat_map(|e| &e.wirkungen).filter(|w| r.eintrag(&w.ziel).is_some_and(|z| z.liste == "vorrat")).map(|w| w.ziel.clone()).collect();
    gegeben.extend(mit);
    let mut neu = Regelwerk { eintraege: vec![], verlauf: vec![], ersetzt: vec![], buch: BTreeMap::new(), ..r.clone() };
    neu.verlauf = r.fassung().map(|f| crate::regelwerk::Fassung { notiz: String::new(), ..f.clone() }).into_iter().collect();
    let sichtbar = |e: &&crate::regelwerk::Eintrag| !e.verdeckt && (e.ist_offen() || gegeben.contains(&e.id));
    let da: BTreeSet<&str> = r.eintraege.iter().filter(sichtbar).map(|e| e.id.as_str()).collect();
    for e in r.eintraege.iter().filter(sichtbar) {
        let mut w = serde_json::to_value(e).expect("immer schreibbar");
        ohne_inneres(&mut w);
        let mut e: crate::regelwerk::Eintrag = serde_json::from_value(w).expect("eben geschrieben");
        // Notizen für die Pflege der Regeln, nicht für Spieler.
        (e.gegenlesen, e.offen) = (false, vec![]);
        e.schliesst_aus.retain(|id| da.contains(id.as_str()));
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
fn kennungen_in(b: &Bogen) -> BTreeSet<String> {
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
}

/// Was ein Abgleich getan hat.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Ergebnisse {
    /// Bögen, die sich hier geändert haben.
    pub hier: BTreeSet<String>,
    pub hochgeladen: usize,
    pub regeln: bool,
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

fn bildnamen(b: &Bogen) -> BTreeSet<String> {
    [&b.bild].into_iter().chain(b.gegenstaende.iter().map(|g| &g.bild)).chain(b.begleiter.iter().map(|x| &x.bild)).filter(|n| !n.is_empty()).cloned().collect()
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
        let regeln = if self.spielleitung { self.sende_regeln(liste.get(REGELN)) } else { self.hole_regeln(liste.get(REGELN)) };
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
                nimm_an(hier.as_ref(), d, self.konto.als_str(), self.schreiber(), jetzt)?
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
        if g != basis {
            self.wache.unter(|| self.merke(id.als_str(), g))??;
        }
        Ok(())
    }

    // ---------- Regeln ----------

    fn sende_regeln(&self, zeile: Option<&Zeile>) -> Ergebnis<bool> {
        let r = Regelordner::neu(self.daten)?.lies()?;
        if r.eintraege.is_empty() {
            return Ok(false);
        }
        let seine: Vec<Bogen> = Bogenordner::neu(self.daten)?.alle().into_iter().filter_map(|g| g.ergebnis.ok()).filter(|b| b.besitzer == self.konto.als_str()).collect();
        let soll = regeln_fuer(&r, &seine, self.sieht);
        let (text, basis) = (soll.text(), self.gemeinsam(REGELN)?);
        let pruef = pruefwert(&text);
        let mut fassung = zeile.map_or(0, |z| z.fassung);
        if zeile.is_some() && basis.fassung == fassung && basis.pruef == pruef {
            return Ok(false);
        }
        let dort = match zeile {
            Some(_) => self.fach.hole(REGELN)?.and_then(|s| self.oeffne(REGELN, &s.daten)).and_then(|k| Regelwerk::aus_bytes(&k, &Regelordner::neu(self.daten).ok()?.pfad()).ok()),
            None => None,
        };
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
        self.wache.unter(|| self.merke(REGELN, Gemeinsam { fassung, pruef, ..Default::default() }))??;
        Ok(neu)
    }

    fn hole_regeln(&self, zeile: Option<&Zeile>) -> Ergebnis<bool> {
        let Some(z) = zeile else { return Ok(false) };
        let ordner = Regelordner::neu(self.daten)?;
        if self.gemeinsam(REGELN)?.fassung == z.fassung && ordner.pfad().is_file() {
            return Ok(false);
        }
        let Some(stand) = self.fach.hole(REGELN)? else { return Ok(false) };
        let klar = self.oeffne(REGELN, &stand.daten).ok_or_else(|| kaputt("Die Regeln lassen sich hier noch nicht öffnen. Die Spielleitung muss sie erst neu schicken."))?;
        let r = Regelwerk::aus_bytes(&klar, &ordner.pfad())?;
        self.wache.unter(|| {
            bogen::schreibe_verschluesselt(self.daten, &ordner.pfad(), &r.text())?;
            self.merke(REGELN, Gemeinsam { fassung: stand.fassung, ..Default::default() })
        })??;
        Ok(true)
    }
}

#[cfg(test)]
#[path = "bogenreise_tests.rs"]
mod tests;
