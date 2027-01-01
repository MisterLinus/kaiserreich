//! Die Tagesspiele von 0.6.25: Wiki-Wettlauf, Jahr schätzen, Vierergruppen.
//!
//! Den Weg des Wettlaufs sucht die App selbst. Die Rätsel der beiden anderen
//! liest die Spielleitung als Datei ein. Weil auch sie mitspielt, nennt nichts
//! hier einen Namen oder ein Jahr, nur Anzahlen.
//!
//! Der [`Tagesplan`] liegt in einer eigenen Datei: Eine App mit 0.6.24 würde
//! Zusätze in `spieleplan.dat` beim nächsten Speichern verlieren. Gespielt
//! wird in [`super::zuege`].

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use super::{AUFFUELLEN, Stoff, mische};
use crate::ablage;
use crate::artikel::{Artikel, Hauptteil, entlinke};
use crate::aufbau::Aufbau;
use crate::datenordner::{Arbeitsbereich, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::raetsel::{VORRAT, hex, oeffne_datei, sperre_pflege, tag_plus, verschliesse, wuerfle};
use crate::wiki::darstellung::{Darsteller, Ziel, klartext};
use crate::wiki::suche::grundform;
use crate::wiki::{Verzeichnis, Wiki, Wikieinstellungen, listen};

pub const PLANDATEI: &str = "tagesspiele.dat";
/// So viele Stufen hat der kürzeste Weg mindestens.
pub const WEGLAENGE: u32 = 5;
/// Kürzere Artikel sind kein Ziel: Ihre ersten Zeilen sagten zu wenig.
const ZIELWOERTER: u32 = 30;
/// So viele Karten hat ein Tag „Jahr schätzen“.
pub const JAHRKARTEN: usize = 5;
const KARTENTEXT: usize = 160;
const GRUPPENNAME: usize = 80;
/// So viele Tage vorher erinnert die App an neue Rätsel.
pub const ERINNERN: i64 = 10;

fn kurzsumme(teile: &[&str]) -> String {
    use sha2::{Digest, Sha256};
    hex(&Sha256::digest(teile.join("\0").as_bytes()))[..12].to_string()
}

// ---------- Das Netz der Verweise ----------

/// Alle Verweise im Haupttext, so wie alle ihn sehen. Jede App bekommt
/// dasselbe Netz, damit auch wer mehr sehen darf nur diese Wege hat.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Netz {
    /// Aufsteigend.
    artikel: Vec<String>,
    /// Je Artikel die Ziele, als Stellen in `artikel`.
    ziele: Vec<Vec<u32>>,
    /// Je Artikel drei Zeichen für jeden offenen Absatz. Daran erkennt ein
    /// Gerät, was nicht alle sehen, ohne dass hier steht, dass es das gibt.
    absaetze: Vec<String>,
}

const MARKE: usize = 3;

fn absatzmarke(id: &str) -> String {
    kurzsumme(&[id])[..MARKE].to_string()
}

/// Ein Absatz als HTML. Anklickbar ist nur, was `ziel` kennt, alles andere
/// ist gewöhnlicher Text.
fn absatz_als_html(d: &mut Darsteller, text: &str, ziel: &dyn Fn(&str) -> bool) -> String {
    d.absatz(&entlinke(text, &|k| Some(ziel(k)))).0
}

impl Netz {
    /// `offen` ist die Sicht eines Zuschauers auf `ganz`.
    pub fn aus(ganz: &Verzeichnis, offen: &Verzeichnis) -> Netz {
        let mut artikel: Vec<String> = offen.eintraege().map(|e| e.kennung.als_str().to_string()).collect();
        artikel.sort();
        artikel.dedup();
        let stelle: HashMap<&str, u32> = artikel.iter().enumerate().map(|(i, k)| (k.as_str(), i as u32)).collect();
        let (mut ziele, mut absaetze) = (Vec::with_capacity(artikel.len()), Vec::with_capacity(artikel.len()));
        for (i, k) in artikel.iter().enumerate() {
            let (mut links, mut marken) = (Vec::new(), String::new());
            let gelesen = Kennung::parse(k).ok().and_then(|k| Some((offen.lies(&k).ok()?, ganz.lies(&k).ok()?)));
            if let Some((a, voll)) = gelesen {
                let gefunden = RefCell::new(Vec::new());
                let nummer = |k: &str| offen.finde_str(k).and_then(|e| stelle.get(e.kennung.als_str())).copied().filter(|n| *n != i as u32);
                let ziel = |k: &str| {
                    gefunden.borrow_mut().extend(nummer(k));
                    None
                };
                let mut d = Darsteller::neu(&ziel);
                let haupt = Hauptteil::von(&voll).teile(&a);
                for (x, _) in a.absaetze.iter().zip(haupt).filter(|(x, h)| *h && !listen::ist_liste(&x.text)) {
                    if let Some(id) = &x.id {
                        marken.push_str(&absatzmarke(&id.to_string()));
                    }
                    // Ohne Verweis führt auch das fertige HTML nirgends hin.
                    if x.text.contains("](artikel:") {
                        absatz_als_html(&mut d, &x.text, &|k| nummer(k).is_some());
                    }
                }
                drop(d);
                links = gefunden.into_inner();
                links.sort_unstable();
                links.dedup();
            }
            ziele.push(links);
            absaetze.push(marken);
        }
        drop(stelle);
        Netz { artikel, ziele, absaetze }
    }

