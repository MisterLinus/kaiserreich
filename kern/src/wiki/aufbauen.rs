//! Den Aufbau eines Arbeitsbereichs in der App pflegen: Kategorien,
//! Unter-Kategorien, Felder und Symbole, dazu Artikel in Mengen
//! umhängen.
//!
//! Die meisten Änderungen betreffen nur `aufbau.toml`. Wo Artikel betroffen
//! wären, gelten Regeln: Eine Kategorie oder Unter-Kategorie lässt sich nur
//! leer löschen. Wird eine Kategorie umbenannt, merkt sie sich den alten
//! Namen, damit ein späterer Kanka-Import sie wiederfindet, und ihr Ordner
//! zieht mit um. Wird eine Unter-Kategorie umbenannt, bekommen ihre Artikel
//! den neuen Namen. Ein gelöschtes Feld lässt die Werte in den Artikeln stehen.

use std::collections::{BTreeMap, HashMap};

use super::schreiben::speichere_am_platz;
use super::verzeichnis::Verzeichnis;
use crate::artikel::Artikel;
use crate::aufbau::Aufbau;
use crate::dateiname::dateiname;
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::sicht::Sicht;

/// Wie viele Artikel je Kategorie und je (Kategorie, Unter-Kategorie) es gibt.
fn zaehle(verzeichnis: &Verzeichnis) -> (HashMap<String, usize>, HashMap<(String, String), usize>) {
    let mut je_typ = HashMap::new();
    let mut je_unter = HashMap::new();
    for e in verzeichnis.eintraege() {
        *je_typ.entry(e.typ.clone()).or_default() += 1;
        if let Some(u) = &e.unter {
            *je_unter.entry((e.typ.clone(), u.clone())).or_default() += 1;
        }
    }
    (je_typ, je_unter)
}

/// Übernimmt einen in der App geänderten Aufbau. Liefert, was gespeichert wurde.
/// `vorher` ist der Stand, von dem die Änderung ausging. Gilt inzwischen ein
/// anderer, etwa aus einem zweiten Fenster, wird nichts überschrieben.
pub fn uebernimm_aufbau(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, vorher: Option<&Aufbau>, mut neu: Aufbau) -> Ergebnis<Aufbau> {
    let alt = bereich.aufbau()?;
    if vorher.is_some_and(|v| *v != alt) {
        return Err(Fehler::AufbauInzwischenAnders);
    }
    // Neue Kategorien und Felder bekommen ihre Kennung aus dem Namen.
    let mut vergeben: Vec<String> = neu.kategorien.iter().map(|k| k.kennung.clone()).filter(|k| !k.is_empty()).collect();
    for k in neu.kategorien.iter_mut().filter(|k| k.kennung.is_empty()) {
        k.kennung = neue_kennung(&k.name, &vergeben.iter().map(String::as_str).collect::<Vec<_>>());
        vergeben.push(k.kennung.clone());
    }
    for k in &mut neu.kategorien {
        let mut felder: Vec<String> = k.felder.iter().map(|f| f.kennung.clone()).filter(|f| !f.is_empty()).collect();
        for f in k.felder.iter_mut().filter(|f| f.kennung.is_empty()) {
            f.kennung = neue_kennung(&f.name, &felder.iter().map(String::as_str).collect::<Vec<_>>());
            felder.push(f.kennung.clone());
        }
    }
    let (je_typ, je_unter) = zaehle(verzeichnis);
    for k in &alt.kategorien {
        let anzahl = je_typ.get(&k.kennung).copied().unwrap_or(0);
        let Some(n) = neu.kategorien.iter_mut().find(|n| n.kennung == k.kennung) else {
            if anzahl > 0 {
                return Err(Fehler::KategorieNichtLeer { name: k.name.clone(), anzahl });
            }
            continue;
        };
        for u in &k.unter {
            let drin = je_unter.get(&(k.kennung.clone(), u.clone())).copied().unwrap_or(0);
            if drin > 0 && !n.unter.contains(u) {
                return Err(Fehler::KategorieNichtLeer { name: format!("{} › {u}", k.name), anzahl: drin });
            }
        }
        // Umbenannt: alten Namen merken (für Importe) und den Ordner mitnehmen.
        if n.name.trim() != k.name {
            n.name = n.name.trim().to_string();
            if !n.frueher.iter().any(|f| f.eq_ignore_ascii_case(&k.name)) {
                n.frueher.push(k.name.clone());
            }
            n.frueher.retain(|f| !f.eq_ignore_ascii_case(&n.name));
            let von = verzeichnis.ordner().join(dateiname(&k.name));
            let nach = verzeichnis.ordner().join(dateiname(&n.name));
            if von.is_dir() && !nach.exists() && von != nach {
                crate::ablage::benenne_um(&von, &nach).map_err(Fehler::datei(&von))?;
            }
        }
        // Symbole verschwundener Unter-Kategorien braucht es nicht mehr.
        let unter = n.unter.clone();
        n.symbole.retain(|u, _| unter.contains(u));
    }
    bereich.speichere_aufbau(&neu)?;
    bereich.aufbau()
}

