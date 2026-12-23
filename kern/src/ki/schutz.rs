//! Damit an offenen Stellen nichts Geheimes landet.
//!
//! Verglichen wird in der Vergleichsform der Suche, auch gebeugt. Was
//! umschrieben ist, ohne ein verräterisches Wort zu nennen, erkennt die App
//! nicht. Text wird hier nie an festen Stellen geschnitten.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::ops::Range;

use unicode_normalization::UnicodeNormalization;

use super::akte::{Verdacht, Verdachtsgrund};
use super::entscheidungen::Entscheidung;
use super::material::{geht_mit, lies};
use super::plan::Welt;
use crate::artikel::{Artikel, entlinke};
use crate::fehler::Ergebnis;
use crate::kennung::{AbsatzId, Kennung};
use crate::sicht::Sicht;
use crate::wiki::Wiki;
use crate::wiki::absatz::neue_ziele;
use crate::wiki::darstellung::klartext;
use crate::wiki::suche::grundform;
use crate::wiki::verlinkung::{ENDUNGEN, FUELLWOERTER};

/// Kürzere Wörter gelten nie als verräterisch, Zahlen schon.
const KUERZESTES_WORT: usize = 4;
/// So viel muss von einem Wort bleiben, wenn seine Endung wegfällt.
const KUERZESTER_STAMM: usize = 3;
/// Ab dieser Länge verrät ein Name oder Hauptwort auch als Teil eines längeren
/// Wortes etwas. Kürzere stecken zu oft zufällig darin.
const LAENGE_IM_WORT: usize = 6;
/// So viel muss dann noch davor oder dahinter stehen.
const KUERZESTER_REST: usize = 3;
/// Wer „Rächerin“ schreibt, meint niemanden, der „Rächer“ heißt.
const WEIBLICH: &str = "innen";
/// Am Anfang eines Namens steht mal „Der“, mal „des“.
const BEGLEITER: &[&str] = &["der", "die", "das", "des", "dem", "den", "ein", "eine", "einer", "eines", "einem", "einen"];

// ---------- Wer was sieht ----------

/// Ob irgendjemand außer der Spielleitung etwas mit dieser Sicht sieht.
pub(super) fn sieht_jemand(sicht: &Sicht) -> bool {
    match sicht {
        Sicht::Alle => true,
        Sicht::Spielleiter => false,
        Sicht::Auswahl { .. } => sicht.freigabe().is_some_and(|f| !f.ist_leer()),
    }
}

/// Die eigene Sicht eines Absatzes. Ohne eine eigene gilt nur die des Artikels.
pub(super) fn sicht_von(artikel: &Artikel, absatz: Option<&AbsatzId>) -> Sicht {
    absatz.and_then(|id| artikel.kopf.absaetze.get(id)).and_then(|a| a.sicht.clone()).unwrap_or(Sicht::Alle)
}

/// Ob irgendjemand außer der Spielleitung den Absatz sieht. Sind Artikel und
/// Absatz verschiedenen Spielern freigegeben, gilt er vorsichtshalber als offen.
pub fn ist_offen(artikel: &Artikel, absatz: &AbsatzId) -> bool {
    sieht_jemand(&artikel.kopf.sicht) && sieht_jemand(&sicht_von(artikel, Some(absatz)))
}

// ---------- Wörter ----------

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Wort {
    /// Wie geschrieben.
    text: String,
    form: String,
}

impl Wort {
    fn klein(&self) -> bool {
        self.text.chars().next().is_some_and(char::is_lowercase)
    }

    fn ist_wort(&self) -> bool {
        self.form.chars().count() >= KUERZESTES_WORT && self.form.chars().all(char::is_alphabetic) && !FUELLWOERTER.contains(&self.form.as_str())
    }
}

/// Zeichen, die niemand sieht: Trenn- und Verbindungshilfen, Schreibrichtung,
/// Darstellungswahl, leere Füllzeichen, Marken und Steuerzeichen. Umbruch und
/// Tab gehören nicht dazu, sie trennen Wörter.
pub(crate) fn ist_unsichtbar(c: char) -> bool {
    let marke = matches!(
        c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
            | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}'
    );
    marke || c.is_control() && !c.is_whitespace()
}

/// Das weiche Trennzeichen, wie HTML es umschreibt.
const TRENNZEICHEN: &[&str] = &["&shy;", "&#173;", "&#xad;", "&#xAD;", "&#XAD;"];

/// Umlaute aus einem Stück, ohne unsichtbare Zeichen mitten im Wort. Die
/// müssen zuerst weg, sonst halten sie einen Umlaut auseinander.
fn einheitlich(text: &str) -> String {
    let mut text: String = text.chars().filter(|c| !ist_unsichtbar(*c)).nfc().collect();
    for zeichen in TRENNZEICHEN {
        if text.contains(zeichen) {
            text = text.replace(zeichen, "");
        }
    }
    text
}

/// Holt ein Wort zusammen, das hinter seinem Bindestrich auf die nächste Zeile
/// umbricht. Zeichen für Fettdruck und Zitate dazwischen zählen nicht, auch kein
/// Leerraum und kein Rückstrich vor dem Strich. Vor dem
/// Strich muss das Wort stehen: Ein Gedankenstrich verbindet nichts.
fn ohne_umbruch(text: String) -> String {
    if !text.contains('\n') {
        return text;
    }
    let z: Vec<char> = text.chars().collect();
    let ueberspringe = |mut i: usize, was: &str| {
        while z.get(i).is_some_and(|c| was.contains(*c) || c.is_whitespace() && *c != '\n') {
            i += 1;
        }
        i
    };
    let (mut aus, mut i) = (String::with_capacity(text.len()), 0);
    while let Some(&c) = z.get(i) {
        i += 1;
        let am_wort = BINDESTRICHE.contains(&c) && aus.trim_end_matches(['*', '_', '~', '`', ')', '\\']).ends_with(char::is_alphanumeric);
        aus.push(c);
        if am_wort {
            let ende = ueberspringe(i, "*_~`\\");
            let weiter = ueberspringe(ende + 1, "*_~`>");
            if z.get(ende) == Some(&'\n') && z.get(weiter).is_some_and(|c| c.is_alphanumeric() || *c == '[') {
                i = weiter;
            }
        }
    }
    aus
}

/// Was wie ein Bindestrich aussieht.
const BINDESTRICHE: &[char] = &['-', '\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2014}', '\u{2015}', '\u{2043}', '\u{2212}', '\u{fe63}', '\u{ff0d}'];
/// So viele Teile eines Wortes mit Bindestrichen zählen auch für sich zusammen.
const TEILE_ZUSAMMEN: usize = 4;

/// Ein Wort und welche Wörter aus [`woerter`] es umfasst.
type Stueck = (Range<usize>, Wort);

