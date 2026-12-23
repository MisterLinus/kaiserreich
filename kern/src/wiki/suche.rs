//! Die Suche im Wiki: Titel, Text, Felder und Tags, mit Treffern schon beim
//! Tippen, Toleranz für Tippfehler und Umlaute und hervorgehobenen Fundstellen.
//!
//! Jeder Artikel bringt seine [`Suchdaten`] im Verzeichnis mit; sie werden nur
//! neu errechnet, wenn sich seine Datei ändert. Daraus entsteht der
//! [`Suchindex`] mit allen Wörtern der Texte. Er liegt nur im Speicher der App
//! und wird nach jeder Änderung an den Dateien neu zusammengesetzt.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::darstellung::{esc, klartext};
use super::verzeichnis::Eintrag;
use super::{Kurz, Wiki, vergleich, wert_texte};
use crate::artikel::{Artikel, Feld};
use crate::kennung::Kennung;
use crate::sicht::Sicht;
use crate::zeit::Zeitraum;

// ---------- Schreibweise ----------

/// Ein Zeichen in der Form, in der verglichen wird: klein, ohne Umlaute und
/// Akzente. Aus jedem Zeichen wird genau eines, damit Fundstellen im
/// Original an derselben Stelle stehen.
pub fn grundzeichen(c: char) -> char {
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        'ä' | 'à' | 'á' | 'â' | 'ã' | 'å' | 'æ' => 'a',
        'ö' | 'ò' | 'ó' | 'ô' | 'õ' | 'ø' | 'œ' => 'o',
        'ü' | 'ù' | 'ú' | 'û' => 'u',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ß' => 's',
        'ç' => 'c',
        'ñ' => 'n',
        'ý' | 'ÿ' => 'y',
        _ => c,
    }
}

/// Ein Text in der Vergleichsform, Zeichen für Zeichen.
pub fn grundform(text: &str) -> String {
    text.chars().map(grundzeichen).collect()
}

/// Die Wörter eines Textes in Vergleichsform.
fn woerter(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(grundform)
}

// ---------- Was ein Artikel für die Suche mitbringt ----------

/// Die Angaben eines Artikels, in denen gesucht wird.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Suchdaten {
    /// Der Titel in Vergleichsform.
    pub titel: String,
    /// Weitere Namen, wie geschrieben. Die Suche behandelt sie wie den Titel.
    pub namen: Vec<String>,
    /// Die Schlagworte; die Suche behandelt sie wie Tags.
    pub schlagworte: Vec<String>,
    /// Die Absätze als Klartext, mit dem Vermerk, ob sie geheim sind.
    pub absaetze: Vec<(String, bool)>,
    /// Feldwerte nach Feld, so wie sie im Kopf stehen.
    pub felder: Vec<(String, Vec<String>)>,
    /// Jeder einzelne Feldwert mit Rolle, Zeit und Sichtbarkeit, für lebende Listen.
    pub angaben: Vec<Feldangabe>,
    pub tags: Vec<String>,
    /// Die Beziehungen, wie sie im Kopf stehen.
    pub beziehungen: Vec<crate::artikel::kopf::Beziehung>,
    /// Der eigene Rahmen im Stammbaum.
    pub rahmen: Option<String>,
    /// Bei Stammbäumen: die Familie und wer darin steht.
    pub stammbaum: Option<(Option<String>, Vec<String>)>,
    /// Alle Wörter aus Text, Feldern und Tags, je einmal, in Vergleichsform.
    pub woerter: Vec<String>,
}