/// Benennt eine Unter-Kategorie um. Ihre Artikel bekommen den neuen Namen und
/// ziehen in den passenden Ordner. Liefert, wie viele Artikel es waren.
pub fn benenne_unter_um(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, typ: &str, alt: &str, neu: &str) -> Ergebnis<usize> {
    let neu = neu.split_whitespace().collect::<Vec<_>>().join(" ");
    if neu.is_empty() {
        return Err(Fehler::NameLeer);
    }
    let mut aufbau = bereich.aufbau()?;
    let kat = aufbau.kategorien.iter_mut().find(|k| k.kennung == typ).ok_or_else(|| Fehler::AufbauUngueltig(format!("Die Kategorie „{typ}“ gibt es nicht.")))?;
    if alt == neu {
        return Ok(0);
    }
    if kat.unter.iter().any(|u| u == &neu) {
        return Err(Fehler::AufbauUngueltig(format!("Die Unter-Kategorie „{neu}“ gibt es in {} schon.", kat.name)));
    }
    match kat.unter.iter_mut().find(|u| *u == alt) {
        Some(u) => *u = neu.clone(),
        None => kat.unter.push(neu.clone()),
    }
    if let Some(s) = kat.symbole.remove(alt) {
        kat.symbole.insert(neu.clone(), s);
    }
    // Für spätere Importe: der alte Name zeigt auf den neuen, auch über Ketten hinweg.
    for ziel in kat.unter_frueher.values_mut().filter(|z| *z == alt) {
        *ziel = neu.clone();
    }
    kat.unter_frueher.insert(alt.to_string(), neu.clone());
    kat.unter_frueher.remove(&neu);
    bereich.speichere_aufbau(&aufbau)?;

    let betroffen: Vec<Kennung> = verzeichnis.eintraege().filter(|e| e.typ == typ && e.unter.as_deref() == Some(alt)).map(|e| e.kennung.clone()).collect();
    haenge_um(&aufbau, verzeichnis, &betroffen, typ, Some(&neu))
}

/// Hängt Artikel in eine andere Kategorie oder Unter-Kategorie. Liefert, wie
/// viele es waren.
pub fn verschiebe_artikel(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, kennungen: &[String], typ: &str, unter: Option<&str>) -> Ergebnis<usize> {
    let aufbau = bereich.aufbau()?;
    if aufbau.kategorie(typ).is_none() {
        return Err(Fehler::AufbauUngueltig(format!("Die Kategorie „{typ}“ gibt es nicht.")));
    }
    let kennungen: Vec<Kennung> = kennungen.iter().map(|k| Kennung::parse(k)).collect::<Ergebnis<_>>()?;
    haenge_um(&aufbau, verzeichnis, &kennungen, typ, unter.map(str::trim).filter(|u| !u.is_empty()))
}

pub(super) fn haenge_um(aufbau: &Aufbau, verzeichnis: &Verzeichnis, kennungen: &[Kennung], typ: &str, unter: Option<&str>) -> Ergebnis<usize> {
    let mut anzahl = 0;
    for kennung in kennungen {
        let datei = verzeichnis.datei(kennung).ok_or_else(|| Fehler::ArtikelFehlt(kennung.als_str().to_string()))?;
        let mut a = Artikel::lies_datei(&datei)?;
        if a.kopf.typ == typ && a.kopf.unter.as_deref() == unter {
            continue;
        }
        a.kopf.typ = typ.to_string();
        a.kopf.unter = unter.map(str::to_string);
        speichere_am_platz(verzeichnis.ordner(), aufbau, &mut a, &datei, true)?;
        anzahl += 1;
    }
    Ok(anzahl)
}

/// Setzt die Sichtbarkeit vieler Artikel auf einmal (Mehrfachauswahl,
/// Schritt 9). Text, Absätze, Felder und Beziehungen bleiben, wie sie sind.
/// Liefert die alten Werte in derselben Reihenfolge, damit Strg+Z sie
/// zurückholen kann.
pub fn setze_sichten(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis, sichten: &[(String, Sicht)]) -> Ergebnis<Vec<(String, Sicht)>> {
    let aufbau = bereich.aufbau()?;
    let mut alt = Vec::with_capacity(sichten.len());
    for (k, sicht) in sichten {
        let kennung = Kennung::parse(k)?;
        let datei = verzeichnis.datei(&kennung).ok_or_else(|| Fehler::ArtikelFehlt(k.clone()))?;
        let mut a = Artikel::lies_datei(&datei)?;
        alt.push((k.clone(), a.kopf.sicht.clone()));
        if &a.kopf.sicht == sicht {
            continue;
        }
        a.kopf.sicht = sicht.clone();
        speichere_am_platz(verzeichnis.ordner(), &aufbau, &mut a, &datei, false)?;
    }
    Ok(alt)
}

