//! Unter-Kategorien in eine andere Kategorie ziehen und zwei zu einer
//! zusammenlegen (0.4.2). Beides ändert Artikel in Mengen; deshalb geht es
//! ganz oder gar nicht, und beides lässt sich genau zurücknehmen.

use serde::{Deserialize, Serialize};

use super::aufbauen::{haenge_um, neue_kennung};
use super::schreiben::speichere_am_platz;
use super::suche::grundform;
use super::verzeichnis::Verzeichnis;
use super::{vergleich, wert_texte};
use crate::artikel::kopf::{Feld, Wert};
use crate::artikel::Artikel;
use crate::aufbau::{Aufbau, Feldart, Felddef, Kategorie};
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;

fn ungueltig<T>(text: String) -> Ergebnis<T> {
    Err(Fehler::AufbauUngueltig(text))
}

fn kategorie_mut<'a>(aufbau: &'a mut Aufbau, kennung: &str) -> Ergebnis<&'a mut Kategorie> {
    match aufbau.kategorien.iter_mut().find(|k| k.kennung == kennung) {
        Some(k) => Ok(k),
        None => ungueltig(format!("Die Kategorie „{kennung}“ gibt es nicht.")),
    }
}

/// Die Artikel einer Unter-Kategorie.
fn artikel_in(verzeichnis: &Verzeichnis, typ: &str, unter: &str) -> Vec<Kennung> {
    verzeichnis.eintraege().filter(|e| e.typ == typ && e.unter.as_deref() == Some(unter)).map(|e| e.kennung.clone()).collect()
}

/// Der Stand auf der Platte, wenn sich mitten in der Arbeit etwas bewegt hat.
fn frisch(verzeichnis: &Verzeichnis) -> Ergebnis<Verzeichnis> {
    let mut v = Verzeichnis::neu(verzeichnis.ordner());
    v.aktualisiere()?;
    Ok(v)
}

/// Zieht eine Unter-Kategorie samt ihren Artikeln in eine andere Kategorie,
/// an die genannte Stelle (sonst ans Ende). Felder, die die neue Kategorie
/// nicht kennt, bleiben in den Artikeln stehen („Weitere Angaben“).
/// Liefert, wie viele Artikel mitkamen.
pub fn verschiebe_unter(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, von: &str, unter: &str, nach: &str, stelle: Option<usize>) -> Ergebnis<usize> {
    let mut aufbau = bereich.aufbau()?;
    let quelle = kategorie_mut(&mut aufbau, von)?;
    if !quelle.unter.iter().any(|u| u == unter) {
        return ungueltig(format!("Die Unter-Kategorie „{unter}“ gibt es in {} nicht.", quelle.name));
    }
    if von == nach {
        return Ok(0);
    }
    if grundform(unter) == grundform(super::stammbaum::UNTER) {
        return ungueltig(format!("„{unter}“ gehört fest zu {}.", quelle.name));
    }
    let symbol = quelle.symbole.get(unter).cloned();
    let ziel = kategorie_mut(&mut aufbau, nach)?;
    if ziel.unter.iter().any(|u| u.to_lowercase() == unter.to_lowercase()) || !artikel_in(verzeichnis, nach, unter).is_empty() {
        return ungueltig(format!("In {} gibt es „{unter}“ schon. Benenne eine der beiden zuerst um.", ziel.name));
    }
    ziel.unter.insert(stelle.unwrap_or(usize::MAX).min(ziel.unter.len()), unter.to_string());
    if let Some(s) = symbol {
        ziel.symbole.insert(unter.to_string(), s);
    }
    // Erst das Ziel anlegen, dann die Artikel, zuletzt die Quelle leeren: So
    // steht zu keiner Zeit ein Artikel in einer Unter-Kategorie, die fehlt.
    let vorher = bereich.aufbau()?;
    bereich.speichere_aufbau(&aufbau)?;
    let kennungen = artikel_in(verzeichnis, von, unter);
    let anzahl = match haenge_um(&aufbau, verzeichnis, &kennungen, nach, Some(unter)) {
        Ok(n) => n,
        Err(f) => {
            // Zurück auf Anfang; der erste Fehler ist der, der zählt.
            if let Ok(v) = frisch(verzeichnis) {
                let da: Vec<Kennung> = kennungen.into_iter().filter(|k| v.finde(k).is_some()).collect();
                if haenge_um(&vorher, &v, &da, von, Some(unter)).is_ok() {
                    let _ = bereich.speichere_aufbau(&vorher);
                }
            }
            return Err(f);
        }
    };
    let quelle = kategorie_mut(&mut aufbau, von)?;
    quelle.unter.retain(|u| u != unter);
    quelle.symbole.remove(unter);
    bereich.speichere_aufbau(&aufbau)?;
    Ok(anzahl)
}