impl Suchdaten {
    pub fn aus(artikel: &Artikel) -> Self {
        let k = &artikel.kopf;
        let absaetze: Vec<(String, bool)> = artikel
            .absaetze
            .iter()
            .filter(|a| !super::listen::ist_liste(&a.text))
            .filter_map(|a| {
                let text = klartext(a.text.trim_start_matches('#'));
                let geheim = a.id.as_ref().and_then(|id| k.absaetze.get(id)).and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle);
                (!text.is_empty()).then_some((text, geheim))
            })
            .collect();
        let felder: Vec<(String, Vec<String>)> = k
            .felder
            .iter()
            .map(|(name, feld)| {
                let werte = match feld {
                    Feld::Einfach(w) => wert_texte(w),
                    Feld::Angaben(liste) => liste.iter().flat_map(|a| wert_texte(&a.wert)).collect(),
                };
                (name.clone(), werte)
            })
            .filter(|(_, w)| !w.is_empty())
            .collect();
        let mut angaben = Vec::new();
        for (feld, inhalt) in &k.felder {
            match inhalt {
                Feld::Einfach(w) => angaben.extend(wert_texte(w).into_iter().map(|wert| Feldangabe { feld: feld.clone(), wert, rolle: None, zeit: None, geheim: false, ehemalig: false })),
                Feld::Angaben(liste) => {
                    for a in liste {
                        let geheim = a.sicht.as_ref().is_some_and(|s| *s != Sicht::Alle);
                        let rolle = a.rolle.clone().filter(|r| !r.trim().is_empty());
                        angaben.extend(wert_texte(&a.wert).into_iter().map(|wert| Feldangabe { feld: feld.clone(), wert, rolle: rolle.clone(), zeit: a.zeit.clone(), geheim, ehemalig: a.ehemalig }));
                    }
                }
            }
        }
        let mut menge = HashSet::new();
        let quellen = absaetze.iter().map(|(t, _)| t.as_str()).chain(felder.iter().flat_map(|(_, w)| w.iter().map(String::as_str))).chain(k.tags.iter().map(String::as_str))
            .chain(k.schlagworte.iter().map(String::as_str))
            .chain(k.namen.iter().map(String::as_str));
        for text in quellen {
            menge.extend(woerter(text));
        }
        let mut woerter: Vec<String> = menge.into_iter().collect();
        woerter.sort_unstable();
        Self {
            titel: grundform(&k.titel),
            namen: k.namen.clone(),
            schlagworte: k.schlagworte.clone(),
            absaetze,
            felder,
            angaben,
            tags: k.tags.clone(),
            beziehungen: k.beziehungen.clone(),
            rahmen: k.rahmen.clone(),
            stammbaum: k.stammbaum.as_ref().map(|b| (b.familie.as_ref().map(|f| f.als_str().to_string()), b.personen.iter().map(|p| p.id.clone()).collect())),
            woerter,
        }
    }
}

/// Ein einzelner Feldwert, wie er im Kopf steht.
#[derive(Debug, Clone, PartialEq)]
pub struct Feldangabe {
    pub feld: String,
    /// Bei Verweisen die Kennung des Ziels.
    pub wert: String,
    pub rolle: Option<String>,
    pub zeit: Option<Zeitraum>,
    pub geheim: bool,
    /// Eine Mitgliedschaft, die vorbei ist.
    pub ehemalig: bool,
}

// ---------- Der Index ----------

/// Alle Wörter der Texte mit den Artikeln, in denen sie stehen.
#[derive(Debug, Default, Clone)]
pub struct Suchindex {
    artikel: Vec<Kennung>,
    woerter: BTreeMap<String, Vec<u32>>,
}

impl Suchindex {
    pub fn aus<'a>(eintraege: impl Iterator<Item = &'a Eintrag>) -> Self {
        let mut index = Self::default();
        for e in eintraege {
            let nummer = index.artikel.len() as u32;
            index.artikel.push(e.kennung.clone());
            for w in &e.such.woerter {
                index.woerter.entry(w.clone()).or_default().push(nummer);
            }
        }
        index
    }

    /// Die Artikel, deren Text zum Suchwort passt, mit der Güte des besten
    /// passenden Wortes, und die passenden Wörter selbst.
    fn finde(&self, wort: &str) -> (HashMap<&Kennung, f32>, Vec<&str>) {
        let mut artikel: HashMap<&Kennung, f32> = HashMap::new();
        let mut gefunden = Vec::new();
        let mut nimm = |liste: &Vec<u32>, guete: f32| {
            for &n in liste {
                let g = artikel.entry(&self.artikel[n as usize]).or_insert(0.0);
                *g = g.max(guete);
            }
        };
        // Genau oder als Wortanfang: Während des Tippens ist das letzte Wort oft unvollständig.
        for (w, liste) in self.woerter.range(wort.to_string()..).take_while(|(w, _)| w.starts_with(wort)) {
            nimm(liste, if w == wort { 1.0 } else { 0.8 });
            gefunden.push(w.as_str());
        }
        // Tippfehler: ähnliche Wörter mit höchstens einem oder zwei Fehlern,
        // nur wenn das Wort so nirgends steht.
        if let Some(grenze) = fehlergrenze(wort).filter(|_| gefunden.is_empty()) {
            let laenge = wort.chars().count();
            for (w, liste) in &self.woerter {
                if w.chars().count().abs_diff(laenge) > grenze || w.starts_with(wort) {
                    continue;
                }
                if abstand(wort, w, grenze) <= grenze {
                    nimm(liste, 0.5);
                    gefunden.push(w.as_str());
                }
            }
        }
        (artikel, gefunden)
    }
}

