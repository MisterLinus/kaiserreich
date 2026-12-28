//! Das Wiki zum Lesen: Übersicht der Kategorien, Listen je Kategorie,
//! Dashboard und die Ansicht eines Artikels.
//!
//! Alles hier liest nur. Die Angaben kommen aus dem [`Verzeichnis`], das sich
//! aus den Artikeldateien selbst aktuell hält. Die Oberfläche bekommt fertige
//! Daten: aufgelöste Verweise, Zeitangaben in Worten und sicheres HTML.

pub mod absatz;
pub mod aufbauen;
pub mod bezuege;
pub mod bilddoppel;
pub mod bilder;
pub mod listen;
pub mod pruefung;
pub mod verlinkung;
pub mod darstellung;
pub mod schreiben;
pub mod familien;
pub mod filter;
pub mod unterkategorien;
pub mod geloescht;
pub mod historik;
pub mod kalender;
pub mod kiexport;
pub mod stammbaum;
pub mod statistik;
pub mod suche;
#[cfg(test)]
mod aufraeumen_tests;
#[cfg(test)]
mod zusammenfuehren_tests;
#[cfg(test)]
pub(crate) mod tests;
pub mod verzeichnis;
pub mod weltdaten;
pub mod zeitfilter;
pub mod zusammenfuehren;

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::Path;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::artikel::{Artikel, Feld, Wert};
use crate::aufbau::{Aufbau, Feldart};
use crate::bildmass::{Bildmass, bildmass};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::sicht::Sicht;
use crate::zeit::Weltdatum;
use darstellung::{Darsteller, Ueberschrift};
pub use verzeichnis::{Bildmitte, Eintrag, Verweis, Verzeichnis};

// ---------- Einstellungen ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sortierung {
    #[default]
    Name,
    NameAbsteigend,
    Geaendert,
    Beginn,
}

/// Eine Quelle für die Zufallsartikel des Dashboards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zufallsquelle {
    pub kategorie: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unter: Option<String>,
    /// Eigene Überschrift des Platzes, etwa „Wer ist heute zu Gast?“.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frage: Option<String>,
}

fn hundert() -> u16 {
    100
}
fn fuenfzehn() -> u32 {
    15
}
fn wahr() -> bool {
    true
}

/// Die Wiki-Einstellungen eines Arbeitsbereichs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wikieinstellungen {
    /// Schriftgröße der Artikel in Prozent, 50 bis 200.
    #[serde(default = "hundert")]
    pub schriftgrad: u16,
    /// Kacheln je Seite. 0 heißt: alle.
    #[serde(default = "fuenfzehn")]
    pub je_seite: u32,
    #[serde(default)]
    pub sortierung: Sortierung,
    /// Kennungen der Kategorien, die in der Seitenleiste fehlen.
    #[serde(default)]
    pub ausgeblendet: Vec<String>,
    /// Aus: Alle Artikel stehen direkt in ihrer Kategorie.
    #[serde(default = "wahr")]
    pub unterkategorien: bool,
    /// Bis zu fünf Quellen für Zufallsartikel auf dem Dashboard.
    #[serde(default)]
    pub zufall: Vec<Zufallsquelle>,
    /// Kennung des Kalenders, dessen Name an Daten nicht eigens dasteht.
    /// Fehlt sie, gilt der Kalender, den die meisten Artikel nutzen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standardkalender: Option<String>,
    /// In welchem Kalender Daten erscheinen. Fehlt er, im Kalender des
    /// Artikels, sonst im Standardkalender.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anzeigekalender: Option<String>,
    /// Der heutige Tag der Welt im Standardkalender, für das Alter. Fehlt er,
    /// gilt das aktuelle Datum des Standardkalenders aus Kanka.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gegenwart: Option<Weltdatum>,
    /// Zierbuchstabe am Anfang langer Artikel.
    #[serde(default = "wahr")]
    pub initialen: bool,
    /// Das Spiel „Kaiserle“ (0.4.6), für alle in diesem Arbeitsbereich.
    #[serde(default = "wahr")]
    pub raetsel: bool,
    /// Ob der Lesemodus Bild und Steckbrief trotzdem zeigt.
    #[serde(default)]
    pub steckbrief_im_lesemodus: bool,
    /// Ob „Allgemein“ in der Seitenleiste aufgeklappt ist.
    #[serde(default)]
    pub allgemein_offen: bool,
    /// Kennungen der Kategorien, die in der Seitenleiste aufgeklappt sind.
    #[serde(default)]
    pub offen: Vec<String>,
    /// Gemerkte Suchen mit Filtern und Sortierung (C-03), in der Seitenleiste.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suchen: Vec<GemerkteSuche>,
    /// Artikelpaare, die als „kein Doppel“ abgehakt sind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keine_doppel: Vec<String>,
}

/// Eine gemerkte Suche: Name, Suchtext und Filter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GemerkteSuche {
    pub name: String,
    pub anfrage: suche::Suchanfrage,
    /// In allen Wikis statt nur in diesem.
    #[serde(default)]
    pub alle_bereiche: bool,
}

/// So viele Suchen lassen sich je Wiki merken.
pub const GEMERKTE_SUCHEN: usize = 30;

impl Default for Wikieinstellungen {
    fn default() -> Self {
        Self {
            schriftgrad: 100,
            je_seite: 15,
            sortierung: Sortierung::Name,
            ausgeblendet: Vec::new(),
            unterkategorien: true,
            zufall: Vec::new(),
            standardkalender: None,
            anzeigekalender: None,
            gegenwart: None,
            initialen: true,
            raetsel: true,
            steckbrief_im_lesemodus: false,
            allgemein_offen: false,
            offen: Vec::new(),
            suchen: Vec::new(),
            keine_doppel: Vec::new(),
        }
    }
}

pub const JE_SEITE: [u32; 6] = [15, 25, 50, 100, 200, 0];

impl Wikieinstellungen {
    /// Bringt Werte außerhalb der erlaubten Grenzen zurück.
    pub fn bereinigt(mut self) -> Self {
        self.schriftgrad = self.schriftgrad.clamp(50, 200);
        if !JE_SEITE.contains(&self.je_seite) {
            self.je_seite = 15;
        }
        self.zufall.truncate(5);
        self.ausgeblendet.sort();
        self.ausgeblendet.dedup();
        self.offen.sort();
        self.offen.dedup();
        for q in &mut self.zufall {
            q.frage = q.frage.take().map(|f| f.trim().chars().take(80).collect::<String>()).filter(|f| !f.is_empty());
        }
        self.standardkalender = self.standardkalender.take().filter(|k| !k.trim().is_empty());
        self.anzeigekalender = self.anzeigekalender.take().filter(|k| !k.trim().is_empty());
        self.gegenwart = self.gegenwart.filter(|g| g.tag.is_some());
        // Gemerkte Suchen: mit Namen, jeder Name einmal, die Seite von vorn.
        let mut namen = HashSet::new();
        self.suchen.retain_mut(|s| {
            s.name = s.name.trim().chars().take(60).collect();
            s.anfrage.ab = 0;
            !s.name.is_empty() && namen.insert(s.name.to_lowercase())
        });
        self.suchen.truncate(GEMERKTE_SUCHEN);
        self
    }
}

// ---------- Kurzangaben ----------

/// Ein anderer Artikel, auf den verwiesen wird.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bezug {
    pub kennung: String,
    pub titel: String,
    pub nur_spielleitung: bool,
}

