//! Artikel im Papierkorb und „Artikel leeren“.
//!
//! Liegt ein Artikel im Papierkorb, zeigen Verweise auf ihn einen Hinweis,
//! und im Stammbaum steht er blass da. Wird er endgültig gelöscht, bleibt er
//! in jedem Stammbaum als Platzhalter mit seinem Namen, seinen Linien und
//! seinem Rahmen stehen.
//!
//! „Artikel leeren“ nimmt nur den Haupttext: alle Absätze, die zu keinem
//! Beitrag gehören. Die ganze Datei, wie sie vorher war, liegt danach als
//! „Früherer Text“ im Papierkorb und lässt sich zurückholen.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use super::Wiki;
use super::stammbaum::PLATZHALTER;
use crate::ablage;
use crate::artikel::kopf::{AbsatzAngaben, Baumlinie};
use crate::artikel::{Absatz, Artikel};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};
use crate::papierkorb::Art;
use crate::sicht::Sicht;

/// Die Ebene einer Überschrift (`## Titel` hat 2), sonst `None`.
fn ueberschrift(text: &str) -> Option<usize> {
    let t = text.trim_start();
    let n = t.chars().take_while(|c| *c == '#').count();
    (1..=6).contains(&n).then_some(n).filter(|_| t[n..].is_empty() || t[n..].starts_with([' ', '\t']))
}

/// Für jeden Absatz die Stelle des Absatzes, mit dem sein Beitrag beginnt;
/// `None` für den Haupttext. Ein Beitrag reicht bis zum nächsten Beitrag
/// oder zur nächsten mindestens gleich hohen Überschrift.
pub fn beitraege(artikel: &Artikel) -> Vec<Option<usize>> {
    let mut aus = Vec::with_capacity(artikel.absaetze.len());
    let mut offen: Option<(usize, usize)> = None;
    for (i, a) in artikel.absaetze.iter().enumerate() {
        let ist_beitrag = a.id.as_ref().and_then(|id| artikel.kopf.absaetze.get(id)).is_some_and(|x| x.beitrag);
        let ebene = ueberschrift(&a.text);
        if ist_beitrag {
            offen = Some((i, ebene.unwrap_or(99)));
        } else if let (Some((_, grenze)), Some(e)) = (offen, ebene)
            && e <= grenze
        {
            offen = None;
        }
        aus.push(offen.map(|(start, _)| start));
    }
    aus
}

/// Ob der Artikel Haupttext hat, der sich zu leeren lohnt.
fn hat_haupttext(artikel: &Artikel) -> bool {
    artikel.absaetze.iter().zip(beitraege(artikel)).any(|(a, b)| b.is_none() && !a.text.trim().is_empty())
}

