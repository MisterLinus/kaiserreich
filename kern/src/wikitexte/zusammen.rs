//! „Für KI zusammenstellen“ (0.5.8): eine einzige Datei zu einem Thema, die
//! Kernartikel ganz und dazu alle Stellen, die sie anderswo erwähnen.
//!
//! Dieselben Regeln wie im Suchprogramm `suche.py`, das in „Wiki-Texte“
//! liegt. Wer hier etwas ändert, ändert es auch dort: Ein Test vergleicht
//! beide Zeichen für Zeichen.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;

/// So viele Zeichen hat die fertige Datei höchstens.
pub const GRENZE: usize = 250_000;
const MARKE: &str = "[GEHEIM]";

struct Artikel {
    name: String,
    art: String,
    /// ja, teilweise oder nein.
    geheim: String,
    kopf: String,
    text: String,
    ein: BTreeSet<String>,
    aus: BTreeSet<String>,
}

impl Artikel {
    fn marke(&self) -> &'static str {
        match self.geheim.as_str() {
            "ja" => " (GEHEIM)",
            "teilweise" => " (teils geheim)",
            _ => "",
        }
    }
}

/// Was die Oberfläche vor dem Speichern zeigt.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Uebersicht {
    pub zeichen: usize,
    pub grenze: usize,
    /// Namen der Kernartikel, die ganz darin stehen.
    pub kern: Vec<String>,
    /// So viele weitere Artikel kommen mit ihren Fundstellen vor.
    pub fundstellen: usize,
    /// Was nicht mehr hineinpasste.
    pub ausgelassen: Vec<String>,
    pub geheim: bool,
}

// ---------- Text zerlegen ----------

/// Der Link ab `i`: Beschriftung, Ziel und wo es danach weitergeht.
fn link_ab(z: &[char], i: usize) -> Option<(&[char], &[char], usize)> {
    let mitte = i + 1 + z.get(i + 1..)?.iter().position(|c| matches!(c, ']' | '\n'))?;
    if z.get(i) != Some(&'[') || z[mitte] != ']' || z.get(mitte + 1) != Some(&'(') {
        return None;
    }
    let ende = mitte + 2 + z.get(mitte + 2..)?.iter().position(|c| matches!(c, ')' | '\n'))?;
    (z[ende] == ')').then(|| (&z[i + 1..mitte], &z[mitte + 2..ende], ende + 1))
}

