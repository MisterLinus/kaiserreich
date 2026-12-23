//! Interaktive Stammbäume.
//!
//! Ein Stammbaum ist ein Artikel (unter „Stammbäume“), in dessen Kopf steht,
//! wer im Baum steht und wo. Die Beziehungen stehen bei den Charakteren und
//! gelten so in jedem Baum; nur Linien zu Platzhaltern („unbekannte Mutter“)
//! stehen im Baum selbst. Ein Platzhalter lässt sich später in einen Artikel
//! umwandeln, seine Linien wandern dann zu den Charakteren.
//!
//! Beziehungsarten, deren Kennung auf `eltern` endet (Elternteil,
//! Adoptivelternteil, unehelicher Elternteil), ordnen den Baum nach
//! Generationen; ihr Gegenstück ist die Kind-Seite.

use std::collections::HashSet;

use serde::Serialize;

use super::suche::grundform;
use super::{Bezug, Kurz, Wiki, schreiben};
use crate::ablage;
use crate::artikel::Artikel;
use crate::artikel::kopf::{Baumlinie, Baumperson, Beziehung, Stammbaum, jetzt};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::sicht::Sicht;
use crate::zeit::Zeitraum;

/// So beginnt die Kennung eines Platzhalters.
pub const PLATZHALTER: &str = "platz-";
/// Die Unter-Kategorie, in der neue Stammbäume landen.
pub const UNTER: &str = "Stammbäume";

pub fn ist_platzhalter(id: &str) -> bool {
    id.starts_with(PLATZHALTER)
}

/// Die Art beschreibt einen Elternteil.
pub fn ist_elternart(art: &str) -> bool {
    art.ends_with("eltern")
}

/// Der Baum zum Anzeigen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Baumansicht {
    pub kennung: String,
    pub titel: String,
    /// So, wie er gespeichert ist; die Oberfläche schickt ihn geändert zurück.
    pub roh: Stammbaum,
    pub familie: Option<Bezug>,
    /// Das Wappen der Familie (ihr Bild), groß über dem Baum.
    pub wappen: Option<String>,
    pub personen: Vec<Baumknoten>,
    pub linien: Vec<Baumverbindung>,
    pub arten: Vec<Linienart>,
    /// Die Verweis-Pfeile: Hier geht es in einem anderen Baum weiter.
    pub verweise: Vec<Baumpfeil>,
    /// Alle Stammbäume der Welt, als Ziele für einen Verweis-Pfeil.
    pub baeume: Vec<Baumziel>,
}

/// Ein Verweis-Pfeil unter einer Person oder einem Paar.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Baumpfeil {
    pub personen: Vec<String>,
    pub baum: String,
    /// Der Titel des Zielbaums, sonst ein Hinweis, dass er fehlt.
    pub titel: String,
    /// Wappen der Familie des Zielbaums.
    pub wappen: Option<String>,
    /// Der Zielbaum ist gelöscht (nur die Spielleitung sieht den Pfeil dann).
    pub fehlt: bool,
}

/// Ein Stammbaum als mögliches Ziel eines Verweises.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Baumziel {
    pub kennung: String,
    pub titel: String,
    pub familie: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Baumknoten {
    pub id: String,
    pub titel: String,
    pub platzhalter: bool,
    pub artikel: Option<Kurz>,
    /// Der Rahmen, der gilt.
    pub rahmen: String,
    /// Der eigene Rahmen des Charakters, wenn er einen hat.
    pub eigener_rahmen: Option<String>,
    pub x: f64,
    pub y: f64,
    /// Glaube, Organisation, Volk und andere Felder mit `im_stammbaum`.
    pub symbole: Vec<Baumsymbol>,
    /// Das Haus der Person mit seinem Wappen; bei Eingeheirateten das Geburtshaus.
    pub haus: Option<Baumsymbol>,
    /// Der Artikel liegt im Papierkorb: Die Karte steht blass da.
    pub im_papierkorb: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Baumsymbol {
    pub feld: String,
    pub kennung: String,
    pub titel: String,
    pub bild: Option<String>,
}

/// Eine Linie im Baum, in fester Richtung: `nach` ist für `von` die `art`.
/// Bei Eltern-Linien ist `nach` der Elternteil und `von` das Kind.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Baumverbindung {
    pub von: String,
    pub art: String,
    pub artname: String,
    pub nach: String,
    pub name: Option<String>,
    pub eltern: bool,
    pub nur_spielleitung: bool,
    /// Wer die geheime Linie trotzdem sieht (Schritt 9).
    pub freigabe: Option<crate::sicht::Freigabe>,
    /// Die Linie steht im Baum (zu einem Platzhalter), nicht bei einem Charakter.
    pub im_baum: bool,
    /// Der Zeitraum der Beziehung, damit er beim Lösen und Zurücknehmen
    /// erhalten bleibt. Nur für die Spielleitung.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zeit: Option<Zeitraum>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Linienart {
    pub kennung: String,
    pub name: String,
    pub gegenstueck: Option<String>,
    pub frei: bool,
    pub eltern: bool,
}

