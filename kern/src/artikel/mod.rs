//! Ein Artikel: Kopfbereich plus Text, gespeichert als eine Markdown-Datei.
//!
//! ```text
//! ---
//! kaiserreich: 1
//! id: 3f8k2m9x7q1ab
//! titel: Abel Vollach
//! typ: charakter
//! sicht: alle
//! ...
//! ---
//!
//! <!--^k3x9ab-->
//! Abel Vollach wurde im Jahr 1186 geboren.
//! ```

pub mod kopf;
pub mod text;

use std::path::Path;

use serde_json::Value;

pub use kopf::{AbsatzAngaben, Angabe, Beziehung, Feld, Kopf, Wert};
pub use text::Absatz;

use crate::ablage;
use crate::fehler::{Ergebnis, Fehler};
use crate::format;
use crate::sicht::{Betrachter, Sicht};
use crate::zeit::Weltdatum;

#[derive(Debug, Clone, PartialEq)]
pub struct Artikel {
    pub kopf: Kopf,
    pub absaetze: Vec<Absatz>,
}

impl Artikel {
    pub fn neu(titel: impl Into<String>, typ: impl Into<String>) -> Self {
        Self { kopf: Kopf::neu(titel, typ), absaetze: Vec::new() }
    }

    /// Liest einen Artikel aus dem Inhalt seiner Datei. Ältere
    /// Formatversionen werden dabei auf den aktuellen Stand gehoben.
    pub fn lies(inhalt: &str) -> Ergebnis<Self> {
        let inhalt = inhalt.strip_prefix('\u{feff}').unwrap_or(inhalt);
        let (yaml, rest) = trenne_kopf(inhalt).ok_or(Fehler::KeinKopf)?;
        let roh: Value = serde_saphyr::from_str(&yaml).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        let Value::Object(mut map) = roh else {
            return Err(Fehler::KopfUnlesbar("Der Kopfbereich muss aus Angaben der Form „name: wert“ bestehen".into()));
        };
        format::hebe_kopf_an(&mut map)?;
        let kopf: Kopf = serde_json::from_value(Value::Object(map)).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        Ok(Self { kopf, absaetze: text::zerlege(rest) })
    }

    /// Erzeugt den Inhalt der Datei.
    pub fn schreibe(&self) -> Ergebnis<String> {
        let wert = serde_json::to_value(&self.kopf).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        let yaml = serde_saphyr::to_string(&wert).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        let mut aus = format!("---\n{}\n---\n", yaml.trim_end());
        let text = text::fuege_zusammen(&self.absaetze);
        if !text.is_empty() {
            aus.push('\n');
            aus.push_str(&text);
            aus.push('\n');
        }
        Ok(aus)
    }

    pub fn lies_datei(pfad: &Path) -> Ergebnis<Self> {
        Self::lies(&ablage::lies_text(pfad)?)
    }

    /// Speichert den Artikel. Dabei bekommt jeder Absatz ohne ID eine, und
    /// der Änderungszeitpunkt wird gesetzt.
    pub fn speichere_datei(&mut self, pfad: &Path) -> Ergebnis<()> {
        self.raeume_auf();
        // Wer nur Stammbaum, Steckbrief oder Bild ändert, ändert nicht den
        // Inhalt. Die bisherige Inhaltszeit bleibt dann stehen.
        if self.kopf.inhalt_geaendert.is_none() {
            self.kopf.inhalt_geaendert = Some(self.kopf.geaendert);
        }
        self.kopf.geaendert = kopf::jetzt();
        ablage::schreibe_atomar(pfad, self.schreibe()?.as_bytes())
    }

    /// Vergibt fehlende Absatz-IDs und entfernt Angaben zu Absätzen, die es
    /// nicht mehr gibt.
    pub fn raeume_auf(&mut self) {
        text::vergib_ids(&mut self.absaetze);
        let vorhanden: Vec<_> = self.absaetze.iter().filter_map(|a| a.id.clone()).collect();
        self.kopf.absaetze.retain(|id, angaben| vorhanden.contains(id) && !angaben.ist_leer());
    }