/// Ein Artikel in einer Liste oder Kachel.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kurz {
    pub kennung: String,
    pub titel: String,
    pub typ: String,
    pub unter: Option<String>,
    /// Voller Pfad des Bildes.
    pub bild: Option<String>,
    pub bildmitte: Option<Bildmitte>,
    pub stand: Option<String>,
    pub nur_spielleitung: bool,
    /// Noch kein Spieler sieht ihn (0.5.8).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub verschlossen: bool,
    /// Welche einzelnen Spieler und Gruppen ihn sehen (0.6.3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freigabe: Option<crate::sicht::Freigabe>,
    pub teils_geheim: bool,
    pub geaendert: Timestamp,
    pub beginn: Option<String>,
    pub ende: Option<String>,
    /// Zahl der direkten Untereinträge im ganzen Wiki.
    pub untereintraege: usize,
    /// Ein Lebewesen mit Status „tot“ oder Todesdatum.
    pub tot: bool,
    /// Gibt es den Artikel im gewählten Weltjahr nicht: „gegründet 1260 n.d.g.K“.
    pub zeithinweis: Option<String>,
    /// Kleines Zeichen im Bild, etwa für „aufgelöst“ (0.4.2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zeichen: Option<Kachelzeichen>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kachelzeichen {
    /// Eines aus [`crate::aufbau::KACHELZEICHEN`].
    pub zeichen: String,
    /// Der Wert, für den es steht.
    pub text: String,
}

/// Was die Ansichten aus Verzeichnis und Aufbau gemeinsam brauchen.
pub struct Wiki<'a> {
    pub verzeichnis: &'a Verzeichnis,
    pub aufbau: &'a Aufbau,
    pub medien: &'a Path,
    kinder: HashMap<&'a Kennung, Vec<&'a Eintrag>>,
    /// Der Papierkorb des Arbeitsbereichs, wenn bekannt.
    korb: Option<crate::papierkorb::Papierkorb>,
    /// Die Artikel darin (Kennung, Titel, Datei); erst bei Bedarf gelesen.
    geloescht: std::sync::OnceLock<HashMap<String, (String, std::path::PathBuf)>>,
    /// Alle Kalender; erst bei Bedarf gelesen.
    kalenderwerk: std::sync::OnceLock<crate::kalender::Kalenderwerk>,
    /// Der in den Wiki-Einstellungen gewählte Standardkalender (B-25): Lesen,
    /// Prüfen und Speichern nehmen denselben wie die Anzeige.
    pub(crate) gewaehlter_standard: Option<String>,
    /// Das oben gewählte Weltjahr; ohne Wahl ist der Zeitfilter aus.
    weltzeit: Option<zeitfilter::Weltzeit>,
}

impl<'a> Wiki<'a> {
    pub fn neu(verzeichnis: &'a Verzeichnis, aufbau: &'a Aufbau, medien: &'a Path) -> Self {
        let mut kinder: HashMap<&Kennung, Vec<&Eintrag>> = HashMap::new();
        for e in verzeichnis.eintraege() {
            if let Some(p) = e.uebergeordnet.as_ref().map(|p| verzeichnis.echt(p))
                && p != &e.kennung
            {
                kinder.entry(p).or_default().push(e);
            }
        }
        Self { verzeichnis, aufbau, medien, kinder, korb: None, geloescht: std::sync::OnceLock::new(), kalenderwerk: std::sync::OnceLock::new(), gewaehlter_standard: None, weltzeit: None }
    }

    /// Mit den Wiki-Einstellungen: der dort gewählte Standardkalender gilt überall.
    pub fn mit_einstellungen(mut self, einst: &Wikieinstellungen) -> Self {
        self.gewaehlter_standard = einst.standardkalender.clone();
        self
    }

    /// Mit dem Papierkorb: Verweise und Stammbäume zeigen dann, was darin liegt.
    pub fn mit_papierkorb(mut self, korb: crate::papierkorb::Papierkorb) -> Self {
        self.korb = Some(korb);
        self
    }

    /// Ein Verweisziel: ein Artikel oder einer im Papierkorb.
    fn ziel(&self, k: &str) -> Option<darstellung::Ziel> {
        match self.verzeichnis.finde_str(k) {
            Some(e) => Some(darstellung::Ziel { titel: e.titel.clone(), geloescht: false }),
            None => self.im_papierkorb(k).map(|(t, _)| darstellung::Ziel { titel: t.clone(), geloescht: true }),
        }
    }

    /// Der volle Pfad eines Bilds, wie die Oberfläche es laden kann.
    pub fn bildpfad(&self, bild: &Option<String>) -> Option<String> {
        let bild = bild.as_deref()?.trim();
        // Nur Pfade im Medienordner, nie nach oben hinaus.
        if bild.is_empty() || bild.split(['/', '\\']).any(|t| t == "..") || Path::new(bild).is_absolute() {
            return None;
        }
        Some(self.medien.join(bild).to_string_lossy().into_owned())
    }

    /// Gibt jedem Bild im Text (`data-medien`) seinen Pfad im Medienordner
    /// mit (`data-pfad`), damit die Oberfläche es laden kann.
    pub(crate) fn mit_bildpfaden(&self, html: String) -> String {
        const MARKE: &str = "data-medien=\"";
        if !html.contains(MARKE) {
            return html;
        }
        let mut aus = String::with_capacity(html.len() + 80);
        let mut rest = html.as_str();
        while let Some(start) = rest.find(MARKE) {
            let wert_ab = start + MARKE.len();
            let Some(laenge) = rest[wert_ab..].find('"') else { break };
            let wert = &rest[wert_ab..wert_ab + laenge];
            aus.push_str(&rest[..wert_ab + laenge + 1]);
            let roh = wert.replace("&quot;", "\"").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
            if let Some(pfad) = self.bildpfad(&Some(roh)) {
                aus.push_str(&format!(" data-pfad=\"{}\"", darstellung::esc(&pfad)));
            }
            rest = &rest[wert_ab + laenge + 1..];
        }
        aus.push_str(rest);
        aus
    }

    /// Stellt Markdown-Absätze für die Vorschau im Editor dar.
    pub fn vorschau(&self, texte: &[String]) -> Vec<String> {
        let ziel = |k: &str| self.ziel(k);
        let mut d = Darsteller::neu(&ziel);
        texte.iter().map(|t| if listen::ist_liste(t) { self.listenvorschau(t) } else { self.mit_bildpfaden(d.absatz(t).0) }).collect()
    }

    pub fn kurz(&self, e: &Eintrag) -> Kurz {
        Kurz {
            kennung: e.kennung.als_str().to_string(),
            titel: e.titel.clone(),
            typ: e.typ.clone(),
            unter: e.unter.clone(),
            bild: self.bildpfad(&e.bild),
            bildmitte: e.bildmitte,
            stand: e.stand.clone(),
            nur_spielleitung: e.nur_spielleitung,
            verschlossen: e.verschlossen,
            freigabe: e.freigabe.clone(),
            teils_geheim: e.teils_geheim,
            geaendert: e.geaendert,
            beginn: e.beginn.map(|d| self.jahr_im_kalender(&d, e.kalender.as_ref())),
            ende: e.ende.map(|d| self.jahr_im_kalender(&d, e.kalender.as_ref())),
            untereintraege: self.kinder.get(&e.kennung).map_or(0, Vec::len),
            tot: e.tot,
            zeithinweis: self.zeithinweis(e),
            zeichen: self.kachelzeichen(e),
        }
    }

    fn kachelzeichen(&self, e: &Eintrag) -> Option<Kachelzeichen> {
        let kat = self.aufbau.kategorie(&e.typ)?;
        kat.felder.iter().filter(|f| f.kennung == "status" || !f.zeichen.is_empty()).find_map(|f| {
            let (_, werte) = e.such.felder.iter().find(|(k, _)| *k == f.kennung)?;
            werte.iter().find_map(|w| f.zeichen_fuer(w).map(|z| Kachelzeichen { zeichen: z.to_string(), text: w.trim().to_string() }))
        })
    }