/// Was nur Bindestriche trennen, noch einmal zusammengezogen: „Silber-Kelch“
/// auch als „Silberkelch“. Erst je einige Teile für sich, die kurzen zuerst,
/// dann der ganze Text. Leer, wenn nichts so geschrieben ist.
fn zusammengezogen(text: &str) -> Vec<Vec<Stueck>> {
    let (mut einzeln, mut ganz, mut nr) = (Vec::new(), Vec::new(), 0);
    for stueck in text.split(|c: char| !c.is_alphanumeric() && !BINDESTRICHE.contains(&c)) {
        let teile: Vec<&str> = stueck.split(BINDESTRICHE).filter(|t| !t.is_empty()).collect();
        if teile.is_empty() {
            continue;
        }
        let zusammen = |ab: usize, teile: &[&str]| (nr + ab..nr + ab + teile.len(), Wort { text: teile.join("-"), form: grundform(&teile.concat()) });
        for n in 2..teile.len().min(TEILE_ZUSAMMEN + 1) {
            einzeln.extend(teile.windows(n).enumerate().map(|(i, t)| vec![zusammen(i, t)]));
        }
        ganz.push(zusammen(0, &teile));
        nr += teile.len();
    }
    if ganz.len() < nr {
        einzeln.push(ganz);
    }
    einzeln
}

fn woerter(text: &str) -> Vec<Wort> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| Wort { text: w.to_string(), form: grundform(w) }).collect()
}

/// Ein Text in zwei Lesarten: wie die App ihn zeigt und wie er dasteht, aber
/// ohne die Kennungen in Verweisen. Eine allein übersähe, was Zeichen für
/// Fettdruck zerteilen oder was nur in einer Adresse steht. Meistens sind
/// beide gleich, dann genügt eine.
fn lesarten(text: &str) -> Vec<String> {
    let text = ohne_umbruch(einheitlich(text));
    let mut aus = vec![klartext(&text), entlinke(&text, &|_| Some(false))];
    aus.dedup();
    aus
}

/// Ein zerlegter Text. Das Zerlegen kostet am meisten, deshalb nur einmal.
struct Gelesen {
    /// Je Lesart die Wörter, dazu [`zusammengezogen`].
    folgen: Vec<Vec<Wort>>,
    zahlen: Vec<String>,
}

impl Gelesen {
    fn neu(text: &str) -> Self {
        let lesarten = lesarten(text);
        let ohne_stelle = |folge: Vec<Stueck>| folge.into_iter().map(|(_, w)| w).collect();
        let folgen = lesarten.iter().flat_map(|t| std::iter::once(woerter(t)).chain(zusammengezogen(t).into_iter().map(ohne_stelle))).collect();
        Self { folgen, zahlen: lesarten.iter().flat_map(|t| zahlen(t)).collect() }
    }
}

/// Die Zahlen eines Textes, „1.250“ als 1250 und „645er“ als 645.
fn zahlen(text: &str) -> Vec<String> {
    let z: Vec<char> = text.chars().collect();
    let ziffer = |i: usize| z.get(i).is_some_and(char::is_ascii_digit);
    let mut aus = Vec::new();
    let mut i = 0;
    while i < z.len() {
        if !ziffer(i) {
            i += 1;
            continue;
        }
        let mut zahl = String::new();
        let mut gruppen_moeglich = true;
        loop {
            let anfang = i;
            while ziffer(i) {
                zahl.extend(z.get(i));
                i += 1;
            }
            gruppen_moeglich &= i - anfang <= 3;
            let tausender = matches!(z.get(i), Some('.' | '\u{a0}' | '\u{202f}' | '\'' | '’')) && (1..=3).all(|n| ziffer(i + n)) && !ziffer(i + 4);
            if !(gruppen_moeglich && tausender) {
                break;
            }
            i += 1;
        }
        let ohne_null = zahl.trim_start_matches('0');
        aus.push(if ohne_null.is_empty() { "0" } else { ohne_null }.to_string());
    }
    aus
}

/// Ein Wort ohne seine Endung.
pub(super) fn stamm(form: &str) -> &str {
    ENDUNGEN.iter().filter(|e| !e.is_empty()).chain(&["em"]).filter_map(|e| form.strip_suffix(e)).filter(|r| r.chars().count() >= KUERZESTER_STAMM).min_by_key(|r| r.len()).unwrap_or(form)
}

/// Womit ein zusammengesetztes Wort beginnt und womit es endet.
fn wortteile(form: &str) -> impl Iterator<Item = &str> {
    let anfaenge = form.char_indices().filter_map(|(i, _)| Some((form.get(..i)?, form.get(i..)?))).filter(|(_, rest)| !ENDUNGEN.contains(rest) && *rest != WEIBLICH);
    let enden = form.char_indices().filter_map(|(i, _)| Some((form.get(i..)?, form.get(..i)?)));
    anfaenge.chain(enden).filter(|(teil, rest)| teil.chars().count() >= LAENGE_IM_WORT && rest.chars().count() >= KUERZESTER_REST).map(|(teil, _)| teil)
}

/// Alle Wörter und Zahlen aus einer Reihe von Texten.
#[derive(Clone, Default)]
struct Wortschatz {
    formen: HashSet<String>,
    /// Nur von kleingeschriebenen: „stillen“ und „stiller“ sind dasselbe
    /// Wort, „meisten“ und „Meister“ nicht.
    staemme: HashSet<String>,
    /// Lange großgeschriebene, auch ohne Endung. Nur sie werden in längeren
    /// Wörtern gesucht.
    hauptwoerter: HashSet<String>,
    zahlen: HashSet<String>,
}

impl Wortschatz {
    fn nimm(&mut self, text: &str) {
        self.nimm_gelesen(&Gelesen::neu(text));
    }

    /// Nimmt alles aus einem anderen dazu.
    fn vereine(&mut self, anderer: Self) {
        self.formen.extend(anderer.formen);
        self.staemme.extend(anderer.staemme);
        self.hauptwoerter.extend(anderer.hauptwoerter);
        self.zahlen.extend(anderer.zahlen);
    }

    fn nimm_gelesen(&mut self, text: &Gelesen) {
        for w in text.folgen.iter().flatten() {
            if w.klein() {
                self.staemme.insert(stamm(&w.form).to_string());
            } else if w.ist_wort() {
                self.hauptwoerter.extend([w.form.as_str(), stamm(&w.form)].into_iter().filter(|f| f.chars().count() >= LAENGE_IM_WORT).map(str::to_string));
            }
            self.formen.insert(w.form.clone());
        }
        self.zahlen.extend(text.zahlen.iter().cloned());
    }

    /// Das Wort steht hier, auch mit anderer Endung.
    fn kennt(&self, w: &Wort) -> bool {
        ENDUNGEN.iter().any(|e| self.formen.contains(&format!("{}{e}", w.form)) || w.form.strip_suffix(e).is_some_and(|r| r.chars().count() >= KUERZESTES_WORT && self.formen.contains(r)))
            || w.klein() && self.staemme.contains(stamm(&w.form))
    }