/// Was eine gelöste Linie mitbrachte.
#[derive(Debug, Default)]
struct Geloest {
    geheim: bool,
    /// Jeder Zeitraum einmal, etwa bei zwei Ehen derselben Personen.
    zeiten: Vec<Zeitraum>,
}

/// Der Schlüssel einer Linie, unabhängig davon, von welcher Seite sie
/// gespeichert ist.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Schluessel {
    art: String,
    a: String,
    b: String,
    name: Option<String>,
}

impl Wiki<'_> {
    fn gegenstueck(&self, art: &str) -> Option<&str> {
        self.aufbau.beziehungsarten.iter().find(|a| a.kennung == art).and_then(|a| a.gegenstueck.as_deref())
    }

    /// Bringt eine Beziehung in feste Richtung: Eltern-Arten bleiben bei der
    /// Kind-Seite stehen, sonst gilt die Art mit der kleineren Kennung.
    fn richte(&self, von: &str, art: &str, nach: &str) -> (String, String, String) {
        if let Some(g) = self.gegenstueck(art) {
            let drehen = if ist_elternart(g) != ist_elternart(art) { ist_elternart(g) } else { g < art };
            if drehen {
                return (nach.to_string(), g.to_string(), von.to_string());
            }
        }
        (von.to_string(), art.to_string(), nach.to_string())
    }

    fn schluessel(&self, von: &str, art: &str, nach: &str, name: Option<&str>) -> Schluessel {
        let (mut a, art, mut b) = self.richte(von, art, nach);
        if self.gegenstueck(&art).is_none() && b < a {
            std::mem::swap(&mut a, &mut b);
        }
        let frei = self.aufbau.beziehungsarten.iter().any(|x| x.kennung == art && x.frei);
        let name = name.filter(|_| frei).map(|n| grundform(n.trim())).filter(|n| !n.is_empty());
        Schluessel { art, a, b, name }
    }

    fn artname(&self, art: &str) -> String {
        self.aufbau.beziehungsarten.iter().find(|a| a.kennung == art).map_or_else(|| art.to_string(), |a| a.name.clone())
    }

    pub(super) fn baum_lesen(&self, kennung: &str) -> Ergebnis<(std::path::PathBuf, Artikel, Stammbaum)> {
        let k = Kennung::parse(kennung).map_err(|_| Fehler::ArtikelFehlt(kennung.to_string()))?;
        // Über das Verzeichnis gelesen, damit der Sichtfilter greift (P-14).
        // Eine Sicht hat keinen Pfad; schreiben lässt sich über sie nichts.
        let artikel = self.verzeichnis.lies(&k)?;
        let datei = self.verzeichnis.datei(&k).unwrap_or_default();
        let baum = artikel.kopf.stammbaum.clone().ok_or_else(|| Fehler::AufbauUngueltig(format!("„{}“ ist kein Stammbaum.", artikel.kopf.titel)))?;
        Ok((datei, artikel, baum))
    }

    /// Ändert einen Artikel und speichert ihn, wenn sich etwas geändert hat.
    pub(super) fn aendere_artikel(&self, kennung: &str, f: impl FnOnce(&mut Artikel) -> bool) -> Ergebnis<bool> {
        let datei = Kennung::parse(kennung).ok().and_then(|k| self.verzeichnis.datei(&k)).ok_or_else(|| Fehler::ArtikelFehlt(kennung.to_string()))?;
        let mut artikel = Artikel::lies_datei(&datei)?;
        if !f(&mut artikel) {
            return Ok(false);
        }
        artikel.raeume_auf();
        // Beziehungen und Bäume sind kein Inhalt für „Kürzlich geändert“.
        if artikel.kopf.inhalt_geaendert.is_none() {
            artikel.kopf.inhalt_geaendert = Some(artikel.kopf.geaendert);
        }
        artikel.kopf.geaendert = jetzt();
        ablage::schreibe_atomar(&datei, artikel.schreibe()?.as_bytes())?;
        Ok(true)
    }

    /// Die Häuser (Familien), denen ein Artikel über ein Feld angehört.
    fn haeuser(&self, e: &super::verzeichnis::Eintrag) -> Vec<String> {
        let Some(typ) = self.familienkategorie() else { return Vec::new() };
        let mut aus: Vec<String> = Vec::new();
        for a in &e.such.angaben {
            if let Some(z) = self.verzeichnis.finde_str(&a.wert)
                && z.typ == typ
                && z.such.stammbaum.is_none()
                && !aus.contains(&a.wert)
            {
                aus.push(a.wert.clone());
            }
        }
        aus
    }

    /// Das Haus einer Person für ihr Wappen im Baum. Gehört sie mehreren an,
    /// gilt das Haus eines Elternteils (das Geburtshaus), sonst eines, das
    /// nicht die Familie des Baums ist (sie hat eingeheiratet).
    fn haus(&self, e: &super::verzeichnis::Eintrag, baumfamilie: Option<&str>) -> Option<Baumsymbol> {
        let haeuser = self.haeuser(e);
        let wahl = if haeuser.len() <= 1 {
            haeuser.first().cloned()
        } else {
            let von_eltern: Vec<String> = e
                .such
                .beziehungen
                .iter()
                .filter(|b| b.art == "eltern")
                .filter_map(|b| self.verzeichnis.finde(&b.ziel))
                .flat_map(|el| self.haeuser(el))
                .collect();
            haeuser
                .iter()
                .find(|h| von_eltern.contains(h))
                .or_else(|| haeuser.iter().find(|h| Some(h.as_str()) != baumfamilie))
                .or(haeuser.first())
                .cloned()
        }?;
        let z = self.verzeichnis.finde_str(&wahl)?;
        Some(Baumsymbol { feld: "Haus".into(), kennung: wahl.clone(), titel: z.titel.clone(), bild: self.bildpfad(&z.bild) })
    }

    /// Der Stammbaum zum Anzeigen.
    pub fn stammbaum(&self, kennung: &str) -> Ergebnis<Baumansicht> {
        let (_, artikel, baum) = self.baum_lesen(kennung)?;
        let ids: HashSet<&str> = baum.personen.iter().map(|p| p.id.as_str()).collect();
        let mut personen = Vec::new();
        let mut linien = Vec::new();
        let mut gesehen = HashSet::new();
        let mut linie = |w: &Self, von: &str, art: &str, nach: &str, name: Option<&String>, sicht: Option<&Sicht>, zeit: Option<&Zeitraum>, im_baum: bool, linien: &mut Vec<Baumverbindung>| {
            if von == nach || !ids.contains(von) || !ids.contains(nach) || !gesehen.insert(w.schluessel(von, art, nach, name.map(String::as_str))) {
                return;
            }
            let (von, art, nach) = w.richte(von, art, nach);
            linien.push(Baumverbindung {
                artname: w.artname(&art),
                eltern: ist_elternart(&art),
                von,
                art,
                nach,
                name: name.cloned(),
                nur_spielleitung: sicht.is_some_and(|s| *s != Sicht::Alle),
                freigabe: sicht.and_then(Sicht::freigabe),
                im_baum,
                zeit: zeit.filter(|_| !w.verzeichnis.ist_sicht()).cloned(),
            });
        };
        for p in &baum.personen {
            if ist_platzhalter(&p.id) {
                personen.push(Baumknoten {
                    id: p.id.clone(),
                    titel: p.name.clone().unwrap_or_else(|| "Unbekannt".into()),
                    platzhalter: true,
                    artikel: None,
                    rahmen: p.rahmen.clone().unwrap_or_else(|| baum.rahmen.clone()),
                    eigener_rahmen: p.rahmen.clone(),
                    x: p.x,
                    y: p.y,
                    symbole: Vec::new(),
                    haus: None,
                    im_papierkorb: false,
                });
                continue;
            }
            let Some(e) = self.verzeichnis.finde_str(&p.id) else {
                // Im Papierkorb: blass, mit Namen, Rahmen und Linien von damals.
                if let Some((titel, datei)) = self.im_papierkorb(&p.id) {
                    let alt = crate::artikel::Artikel::lies_datei(datei).ok();
                    for b in alt.iter().flat_map(|a| &a.kopf.beziehungen) {
                        linie(self, &p.id, &b.art, b.ziel.als_str(), b.name.as_ref(), b.sicht.as_ref(), b.zeit.as_ref(), false, &mut linien);
                    }
                    let eigener = alt.and_then(|a| a.kopf.rahmen).filter(|r| !r.is_empty());
                    personen.push(Baumknoten {
                        id: p.id.clone(),
                        titel: titel.clone(),
                        platzhalter: false,
                        artikel: None,
                        rahmen: eigener.clone().unwrap_or_else(|| baum.rahmen.clone()),
                        eigener_rahmen: eigener,
                        x: p.x,
                        y: p.y,
                        symbole: Vec::new(),
                        haus: None,
                        im_papierkorb: true,
                    });
                }
                continue;
            };
            for b in &e.such.beziehungen {
                linie(self, &p.id, &b.art, b.ziel.als_str(), b.name.as_ref(), b.sicht.as_ref(), b.zeit.as_ref(), false, &mut linien);
            }
            let mut symbole: Vec<Baumsymbol> = e
                .such
                .angaben
                .iter()
                .filter(|a| self.felddef(&e.typ, &a.feld).is_some_and(|d| d.im_stammbaum))
                .filter_map(|a| {
                    let z = self.verzeichnis.finde_str(&a.wert)?;
                    Some(Baumsymbol { feld: self.felddef(&e.typ, &a.feld).map_or_else(|| a.feld.clone(), |d| d.name.clone()), kennung: a.wert.clone(), titel: z.titel.clone(), bild: self.bildpfad(&z.bild) })
                })
                .collect();
            // Jedes Zeichen nur einmal, auch wenn es in mehreren Feldern steht
            // (Fall Garvius); dedup allein fing nur Nachbarn ab.
            let mut gesehen = HashSet::new();
            symbole.retain(|s| gesehen.insert(s.kennung.clone()));
            personen.push(Baumknoten {
                id: p.id.clone(),
                titel: e.titel.clone(),
                platzhalter: false,
                artikel: Some(self.kurz(e)),
                rahmen: e.such.rahmen.clone().filter(|r| !r.is_empty()).unwrap_or_else(|| baum.rahmen.clone()),
                eigener_rahmen: e.such.rahmen.clone(),
                x: p.x,
                y: p.y,
                symbole,
                haus: self.haus(e, baum.familie.as_ref().map(Kennung::als_str)),
                im_papierkorb: false,
            });
        }
        for l in &baum.linien {
            linie(self, &l.von, &l.art, &l.nach, l.name.as_ref(), l.sicht.as_ref(), None, true, &mut linien);
        }
        let verweise = baum
            .weiter
            .iter()
            .filter(|w| !w.personen.is_empty() && w.personen.iter().all(|p| ids.contains(p.as_str())))
            .filter_map(|w| match self.verzeichnis.finde(&w.baum) {
                Some(e) => {
                    let familie = e.such.stammbaum.as_ref().and_then(|(f, _)| f.clone());
                    let wappen = familie.as_deref().and_then(|f| self.verzeichnis.finde_str(f)).and_then(|f| self.bildpfad(&f.bild)).or_else(|| self.bildpfad(&e.bild));
                    Some(Baumpfeil { personen: w.personen.clone(), baum: w.baum.als_str().to_string(), titel: e.titel.clone(), wappen, fehlt: false })
                }
                // Spieler sehen einen Pfeil ins Nichts gar nicht.
                None if self.verzeichnis.ist_sicht() => None,
                None => Some(Baumpfeil { personen: w.personen.clone(), baum: w.baum.als_str().to_string(), titel: "Zielbaum fehlt".into(), wappen: None, fehlt: true }),
            })
            .collect();
        let mut baeume: Vec<Baumziel> = self
            .verzeichnis
            .eintraege()
            .filter(|e| e.kennung != artikel.kopf.id)
            .filter_map(|e| e.such.stammbaum.as_ref().map(|(f, _)| Baumziel { kennung: e.kennung.als_str().to_string(), titel: e.titel.clone(), familie: f.clone() }))
            .collect();
        baeume.sort_by(|a, b| super::vergleich(&a.titel, &b.titel));
        let mut baum = baum;
        // Ein Oberhaupt, das der Betrachter nicht sieht, verrät nichts: Der
        // Baum öffnet dann wie ohne Oberhaupt.
        if baum.oberhaupt.as_ref().is_some_and(|o| !personen.iter().any(|p| &p.id == o && !p.im_papierkorb)) {
            baum.oberhaupt = None;
        }
        Ok(Baumansicht {
            verweise,
            baeume,
            kennung: artikel.kopf.id.als_str().to_string(),
            titel: artikel.kopf.titel.clone(),
            familie: baum.familie.as_ref().and_then(|f| self.bezug(f)),
            wappen: baum.familie.as_ref().and_then(|f| self.verzeichnis.finde(f)).and_then(|e| self.bildpfad(&e.bild)),
            roh: baum,
            personen,
            linien,
            arten: self
                .aufbau
                .beziehungsarten
                .iter()
                .map(|a| Linienart { kennung: a.kennung.clone(), name: a.name.clone(), gegenstueck: a.gegenstueck.clone(), frei: a.frei, eltern: ist_elternart(&a.kennung) })
                .collect(),
        })
    }

    /// Speichert, wer im Baum steht und wo, den Standardrahmen und die
    /// Platzhalter. Linien zu Personen, die nicht mehr im Baum stehen, fallen weg.
    pub fn speichere_stammbaum(&self, kennung: &str, mut neu: Stammbaum) -> Ergebnis<()> {
        let mut gesehen = HashSet::new();
        neu.personen.retain(|p| !p.id.trim().is_empty() && gesehen.insert(p.id.clone()));
        neu.weiter.retain(|w| !w.personen.is_empty() && w.personen.iter().all(|p| gesehen.contains(p)));
        // Ein Oberhaupt, das nicht mehr im Baum steht, ist keines mehr.
        if neu.oberhaupt.as_ref().is_some_and(|o| !gesehen.contains(o)) {
            neu.oberhaupt = None;
        }
        neu.start = neu.start.filter(|s| s.brauchbar());
        neu.textgroesse = neu.textgroesse.map(|t| t.clamp(50, 200)).filter(|t| *t != 100);
        for p in &mut neu.personen {
            p.name = p.name.as_ref().map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
        }
        // Im Baum gespeichert werden Linien zu Platzhaltern und zu Personen im
        // Papierkorb; alle anderen stehen bei den Artikeln selbst.
        let ohne_datei = |k: &str| Kennung::parse(k).ok().and_then(|k| self.verzeichnis.datei(&k)).is_none();
        neu.linien.retain(|l| {
            gesehen.contains(&l.von) && gesehen.contains(&l.nach) && (ist_platzhalter(&l.von) || ist_platzhalter(&l.nach) || ohne_datei(&l.von) || ohne_datei(&l.nach))
        });
        self.baum_lesen(kennung)?;
        self.aendere_artikel(kennung, |a| {
            // Die Sicht einer Person kennt die Oberfläche nicht; sie bleibt.
            for p in neu.personen.iter_mut().filter(|p| p.sicht.is_none()) {
                p.sicht = a.kopf.stammbaum.iter().flat_map(|b| &b.personen).find(|x| x.id == p.id).and_then(|x| x.sicht.clone());
            }
            let alt = a.kopf.stammbaum.replace(neu.clone());
            alt.as_ref() != Some(&neu)
        })?;
        Ok(())
    }

    /// Knüpft eine Linie: `nach` ist für `von` die `art`. Zwischen zwei
    /// Charakteren steht sie danach beim Charakter `von` und gilt in jedem
    /// Baum; mit einem Platzhalter steht sie im Baum. Eine gleiche Linie
    /// wird ersetzt, etwa um sie geheim zu machen.
    pub fn knuepfe(&self, baum: &str, von: &str, art: &str, nach: &str, name: Option<&str>, geheim: bool) -> Ergebnis<()> {
        self.knuepfe_frei(baum, von, art, nach, name, geheim, None)
    }

    /// Wie [`Wiki::knuepfe`]; eine geheime Linie sehen die Spieler und
    /// Gruppen der Freigabe trotzdem (Schritt 9). Wird eine Linie ersetzt,
    /// bleibt ihr Zeitraum.
    #[allow(clippy::too_many_arguments)]
    pub fn knuepfe_frei(&self, baum: &str, von: &str, art: &str, nach: &str, name: Option<&str>, geheim: bool, freigabe: Option<&crate::sicht::Freigabe>) -> Ergebnis<()> {
        self.setze_linie(baum, von, art, nach, name, geheim, freigabe, None)
    }

    /// Knüpft eine Linie, die es noch nicht gibt. Steht sie schon da, bleibt
    /// sie, wie sie ist, und es kommt ein Fehler. `zeit` bringt den Zeitraum
    /// einer gelösten Linie zurück.
    #[allow(clippy::too_many_arguments)]
    pub fn knuepfe_neu(
        &self,
        baum: &str,
        von: &str,
        art: &str,
        nach: &str,
        name: Option<&str>,
        geheim: bool,
        freigabe: Option<&crate::sicht::Freigabe>,
        zeit: Option<Zeitraum>,
    ) -> Ergebnis<()> {
        let gesucht = self.schluessel(von, art, nach, name);
        let beim_charakter = [von, nach].into_iter().filter_map(|k| self.verzeichnis.finde_str(k)).any(|e| {
            e.such.beziehungen.iter().any(|b| self.schluessel(e.kennung.als_str(), &b.art, b.ziel.als_str(), b.name.as_deref()) == gesucht)
        });
        if beim_charakter || self.stammbaum(baum)?.linien.iter().any(|l| self.schluessel(&l.von, &l.art, &l.nach, l.name.as_deref()) == gesucht) {
            return Err(Fehler::AufbauUngueltig("Diese Linie gibt es schon. Sie bleibt, wie sie ist.".into()));
        }
        self.setze_linie(baum, von, art, nach, name, geheim, freigabe, zeit)
    }

    #[allow(clippy::too_many_arguments)]
    fn setze_linie(
        &self,
        baum: &str,
        von: &str,
        art: &str,
        nach: &str,
        name: Option<&str>,
        geheim: bool,
        freigabe: Option<&crate::sicht::Freigabe>,
        zeit: Option<Zeitraum>,
    ) -> Ergebnis<()> {
        let Some(artdef) = self.aufbau.beziehungsarten.iter().find(|a| a.kennung == art) else {
            return Err(Fehler::AufbauUngueltig(format!("Die Beziehungsart „{art}“ gibt es nicht.")));
        };
        if von == nach {
            return Err(Fehler::AufbauUngueltig("Eine Linie braucht zwei verschiedene Personen.".into()));
        }
        let im_baum = ist_platzhalter(von) || ist_platzhalter(nach);
        // Erst prüfen, ob sich die Linie eintragen lässt, dann die alte lösen.
        // Sonst wäre sie weg, etwa wenn `von` im Papierkorb liegt.
        if !im_baum {
            Kennung::parse(nach)?;
            Kennung::parse(von).ok().and_then(|k| self.verzeichnis.datei(&k)).ok_or_else(|| Fehler::ArtikelFehlt(von.to_string()))?;
        }
        let name = name.map(str::trim).filter(|n| !n.is_empty() && artdef.frei).map(str::to_string);
        let alt = self.nimm_linie(baum, von, art, nach, name.as_deref())?;
        let sicht = Sicht::nach_wahl(None, geheim, freigabe);
        if im_baum {
            let (_, _, mut b) = self.baum_lesen(baum)?;
            b.linien.push(Baumlinie { von: von.into(), art: art.into(), nach: nach.into(), name, sicht });
            self.aendere_artikel(baum, |a| {
                a.kopf.stammbaum = Some(b);
                true
            })?;
        } else {
            let ziel = Kennung::parse(nach)?;
            let mut zeiten: Vec<_> = alt.map(|a| a.zeiten).unwrap_or_default().into_iter().map(Some).collect();
            if zeiten.is_empty() {
                zeiten.push(zeit);
            }
            self.aendere_artikel(von, |a| {
                a.kopf.beziehungen.extend(zeiten.into_iter().map(|zeit| Beziehung { art: art.into(), ziel: ziel.clone(), name: name.clone(), zeit, sicht: sicht.clone() }));
                true
            })?;
        }
        Ok(())
    }

    /// Löst eine Linie, gleich von welcher Seite sie gespeichert ist.
    /// Liefert, ob es sie gab und ob sie geheim war.
    pub fn loese(&self, baum: &str, von: &str, art: &str, nach: &str, name: Option<&str>) -> Ergebnis<Option<bool>> {
        Ok(self.nimm_linie(baum, von, art, nach, name)?.map(|l| l.geheim))
    }

    fn nimm_linie(&self, baum: &str, von: &str, art: &str, nach: &str, name: Option<&str>) -> Ergebnis<Option<Geloest>> {
        let gesucht = self.schluessel(von, art, nach, name);
        let mut gefunden: Option<Geloest> = None;
        let mut merke = |sicht: Option<&Sicht>, zeit: Option<&Zeitraum>| {
            let g = gefunden.get_or_insert_default();
            g.geheim |= sicht.is_some_and(|s| *s != Sicht::Alle);
            if let Some(z) = zeit.filter(|z| !g.zeiten.contains(z)) {
                g.zeiten.push(z.clone());
            }
        };
        for traeger in [von, nach] {
            if ist_platzhalter(traeger) || self.verzeichnis.finde_str(traeger).is_none() {
                continue;
            }
            self.aendere_artikel(traeger, |a| {
                let vorher = a.kopf.beziehungen.len();
                a.kopf.beziehungen.retain(|b| {
                    let weg = self.schluessel(traeger, &b.art, b.ziel.als_str(), b.name.as_deref()) == gesucht;
                    if weg {
                        merke(b.sicht.as_ref(), b.zeit.as_ref());
                    }
                    !weg
                });
                a.kopf.beziehungen.len() != vorher
            })?;
        }
        if ist_platzhalter(von) || ist_platzhalter(nach) {
            self.aendere_artikel(baum, |a| {
                let Some(b) = a.kopf.stammbaum.as_mut() else { return false };
                let vorher = b.linien.len();
                b.linien.retain(|l| {
                    let weg = self.schluessel(&l.von, &l.art, &l.nach, l.name.as_deref()) == gesucht;
                    if weg {
                        merke(l.sicht.as_ref(), None);
                    }
                    !weg
                });
                b.linien.len() != vorher
            })?;
        }
        Ok(gefunden)
    }

    /// Setzt den eigenen Rahmen eines Charakters; ohne gilt der des Baumes.
    pub fn setze_rahmen(&self, kennung: &str, rahmen: Option<&str>) -> Ergebnis<()> {
        let rahmen = rahmen.map(str::trim).filter(|r| !r.is_empty()).map(str::to_string);
        self.aendere_artikel(kennung, |a| std::mem::replace(&mut a.kopf.rahmen, rahmen.clone()) != rahmen)?;
        Ok(())
    }

    /// Legt einen Stammbaum unter „Stammbäume“ an. Mit einer Familie stehen
    /// ihre Mitglieder zum Start darin, nebeneinander und noch ohne Linien.
    pub fn lege_stammbaum_an(&self, titel: &str, rahmen: &str, familie: Option<&str>) -> Ergebnis<Kennung> {
        let ziel = grundform(UNTER);
        let familien = self.familienkategorie().map(str::to_string);
        let (typ, unter) = self
            .aufbau
            .kategorien
            .iter()
            .filter(|k| familien.as_deref() == Some(k.kennung.as_str()))
            .chain(self.aufbau.kategorien.iter())
            .find_map(|k| k.unter.iter().find(|u| grundform(u) == ziel).map(|u| (k.kennung.clone(), u.clone())))
            .ok_or_else(|| Fehler::AufbauUngueltig(format!("Es gibt keine Unter-Kategorie „{UNTER}“. Lege sie unter „Kategorien und Felder“ an.")))?;
        let familie = match familie.filter(|f| !f.trim().is_empty()) {
            Some(f) => Some(self.verzeichnis.finde_str(f).ok_or_else(|| Fehler::ArtikelFehlt(f.to_string()))?.kennung.clone()),
            None => None,
        };
        let mut mitglieder: Vec<String> = Vec::new();
        if let Some(f) = &familie {
            for m in self.mitglieder(f) {
                if !mitglieder.contains(&m.artikel.kennung) {
                    mitglieder.push(m.artikel.kennung);
                }
            }
        }
        let personen = mitglieder
            .into_iter()
            .enumerate()
            .map(|(i, id)| Baumperson { id, name: None, rahmen: None, sicht: None, x: (i % 6) as f64 * 200.0, y: (i / 6) as f64 * 320.0 })
            .collect();
        // Die Kachel des Baums zeigt das Wappen der Familie.
        let bild = familie.as_ref().and_then(|f| self.verzeichnis.finde(f)).and_then(|e| e.bild.clone());
        let baum = Stammbaum { rahmen: rahmen.to_string(), familie, personen, ..Default::default() };
        schreiben::lege_an_mit(self.verzeichnis, self.aufbau, titel, &typ, Some(&unter), None, |k| {
            k.stammbaum = Some(baum);
            k.bild = bild;
        })
    }

    /// Macht aus einem Platzhalter einen Artikel. Seine Linien zu
    /// Charakteren wandern zu diesen; Linien zu anderen Platzhaltern bleiben
    /// im Baum.
    pub fn wandle_platzhalter(&self, baum: &str, platz: &str, typ: &str, unter: Option<&str>) -> Ergebnis<Kennung> {
        let (_, _, mut b) = self.baum_lesen(baum)?;
        let person = b.personen.iter().find(|p| p.id == platz && ist_platzhalter(&p.id)).ok_or_else(|| Fehler::ArtikelFehlt(platz.to_string()))?;
        let name = person.name.clone().unwrap_or_else(|| "Unbekannt".into());
        // Der Rahmen des Platzhalters wird der eigene Rahmen des neuen Charakters.
        let rahmen = person.rahmen.clone().filter(|r| !r.trim().is_empty());
        let neu = schreiben::lege_an_mit(self.verzeichnis, self.aufbau, &name, typ, unter, None, |k| k.rahmen = rahmen)?;
        let id = neu.als_str().to_string();
        for p in &mut b.personen {
            if p.id == platz {
                p.id = id.clone();
                p.name = None;
                p.rahmen = None;
            }
        }
        for w in &mut b.weiter {
            for p in &mut w.personen {
                if p == platz {
                    *p = id.clone();
                }
            }
        }
        let mut bleiben = Vec::new();
        for mut l in std::mem::take(&mut b.linien) {
            for ende in [&mut l.von, &mut l.nach] {
                if ende == platz {
                    *ende = id.clone();
                }
            }
            if ist_platzhalter(&l.von) || ist_platzhalter(&l.nach) {
                bleiben.push(l);
                continue;
            }
            // Die Linie kommt zum Charakter, den es schon gab; der neue steht noch nicht im Verzeichnis.
            let (traeger, art, ziel) = if l.von == id {
                match self.gegenstueck(&l.art) {
                    Some(g) => (l.nach.clone(), g.to_string(), l.von.clone()),
                    None => (l.nach.clone(), l.art.clone(), l.von.clone()),
                }
            } else {
                (l.von.clone(), l.art.clone(), l.nach.clone())
            };
            // Liegt der andere im Papierkorb, hat er keine Datei zum Eintragen:
            // Die Linie bleibt dann im Baum stehen und geht nicht verloren.
            if Kennung::parse(&traeger).ok().and_then(|k| self.verzeichnis.datei(&k)).is_none() {
                bleiben.push(l);
                continue;
            }
            let ziel = Kennung::parse(&ziel)?;
            self.aendere_artikel(&traeger, |a| {
                a.kopf.beziehungen.push(Beziehung { art, ziel, name: l.name.clone(), zeit: None, sicht: l.sicht.clone() });
                true
            })?;
        }
        b.linien = bleiben;
        self.aendere_artikel(baum, |a| {
            a.kopf.stammbaum = Some(b);
            true
        })?;
        Ok(neu)
    }

    /// Die Stammbäume, in denen ein Artikel steht oder deren Familie er ist.
    pub fn stammbaeume_zu(&self, kennung: &str) -> Vec<Bezug> {
        let mut aus: Vec<Bezug> = self
            .verzeichnis
            .eintraege()
            .filter(|e| e.such.stammbaum.as_ref().is_some_and(|(familie, personen)| familie.as_deref() == Some(kennung) || personen.iter().any(|p| p == kennung)))
            .filter_map(|e| self.bezug(&e.kennung))
            .collect();
        aus.sort_by(|a, b| super::vergleich(&a.titel, &b.titel));
        aus
    }
}
