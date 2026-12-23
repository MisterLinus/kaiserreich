//! Wiki-Statistiken (Phase 3, Schritt 13): Zahlen über einen Arbeitsbereich,
//! so wie ein Betrachter ihn sieht.
//!
//! Alles wird aus dem Verzeichnis errechnet, das ohnehin im Speicher liegt;
//! es wird keine Datei gelesen. Die Spieler-Sicht bekommt das Verzeichnis
//! ihres Betrachters (siehe [`Verzeichnis::fuer`](super::verzeichnis::Verzeichnis::fuer))
//! und dazu nur die Kacheln, die nichts über Geheimes verraten (E-130):
//! keine Bearbeitungsstände, keine verwaisten Artikel, keine Verweise ohne
//! Ziel, keine Geheimnisstufen und nichts zur Arbeit am Wiki.
//!
//! Erst einmal je Arbeitsbereich. Eine Gesamtansicht über alle Bereiche
//! entsteht später, indem sie die Statistiken der Bereiche zusammenzählt
//! ([`Statistik::dazu`]).

use std::collections::{BTreeMap, HashMap, HashSet};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::verzeichnis::Eintrag;
use super::{Wiki, vergleich};
use crate::kennung::Kennung;

/// So viele Artikel nennt eine Rangliste (längste, meistverlinkt, zuletzt).
pub const RANGLISTE: usize = 10;

/// Ein Artikel in einer Rangliste, mit seiner Zahl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Platz {
    pub kennung: String,
    pub titel: String,
    pub typ: String,
    pub zahl: u64,
}

/// Eine benannte Zahl: eine Unter-Kategorie, ein Stand, ein Zeitabschnitt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Posten {
    pub name: String,
    pub anzahl: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kategoriezahl {
    pub kennung: String,
    pub name: String,
    pub anzahl: usize,
    pub woerter: u64,
    pub unter: Vec<Posten>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lebewesenzahl {
    pub lebendig: usize,
    pub tot: usize,
    pub unbekannt: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zeitzahl {
    /// Mit Beginn oder Ende in der Welt.
    pub mit: usize,
    /// Gilt in jedem Weltjahr.
    pub zeitlos: usize,
    pub ohne: usize,
    /// Artikel je Zeitabschnitt nach ihrem Beginn, im Standardkalender.
    pub abschnitte: Vec<Posten>,
    /// Beginn in einem anderen Kalender oder einer Epoche; zählen bei den Abschnitten nicht mit.
    pub anderer_kalender: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Geheimzahl {
    pub offen: usize,
    /// Offen, aber mit geheimen Abschnitten oder Angaben.
    pub teils_geheim: usize,
    /// Einzelnen Spielern oder Gruppen freigegeben.
    pub einzeln: usize,
    pub nur_spielleitung: usize,
}

/// Eine Woche der echten Welt (Montag als Beginn) mit neuen und geänderten Artikeln.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Woche {
    /// Montag der Woche, etwa „2026-12-14“.
    pub beginn: String,
    pub neu: usize,
    /// Zuletzt in dieser Woche geändert (ohne die neuen).
    pub geaendert: usize,
}

/// Wie viele Artikel es zu einem Zeitpunkt gab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verlaufspunkt {
    /// Monat, etwa „2026-12“.
    pub monat: String,
    pub anzahl: usize,
}

/// Was nur die Spielleitung sieht.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Werkstatt {
    pub staende: Vec<Posten>,
    pub ohne_stand: usize,
    pub verwaist: usize,
    /// Verweise auf Artikel, die es nicht (mehr) gibt.
    pub verweise_ohne_ziel: usize,
    /// Artikel mit mindestens einem solchen Verweis.
    pub mit_toten_verweisen: usize,
    pub geheim: Geheimzahl,
    pub wochen: Vec<Woche>,
    pub verlauf: Vec<Verlaufspunkt>,
}