    pub fn ist_leer(&self) -> bool {
        self.artikel.is_empty()
    }

    fn stelle(&self, k: &str) -> Option<usize> {
        self.artikel.binary_search_by(|x| x.as_str().cmp(k)).ok()
    }

    pub fn kennt(&self, k: &str) -> bool {
        self.stelle(k).is_some()
    }

    pub fn fuehrt(&self, von: &str, nach: &str) -> bool {
        let (Some(v), Some(n)) = (self.stelle(von), self.stelle(nach)) else { return false };
        self.ziele.get(v).is_some_and(|z| z.contains(&(n as u32)))
    }

    fn rueckwaerts(&self) -> Vec<Vec<u32>> {
        let mut aus = vec![Vec::new(); self.artikel.len()];
        for (i, z) in self.ziele.iter().enumerate() {
            for n in z {
                if let Some(r) = aus.get_mut(*n as usize) {
                    r.push(i as u32);
                }
            }
        }
        aus
    }

    /// Ein kürzester Weg, Start und Ziel inbegriffen.
    pub fn kuerzester(&self, von: &str, nach: &str) -> Option<Vec<String>> {
        let (von, nach) = (self.stelle(von)?, self.stelle(nach)?);
        // Vom Ziel her gerechnet, dann ist jeder Schritt einer, der näher führt.
        let weit = abstaende(&self.rueckwaerts(), nach);
        let mut weg = vec![von];
        let mut hier = von;
        while hier != nach {
            let rest = weit[hier]?;
            hier = self.ziele[hier].iter().map(|n| *n as usize).find(|n| weit.get(*n).copied().flatten().is_some_and(|w| w + 1 == rest))?;
            weg.push(hier);
        }
        Some(weg.into_iter().map(|i| self.artikel[i].clone()).collect())
    }

    /// Die Absätze, die alle sehen, aus der Fassung dieses Geräts.
    fn offene<'a>(&self, a: &'a Artikel) -> Vec<&'a str> {
        let marken = self.stelle(a.kopf.id.als_str()).and_then(|i| self.absaetze.get(i)).map_or("", String::as_str);
        let mut rest = marken;
        let mut dabei = true;
        let mut aus = Vec::new();
        for x in &a.absaetze {
            if let Some(id) = &x.id {
                dabei = !rest.is_empty() && rest.starts_with(&absatzmarke(&id.to_string()));
                if dabei {
                    rest = rest.get(MARKE..).unwrap_or("");
                }
            }
            // Ohne eigene Kennung gehört er zum Absatz davor.
            if dabei && !listen::ist_liste(&x.text) {
                aus.push(x.text.as_str());
            }
        }
        aus
    }

    /// Der Artikel im Spiel: nur der Text, nur die Verweise dieses Netzes.
    pub fn text(&self, wiki: &Wiki, kennung: &str) -> Vec<String> {
        let Some(e) = wiki.verzeichnis.finde_str(kennung) else { return Vec::new() };
        let Ok(a) = wiki.verzeichnis.lies(&e.kennung) else { return Vec::new() };
        let titel = |k: &str| wiki.verzeichnis.finde_str(k).filter(|z| self.fuehrt(kennung, z.kennung.als_str())).map(|z| Ziel { titel: z.titel.clone(), geloescht: false });
        let mut d = Darsteller::neu(&titel);
        self.offene(&a).into_iter().map(|t| wiki.mit_bildpfaden(absatz_als_html(&mut d, t, &|k| titel(k).is_some()))).filter(|h| !h.is_empty()).collect()
    }

    /// Die ersten Zeilen als gewöhnlicher Text.
    pub fn anfang(&self, wiki: &Wiki, kennung: &str, zeichen: usize) -> String {
        let Some(a) = wiki.verzeichnis.finde_str(kennung).and_then(|e| wiki.verzeichnis.lies(&e.kennung).ok()) else { return String::new() };
        let mut aus = String::new();
        for t in self.offene(&a).into_iter().filter(|t| !t.trim_start().starts_with('#')) {
            let t = klartext(&entlinke(t, &|_| Some(false))).split_whitespace().collect::<Vec<_>>().join(" ");
            if !t.is_empty() {
                aus.push_str(if aus.is_empty() { "" } else { " " });
                aus.push_str(&t);
            }
            if aus.chars().count() >= zeichen {
                let kurz: String = aus.chars().take(zeichen).collect();
                return format!("{} …", kurz.rsplit_once(' ').map_or(kurz.as_str(), |(v, _)| v));
            }
        }
        aus
    }
}

/// Wie viele Stufen es von `von` zu jedem anderen sind.
fn abstaende(netz: &[Vec<u32>], von: usize) -> Vec<Option<u32>> {
    let mut weit = vec![None; netz.len()];
    weit[von] = Some(0);
    let mut offen = VecDeque::from([von]);
    while let Some(i) = offen.pop_front() {
        let w = weit[i].map(|w| w + 1);
        for n in netz[i].iter().map(|n| *n as usize) {
            if n < weit.len() && weit[n].is_none() {
                weit[n] = w;
                offen.push_back(n);
            }
        }
    }
    weit
}

// ---------- Belege ----------