/// Sorgt dafür, dass „Stammbäume“ eine Unter-Kategorie der Familien ist.
/// Stand sie bisher in einer anderen Kategorie, ziehen ihre Bäume mit um und
/// sie verschwindet dort. Ohne Kategorie „Familien“ bleibt alles, wie es ist.
/// Liefert, wie viele Bäume umgezogen sind.
pub fn stammbaeume_zu_familien(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis) -> Ergebnis<usize> {
    use super::stammbaum::UNTER;
    use super::suche::grundform;
    let mut aufbau = bereich.aufbau()?;
    let Some(familien) = aufbau
        .kategorien
        .iter()
        .find(|k| k.kennung == super::familien::FAMILIEN)
        .or_else(|| aufbau.kategorien.iter().find(|k| grundform(&k.name) == grundform("Familien")))
        .map(|k| k.kennung.clone())
    else {
        return Ok(0);
    };
    let ziel = grundform(UNTER);
    let mut geaendert = false;
    let mut alte: Vec<(String, String)> = Vec::new();
    for k in &mut aufbau.kategorien {
        if k.kennung == familien {
            if !k.unter.iter().any(|u| grundform(u) == ziel) {
                k.unter.push(UNTER.to_string());
                geaendert = true;
            }
            continue;
        }
        if let Some(i) = k.unter.iter().position(|u| grundform(u) == ziel) {
            let u = k.unter.remove(i);
            k.symbole.remove(&u);
            alte.push((k.kennung.clone(), u));
            geaendert = true;
        }
    }
    if !geaendert {
        return Ok(0);
    }
    let unter = aufbau.kategorie(&familien).and_then(|k| k.unter.iter().find(|u| grundform(u) == ziel).cloned()).unwrap_or_else(|| UNTER.to_string());
    // Erst die Bäume umhängen, dann den Aufbau speichern: so bleibt keine Unter-Kategorie mit Artikeln zurück.
    let betroffen: Vec<Kennung> = verzeichnis
        .eintraege()
        .filter(|e| alte.iter().any(|(t, u)| &e.typ == t && e.unter.as_deref() == Some(u.as_str())))
        .map(|e| e.kennung.clone())
        .collect();
    let anzahl = haenge_um(&aufbau, verzeichnis, &betroffen, &familien, Some(&unter))?;
    bereich.speichere_aufbau(&aufbau)?;
    Ok(anzahl)
}

/// Sorgt dafür, dass es die Unter-Kategorie „Historikbäume“ gibt, in der
/// genannten Kategorie (die der Kalender). Liefert, ob sie neu ist.
pub fn historik_unter(bereich: &Arbeitsbereich, kategorie: &str) -> Ergebnis<bool> {
    use super::historik::UNTER;
    use super::suche::grundform;
    let mut aufbau = bereich.aufbau()?;
    let ziel = grundform(UNTER);
    if aufbau.kategorien.iter().any(|k| k.unter.iter().any(|u| grundform(u) == ziel)) {
        return Ok(false);
    }
    let Some(k) = aufbau.kategorien.iter_mut().find(|k| k.kennung == kategorie) else { return Ok(false) };
    k.unter.push(UNTER.to_string());
    bereich.speichere_aufbau(&aufbau)?;
    Ok(true)
}

/// Eine freie Kennung für eine neue Kategorie oder ein neues Feld, aus dem Namen.
pub fn neue_kennung(name: &str, vergeben: &[&str]) -> String {
    let mut k = String::new();
    for c in name.trim().to_lowercase().chars() {
        match c {
            'ä' => k.push_str("ae"),
            'ö' => k.push_str("oe"),
            'ü' => k.push_str("ue"),
            'ß' => k.push_str("ss"),
            c if c.is_ascii_alphanumeric() => k.push(c),
            _ if !k.ends_with('-') && !k.is_empty() => k.push('-'),
            _ => {}
        }
    }
    let mut k: String = k.trim_end_matches('-').chars().take(30).collect();
    if k.is_empty() {
        k = "neu".into();
    }
    let basis = k.clone();
    let mut n = 2;
    while vergeben.contains(&k.as_str()) {
        k = format!("{basis}-{n}");
        n += 1;
    }
    k
}

/// Für die Oberfläche: der Aufbau mit der Zahl der Artikel je Kategorie und
/// Unter-Kategorie, damit sie weiß, was sich löschen lässt.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Aufbaustand {
    pub aufbau: Aufbau,
    pub anzahl: BTreeMap<String, usize>,
    /// Schlüssel „kategorie/unter“.
    pub anzahl_unter: BTreeMap<String, usize>,
}

pub fn aufbaustand(bereich: &Arbeitsbereich, verzeichnis: &Verzeichnis) -> Ergebnis<Aufbaustand> {
    let (je_typ, je_unter) = zaehle(verzeichnis);
    Ok(Aufbaustand {
        aufbau: bereich.aufbau()?,
        anzahl: je_typ.into_iter().collect(),
        anzahl_unter: je_unter.into_iter().map(|((t, u), n)| (format!("{t}/{u}"), n)).collect(),
    })
}