/// Die Statistik eines Arbeitsbereichs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Statistik {
    pub artikel: usize,
    pub kategorien: Vec<Kategoriezahl>,
    /// Artikel einer Kategorie, die der Aufbau nicht kennt.
    pub ohne_kategorie: usize,
    pub woerter: u64,
    pub laengste: Vec<Platz>,
    pub mit_bild: usize,
    pub lebewesen: Lebewesenzahl,
    pub meistverlinkt: Vec<Platz>,
    /// Alle Verlinkungen zusammen: je Artikel, wie viele andere auf ihn
    /// verweisen (0.4.1, für „im Schnitt … je Artikel“).
    #[serde(default)]
    pub verlinkungen: u64,
    pub ohne_eigene_verweise: usize,
    pub zeit: Zeitzahl,
    pub zuletzt: Vec<Platz>,
    /// Nur für die Spielleitung, sonst leer.
    pub werkstatt: Option<Werkstatt>,
}

/// Die Listen hinter einer Zahl, für den Klick auf eine Kachel.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "art", rename_all = "kebab-case")]
pub enum Auswahl {
    Verwaist,
    OhneEigeneVerweise,
    MitTotenVerweisen,
    Lebendig,
    Tot,
    Unbekannt,
    MitZeit,
    Zeitlos,
    OhneZeit,
    OhneStand,
    Stand { name: String },
    Offen,
    TeilsGeheim,
    Einzeln,
    NurSpielleitung,
    Abschnitt { name: String },
}

impl Auswahl {
    /// Was die Spieler-Sicht nicht abfragen darf (E-130).
    pub fn nur_werkstatt(&self) -> bool {
        matches!(
            self,
            Auswahl::Verwaist | Auswahl::MitTotenVerweisen | Auswahl::OhneStand | Auswahl::Stand { .. } | Auswahl::Offen | Auswahl::TeilsGeheim | Auswahl::Einzeln | Auswahl::NurSpielleitung
        )
    }
}

/// Montag der Woche eines Zeitpunkts, nach der Uhr dieses Geräts.
fn wochenbeginn(t: Timestamp) -> String {
    let tag = t.to_zoned_datetime(jiff::tz::TimeZone::system()).date();
    let zurueck = tag.weekday().to_monday_zero_offset();
    tag.checked_sub(jiff::Span::new().days(i64::from(zurueck))).unwrap_or(tag).strftime("%Y-%m-%d").to_string()
}

fn monat(t: Timestamp) -> String {
    t.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%Y-%m").to_string()
}

/// Ein Kanka-Zeitstempel vor 2000 gilt als „nicht bekannt“ (frühe Importe setzten 1970).
fn bekannt(t: Timestamp) -> bool {
    t.as_second() > 946_684_800
}