/// Wie viele Tippfehler ein Suchwort haben darf.
fn fehlergrenze(wort: &str) -> Option<usize> {
    match wort.chars().count() {
        0..=3 => None,
        4..=7 => Some(1),
        _ => Some(2),
    }
}

/// Der Abstand zweier Wörter in Tippfehlern (Einfügen, Löschen, Ersetzen,
/// zwei Buchstaben vertauscht). Über `grenze` wird nicht weiter gezählt.
pub fn abstand(a: &str, b: &str, grenze: usize) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > grenze {
        return grenze + 1;
    }
    let mut vorvorige: Vec<usize> = vec![0; b.len() + 1];
    let mut vorige: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut jetzt = vec![i; b.len() + 1];
        let mut kleinstes = jetzt[0];
        for j in 1..=b.len() {
            let kosten = usize::from(a[i - 1] != b[j - 1]);
            let mut d = (vorige[j] + 1).min(jetzt[j - 1] + 1).min(vorige[j - 1] + kosten);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(vorvorige[j - 2] + 1);
            }
            jetzt[j] = d;
            kleinstes = kleinstes.min(d);
        }
        if kleinstes > grenze {
            return grenze + 1;
        }
        vorvorige = std::mem::replace(&mut vorige, jetzt);
    }
    vorige[b.len()]
}

// ---------- Anfrage und Antwort ----------

/// Worin gesucht wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Umfang {
    NurTitel,
    #[default]
    TitelUndText,
    /// Dazu die eigenen Notizen aus der Lese-Ecke (0.4.7).
    MitNotizen,
}