    fn bezug(&self, kennung: &Kennung) -> Option<Bezug> {
        self.verzeichnis.finde(kennung).map(|e| Bezug {
            kennung: e.kennung.als_str().to_string(),
            titel: e.titel.clone(),
            nur_spielleitung: e.nur_spielleitung,
        })
    }

    // ---------- Übersicht für die Seitenleiste ----------

    pub fn uebersicht(&self, einst: &Wikieinstellungen) -> Uebersicht {
        let mut je: HashMap<&str, (usize, HashMap<String, usize>)> = HashMap::new();
        for e in self.verzeichnis.eintraege() {
            let k = je.entry(e.typ.as_str()).or_default();
            k.0 += 1;
            *k.1.entry(e.unter.clone().unwrap_or_default()).or_default() += 1;
        }
        let mut kategorien = Vec::new();
        for kat in &self.aufbau.kategorien {
            let (anzahl, mut unter_zahlen) = je.remove(kat.kennung.as_str()).unwrap_or_default();
            let mut unter: Vec<Unterinfo> =
                kat.unter.iter().map(|u| Unterinfo { name: u.clone(), anzahl: unter_zahlen.remove(u).unwrap_or(0), symbol: kat.symbole.get(u).cloned() }).collect();
            // Unter-Kategorien, die nur in Artikeln vorkommen, kommen hinten dazu.
            let ohne = unter_zahlen.remove("").unwrap_or(0);
            let mut rest: Vec<_> = unter_zahlen.into_iter().collect();
            rest.sort_by(|a, b| vergleich(&a.0, &b.0));
            unter.extend(rest.into_iter().map(|(name, anzahl)| Unterinfo { name, anzahl, symbol: None }));
            // Spieler erfahren von einer Unter-Kategorie erst mit ihrem ersten
            // Artikel. Die Bäume hat jede Welt.
            if self.verzeichnis.ist_sicht() {
                unter.retain(|u| u.anzahl > 0 || [stammbaum::UNTER, historik::UNTER].contains(&u.name.as_str()));
                // Und von einer Kategorie ebenso.
                if anzahl == 0 && unter.is_empty() {
                    continue;
                }
            }
            kategorien.push(Kategorieinfo {
                kennung: kat.kennung.clone(),
                name: kat.name.clone(),
                anzahl,
                ohne_unter: ohne,
                ausgeblendet: einst.ausgeblendet.contains(&kat.kennung),
                unter,
                symbol: kat.symbol.clone(),
            });
        }
        let ohne_kategorie = je.values().map(|v| v.0).sum();
        let mut je_stand: HashMap<String, usize> = HashMap::new();
        for e in self.verzeichnis.eintraege() {
            *je_stand.entry(e.stand.clone().unwrap_or_default()).or_default() += 1;
        }
        let mut staende: Vec<Unterinfo> = self.aufbau.staende.iter().map(|s| Unterinfo { name: s.clone(), anzahl: je_stand.remove(s).unwrap_or(0), symbol: None }).collect();
        let mut rest: Vec<_> = je_stand.into_iter().filter(|(s, _)| !s.is_empty()).collect();
        rest.sort_by(|a, b| vergleich(&a.0, &b.0));
        staende.extend(rest.into_iter().map(|(name, anzahl)| Unterinfo { name, anzahl, symbol: None }));
        Uebersicht {
            kategorien,
            ohne_kategorie,
            gesamt: self.verzeichnis.anzahl(),
            staende,
            unlesbar: self.verzeichnis.unlesbar().len(),
            kalender: self.kalenderliste(),
            standardkalender: self.standardkalender(einst).map(|k| k.als_str().to_string()),
        }
    }

    /// Die Kalender, die Artikel in ihrer Zeitangabe nennen, der meistgenutzte zuerst.
    pub fn kalenderliste(&self) -> Vec<Bezug> {
        let mut zahl: HashMap<&Kennung, usize> = HashMap::new();
        for e in self.verzeichnis.eintraege() {
            if let Some(k) = &e.kalender {
                *zahl.entry(k).or_default() += 1;
            }
            if e.ist_kalender {
                zahl.entry(&e.kennung).or_default();
            }
        }
        let mut liste: Vec<(&Kennung, usize)> = zahl.into_iter().collect();
        liste.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        liste.into_iter().filter_map(|(k, _)| self.bezug(k)).collect()
    }

    /// Der gewählte Standardkalender, sonst der meistgenutzte.
    pub fn standardkalender(&self, einst: &Wikieinstellungen) -> Option<Kennung> {
        einst
            .standardkalender
            .as_deref()
            .and_then(|k| Kennung::parse(k).ok())
            .filter(|k| self.verzeichnis.finde(k).is_some())
            .or_else(|| self.kalenderliste().first().and_then(|b| Kennung::parse(&b.kennung).ok()))
    }

    /// Alle Artikel mit Bild, nach Kategorie im Aufbau und Titel, für das Bildausschnitt-Werkzeug.
    pub fn bilder(&self) -> Vec<Kurz> {
        let mut alle: Vec<&Eintrag> = self.verzeichnis.eintraege().filter(|e| e.bild.as_deref().is_some_and(|b| !b.trim().is_empty())).collect();
        alle.sort_by(|a, b| {
            let (ka, ua, _) = self.rang(a);
            let (kb, ub, _) = self.rang(b);
            (ka, ua).cmp(&(kb, ub)).then_with(|| vergleich(&a.titel, &b.titel))
        });
        alle.into_iter().map(|e| self.kurz(e)).collect()
    }

    // ---------- Listen ----------

    pub fn liste(&self, anfrage: &Listenanfrage) -> Liste {
        let passt = |e: &Eintrag| {
            e.typ == anfrage.kategorie
                && anfrage.unter.as_ref().is_none_or(|u| e.unter.as_deref().unwrap_or("") == u)
        };
        let basis: Vec<&Eintrag> = self.verzeichnis.eintraege().filter(|e| passt(e) && !self.faellt_weg(e)).collect();
        let (menge, filter) = self.filtere(&basis, &anfrage.kategorie, &anfrage.merkmale);
        let drin: HashSet<&Kennung> = menge.iter().map(|e| &e.kennung).collect();
        let mut kinder: HashMap<&Kennung, Vec<&Eintrag>> = HashMap::new();
        let mut oben = Vec::new();
        for e in &menge {
            match e.uebergeordnet.as_ref().map(|p| self.verzeichnis.echt(p)) {
                Some(p) if p != &e.kennung && drin.contains(p) => kinder.entry(p).or_default().push(e),
                _ => oben.push(*e),
            }
        }
        // Artikel in einem Ring von Oberartikeln wären sonst unerreichbar.
        // Je Ring kommt ein Artikel nach oben, der Rest hängt darunter.
        let mut erreicht: HashSet<&Kennung> = HashSet::new();
        let markiere = |start: &'a Eintrag, erreicht: &mut HashSet<&'a Kennung>| {
            let mut stapel = vec![start];
            while let Some(e) = stapel.pop() {
                if erreicht.insert(&e.kennung) {
                    stapel.extend(kinder.get(&e.kennung).into_iter().flatten().copied());
                }
            }
        };
        for e in oben.clone() {
            markiere(e, &mut erreicht);
        }
        for e in &menge {
            if !erreicht.contains(&e.kennung) {
                oben.push(e);
                markiere(e, &mut erreicht);
            }
        }
        self.sortiere(&mut oben, anfrage.sortierung);
        let gesamt = oben.len();
        let je_seite = anfrage.je_seite as usize;
        let seiten = if je_seite == 0 { 1 } else { gesamt.div_ceil(je_seite).max(1) };
        let seite = anfrage.seite.clamp(1, seiten as u32) as usize;
        let ausschnitt: Vec<&Eintrag> = if je_seite == 0 { oben } else { oben.into_iter().skip((seite - 1) * je_seite).take(je_seite).collect() };
        let mut besucht = HashSet::new();
        let kacheln = ausschnitt
            .into_iter()
            .map(|e| {
                let gehoert_zu = e.uebergeordnet.as_ref().map(|p| self.verzeichnis.echt(p)).filter(|p| !drin.contains(p) || !erreicht.contains(&e.kennung)).and_then(|p| self.bezug(p));
                self.kachel(e, &kinder, anfrage.sortierung, gehoert_zu, &mut besucht)
            })
            .collect();
        Liste { kacheln, gesamt, artikel: menge.len(), seite: seite as u32, seiten: seiten as u32, filter }
    }