    /// Ein Hauptwort von hier steckt in einem längeren Wort, das `sonst` weder
    /// ganz noch in diesem Teil vorkommt: „Silberkelchzeichen“.
    fn steckt_in(&self, w: &Wort, sonst: &[&Wortschatz]) -> bool {
        let bekannt = |form: &str| sonst.iter().any(|s| s.kennt(&Wort { text: String::new(), form: form.to_string() }));
        wortteile(&w.form).flat_map(|t| [t, stamm(t)]).any(|t| self.hauptwoerter.contains(t) && !bekannt(t)) && !sonst.iter().any(|s| s.kennt(w))
    }
}

// ---------- Namen ----------

/// Der Titel oder ein weiterer Name eines geheimen Artikels.
#[derive(Clone)]
struct Name {
    anzeige: String,
    teile: Vec<Wort>,
    /// Bis zwei Zeichen gilt er nur genau so geschrieben.
    genau: bool,
}

impl Name {
    fn neu(name: &str) -> Option<Self> {
        let name = einheitlich(name);
        let teile = woerter(&name);
        let genau = name.trim().chars().count() < 3;
        let fuellwort = matches!(&teile[..], [w] if FUELLWOERTER.contains(&w.form.as_str()));
        (!teile.is_empty() && !fuellwort).then(|| Self { anzeige: name.split_whitespace().collect::<Vec<_>>().join(" "), teile, genau })
    }

    /// Der Name, dazu ohne Bindestriche: „Nacht-Bund“ heißt auch „Nachtbund“.
    fn alle(name: &str) -> impl Iterator<Item = Self> {
        let name = Self::neu(name);
        let ohne = name.as_ref().and_then(|n| {
            let teile = zusammengezogen(&n.anzeige).pop()?.into_iter().map(|(_, w)| w).collect();
            Some(Self { teile, ..n.clone() })
        });
        name.into_iter().chain(ohne)
    }

    fn teil_passt(&self, soll: &Wort, ist: &Wort) -> bool {
        if self.genau {
            return soll.text == ist.text;
        }
        let gebeugt = ist.form.strip_prefix(soll.form.as_str()).is_some_and(|rest| ENDUNGEN.contains(&rest));
        // Aus „Stiller Bund“ wird „des Stillen Bundes“.
        gebeugt || self.teile.len() > 1 && (stamm(&soll.form) == stamm(&ist.form) || [soll, ist].iter().all(|w| BEGLEITER.contains(&w.form.as_str())))
    }

    /// Ob genau diese Wörter, so viele wie er Teile hat, der Name sind.
    fn passt(&self, worte: &[Wort]) -> bool {
        self.teile.iter().zip(worte).all(|(soll, ist)| self.teil_passt(soll, ist))
    }

    /// Wo der Name steht, als Nummer seines ersten Wortes.
    fn stellen(&self, text: &[Wort]) -> Vec<usize> {
        text.windows(self.teile.len()).enumerate().filter(|(_, w)| self.passt(w)).map(|(i, _)| i).collect()
    }

    fn steht_in(&self, texte: &[Vec<Wort>]) -> bool {
        texte.iter().any(|t| !self.stellen(t).is_empty())
    }

    /// Ein Name aus einem Wort steckt in einem längeren: „Nachtbundtreffen“.
    fn steckt_in(&self, w: &Wort) -> bool {
        let mut teile = self.teile.iter().filter(|t| !BEGLEITER.contains(&t.form.as_str()));
        let (Some(name), None) = (teile.next(), teile.next()) else { return false };
        wortteile(&w.form).any(|t| t.strip_prefix(name.form.as_str()).is_some_and(|rest| ENDUNGEN.contains(&rest)))
    }
}

fn wortfolgen(text: &str) -> Vec<Vec<Wort>> {
    Gelesen::neu(text).folgen
}

/// Ob ein Text einen Namen nennt, der selbst schon gebeugt sein kann, etwa
/// weil er aus einem Vorschlag stammt.
pub(super) fn nennt(text: &str, name: &str) -> bool {
    let genau = name.trim().chars().count() < 3;
    let name = einheitlich(name);
    let ohne = zusammengezogen(&name).pop().map(|t| t.into_iter().map(|(_, w)| w).collect());
    let folgen = wortfolgen(text);
    std::iter::once(woerter(&name)).chain(ohne).filter(|teile| !teile.is_empty()).any(|teile| {
        let name = Name { anzeige: String::new(), genau, teile };
        let passt = |a: &Wort, b: &Wort| name.teil_passt(a, b) || name.teil_passt(b, a);
        folgen.iter().any(|t| t.windows(name.teile.len()).any(|w| name.teile.iter().zip(w).all(|(a, b)| passt(a, b))))
    })
}

/// Die wievielte Wortfolge und das wievielte Wort darin.
type Platz = (usize, usize);

/// Wo welches Wort in vielen Wortfolgen steht. Jeden Namen mit jeder Folge zu
/// vergleichen dauert in einer großen Welt Sekunden.
struct Vorkommen<'a> {
    folgen: &'a [Vec<Wort>],
    texte: HashMap<&'a str, Vec<Platz>>,
    formen: HashMap<&'a str, Vec<Platz>>,
    staemme: HashMap<&'a str, Vec<Platz>>,
    begleiter: Vec<Platz>,
}

impl<'a> Vorkommen<'a> {
    fn neu(folgen: &'a [Vec<Wort>]) -> Self {
        let mut aus = Self { folgen, texte: HashMap::new(), formen: HashMap::new(), staemme: HashMap::new(), begleiter: Vec::new() };
        for (f, folge) in folgen.iter().enumerate() {
            for (i, w) in folge.iter().enumerate() {
                aus.texte.entry(&w.text).or_default().push((f, i));
                aus.formen.entry(&w.form).or_default().push((f, i));
                aus.staemme.entry(stamm(&w.form)).or_default().push((f, i));
                if BEGLEITER.contains(&w.form.as_str()) {
                    aus.begleiter.push((f, i));
                }
            }
        }
        aus
    }

    /// Alle Plätze, an denen [`Name::teil_passt`] für dieses Wort gelten kann.
    fn plaetze(&self, name: &Name, soll: &Wort) -> Vec<&[Platz]> {
        if name.genau {
            return self.texte.get(soll.text.as_str()).map(Vec::as_slice).into_iter().collect();
        }
        let mut aus: Vec<&[Platz]> = ENDUNGEN.iter().filter_map(|e| self.formen.get(format!("{}{e}", soll.form).as_str())).map(Vec::as_slice).collect();
        if name.teile.len() > 1 {
            aus.extend(self.staemme.get(stamm(&soll.form)).map(Vec::as_slice));
            if BEGLEITER.contains(&soll.form.as_str()) {
                aus.push(&self.begleiter);
            }
        }
        aus
    }

    /// Dasselbe wie [`Name::steht_in`], nur schneller: Verglichen wird dort, wo
    /// das seltenste Wort des Namens steht.
    fn nennt(&self, name: &Name) -> bool {
        let je_teil = name.teile.iter().map(|soll| self.plaetze(name, soll)).enumerate();
        let Some((teil, plaetze)) = je_teil.min_by_key(|(_, p)| p.iter().map(|p| p.len()).sum::<usize>()) else { return false };
        plaetze.into_iter().flatten().any(|(f, i)| {
            let hier = i.checked_sub(teil).and_then(|ab| self.folgen.get(*f)?.get(ab..ab + name.teile.len()));
            hier.is_some_and(|w| name.passt(w))
        })
    }
}