/// Zwei Unter-Kategorien werden eine; ein Feld hält fest, woher jeder Artikel kam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zusammenlegung {
    pub kategorie: String,
    pub bleibt: String,
    /// Löst sich auf.
    pub weg: String,
    /// Name des Feldes, etwa „Spielbar“.
    pub feld: String,
    pub wert_bleibt: String,
    pub wert_weg: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zusammenvorschau {
    /// Titel der Artikel, die schon in der bleibenden Unter-Kategorie stehen.
    pub bleibt: Vec<String>,
    pub weg: Vec<String>,
    /// Das Feld wird neu angelegt.
    pub feld_neu: bool,
    /// Artikel, die in dem Feld schon etwas stehen haben. Das bleibt so.
    pub schon_gesetzt: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rueckartikel {
    pub kennung: String,
    /// Kam aus der aufgelösten Unter-Kategorie.
    pub umgehaengt: bool,
    /// Das Feld wurde gesetzt; davor stand das hier darin.
    pub gesetzt: bool,
    pub vorher: Option<Feld>,
}

/// Alles, was Strg+Z braucht.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zusammenrueckweg {
    pub kategorie: String,
    pub bleibt: String,
    pub weg: String,
    pub stelle: usize,
    pub symbol: Option<String>,
    pub feld: String,
    pub feld_neu: bool,
    /// Möglichkeiten, die dem schon vorhandenen Feld dazugegeben wurden.
    pub optionen_dazu: Vec<String>,
    pub artikel: Vec<Rueckartikel>,
    /// Suchen, Listen und Zufallsplätze, die mitgezogen sind (0.4.3).
    #[serde(default)]
    pub bezuege: super::bezuege::Bezuege,
}

fn finde_feld<'a>(kat: &'a Kategorie, name: &str) -> Option<&'a Felddef> {
    kat.felder.iter().find(|f| f.name.trim().to_lowercase() == name.trim().to_lowercase())
}

fn ist_gesetzt(a: &Artikel, feld: &str) -> bool {
    a.kopf.felder.get(feld).is_some_and(|f| match f {
        Feld::Einfach(w) => !wert_texte(w).is_empty(),
        Feld::Angaben(l) => l.iter().any(|x| !wert_texte(&x.wert).is_empty()),
    })
}

fn pruefe<'a>(aufbau: &'a Aufbau, z: &Zusammenlegung) -> Ergebnis<&'a Kategorie> {
    let Some(kat) = aufbau.kategorie(&z.kategorie) else {
        return ungueltig(format!("Die Kategorie „{}“ gibt es nicht.", z.kategorie));
    };
    if z.bleibt == z.weg {
        return ungueltig("Wähle zwei verschiedene Unter-Kategorien.".into());
    }
    for u in [&z.bleibt, &z.weg] {
        if !kat.unter.contains(u) {
            return ungueltig(format!("Die Unter-Kategorie „{u}“ gibt es in {} nicht.", kat.name));
        }
        if grundform(u) == grundform(super::stammbaum::UNTER) || grundform(u) == grundform(super::historik::UNTER) {
            return ungueltig(format!("„{u}“ lässt sich nicht zusammenlegen."));
        }
    }
    if [&z.feld, &z.wert_bleibt, &z.wert_weg].iter().any(|t| t.trim().is_empty()) {
        return ungueltig("Das Feld und seine beiden Werte brauchen einen Namen.".into());
    }
    if z.wert_bleibt.trim().to_lowercase() == z.wert_weg.trim().to_lowercase() {
        return ungueltig("Die beiden Werte müssen sich unterscheiden, sonst geht die Einteilung verloren.".into());
    }
    if let Some(f) = finde_feld(kat, &z.feld)
        && !matches!(f.art, Feldart::Auswahl | Feldart::Text)
    {
        return ungueltig(format!("Das Feld „{}“ gibt es schon, aber es nimmt keinen Text auf.", f.name));
    }
    Ok(kat)
}