    fn kachel(
        &self,
        e: &Eintrag,
        kinder: &HashMap<&Kennung, Vec<&Eintrag>>,
        sortierung: Sortierung,
        gehoert_zu: Option<Bezug>,
        besucht: &mut HashSet<Kennung>,
    ) -> Kachel {
        besucht.insert(e.kennung.clone());
        let mut eigene: Vec<&Eintrag> = kinder.get(&e.kennung).cloned().unwrap_or_default();
        eigene.retain(|k| !besucht.contains(&k.kennung));
        self.sortiere(&mut eigene, sortierung);
        let kinder = eigene.into_iter().map(|k| self.kachel(k, kinder, sortierung, None, besucht)).collect();
        Kachel { artikel: self.kurz(e), gehoert_zu, kinder }
    }

    /// Die direkten Untereinträge eines Artikels aus allen Kategorien, nach
    /// Kategorie im Aufbau und Titel geordnet. Tiefere Ebenen holt man je
    /// Untereintrag nach.
    pub fn kinder_von(&self, kennung: &Kennung) -> Vec<Kurz> {
        let mut kinder: Vec<&Eintrag> = self.kinder.get(kennung).cloned().unwrap_or_default();
        kinder.retain(|k| &k.kennung != kennung);
        kinder.sort_by(|a, b| {
            let (ka, ua, _) = self.rang(a);
            let (kb, ub, _) = self.rang(b);
            (ka, ua).cmp(&(kb, ub)).then_with(|| vergleich(&a.titel, &b.titel))
        });
        kinder.into_iter().map(|e| self.kurz(e)).collect()
    }

    /// Zuletzt geänderte Artikel, neueste zuerst. Höchstens 500 insgesamt.
    pub fn zuletzt(&self, ab: usize, anzahl: usize) -> Vec<Kurz> {
        let mut alle: Vec<&Eintrag> = self.verzeichnis.eintraege().collect();
        alle.sort_by(|a, b| b.geaendert.cmp(&a.geaendert).then_with(|| vergleich(&a.titel, &b.titel)));
        // Jeder Artikel nur einmal, mit seiner letzten Änderung.
        let mut gesehen = std::collections::HashSet::new();
        alle.retain(|e| gesehen.insert(&e.kennung));
        alle.into_iter().take(500).skip(ab).take(anzahl).map(|e| self.kurz(e)).collect()
    }

    /// Je Quelle ein zufälliger Artikel mit dem Anfang seines Textes.
    ///
    /// `anzahl` füllt danach auf (0.6.16): reihum aus denselben Quellen, jeder
    /// Artikel nur einmal, und nie mehr, als es gibt.
    pub fn zufall(&self, quellen: &[Zufallsquelle], anzahl: usize) -> Vec<Zufallskarte> {
        let quellen = &quellen[..quellen.len().min(5)];
        let mut da: HashSet<Kennung> = HashSet::new();
        let mut aus: Vec<Zufallskarte> = quellen.iter().filter_map(|q| self.zufallskarte(q, &mut da, false)).collect();
        while aus.len() < anzahl.min(40) {
            let runde: Vec<Zufallskarte> = quellen.iter().filter_map(|q| self.zufallskarte(q, &mut da, true)).filter(|k| k.artikel.is_some()).take(anzahl.min(40) - aus.len()).collect();
            if runde.is_empty() {
                break;
            }
            aus.extend(runde);
        }
        aus
    }

    /// Eine Karte aus einer Quelle, möglichst mit einem Artikel, den noch keine zeigt.
    fn zufallskarte(&self, q: &Zufallsquelle, da: &mut HashSet<Kennung>, nur_neue: bool) -> Option<Zufallskarte> {
        let mut kandidaten: Vec<&Eintrag> = self
            .verzeichnis
            .eintraege()
            .filter(|e| e.typ == q.kategorie && q.unter.as_ref().is_none_or(|u| e.unter.as_deref() == Some(u.as_str())))
            .collect();
        // Ein Platz ohne sichtbaren Artikel entfällt für Spieler ganz.
        if kandidaten.is_empty() && self.verzeichnis.ist_sicht() {
            return None;
        }
        kandidaten.sort_by(|a, b| a.kennung.cmp(&b.kennung));
        let name = self.aufbau.kategorie(&q.kategorie).map_or_else(|| q.kategorie.clone(), |k| k.name.clone());
        let quelle = match &q.unter {
            Some(u) => format!("{name} › {u}"),
            None => name,
        };
        if kandidaten.iter().any(|e| !da.contains(&e.kennung)) {
            kandidaten.retain(|e| !da.contains(&e.kennung));
        } else if nur_neue {
            // Alle stehen schon da: lieber keiner als derselbe noch einmal.
            kandidaten.clear();
        }
        let gewaehlt = (!kandidaten.is_empty()).then(|| kandidaten[zufallszahl() % kandidaten.len()]);
        da.extend(gewaehlt.map(|e| e.kennung.clone()));
        let anriss = gewaehlt.map(|e| self.anriss(&e.kennung)).unwrap_or_default();
        Some(Zufallskarte { quelle, frage: q.frage.clone(), artikel: gewaehlt.map(|e| self.kurz(e)), anriss })
    }

    /// Die ersten Textabsätze als HTML, für Karten und Vorschauen.
    fn anriss(&self, kennung: &Kennung) -> String {
        let Ok(a) = self.verzeichnis.lies(kennung) else {
            return String::new();
        };
        let ziel = |k: &str| self.ziel(k);
        let mut d = Darsteller::neu(&ziel);
        let mut aus = String::new();
        let mut zeichen = 0;
        // Ein Fließtext ist ein einziger Block; seine Leerzeilen teilen ihn hier.
        let teile: Vec<&str> = a.absaetze.iter().flat_map(|x| if a.kopf.fliesstext { x.text.split("\n\\\n").collect() } else { vec![x.text.as_str()] }).collect();
        for text in teile {
            let text = text.trim();
            if text.is_empty() || text.starts_with('#') || text.starts_with('|') || text.chars().all(|c| matches!(c, '-' | '*' | '_' | ' ')) {
                continue;
            }
            let (html, _) = d.absatz(text);
            aus.push_str(&html);
            zeichen += text.chars().count();
            if zeichen > 600 {
                break;
            }
        }
        aus
    }

    // ---------- Artikelansicht ----------

    pub fn ansicht(&self, kennung: &str, einst: &Wikieinstellungen) -> Ergebnis<Ansicht> {
        let kennung = Kennung::parse(kennung)?;
        let artikel = self.verzeichnis.lies(&kennung)?;
        Ok(self.ansicht_von(&artikel, einst))
    }