/// Ein Text, gegen den die App neue Texte vergleicht. Ihn zu zerlegen dauert
/// am längsten, deshalb geschieht das nur einmal ([`Geheimwissen::bekannt`]).
pub(super) struct Bekannt {
    ziele: HashSet<String>,
    /// Geheime Namen, die schon darin stehen.
    namen: HashSet<String>,
    worte: Wortschatz,
}

// ---------- Was geheim ist ----------

/// Namen geheimer Artikel, dazu Wörter und Zahlen, die nur in Geheimem stehen.
#[derive(Clone, Default)]
pub struct Geheimwissen {
    namen: Vec<Name>,
    /// Kennungen, auf die kein offener Text verweisen darf, mit dem Titel.
    ziele: BTreeMap<String, String>,
    geheim: Wortschatz,
    offen: Wortschatz,
}

/// Ohne Inhalt: Nichts davon gehört in eine Fehlersuche.
impl fmt::Debug for Geheimwissen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Geheimwissen({} Namen, {} Wörter)", self.namen.len(), self.geheim.formen.len())
    }
}

/// Alles, was von einem Artikel hinausginge, dazu sein Titel.
fn texte(wiki: &Wiki, welt: &Welt, a: &Artikel) -> Ergebnis<Vec<String>> {
    let mut aus = wiki.ki_angaben(a.kopf.id.als_str(), welt.einst)?;
    aus.push(a.kopf.titel.clone());
    aus.extend(a.absaetze.iter().filter(|x| geht_mit(&x.text)).map(|x| x.text.clone()));
    Ok(aus)
}

impl Geheimwissen {
    /// Geheime Namen gelten aus der ganzen Welt, Wörter und Zahlen aus den
    /// genannten Artikeln und Entscheidungen. Übergeht, was fehlt.
    pub fn von(welt: &Welt, artikel: &[Kennung], entscheidungen: &[Entscheidung]) -> Ergebnis<Self> {
        let mut aus = Self::default();
        let mut offene_folgen = Vec::new();
        for kennung in artikel {
            aus.nimm_artikel(welt, kennung, &mut |folgen| offene_folgen.extend(folgen))?;
        }
        aus.merke_entscheidungen(entscheidungen);

        let mut namen: Vec<&str> = Vec::new();
        for e in welt.voll.verzeichnis.eintraege() {
            // Auch ein offener Artikel kann aus einem geheimen hervorgegangen
            // sein. Heißt er selbst genauso, ist der Name kein Geheimnis.
            let heisst_offen = |titel: &str| welt.offen.verzeichnis.finde(&e.kennung).is_some_and(|o| std::iter::once(&o.titel).chain(&o.such.namen).any(|n| grundform(n) == grundform(titel)));
            namen.extend(e.frueher.iter().zip(&e.fruehere_titel).filter(|(k, titel)| welt.offen.verzeichnis.finde(k).is_none() && !heisst_offen(titel)).map(|(_, titel)| titel.as_str()));
            if e.nur_spielleitung {
                namen.push(&e.titel);
                namen.extend(e.such.namen.iter().map(String::as_str));
            }
            for k in std::iter::once(&e.kennung).chain(&e.frueher).filter(|k| welt.offen.verzeichnis.finde(k).is_none()) {
                aus.ziele.insert(k.als_str().to_string(), e.titel.clone());
            }
        }
        // Auch die Umschreibliste gibt Artikeln weitere Namen.
        namen.extend(welt.verlinkung.umleitungen.iter().filter(|u| welt.voll.verzeichnis.finde_str(&u.ziel).is_some_and(|e| e.nur_spielleitung)).map(|u| u.name.as_str()));
        namen.sort_unstable();
        namen.dedup();
        let vorkommen = Vorkommen::neu(&offene_folgen);
        for name in namen {
            let schreibweisen: Vec<Name> = Name::alle(name).collect();
            if !schreibweisen.iter().any(|n| vorkommen.nennt(n)) {
                aus.namen.extend(schreibweisen);
            }
        }
        Ok(aus)
    }

    /// Nimmt die Wörter und Zahlen eines Artikels dazu, keine Namen. Was davon
    /// offen dasteht, bekommt auch `behalte`.
    pub(super) fn nimm_artikel(&mut self, welt: &Welt, kennung: &Kennung, behalte: &mut dyn FnMut(Vec<Vec<Wort>>)) -> Ergebnis<()> {
        let Some(ganz) = lies(welt.voll, kennung)? else { return Ok(()) };
        // Was offen ist, fällt beim Prüfen weg. Deshalb darf hier alles hinein.
        let mut gelesen: HashMap<String, Gelesen> = HashMap::new();
        for t in texte(welt.voll, welt, &ganz)? {
            let g = Gelesen::neu(&t);
            self.geheim.nimm_gelesen(&g);
            gelesen.insert(t, g);
        }
        ganz.kopf.frueher.iter().for_each(|f| self.geheim.nimm(&f.titel));
        let offen = if ganz.kopf.sicht == Sicht::Alle { lies(welt.offen, kennung)? } else { None };
        if let Some(mut offen) = offen {
            // Ist ein Absatz seit der offenen Sicht geheim geworden, gilt das schon.
            offen.absaetze.retain(|a| sicht_von(&ganz, a.id.as_ref()) == Sicht::Alle);
            for t in texte(welt.offen, welt, &offen)? {
                let g = gelesen.remove(&t).unwrap_or_else(|| Gelesen::neu(&t));
                self.offen.nimm_gelesen(&g);
                behalte(g.folgen);
            }
        }
        Ok(())
    }

    /// Nimmt die Wörter und Zahlen eines anderen dazu, keine Namen.
    pub(super) fn vereine_worte(&mut self, anderes: Self) {
        self.geheim.vereine(anderes.geheim);
        self.offen.vereine(anderes.offen);
    }

    /// Auch diese Wörter und Zahlen gelten als geheim, außer sie stehen offen da.
    pub(super) fn merke_geheimes(&mut self, text: &str) {
        self.geheim.nimm(text);
    }

    /// Nimmt dazu, was in den nicht öffentlichen dieser Entscheidungen steht.
    pub(super) fn merke_entscheidungen(&mut self, entscheidungen: &[Entscheidung]) {
        for e in entscheidungen.iter().filter(|e| e.sicht != Sicht::Alle) {
            [&e.thema, &e.entscheidung, &e.begruendung].into_iter().for_each(|t| self.geheim.nimm(t));
            self.geheim.zahlen.extend(e.weltjahr.map(|j| j.unsigned_abs().to_string()));
        }
    }

    /// Welche geheimen Artikel ein Text beim Namen nennt.
    pub fn geheime_namen(&self, text: &str) -> Vec<String> {
        let folgen = wortfolgen(text);
        let steckt_in = |n: &Name| folgen.iter().flatten().any(|w| n.steckt_in(w) && !self.offen.kennt(w));
        let mut aus: Vec<String> = self.namen.iter().filter(|n| n.steht_in(&folgen) || steckt_in(n)).map(|n| n.anzeige.clone()).collect();
        aus.dedup();
        aus
    }