/// Welche Sichtbarkeit die Treffer haben sollen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sichtfilter {
    #[default]
    Alle,
    /// Nur Artikel ohne geheime Teile.
    Offen,
    /// Nur Artikel, die ganz oder teilweise der Spielleitung gehören.
    Geheim,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Suchanfrage {
    pub text: String,
    pub umfang: Umfang,
    pub kategorie: Option<String>,
    pub unter: Option<String>,
    /// Alle diese Tags müssen am Artikel stehen.
    pub tags: Vec<String>,
    pub sicht: Sichtfilter,
    /// Ein Feld und der Wert, den es haben soll.
    pub feld: Option<String>,
    pub wert: Option<String>,
    /// Ab welchem Treffer, von 0 an.
    pub ab: usize,
    /// Wie viele Treffer höchstens; 0 heißt 25.
    pub anzahl: usize,
    /// Weitere Filter aus der Filterleiste einer Kategorie (0.4.2).
    #[serde(skip_serializing_if = "super::filter::Merkmale::ist_leer")]
    pub merkmale: super::filter::Merkmale,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Treffer {
    pub artikel: Kurz,
    pub kategorie: Option<String>,
    /// Das Gesuchte steht im Titel.
    pub im_titel: bool,
    /// Eine Fundstelle im Text als sicheres HTML, Fundwörter in `<mark>`.
    pub ausschnitt: Option<String>,
    /// Die Fundstelle steht in einem Teil nur für die Spielleitung.
    pub ausschnitt_geheim: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Suchergebnis {
    pub treffer: Vec<Treffer>,
    pub gesamt: usize,
}

/// Ein Wert, nach dem sich filtern lässt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Filterwert {
    pub wert: String,
    /// Wie er angezeigt wird, bei Verweisen der Titel des Ziels.
    pub text: String,
    pub anzahl: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Feldfilter {
    pub kennung: String,
    pub name: String,
    pub werte: Vec<Filterwert>,
}

/// Was die Filter der Suchseite anbieten.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Suchfilter {
    pub tags: Vec<Filterwert>,
    pub felder: Vec<Feldfilter>,
}

/// So viele verschiedene Werte darf ein Feld haben, um als Filter zu taugen.
pub(super) const HOECHSTE_WERTE: usize = 300;

impl Wiki<'_> {
    pub fn suche(&self, anfrage: &Suchanfrage) -> Suchergebnis {
        self.suche_mit(anfrage, &BTreeMap::new(), &BTreeMap::new())
    }

    /// Wie [`suche`](Self::suche), dazu eigene Spitznamen je Artikel aus der
    /// Lese-Ecke. Sie zählen wie der Titel. Die eigenen `notizen` je Artikel
    /// zählen nur, wenn die Anfrage sie verlangt.
    pub fn suche_mit(&self, anfrage: &Suchanfrage, spitznamen: &BTreeMap<String, Vec<String>>, notizen: &BTreeMap<String, Vec<String>>) -> Suchergebnis {
        let notizen_von = |e: &Eintrag| notizen.get(e.kennung.als_str()).filter(|_| anfrage.umfang == Umfang::MitNotizen).map_or(&[][..], Vec::as_slice);
        let suchwoerter: Vec<String> = woerter(&anfrage.text).collect();
        // Der ganze Suchtext ohne Satzzeichen: „Simour I.“ passt genau auf „Simour I“.
        let ganz = suchwoerter.join(" ");
        let mit_text = anfrage.umfang != Umfang::NurTitel;
        let ohne_filter = anfrage.kategorie.is_none() && anfrage.unter.is_none() && anfrage.tags.is_empty() && anfrage.sicht == Sichtfilter::Alle && anfrage.wert.is_none();
        if suchwoerter.is_empty() && ohne_filter {
            return Suchergebnis { treffer: Vec::new(), gesamt: 0 };
        }

        // Je Suchwort: welche Artikel es im Text haben und welche Wörter passten.
        let index = self.verzeichnis.suchindex();
        // Ein einzelner Buchstabe passt auf fast jeden Text; er sucht nur in Titeln.
        let im_text: Vec<(HashMap<&Kennung, f32>, Vec<&str>)> =
            if mit_text { suchwoerter.iter().map(|w| if w.chars().count() < 2 { Default::default() } else { index.finde(w) }).collect() } else { Vec::new() };

        let mut treffer: Vec<(f32, &Eintrag, bool)> = Vec::new();
        for e in self.verzeichnis.eintraege() {
            if !self.passt_zu_filtern(e, anfrage) {
                continue;
            }
            if suchwoerter.is_empty() {
                treffer.push((0.0, e, false));
                continue;
            }
            let titelwoerter: Vec<&str> = e.such.titel.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
            // Weitere Namen zählen wie der Titel.
            let namen: Vec<(String, Vec<String>)> = e
                .such
                .namen
                .iter()
                .chain(spitznamen.get(e.kennung.als_str()).into_iter().flatten())
                .map(|n| {
                    let g = grundform(n);
                    let w = g.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect();
                    (g, w)
                })
                .collect();
            let notizform: Vec<String> = notizen_von(e).iter().map(|n| grundform(n)).collect();
            let mut punkte = 0.0;
            let mut im_titel = true;
            let mut passt = true;
            for (i, w) in suchwoerter.iter().enumerate() {
                let titel = namen.iter().fold(titelguete(&e.such.titel, &titelwoerter, w), |beste, (g, woerter)| {
                    let woerter: Vec<&str> = woerter.iter().map(String::as_str).collect();
                    beste.max(titelguete(g, &woerter, w))
                });
                let text = im_text.get(i).and_then(|(m, _)| m.get(&e.kennung)).copied().unwrap_or(0.0);
                // Wie im Text: Wortanfang, und erst ab zwei Buchstaben.
                let in_notiz = w.chars().count() > 1 && notizform.iter().any(|n| n.split(|c: char| !c.is_alphanumeric()).any(|x| x.starts_with(w.as_str())));
                let text = if in_notiz { text.max(1.0) } else { text };
                if titel == 0.0 && text == 0.0 {
                    passt = false;
                    break;
                }
                im_titel &= titel > 0.0;
                punkte += (titel * 10.0).max(text);
            }
            if !passt {
                continue;
            }
            let titel_ganz = titelwoerter.join(" ");
            if titel_ganz == ganz || namen.iter().any(|(_, w)| w.join(" ") == ganz) {
                punkte += 100.0;
            } else if titel_ganz.starts_with(&ganz) {
                punkte += 50.0;
            } else if fehlergrenze(&ganz).is_some_and(|g| abstand(&ganz, &e.such.titel, g) <= g) {
                punkte += 40.0;
            }
            treffer.push((punkte, e, im_titel));
        }
        treffer.sort_by(|(pa, a, _), (pb, b, _)| pb.total_cmp(pa).then_with(|| vergleich(&a.titel, &b.titel)));

        let gesamt = treffer.len();
        let anzahl = if anfrage.anzahl == 0 { 25 } else { anfrage.anzahl.min(2000) };
        let gefundene: Vec<&str> = im_text.iter().flat_map(|(_, w)| w.iter().copied()).collect();
        let treffer = treffer
            .into_iter()
            .skip(anfrage.ab)
            .take(anzahl)
            .map(|(_, e, im_titel)| {
                let fund = if mit_text { ausschnitt(&e.such.absaetze, &suchwoerter, &gefundene) } else { None };
                let fund = fund.or_else(|| {
                    let eigene: Vec<(String, bool)> = notizen_von(e).iter().map(|n| (n.clone(), false)).collect();
                    ausschnitt(&eigene, &suchwoerter, &[]).map(|(html, g)| (format!("Deine Notiz: {html}"), g))
                });
                Treffer {
                    artikel: self.kurz(e),
                    kategorie: self.aufbau.kategorie(&e.typ).map(|c| c.name.clone()),
                    im_titel,
                    ausschnitt_geheim: fund.as_ref().is_some_and(|(_, g)| *g),
                    ausschnitt: fund.map(|(html, _)| html),
                }
            })
            .collect();
        Suchergebnis { treffer, gesamt }
    }

    fn passt_zu_filtern(&self, e: &Eintrag, anfrage: &Suchanfrage) -> bool {
        if self.faellt_weg(e) {
            return false;
        }
        if anfrage.kategorie.as_ref().is_some_and(|k| *k != e.typ) {
            return false;
        }
        if anfrage.unter.as_ref().is_some_and(|u| Some(u) != e.unter.as_ref()) {
            return false;
        }
        if !anfrage.merkmale.passt(e) {
            return false;
        }
        if !anfrage.tags.iter().all(|t| e.such.tags.iter().chain(&e.such.schlagworte).any(|x| x.eq_ignore_ascii_case(t) || grundform(x) == grundform(t))) {
            return false;
        }
        match anfrage.sicht {
            Sichtfilter::Alle => {}
            Sichtfilter::Offen if e.nur_spielleitung || e.teils_geheim => return false,
            Sichtfilter::Geheim if !(e.nur_spielleitung || e.teils_geheim) => return false,
            _ => {}
        }
        if let (Some(feld), Some(wert)) = (&anfrage.feld, &anfrage.wert) {
            let gesucht = grundform(wert.trim());
            if !e.such.felder.iter().any(|(f, werte)| f == feld && werte.iter().any(|w| grundform(w.trim()) == gesucht)) {
                return false;
            }
        }
        true
    }

    /// Die Tags aller Artikel und die Felder einer Kategorie mit ihren Werten.
    pub fn suchfilter(&self, kategorie: Option<&str>) -> Suchfilter {
        let mut tags: HashMap<String, (String, usize)> = HashMap::new();
        for e in self.verzeichnis.eintraege().filter(|e| kategorie.is_none_or(|k| k == e.typ)) {
            for t in &e.such.tags {
                tags.entry(grundform(t)).or_insert_with(|| (t.clone(), 0)).1 += 1;
            }
        }
        let mut tags: Vec<Filterwert> = tags.into_values().map(|(t, anzahl)| Filterwert { wert: t.clone(), text: t, anzahl }).collect();
        tags.sort_by(|a, b| vergleich(&a.text, &b.text));

        let mut felder = Vec::new();
        if let Some(kat) = kategorie.and_then(|k| self.aufbau.kategorie(k)) {
            for def in &kat.felder {
                let mut werte: HashMap<String, Filterwert> = HashMap::new();
                for e in self.verzeichnis.eintraege().filter(|e| e.typ == kat.kennung) {
                    let Some((_, liste)) = e.such.felder.iter().find(|(f, _)| *f == def.kennung) else { continue };
                    for w in liste {
                        let eintrag = werte.entry(grundform(w.trim())).or_insert_with(|| {
                            let text = if def.art == crate::aufbau::Feldart::Verweis {
                                self.verzeichnis.finde_str(w).map_or_else(|| w.clone(), |z| z.titel.clone())
                            } else {
                                w.clone()
                            };
                            Filterwert { wert: w.clone(), text, anzahl: 0 }
                        });
                        eintrag.anzahl += 1;
                    }
                }
                if werte.is_empty() || werte.len() > HOECHSTE_WERTE {
                    continue;
                }
                let mut werte: Vec<Filterwert> = werte.into_values().collect();
                werte.sort_by(|a, b| vergleich(&a.text, &b.text));
                felder.push(Feldfilter { kennung: def.kennung.clone(), name: def.name.clone(), werte });
            }
        }
        Suchfilter { tags, felder }
    }
}