impl Wiki<'_> {
    fn ist_unbekannt(e: &Eintrag) -> bool {
        e.typ == "lebewesen" && !e.tot && !e.lebendig
    }

    /// Zeitabschnitte: Jahrzehnte, wenn die Spanne höchstens 300 Jahre umfasst, sonst Jahrhunderte.
    fn zeitabschnitt(&self, standard: Option<&Kennung>, e: &Eintrag, breite: i32) -> Option<String> {
        let d = e.beginn.or(e.ende)?;
        if d.epoche.is_some() || e.kalender.as_ref().is_some_and(|k| Some(k) != standard) {
            return None;
        }
        let von = d.jahr.div_euclid(breite) * breite;
        Some(self.abschnittsname(von, breite))
    }

    fn abschnittsname(&self, von: i32, breite: i32) -> String {
        let bis = von + breite - 1;
        if von < 0 && bis < 0 {
            format!("{}–{} v.d.g.K", von.unsigned_abs(), bis.unsigned_abs())
        } else if von < 0 {
            format!("{} v.d.g.K – {} n.d.g.K", von.unsigned_abs(), bis)
        } else {
            format!("{}–{} n.d.g.K", von, bis)
        }
    }

    fn abschnittsbreite(&self, standard: Option<&Kennung>) -> i32 {
        let jahre: Vec<i32> = self
            .verzeichnis
            .eintraege()
            .filter_map(|e| {
                let d = e.beginn.or(e.ende)?;
                (d.epoche.is_none() && e.kalender.as_ref().is_none_or(|k| Some(k) == standard)).then_some(d.jahr)
            })
            .collect();
        match (jahre.iter().min(), jahre.iter().max()) {
            (Some(a), Some(b)) if b - a > 300 => 100,
            _ => 10,
        }
    }

    fn platz(&self, e: &Eintrag, zahl: u64) -> Platz {
        Platz { kennung: e.kennung.als_str().to_string(), titel: e.titel.clone(), typ: e.typ.clone(), zahl }
    }

    /// Die Verweise eines Artikels, deren Ziel es nicht gibt.
    fn tote_verweise(&self, e: &Eintrag) -> usize {
        e.verweise.iter().filter(|v| self.verzeichnis.finde(&v.ziel).is_none()).count()
    }

    /// Wie oft auf den Artikel verwiesen wird, von anderen Artikeln.
    fn verlinkt(&self, e: &Eintrag) -> usize {
        self.verzeichnis.rueckverweise(&e.kennung).iter().filter(|(von, _)| von != &e.kennung).map(|(von, _)| von).collect::<HashSet<_>>().len()
    }

    /// Verwaist: Kein anderer Artikel verweist im Text darauf, und er hängt
    /// unter keinem Ober-Artikel. Kalender zählen nicht, die werden nicht verlinkt.
    fn ist_verwaist(&self, e: &Eintrag) -> bool {
        !e.ist_kalender && self.verlinkt(e) == 0 && e.uebergeordnet.as_ref().is_none_or(|u| self.verzeichnis.finde(u).is_none())
    }

    /// Die Statistik dieses Arbeitsbereichs. `werkstatt` nur für die Spielleitung.
    pub fn statistik(&self, werkstatt: bool, standardkalender: Option<&Kennung>) -> Statistik {
        let alle: Vec<&Eintrag> = {
            let mut gesehen = HashSet::new();
            self.verzeichnis.eintraege().filter(|e| gesehen.insert(&e.kennung)).collect()
        };
        let mut s = Statistik { artikel: alle.len(), ..Default::default() };

        // Kategorien in der Reihenfolge des Aufbaus.
        let mut je: HashMap<&str, (usize, u64, HashMap<String, usize>)> = HashMap::new();
        for e in &alle {
            let k = je.entry(e.typ.as_str()).or_default();
            k.0 += 1;
            k.1 += u64::from(e.woerter);
            *k.2.entry(e.unter.clone().unwrap_or_default()).or_default() += 1;
        }
        for kat in &self.aufbau.kategorien {
            let (anzahl, woerter, mut zahlen) = je.remove(kat.kennung.as_str()).unwrap_or_default();
            let mut unter: Vec<Posten> = kat.unter.iter().map(|u| Posten { name: u.clone(), anzahl: zahlen.remove(u).unwrap_or(0) }).collect();
            let ohne = zahlen.remove("").unwrap_or(0);
            let mut rest: Vec<Posten> = zahlen.into_iter().map(|(name, anzahl)| Posten { name, anzahl }).collect();
            rest.sort_by(|a, b| vergleich(&a.name, &b.name));
            unter.extend(rest);
            // Spieler sehen nur Kategorien und Unter-Kategorien, in denen etwas für sie steht.
            if self.verzeichnis.ist_sicht() {
                if anzahl == 0 {
                    continue;
                }
                unter.retain(|p| p.anzahl > 0);
            }
            if ohne > 0 {
                unter.push(Posten { name: String::new(), anzahl: ohne });
            }
            s.kategorien.push(Kategoriezahl { kennung: kat.kennung.clone(), name: kat.name.clone(), anzahl, woerter, unter });
        }
        s.ohne_kategorie = je.values().map(|v| v.0).sum();

        // Wörter und die längsten Artikel.
        s.woerter = alle.iter().map(|e| u64::from(e.woerter)).sum();
        let mut nach_laenge = alle.clone();
        nach_laenge.sort_by(|a, b| b.woerter.cmp(&a.woerter).then_with(|| vergleich(&a.titel, &b.titel)));
        s.laengste = nach_laenge.iter().filter(|e| e.woerter > 0).take(RANGLISTE).map(|e| self.platz(e, u64::from(e.woerter))).collect();
        s.mit_bild = alle.iter().filter(|e| e.bild.as_deref().is_some_and(|b| !b.trim().is_empty())).count();

        for e in alle.iter().filter(|e| e.typ == "lebewesen") {
            if e.tot {
                s.lebewesen.tot += 1;
            } else if e.lebendig {
                s.lebewesen.lebendig += 1;
            } else {
                s.lebewesen.unbekannt += 1;
            }
        }

        // Das Netz der Verweise.
        let mut verlinkt: Vec<(&Eintrag, usize)> = alle.iter().map(|e| (*e, self.verlinkt(e))).filter(|(_, n)| *n > 0).collect();
        s.verlinkungen = verlinkt.iter().map(|(_, n)| *n as u64).sum();
        verlinkt.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| vergleich(&a.0.titel, &b.0.titel)));
        s.meistverlinkt = verlinkt.iter().take(RANGLISTE).map(|(e, n)| self.platz(e, *n as u64)).collect();
        s.ohne_eigene_verweise = alle.iter().filter(|e| e.verweise.is_empty() && !e.ist_kalender).count();

        // Zeit in der Welt.
        let breite = self.abschnittsbreite(standardkalender);
        let mut abschnitte: BTreeMap<i32, usize> = BTreeMap::new();
        for e in &alle {
            if e.zeitlos {
                s.zeit.zeitlos += 1;
            } else if e.beginn.is_some() || e.ende.is_some() {
                s.zeit.mit += 1;
                match self.zeitabschnitt(standardkalender, e, breite) {
                    Some(_) => {
                        let d = e.beginn.or(e.ende).expect("mit Zeit");
                        *abschnitte.entry(d.jahr.div_euclid(breite) * breite).or_default() += 1;
                    }
                    None => s.zeit.anderer_kalender += 1,
                }
            } else {
                s.zeit.ohne += 1;
            }
        }
        s.zeit.abschnitte = abschnitte.into_iter().map(|(von, anzahl)| Posten { name: self.abschnittsname(von, breite), anzahl }).collect();

        let mut neueste = alle.clone();
        neueste.sort_by(|a, b| b.geaendert.cmp(&a.geaendert).then_with(|| vergleich(&a.titel, &b.titel)));
        s.zuletzt = neueste.iter().take(RANGLISTE).map(|e| self.platz(e, e.geaendert.as_second().max(0) as u64)).collect();

        if werkstatt {
            s.werkstatt = Some(self.werkstatt(&alle));
        }
        s
    }

    fn werkstatt(&self, alle: &[&Eintrag]) -> Werkstatt {
        let mut w = Werkstatt::default();
        let mut je_stand: HashMap<String, usize> = HashMap::new();
        for e in alle {
            match e.stand.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                Some(st) => *je_stand.entry(st.to_string()).or_default() += 1,
                None => w.ohne_stand += 1,
            }
        }
        w.staende = self.aufbau.staende.iter().map(|st| Posten { name: st.clone(), anzahl: je_stand.remove(st).unwrap_or(0) }).collect();
        let mut rest: Vec<Posten> = je_stand.into_iter().map(|(name, anzahl)| Posten { name, anzahl }).collect();
        rest.sort_by(|a, b| vergleich(&a.name, &b.name));
        w.staende.extend(rest);

        w.verwaist = alle.iter().filter(|e| self.ist_verwaist(e)).count();
        for e in alle {
            let tot = self.tote_verweise(e);
            w.verweise_ohne_ziel += tot;
            if tot > 0 {
                w.mit_toten_verweisen += 1;
            }
            if e.nur_spielleitung && e.auswahl {
                w.geheim.einzeln += 1;
            } else if e.nur_spielleitung {
                w.geheim.nur_spielleitung += 1;
            } else if e.teils_geheim {
                w.geheim.teils_geheim += 1;
            } else {
                w.geheim.offen += 1;
            }
        }

        // Arbeit: neue und geänderte Artikel je Woche, die letzten zwölf Wochen mit Arbeit.
        let mut wochen: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for e in alle {
            if bekannt(e.erstellt) {
                wochen.entry(wochenbeginn(e.erstellt)).or_default().0 += 1;
            }
            if e.geaendert > e.erstellt && bekannt(e.geaendert) && wochenbeginn(e.geaendert) != wochenbeginn(e.erstellt) {
                wochen.entry(wochenbeginn(e.geaendert)).or_default().1 += 1;
            }
        }
        let n = wochen.len();
        w.wochen = wochen.into_iter().skip(n.saturating_sub(12)).map(|(beginn, (neu, geaendert))| Woche { beginn, neu, geaendert }).collect();

        // Verlauf der Artikelzahl je Monat, nach dem Anlegen. Was heute im
        // Papierkorb liegt, fehlt auch in der Vergangenheit.
        let mut je_monat: BTreeMap<String, usize> = BTreeMap::new();
        for e in alle.iter().filter(|e| bekannt(e.erstellt)) {
            *je_monat.entry(monat(e.erstellt)).or_default() += 1;
        }
        let unbekannt_alt = alle.iter().filter(|e| !bekannt(e.erstellt)).count();
        let mut summe = unbekannt_alt;
        w.verlauf = je_monat
            .into_iter()
            .map(|(monat, n)| {
                summe += n;
                Verlaufspunkt { monat, anzahl: summe }
            })
            .collect();
        w
    }

    /// Die Artikel hinter einer Zahl, nach Titel.
    pub fn statistik_liste(&self, auswahl: &Auswahl, standardkalender: Option<&Kennung>) -> Vec<super::Kurz> {
        let breite = self.abschnittsbreite(standardkalender);
        let passt = |e: &Eintrag| match auswahl {
            Auswahl::Verwaist => self.ist_verwaist(e),
            Auswahl::OhneEigeneVerweise => e.verweise.is_empty() && !e.ist_kalender,
            Auswahl::MitTotenVerweisen => self.tote_verweise(e) > 0,
            Auswahl::Lebendig => e.typ == "lebewesen" && e.lebendig && !e.tot,
            Auswahl::Tot => e.typ == "lebewesen" && e.tot,
            Auswahl::Unbekannt => Self::ist_unbekannt(e),
            Auswahl::MitZeit => !e.zeitlos && (e.beginn.is_some() || e.ende.is_some()),
            Auswahl::Zeitlos => e.zeitlos,
            Auswahl::OhneZeit => !e.zeitlos && e.beginn.is_none() && e.ende.is_none(),
            Auswahl::OhneStand => e.stand.as_deref().is_none_or(|s| s.trim().is_empty()),
            Auswahl::Stand { name } => e.stand.as_deref().map(str::trim) == Some(name.as_str()),
            Auswahl::Offen => !e.nur_spielleitung && !e.teils_geheim,
            Auswahl::TeilsGeheim => !e.nur_spielleitung && e.teils_geheim,
            Auswahl::Einzeln => e.nur_spielleitung && e.auswahl,
            Auswahl::NurSpielleitung => e.nur_spielleitung && !e.auswahl,
            Auswahl::Abschnitt { name } => !e.zeitlos && self.zeitabschnitt(standardkalender, e, breite).as_deref() == Some(name.as_str()),
        };
        let mut gesehen = HashSet::new();
        let mut menge: Vec<&Eintrag> = self.verzeichnis.eintraege().filter(|e| gesehen.insert(&e.kennung) && passt(e)).collect();
        menge.sort_by(|a, b| vergleich(&a.titel, &b.titel));
        menge.into_iter().map(|e| self.kurz(e)).collect()
    }
}