    /// Was in `neu` Geheimes verraten könnte und in `alt` noch nicht steht.
    /// Einzelne Wörter und Zahlen zählen nur mit `auch_woerter`: beim Auswerten,
    /// wenn der Auftrag Geheimes sah, beim Schreiben immer.
    pub fn pruefe(&self, alt: &str, neu: &str, auch_woerter: bool) -> Vec<Verdacht> {
        self.pruefe_gegen(&[&self.bekannt(alt)], neu, auch_woerter)
    }

    /// Zerlegt einen Text, der schon bekannt ist, für [`Geheimwissen::pruefe_gegen`].
    pub(super) fn bekannt(&self, text: &str) -> Bekannt {
        let gelesen = Gelesen::neu(text);
        let vorkommen = Vorkommen::neu(&gelesen.folgen);
        let namen = self.namen.iter().filter(|n| vorkommen.nennt(n)).map(|n| n.anzeige.clone()).collect();
        let mut worte = Wortschatz::default();
        worte.nimm_gelesen(&gelesen);
        Bekannt { ziele: neue_ziele("", text).into_iter().collect(), namen, worte }
    }

    /// Wie [`Geheimwissen::pruefe`], gegen mehrere Texte zugleich.
    pub(super) fn pruefe_gegen(&self, bekannt: &[&Bekannt], neu: &str, auch_woerter: bool) -> Vec<Verdacht> {
        let mut aus: Vec<Verdacht> = Vec::new();
        let mut melde = |wort: String, grund: Verdachtsgrund| {
            if !aus.iter().any(|v| v.wort == wort) {
                aus.push(Verdacht { wort, grund, weitere: Default::default() });
            }
        };
        for ziel in neue_ziele("", neu).into_iter().filter(|z| !bekannt.iter().any(|b| b.ziele.contains(z))) {
            if let Some(titel) = ziel.strip_prefix("artikel:").and_then(|k| self.ziele.get(k)) {
                melde(titel.clone(), Verdachtsgrund::Verweis);
            }
        }

        let namen: Vec<&Name> = self.namen.iter().filter(|n| !bekannt.iter().any(|b| b.namen.contains(&n.anzeige))).collect();
        // Was offen dasteht oder schon bekannt war, verrät nichts.
        let harmlos: Vec<&Wortschatz> = std::iter::once(&self.offen).chain(bekannt.iter().map(|b| &b.worte)).collect();
        let kennt = |w: &Wort| harmlos.iter().any(|s| s.kennt(w));
        let verraet = |w: &Wort| w.ist_wort() && (self.geheim.kennt(w) && !kennt(w) || self.geheim.steckt_in(w, &harmlos));
        let mut einzelne = Vec::new();
        for text in lesarten(neu) {
            let folge = woerter(&text);
            let mut im_namen = vec![false; folge.len()];
            for name in &namen {
                for i in name.stellen(&folge) {
                    let wie_geschrieben: Vec<&str> = folge.iter().skip(i).take(name.teile.len()).map(|w| w.text.as_str()).collect();
                    im_namen.iter_mut().skip(i).take(name.teile.len()).for_each(|x| *x = true);
                    melde(wie_geschrieben.join(" "), Verdachtsgrund::GeheimerArtikel);
                }
            }
            for (w, im_namen) in folge.iter().zip(&mut im_namen) {
                if !*im_namen && namen.iter().any(|n| n.steckt_in(w)) && !kennt(w) {
                    *im_namen = true;
                    melde(w.text.clone(), Verdachtsgrund::GeheimerArtikel);
                }
            }
            // Was schon gemeldet ist, zählt mit Bindestrich nicht noch einmal.
            let mut gemeldet: Vec<bool> = folge.iter().zip(&im_namen).map(|(w, im_namen)| *im_namen || auch_woerter && verraet(w)).collect();
            if auch_woerter {
                einzelne.extend(folge.iter().zip(&im_namen).filter(|(w, im_namen)| !**im_namen && verraet(w)).map(|(w, _)| w.text.clone()));
            }
            for folge in zusammengezogen(&text) {
                let (wo, worte): (Vec<Range<usize>>, Vec<Wort>) = folge.into_iter().unzip();
                let mut nimm = |ab: usize, anzahl: usize| {
                    let von = wo.get(ab).map_or(0, |w| w.start);
                    let bis = wo.get(ab + anzahl - 1).map_or(von, |w| w.end);
                    let hier = gemeldet.get_mut(von..bis).unwrap_or_default();
                    let neu = !hier.contains(&true);
                    hier.fill(true);
                    neu
                };
                for name in &namen {
                    for i in name.stellen(&worte) {
                        if nimm(i, name.teile.len()) {
                            melde(worte.iter().skip(i).take(name.teile.len()).map(|w| w.text.as_str()).collect::<Vec<_>>().join(" "), Verdachtsgrund::GeheimerArtikel);
                        }
                    }
                }
                for (i, w) in worte.iter().enumerate().filter(|(i, _)| wo.get(*i).is_some_and(|w| w.len() > 1)) {
                    if namen.iter().any(|n| n.steckt_in(w)) && !kennt(w) {
                        if nimm(i, 1) {
                            melde(w.text.clone(), Verdachtsgrund::GeheimerArtikel);
                        }
                    } else if auch_woerter && verraet(w) && nimm(i, 1) {
                        einzelne.push(w.text.clone());
                    }
                }
            }
            if auch_woerter {
                einzelne.extend(zahlen(&text).into_iter().filter(|z| self.geheim.zahlen.contains(z) && !harmlos.iter().any(|s| s.zahlen.contains(z))));
            }
        }
        einzelne.into_iter().for_each(|w| melde(w, Verdachtsgrund::NurImGeheimen));
        aus
    }
}

#[cfg(test)]
mod tests {
    use super::super::plan::tests::{entscheidung, id, k, mit_welt};
    use super::*;
    use crate::artikel::{Absatz, AbsatzAngaben};
    use crate::wiki::tests::artikel;

    fn geheim(a: String) -> String {
        a.replace("sicht: alle", "sicht: spielleiter")
    }

    fn dateien() -> Vec<(&'static str, String)> {
        let kopf = "namen: [Salzherrin]\nfelder:\n  alter:\n  - wert: \"33\"\n  - wert: \"47\"\n    sicht: spielleiter\nabsaetze:\n  ab0002:\n    sicht: spielleiter\n";
        let text = "<!--^ab0001-->\nOdila regiert Ebrunn seit 1240 mit stillen Worten und kennt den Mondkreis.\n\n<!--^ab0002-->\nIm Jahr 1.251 vergiftete sie mit stiller Hand den Fürsten im Süßwäldchen, Dolche trug sie auch.";
        vec![
            ("Odila.md", artikel("odila0001", "Odila", "lebewesen", "NPC", kopf, text)),
            ("Bund.md", geheim(artikel("bund00001", "Stiller Bund", "welt", "Orte", "namen: [Rächer, Xi, Ende]\nfrueher:\n- kennung: alt000001\n  titel: Alt\n", "Der Bund trifft sich nachts in Gewölben."))),
            ("Rabe.md", geheim(artikel("rabe00001", "Der Rabe", "welt", "Orte", "", "Krächzt."))),
            ("Mond.md", geheim(artikel("mond00001", "Mondkreis", "welt", "Orte", "", "Ein Kreis."))),
        ]
    }