    /// Die Ansicht eines Artikels, der nicht aus seiner Datei kommen muss,
    /// etwa einer Fassung aus Kanka im Abgleich.
    pub fn ansicht_von(&self, artikel: &Artikel, einst: &Wikieinstellungen) -> Ansicht {
        let k = &artikel.kopf;
        let kategorie = self.aufbau.kategorie(&k.typ);

        // Pfad der Oberartikel, vom obersten zum direkten.
        let mut pfad = Vec::new();
        let mut gesehen = HashSet::from([k.id.clone()]);
        let mut naechster = k.uebergeordnet.clone();
        while let Some(p) = naechster {
            if !gesehen.insert(p.clone()) {
                break;
            }
            match self.verzeichnis.finde(&p) {
                Some(e) => {
                    pfad.push(Bezug { kennung: e.kennung.als_str().to_string(), titel: e.titel.clone(), nur_spielleitung: e.nur_spielleitung });
                    naechster = e.uebergeordnet.clone();
                }
                None => break,
            }
        }
        pfad.reverse();

        // Text, Inhaltsverzeichnis und geheime Abschnitte.
        let ziel = |k: &str| self.ziel(k);
        let mut d = Darsteller::neu(&ziel);
        let mut absaetze = Vec::new();
        let mut inhalt = Vec::new();
        // Der Kalender des Artikels gilt für seine Zeitangaben ohne eigenen.
        let kal = k.zeit.as_ref().and_then(|z| z.kalender.as_ref());
        let w = if k.zeitlos { None } else { self.weltzeit.as_ref() };
        let passt = |z: Option<&crate::zeit::Zeitraum>| w.is_none() || self.passt_zeit(z, kal);
        for a in &artikel.absaetze {
            let geheim = a.id.as_ref().and_then(|id| k.absaetze.get(id)).and_then(|x| x.sicht.as_ref()).is_some_and(|s| *s != Sicht::Alle);
            let beitrag = a.id.as_ref().and_then(|id| k.absaetze.get(id)).is_some_and(|x| x.beitrag);
            // Zeitfilter: ein Absatz, dessen Zeit nicht passt, fehlt oder steht blass da.
            let zeit = a.id.as_ref().and_then(|id| k.absaetze.get(id)).and_then(|x| x.zeit.as_ref());
            let ausser_zeit = !passt(zeit);
            if ausser_zeit && self.weglassen(false) {
                continue;
            }
            let ausser_zeit = ausser_zeit.then(|| zeit.map(|z| self.zeitraum_im_kalender(z)).unwrap_or_default());
            if listen::ist_liste(&a.text) {
                let (html, liste) = match listen::Abfrage::lies(&a.text) {
                    Ok(abfrage) => (String::new(), Some(self.lebende_liste(&abfrage))),
                    Err(f) => (format!("<p class=\"listenfehler\">Diese Liste ist nicht lesbar: {}</p>", darstellung::esc(&f.to_string())), None),
                };
                absaetze.push(Absatzanzeige { id: a.id.as_ref().map(|i| i.to_string()), html, nur_spielleitung: geheim, beitrag, ueberschrift: None, liste, ausser_zeit });
                continue;
            }
            let (html, ueberschrift) = d.absatz(&a.text);
            if html.is_empty() {
                continue;
            }
            let darin = std::mem::take(&mut d.darin);
            if let Some(u) = ueberschrift.clone() {
                inhalt.push(u);
            } else if k.fliesstext {
                inhalt.extend(darin);
            }
            let html = self.mit_bildpfaden(html);
            absaetze.push(Absatzanzeige { id: a.id.as_ref().map(|i| i.to_string()), html, nur_spielleitung: geheim, beitrag, ueberschrift, liste: None, ausser_zeit });
        }

        let zeit = k.zeit.as_ref().map_or_else(Vec::new, |z| {
            let (von, bis) = zeitwoerter(&k.typ);
            let mut zeilen = Vec::new();
            if let Some(v) = &z.von {
                zeilen.push(self.zeitzeile(von, v, z.kalender.as_ref(), einst));
            }
            if let Some(b) = &z.bis {
                zeilen.push(self.zeitzeile(bis, b, z.kalender.as_ref(), einst));
            }
            zeilen
        });
        let alter = self.alter(artikel, einst);
        let bild = self.bildpfad(&k.bild);

        Ansicht {
            kennung: k.id.als_str().to_string(),
            titel: k.titel.clone(),
            typ: k.typ.clone(),
            kategorie: kategorie.map(|c| c.name.clone()),
            unter: k.unter.clone(),
            stand: k.stand.clone(),
            nur_spielleitung: k.sicht != Sicht::Alle,
            verschlossen: k.sicht.nur_spielleiter(),
            freigabe: k.sicht.freigabe().filter(|f| !f.ist_leer()),
            bildmass: bild.as_ref().and_then(|b| bildmass(Path::new(b))),
            bild,
            bildmitte: verzeichnis::bildmitte(artikel),
            kopfbild: self.bildpfad(&k.kopfbild),
            tags: k.tags.clone(),
            schlagworte: k.schlagworte.clone(),
            namen: k.namen.clone(),
            frueher: k.frueher.iter().map(|f| f.kennung.als_str().to_string()).collect(),
            pfad,
            zeit,
            felder: self.felder(artikel),
            beziehungen: self.beziehungen(artikel),
            zeithinweis: if k.zeitlos { None } else { self.verzeichnis.finde(&k.id).and_then(|e| self.zeithinweis(e)) },
            zeitlos: k.zeitlos,
            absaetze,
            inhalt,
            untereintraege: self.untereintraege(&k.id),
            karten: self.karten(artikel),
            erwaehnungen: self.erwaehnungen(&k.id),
            mitglieder: (listen::MIT_MITGLIEDERN.contains(&k.typ.as_str()) && !k.mitglieder_verbergen).then(|| self.mitglieder(&k.id)),
            ist_stammbaum: k.stammbaum.is_some(),
            ist_historik: historik::ist_historikbaum(k),
            ist_kalender: self.verzeichnis.finde(&k.id).is_some_and(|e| e.ist_kalender),
            alter,
            stammbaeume: self.stammbaeume_zu(k.id.als_str()),
            erstellt: k.erstellt,
            geaendert: k.geaendert,
            inhalt_geaendert: k.inhalt_geaendert.unwrap_or(k.geaendert),
        }
    }

    /// Wer auf einen Artikel verweist. Zuerst die Artikel, auf die er selbst
    /// verweist; dann die, auf die im ganzen Wiki am meisten verwiesen wird,
    /// etwa das Kaiserreich; zuletzt nach Titel.
    pub fn erwaehnungen(&self, kennung: &Kennung) -> Vec<Erwaehnung> {
        let eigene: HashSet<&Kennung> = self.verzeichnis.finde(kennung).map(|e| e.verweise.iter().map(|v| &v.ziel).collect()).unwrap_or_default();
        let mut liste: Vec<(Erwaehnung, usize)> = self
            .verzeichnis
            .rueckverweise(kennung)
            .iter()
            .filter_map(|(von, geheim)| {
                let e = self.verzeichnis.finde(von)?;
                let erwaehnung = Erwaehnung {
                    kennung: e.kennung.als_str().to_string(),
                    titel: e.titel.clone(),
                    kategorie: self.aufbau.kategorie(&e.typ).map(|c| c.name.clone()),
                    unter: e.unter.clone(),
                    nur_spielleitung: e.nur_spielleitung || *geheim,
                    gegenseitig: eigene.contains(von),
                };
                Some((erwaehnung, self.verzeichnis.rueckverweise(von).len()))
            })
            .collect();
        liste.sort_by(|(a, na), (b, nb)| b.gegenseitig.cmp(&a.gegenseitig).then(nb.cmp(na)).then_with(|| vergleich(&a.titel, &b.titel)));
        liste.into_iter().map(|(e, _)| e).collect()
    }

    /// Ein Verweis auf einen Artikel, den es nicht gibt: Spieler sehen davon
    /// nichts, auch nicht, dass er fehlt. Freier Text im Feld ist keiner.
    pub(super) fn zielloser_verweis(&self, verweis: bool, text: &str, bezug: &Option<Bezug>) -> bool {
        self.verzeichnis.ist_sicht() && verweis && bezug.is_none() && Kennung::parse(text.trim()).is_ok()
    }

