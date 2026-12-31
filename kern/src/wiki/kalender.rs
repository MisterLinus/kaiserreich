//! Kalender im Wiki: welche Artikel Kalender sind, wie Daten erscheinen,
//! das Alter von Lebewesen und das Bearbeiten von Kalendern.

use serde::{Deserialize, Serialize};

use super::schreiben::{lege_an_mit, speichere_am_platz};
use super::{Bezug, Wiki, Wikieinstellungen, Zeitzeile, datum_in_worten, jahr_in_worten};
use crate::artikel::Artikel;
use crate::fehler::{Ergebnis, Fehler};
use crate::kalender::{Kalender, Kalenderregeln, Kalenderwerk, Mond, genauigkeit};
use crate::kennung::Kennung;
use crate::zeit::Weltdatum;

/// Ein Mond, wie er an einem Tag erscheint.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Mondzeichen {
    pub name: String,
    pub farbe: Option<String>,
    pub nur_spielleitung: bool,
    /// Das Bild des Mondes, als Pfad im Medienordner.
    pub bild: Option<String>,
}

impl Wiki<'_> {
    fn mondzeichen(&self, m: &Mond) -> Mondzeichen {
        Mondzeichen { name: m.name.clone(), farbe: m.farbe.clone(), nur_spielleitung: m.nur_spielleitung, bild: self.bildpfad(&m.bild) }
    }
}

/// Ein Ausschnitt eines Kalenders für die Jahres- und Monatsansicht.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kalenderblatt {
    pub kennung: String,
    pub name: String,
    pub wochentage: Vec<String>,
    /// Die Monde der Welt, für die Legende.
    pub monde: Vec<Mondzeichen>,
    pub jahre: Vec<Blattjahr>,
    /// Der heutige Tag der Welt als Tageszahl.
    pub heute: Option<i64>,
    /// Das Jahr der Gegenwart in diesem Kalender, durchgezählt.
    pub jahr_heute: Option<i64>,
    /// Das früheste Jahr, das der Kalender kennt (vorwärts zählende).
    pub erstes_jahr: Option<i64>,
    /// Bilder hinter der Jahres- und der Monatsansicht (eigene, sonst die des
    /// Standardkalenders), als Pfad im Medienordner.
    pub bild_jahr: Option<String>,
    pub bild_monat: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Blattjahr {
    /// Das Jahr durchgezählt (wie `ab` beim Abruf).
    pub jahr: i64,
    pub text: String,
    pub jahresname: Option<String>,
    pub rhythmen: Vec<String>,
    pub monate: Vec<Blattmonat>,
    /// Artikel, deren Datum nur dieses Jahr nennt.
    pub termine: Vec<Termin>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Blattmonat {
    pub nummer: u16,
    pub name: String,
    pub farbe: Option<String>,
    pub tage: u16,
    /// Erster Tag des Monats, den der Kalender kennt (in Tam Tam-0 etwa).
    pub ab_tag: u16,
    /// Tageszahl des 1. Tages.
    pub start: i64,
    /// Wochentag (ab 0) des 1. Tages.
    pub wochentag: usize,
    pub jahreszeiten: Vec<Blatteintrag>,
    pub vollmonde: Vec<Blattmond>,
    pub feste: Vec<Blatteintrag>,
    pub termine: Vec<Termin>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Blatteintrag {
    pub tag: u16,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Blattmond {
    pub tag: u16,
    /// Stelle in `Kalenderblatt::monde`.
    pub mond: usize,
}

/// Ein Artikel, dessen Beginn oder Ende in den Monat fällt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Termin {
    /// Fehlt, wenn das Datum nur den Monat nennt.
    pub tag: Option<u16>,
    pub kennung: String,
    pub titel: String,
    /// „Geboren“, „Gestorben“, „Beginn“ …
    pub art: String,
    pub nur_spielleitung: bool,
}

/// Höchstens so viele Jahre auf einmal.
const HOECHSTENS_JAHRE: i64 = 20;

/// Das Alter eines Lebewesens.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Alter {
    pub jahre: i64,
    /// Das Alter beim Tod statt heute.
    pub beim_tod: bool,
    /// Geburt oder Bezugstag sind nicht auf den Tag genau.
    pub ungefaehr: bool,
    /// Mit Zeitfilter: das Weltjahr, für das das Alter gilt („im Jahr 1227 n.d.g.K“).
    pub im_jahr: Option<String>,
}

/// Was die Seite „Kalender bearbeiten“ braucht.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kalenderbearbeitung {
    pub kennung: String,
    pub name: String,
    pub regeln: Kalenderregeln,
    /// Die übrigen Kalender, auf die sich der Beginn beziehen kann.
    pub andere: Vec<Bezug>,
    /// Wie viele Artikel Daten in diesem Kalender haben.
    pub nutzer: usize,
}

/// Ein Artikel, dessen Datum nach einer Änderung am Kalender nicht mehr passt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Betroffen {
    pub kennung: String,
    pub titel: String,
    pub grund: String,
}