/// Was alle im Wiki sehen dürfen: das Netz und der Text für die Belege.
pub struct Welt<'a> {
    offen: &'a Verzeichnis,
    wiki: Wiki<'a>,
    einst: Wikieinstellungen,
    pub netz: Netz,
    /// Namen von Artikeln, die nicht alle sehen. Was sie nennt, kommt nicht ins Spiel.
    geheim: Vec<String>,
    texte: RefCell<HashMap<String, (String, Option<Vec<String>>)>>,
}

/// Ohne Verweise, Hervorhebungen und doppelte Leerzeichen.
fn schlicht(text: &str) -> String {
    entlinke(text, &|_| Some(false)).replace(['*', '_'], "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Steht `teil` in `ganz`, und zwar nicht mitten in einem Wort?
fn enthaelt(ganz: &str, teil: &str) -> bool {
    let rand = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    !teil.is_empty() && ganz.match_indices(teil).any(|(i, _)| rand(ganz[..i].chars().next_back()) && rand(ganz[i + teil.len()..].chars().next()))
}

impl<'a> Welt<'a> {
    pub fn neu(ganz: &Verzeichnis, offen: &'a Verzeichnis, aufbau: &'a Aufbau, medien: &'a std::path::Path, einst: &Wikieinstellungen) -> Self {
        Self::mit_netz(ganz, offen, aufbau, medien, einst, Netz::aus(ganz, offen))
    }

    /// Mit einem Netz, das aus genau diesen beiden schon gebaut ist.
    pub fn mit_netz(ganz: &Verzeichnis, offen: &'a Verzeichnis, aufbau: &'a Aufbau, medien: &'a std::path::Path, einst: &Wikieinstellungen, netz: Netz) -> Self {
        let namen: String = offen.eintraege().map(|e| format!("{}\n", grundform(&e.titel))).collect();
        let geheim = ganz.eintraege().filter(|e| offen.finde(&e.kennung).is_none()).map(|e| grundform(&e.titel)).filter(|n| n.chars().count() >= 4 && !enthaelt(&namen, n)).collect();
        let wiki = Wiki::neu(offen, aufbau, medien).mit_einstellungen(einst);
        Self { offen, wiki, einst: einst.clone(), netz, geheim, texte: RefCell::default() }
    }

    fn nennt_geheimes(&self, text: &str) -> bool {
        let t = grundform(text);
        self.geheim.iter().any(|n| enthaelt(&t, n))
    }

    /// Steht das Zitat wörtlich in dem, was alle an diesem Artikel sehen?
    fn belegt(&self, artikel: &str, zitat: &str) -> bool {
        let Some(e) = self.offen.finde_str(artikel) else { return false };
        let (zeile, zitat) = (zitat.trim_start().starts_with("- "), schlicht(zitat));
        if zitat.is_empty() {
            return false;
        }
        let mut texte = self.texte.borrow_mut();
        let da = texte.entry(e.kennung.als_str().to_string()).or_insert_with(|| {
            let t = self.offen.lies(&e.kennung).map(|a| a.absaetze.iter().map(|x| schlicht(&x.text)).collect::<Vec<_>>().join(" ")).unwrap_or_default();
            (t, None)
        });
        if enthaelt(&da.0, &zitat) {
            return true;
        }
        // Eine Zeile aus dem Steckbrief muss ganz stimmen.
        zeile
            && da
                .1
                .get_or_insert_with(|| {
                    let kopf = self.offen.lies(&e.kennung).and_then(|a| self.wiki.ki_kopf(&a, &self.einst)).unwrap_or_default();
                    kopf.lines().map(schlicht).collect()
                })
                .contains(&zitat)
    }

    fn titel(&self, k: &str) -> Option<&str> {
        self.offen.finde_str(k).map(|e| e.titel.as_str())
    }
}

// ---------- Was gespielt wird ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Strecke {
    pub start: String,
    pub ziel: String,
}

impl Strecke {
    pub fn kennung(&self) -> String {
        format!("{}-{}", self.start, self.ziel)
    }
}

/// Eine Karte von „Jahr schätzen“. Art und Zitat bleiben bei der Spielleitung.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Jahrkarte {
    pub id: String,
    pub text: String,
    /// Vor der Gründung negativ. Ein Jahr 0 gibt es nicht.
    pub jahr: i32,
    pub artikel: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    art: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    zitat: String,
}

const ARTEN: [&str; 8] = ["geburt", "tod", "krieg", "schlacht", "gruendung", "amt", "vertrag", "anderes"];

impl Jahrkarte {
    fn summe(&self) -> String {
        kurzsumme(&[&self.artikel, &self.jahr.to_string(), &grundform(&self.text)])
    }

    fn gilt(&self, w: &Welt) -> bool {
        let zahl = self.jahr.unsigned_abs().to_string();
        let nennt = |t: &str| t.split(|c: char| !c.is_ascii_digit()).any(|z| z == zahl);
        self.jahr != 0
            && ARTEN.contains(&self.art.as_str())
            && !self.text.trim().is_empty()
            && self.text.chars().count() <= KARTENTEXT
            && !nennt(&self.text)
            && nennt(&self.zitat)
            && w.belegt(&self.artikel, &self.zitat)
            && !w.nennt_geheimes(&self.text)
    }
}