    fn felder(&self, artikel: &Artikel) -> Vec<Feldanzeige> {
        let k = &artikel.kopf;
        let kal = k.zeit.as_ref().and_then(|z| z.kalender.as_ref());
        let mit_filter = !k.zeitlos;
        let defs = self.aufbau.kategorie(&k.typ).map(|c| c.felder.as_slice()).unwrap_or(&[]);
        let mut schluessel: Vec<(&str, String, bool)> = defs.iter().map(|d| (d.kennung.as_str(), d.name.clone(), d.art == Feldart::Verweis)).collect();
        for s in k.felder.keys() {
            if !defs.iter().any(|d| &d.kennung == s) {
                schluessel.push((s.as_str(), gross(s), false));
            }
        }
        let mut aus = Vec::new();
        for (s, name, verweis) in schluessel {
            let Some(feld) = k.felder.get(s) else {
                continue;
            };
            let mut werte = Vec::new();
            let mut nimm = |wert: &Wert, rolle: Option<&String>, zeit: Option<String>, geheim: bool, ausser_zeit: bool, ehemalig: bool| {
                for text in wert_texte(wert) {
                    let bezug = if verweis { Kennung::parse(&text).ok().and_then(|kn| self.bezug(&kn)) } else { None };
                    if self.zielloser_verweis(verweis, &text, &bezug) {
                        continue;
                    }
                    werte.push(Feldwert {
                        text: bezug.as_ref().map_or_else(|| text.clone(), |b| b.titel.clone()),
                        fehlt: verweis && bezug.is_none() && !self.verzeichnis.ist_sicht(),
                        verweis: bezug,
                        rolle: rolle.cloned().filter(|r| !r.trim().is_empty()),
                        zeit: zeit.clone(),
                        nur_spielleitung: geheim,
                        tag: None,
                        ausser_zeit,
                        ehemalig,
                    });
                }
            };
            match feld {
                Feld::Einfach(w) => nimm(w, None, None, false, false, false),
                Feld::Angaben(liste) => {
                    for a in liste {
                        // Zeitfilter: ein Wert, dessen Zeit nicht passt, fehlt oder steht blass da.
                        let ausser_zeit = mit_filter && !self.passt_zeit(a.zeit.as_ref(), kal);
                        if ausser_zeit && self.weglassen(false) {
                            continue;
                        }
                        let zeit = a.zeit.as_ref().map(|z| self.zeitraum_im_kalender(z));
                        nimm(&a.wert, a.rolle.as_ref(), zeit, a.sicht.as_ref().is_some_and(|s| *s != Sicht::Alle), ausser_zeit, a.ehemalig);
                    }
                }
            }
            if !werte.is_empty() {
                aus.push(Feldanzeige { kennung: s.to_string(), name, werte });
            }
        }
        aus
    }

    /// Die eigenen Beziehungen und die, die andere Artikel zu diesem
    /// gespeichert haben (dann mit dem Gegenstück, etwa Kind statt Elternteil).
    fn beziehungen(&self, artikel: &Artikel) -> Vec<Beziehungsanzeige> {
        let name_der_art = |art: &str| self.aufbau.beziehungsarten.iter().find(|a| a.kennung == art).map_or_else(|| gross(art), |a| a.name.clone());
        let kal = artikel.kopf.zeit.as_ref().and_then(|z| z.kalender.as_ref());
        let mit_filter = !artikel.kopf.zeitlos;
        let anzeige = |art: &str, b: &crate::artikel::kopf::Beziehung, ziel: Bezug| Beziehungsanzeige {
            art: name_der_art(art),
            name: b.name.clone(),
            ziel,
            zeit: b.zeit.as_ref().map(|z| self.zeitraum_im_kalender(z)),
            nur_spielleitung: b.sicht.as_ref().is_some_and(|s| *s != Sicht::Alle),
            ausser_zeit: mit_filter && !self.passt_zeit(b.zeit.as_ref(), kal),
        };
        let mut aus: Vec<Beziehungsanzeige> = artikel.kopf.beziehungen.iter().filter_map(|b| Some(anzeige(&b.art, b, self.bezug(&b.ziel)?))).collect();
        for e in self.verzeichnis.eintraege().filter(|e| e.kennung != artikel.kopf.id) {
            for b in e.such.beziehungen.iter().filter(|b| b.ziel == artikel.kopf.id) {
                let art = self.aufbau.beziehungsarten.iter().find(|a| a.kennung == b.art).and_then(|a| a.gegenstueck.clone()).unwrap_or_else(|| b.art.clone());
                let Some(ziel) = self.bezug(&e.kennung) else { continue };
                if !aus.iter().any(|x| x.ziel.kennung == ziel.kennung && x.art == name_der_art(&art) && x.name == b.name) {
                    aus.push(anzeige(&art, b, ziel));
                }
            }
        }
        // Zeitfilter: Beziehungen, deren Zeit nicht passt, fehlen oder stehen blass da.
        aus.retain(|b| !(b.ausser_zeit && self.weglassen(false)));
        aus
    }

    /// Alle Untereinträge, gruppiert nach Kategorie und Unter-Kategorie in der
    /// Reihenfolge des Aufbaus, mit allen tieferen Ebenen.
    pub fn untereintraege(&self, kennung: &Kennung) -> Vec<Untergruppe> {
        let mut besucht = HashSet::from([kennung.clone()]);
        let direkte = self.kinder.get(kennung).cloned().unwrap_or_default();
        let mut gruppen: Vec<(usize, usize, String, Vec<Knoten>)> = Vec::new();
        let mut direkte = direkte;
        self.sortiere(&mut direkte, Sortierung::Name);
        for e in direkte {
            if besucht.contains(&e.kennung) {
                continue;
            }
            let knoten = self.knoten(e, &mut besucht);
            let (rang_k, rang_u, name) = self.rang(e);
            match gruppen.iter_mut().find(|g| g.2 == name) {
                Some(g) => g.3.push(knoten),
                None => gruppen.push((rang_k, rang_u, name, vec![knoten])),
            }
        }
        gruppen.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then_with(|| vergleich(&a.2, &b.2)));
        gruppen.into_iter().map(|(_, _, name, eintraege)| Untergruppe { name, eintraege }).collect()
    }

    fn knoten(&self, e: &Eintrag, besucht: &mut HashSet<Kennung>) -> Knoten {
        besucht.insert(e.kennung.clone());
        let mut kinder = self.kinder.get(&e.kennung).cloned().unwrap_or_default();
        kinder.retain(|k| !besucht.contains(&k.kennung));
        self.sortiere(&mut kinder, Sortierung::Name);
        let mut knoten = Vec::new();
        for k in kinder {
            // Ein Artikel, der schon weiter oben steht, kommt nicht doppelt vor.
            if !besucht.contains(&k.kennung) {
                knoten.push(self.knoten(k, besucht));
            }
        }
        let (_, _, gruppe) = self.rang(e);
        Knoten { artikel: self.kurz(e), gruppe, kinder: knoten }
    }

    /// Stelle von Kategorie und Unter-Kategorie im Aufbau, und ihr Name.
    fn rang(&self, e: &Eintrag) -> (usize, usize, String) {
        let pos = self.aufbau.kategorien.iter().position(|k| k.kennung == e.typ);
        let kat = pos.map(|p| &self.aufbau.kategorien[p]);
        let name = kat.map_or_else(|| gross(&e.typ), |k| k.name.clone());
        let unter_pos = match (kat, &e.unter) {
            (Some(k), Some(u)) => k.unter.iter().position(|x| x == u).unwrap_or(usize::MAX - 1),
            (_, None) => 0,
            _ => usize::MAX - 1,
        };
        let voll = match &e.unter {
            Some(u) => format!("{name} › {u}"),
            None => name,
        };
        (pos.unwrap_or(usize::MAX), unter_pos, voll)
    }

    /// Karten, die zu diesem Artikel gehören. Heute aus Kanka: eine Karte
    /// gehört zu dem Ort, den Kanka bei ihr nennt.
    pub(crate) fn karten(&self, artikel: &Artikel) -> Vec<Kartenbezug> {
        // In der App gewählte Karten gehen den Karten aus Kanka vor.
        if let Some(liste) = artikel.kopf.weitere.get(schreiben::KARTEN).and_then(|w| w.as_array()) {
            return liste
                .iter()
                .filter_map(|k| self.verzeichnis.finde_str(k.as_str()?))
                .map(|e| Kartenbezug {
                    kennung: e.kennung.als_str().to_string(),
                    titel: e.titel.clone(),
                    bild: self.bildpfad(&e.bild),
                    nur_spielleitung: e.nur_spielleitung,
                })
                .collect();
        }
        let eigen = self.verzeichnis.finde(&artikel.kopf.id).and_then(|e| e.kanka.clone());
        let Some((ordner, nummer)) = eigen else {
            return Vec::new();
        };
        if ordner != "locations" {
            return Vec::new();
        }
        let mut karten: Vec<&Eintrag> = self.verzeichnis.eintraege().filter(|e| e.karte_zu_ort == Some(nummer)).collect();
        self.sortiere(&mut karten, Sortierung::Name);
        karten
            .into_iter()
            .map(|e| Kartenbezug {
                kennung: e.kennung.als_str().to_string(),
                titel: e.titel.clone(),
                bild: self.bildpfad(&e.bild),
                nur_spielleitung: e.nur_spielleitung,
            })
            .collect()
    }

}