pub fn zusammenlegen_vorschau(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, z: &Zusammenlegung) -> Ergebnis<Zusammenvorschau> {
    let aufbau = bereich.aufbau()?;
    let kat = pruefe(&aufbau, z)?;
    let feld = finde_feld(kat, &z.feld).map(|f| f.kennung.clone());
    let titel = |unter: &str| -> Ergebnis<(Vec<String>, Vec<String>)> {
        let (mut alle, mut gesetzt) = (Vec::new(), Vec::new());
        for k in artikel_in(verzeichnis, &z.kategorie, unter) {
            let a = verzeichnis.lies(&k)?;
            if feld.as_ref().is_some_and(|f| ist_gesetzt(&a, f)) {
                gesetzt.push(a.kopf.titel.clone());
            }
            alle.push(a.kopf.titel);
        }
        alle.sort_by(|a, b| vergleich(a, b));
        Ok((alle, gesetzt))
    };
    let (bleibt, mut schon) = titel(&z.bleibt)?;
    let (weg, dazu) = titel(&z.weg)?;
    schon.extend(dazu);
    schon.sort_by(|a, b| vergleich(a, b));
    Ok(Zusammenvorschau { bleibt, weg, feld_neu: feld.is_none(), schon_gesetzt: schon })
}

pub fn lege_zusammen(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, z: &Zusammenlegung) -> Ergebnis<Zusammenrueckweg> {
    let mut aufbau = bereich.aufbau()?;
    let (wert_bleibt, wert_weg) = (z.wert_bleibt.trim(), z.wert_weg.trim());
    let kat = pruefe(&aufbau, z)?;
    let mut rueck = Zusammenrueckweg {
        kategorie: z.kategorie.clone(),
        bleibt: z.bleibt.clone(),
        weg: z.weg.clone(),
        stelle: kat.unter.iter().position(|u| *u == z.weg).unwrap_or(0),
        symbol: kat.symbole.get(&z.weg).cloned(),
        feld: String::new(),
        feld_neu: finde_feld(kat, &z.feld).is_none(),
        optionen_dazu: Vec::new(),
        artikel: Vec::new(),
        bezuege: Default::default(),
    };
    rueck.feld = match finde_feld(kat, &z.feld) {
        Some(f) => f.kennung.clone(),
        None => neue_kennung(&z.feld, &kat.felder.iter().map(|f| f.kennung.as_str()).collect::<Vec<_>>()),
    };
    let werte = [wert_bleibt.to_string(), wert_weg.to_string()];
    let kat = kategorie_mut(&mut aufbau, &z.kategorie)?;
    if rueck.feld_neu {
        kat.felder.push(Felddef { kennung: rueck.feld.clone(), name: z.feld.trim().into(), art: Feldart::Auswahl, optionen: werte.to_vec(), ..Default::default() });
    } else if let Some(f) = kat.felder.iter_mut().find(|f| f.kennung == rueck.feld && f.art == Feldart::Auswahl) {
        rueck.optionen_dazu = werte.iter().filter(|w| !f.optionen.contains(w)).cloned().collect();
        f.optionen.extend(rueck.optionen_dazu.iter().cloned());
    }
    // Reihenfolge: Feld, Artikel, zuletzt die leere Unter-Kategorie weg.
    bereich.speichere_aufbau(&aufbau)?;
    if let Err(f) = trage_ein(&aufbau, verzeichnis, z, &mut rueck, [wert_bleibt, wert_weg]) {
        if let Ok(v) = frisch(verzeichnis) {
            let _ = nimm_zusammenlegung_zurueck(bereich, &v, &rueck);
        }
        return Err(f);
    }
    let kat = kategorie_mut(&mut aufbau, &z.kategorie)?;
    kat.unter.retain(|u| *u != z.weg);
    kat.symbole.remove(&z.weg);
    // Ein späterer Import findet die aufgelöste unter der bleibenden.
    kat.unter_frueher.insert(z.weg.clone(), z.bleibt.clone());
    kat.unter_frueher.remove(&z.bleibt);
    bereich.speichere_aufbau(&aufbau)?;
    Ok(rueck)
}