/// Wann ein Fest wieder ist (0.5.8).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Festtermin {
    /// Das Jahr in Worten, wie der Kalender Jahre schreibt.
    pub jahr: Option<String>,
    pub laeuft: bool,
    /// Es war schon zum letzten Mal.
    pub vorbei: bool,
}

/// Ergebnis von „Kalender speichern“: gespeichert, oder die Artikel, deren
/// Daten dann nicht mehr passen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kalenderspeicherung {
    pub gespeichert: bool,
    pub betroffen: Vec<Betroffen>,
}

impl Wiki<'_> {
    /// Alle Kalender des Wikis.
    pub fn kalenderwerk(&self) -> &Kalenderwerk {
        self.kalenderwerk.get_or_init(|| {
            let mut liste = Vec::new();
            for e in self.verzeichnis.eintraege().filter(|e| e.ist_kalender) {
                let Ok(a) = self.verzeichnis.lies(&e.kennung) else { continue };
                if let Some(r) = Kalenderregeln::aus_kopf(&a.kopf.weitere, &a.kopf.herkunft) {
                    liste.push(Kalender::neu(Some(e.kennung.clone()), a.kopf.titel.clone(), r));
                }
            }
            liste.sort_by(|a, b| a.kennung.cmp(&b.kennung));
            Kalenderwerk::neu(liste)
        })
    }

    pub(super) fn standard(&self, einst: Option<&Wikieinstellungen>) -> Option<Kennung> {
        match einst {
            Some(e) => self.standardkalender(e),
            None => {
                let gewaehlt = Wikieinstellungen { standardkalender: self.gewaehlter_standard.clone(), ..Wikieinstellungen::default() };
                self.standardkalender(&gewaehlt)
            }
        }
    }

    /// Der Kalender mit der Kennung, sonst der Standardkalender.
    pub fn kalender_von(&self, kennung: Option<&Kennung>, einst: Option<&Wikieinstellungen>) -> Option<&Kalender> {
        let werk = self.kalenderwerk();
        match kennung {
            Some(k) => werk.finde(k),
            None => self.standard(einst).and_then(|k| werk.finde(&k)),
        }
    }

    /// Ein Jahr kurz in Worten, im Kalender des Artikels: „1252 n.d.g.K“,
    /// „425 3E“.
    ///
    /// Ohne eigenen Kalender gilt der Standardkalender (B-31), nie eine
    /// feste Schreibweise ohne Epoche.
    pub(super) fn jahr_im_kalender(&self, d: &Weltdatum, kalender: Option<&Kennung>) -> String {
        let jahr = Weltdatum::jahr(d.jahr).in_epoche(d.epoche);
        match self.kalender_von(kalender, None) {
            Some(k) => k.jahr_in_worten(&jahr),
            None => jahr_in_worten(d.jahr),
        }
    }

    /// Ein Datum in Worten, im Kalender (sonst im Standardkalender), mit
    /// Monatsnamen und Epoche: „3. Demes 788 n.d.g.K“, „22. Ova 425 3E“.
    pub(super) fn datum_im_kalender(&self, d: &Weltdatum, kalender: Option<&Kennung>) -> String {
        match self.kalender_von(kalender, None) {
            Some(k) if k.pruefe(d).is_ok() => k.in_worten(d),
            _ => datum_in_worten(d),
        }
    }

    /// Ein Zeitraum in Worten, wie die übrigen Daten (B-31): „seit 3. Demes
    /// 788 n.d.g.K“, „1202 n.d.g.K bis 1211 n.d.g.K“.
    pub(super) fn zeitraum_im_kalender(&self, z: &crate::zeit::Zeitraum) -> String {
        let k = z.kalender.as_ref();
        match (&z.von, &z.bis) {
            (Some(v), Some(b)) => format!("{} bis {}", self.datum_im_kalender(v, k), self.datum_im_kalender(b, k)),
            (Some(v), None) => format!("seit {}", self.datum_im_kalender(v, k)),
            (None, Some(b)) => format!("bis {}", self.datum_im_kalender(b, k)),
            (None, None) => String::new(),
        }
    }

    /// Der erste Tag, den ein Datum meint, als durchgezählte Tageszahl: so
    /// lassen sich Daten über Kalender und Epochen hinweg ordnen (B-30). Ein
    /// Datum nur mit Jahr steht am Anfang seines Jahres.
    pub(crate) fn tag_von(&self, d: &Weltdatum, kalender: Option<&Kennung>) -> Option<i64> {
        self.kalender_von(kalender, None)?.spanne(d).ok().map(|(a, _)| a)
    }

    /// Das Jahr eines Datums im Standardkalender: So lassen sich Jahre
    /// verschiedener Kalender vergleichen (0.6.24).
    pub(crate) fn standardjahr(&self, d: &Weltdatum, kalender: Option<&Kennung>) -> Option<i32> {
        let standard = self.standard(None);
        if kalender.is_none() || kalender == standard.as_ref() {
            return Some(d.jahr);
        }
        let tag = self.tag_von(d, kalender)?;
        Some(self.kalenderwerk().finde(&standard?)?.datum(tag)?.jahr)
    }

    /// Ein Jahr des Standardkalenders in Worten.
    pub fn standardjahr_in_worten(&self, jahr: i32) -> String {
        self.jahr_im_kalender(&Weltdatum::jahr(jahr), None)
    }

    /// Der heutige Tag der Welt als Tageszahl: aus den Einstellungen, sonst
    /// das aktuelle Datum des Standardkalenders aus Kanka.
    pub fn gegenwart(&self, einst: &Wikieinstellungen) -> Option<(Weltdatum, i64)> {
        let kennung = self.standard(Some(einst))?;
        let kal = self.kalenderwerk().finde(&kennung)?;
        let datum = einst.gegenwart.or_else(|| {
            let a = self.verzeichnis.lies(&kennung).ok()?;
            let text = a.kopf.herkunft.get("daten")?["date"].as_str()?.to_string();
            Weltdatum::parse(&text).ok().filter(|d| d.tag.is_some())
        })?;
        kal.tageszahl(&datum).ok().map(|t| (datum, t))
    }

    /// Die Gegenwart in Worten, im Standardkalender: „22. Mew 1252 n.d.g.K“.
    pub fn gegenwart_in_worten(&self, einst: &Wikieinstellungen) -> Option<String> {
        let (datum, _) = self.gegenwart(einst)?;
        let kennung = self.standard(Some(einst))?;
        Some(self.kalenderwerk().finde(&kennung)?.in_worten(&datum))
    }

    /// Prüft die Gegenwart der Einstellungen gegen den Standardkalender
    /// (B-28): Einen 45. Tag in einem Monat mit 41 Tagen nimmt die App nicht an.
    pub fn pruefe_gegenwart(&self, einst: &Wikieinstellungen) -> Ergebnis<()> {
        let Some(g) = einst.gegenwart else { return Ok(()) };
        if g.tag.is_none() {
            return Err(Fehler::Kalender("Die Gegenwart braucht einen vollen Tag, etwa 22.3.1252.".into()));
        }
        match self.kalender_von(None, Some(einst)) {
            Some(k) => k.pruefe(&g).map_err(|grund| Fehler::Kalender(format!("Diese Gegenwart gibt es im {} nicht: {grund}", k.name))),
            None => self.pruefe_datum(&g, None),
        }
    }

    /// Eine Zeile wie „Geboren 3. Demes 788 n.d.g.K“ mit allen Umrechnungen.
    pub(super) fn zeitzeile(&self, art: &str, d: &Weltdatum, kalender: Option<&Kennung>, einst: &Wikieinstellungen) -> Zeitzeile {
        let standard = self.standard(Some(einst));
        let eigener = self.kalender_von(kalender, Some(einst));
        let Some((eigen, spanne)) = eigener.and_then(|k| k.spanne(d).ok().map(|s| (k, s))) else {
            let name = kalender.and_then(|k| self.verzeichnis.finde(k)).filter(|_| kalender != standard.as_ref()).map(|e| e.titel.clone());
            return Zeitzeile { art: art.into(), text: datum_in_worten(d), kalender: name, rhythmus: None, umrechnung: Vec::new(), vollmonde: Vec::new() };
        };
        let genau = genauigkeit(d);
        let anzeige = einst.anzeigekalender.as_deref().and_then(|k| Kennung::parse(k).ok()).and_then(|k| self.kalenderwerk().finde(&k)).unwrap_or(eigen);
        let (text, jahr) = if anzeige.kennung == eigen.kennung {
            (eigen.in_worten(d), Some(eigen.jahr_von(d)))
        } else {
            let von = anzeige.datum(spanne.0);
            let jahr = von.zip(anzeige.datum(spanne.1)).filter(|(a, b)| anzeige.jahr_von(a) == anzeige.jahr_von(b)).map(|(a, _)| anzeige.jahr_von(&a));
            (anzeige.umrechnung(spanne, genau).text, jahr)
        };
        let mut umrechnung = vec![eigen.umrechnung(spanne, genau)];
        umrechnung.extend(self.kalenderwerk().kalender.iter().filter(|k| k.kennung != eigen.kennung).map(|k| k.umrechnung(spanne, genau)));
        Zeitzeile {
            art: art.into(),
            text,
            kalender: (anzeige.kennung != standard).then(|| anzeige.name.clone()),
            rhythmus: jahr.and_then(|j| anzeige.rhythmus_unter_namen(j)).map(|n| format!("im {n}")),
            umrechnung,
            vollmonde: if genau == 2 { self.kalenderwerk().vollmonde(spanne.0, true).into_iter().map(|m| self.mondzeichen(m)).collect() } else { Vec::new() },
        }
    }

    /// Das Alter eines Lebewesens: beim Tod, sonst heute.
    pub(super) fn alter(&self, artikel: &Artikel, einst: &Wikieinstellungen) -> Option<Alter> {
        let k = &artikel.kopf;
        if k.typ != "lebewesen" {
            return None;
        }
        let zeit = k.zeit.as_ref()?;
        let geburt = zeit.von?;
        let kal = self.kalender_von(zeit.kalender.as_ref(), Some(einst))?;
        let (anfang, _) = kal.spanne(&geburt).ok()?;
        // Mit Zeitfilter gilt das Alter am Ende des gewählten Jahres oder Tages,
        // solange der Tod nicht davor liegt.
        let weltzeit = self.weltzeit().filter(|_| !k.zeitlos);
        if weltzeit.is_some_and(|w| anfang > w.ende) {
            return None;
        }
        let tod_vorher = |tod: &Weltdatum| weltzeit.is_none_or(|w| kal.spanne(tod).is_ok_and(|(_, e)| e <= w.ende));
        let (bezug, beim_tod) = match (zeit.bis, weltzeit) {
            (Some(tod), _) if tod_vorher(&tod) => (tod, true),
            (_, Some(w)) => (kal.datum(w.ende)?, false),
            (None, None) if super::verzeichnis::ist_tot(artikel) => return None,
            (_, None) => (kal.datum(self.gegenwart(einst)?.1)?, false),
        };
        let (_, ende) = kal.spanne(&bezug).ok()?;
        if ende < anfang {
            return None;
        }
        let voll = |d: &Weltdatum| Weltdatum::tag(d.jahr, d.monat.unwrap_or(1), d.tag.unwrap_or(1)).in_epoche(d.epoche);
        let jahre = kal.jahre_zwischen(&voll(&geburt), &voll(&bezug)).max(0);
        let ungefaehr = genauigkeit(&geburt) < 2 || (genauigkeit(&bezug) < 2 && (beim_tod || weltzeit.is_none()));
        let im_jahr = weltzeit.filter(|_| !beim_tod).map(|w| w.text.clone());
        Some(Alter { jahre, beim_tod, ungefaehr, im_jahr })
    }

    /// Liest ein eingetipptes Datum im Kalender (ohne Angabe: dem
    /// Standardkalender), auch mit Monatsnamen wie „3. Demes 788“.
    pub fn lies_datum(&self, text: &Option<String>, kalender: Option<&Kennung>) -> Ergebnis<Option<Weltdatum>> {
        let Some(t) = text.as_deref().map(str::trim).filter(|t| !t.is_empty()) else { return Ok(None) };
        if let Ok(d) = Weltdatum::parse(t) {
            return Ok(Some(d));
        }
        match self.kalender_von(kalender, None) {
            Some(k) => k.lies(t).map(Some).map_err(Fehler::Kalender),
            None => Weltdatum::parse(t).map(Some),
        }
    }

    /// Ein eingetipptes Datum für „Zum Datum springen“: das Jahr
    /// durchgezählt, Monat und Tag.
    pub fn kalenderdatum(&self, kennung: &str, text: &str) -> Ergebnis<(i64, u16, u16)> {
        let kennung = Kennung::parse(kennung)?;
        let kal = self.kalender_von(Some(&kennung), None).ok_or_else(|| Fehler::Kalender("Dieser Artikel ist kein Kalender.".into()))?;
        let d = kal.lies(text).map_err(Fehler::Kalender)?;
        kal.pruefe(&d).map_err(Fehler::Kalender)?;
        Ok((kal.jahr_von(&d), d.monat.unwrap_or(1), d.tag.unwrap_or(1)))
    }

    /// Jahre eines Kalenders mit Monaten, Vollmonden, Festen und, wenn
    /// gewünscht, den Artikeln, die an einem Tag beginnen oder enden.
    /// `ab` ist ein durchgezähltes Jahr (ohne Angabe: das der Gegenwart);
    /// bei negativem `jahre` die Jahre davor. Ohne `spielleitung` fehlen
    /// geheime Monde, Feste und Artikel.
    pub fn kalenderblatt(
        &self,
        kennung: &str,
        ab: Option<i64>,
        jahre: i64,
        mit_terminen: bool,
        spielleitung: bool,
        einst: &Wikieinstellungen,
    ) -> Ergebnis<Kalenderblatt> {
        // In der Sicht eines Spielers gilt nie die Spielleitung, was auch
        // immer die Oberfläche schickt (P-14).
        let spielleitung = spielleitung && !self.verzeichnis.ist_sicht();
        let kennung = Kennung::parse(kennung)?;
        let werk = self.kalenderwerk();
        let kal = werk.finde(&kennung).ok_or_else(|| Fehler::Kalender("Dieser Artikel ist kein Kalender.".into()))?;
        let heute = self.gegenwart(einst).map(|(_, t)| t);
        let standard = self.standard(Some(einst)).and_then(|k| werk.finde(&k));
        let jahr_heute = heute.and_then(|t| kal.datum(t)).map(|d| kal.jahr_von(&d));
        let erstes_jahr = kal.erster_tag().and_then(|t| kal.datum(t)).map(|d| kal.jahr_von(&d));
        let erster_index = erstes_jahr.map(|j| kal.index(j));
        let start = ab.or(jahr_heute).or(erstes_jahr).unwrap_or(1);
        let start = if start == 0 && kal.regeln.zaehlung == crate::kalender::Zaehlung::Rueckwaerts { 1 } else { start };
        let anzahl = jahre.abs().clamp(1, HOECHSTENS_JAHRE);
        let mut von = if jahre < 0 { kal.index(start) - anzahl } else { kal.index(start) };
        if let Some(e) = erster_index {
            von = von.max(e);
        }
        let bis = if jahre < 0 { kal.index(start) } else { von + anzahl };

        let mondkal = werk.mondkalender();
        let alle_monde: Vec<&Mond> = mondkal.map(|k| k.regeln.monde.iter().filter(|m| spielleitung || !m.nur_spielleitung).collect()).unwrap_or_default();
        let mut aus_jahre = Vec::new();
        for index in von..bis {
            let jahr = kal.jahr_aus_index(index);
            let anfang = kal.tageszahl_roh(jahr, 1, 1);
            let beispiel = kal.datum(anfang + kal.jahreslaenge() - 1);
            let Some(jahr_datum) = beispiel.map(|d| Weltdatum::jahr(d.jahr).in_epoche(d.epoche)) else { continue };
            let mut monate = Vec::new();
            for (i, m) in kal.regeln.monate.iter().enumerate() {
                let nummer = i as u16 + 1;
                let start = kal.tageszahl_roh(jahr, nummer, 1);
                let ende = start + i64::from(m.tage) - 1;
                let erster = kal.erster_tag().unwrap_or(i64::MIN);
                if ende < erster {
                    continue;
                }
                let ab_tag = (erster.max(start) - start + 1) as u16;
                let wochentag = if kal.regeln.wochentage.is_empty() {
                    0
                } else {
                    (kal.regeln.erster_wochentag as i64 + start - kal.null).rem_euclid(kal.regeln.wochentage.len() as i64) as usize
                };
                let jahreszeiten = kal
                    .regeln
                    .jahreszeiten
                    .iter()
                    .filter(|j| j.monat == nummer && j.tag <= m.tage)
                    .map(|j| Blatteintrag { tag: j.tag, name: j.name.clone() })
                    .collect();
                let mut vollmonde = Vec::new();
                if let Some(mk) = mondkal {
                    for (stelle, mond) in alle_monde.iter().enumerate() {
                        let mut t = mk.naechster_vollmond(mond, start);
                        while t <= ende {
                            vollmonde.push(Blattmond { tag: (t - start + 1) as u16, mond: stelle });
                            t += i64::from(mond.zyklus.max(1));
                        }
                    }
                }
                vollmonde.sort_by_key(|v| (v.tag, v.mond));
                monate.push(Blattmonat {
                    nummer,
                    name: kal.monatsname(nummer),
                    farbe: m.farbe.clone(),
                    tage: m.tage,
                    ab_tag,
                    start,
                    wochentag,
                    jahreszeiten,
                    vollmonde,
                    feste: self.feste_zwischen(start, ende, kal, spielleitung),
                    termine: Vec::new(),
                });
            }
            aus_jahre.push(Blattjahr {
                jahr: kal.jahr_von(&jahr_datum),
                text: kal.jahr_in_worten(&jahr_datum),
                jahresname: kal.jahresname(kal.jahr_von(&jahr_datum)).map(str::to_string),
                rhythmen: kal.rhythmen(kal.jahr_von(&jahr_datum)).into_iter().map(|(r, n)| format!("{}: {n}", r.name)).collect(),
                monate,
                termine: Vec::new(),
            });
        }
        if mit_terminen {
            self.trage_termine_ein(&mut aus_jahre, spielleitung);
        }
        Ok(Kalenderblatt {
            kennung: kennung.als_str().to_string(),
            name: kal.name.clone(),
            wochentage: kal.regeln.wochentage.clone(),
            monde: alle_monde.into_iter().map(|m| self.mondzeichen(m)).collect(),
            jahre: aus_jahre,
            heute,
            jahr_heute,
            erstes_jahr,
            bild_jahr: self.bildpfad(&kal.regeln.bild_jahr.clone().or_else(|| standard.and_then(|k| k.regeln.bild_jahr.clone()))),
            bild_monat: self.bildpfad(&kal.regeln.bild_monat.clone().or_else(|| standard.and_then(|k| k.regeln.bild_monat.clone()))),
        })
    }

    /// Die Feste aller Kalender, die zwischen zwei Tagen liegen, als Tage im
    /// Kalender `kal` (der Monat beginnt bei `start`).
    fn feste_zwischen(&self, start: i64, ende: i64, kal: &Kalender, spielleitung: bool) -> Vec<Blatteintrag> {
        let mut aus = Vec::new();
        for k in &self.kalenderwerk().kalender {
            let fremd = k.kennung != kal.kennung;
            for f in k.regeln.feste.iter().filter(|f| spielleitung || !f.nur_spielleitung) {
                // Die Jahre von `k`, in denen das Fest den Monat berühren kann.
                let jahr = |t: i64| k.datum(t).map(|d| k.index(k.jahr_von(&d)));
                let (Some(a), Some(e)) = (jahr(start - i64::from(f.tage)).or(jahr(start)).or(k.erster_tag().and_then(jahr)), jahr(ende)) else { continue };
                for index in (a..=e).filter(|i| k.ist_festjahr(f, *i)) {
                    let beginn = k.tageszahl_roh(k.jahr_aus_index(index), f.monat, f.tag);
                    for t in beginn..beginn + i64::from(f.tage.max(1)) {
                        if (start..=ende).contains(&t) && k.erster_tag().is_none_or(|x| t >= x) {
                            let name = if fremd { format!("{} ({})", f.name, k.name) } else { f.name.clone() };
                            aus.push(Blatteintrag { tag: (t - start + 1) as u16, name });
                        }
                    }
                }
            }
        }
        aus.sort_by(|a, b| (a.tag, &a.name).cmp(&(b.tag, &b.name)));
        aus.dedup();
        aus
    }

    /// Setzt die Artikel in die Monate, deren Beginn oder Ende dort liegt.
    fn trage_termine_ein(&self, jahre: &mut [Blattjahr], spielleitung: bool) {
        let monate: Vec<(i64, i64)> = jahre.iter().flat_map(|j| j.monate.iter().map(|m| (m.start, m.start + i64::from(m.tage) - 1))).collect();
        let (Some(von), Some(bis)) = (monate.iter().map(|m| m.0).min(), monate.iter().map(|m| m.1).max()) else { return };
        for e in self.verzeichnis.eintraege() {
            if e.nur_spielleitung && !spielleitung {
                continue;
            }
            let Some(eigen) = self.kalender_von(e.kalender.as_ref(), None) else { continue };
            let (wort_von, wort_bis) = super::zeitwoerter(&e.typ);
            for (d, wort) in [(e.beginn, wort_von), (e.ende, wort_bis)] {
                let Some(d) = d else { continue };
                let genau = genauigkeit(&d);
                // Ein ungenaues Datum zählt an seinem ersten Tag, damit es genau
                // einmal erscheint, auch wenn es in diesem Kalender zwei Monate
                // oder Jahre berührt.
                let Ok((a, _)) = eigen.spanne(&d) else { continue };
                if a < von || a > bis {
                    continue;
                }
                let termin = |tag| Termin {
                    tag,
                    kennung: e.kennung.als_str().to_string(),
                    titel: e.titel.clone(),
                    art: wort.to_string(),
                    nur_spielleitung: e.nur_spielleitung,
                };
                for j in jahre.iter_mut() {
                    let (Some(erster), Some(letzter)) = (j.monate.first(), j.monate.last()) else { continue };
                    if !(erster.start..letzter.start + i64::from(letzter.tage)).contains(&a) {
                        continue;
                    }
                    if genau == 0 {
                        j.termine.push(termin(None));
                        continue;
                    }
                    if let Some(m) = j.monate.iter_mut().find(|m| (m.start..m.start + i64::from(m.tage)).contains(&a)) {
                        m.termine.push(termin(if genau == 2 { Some((a - m.start + 1) as u16) } else { None }));
                    }
                }
            }
        }
        for m in jahre.iter_mut().flat_map(|j| j.monate.iter_mut()) {
            m.termine.sort_by(|a, b| (a.tag, &a.titel).cmp(&(b.tag, &b.titel)));
        }
        for j in jahre.iter_mut() {
            j.termine.sort_by(|a, b| a.titel.cmp(&b.titel));
        }
    }

    /// Prüft ein Datum gegen seinen Kalender (ohne Angabe: den Standardkalender).
    pub fn pruefe_datum(&self, d: &Weltdatum, kalender: Option<&Kennung>) -> Ergebnis<()> {
        match self.kalender_von(kalender, None) {
            Some(k) => k.pruefe(d).map_err(Fehler::Kalender),
            None if d.jahr == 0 => Err(Fehler::Kalender("Ein Jahr 0 gibt es nicht: Auf das Jahr 1 vor der Zeitenwende folgt das Jahr 1 danach.".into())),
            None => Ok(()),
        }
    }

    /// Der Kalender zum Bearbeiten.
    pub fn kalenderbearbeitung(&self, kennung: &str) -> Ergebnis<Kalenderbearbeitung> {
        let kennung = Kennung::parse(kennung)?;
        let a = self.verzeichnis.lies(&kennung)?;
        let regeln = Kalenderregeln::aus_kopf(&a.kopf.weitere, &a.kopf.herkunft).unwrap_or_default();
        let andere = self.kalenderwerk().kalender.iter().filter_map(|k| k.kennung.as_ref()).filter(|k| **k != kennung).filter_map(|k| self.bezug(k)).collect();
        let nutzer = self.verzeichnis.eintraege().filter(|e| e.kalender.as_ref() == Some(&kennung)).count();
        Ok(Kalenderbearbeitung { kennung: kennung.als_str().to_string(), name: a.kopf.titel.clone(), regeln, andere, nutzer })
    }

    /// Die Artikel, deren Daten unter neuen Regeln nicht mehr passen.
    ///
    /// Geprüft wird jedes Datum (B-27): die Zeit des Artikels, jede Angabe
    /// in einem Feld und jede Beziehung, in diesem Kalender, im
    /// Standardkalender, wenn dieser es ist, und in jedem Kalender, der an
    /// diesem hängt. Jede betroffene Angabe steht genau einmal da.
    pub fn betroffen_von(&self, kennung: &Kennung, name: &str, regeln: &Kalenderregeln) -> Vec<Betroffen> {
        let mut neu: Vec<Kalender> = self.kalenderwerk().kalender.iter().filter(|k| k.kennung.as_ref() != Some(kennung)).cloned().collect();
        neu.push(Kalender::neu(Some(kennung.clone()), name, regeln.clone()));
        let werk = Kalenderwerk::neu(neu);
        // Welche Kalender sich ändern können: dieser und alle, die an ihm hängen.
        let mut beruehrt: Vec<Kennung> = vec![kennung.clone()];
        loop {
            let dazu: Vec<Kennung> = werk
                .kalender
                .iter()
                .filter(|k| k.regeln.beginnt.as_ref().is_some_and(|b| beruehrt.contains(&b.kalender)))
                .filter_map(|k| k.kennung.clone())
                .filter(|k| !beruehrt.contains(k))
                .collect();
            if dazu.is_empty() {
                break;
            }
            beruehrt.extend(dazu);
        }
        let standard = self.standard(None);
        let zustaendig = |k: Option<&Kennung>| k.or(standard.as_ref()).filter(|k| beruehrt.contains(k)).and_then(|k| werk.finde(k));
        let mut aus = Vec::new();
        for e in self.verzeichnis.eintraege() {
            let Ok(a) = self.verzeichnis.lies(&e.kennung) else { continue };
            let mut zeiten: Vec<(String, &crate::zeit::Zeitraum)> = Vec::new();
            if let Some(z) = &a.kopf.zeit {
                zeiten.push((String::new(), z));
            }
            for (feld, f) in &a.kopf.felder {
                if let crate::artikel::kopf::Feld::Angaben(liste) = f {
                    for g in liste {
                        if let Some(z) = &g.zeit {
                            zeiten.push((format!("{} „{}“", feldname(self.aufbau, &e.typ, feld), wert_kurz(&g.wert)), z));
                        }
                    }
                }
            }
            for b in &a.kopf.beziehungen {
                if let Some(z) = &b.zeit {
                    let ziel = self.verzeichnis.finde(&b.ziel).map(|z| z.titel.clone()).unwrap_or_else(|| b.ziel.als_str().to_string());
                    zeiten.push((format!("Beziehung zu „{ziel}“"), z));
                }
            }
            for (wo, z) in zeiten {
                let Some(kal) = zustaendig(z.kalender.as_ref()) else { continue };
                let gruende: Vec<String> = [z.von, z.bis].into_iter().flatten().filter_map(|d| kal.pruefe(&d).err().map(|g| format!("{d}: {g}"))).collect();
                if !gruende.is_empty() {
                    let grund = gruende.join(" ");
                    let grund = if wo.is_empty() { grund } else { format!("{wo}, {grund}") };
                    aus.push(Betroffen { kennung: e.kennung.als_str().to_string(), titel: e.titel.clone(), grund });
                }
            }
        }
        aus.sort_by(|a, b| super::vergleich(&a.titel, &b.titel).then_with(|| a.grund.cmp(&b.grund)));
        aus
    }

    /// Stünde der Kalender mit diesen Regeln im Kreis (er beginnt an einem
    /// Tag eines Kalenders, der selbst an ihm hängt)? (B-26)
    /// Je Fest eines Kalenders, wann es wieder ist, für die noch nicht
    /// gespeicherten Regeln `regeln` (0.5.8). Gerechnet wird ab der Gegenwart.
    pub fn festtermine(&self, kennung: &str, regeln: &Kalenderregeln, einst: &Wikieinstellungen) -> Ergebnis<Vec<Festtermin>> {
        let kennung = Kennung::parse(kennung)?;
        let mut neu: Vec<Kalender> = self.kalenderwerk().kalender.iter().filter(|k| k.kennung.as_ref() != Some(&kennung)).cloned().collect();
        neu.push(Kalender::neu(Some(kennung.clone()), "", regeln.clone()));
        let werk = Kalenderwerk::neu(neu);
        let Some(kal) = werk.finde(&kennung) else { return Ok(Vec::new()) };
        let heute = self.gegenwart(einst).map(|(_, t)| t);
        let gibt_es = |f: &crate::kalender::Fest| regeln.monate.get(usize::from(f.monat).wrapping_sub(1)).is_some_and(|m| (1..=m.tage).contains(&f.tag));
        Ok(regeln
            .feste
            .iter()
            .map(|f| match kal.naechstes_fest(f, heute).filter(|_| gibt_es(f)) {
                Some((jahr, laeuft)) => Festtermin { jahr: Some(kal.jahr_in_worten(&jahr)), laeuft, vorbei: false },
                None => Festtermin { jahr: None, laeuft: false, vorbei: gibt_es(f) },
            })
            .collect())
    }

    fn im_kreis(&self, kennung: &Kennung, regeln: &Kalenderregeln) -> bool {
        let werk = self.kalenderwerk();
        let mut gesehen: Vec<Kennung> = Vec::new();
        let mut naechster = regeln.beginnt.as_ref().map(|b| b.kalender.clone());
        while let Some(k) = naechster {
            if &k == kennung || gesehen.contains(&k) {
                return true;
            }
            naechster = werk.finde(&k).and_then(|kal| kal.regeln.beginnt.as_ref()).map(|b| b.kalender.clone());
            gesehen.push(k);
        }
        false
    }

    /// Speichert Name und Regeln eines Kalenders. Daten in Artikeln bleiben,
    /// wie sie sind. Passen danach welche nicht mehr, wird erst nach
    /// Bestätigung (`erzwingen`) gespeichert.
    pub fn speichere_kalender(&self, kennung: &str, name: &str, regeln: &Kalenderregeln, erzwingen: bool) -> Ergebnis<Kalenderspeicherung> {
        let kennung = Kennung::parse(kennung)?;
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if name.is_empty() {
            return Err(Fehler::NameLeer);
        }
        let maengel = regeln.maengel();
        if !maengel.is_empty() {
            return Err(Fehler::Kalender(maengel.join(" ")));
        }
        if regeln.beginnt.as_ref().is_some_and(|b| b.kalender == kennung) {
            return Err(Fehler::Kalender("Ein Kalender kann nicht an einem Tag seiner selbst beginnen.".into()));
        }
        if self.im_kreis(&kennung, regeln) {
            return Err(Fehler::Kalender(
                "Der Bezugstag führt im Kreis: Der gewählte Kalender beginnt selbst an einem Tag dieses Kalenders. Wähle einen Bezugstag in einem Kalender, der nicht an diesem hängt.".into(),
            ));
        }
        let betroffen = self.betroffen_von(&kennung, &name, regeln);
        if !betroffen.is_empty() && !erzwingen {
            return Ok(Kalenderspeicherung { gespeichert: false, betroffen });
        }
        let datei = self.verzeichnis.datei(&kennung).ok_or_else(|| Fehler::ArtikelFehlt(kennung.als_str().to_string()))?;
        let mut artikel = Artikel::lies_datei(&datei)?;
        let umbenannt = artikel.kopf.titel != name;
        artikel.kopf.titel = name;
        artikel.kopf.weitere.insert("kalender".into(), serde_json::to_value(regeln).map_err(|f| Fehler::Kalender(f.to_string()))?);
        // Ein neuer Name ist eine Änderung am Inhalt, die Kalenderregeln nicht.
        if umbenannt {
            artikel.kopf.inhalt_geaendert = Some(crate::artikel::kopf::jetzt());
        }
        speichere_am_platz(self.verzeichnis.ordner(), self.aufbau, &mut artikel, &datei, umbenannt)?;
        Ok(Kalenderspeicherung { gespeichert: true, betroffen })
    }

    /// Legt einen neuen Kalender an, bei den übrigen Kalendern. Er beginnt
    /// mit den Monaten und Wochentagen des Standardkalenders.
    pub fn neuer_kalender(&self, name: &str, einst: &Wikieinstellungen) -> Ergebnis<Kennung> {
        let vorlage = self.verzeichnis.eintraege().find(|e| e.ist_kalender);
        let typ = vorlage
            .map(|e| e.typ.clone())
            .or_else(|| self.aufbau.kategorien.first().map(|k| k.kennung.clone()))
            .ok_or(Fehler::Kalender("Es gibt noch keine Kategorie für den Kalender.".into()))?;
        let unter = vorlage.and_then(|e| e.unter.clone());
        let standard = self.kalender_von(None, Some(einst));
        let regeln = Kalenderregeln {
            monate: standard
                .map(|k| k.regeln.monate.clone())
                .unwrap_or_else(|| vec![crate::kalender::Monat { name: "Erster Monat".into(), tage: 30, farbe: None }]),
            wochentage: standard.map(|k| k.regeln.wochentage.clone()).unwrap_or_default(),
            ..Default::default()
        };
        let wert = serde_json::to_value(&regeln).map_err(|f| Fehler::Kalender(f.to_string()))?;
        lege_an_mit(self.verzeichnis, self.aufbau, name, &typ, unter.as_deref(), None, move |kopf| {
            kopf.weitere.insert("kalender".into(), wert);
        })
    }
}

/// Der Name eines Felds, wie der Aufbau ihn nennt.
fn feldname(aufbau: &crate::aufbau::Aufbau, typ: &str, feld: &str) -> String {
    aufbau.kategorie(typ).and_then(|k| k.felder.iter().find(|f| f.kennung == feld)).map(|f| f.name.clone()).unwrap_or_else(|| feld.to_string())
}

/// Ein Wert, kurz für eine Liste.
fn wert_kurz(w: &crate::artikel::kopf::Wert) -> String {
    let t = match serde_json::to_value(w) {
        Ok(serde_json::Value::String(s)) => s,
        Ok(anders) => anders.to_string(),
        Err(_) => String::new(),
    };
    t.chars().take(40).collect()
}