/// Die Links auf Artikel: Beschriftung und Kennung.
fn links(text: &str) -> Vec<(String, String)> {
    let z: Vec<char> = text.chars().collect();
    let (mut aus, mut i) = (Vec::new(), 0);
    while i < z.len() {
        if z[i] == '['
            && let Some((name, ziel, danach)) = link_ab(&z, i)
            && let Some(k) = String::from_iter(ziel).strip_prefix("artikel:").filter(|k| !k.is_empty() && k.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-')))
        {
            aus.push((String::from_iter(name), k.to_string()));
            i = danach;
        } else {
            i += 1;
        }
    }
    aus
}

/// Ohne Linkadressen.
fn glatt(text: &str) -> String {
    let z: Vec<char> = text.chars().collect();
    let (mut aus, mut i) = (String::with_capacity(text.len()), 0);
    while i < z.len() {
        if z[i] == '['
            && let Some((name, _, danach)) = link_ab(&z, i)
        {
            aus.extend(name);
            i = danach;
        } else {
            aus.push(z[i]);
            i += 1;
        }
    }
    aus
}

/// An Leerzeilen getrennt.
fn an_leerzeilen(text: &str) -> Vec<String> {
    let (mut aus, mut offen) = (Vec::new(), Vec::new());
    for zeile in text.split('\n') {
        if zeile.trim().is_empty() {
            if !offen.is_empty() {
                aus.push(std::mem::take(&mut offen).join("\n"));
            }
        } else {
            offen.push(zeile);
        }
    }
    if !offen.is_empty() {
        aus.push(offen.join("\n"));
    }
    aus
}

/// Die Absätze. In einem geheimen Block trägt jede Zeile ihre eigene Marke,
/// damit sie beim Ausschneiden bleibt.
fn absaetze(a: &Artikel) -> Vec<String> {
    let (mut aus, mut geheim) = (Vec::new(), false);
    for p in an_leerzeilen(&a.text) {
        let mut zeilen = Vec::new();
        for z in p.split('\n') {
            if z.contains("[GEHEIM: Anfang") {
                geheim = true;
            } else if z.contains("[GEHEIM: Ende") {
                geheim = false;
            } else if !z.trim().is_empty() && z.trim() != "---" {
                zeilen.push(if geheim { format!("{MARKE} {z}") } else { z.to_string() });
            }
        }
        if !zeilen.is_empty() {
            aus.push(zeilen.join("\n").trim().to_string());
        }
    }
    aus
}

fn ist_ueberschrift(p: &str) -> bool {
    let p = p.strip_prefix("[GEHEIM] ").unwrap_or(p);
    p.starts_with('#') || p.strip_prefix("**").is_some_and(|r| !r.contains('\n') && r.chars().count() <= 85)
}

/// Sätze: getrennt nach einem Satzzeichen vor großem Anfang und an jeder Zeile.
fn saetze(p: &str) -> Vec<String> {
    let z: Vec<char> = p.chars().collect();
    let (mut aus, mut satz, mut i) = (Vec::new(), String::new(), 0);
    while i < z.len() {
        if z[i].is_whitespace() {
            let ende = i + z[i..].iter().take_while(|c| c.is_whitespace()).count();
            let punkt = i > 0 && matches!(z[i - 1], '.' | '!' | '?');
            if punkt && z.get(ende).is_some_and(|c| matches!(c, 'A'..='Z' | 'Ä' | 'Ö' | 'Ü' | '„' | '"' | '*')) {
                aus.push(std::mem::take(&mut satz));
                i = ende;
                continue;
            }
            if z[i] == '\n' {
                aus.push(std::mem::take(&mut satz));
                i += 1;
                continue;
            }
        }
        satz.push(z[i]);
        i += 1;
    }
    aus.push(satz);
    aus.retain(|s| !s.trim().is_empty());
    aus
}

// ---------- Namen finden ----------

/// Ein Name als Suchmuster: „Bote Anselm I“ trifft auch „Bote Anselms I.“
struct Muster(Vec<Vec<char>>);

impl Muster {
    fn neu(name: &str) -> Self {
        Self(name.split_whitespace().map(|w| w.chars().collect()).collect())
    }

    /// Wo der Treffer endet, der genau bei `i` beginnt.
    fn ab(&self, z: &[char], i: usize, wort: usize) -> Option<usize> {
        let w = &self.0[wort];
        if z.len() < i + w.len() || z[i..i + w.len()] != w[..] {
            return None;
        }
        let danach = i + w.len();
        let endungen: &[&str] = if w.len() > 3 { &["s", "es", "n", "'", ""] } else { &[""] };
        endungen.iter().find_map(|e| {
            let n = e.chars().count();
            if z.len() < danach + n || !z[danach..danach + n].iter().copied().eq(e.chars()) {
                return None;
            }
            let ende = danach + n;
            if wort + 1 < self.0.len() {
                let luecke = z[ende..].iter().take_while(|c| c.is_whitespace()).count();
                return if luecke > 0 { self.ab(z, ende + luecke, wort + 1) } else { None };
            }
            z.get(ende).is_none_or(|c| !im_wort(*c)).then_some(ende)
        })
    }

    fn naechster(&self, z: &[char], von: usize) -> Option<(usize, usize)> {
        let erster = *self.0.first()?.first()?;
        (von..z.len()).filter(|&i| z[i] == erster && (i == 0 || !im_wort(z[i - 1]))).find_map(|i| self.ab(z, i, 0).map(|e| (i, e)))
    }
}

fn im_wort(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-')
}

/// Der Bestand aus den Texten, wie sie in „Wiki-Texte“ stehen.
pub struct Bestand {
    artikel: BTreeMap<String, Artikel>,
    /// Welcher Artikel mit welchem Wort gemeint ist.
    namen: BTreeMap<String, String>,
    /// Namen, nach denen im Text gesucht wird.
    sicher: HashMap<String, BTreeSet<String>>,
}

struct Fund {
    /// Alle Artikel nach Wichtigkeit, auch nur verlinkte.
    rang: Vec<String>,
    /// Je Artikel die Absätze mit Treffern.
    stellen: BTreeMap<String, Vec<usize>>,
    suche: Vec<(String, Vec<Muster>)>,
}

impl Fund {
    fn treffer(&self, p: &str) -> BTreeSet<&str> {
        treffer(&self.suche, p)
    }
}

fn treffer<'a>(suche: &'a [(String, Vec<Muster>)], p: &str) -> BTreeSet<&'a str> {
    let ziele: BTreeSet<String> = links(p).into_iter().map(|(_, k)| k).collect();
    let z: Vec<char> = glatt(p).chars().collect();
    suche.iter().filter(|(k, m)| ziele.contains(k) || m.iter().any(|m| m.naechster(&z, 0).is_some())).map(|(k, _)| k.as_str()).collect()
}