    fn worte(v: &[Verdacht], grund: Verdachtsgrund) -> Vec<&str> {
        v.iter().filter(|v| v.grund == grund).map(|v| v.wort.as_str()).collect()
    }

    #[test]
    fn geheime_namen_auch_gebeugt() {
        mit_welt(&dateien(), |w| {
            let g = Geheimwissen::von(w, &[k("odila0001")], &[]).unwrap();
            for (text, soll) in [
                ("Er gehört dem Stillen Bunde an.", "Stiller Bund"),
                ("Die Zeichen des stillen Bundes.", "Stiller Bund"),
                ("Ein **Stiller**\nBund", "Stiller Bund"),
                ("[Stil**ler** Bund](https://a.example)", "Stiller Bund"),
                ("Die Ra\u{308}chern folgten.", "Rächer"),
                ("Rä\u{ad}cher", "Rächer"),
                ("Man sah den Raben.", "Der Rabe"),
                ("Dort steht Xi.", "Xi"),
                ("https://a.example/Rächer", "Rächer"),
            ] {
                assert_eq!(g.geheime_namen(text), [soll], "{text}");
            }
            for text in ["Ein stiller Mann im Bund.", "Am Ende war xi leer.", "Der Mondkreis ist offen bekannt.", "Rächerin", "[Leute](artikel:bund00001)", ""] {
                assert!(g.geheime_namen(text).is_empty(), "{text}: {:?}", g.geheime_namen(text));
            }
            // Ohne offene Fundstelle bleibt auch der Mondkreis geheim.
            assert_eq!(Geheimwissen::von(w, &[], &[]).unwrap().geheime_namen("Der Mondkreis"), ["Mondkreis"]);
            assert_eq!(format!("{g:?}").matches("Rächer").count(), 0);
        });
    }

    #[test]
    fn gebeugter_name_wird_erkannt() {
        for (text, name) in [("des Stillen Bundes", "Stiller Bund"), ("Ein **Stiller**\nBund", "Stille Bund"), ("Ra\u{308}chern", "Rächer"), ("Süßwäldchens", "Süßwäldchen"), ("Rä\u{ad}cher", "Rächer")] {
            assert!(nennt(text, name), "{text}");
        }
        for (text, name) in [("ein stiller Mann im Bund", "Stiller Bund"), ("die meisten", "Meister"), ("Bundschuh", "Bund"), ("", "Bund"), ("Bund", "")] {
            assert!(!nennt(text, name), "{text}");
        }
    }

    /// Die schnelle Suche findet genau die Namen, die dastehen.
    #[test]
    fn schnelle_suche_aendert_nichts_am_ergebnis() {
        let namen = ["Stiller Bund", "Der Rabe", "Xi", "Mond", "Rächer von Tarnow", "Haus der Stille", "Ende", "Der Alte vom Berg", "33", "Fürst Ä"];
        let texte = [
            "Des stillen Bundes Zeichen.", "Den Raben sah man.", "Raben krächzen.", "Dort steht Xi.", "xi", "Im Mondes Licht", "Der Mondkreis", "Die Rächern von Tarnows Leuten", "Ein Haus dem Stillen", "das Haus einer stillen Frau", "am Ende",
            "Dem Alten vom Berge", "Die Alte vom Bergs", "33 Winter", "Fürsten Äs", "Rächer", "Tarnow", "[Stil**ler** Bund](https://a.example)", "",
        ];
        for text in texte {
            let folgen = wortfolgen(text);
            for n in namen.iter().filter_map(|n| Name::neu(n)) {
                assert_eq!(Vorkommen::neu(&folgen).nennt(&n), n.steht_in(&folgen), "{} in {text}", n.anzeige);
            }
        }
        // Auch über viele Texte zugleich, und nie über die Grenze zweier Texte.
        let alle: Vec<Vec<Wort>> = texte.iter().flat_map(|t| wortfolgen(t)).chain(wortfolgen("Haus der")).chain(wortfolgen("Stille")).collect();
        let vorkommen = Vorkommen::neu(&alle);
        for n in namen.iter().chain(&["Mondkreis Raben", "Winter Fürsten", "Ein Haus", "Die"]).filter_map(|n| Name::neu(n)) {
            assert_eq!(vorkommen.nennt(&n), n.steht_in(&alle), "{}", n.anzeige);
        }
    }

    /// Was ein zweiter Text schon sagt, verrät nichts, gleich in welchem es steht.
    #[test]
    fn mehrere_bekannte_texte_gelten_zusammen() {
        mit_welt(&dateien(), |w| {
            let g = Geheimwissen::von(w, &[k("odila0001")], &[]).unwrap();
            let (alt, material, neu) = ("Sie trug einen Dolch.", "Der Stille Bund vergiftete 1251 jemanden, siehe [x](artikel:rabe00001).", "Der Stille Bund vergiftete den Fürsten 1251 mit Dolchen, siehe [y](artikel:rabe00001) und [z](artikel:mond00001).");
            let beide = g.pruefe_gegen(&[&g.bekannt(alt), &g.bekannt(material)], neu, true);
            assert_eq!(beide, g.pruefe(&format!("{alt}\n\n{material}"), neu, true));
            assert_eq!(beide.iter().map(|v| v.wort.as_str()).collect::<Vec<_>>(), ["Mondkreis", "Fürsten"]);
        });
    }

    #[test]
    fn nur_geheime_woerter_und_zahlen_sind_verdaechtig() {
        mit_welt(&dateien(), |w| {
            let g = Geheimwissen::von(w, &[k("odila0001"), k("fehlt0001")], &[]).unwrap();
            let nur = |neu: &str| worte(&g.pruefe("Odila lebt.", neu, true), Verdachtsgrund::NurImGeheimen).into_iter().map(str::to_string).collect::<Vec<_>>();
            assert_eq!(nur("Sie vergiftete die Fürsten im Jahr 1251."), ["vergiftete", "Fürsten", "1251"]);
            assert_eq!(nur("Der Dolch lag im Süßwäldchens Gras, 47 Schritt weit, im 1251er Wein."), ["Dolch", "Süßwäldchens", "47", "1251"]);
            assert!(nur("Odila regierte Ebrunn 1240 mit stillem Wort, 33 Jahre alt, und diese Hand.").iter().eq(["Hand"].iter()), "{:?}", nur("mit stillem Wort"));
            assert!(g.pruefe("", "Sie vergiftete den Fürsten 1251.", false).is_empty(), "der Auftrag sah nichts Geheimes");
            // Was schon dasteht, zählt nie.
            assert!(g.pruefe("Der Fürst starb 1251 am Dolch, sagt der Rächer.", "Der Fürst starb 1251 durch Dolche, so der Rächer.", true).iter().eq([].iter()));
            // Ein Name steht einmal da, seine Teile nicht noch einmal.
            let v = g.pruefe("", "Der Stille Bund", true);
            assert_eq!((v.len(), worte(&v, Verdachtsgrund::GeheimerArtikel)), (1, vec!["Stille Bund"]));
        });
    }