impl Statistik {
    /// Zählt eine zweite Statistik dazu, etwa für eine spätere Gesamtansicht
    /// über alle Arbeitsbereiche. Ranglisten werden neu gemischt.
    pub fn dazu(&mut self, andere: &Statistik) {
        self.artikel += andere.artikel;
        self.ohne_kategorie += andere.ohne_kategorie;
        self.woerter += andere.woerter;
        self.mit_bild += andere.mit_bild;
        self.ohne_eigene_verweise += andere.ohne_eigene_verweise;
        self.verlinkungen += andere.verlinkungen;
        self.lebewesen.lebendig += andere.lebewesen.lebendig;
        self.lebewesen.tot += andere.lebewesen.tot;
        self.lebewesen.unbekannt += andere.lebewesen.unbekannt;
        self.zeit.mit += andere.zeit.mit;
        self.zeit.zeitlos += andere.zeit.zeitlos;
        self.zeit.ohne += andere.zeit.ohne;
        self.zeit.anderer_kalender += andere.zeit.anderer_kalender;
        for k in &andere.kategorien {
            match self.kategorien.iter_mut().find(|x| x.name == k.name) {
                Some(x) => {
                    x.anzahl += k.anzahl;
                    x.woerter += k.woerter;
                }
                None => self.kategorien.push(k.clone()),
            }
        }
        let mische = |a: &mut Vec<Platz>, b: &[Platz]| {
            a.extend(b.iter().cloned());
            a.sort_by_key(|x| std::cmp::Reverse(x.zahl));
            a.truncate(RANGLISTE);
        };
        mische(&mut self.laengste, &andere.laengste);
        mische(&mut self.meistverlinkt, &andere.meistverlinkt);
        mische(&mut self.zuletzt, &andere.zuletzt);
    }

