//! Kalender im Wiki: welche Artikel Kalender sind, wie Daten erscheinen,
//! das Alter von Lebewesen und das Bearbeiten von Kalendern.

use serde::{Deserialize, Serialize};

use super::schreiben::{lege_an_mit, speichere_am_platz};
use super::{Bezug, Wiki, Wikieinstellungen, Zeitzeile, datum_in_worten, jahr_in_worten};
use crate::artikel::Artikel;
use crate::fehler::{Ergebnis, Fehler};
use crate::kalender::{Kalender, Kalenderregeln, Kalenderwerk, genauigkeit};
use crate::kennung::Kennung;
use crate::zeit::Weltdatum;

/// Das Alter eines Lebewesens.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Alter {
    pub jahre: i64,
    /// Das Alter beim Tod statt heute.
    pub beim_tod: bool,
    /// Geburt oder Bezugstag sind nicht auf den Tag genau.
    pub ungefaehr: bool,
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

    fn standard(&self, einst: Option<&Wikieinstellungen>) -> Option<Kennung> {
        match einst {
            Some(e) => self.standardkalender(e),
            None => self.kalenderliste().first().and_then(|b| Kennung::parse(&b.kennung).ok()),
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
    pub(super) fn jahr_im_kalender(&self, d: &Weltdatum, kalender: Option<&Kennung>) -> String {
        let jahr = Weltdatum::jahr(d.jahr).in_epoche(d.epoche);
        match kalender.and_then(|k| self.kalenderwerk().finde(k)) {
            Some(k) => k.jahr_in_worten(&jahr),
            None => jahr_in_worten(d.jahr),
        }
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

    /// Eine Zeile wie „Geboren 3. Demes 788 n.d.g.K“ mit allen Umrechnungen.
    pub(super) fn zeitzeile(&self, art: &str, d: &Weltdatum, kalender: Option<&Kennung>, einst: &Wikieinstellungen) -> Zeitzeile {
        let standard = self.standard(Some(einst));
        let eigener = self.kalender_von(kalender, Some(einst));
        let Some((eigen, spanne)) = eigener.and_then(|k| k.spanne(d).ok().map(|s| (k, s))) else {
            let name = kalender.and_then(|k| self.verzeichnis.finde(k)).filter(|_| kalender != standard.as_ref()).map(|e| e.titel.clone());
            return Zeitzeile { art: art.into(), text: datum_in_worten(d), kalender: name, rhythmus: None, umrechnung: Vec::new() };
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
        let (bezug, beim_tod) = match zeit.bis {
            Some(tod) => (tod, true),
            None if super::verzeichnis::ist_tot(artikel) => return None,
            None => (kal.datum(self.gegenwart(einst)?.1)?, false),
        };
        let (_, ende) = kal.spanne(&bezug).ok()?;
        if ende < anfang {
            return None;
        }
        let voll = |d: &Weltdatum| Weltdatum::tag(d.jahr, d.monat.unwrap_or(1), d.tag.unwrap_or(1)).in_epoche(d.epoche);
        let jahre = kal.jahre_zwischen(&voll(&geburt), &voll(&bezug)).max(0);
        Some(Alter { jahre, beim_tod, ungefaehr: genauigkeit(&geburt) < 2 || genauigkeit(&bezug) < 2 })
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
    pub fn betroffen_von(&self, kennung: &Kennung, name: &str, regeln: &Kalenderregeln) -> Vec<Betroffen> {
        let mut neu: Vec<Kalender> = self.kalenderwerk().kalender.iter().filter(|k| k.kennung.as_ref() != Some(kennung)).cloned().collect();
        neu.push(Kalender::neu(Some(kennung.clone()), name, regeln.clone()));
        let werk = Kalenderwerk::neu(neu);
        let Some(kal) = werk.finde(kennung) else { return Vec::new() };
        let mut aus = Vec::new();
        for e in self.verzeichnis.eintraege().filter(|e| e.kalender.as_ref() == Some(kennung)) {
            for d in [e.beginn, e.ende].into_iter().flatten() {
                if let Err(grund) = kal.pruefe(&d) {
                    aus.push(Betroffen { kennung: e.kennung.als_str().to_string(), titel: e.titel.clone(), grund: format!("{d}: {grund}") });
                    break;
                }
            }
        }
        aus.sort_by(|a, b| super::vergleich(&a.titel, &b.titel));
        aus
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
        let betroffen = self.betroffen_von(&kennung, &name, regeln);
        if !betroffen.is_empty() && !erzwingen {
            return Ok(Kalenderspeicherung { gespeichert: false, betroffen });
        }
        let datei = self.verzeichnis.datei(&kennung).ok_or_else(|| Fehler::ArtikelFehlt(kennung.als_str().to_string()))?;
        let mut artikel = Artikel::lies_datei(&datei)?;
        let umbenannt = artikel.kopf.titel != name;
        artikel.kopf.titel = name;
        artikel.kopf.weitere.insert("kalender".into(), serde_json::to_value(regeln).map_err(|f| Fehler::Kalender(f.to_string()))?);
        artikel.kopf.geaendert = jiff::Timestamp::now();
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
            monate: standard.map(|k| k.regeln.monate.clone()).unwrap_or_else(|| vec![crate::kalender::Monat { name: "Erster Monat".into(), tage: 30 }]),
            wochentage: standard.map(|k| k.regeln.wochentage.clone()).unwrap_or_default(),
            ..Default::default()
        };
        let wert = serde_json::to_value(&regeln).map_err(|f| Fehler::Kalender(f.to_string()))?;
        lege_an_mit(self.verzeichnis, self.aufbau, name, &typ, unter.as_deref(), None, move |kopf| {
            kopf.weitere.insert("kalender".into(), wert);
        })
    }
}