fn trage_ein(aufbau: &Aufbau, verzeichnis: &Verzeichnis, z: &Zusammenlegung, rueck: &mut Zusammenrueckweg, werte: [&str; 2]) -> Ergebnis<()> {
    for (unter, wert, umgehaengt) in [(&z.bleibt, werte[0], false), (&z.weg, werte[1], true)] {
        for k in artikel_in(verzeichnis, &z.kategorie, unter) {
            let datei = verzeichnis.datei(&k).ok_or_else(|| Fehler::ArtikelFehlt(k.to_string()))?;
            let mut a = Artikel::lies_datei(&datei)?;
            let gesetzt = !ist_gesetzt(&a, &rueck.feld);
            if !gesetzt && !umgehaengt {
                continue;
            }
            let vorher = a.kopf.felder.get(&rueck.feld).cloned();
            if gesetzt {
                a.kopf.felder.insert(rueck.feld.clone(), Feld::Einfach(Wert::Text(wert.to_string())));
            }
            if umgehaengt {
                a.kopf.unter = Some(z.bleibt.clone());
            }
            // Vor dem Schreiben gemerkt, damit auch ein halber Schritt zurückgeht.
            rueck.artikel.push(Rueckartikel { kennung: k.to_string(), umgehaengt, gesetzt, vorher });
            speichere_am_platz(verzeichnis.ordner(), aufbau, &mut a, &datei, umgehaengt)?;
        }
    }
    Ok(())
}

/// Stellt den Stand vor dem Zusammenlegen wieder her. Was seither sonst an
/// den Artikeln und am Aufbau geändert wurde, bleibt.
pub fn nimm_zusammenlegung_zurueck(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, r: &Zusammenrueckweg) -> Ergebnis<usize> {
    let mut aufbau = bereich.aufbau()?;
    let kat = kategorie_mut(&mut aufbau, &r.kategorie)?;
    if !kat.unter.contains(&r.weg) {
        kat.unter.insert(r.stelle.min(kat.unter.len()), r.weg.clone());
    }
    if let Some(s) = &r.symbol {
        kat.symbole.insert(r.weg.clone(), s.clone());
    }
    if kat.unter_frueher.get(&r.weg) == Some(&r.bleibt) {
        kat.unter_frueher.remove(&r.weg);
    }
    bereich.speichere_aufbau(&aufbau)?;
    let mut anzahl = 0;
    for x in &r.artikel {
        // Inzwischen gelöschte Artikel fehlen einfach.
        let Some(datei) = Kennung::parse(&x.kennung).ok().and_then(|k| verzeichnis.datei(&k)) else { continue };
        let mut a = Artikel::lies_datei(&datei)?;
        let zurueck = x.umgehaengt && a.kopf.typ == r.kategorie && a.kopf.unter.as_deref() == Some(r.bleibt.as_str());
        if x.gesetzt {
            match &x.vorher {
                Some(f) => a.kopf.felder.insert(r.feld.clone(), f.clone()),
                None => a.kopf.felder.remove(&r.feld),
            };
        }
        if zurueck {
            a.kopf.unter = Some(r.weg.clone());
        }
        speichere_am_platz(verzeichnis.ordner(), &aufbau, &mut a, &datei, zurueck)?;
        anzahl += 1;
    }
    // Das Feld und seine neuen Möglichkeiten fallen wieder weg, außer andere
    // Artikel nutzen sie inzwischen.
    let unsere = |k: &str| r.artikel.iter().any(|x| x.gesetzt && x.kennung == k);
    let genutzt: Vec<&String> = verzeichnis
        .eintraege()
        .filter(|e| e.typ == r.kategorie && !unsere(e.kennung.als_str()))
        .flat_map(|e| e.such.felder.iter().filter(|(f, _)| *f == r.feld).flat_map(|(_, w)| w))
        .collect();
    let kat = kategorie_mut(&mut aufbau, &r.kategorie)?;
    if r.feld_neu && genutzt.is_empty() {
        kat.felder.retain(|f| f.kennung != r.feld);
    } else if let Some(f) = kat.felder.iter_mut().find(|f| f.kennung == r.feld) {
        f.optionen.retain(|o| !r.optionen_dazu.contains(o) || genutzt.contains(&o));
    }
    bereich.speichere_aufbau(&aufbau)?;
    Ok(anzahl)
}