/// Setzt den Bildausschnitt eines Artikels (in Prozent) oder entfernt ihn.
pub fn setze_bildmitte(verzeichnis: &Verzeichnis, kennung: &str, mitte: Option<Bildmitte>) -> Ergebnis<()> {
    let kennung = Kennung::parse(kennung)?;
    let datei = verzeichnis.datei(&kennung).ok_or_else(|| Fehler::ArtikelFehlt(kennung.als_str().to_string()))?;
    let mut a = Artikel::lies_datei(&datei)?;
    verzeichnis::lege_bildmitte(&mut a.kopf, mitte);
    a.speichere_datei(&datei)
}

// ---------- Ergebnisse ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Unterinfo {
    pub name: String,
    pub anzahl: usize,
    /// Gewähltes Symbol, sonst das zum Namen passende.
    pub symbol: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kategorieinfo {
    pub kennung: String,
    pub name: String,
    pub anzahl: usize,
    /// Artikel ohne Unter-Kategorie.
    pub ohne_unter: usize,
    pub ausgeblendet: bool,
    pub unter: Vec<Unterinfo>,
    /// Gewähltes Symbol, sonst das zum Namen passende.
    pub symbol: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Uebersicht {
    pub kategorien: Vec<Kategorieinfo>,
    /// Artikel, deren Kategorie es im Aufbau nicht gibt.
    pub ohne_kategorie: usize,
    pub gesamt: usize,
    /// Die Stände mit der Zahl ihrer Artikel.
    pub staende: Vec<Unterinfo>,
    pub unlesbar: usize,
    /// Die Kalender, die Artikel nennen, der meistgenutzte zuerst.
    pub kalender: Vec<Bezug>,
    /// Der Kalender, dessen Name an Daten nicht eigens dasteht.
    pub standardkalender: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Listenanfrage {
    pub kategorie: String,
    #[serde(default)]
    pub unter: Option<String>,
    /// Die Filterleiste der Kategorie (0.4.2).
    #[serde(default)]
    pub merkmale: filter::Merkmale,
    #[serde(default)]
    pub sortierung: Sortierung,
    #[serde(default = "eins")]
    pub seite: u32,
    #[serde(default = "fuenfzehn")]
    pub je_seite: u32,
}

fn eins() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kachel {
    pub artikel: Kurz,
    /// Der Oberartikel, wenn er nicht in derselben Liste steht.
    pub gehoert_zu: Option<Bezug>,
    /// Untereinträge, die in derselben Liste stehen.
    pub kinder: Vec<Kachel>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Liste {
    pub kacheln: Vec<Kachel>,
    /// Kacheln der obersten Ebene über alle Seiten.
    pub gesamt: usize,
    /// Alle Artikel der Liste, auch eingeklappte.
    pub artikel: usize,
    pub seite: u32,
    pub seiten: u32,
    /// Was sich hier filtern lässt, mit Anzahlen.
    pub filter: filter::Listenfilter,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zufallskarte {
    /// „Kategorie › Unter-Kategorie“.
    pub quelle: String,
    /// Eigene Überschrift des Platzes, wenn gewählt.
    pub frage: Option<String>,
    pub artikel: Option<Kurz>,
    /// Anfang des Textes als HTML.
    pub anriss: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zeitzeile {
    /// „Geboren“, „Gestorben“, „Gegründet“ …
    pub art: String,
    pub text: String,
    pub kalender: Option<String>,
    /// „im Jahr des Drachen“: der Jahresrhythmus, der unter dem Namen steht.
    pub rhythmus: Option<String>,
    /// Dasselbe Datum in allen Kalendern, der eigene zuerst.
    pub umrechnung: Vec<crate::kalender::Umrechnung>,
    /// Die Monde, die an diesem Tag voll waren (nur bei genauen Daten).
    pub vollmonde: Vec<kalender::Mondzeichen>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Feldwert {
    pub text: String,
    pub verweis: Option<Bezug>,
    /// Ein Verweis, dessen Ziel es nicht gibt.
    pub fehlt: bool,
    pub rolle: Option<String>,
    pub zeit: Option<String>,
    pub nur_spielleitung: bool,
    /// Die Zeit des Werts passt nicht zum gewählten Weltjahr (dann blass).
    #[serde(default)]
    pub ausser_zeit: bool,
    /// Eine Mitgliedschaft, die vorbei ist (0.4.8).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ehemalig: bool,
    /// Der Tag in der Welt, nach dem eine Liste diesen Wert ordnet (B-30):
    /// bei einem Datumsfeld das Datum, sonst der Beginn der Zeit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Feldanzeige {
    pub kennung: String,
    pub name: String,
    pub werte: Vec<Feldwert>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Beziehungsanzeige {
    pub art: String,
    pub name: Option<String>,
    pub ziel: Bezug,
    pub zeit: Option<String>,
    pub nur_spielleitung: bool,
    /// Die Zeit der Beziehung passt nicht zum gewählten Weltjahr (dann blass).
    pub ausser_zeit: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Absatzanzeige {
    pub id: Option<String>,
    pub html: String,
    pub nur_spielleitung: bool,
    /// Hier beginnt ein Beitrag, der sich einklappen lässt.
    pub beitrag: bool,
    pub ueberschrift: Option<Ueberschrift>,
    /// Der Absatz ist eine lebende Liste.
    pub liste: Option<listen::Listenergebnis>,
    /// Die Zeit des Absatzes passt nicht zum gewählten Weltjahr; er steht
    /// blass da, mit dieser Zeitangabe.
    pub ausser_zeit: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Knoten {
    pub artikel: Kurz,
    /// „Kategorie › Unter-Kategorie“ dieses Eintrags.
    pub gruppe: String,
    pub kinder: Vec<Knoten>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Untergruppe {
    pub name: String,
    pub eintraege: Vec<Knoten>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kartenbezug {
    pub kennung: String,
    pub titel: String,
    pub bild: Option<String>,
    pub nur_spielleitung: bool,
}

/// Ein Artikel, der auf den gezeigten verweist.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Erwaehnung {
    pub kennung: String,
    pub titel: String,
    pub kategorie: Option<String>,
    pub unter: Option<String>,
    /// Der ganze Artikel oder jede Stelle mit dem Verweis ist nur für die Spielleitung.
    pub nur_spielleitung: bool,
    /// Der gezeigte Artikel verweist auch selbst auf diesen.
    pub gegenseitig: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ansicht {
    pub kennung: String,
    pub titel: String,
    pub typ: String,
    pub kategorie: Option<String>,
    pub unter: Option<String>,
    pub stand: Option<String>,
    pub nur_spielleitung: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub verschlossen: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freigabe: Option<crate::sicht::Freigabe>,
    pub bild: Option<String>,
    /// Breite und Höhe des Bildes. Fehlt, wenn es sich nicht lesen lässt.
    pub bildmass: Option<Bildmass>,
    pub bildmitte: Option<Bildmitte>,
    pub kopfbild: Option<String>,
    pub tags: Vec<String>,
    pub schlagworte: Vec<String>,
    /// Weitere Namen des Artikels.
    pub namen: Vec<String>,
    /// Kennungen von Artikeln, die in diesem aufgegangen sind.
    pub frueher: Vec<String>,
    /// Oberartikel vom obersten bis zum direkten.
    pub pfad: Vec<Bezug>,
    pub zeit: Vec<Zeitzeile>,
    pub felder: Vec<Feldanzeige>,
    pub beziehungen: Vec<Beziehungsanzeige>,
    /// Gibt es den Artikel im gewählten Weltjahr nicht: „gegründet 1260 n.d.g.K“.
    pub zeithinweis: Option<String>,
    /// Gilt in jedem Weltjahr.
    pub zeitlos: bool,
    pub absaetze: Vec<Absatzanzeige>,
    pub inhalt: Vec<Ueberschrift>,
    pub untereintraege: Vec<Untergruppe>,
    pub karten: Vec<Kartenbezug>,
    /// Alle Artikel, die im Text auf diesen verweisen, wichtigste zuerst.
    pub erwaehnungen: Vec<Erwaehnung>,
    /// Familien und Organisationen: wer über ein Feld dazugehört. Fehlt,
    /// wenn die Kategorie keine Mitglieder zeigt oder sie ausgeblendet sind.
    pub mitglieder: Option<Vec<listen::Mitglied>>,
    /// Ist selbst ein Stammbaum.
    pub ist_stammbaum: bool,
    /// Ist selbst ein Historikbaum.
    pub ist_historik: bool,
    /// Ist selbst ein Kalender.
    pub ist_kalender: bool,
    /// Bei Lebewesen: Alter heute oder beim Tod.
    pub alter: Option<kalender::Alter>,
    /// Stammbäume, in denen der Artikel steht oder deren Familie er ist.
    pub stammbaeume: Vec<Bezug>,
    pub erstellt: Timestamp,
    pub geaendert: Timestamp,
    /// Die letzte Änderung am Inhalt, ohne bloße Verwaltung. Spieler bekommen
    /// sie vom Archiv so, dass Geheimes sie nicht verschiebt.
    pub inhalt_geaendert: Timestamp,
}

// ---------- Hilfen ----------

/// Vergleich für Namen: ohne Groß- und Kleinschreibung, Umlaute wie ihre Grundbuchstaben.
pub fn vergleich(a: &str, b: &str) -> Ordering {
    sortierform(a).cmp(&sortierform(b)).then_with(|| a.cmp(b))
}

fn sortierform(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'ä' | 'á' | 'à' | 'â' => 'a',
            'ö' | 'ó' | 'ò' | 'ô' => 'o',
            'ü' | 'ú' | 'ù' | 'û' => 'u',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ß' => 's',
            c => c,
        })
        .collect()
}

impl Wiki<'_> {
    fn sortiere(&self, liste: &mut [&Eintrag], s: Sortierung) {
        match s {
            Sortierung::Name => liste.sort_by(|a, b| vergleich(&a.titel, &b.titel)),
            Sortierung::NameAbsteigend => liste.sort_by(|a, b| vergleich(&b.titel, &a.titel)),
            Sortierung::Geaendert => liste.sort_by(|a, b| b.geaendert.cmp(&a.geaendert).then_with(|| vergleich(&a.titel, &b.titel))),
            // Nach dem Tag in der Welt, über Kalender und Epochen hinweg (B-30).
            // Was sich keinem Tag zuordnen lässt, folgt nach Jahreszahl; ohne
            // Datum ans Ende.
            Sortierung::Beginn => {
                let tag: HashMap<&Kennung, Option<i64>> = liste.iter().map(|e| (&e.kennung, e.beginn.and_then(|d| self.tag_von(&d, e.kalender.as_ref())))).collect();
                liste.sort_by(|a, b| match (&a.beginn, &b.beginn) {
                    (Some(x), Some(y)) => match (tag[&a.kennung], tag[&b.kennung]) {
                        (Some(ta), Some(tb)) => ta.cmp(&tb),
                        (Some(_), None) => Ordering::Less,
                        (None, Some(_)) => Ordering::Greater,
                        (None, None) => x.cmp(y),
                    }
                    .then_with(|| vergleich(&a.titel, &b.titel)),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => vergleich(&a.titel, &b.titel),
                })
            }
        }
    }
}

pub(crate) fn zufallszahl() -> usize {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("Das Betriebssystem liefert keine Zufallszahlen");
    u64::from_le_bytes(b) as usize
}

fn gross(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect::<String>().replace(['_', '-'], " "))
}

pub(crate) fn wert_texte(w: &Wert) -> Vec<String> {
    match w {
        Wert::Leer => Vec::new(),
        Wert::Wahr(b) => vec![if *b { "ja" } else { "nein" }.into()],
        Wert::Ganzzahl(z) => vec![z.to_string()],
        Wert::Zahl(z) => vec![z.to_string().replace('.', ",")],
        Wert::Text(t) => {
            let t = t.trim();
            if t.is_empty() { Vec::new() } else { vec![t.to_string()] }
        }
        Wert::Liste(l) => l.iter().map(|t| t.trim()).filter(|t| !t.is_empty()).map(str::to_string).collect(),
    }
}

/// Wie Beginn und Ende je Kategorie heißen.
pub(super) fn zeitwoerter(typ: &str) -> (&'static str, &'static str) {
    match typ {
        "lebewesen" => ("Geboren", "Gestorben"),
        "organisationen" | "familien" => ("Gegründet", "Aufgelöst"),
        "welt" | "voelker" => ("Entstanden", "Untergegangen"),
        "ereignisse" => ("Beginn", "Ende"),
        _ => ("Von", "Bis"),
    }
}

/// „1252 n.d.g.K“ oder „200 v.d.g.K“. Ein Jahr 0 gibt es nicht.
pub fn jahr_in_worten(jahr: i32) -> String {
    if jahr < 0 { format!("{} v.d.g.K", jahr.unsigned_abs()) } else { format!("{} n.d.g.K", jahr.max(1)) }
}

/// „1. Demes 1202 n.d.g.K“, „Demes 1202 n.d.g.K“ oder „1202 n.d.g.K“.
fn datum_in_worten(d: &Weltdatum) -> String {
    let jahr = jahr_in_worten(d.jahr);
    let monat = d.monat.map(|m| format!("Monat {m}"));
    match (d.tag, monat) {
        (Some(t), Some(m)) => format!("{t}. {m} {jahr}"),
        (None, Some(m)) => format!("{m} {jahr}"),
        _ => jahr,
    }
}