fn ohne_kommentare(text: &str) -> String {
    let (mut aus, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(a) = rest.find("<!--") {
        let zeile = rest[a..].find('\n').map_or(rest.len(), |n| a + n);
        match rest[a..zeile].find("-->") {
            Some(e) => {
                aus.push_str(&rest[..a]);
                rest = &rest[a + e + 3..];
                rest = rest.strip_prefix('\n').unwrap_or(rest);
            }
            None => {
                aus.push_str(&rest[..a + 4]);
                rest = &rest[a + 4..];
            }
        }
    }
    aus + rest
}

fn zeichen(s: &str) -> usize {
    s.chars().count()
}

impl Bestand {
    /// `texte` sind Pfad und Inhalt der Dateien, siehe [`super::texte`].
    pub fn neu(texte: &BTreeMap<String, String>) -> Self {
        let mut artikel: BTreeMap<String, Artikel> = BTreeMap::new();
        for (pfad, inhalt) in texte {
            let inhalt = inhalt.replace("\r\n", "\n");
            let wert = |feld: &str| inhalt.lines().find_map(|z| z.strip_prefix(feld));
            let Some(kennung) = wert("kennung: ").and_then(|w| serde_json::from_str::<String>(w).ok()) else { continue };
            let mut teile = pfad.rsplit('/');
            let datei = teile.next().unwrap_or_default().trim_end_matches(".md").to_string();
            let art = teile.next().unwrap_or_default().to_string();
            let name = wert("titel: ").and_then(|w| serde_json::from_str(w).ok()).unwrap_or(datei);
            let geheim = wert("geheim: ").unwrap_or("nein").to_string();
            let ohne = ohne_kommentare(&inhalt);
            let (kopf, text) = ohne.split_once("\n## Text\n").unwrap_or((&ohne, ""));
            let kopf = kopf.splitn(3, "---").last().unwrap_or_default().trim().to_string();
            artikel.insert(kennung, Artikel { name, art, geheim, kopf, text: text.trim().to_string(), ein: BTreeSet::new(), aus: BTreeSet::new() });
        }
        let ziele: Vec<(String, BTreeSet<String>)> =
            artikel.iter().map(|(k, a)| (k.clone(), links(&a.kopf).into_iter().chain(links(&a.text)).map(|(_, l)| l).filter(|l| l != k && artikel.contains_key(l)).collect())).collect();
        for (k, aus) in ziele {
            for l in &aus {
                artikel.get_mut(l).expect("eben geprüft").ein.insert(k.clone());
            }
            artikel.get_mut(&k).expect("eben gelesen").aus = aus;
        }
        // Aus den Linktexten lernen, wie ein Artikel sonst noch heißt.
        let mut zaehlung: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        for a in artikel.values() {
            for (t, l) in links(&a.text) {
                let t = t.trim_matches([' ', '*', '_']);
                if artikel.contains_key(&l) && (4..=60).contains(&zeichen(t)) && t.chars().next().is_some_and(char::is_uppercase) {
                    *zaehlung.entry(t.to_string()).or_default().entry(l).or_default() += 1;
                }
            }
        }
        let mut namen: BTreeMap<String, String> = artikel.iter().filter(|(_, a)| zeichen(&a.name) > 3).map(|(k, a)| (a.name.clone(), k.clone())).collect();
        let mut sicher: HashMap<String, BTreeSet<String>> = artikel.iter().map(|(k, a)| (k.clone(), BTreeSet::from([a.name.clone()]))).collect();
        for (t, c) in zaehlung {
            let summe: usize = c.values().sum();
            let Some((k, n)) = c.into_iter().max_by_key(|(_, n)| *n) else { continue };
            let anteil = n as f64 / summe as f64;
            if n >= 10 && anteil >= 0.95 {
                sicher.entry(k.clone()).or_default().insert(t.clone());
            }
            if n >= 3 && anteil >= 0.6 {
                namen.entry(t).or_insert(k);
            }
        }
        Self { artikel, namen, sicher }
    }

    /// Welche Artikel ein freier Text beim Namen nennt.
    fn im_text(&self, text: &str) -> BTreeSet<String> {
        let mut z: Vec<char> = text.chars().collect();
        let mut namen: Vec<(&String, &String)> = self.namen.iter().collect();
        // Lange zuerst, damit der kurze Name im langen nicht zählt.
        namen.sort_by_key(|(t, _)| (std::cmp::Reverse(zeichen(t)), *t));
        let mut aus = BTreeSet::new();
        for (t, k) in namen {
            let (m, mut von) = (Muster::neu(t), 0);
            while let Some((a, e)) = m.naechster(&z, von) {
                z.splice(a..e, ['§']);
                von = a + 1;
                aus.insert(k.clone());
            }
        }
        aus
    }

    fn finde(&self, kern: &BTreeSet<String>, neben: &BTreeSet<String>) -> Fund {
        let gewicht = |k: &str| 1.0 / (4.0 + self.artikel[k].ein.len() as f64).ln();
        let suche: Vec<(String, Vec<Muster>)> = kern.iter().map(|k| (k.clone(), self.sicher[k].iter().filter(|t| zeichen(t) > 4).map(|t| Muster::neu(t)).collect())).collect();
        let (mut punkte, mut stellen) = (BTreeMap::<String, f64>::new(), BTreeMap::new());
        for (k, a) in self.artikel.iter().filter(|(k, _)| !kern.contains(*k)) {
            let funde: Vec<(usize, BTreeSet<&str>)> = absaetze(a).iter().map(|p| treffer(&suche, p)).enumerate().filter(|(_, t)| !t.is_empty()).collect();
            if funde.is_empty() {
                continue;
            }
            let alle: BTreeSet<&str> = funde.iter().flat_map(|(_, t)| t.iter().copied()).collect();
            let oft: f64 = funde.iter().flat_map(|(_, t)| t.iter()).map(|s| gewicht(s)).sum();
            punkte.insert(k.clone(), alle.iter().map(|s| gewicht(s)).sum::<f64>() + 0.5 * oft.sqrt());
            stellen.insert(k.clone(), funde.into_iter().map(|(i, _)| i).collect());
        }
        for l in kern.iter().flat_map(|s| &self.artikel[s].aus).filter(|l| !kern.contains(*l)) {
            *punkte.entry(l.clone()).or_default() += 0.5 * gewicht(l);
        }
        for n in neben {
            *punkte.entry(n.clone()).or_default() += 5.0;
        }
        let mut rang: Vec<(i64, &str, String)> = punkte.into_iter().map(|(k, p)| (-(p * 1e6).round() as i64, self.artikel[&k].name.as_str(), k)).collect();
        rang.sort();
        Fund { rang: rang.into_iter().map(|(_, _, k)| k).collect(), stellen, suche }
    }

    /// Die Fundstellen eines Artikels, eine je Zeile.
    fn auszug(&self, k: &str, fund: &Fund) -> Vec<String> {
        #[derive(PartialEq, Clone, Copy)]
        enum Wie {
            Kopf,
            Voll,
            Saetze,
        }
        let p = absaetze(&self.artikel[k]);
        let mut nimm: BTreeMap<usize, Wie> = BTreeMap::new();
        for &i in &fund.stellen[k] {
            if !ist_ueberschrift(&p[i]) {
                nimm.entry(i).or_insert(Wie::Saetze);
                continue;
            }
            // Steht der Name in einer Überschrift, gehört dazu, was darunter steht.
            nimm.insert(i, Wie::Kopf);
            for j in [i + 1, i + 2] {
                if p.get(j).is_none_or(|x| x.replace("[GEHEIM] ", "").starts_with('#')) {
                    break;
                }
                nimm.insert(j, Wie::Voll);
            }
        }
        let mut aus = Vec::new();
        for (i, wie) in nimm {
            let g = glatt(&p[i]);
            if wie == Wie::Kopf || (wie == Wie::Voll && zeichen(&g) <= 900) {
                aus.push(g);
                continue;
            }
            let h: Vec<String> = saetze(&p[i]).iter().filter(|s| !fund.treffer(s).is_empty()).map(|s| glatt(s).trim().to_string()).collect();
            let t = if h.is_empty() { g.chars().take(900).collect::<String>() + " […]" } else { h.join(" … ") };
            aus.push(if g.starts_with(MARKE) && !t.starts_with(MARKE) { format!("{MARKE} {t}") } else { t });
        }
        aus
    }

    fn block(&self, nr: usize, k: &str, fund: &Fund) -> String {
        let a = &self.artikel[k];
        format!("[{nr}] {} – {}{}\n{}\n\n", a.name, a.art, a.marke(), self.auszug(k, fund).join("\n"))
    }

    /// Die fertige Datei. `None`, wenn es keinen der Kernartikel gibt.
    pub fn zusammenstellung(&self, kern: &[String], auftrag: &str, grenze: usize) -> Option<(String, Uebersicht)> {
        let mut kernliste: Vec<&String> = Vec::new();
        for k in kern.iter().filter(|k| self.artikel.contains_key(*k)) {
            if !kernliste.contains(&k) {
                kernliste.push(k);
            }
        }
        let menge: BTreeSet<String> = kernliste.iter().map(|k| (*k).clone()).collect();
        let erster = &self.artikel[*kernliste.first()?];
        let neben: BTreeSet<String> = self.im_text(auftrag).difference(&menge).cloned().collect();
        let fund = self.finde(&menge, &neben);
        let name = |k: &str| format!("{}{}", self.artikel[k].name, self.artikel[k].marke());

        let mut text = format!("# Zusammenstellung für eine KI: {}\n\n{REGELN}\n\n", erster.name);
        if !auftrag.trim().is_empty() {
            text.push_str(&format!("## Auftrag\n\n{}\n\n", auftrag.trim()));
        }
        let mut u = Uebersicht { grenze, ..Default::default() };
        // Was noch aussteht, muss am Ende wenigstens mit Namen hineinpassen.
        let laenge = |k: &str| zeichen(&name(k)) + 2;
        let mut rest: usize = kernliste.iter().map(|k| laenge(k)).chain(fund.rang.iter().map(|k| laenge(k))).sum::<usize>() + 600;
        let mut lang = zeichen(&text);
        let mut fehlt: Vec<String> = Vec::new();
        let mut anhaengen = |text: &mut String, k: &str, stueck: String, fehlt: &mut Vec<String>| {
            rest -= laenge(k);
            let n = zeichen(&stueck);
            let passt = lang + n + rest + fehlt.iter().map(|f| zeichen(f) + 2).sum::<usize>() <= grenze;
            if passt {
                text.push_str(&stueck);
                lang += n;
            } else {
                fehlt.push(name(k));
            }
            passt
        };

        text.push_str("## Kernartikel, ganz\n\n");
        for k in &kernliste {
            let a = &self.artikel[*k];
            let stueck = format!("===== {}\n\n{}\n\n{}\n\n", name(k), glatt(&a.kopf), glatt(&absaetze(a).join("\n\n")));
            if anhaengen(&mut text, k, stueck, &mut fehlt) {
                u.kern.push(a.name.clone());
                u.geheim |= a.geheim != "nein";
            }
        }
        text.push_str("## Fundstellen in anderen Artikeln, das Wichtigste zuerst\n\n");
        let mut nur_verlinkt = Vec::new();
        let mut voll = false;
        for (i, k) in fund.rang.iter().enumerate() {
            if !fund.stellen.contains_key(k) {
                nur_verlinkt.push(name(k));
                continue;
            }
            let stueck = if voll { String::new() } else { self.block(i + 1, k, &fund) };
            if voll {
                // Nach dem ersten, das nicht passt, käme nur noch Unwichtigeres.
                fehlt.push(name(k));
            } else if anhaengen(&mut text, k, stueck.clone(), &mut fehlt) {
                u.fundstellen += 1;
                u.geheim |= stueck.contains(MARKE) || self.artikel[k].geheim == "ja";
            } else {
                voll = true;
            }
        }
        if !nur_verlinkt.is_empty() {
            text.push_str(&format!("## Verlinkt oder im Auftrag genannt, ohne Fundstelle\n\n{}\n\n", nur_verlinkt.join("; ")));
        }
        if !fehlt.is_empty() {
            text.push_str(&format!("## Nicht mehr hineingepasst\n\nDiese Artikel gehören auch dazu. Frag nach, wenn du sie brauchst.\n\n{}\n", fehlt.join("; ")));
        }
        // Auch ein bloßer Name kann geheim sein.
        u.geheim |= nur_verlinkt.iter().chain(&fehlt).any(|n| n.ends_with("(GEHEIM)"));
        u.ausgelassen = fehlt;
        u.zeichen = zeichen(&text);
        Some((text, u))
    }
}

const REGELN: &str = "Diese Datei hat Kaiserreich aus dem Wiki zusammengestellt.\n\n- Die Kernartikel stehen ganz darin. Aus allen anderen Artikeln stehen nur die Sätze darin, die einen Kernartikel erwähnen. Dazwischen kann etwas fehlen.\n- `[GEHEIM]` vor einer Zeile und `(GEHEIM)` hinter einem Titel heißen: nur für die Spielleitung. Nichts davon darf in etwas, das Spieler sehen. `(teils geheim)` heißt: Einzelne Stellen sind es.\n- Fehlt dir etwas, frag nach. Erfinde nichts dazu.\n- Sag am Ende, was du nur als Fundstelle kanntest.";

#[cfg(test)]
#[path = "zusammen_tests.rs"]
mod tests;
