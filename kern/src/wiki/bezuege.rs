//! Was eine Unter-Kategorie beim Namen nennt, zieht mit, wenn sie umbenannt,
//! verschoben oder mit einer anderen zusammengelegt wird (0.4.3): gemerkte
//! Suchen, die Zufallsplätze des Dashboards, gespeicherte Listen und die
//! Listen in Artikeln.

use serde::{Deserialize, Serialize};

use super::Zufallsquelle;
use super::listen::{Abfrage, Bedingung, ist_liste};
use super::suche::Suchanfrage;
use super::unterkategorien::Zusammenrueckweg;
use super::verzeichnis::Verzeichnis;
use crate::artikel::Artikel;
use crate::datenordner::Arbeitsbereich;
use crate::fehler::Ergebnis;
use crate::kennung::Kennung;

/// Artikel, die in einer Unter-Kategorie standen, stehen jetzt woanders.
#[derive(Debug, Clone, PartialEq)]
pub struct Umzug {
    pub von: (String, String),
    pub nach: (String, String),
    /// Beim Zusammenlegen: das Feld und der Wert, der die Herkunft festhält.
    /// Damit zeigt eine Suche danach dieselben Artikel wie vorher.
    pub merkmal: Option<(String, String)>,
}

impl Umzug {
    pub fn neu(von_typ: &str, von: &str, nach_typ: &str, nach: &str) -> Self {
        Self { von: (von_typ.into(), von.into()), nach: (nach_typ.into(), nach.into()), merkmal: None }
    }

    /// Beide Seiten einer Zusammenlegung: Auch die bleibende Unter-Kategorie
    /// enthält danach mehr Artikel als vorher.
    pub fn zusammenlegung(r: &Zusammenrueckweg, wert_bleibt: &str, wert_weg: &str) -> Vec<Self> {
        [(&r.weg, wert_weg), (&r.bleibt, wert_bleibt)]
            .into_iter()
            .map(|(u, wert)| Self { merkmal: Some((r.feld.clone(), wert.trim().to_string())), ..Self::neu(&r.kategorie, u, &r.kategorie, &r.bleibt) })
            .collect()
    }

    fn trifft(&self, kategorie: &Option<String>, unter: &Option<String>) -> bool {
        kategorie.as_deref() == Some(self.von.0.as_str()) && unter.as_deref() == Some(self.von.1.as_str())
    }
}

/// Was sich geändert hat, je Eintrag vorher und nachher. Reicht für den Rückweg.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bezuege {
    pub suchen: Vec<(Suchanfrage, Suchanfrage)>,
    pub zufall: Vec<(Zufallsquelle, Zufallsquelle)>,
    pub listen: Vec<(Abfrage, Abfrage)>,
    /// Listen in Artikeln: Kennung, Absatz vorher und nachher.
    pub absaetze: Vec<(String, String, String)>,
}

impl Bezuege {
    pub fn anzahl(&self) -> usize {
        self.suchen.len() + self.zufall.len() + self.listen.len() + self.absaetze.len()
    }

    fn umgekehrt(&self) -> Self {
        fn um<T: Clone>(l: &[(T, T)]) -> Vec<(T, T)> {
            l.iter().map(|(a, b)| (b.clone(), a.clone())).collect()
        }
        Self {
            suchen: um(&self.suchen),
            zufall: um(&self.zufall),
            listen: um(&self.listen),
            absaetze: self.absaetze.iter().map(|(k, a, b)| (k.clone(), b.clone(), a.clone())).collect(),
        }
    }
}

fn neue_suche(alt: &Suchanfrage, umzuege: &[Umzug]) -> Option<Suchanfrage> {
    let u = umzuege.iter().find(|u| u.trifft(&alt.kategorie, &alt.unter))?;
    let mut neu = alt.clone();
    (neu.kategorie, neu.unter) = (Some(u.nach.0.clone()), Some(u.nach.1.clone()));
    if let Some((feld, wert)) = &u.merkmal {
        neu.merkmale.felder.entry(feld.clone()).or_insert_with(|| wert.clone());
    }
    (neu != *alt).then_some(neu)
}