    /// Der Artikel so, wie ihn der Betrachter sehen darf. `None`, wenn er ihn
    /// gar nicht sehen darf. Geheime Absätze und Angaben fehlen im Ergebnis
    /// vollständig, ebenso jeder Hinweis darauf, wer sonst was sieht.
    pub fn fuer(&self, betrachter: &Betrachter) -> Option<Artikel> {
        if !betrachter.darf_sehen(&self.kopf.sicht) {
            return None;
        }
        if betrachter.ist_spielleiter() {
            return Some(self.clone());
        }
        let darf = |sicht: &Option<Sicht>| sicht.as_ref().is_none_or(|s| betrachter.darf_sehen(s));
        let mut a = self.clone();

        a.absaetze.retain(|absatz| match &absatz.id {
            Some(id) => self.kopf.absaetze.get(id).is_none_or(|angaben| darf(&angaben.sicht)),
            None => true,
        });
        let sichtbar: Vec<_> = a.absaetze.iter().filter_map(|x| x.id.clone()).collect();
        a.kopf.absaetze.retain(|id, _| sichtbar.contains(id));
        for angaben in a.kopf.absaetze.values_mut() {
            angaben.sicht = None;
        }
        a.kopf.absaetze.retain(|_, angaben| !angaben.ist_leer());

        a.kopf.felder.retain(|_, feld| match feld {
            Feld::Einfach(_) => true,
            Feld::Angaben(liste) => {
                liste.retain(|angabe| darf(&angabe.sicht));
                liste.iter_mut().for_each(|angabe| angabe.sicht = None);
                !liste.is_empty()
            }
        });

        if !matches!(a.kopf.sicht, Sicht::Alle) {
            a.kopf.sicht = match betrachter {
                Betrachter::Spieler { konto, .. } => Sicht::Auswahl { spieler: vec![konto.clone()], gruppen: Vec::new() },
                _ => Sicht::Alle,
            };
        }
        // Unbekannte Angaben könnten Geheimes enthalten: im Zweifel weglassen.
        a.kopf.weitere.clear();
        a.kopf.herkunft.clear();
        Some(a)
    }

    /// Der Artikel zum genannten Zeitpunkt der Welt: Absätze und Angaben, die
    /// dann nicht gelten, fehlen.
    pub fn zum_zeitpunkt(&self, zeitpunkt: &Weltdatum) -> Artikel {
        let gilt = |zeit: &Option<crate::zeit::Zeitraum>| zeit.as_ref().is_none_or(|z| z.gilt_am(zeitpunkt));
        let mut a = self.clone();
        a.absaetze.retain(|absatz| match &absatz.id {
            Some(id) => self.kopf.absaetze.get(id).is_none_or(|angaben| gilt(&angaben.zeit)),
            None => true,
        });
        a.kopf.felder.retain(|_, feld| match feld {
            Feld::Einfach(_) => true,
            Feld::Angaben(liste) => {
                liste.retain(|angabe| gilt(&angabe.zeit));
                !liste.is_empty()
            }
        });
        a
    }

    /// Gibt es den Gegenstand des Artikels zum genannten Zeitpunkt?
    pub fn besteht_am(&self, zeitpunkt: &Weltdatum) -> bool {
        self.kopf.zeit.as_ref().is_none_or(|z| z.gilt_am(zeitpunkt))
    }
}

/// Trennt `---`-Kopf und Text. Verträgt Windows-Zeilenenden.
fn trenne_kopf(inhalt: &str) -> Option<(String, &str)> {
    let mut zeilen = inhalt.split_inclusive('\n');
    if zeilen.next()?.trim_end() != "---" {
        return None;
    }
    let mut yaml = String::new();
    let mut gelesen = inhalt.split_inclusive('\n').next()?.len();
    for zeile in zeilen {
        gelesen += zeile.len();
        if matches!(zeile.trim_end(), "---" | "...") {
            return Some((yaml, &inhalt[gelesen..]));
        }
        yaml.push_str(zeile.trim_end_matches(['\n', '\r']));
        yaml.push('\n');
    }
    None
}