    /// Die Statistik als kurzer Markdown-Abschnitt, etwa für den Anfang
    /// eines KI-Exports (E-130).
    pub fn als_markdown(&self, bereich: &str) -> String {
        let mut t = format!("## Statistik: {bereich}\n\n");
        t.push_str(&format!("- Artikel: {}\n- Wörter: {}\n- Artikel mit Bild: {}\n", self.artikel, self.woerter, self.mit_bild));
        t.push_str("\n### Artikel je Kategorie\n\n");
        for k in self.kategorien.iter().filter(|k| k.anzahl > 0) {
            let unter: Vec<String> = k.unter.iter().filter(|u| u.anzahl > 0).map(|u| format!("{} {}", if u.name.is_empty() { "ohne Unter-Kategorie" } else { &u.name }, u.anzahl)).collect();
            t.push_str(&format!("- {}: {} ({})\n", k.name, k.anzahl, unter.join(", ")));
        }
        t.push_str(&format!(
            "\n### Lebewesen\n\n- lebendig: {}\n- tot: {}\n- unbekannt: {}\n",
            self.lebewesen.lebendig, self.lebewesen.tot, self.lebewesen.unbekannt
        ));
        if !self.meistverlinkt.is_empty() {
            t.push_str("\n### Meistverlinkt\n\n");
            for p in &self.meistverlinkt {
                t.push_str(&format!("- {} ({} Verlinkungen)\n", p.titel, p.zahl));
            }
            if self.artikel > 0 {
                t.push_str(&format!("\nIm Schnitt {} Verlinkungen je Artikel.\n", format!("{:.1}", self.verlinkungen as f64 / self.artikel as f64).replace('.', ",")));
            }
        }
        t.push_str(&format!(
            "\n### Zeit\n\n- mit Zeitangabe: {}\n- zeitlos: {}\n- ohne Zeitangabe: {}\n",
            self.zeit.mit, self.zeit.zeitlos, self.zeit.ohne
        ));
        for a in &self.zeit.abschnitte {
            t.push_str(&format!("  - {}: {}\n", a.name, a.anzahl));
        }
        if let Some(w) = &self.werkstatt {
            t.push_str("\n### Bearbeitungsstände\n\n");
            for s in w.staende.iter().filter(|s| s.anzahl > 0) {
                t.push_str(&format!("- {}: {}\n", s.name, s.anzahl));
            }
            if w.ohne_stand > 0 {
                t.push_str(&format!("- ohne Stand: {}\n", w.ohne_stand));
            }
            t.push_str(&format!(
                "\n### Netz\n\n- verwaiste Artikel: {}\n- Artikel ohne eigene Verweise: {}\n- Verweise ohne Ziel: {}\n",
                w.verwaist, self.ohne_eigene_verweise, w.verweise_ohne_ziel
            ));
            t.push_str(&format!(
                "\n### Geheimnisstufen\n\n- offen: {}\n- offen mit Geheimem darin: {}\n- einzeln freigegeben: {}\n- nur Spielleitung: {}\n",
                w.geheim.offen, w.geheim.teils_geheim, w.geheim.einzeln, w.geheim.nur_spielleitung
            ));
        }
        t
    }
}

#[cfg(test)]
#[path = "statistik_tests.rs"]
mod tests;