impl Wiki<'_> {
    /// Die Artikel im Papierkorb: Kennung → (Titel, Datei).
    fn geloeschte(&self) -> &HashMap<String, (String, PathBuf)> {
        self.geloescht.get_or_init(|| {
            let mut aus = HashMap::new();
            let Some(korb) = &self.korb else { return aus };
            for (_, kennung, name, datei) in korb.artikel() {
                // Ältere Einträge kennen ihre Kennung nicht: dann aus der Datei.
                let kennung = kennung.or_else(|| Artikel::lies_datei(&datei).ok().map(|a| a.kopf.id.als_str().to_string()));
                if let Some(k) = kennung {
                    aus.insert(k, (name, datei));
                }
            }
            aus
        })
    }

    /// Titel und Datei eines Artikels, der im Papierkorb liegt.
    pub fn im_papierkorb(&self, kennung: &str) -> Option<&(String, PathBuf)> {
        self.korb.as_ref()?;
        self.geloeschte().get(kennung)
    }

    fn korb(&self) -> Ergebnis<&crate::papierkorb::Papierkorb> {
        self.korb.as_ref().ok_or(Fehler::PapierkorbFehlt)
    }

    fn datei_von(&self, kennung: &str) -> Ergebnis<PathBuf> {
        Kennung::parse(kennung).ok().and_then(|k| self.verzeichnis.datei(&k)).ok_or_else(|| Fehler::ArtikelFehlt(kennung.to_string()))
    }

    /// Legt den ganzen Artikel, wie er jetzt ist, als „Früheren Text“ ab.
    fn lege_frueheren_text_ab(&self, kennung: &str, artikel: &Artikel, roh: &str) -> Ergebnis<String> {
        self.korb()?.lege_text_ab(&format!("Früherer Text von {}", artikel.kopf.titel), &format!("{kennung}.md"), roh, kennung)
    }

    /// Legt einen Artikel in den Papierkorb. Liefert den Eintrag darin.
    pub fn wirf_artikel_weg(&self, kennung: &str) -> Ergebnis<String> {
        let datei = self.datei_von(kennung)?;
        let titel = self.verzeichnis.finde_str(kennung).map_or_else(|| kennung.to_string(), |e| e.titel.clone());
        self.korb()?.wirf_artikel_weg(&datei, &titel, kennung)
    }

    /// Legt mehrere Artikel in den Papierkorb, ganz oder gar nicht: Scheitert
    /// einer, kommen die schon weggelegten zurück an ihren Platz und der Fehler
    /// wird gemeldet. Liefert die Einträge im Papierkorb.
    pub fn wirf_viele_weg(&self, kennungen: &[String]) -> Ergebnis<Vec<String>> {
        let mut weg: Vec<String> = Vec::new();
        for k in kennungen {
            match self.wirf_artikel_weg(k) {
                Ok(id) => weg.push(id),
                Err(f) => {
                    let korb = self.korb()?;
                    for id in weg.iter().rev() {
                        let _ = korb.stelle_wieder_her(id);
                    }
                    return Err(f);
                }
            }
        }
        Ok(weg)
    }

    /// Leert den Haupttext eines Artikels. Beiträge und alle Angaben bleiben.
    /// Liefert den Eintrag im Papierkorb mit dem früheren Text, `None`, wenn
    /// es keinen Haupttext gab (dann ändert sich nichts).
    pub fn leere_text(&self, kennung: &str) -> Ergebnis<Option<String>> {
        let datei = self.datei_von(kennung)?;
        let roh = ablage::lies_text(&datei)?;
        let mut artikel = Artikel::lies(&roh)?;
        if !hat_haupttext(&artikel) {
            return Ok(None);
        }
        let id = self.lege_frueheren_text_ab(kennung, &artikel, &roh)?;
        let behalten = beitraege(&artikel);
        let mut i = 0;
        artikel.absaetze.retain(|_| {
            i += 1;
            behalten[i - 1].is_some()
        });
        artikel.kopf.inhalt_geaendert = Some(crate::artikel::kopf::jetzt());
        if let Err(f) = artikel.speichere_datei(&datei) {
            let _ = self.korb()?.loesche_endgueltig(&id);
            return Err(f);
        }
        Ok(Some(id))
    }

    /// Legt den Haupttext, wie er jetzt im Wiki steht, in den Papierkorb, ohne
    /// den Artikel zu ändern (0.6.11). Der Editor ruft das, bevor „Fertig“ einen
    /// geleerten oder ganz ersetzten Haupttext speichert. `None` ohne Haupttext.
    pub fn sichere_text(&self, kennung: &str) -> Ergebnis<Option<String>> {
        let datei = self.datei_von(kennung)?;
        let roh = ablage::lies_text(&datei)?;
        let artikel = Artikel::lies(&roh)?;
        if !hat_haupttext(&artikel) {
            return Ok(None);
        }
        self.lege_frueheren_text_ab(kennung, &artikel, &roh).map(Some)
    }

    /// Holt einen früheren Text in seinen Artikel zurück. Der Haupttext, der
    /// jetzt dasteht, wandert dafür seinerseits in den Papierkorb. Beiträge
    /// bleiben, wie sie jetzt sind. Liefert die Kennung des Artikels.
    pub fn setze_text_zurueck(&self, id: &str) -> Ergebnis<String> {
        let korb = self.korb()?;
        let (art, kennung) = korb.art_von(id)?;
        let kennung = kennung.filter(|_| art == Art::Text).ok_or(Fehler::PapierkorbFehlt)?;
        let alt = Artikel::lies(&korb.text_von(id)?)?;
        let datei = self.datei_von(&kennung)?;
        let roh = ablage::lies_text(&datei)?;
        let mut jetzt = Artikel::lies(&roh)?;
        if hat_haupttext(&jetzt) {
            self.lege_frueheren_text_ab(&kennung, &jetzt, &roh)?;
        }

        // Die Beiträge, wie sie jetzt sind, nach ihrem ersten Absatz.
        let mut laeufe: Vec<(Option<AbsatzId>, Vec<Absatz>)> = Vec::new();
        let mut zuletzt = None;
        for (a, b) in jetzt.absaetze.iter().zip(beitraege(&jetzt)) {
            let Some(start) = b else { continue };
            if zuletzt != Some(start) {
                laeufe.push((jetzt.absaetze[start].id.clone(), Vec::new()));
                zuletzt = Some(start);
            }
            if let Some((_, teile)) = laeufe.last_mut() {
                teile.push(a.clone());
            }
        }
        let mut angaben: std::collections::BTreeMap<AbsatzId, AbsatzAngaben> = Default::default();
        let mut neu: Vec<Absatz> = Vec::new();
        let mut genommen = HashSet::new();
        let alte_beitraege = beitraege(&alt);
        for (i, a) in alt.absaetze.iter().enumerate() {
            match alte_beitraege[i] {
                None => {
                    if let Some(x) = a.id.as_ref().and_then(|id| alt.kopf.absaetze.get(id)) {
                        angaben.insert(a.id.clone().expect("geprüft"), x.clone());
                    }
                    neu.push(a.clone());
                }
                // Ein Beitrag steht da, wo er früher stand, aber so, wie er jetzt ist.
                Some(start) if start == i => {
                    if let Some(n) = laeufe.iter().position(|(k, _)| *k == a.id && a.id.is_some())
                        && genommen.insert(n)
                    {
                        neu.extend(laeufe[n].1.iter().cloned());
                    }
                }
                Some(_) => {}
            }
        }
        // Beiträge, die erst nach dem Leeren dazukamen, stehen am Ende.
        for (n, (_, teile)) in laeufe.iter().enumerate() {
            if !genommen.contains(&n) {
                neu.extend(teile.iter().cloned());
            }
        }
        for a in &neu {
            if let Some(x) = a.id.as_ref().and_then(|id| jetzt.kopf.absaetze.get(id))
                && !angaben.contains_key(a.id.as_ref().expect("geprüft"))
            {
                angaben.insert(a.id.clone().expect("geprüft"), x.clone());
            }
        }
        jetzt.absaetze = neu;
        jetzt.kopf.absaetze = angaben;
        jetzt.kopf.inhalt_geaendert = Some(crate::artikel::kopf::jetzt());
        jetzt.speichere_datei(&datei)?;
        korb.loesche_endgueltig(id)?;
        Ok(kennung)
    }

    /// Nach dem endgültigen Löschen eines Artikels: In jedem Stammbaum wird
    /// er zum Platzhalter mit seinem Namen, seinen Linien und seinem Rahmen.
    /// War er nicht für alle sichtbar, ist es der Platzhalter auch nicht.
    /// Liefert die Zahl der geänderten Bäume.
    pub fn mache_zu_platzhalter(&self, artikel: &Artikel) -> Ergebnis<usize> {
        let kennung = artikel.kopf.id.als_str().to_string();
        let baeume: Vec<String> = self
            .verzeichnis
            .eintraege()
            .filter(|e| e.such.stammbaum.as_ref().is_some_and(|(_, personen)| personen.contains(&kennung)))
            .map(|e| e.kennung.als_str().to_string())
            .collect();
        let mut geaendert = 0;
        for baum in baeume {
            let neu = self.aendere_artikel(&baum, |a| {
                let Some(b) = a.kopf.stammbaum.as_mut() else { return false };
                let Some(pos) = b.personen.iter().position(|p| p.id == kennung) else { return false };
                let mut pid = format!("{PLATZHALTER}{kennung}");
                while b.personen.iter().any(|p| p.id == pid) {
                    pid.push('x');
                }
                let ids: HashSet<String> = b.personen.iter().map(|p| p.id.clone()).collect();
                let p = &mut b.personen[pos];
                p.id = pid.clone();
                p.name = Some(artikel.kopf.titel.clone());
                p.rahmen = artikel.kopf.rahmen.clone().filter(|r| !r.trim().is_empty());
                if artikel.kopf.sicht != Sicht::Alle {
                    // Zwei verschiedene Freigaben: im Zweifel sieht ihn niemand.
                    p.sicht = Some(match p.sicht.take() {
                        Some(s) if s != Sicht::Alle && s != artikel.kopf.sicht => Sicht::Spielleiter,
                        _ => artikel.kopf.sicht.clone(),
                    });
                }
                for l in &mut b.linien {
                    if l.von == kennung {
                        l.von = pid.clone();
                    }
                    if l.nach == kennung {
                        l.nach = pid.clone();
                    }
                }
                // Eine Person im Baum: als Artikel oder schon als Platzhalter,
                // weil sie vorher endgültig gelöscht wurde.
                let im_baum = |ziel: &str| -> Option<String> {
                    if ids.contains(ziel) {
                        return Some(ziel.to_string());
                    }
                    let platz = format!("{PLATZHALTER}{ziel}");
                    ids.iter().find(|i| i.starts_with(&platz) && i[platz.len()..].chars().all(|c| c == 'x')).cloned()
                };
                let mut neue: Vec<Baumlinie> = Vec::new();
                // Linien, die beim gelöschten Artikel standen …
                for bz in &artikel.kopf.beziehungen {
                    let ziel = bz.ziel.als_str();
                    if ziel == kennung {
                        continue;
                    }
                    if let Some(nach) = im_baum(ziel) {
                        neue.push(Baumlinie { von: pid.clone(), art: bz.art.clone(), nach, name: bz.name.clone(), sicht: bz.sicht.clone() });
                    }
                }
                // … und die, die bei den anderen auf ihn zeigen. Liegt der
                // andere selbst im Papierkorb, zählen seine Angaben dort.
                for andere in ids.iter().filter(|i| **i != kennung) {
                    let beziehungen: Vec<_> = match self.verzeichnis.finde_str(andere) {
                        Some(e) => e.such.beziehungen.clone(),
                        None => match self.im_papierkorb(andere).and_then(|(_, datei)| Artikel::lies_datei(datei).ok()) {
                            Some(a) => a.kopf.beziehungen,
                            None => continue,
                        },
                    };
                    for bz in beziehungen.iter().filter(|bz| bz.ziel.als_str() == kennung) {
                        neue.push(Baumlinie { von: andere.clone(), art: bz.art.clone(), nach: pid.clone(), name: bz.name.clone(), sicht: bz.sicht.clone() });
                    }
                }
                // Nichts doppelt: Eine Linie, die schon so dasteht, kommt nicht noch einmal.
                for l in neue {
                    let gleich = |x: &Baumlinie| x.art == l.art && x.name == l.name && ((x.von == l.von && x.nach == l.nach) || (x.von == l.nach && x.nach == l.von));
                    if !b.linien.iter().any(gleich) {
                        b.linien.push(l);
                    }
                }
                true
            })?;
            geaendert += usize::from(neu);
        }
        Ok(geaendert)
    }
}