    #[test]
    fn verweis_auf_geheimes_ist_verdaechtig() {
        mit_welt(&dateien(), |w| {
            let g = Geheimwissen::von(w, &[k("odila0001")], &[]).unwrap();
            for ziel in ["bund00001", "alt000001"] {
                let v = g.pruefe("", &format!("Sie traf [Leute](artikel:{ziel})."), false);
                assert_eq!(worte(&v, Verdachtsgrund::Verweis), ["Stiller Bund"]);
                assert!(g.pruefe(&format!("[x](artikel:{ziel})"), &format!("[Leute](artikel:{ziel})"), false).is_empty(), "der Verweis stand schon da");
            }
            assert!(g.pruefe("", "[Odila](artikel:odila0001)", false).is_empty());
        });
    }

    #[test]
    fn geheime_entscheidung_zaehlt_offene_nicht() {
        mit_welt(&dateien(), |w| {
            let mut e = entscheidung("Zwillingsschwester", "Sie heißt Runhild.", &["odila0001"]);
            e.begruendung = "Wegen der Prophezeiung.".into();
            e.weltjahr = Some(-611);
            let text = "Runhild, die Zwillingsschwester, kam 611 nach der Prophezeiung.";
            let g = Geheimwissen::von(w, &[k("odila0001")], std::slice::from_ref(&e)).unwrap();
            assert_eq!(worte(&g.pruefe("", text, true), Verdachtsgrund::NurImGeheimen), ["Runhild", "Zwillingsschwester", "Prophezeiung", "611"]);
            e.sicht = Sicht::Alle;
            assert!(Geheimwissen::von(w, &[k("odila0001")], &[e]).unwrap().pruefe("", text, true).is_empty());
        });
    }

    #[test]
    fn auch_in_zusammengesetzten_woertern() {
        let mut alle = dateien();
        alle.push(("Nacht.md", geheim(artikel("nacht0001", "Nachtbund", "welt", "Orte", "", "Trifft sich."))));
        alle.push(("Kelch.md", artikel("kelch0001", "Kelch", "welt", "Orte", "absaetze:\n  ke0002:\n    sicht: spielleiter\n", "<!--^ke0001-->\nDie Nachtbundgasse ist offen, der Wachturm auch.\n\n<!--^ke0002-->\nDie Silberkelche stehen am Wachturm, sie wurden gefunden.")));
        mit_welt(&alle, |w| {
            let g = Geheimwissen::von(w, &[k("kelch0001")], &[]).unwrap();
            for text in ["Die Nachtbundtreffen öffnen.", "Ein nachtbundtreuer Mann.", "Der Erznachtbund.", "Des Altnachtbundes Tor.", "**Nachtbund**treffen"] {
                assert_eq!(g.geheime_namen(text), ["Nachtbund"], "{text}");
                assert!(!worte(&g.pruefe("", text, false), Verdachtsgrund::GeheimerArtikel).is_empty(), "{text}");
            }
            assert_eq!(worte(&g.pruefe("", "Ein Silberkelchzeichen am Altsilberkelch.", true), Verdachtsgrund::NurImGeheimen), ["Silberkelchzeichen", "Altsilberkelch"]);
            // Was so schon offen dasteht oder nur ähnlich klingt, zählt nicht.
            for text in ["Die Nachtbundgasse.", "Die Rächerinnen.", "Die Wachturmtreppe.", "Eine Nachtwache.", "Der wiedergefundene Ring."] {
                assert!(g.geheime_namen(text).is_empty() && g.pruefe("", text, true).is_empty(), "{text}: {:?}", g.pruefe("", text, true));
            }
            assert!(g.pruefe("Das Silberkelchzeichen der Nachtbundtreffen.", "Silberkelchzeichen, Nachtbundtreffen", true).is_empty());
        });
    }

