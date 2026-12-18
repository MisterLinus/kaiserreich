//! Der Zeitfilter nach Weltjahr (Phase 3, Schritt 5).
//!
//! Oben im Wiki lässt sich ein Weltjahr wählen, etwa „1205“ oder „3. Demes
//! 788“. Das Wiki zeigt dann den Stand dieser Zeit: Absätze, Feldwerte und
//! Beziehungen, deren Zeit nicht passt, fehlen oder stehen blass da;
//! Artikel, die es noch nicht oder nicht mehr gibt, tragen einen Hinweis wie
//! „gegründet 1260“. Gerechnet wird in Tagen (P-03), damit Kalender und
//! Epochen keine Rolle spielen. Ein Zeitraum passt, wenn er sich mit dem
//! gewählten Jahr oder Tag überschneidet. Ohne Wahl, also bei „Gegenwart“,
//! ist der Filter aus und jeder Artikel sieht aus wie ohne ihn.
//!
//! Der Filter ändert keine Datei; er wirkt nur auf das, was gezeigt wird.

use serde::{Deserialize, Serialize};

use super::{Eintrag, Wiki, Wikieinstellungen, zeitwoerter};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::zeit::Zeitraum;

/// Was oben im Wiki gewählt ist. Gilt für die ganze App.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weltwahl {
    /// Das Weltjahr wie eingetippt. Fehlt es, ist der Filter aus.
    pub text: Option<String>,
    /// Unpassende Absätze, Felder und Beziehungen blass zeigen statt ausblenden.
    pub blass: bool,
    /// Artikel, die es im Weltjahr nicht gibt, aus Listen und Suche nehmen.
    pub ausblenden: bool,
}

/// Das gewählte Weltjahr als Tagesspanne.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Weltzeit {
    pub anfang: i64,
    pub ende: i64,
    /// In Worten, im Standardkalender: „1205 n.d.g.K“, „3. Demes 788 n.d.g.K“.
    pub text: String,
    pub blass: bool,
    pub ausblenden: bool,
}

/// Der Zeitfilter ist vorerst abgeschaltet (E-080, Linus: „in den meisten
/// Fällen nicht notwendig“). Die App wendet keine Weltjahr-Wahl an und zeigt
/// weder die Weltjahr-Leiste noch das Häkchen „zeitlos“. Der Code und seine
/// Tests bleiben; zum Einschalten hier und in `src/lib/wiki.svelte.ts`
/// (`ZEITFILTER_AN`) auf `true` stellen.
pub const ZEITFILTER_AN: bool = false;

impl Wiki<'_> {
    /// Liest die Wahl im Standardkalender. `Ok(None)` heißt: Filter aus.
    pub fn weltzeit_aus(
        &self,
        wahl: &Weltwahl,
        einst: &Wikieinstellungen,
    ) -> Ergebnis<Option<Weltzeit>> {
        let Some(text) = wahl
            .text
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
        else {
            return Ok(None);
        };
        let standard = self.standard(Some(einst));
        let kal = standard
            .as_ref()
            .and_then(|k| self.kalenderwerk().finde(k))
            .ok_or_else(|| {
                Fehler::Kalender(
                    "Dieses Wiki hat keinen Kalender, nach dem sich die Zeit filtern ließe.".into(),
                )
            })?;
        let d = self
            .lies_datum(&Some(text.to_string()), standard.as_ref())?
            .ok_or_else(|| Fehler::UngueltigesDatum(text.to_string()))?;
        kal.pruefe(&d).map_err(Fehler::Kalender)?;
        let (anfang, ende) = kal.spanne(&d).map_err(Fehler::Kalender)?;
        let text = if d.monat.is_none() {
            kal.jahr_in_worten(&d)
        } else {
            kal.in_worten(&d)
        };
        Ok(Some(Weltzeit {
            anfang,
            ende,
            text,
            blass: wahl.blass,
            ausblenden: wahl.ausblenden,
        }))
    }

    /// Mit dem gewählten Weltjahr. Lässt es sich hier nicht lesen, bleibt der Filter aus.
    pub fn mit_weltwahl(mut self, wahl: &Weltwahl, einst: &Wikieinstellungen) -> Self {
        self.weltzeit = self.weltzeit_aus(wahl, einst).ok().flatten();
        self
    }

    pub fn weltzeit(&self) -> Option<&Weltzeit> {
        self.weltzeit.as_ref()
    }

    /// Erster und letzter Tag eines Zeitraums; eine fehlende Grenze ist offen.
    /// `None`, wenn sich ein Datum nicht umrechnen lässt.
    fn tage(&self, z: &Zeitraum, kalender: Option<&Kennung>) -> Option<(Option<i64>, Option<i64>)> {
        let kal = self.kalender_von(z.kalender.as_ref().or(kalender), None)?;
        let von = match &z.von {
            Some(v) => Some(kal.spanne(v).ok()?.0),
            None => None,
        };
        let bis = match &z.bis {
            Some(b) => Some(kal.spanne(b).ok()?.1),
            None => None,
        };
        Some((von, bis))
    }

    /// Passt der Zeitraum zum Weltjahr? Ohne Filter, ohne Zeit oder bei einem
    /// Datum, das sich nicht umrechnen lässt, immer.
    pub(super) fn passt_zeit(&self, z: Option<&Zeitraum>, kalender: Option<&Kennung>) -> bool {
        let (Some(w), Some(z)) = (&self.weltzeit, z) else {
            return true;
        };
        let Some((von, bis)) = self.tage(z, kalender) else {
            return true;
        };
        von.is_none_or(|v| v <= w.ende) && bis.is_none_or(|b| b >= w.anfang)
    }

    /// Soll ein unpassender Teil fehlen? Bei „blass zeigen“ bleibt er.
    pub(super) fn weglassen(&self, passt: bool) -> bool {
        !passt && self.weltzeit.as_ref().is_some_and(|w| !w.blass)
    }

    /// Der Hinweis an einem Artikel, den es im Weltjahr nicht gibt:
    /// „gegründet 1260 n.d.g.K“, „gestorben 1211 n.d.g.K“.
    pub(super) fn zeithinweis(&self, e: &Eintrag) -> Option<String> {
        let w = self.weltzeit.as_ref()?;
        if e.zeitlos {
            return None;
        }
        let z = Zeitraum {
            von: e.beginn,
            bis: e.ende,
            kalender: e.kalender.clone(),
        };
        let (von, bis) = self.tage(&z, None)?;
        let (beginn, ende) = zeitwoerter(&e.typ);
        if let (Some(v), Some(d)) = (von, e.beginn)
            && v > w.ende
        {
            return Some(format!(
                "{} {}",
                beginn.to_lowercase(),
                self.jahr_im_kalender(&d, e.kalender.as_ref())
            ));
        }
        if let (Some(b), Some(d)) = (bis, e.ende)
            && b < w.anfang
        {
            return Some(format!(
                "{} {}",
                ende.to_lowercase(),
                self.jahr_im_kalender(&d, e.kalender.as_ref())
            ));
        }
        None
    }

    /// Gehört der Artikel bei „ausblenden“ nicht in Listen und Suche?
    pub(super) fn faellt_weg(&self, e: &Eintrag) -> bool {
        self.weltzeit.as_ref().is_some_and(|w| w.ausblenden) && self.zeithinweis(e).is_some()
    }
}