/// Jede Karte ein eigenes Jahr und ein eigener Artikel.
fn verschieden(karten: &[&Jahrkarte]) -> bool {
    let zahl = |n: usize| n == karten.len();
    zahl(karten.iter().map(|k| k.jahr).collect::<HashSet<_>>().len()) && zahl(karten.iter().map(|k| &k.artikel).collect::<HashSet<_>>().len())
}

/// Dazu drei Arten, höchstens zwei aus der dichtesten Zeit, eine alte.
fn gemischt(karten: &[&Jahrkarte]) -> bool {
    verschieden(karten)
        && karten.iter().map(|k| &k.art).collect::<HashSet<_>>().len() >= 3
        && karten.iter().filter(|k| (1224..=1228).contains(&k.jahr)).count() <= 2
        && karten.iter().any(|k| k.jahr < 1100)
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mitglied {
    pub artikel: String,
    pub titel: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    beleg_artikel: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    zitat: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Vierergruppe {
    pub stufe: u8,
    pub name: String,
    pub mitglieder: Vec<Mitglied>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Viererraetsel {
    pub id: String,
    pub gruppen: Vec<Vierergruppe>,
    /// Die gemischten Felder: je Feld Gruppe mal vier plus Mitglied.
    pub felder: Vec<u8>,
}

impl Viererraetsel {
    pub fn mitglied(&self, feld: usize) -> Option<(usize, &Mitglied)> {
        let n = usize::from(*self.felder.get(feld)?);
        Some((n / 4, self.gruppen.get(n / 4)?.mitglieder.get(n % 4)?))
    }

    fn summe(&self) -> String {
        let mut namen: Vec<&str> = self.gruppen.iter().flat_map(|g| &g.mitglieder).map(|m| m.artikel.as_str()).collect();
        namen.sort_unstable();
        kurzsumme(&namen)
    }

    fn gilt(&self, w: &Welt) -> bool {
        let alle: Vec<&Mitglied> = self.gruppen.iter().flat_map(|g| &g.mitglieder).collect();
        let verschieden = |v: HashSet<String>, n: usize| v.len() == n;
        self.gruppen.len() == 4
            && self.gruppen.iter().all(|g| g.mitglieder.len() == 4 && !g.name.trim().is_empty() && g.name.chars().count() <= GRUPPENNAME && !w.nennt_geheimes(&g.name))
            && verschieden(self.gruppen.iter().map(|g| grundform(&g.name)).collect(), 4)
            && verschieden(alle.iter().map(|m| grundform(&m.titel)).collect(), 16)
            && verschieden(alle.iter().map(|m| m.artikel.clone()).collect(), 16)
            && alle.iter().all(|m| w.titel(&m.artikel) == Some(m.titel.as_str()) && w.belegt(if m.beleg_artikel.is_empty() { &m.artikel } else { &m.beleg_artikel }, &m.zitat))
    }
}

// ---------- Dateien zum Einlesen ----------

#[derive(Debug, Deserialize)]
struct Dateikopf {
    formatversion: u32,
    spiel: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Jahrtag {
    tag: u32,
    karten: Vec<Jahrkarte>,
}

#[derive(Debug, Deserialize)]
struct Jahrdatei {
    tage: Vec<Jahrtag>,
    #[serde(default)]
    ersatz: Vec<Jahrkarte>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Viertag {
    tag: u32,
    gruppen: Vec<Vierergruppe>,
}

#[derive(Debug, Deserialize)]
struct Vierdatei {
    tage: Vec<Viertag>,
    #[serde(default)]
    ersatz: Vec<Viertag>,
}

/// Eine eingelesene Rätseldatei. Weitere Angaben darin sind erlaubt.
#[derive(Debug)]
pub struct Raetseldatei(Inhalt);

#[derive(Debug)]
enum Inhalt {
    Jahr(Jahrdatei),
    Vierer(Vierdatei),
}

impl Raetseldatei {
    pub fn lies(bytes: &[u8]) -> Ergebnis<Self> {
        // Die Meldung des Lesers könnte Inhalt nennen und bleibt deshalb weg.
        let nein = |grund: &str| Fehler::Raetsel { grund: grund.to_string() };
        let keine = |_| nein("Das ist keine Datei mit Rätseln für die Spiele, oder sie ist beschädigt.");
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let kopf: Dateikopf = serde_json::from_slice(bytes).map_err(keine)?;
        if kopf.formatversion != 1 {
            return Err(nein("Diese Rätseldatei braucht eine andere Version der App."));
        }
        match kopf.spiel.as_str() {
            "jahr_schaetzen" => {
                let mut d: Jahrdatei = serde_json::from_slice(bytes).map_err(keine)?;
                d.tage.sort_by_key(|t| t.tag);
                Ok(Self(Inhalt::Jahr(d)))
            }
            "vierergruppen" => {
                let mut d: Vierdatei = serde_json::from_slice(bytes).map_err(keine)?;
                d.tage.sort_by_key(|t| t.tag);
                Ok(Self(Inhalt::Vierer(d)))
            }
            _ => Err(nein("Die Rätsel in dieser Datei gehören zu keinem Spiel, das diese App kennt.")),
        }
    }
}

/// Was beim Einlesen geschah, in Karten oder ganzen Rätseln, ohne Namen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Einlesezahl {
    pub uebernommen: usize,
    pub zurueckgehalten: usize,
    pub schon_da: usize,
    /// So viele Spieltage kamen dazu.
    pub tage: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Raetselbericht {
    pub jahr: Option<Einlesezahl>,
    pub vierer: Option<Einlesezahl>,
}

// ---------- Der Plan ----------

/// Eingelesene Rätsel: je Tag eines, dazu Ersatz.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Stapel<T, E> {
    tage: BTreeMap<String, T>,
    ersatz: Vec<E>,
    /// Alles, was je übernommen wurde, damit nichts doppelt kommt.
    bekannt: BTreeSet<String>,
}

impl<T, E> Default for Stapel<T, E> {
    fn default() -> Self {
        Self { tage: BTreeMap::new(), ersatz: Vec::new(), bekannt: BTreeSet::new() }
    }
}

impl<T: Clone, E: Clone> Stapel<T, E> {
    /// Der nächste freie Tag, frühestens heute.
    fn naechster(&self, heute: &str) -> String {
        self.tage.keys().next_back().map(|t| tag_plus(t, 1)).filter(|t| t.as_str() > heute).unwrap_or_else(|| heute.to_string())
    }

    fn kommende(&self, heute: &str) -> Vec<String> {
        self.tage.range(heute.to_string()..).map(|(t, _)| t.clone()).collect()
    }

    /// Für einen Tag fehlt Ersatz: Der letzte rückt vor, damit keine Lücke bleibt.
    fn schliesse_luecke(&mut self, tag: &str) -> bool {
        self.tage.remove(tag);
        match self.tage.last_key_value() {
            Some((t, _)) if t.as_str() > tag => {
                let (_, x) = self.tage.pop_last().expect("eben gesehen");
                self.tage.insert(tag.to_string(), x);
                true
            }
            _ => false,
        }
    }

    /// Je Tag gilt `self`. Was nur `dort` liegt, kommt dazu.
    fn vereine(&mut self, dort: Self, summe: impl Fn(&E) -> String, in_tag: impl Fn(&T) -> Vec<String>) {
        for (t, x) in dort.tage.into_iter().filter(|(_, x)| in_tag(x).iter().all(|s| !self.bekannt.contains(s))).collect::<Vec<_>>() {
            // Ist der Tag vergeben, kommt das andere Rätsel danach.
            let t = if self.tage.contains_key(&t) { self.naechster(&t) } else { t };
            self.bekannt.extend(in_tag(&x));
            self.tage.insert(t, x);
        }
        for e in dort.ersatz {
            if self.bekannt.insert(summe(&e)) {
                self.ersatz.push(e);
            }
        }
        // Was dort schon vergeben war, ist hier kein Ersatz mehr und bleibt bekannt.
        self.bekannt.extend(dort.bekannt);
    }

    fn lage(&self, heute: &str) -> Vorratslage {
        let bis = self.tage.keys().next_back().cloned();
        let warnen = bis.as_deref().is_some_and(|b| b < tag_plus(heute, ERINNERN).as_str());
        Vorratslage { tage: self.tage.range(heute.to_string()..).count(), ersatz: self.ersatz.len(), bis, warnen }
    }
}

/// Bis wann die eingelesenen Rätsel reichen.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Vorratslage {
    pub tage: usize,
    pub ersatz: usize,
    /// Fehlt, solange nie etwas eingelesen wurde.
    pub bis: Option<String>,
    pub warnen: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Vorrat {
    pub jahr: Vorratslage,
    pub vierer: Vorratslage,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tagesplan {
    wettlauf: BTreeMap<String, Strecke>,
    /// Welche Ziele in dieser Runde schon dran waren.
    ziele: BTreeSet<String>,
    jahr: Stapel<Vec<Jahrkarte>, Jahrkarte>,
    vierer: Stapel<Viererraetsel, Viererraetsel>,
}

/// Was ein Tag davon hat.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mehrtag {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wettlauf: Option<Strecke>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub jahr: Vec<Jahrkarte>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vierer: Option<Viererraetsel>,
}

/// Was alle bekommen, als Zusatz zur Fassung von 0.6.24.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mehr {
    pub tage: BTreeMap<String, Mehrtag>,
    pub netz: Netz,
}

impl Mehr {
    pub fn ist_leer(&self) -> bool {
        self.tage.is_empty() && self.netz.ist_leer()
    }
}

impl Tagesplan {
    pub fn pflege(&mut self, w: &Welt, stoff: &Stoff, aus: &BTreeSet<String>, heute: &str) {
        let ab = tag_plus(heute, -14);
        self.wettlauf = self.wettlauf.split_off(&ab);
        self.jahr.tage = self.jahr.tage.split_off(&ab);
        self.vierer.tage = self.vierer.tage.split_off(&ab);
        self.pflege_wettlauf(&w.netz, stoff, aus, heute);
        self.pflege_jahr(w, aus, heute);
        self.pflege_vierer(w, aus, heute);
    }

    // ---------- Wiki-Wettlauf ----------

    fn pflege_wettlauf(&mut self, netz: &Netz, stoff: &Stoff, aus: &BTreeSet<String>, heute: &str) {
        let rueck = netz.rueckwaerts();
        let kommende: Vec<String> = self.wettlauf.range(heute.to_string()..).map(|(t, _)| t.clone()).collect();
        for tag in kommende {
            let s = self.wettlauf[&tag].clone();
            let weit = netz.stelle(&s.ziel).zip(netz.stelle(&s.start)).and_then(|(z, v)| abstaende(&rueck, z)[v]);
            // Heute wird nur ersetzt, was sich nicht mehr spielen lässt.
            let gut = if tag == heute { weit.is_some() } else { weit.is_some_and(|w| w >= WEGLAENGE) && !aus.contains(&s.ziel) && !aus.contains(&s.start) };
            if !gut {
                self.wettlauf.remove(&tag);
                if tag != heute {
                    self.ziele.remove(&s.ziel);
                }
                self.setze_strecke(netz, &rueck, stoff, aus, &tag);
            }
        }
        let letzter = self.wettlauf.keys().next_back().cloned().unwrap_or_default();
        if letzter < tag_plus(heute, VORRAT) || !self.wettlauf.contains_key(heute) {
            for n in 0..=AUFFUELLEN {
                let tag = tag_plus(heute, n);
                // Gibt es keinen Weg, dann auch für die übrigen Tage nicht.
                if !self.wettlauf.contains_key(&tag) && !self.setze_strecke(netz, &rueck, stoff, aus, &tag) {
                    break;
                }
            }
        }
    }

    fn setze_strecke(&mut self, netz: &Netz, rueck: &[Vec<u32>], stoff: &Stoff, aus: &BTreeSet<String>, tag: &str) -> bool {
        let taugt = |i: usize| netz.artikel.get(i).is_some_and(|k| !aus.contains(k) && stoff.get(k).is_some_and(|s| s.gruppe.is_some()));
        let woerter = |i: usize| stoff.get(&netz.artikel[i]).map_or(0, |s| s.woerter);
        let mut alle: Vec<usize> = (0..netz.artikel.len()).filter(|i| taugt(*i) && !rueck[*i].is_empty() && woerter(*i) >= ZIELWOERTER).collect();
        mische(&mut alle);
        // Wer am längsten nicht dran war, zuerst.
        let zuletzt: HashMap<&str, &str> = self.wettlauf.iter().map(|(t, s)| (s.ziel.as_str(), t.as_str())).collect();
        alle.sort_by_key(|i| zuletzt.get(netz.artikel[*i].as_str()).copied());
        let suche = |ohne: &BTreeSet<String>| {
            alle.iter().filter(|z| !ohne.contains(&netz.artikel[**z])).find_map(|z| {
                let weit = abstaende(rueck, *z);
                let start = |i: usize| weit[i].filter(|w| *w >= WEGLAENGE && taugt(i));
                let kurz = (0..weit.len()).filter_map(start).min()?;
                let wahl: Vec<usize> = (0..weit.len()).filter(|i| start(*i) == Some(kurz)).collect();
                Some(Strecke { start: netz.artikel[wahl[wuerfle(wahl.len())]].clone(), ziel: netz.artikel[*z].clone() })
            })
        };
        let mut neu = suche(&self.ziele);
        if neu.is_none() && !self.ziele.is_empty() {
            neu = suche(&BTreeSet::new());
            if neu.is_some() {
                self.ziele.clear();
            }
        }
        let Some(s) = neu else { return false };
        self.ziele.insert(s.ziel.clone());
        self.wettlauf.insert(tag.to_string(), s);
        true
    }

    // ---------- Jahr schätzen ----------

    fn pflege_jahr(&mut self, w: &Welt, aus: &BTreeSet<String>, heute: &str) {
        for tag in self.jahr.kommende(heute) {
            // Rückt ein anderer Tag vor, wird auch er geprüft.
            while let Some(mut karten) = self.jahr.tage.get(&tag).cloned() {
                let gilt = |k: &Jahrkarte| k.gilt(w) && (tag == heute || !aus.contains(&k.artikel));
                let schlecht: Vec<usize> = (0..karten.len()).filter(|i| !gilt(&karten[*i])).collect();
                if schlecht.is_empty() {
                    break;
                }
                let alte: Vec<Jahrkarte> = schlecht.iter().map(|i| karten[*i].clone()).collect();
                let ganz = schlecht.iter().enumerate().all(|(n, i)| {
                    let rest: Vec<usize> = schlecht[n + 1..].to_vec();
                    self.ersatzkarte(&mut karten, *i, &rest, &gilt)
                });
                // Was heute schon jemand gesehen hat, kommt nicht wieder.
                if tag != heute {
                    self.jahr.ersatz.extend(alte.iter().cloned());
                }
                if ganz {
                    self.jahr.tage.insert(tag.clone(), karten);
                    break;
                }
                if tag != heute {
                    self.jahr.ersatz.extend(karten.into_iter().filter(|k| !alte.contains(k)));
                }
                if !self.jahr.schliesse_luecke(&tag) {
                    break;
                }
            }
        }
    }

    /// Setzt an `stelle` eine Ersatzkarte. `offen` sind Stellen, die noch
    /// ersetzt werden; erst mit der letzten muss die Mischung stimmen.
    fn ersatzkarte(&mut self, karten: &mut [Jahrkarte], stelle: usize, offen: &[usize], gilt: &dyn Fn(&Jahrkarte) -> bool) -> bool {
        let gueltig: Vec<usize> = (0..self.jahr.ersatz.len()).filter(|i| gilt(&self.jahr.ersatz[*i])).collect();
        let mit = |e: &Jahrkarte| -> Vec<Jahrkarte> { karten.iter().enumerate().filter(|(i, _)| !offen.contains(i)).map(|(i, k)| if i == stelle { e.clone() } else { k.clone() }).collect() };
        let passt = |i: &&usize, regel: fn(&[&Jahrkarte]) -> bool| regel(&mit(&self.jahr.ersatz[**i]).iter().collect::<Vec<_>>());
        let regel: fn(&[&Jahrkarte]) -> bool = if offen.is_empty() { gemischt } else { verschieden };
        let Some(wahl) = gueltig.iter().find(|i| passt(i, regel)).or_else(|| gueltig.iter().find(|i| passt(i, verschieden))).copied() else { return false };
        karten[stelle] = self.jahr.ersatz.remove(wahl);
        true
    }

    fn lies_jahr(&mut self, d: Jahrdatei, w: &Welt, heute: &str) -> Einlesezahl {
        let mut z = Einlesezahl::default();
        let mut pruefe = |k: Jahrkarte, bekannt: &mut BTreeSet<String>| -> Option<Jahrkarte> {
            let id = k.summe();
            if bekannt.contains(&id) {
                z.schon_da += 1;
                return None;
            }
            if !k.gilt(w) {
                z.zurueckgehalten += 1;
                return None;
            }
            bekannt.insert(id.clone());
            z.uebernommen += 1;
            Some(Jahrkarte { id, text: k.text.split_whitespace().collect::<Vec<_>>().join(" "), ..k })
        };
        let bekannt = &mut self.jahr.bekannt;
        let ersatz: Vec<Jahrkarte> = d.ersatz.into_iter().filter_map(|k| pruefe(k, bekannt)).collect();
        self.jahr.ersatz.extend(ersatz);
        let mut tage = Vec::new();
        for t in d.tage {
            let vorher = bekannt.clone();
            let alt = t.karten.iter().any(|k| vorher.contains(&k.summe()));
            let soll = t.karten.len();
            let gut: Vec<Jahrkarte> = t.karten.into_iter().filter_map(|k| pruefe(k, bekannt)).collect();
            tage.push((gut, soll == JAHRKARTEN && !alt));
        }
        for (mut karten, ganz) in tage {
            let da = karten.len();
            let mut voll = ganz && da > 0 && verschieden(&karten.iter().collect::<Vec<_>>());
            if voll {
                karten.resize(JAHRKARTEN, Jahrkarte::default());
                let fehlt: Vec<usize> = (da..JAHRKARTEN).collect();
                voll = fehlt.iter().enumerate().all(|(n, i)| self.ersatzkarte(&mut karten, *i, &fehlt[n + 1..], &|k| k.gilt(w))) && gemischt(&karten.iter().collect::<Vec<_>>());
                karten.retain(|k| !k.id.is_empty());
            }
            if voll {
                let tag = self.jahr.naechster(heute);
                self.jahr.tage.insert(tag, karten);
                z.tage += 1;
            } else {
                self.jahr.ersatz.extend(karten);
            }
        }
        z
    }

    // ---------- Vierergruppen ----------

    fn pflege_vierer(&mut self, w: &Welt, aus: &BTreeSet<String>, heute: &str) {
        for tag in self.vierer.kommende(heute) {
            while let Some(r) = self.vierer.tage.get(&tag).cloned() {
                let gilt = |r: &Viererraetsel| r.gilt(w) && (tag == heute || !r.gruppen.iter().flat_map(|g| &g.mitglieder).any(|m| aus.contains(&m.artikel)));
                if gilt(&r) {
                    break;
                }
                let neu = self.vierer.ersatz.iter().position(gilt).map(|i| self.vierer.ersatz.remove(i));
                if tag != heute {
                    self.vierer.ersatz.push(r);
                }
                if let Some(n) = neu {
                    self.vierer.tage.insert(tag.clone(), n);
                    break;
                }
                if !self.vierer.schliesse_luecke(&tag) {
                    break;
                }
            }
        }
    }

    fn lies_vierer(&mut self, d: Vierdatei, w: &Welt, heute: &str) -> Einlesezahl {
        let mut z = Einlesezahl::default();
        let alle = d.tage.into_iter().map(|t| (t, true)).chain(d.ersatz.into_iter().map(|t| (t, false)));
        for (t, als_tag) in alle {
            let mut r = Viererraetsel { gruppen: t.gruppen, ..Default::default() };
            r.gruppen.sort_by_key(|g| g.stufe);
            r.id = r.summe();
            if self.vierer.bekannt.contains(&r.id) {
                z.schon_da += 1;
                continue;
            }
            if !r.gilt(w) {
                z.zurueckgehalten += 1;
                continue;
            }
            r.felder = (0..16).collect();
            mische(&mut r.felder);
            self.vierer.bekannt.insert(r.id.clone());
            z.uebernommen += 1;
            if als_tag {
                let tag = self.vierer.naechster(heute);
                self.vierer.tage.insert(tag, r);
                z.tage += 1;
            } else {
                self.vierer.ersatz.push(r);
            }
        }
        z
    }

    // ---------- Nach außen ----------

    pub fn lies_ein(&mut self, dateien: Vec<Raetseldatei>, w: &Welt, heute: &str) -> Raetselbericht {
        let mut b = Raetselbericht::default();
        for d in dateien {
            let (ziel, z) = match d.0 {
                Inhalt::Jahr(d) => (&mut b.jahr, self.lies_jahr(d, w, heute)),
                Inhalt::Vierer(d) => (&mut b.vierer, self.lies_vierer(d, w, heute)),
            };
            let s = ziel.get_or_insert_with(Default::default);
            s.uebernommen += z.uebernommen;
            s.zurueckgehalten += z.zurueckgehalten;
            s.schon_da += z.schon_da;
            s.tage += z.tage;
        }
        b
    }

    pub fn vorrat(&self, heute: &str) -> Vorrat {
        Vorrat { jahr: self.jahr.lage(heute), vierer: self.vierer.lage(heute) }
    }

    /// Ohne Belege und ohne vergangene Tage.
    pub fn fassung(&self, netz: &Netz, heute: &str) -> Mehr {
        let ab = heute.to_string();
        let mut tage: BTreeMap<String, Mehrtag> = BTreeMap::new();
        for (t, s) in self.wettlauf.range(ab.clone()..) {
            tage.entry(t.clone()).or_default().wettlauf = Some(s.clone());
        }
        for (t, k) in self.jahr.tage.range(ab.clone()..) {
            tage.entry(t.clone()).or_default().jahr = k.iter().map(|k| Jahrkarte { art: String::new(), zitat: String::new(), ..k.clone() }).collect();
        }
        for (t, r) in self.vierer.tage.range(ab..) {
            let mut r = r.clone();
            r.gruppen.iter_mut().flat_map(|g| &mut g.mitglieder).for_each(|m| (m.beleg_artikel, m.zitat) = Default::default());
            tage.entry(t.clone()).or_default().vierer = Some(r);
        }
        Mehr { tage, netz: netz.clone() }
    }

    fn vereine(&mut self, dort: Tagesplan) {
        for (t, s) in dort.wettlauf {
            self.wettlauf.entry(t).or_insert(s);
        }
        self.ziele.extend(dort.ziele);
        self.jahr.vereine(dort.jahr, |k| k.id.clone(), |t| t.iter().map(|k| k.id.clone()).collect());
        self.vierer.vereine(dort.vierer, |r| r.id.clone(), |r| vec![r.id.clone()]);
    }
}

impl Arbeitsbereich {
    /// Fehlt die Datei, beginnt ein neuer Plan. Eine unlesbare wird nie überschrieben.
    pub fn tagesplan(&self) -> Ergebnis<Tagesplan> {
        let pfad = self.ordner.join(PLANDATEI);
        if !pfad.exists() {
            return Ok(Tagesplan::default());
        }
        oeffne_datei(&ablage::lies_bytes(&pfad)?, PLANDATEI).ok_or_else(|| Fehler::EinstellungUnlesbar { pfad, grund: "Der Plan der Tagesspiele ist beschädigt.".into() })
    }

    fn schreibe_tagesplan(&self, p: &Tagesplan) -> Ergebnis<()> {
        ablage::schreibe_atomar(&self.ordner.join(PLANDATEI), &verschliesse(p, PLANDATEI))
    }

    /// Der Aufrufer hält [`sperre_pflege`].
    pub(super) fn pflege_tagesspiele(&self, w: &Welt, stoff: &Stoff, aus: &BTreeSet<String>, heute: &str) -> Ergebnis<Mehr> {
        let alt = self.tagesplan()?;
        let mut plan = alt.clone();
        plan.pflege(w, stoff, aus, heute);
        if plan != alt {
            self.schreibe_tagesplan(&plan)?;
        }
        Ok(plan.fassung(&w.netz, heute))
    }

    /// Liest Dateien mit Rätseln ein und zählt, was übernommen wurde.
    pub fn lies_raetsel_ein(&self, dateien: Vec<Raetseldatei>, w: &Welt, heute: &str) -> Ergebnis<Raetselbericht> {
        let _sperre = sperre_pflege();
        let alt = self.tagesplan()?;
        let mut plan = alt.clone();
        let b = plan.lies_ein(dateien, w, heute);
        if plan != alt {
            self.schreibe_tagesplan(&plan)?;
        }
        Ok(b)
    }
}

/// Zwei Geräte haben verschieden gepflegt: Je Tag gilt einer, eingelesene
/// Rätsel kommen von beiden zusammen. Falsch, wenn eine Datei nicht lesbar ist.
pub(crate) fn vereine_plandatei(pfad: &std::path::Path, fremd: &[u8], hier_gilt: bool) -> Ergebnis<bool> {
    let _sperre = sperre_pflege();
    let lies = |b: &[u8]| oeffne_datei::<Tagesplan>(b, PLANDATEI);
    let (Some(hier), Some(dort)) = (ablage::lies_bytes(pfad).ok().and_then(|b| lies(&b)), lies(fremd)) else {
        return Ok(false);
    };
    let (mut neu, anderer) = if hier_gilt { (hier.clone(), dort) } else { (dort, hier.clone()) };
    neu.vereine(anderer);
    if neu != hier {
        ablage::schreibe_atomar(pfad, &verschliesse(&neu, PLANDATEI))?;
    }
    Ok(true)
}

impl Datenordner {
    pub fn raetselvorrat(&self, bereich: &Arbeitsbereich, heute: &str) -> Ergebnis<Vorrat> {
        Ok(bereich.tagesplan()?.vorrat(heute))
    }
}

#[cfg(test)]
#[path = "tages_tests.rs"]
mod tests;