    /// Ein Bindestrich oder ein Zeichen, das niemand sieht, ändert nichts.
    #[test]
    fn bindestriche_und_unsichtbares_verstecken_nichts() {
        let mut alle = dateien();
        alle.push(("Nacht.md", geheim(artikel("nacht0001", "Nachtbund", "welt", "Orte", "", "Trifft sich."))));
        alle.push(("Tor.md", geheim(artikel("tor000001", "Nord-Tor", "welt", "Orte", "", "Zu."))));
        alle.push(("Kelch.md", artikel("kelch0001", "Kelch", "welt", "Orte", "absaetze:\n  ke0002:\n    sicht: spielleiter\n", "<!--^ke0001-->\nSilber und Kelche, Nacht und Bund, Ost-Wall.\n\n<!--^ke0002-->\nDer Silberkelch steht im Mond-Haus am Ostwall.")));
        mit_welt(&alle, |w| {
            let g = Geheimwissen::von(w, &[k("kelch0001")], &[]).unwrap();
            for (text, wort) in [
                ("Der Silber-Kelch.", "Silber-Kelch"),
                ("Des Silber\u{2011}Kelches.", "Silber-Kelches"),
                ("Ein **Silber**\u{2010}kelch.", "Silber-kelch"),
                ("Ein Ur-Silber-Kelch-Zeichen.", "Silber-Kelch"),
                ("Das S-i-l-b-e-r-k-e-l-c-h.", "S-i-l-b-e-r-k-e-l-c-h"),
                ("Ein Silber\u{34f}kelch.", "Silberkelch"),
                ("Ein Silber\u{1}kelch.", "Silberkelch"),
                ("Ein Silber\u{0}kel\u{9f}ch.", "Silberkelch"),
                ("Ein Silber\u{61c}kelch.", "Silberkelch"),
                ("Ein Silber\u{180e}kelch.", "Silberkelch"),
                ("Ein Silber\u{fe0f}kelch.", "Silberkelch"),
                ("Das Mondhaus.", "Mondhaus"),
                ("Ein Silber\u{2014}Kelch.", "Silber-Kelch"),
                ("Ein Silber\u{ff0d}Kelch.", "Silber-Kelch"),
                ("Ein Silber\u{fe63}Kelch.", "Silber-Kelch"),
                ("Ein Silber\u{2043}Kelch.", "Silber-Kelch"),
                ("Ein Silber\u{2015}Kelch.", "Silber-Kelch"),
                ("Ein Silber\\-Kelch.", "Silber-Kelch"),
                ("Ein Silber&shy;kelch.", "Silberkelch"),
                ("Ein Silber&#173;kelch.", "Silberkelch"),
                ("Ein Silber-&shy;Kelch.", "Silber-Kelch"),
                // Am Ende der Zeile umgebrochen.
                ("Ein Silber-\nKelch.", "Silber-Kelch"),
                ("Ein Silber-\r\nKelch.", "Silber-Kelch"),
                ("Ein Silber\u{2010}  \n  Kelch.", "Silber-Kelch"),
                ("Ein **Silber-**\n**Kelch**.", "Silber-Kelch"),
                ("> Ein Silber-\\\n> Kelch.", "Silber-Kelch"),
                ("Ein Ur-\nSilber-\nKelch-\nZeichen.", "Silber-Kelch"),
                ("Ein Silber\\-\nKelch.", "Silber-Kelch"),
                ("Ein Silber-\u{a0}\nKelch.", "Silber-Kelch"),
                ("Ein Silber-\n\u{2003}Kelch.", "Silber-Kelch"),
            ] {
                assert_eq!(worte(&g.pruefe("", text, true), Verdachtsgrund::NurImGeheimen), [wort], "{text}");
                assert!(g.pruefe("", text, false).is_empty() && nennt(text, wort), "{text}: {:?}", g.pruefe("", text, false));
            }
            for (text, wort, name) in [("Der Nacht-Bund.", "Nacht-Bund", "Nachtbund"), ("Der Nacht-\nBund.", "Nacht-Bund", "Nachtbund"), ("Am Nord\u{2014}\nTor.", "Nord Tor", "Nord-Tor"), ("Ein Nacht-Bund-Treffen.", "Nacht-Bund", "Nachtbund"), ("Des Nordtors Wache.", "Nordtors", "Nord-Tor"), ("Am Nord-Tor.", "Nord Tor", "Nord-Tor")] {
                assert_eq!(worte(&g.pruefe("", text, false), Verdachtsgrund::GeheimerArtikel), [wort], "{text}");
                assert_eq!(g.geheime_namen(text), [name], "{text}");
            }
            // Getrennt geschrieben, schon offen oder schon im alten Text: kein Verdacht.
            for (alt, text) in [("", "Silber, Kelch, Nacht und Bund."), ("", "Der Ostwall und der Ost-Wall."), ("Ein Silber-Kelch.", "Der Silberkelch."), ("Der Nacht-Bund.", "Der Nachtbund."), ("Am Nordtor.", "Am Nord-Tor."), ("", "Nacht- und Silberbund"), ("", "1240-1250"), ("Ein Silber-\nKelch.", "Der Silberkelch."), ("Der Silberkelch.", "Ein Silber-\nKelch.")] {
                assert!(g.pruefe(alt, text, true).iter().all(|v| v.wort.starts_with(char::is_numeric)), "{text}: {:?}", g.pruefe(alt, text, true));
            }
            // Ein Gedankenstrich zwischen Leerzeichen, eine Aufzählung oder ein neuer Absatz verbindet nichts.
            for text in [
                "Aus Silber \u{2013} Kelch und Krug.", "Aus Silber \u{2014} Kelch und Krug.", "Aus Silber \u{2015} Kelch und Krug.", "Aus Silber\u{a0}\u{2015}\nKelch und Krug.", "Aus Silber - Kelch und Krug.", "Aus Silber \u{2014}\nKelch und Krug.", "Aus Silber -\nKelch und Krug.", "Aus Silber\n\u{2014} Kelch und Krug.",
                "Bei Nacht \u{2013} Bund und Rat.", "Bei Nacht \u{2014}\nBund und Rat.", "Silber\n- Kelch\n- Krug", "\u{2043} Silber\n\u{2043} Kelch", "Aus Silber-\n\nKelch und Krug.", "Aus Silber- \u{2014} Kelch.", "Silber & shy; Kelch",
            ] {
                assert!(g.geheime_namen(text).is_empty() && g.pruefe("", text, true).is_empty(), "{text}: {:?}", g.pruefe("", text, true));
            }
        });
    }

    #[test]
    fn fruehere_titel_geheimer_artikel_sind_geheim() {
        let mut alle = dateien();
        alle.push(("Wolf.md", geheim(artikel("wolf00001", "Nachtbund", "welt", "Orte", "frueher:\n- kennung: alt000002\n  titel: Wolfsrat\n", ""))));
        // In einem offenen Artikel aufgegangen: einer geheim, einer mit demselben Titel, einer offen.
        alle.push(("Leandro.md", artikel("leandro01", "Leandro", "lebewesen", "NPC", "frueher:\n- kennung: maske0001\n  titel: Der Maskierte\n  sicht: spielleiter\n- kennung: maske0002\n  titel: Leandro\n  sicht: spielleiter\n- kennung: maske0003\n  titel: Weinhändler\n", "")));
        mit_welt(&alle, |w| {
            let g = Geheimwissen::von(w, &[], &[]).unwrap();
            assert_eq!(g.geheime_namen("Der Wolfsrat öffnet, der Maskierte auch, sagt Leandro, der Weinhändler."), ["Der Maskierte", "Wolfsrat"]);
        });
    }

    #[test]
    fn umschreibliste_nennt_weitere_namen() {
        mit_welt(&dateien(), |w| {
            let verlinkung = crate::wiki::verlinkung::Verlinkung { ausnahmen: Vec::new(), umleitungen: vec![crate::wiki::verlinkung::Umleitung { name: "Nachtleute".into(), ziel: "bund00001".into() }] };
            let w = Welt { bereich: w.bereich.clone(), verlinkung: &verlinkung, ..*w };
            assert_eq!(Geheimwissen::von(&w, &[], &[]).unwrap().geheime_namen("die Nachtleuten"), ["Nachtleute"]);
        });
    }

    #[test]
    fn zahlen_in_jeder_schreibweise() {
        assert_eq!(zahlen("1.250 und 12.1250, 645er, 007, 3,5; 1250.123, 1\u{202f}000.000 0 ä9"), ["1250", "12", "1250", "645", "7", "3", "5", "1250", "123", "1000000", "0", "9"]);
    }

    #[test]
    fn offen_ist_was_irgendein_spieler_sieht() {
        let mut a = Artikel::neu("X", "welt");
        a.absaetze = vec![Absatz { id: Some(id("ab0001")), text: "x".into() }];
        let auswahl = |leer: bool| Sicht::Auswahl { spieler: if leer { vec![] } else { vec![k("konto0001")] }, gruppen: vec![] };
        for (artikel, absatz, soll) in [
            (Sicht::Alle, None, true),
            (Sicht::Alle, Some(Sicht::Spielleiter), false),
            (Sicht::Alle, Some(auswahl(false)), true),
            (Sicht::Alle, Some(auswahl(true)), false),
            (Sicht::Spielleiter, None, false),
            (Sicht::Spielleiter, Some(Sicht::Alle), false),
            (auswahl(false), None, true),
            (auswahl(true), Some(Sicht::Alle), false),
        ] {
            a.kopf.sicht = artikel;
            a.kopf.absaetze.clear();
            a.kopf.absaetze.insert(id("ab0001"), AbsatzAngaben { sicht: absatz, ..Default::default() });
            assert_eq!(ist_offen(&a, &id("ab0001")), soll, "{:?}", a.kopf);
        }
    }
}