/// Wie gut ein Suchwort zum Titel passt: ganzes Wort, Wortanfang, irgendwo
/// im Titel oder mit Tippfehler. 0 heißt gar nicht.
fn titelguete(titel: &str, titelwoerter: &[&str], wort: &str) -> f32 {
    if titelwoerter.contains(&wort) {
        1.0
    } else if titelwoerter.iter().any(|t| t.starts_with(wort)) {
        0.8
    } else if titel.contains(wort) {
        0.7
    } else if fehlergrenze(wort).is_some_and(|g| titelwoerter.iter().any(|t| abstand(wort, t, g) <= g)) {
        // Ein ähnlicher Titel zählt weniger als das genaue Wort im Text.
        0.08
    } else {
        0.0
    }
}

/// Die erste Fundstelle im Text, offene Absätze vor geheimen, als HTML mit
/// markierten Fundwörtern, etwa 200 Zeichen lang.
fn ausschnitt(absaetze: &[(String, bool)], suchwoerter: &[String], gefundene: &[&str]) -> Option<(String, bool)> {
    let mut gesucht: Vec<&str> = suchwoerter.iter().map(String::as_str).chain(gefundene.iter().copied()).filter(|w| w.chars().count() >= 2).collect();
    gesucht.sort_by_key(|w| std::cmp::Reverse(w.len()));
    gesucht.dedup();
    if gesucht.is_empty() {
        return None;
    }
    let gesucht: Vec<Vec<char>> = gesucht.iter().map(|w| w.chars().collect()).collect();
    for geheim in [false, true] {
        for (text, g) in absaetze.iter().filter(|(_, g)| *g == geheim) {
            let original: Vec<char> = text.chars().collect();
            let form: Vec<char> = original.iter().map(|c| grundzeichen(*c)).collect();
            let stellen = fundstellen(&form, &gesucht);
            let Some(&(erste, _)) = stellen.first() else { continue };
            let start = erste.saturating_sub(60);
            let start = if start == 0 { 0 } else { (start..erste).find(|&i| original[i - 1].is_whitespace()).unwrap_or(start) };
            let ende = (start + 220).min(original.len());
            let ende = if ende == original.len() { ende } else { (erste.max(start + 160)..ende).rev().find(|&i| original[i].is_whitespace()).unwrap_or(ende) };
            let mut html = String::new();
            if start > 0 {
                html.push('…');
            }
            let mut i = start;
            for &(von, bis) in stellen.iter().filter(|(v, b)| *v >= start && *b <= ende) {
                if von < i {
                    continue;
                }
                html.push_str(&esc(&original[i..von].iter().collect::<String>()));
                html.push_str("<mark>");
                html.push_str(&esc(&original[von..bis].iter().collect::<String>()));
                html.push_str("</mark>");
                i = bis;
            }
            html.push_str(&esc(&original[i..ende].iter().collect::<String>()));
            if ende < original.len() {
                html.push('…');
            }
            return Some((html, *g));
        }
    }
    None
}

/// Wo die gesuchten Wörter als Wortanfang im Text stehen, nach Stelle geordnet.
fn fundstellen(form: &[char], gesucht: &[Vec<char>]) -> Vec<(usize, usize)> {
    let mut aus = Vec::new();
    let mut i = 0;
    while i < form.len() {
        if !form[i].is_alphanumeric() || (i > 0 && form[i - 1].is_alphanumeric()) {
            i += 1;
            continue;
        }
        let mut weiter = 1;
        for w in gesucht {
            if form[i..].starts_with(w) {
                aus.push((i, i + w.len()));
                weiter = w.len();
                break;
            }
        }
        i += weiter;
    }
    aus
}