fn neue_abfrage(alt: &Abfrage, umzuege: &[Umzug]) -> Option<Abfrage> {
    let u = umzuege.iter().find(|u| u.trifft(&alt.kategorie, &alt.unter))?;
    let mut neu = alt.clone();
    (neu.kategorie, neu.unter) = (Some(u.nach.0.clone()), Some(u.nach.1.clone()));
    if let Some((feld, wert)) = &u.merkmal
        && !neu.bedingungen.iter().any(|b| b.feld == *feld)
    {
        neu.bedingungen.push(Bedingung { feld: feld.clone(), wert: wert.clone() });
    }
    (neu != *alt).then_some(neu)
}

/// Sucht alles, was mitziehen muss, ohne etwas zu ändern.
fn finde(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, umzuege: &[Umzug]) -> Ergebnis<Bezuege> {
    let mut b = Bezuege::default();
    let wiki = &bereich.angaben.einstellungen.wiki;
    b.suchen.extend(wiki.suchen.iter().filter_map(|s| Some((s.anfrage.clone(), neue_suche(&s.anfrage, umzuege)?))));
    for q in &wiki.zufall {
        // Ein Zufallsplatz kennt keine Felder, er zeigt danach die ganze Unter-Kategorie.
        if let Some(u) = umzuege.iter().find(|u| u.von != u.nach && q.kategorie == u.von.0 && q.unter.as_deref() == Some(u.von.1.as_str())) {
            b.zufall.push((q.clone(), Zufallsquelle { kategorie: u.nach.0.clone(), unter: Some(u.nach.1.clone()), frage: q.frage.clone() }));
        }
    }
    b.listen.extend(bereich.listen()?.into_iter().filter_map(|l| neue_abfrage(&l.abfrage, umzuege).map(|neu| (l.abfrage, neu))));
    for e in verzeichnis.eintraege() {
        let a = verzeichnis.lies(&e.kennung)?;
        for x in a.absaetze.iter().filter(|x| ist_liste(&x.text)) {
            // Eine unlesbare Liste bleibt, wie sie ist.
            let Some(neu) = Abfrage::lies(&x.text).ok().and_then(|alt| neue_abfrage(&alt, umzuege)) else { continue };
            b.absaetze.push((e.kennung.to_string(), x.text.clone(), neu.als_block()?));
        }
    }
    Ok(b)
}

/// Ersetzt jeden Eintrag, der noch genauso dasteht. Was inzwischen von Hand
/// geändert wurde, bleibt.
fn wende_an(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, b: &Bezuege) -> Ergebnis<()> {
    fn tausche<T: PartialEq + Clone>(wert: &mut T, paare: &[(T, T)]) {
        if let Some((_, neu)) = paare.iter().find(|(alt, _)| alt == wert) {
            *wert = neu.clone();
        }
    }
    if !b.suchen.is_empty() || !b.zufall.is_empty() {
        let mut bereich = bereich.clone();
        let wiki = &mut bereich.angaben.einstellungen.wiki;
        wiki.suchen.iter_mut().for_each(|s| tausche(&mut s.anfrage, &b.suchen));
        wiki.zufall.iter_mut().for_each(|q| tausche(q, &b.zufall));
        bereich.speichere()?;
    }
    if !b.listen.is_empty() {
        let mut listen = bereich.listen()?;
        listen.iter_mut().for_each(|l| tausche(&mut l.abfrage, &b.listen));
        bereich.speichere_listen(&listen)?;
    }
    let mut kennungen: Vec<&str> = b.absaetze.iter().map(|(k, ..)| k.as_str()).collect();
    kennungen.dedup();
    for k in kennungen {
        // Inzwischen gelöschte Artikel fehlen einfach.
        let Some(datei) = Kennung::parse(k).ok().and_then(|k| verzeichnis.datei(&k)) else { continue };
        let mut a = Artikel::lies_datei(&datei)?;
        for x in &mut a.absaetze {
            if let Some((.., neu)) = b.absaetze.iter().find(|(kk, alt, _)| kk == k && *alt == x.text) {
                x.text = neu.clone();
            }
        }
        a.speichere_datei(&datei)?;
    }
    Ok(())
}

/// Lässt alles mitziehen und liefert, was sich geändert hat.
pub fn ziehe_mit(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, umzuege: &[Umzug]) -> Ergebnis<Bezuege> {
    let b = finde(bereich, verzeichnis, umzuege)?;
    wende_an(bereich, verzeichnis, &b)?;
    Ok(b)
}

pub fn nimm_zurueck(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, b: &Bezuege) -> Ergebnis<()> {
    wende_an(bereich, verzeichnis, &b.umgekehrt())
}
