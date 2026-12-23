//! Lebende Listen: eine Abfrage wie „alle Lebewesen mit Volk = Zwerge“, die
//! sich bei jedem Anzeigen neu aus dem Wiki ergibt. Sie steht als eigener
//! Absatz im Text, als Codeblock mit der Sprache `liste`:
//!
//! ````markdown
//! ```liste
//! kategorie = "lebewesen"
//! spalten = ["volk"]
//!
//! [[bedingung]]
//! feld = "volk"
//! wert = "zwerge0001"
//! ```
//! ````
//!
//! Gespeicherte Listen eines Arbeitsbereichs stehen in `listen.toml`.
//! Familien und Organisationen zeigen ihre Mitglieder auf dieselbe Weise.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::darstellung::esc;
use super::suche::{Feldangabe, grundform};
use super::verzeichnis::Eintrag;
use super::{Feldwert, Kurz, Wiki, gross, vergleich};
use crate::ablage;
use crate::aufbau::{Feldart, Felddef};
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;

/// Die Kategorien, deren Artikel unten ihre Mitglieder zeigen.
pub const MIT_MITGLIEDERN: [&str; 2] = ["familien", "organisationen"];

const ANFANG: &str = "```liste";

/// Der Absatz ist eine lebende Liste.
pub fn ist_liste(text: &str) -> bool {
    text.trim_start().strip_prefix(ANFANG).is_some_and(|rest| rest.starts_with(['\n', '\r']) || rest.trim().is_empty())
}

/// Wie die Liste im Artikel erscheint.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    #[default]
    Tabelle,
    Aufzaehlung,
}

/// Ein Feld muss diesen Wert haben. Bei Verweisen ist der Wert die Kennung.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bedingung {
    pub feld: String,
    pub wert: String,
}

/// Was eine lebende Liste zeigt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Abfrage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ueberschrift: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kategorie: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unter: Option<String>,
    /// Felder, die als Spalten neben Titel und Bild stehen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spalten: Vec<String>,
    #[serde(default)]
    pub form: Form,
    /// Alle Bedingungen müssen zutreffen.
    #[serde(default, rename = "bedingung", skip_serializing_if = "Vec::is_empty")]
    pub bedingungen: Vec<Bedingung>,
}

impl Abfrage {
    /// Liest den Codeblock eines Absatzes.
    pub fn lies(text: &str) -> Ergebnis<Self> {
        let rumpf = text.trim().strip_prefix(ANFANG).unwrap_or(text);
        let rumpf = rumpf.trim_end().strip_suffix("```").unwrap_or(rumpf);
        let mut abfrage: Self = toml::from_str(rumpf).map_err(|e| Fehler::KopfUnlesbar(e.message().to_string()))?;
        abfrage.raeume_auf();
        Ok(abfrage)
    }

    /// Der Absatz, der die Liste in einen Artikel einbettet.
    pub fn als_block(&self) -> Ergebnis<String> {
        let mut sauber = self.clone();
        sauber.raeume_auf();
        let toml = toml::to_string(&sauber).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        Ok(format!("{ANFANG}\n{}\n```", toml.trim_end()))
    }

    fn raeume_auf(&mut self) {
        let leer = |o: &mut Option<String>| {
            if o.as_deref().is_some_and(|s| s.trim().is_empty()) {
                *o = None;
            }
        };
        leer(&mut self.ueberschrift);
        leer(&mut self.kategorie);
        leer(&mut self.unter);
        if self.kategorie.is_none() {
            self.unter = None;
        }
        self.bedingungen.retain(|b| !b.feld.trim().is_empty() && !b.wert.trim().is_empty());
        let mut gesehen = Vec::new();
        self.spalten.retain(|s| !s.trim().is_empty() && !gesehen.contains(s) && {
            gesehen.push(s.clone());
            true
        });
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Spalte {
    pub kennung: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zeile {
    pub artikel: Kurz,
    /// Je Spalte die Werte des Artikels.
    pub zellen: Vec<Vec<Feldwert>>,
}

/// Eine ausgewertete Liste.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listenergebnis {
    pub abfrage: Abfrage,
    /// Die Abfrage in Worten, etwa „Lebewesen · Volk: Zwerge“.
    pub beschreibung: String,
    pub spalten: Vec<Spalte>,
    pub zeilen: Vec<Zeile>,
    /// Titel der Artikel, auf die Bedingungen zeigen, nach Kennung.
    pub namen: BTreeMap<String, String>,
}

/// Ein Mitglied einer Familie oder Organisation.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Mitglied {
    pub artikel: Kurz,
    /// Das Feld, über das es dazugehört, etwa „Familie“.
    pub feld: String,
    pub rolle: Option<String>,
    pub zeit: Option<String>,
    /// Die Mitgliedschaft ist vorbei.
    pub ehemalig: bool,
    /// Die Zugehörigkeit oder der Artikel ist nur für die Spielleitung.
    pub nur_spielleitung: bool,
}

fn passt(angabe: &Feldangabe, b: &Bedingung) -> bool {
    angabe.feld == b.feld && grundform(angabe.wert.trim()) == grundform(b.wert.trim())
}

impl Wiki<'_> {
    pub(crate) fn felddef(&self, typ: &str, feld: &str) -> Option<&Felddef> {
        self.aufbau.kategorie(typ).and_then(|k| k.felder.iter().find(|d| d.kennung == feld))
    }

    /// Der Name eines Feldes, zuerst aus der gewählten Kategorie, sonst aus irgendeiner.
    fn feldname(&self, kategorie: Option<&str>, feld: &str) -> String {
        kategorie
            .and_then(|k| self.felddef(k, feld))
            .or_else(|| self.aufbau.kategorien.iter().flat_map(|k| &k.felder).find(|d| d.kennung == feld))
            .map_or_else(|| gross(feld), |d| d.name.clone())
    }

    fn ist_verweis(&self, typ: &str, feld: &str) -> bool {
        self.felddef(typ, feld).is_some_and(|d| d.art == Feldart::Verweis)
    }

    fn feldwert(&self, e: &Eintrag, a: &Feldangabe) -> Feldwert {
        let verweis = self.ist_verweis(&e.typ, &a.feld);
        let bezug = if verweis { Kennung::parse(&a.wert).ok().and_then(|k| self.bezug(&k)) } else { None };
        Feldwert {
            text: bezug.as_ref().map_or_else(|| a.wert.clone(), |b| b.titel.clone()),
            fehlt: verweis && bezug.is_none() && !self.verzeichnis.ist_sicht(),
            verweis: bezug,
            rolle: a.rolle.clone(),
            ehemalig: a.ehemalig,
            zeit: a.zeit.as_ref().map(|z| self.zeitraum_im_kalender(z)),
            nur_spielleitung: a.geheim || self.felddef(&e.typ, &a.feld).is_some_and(|d| d.geheim),
            tag: self.sortiertag(e, a),
            ausser_zeit: !e.zeitlos && !self.passt_zeit(a.zeit.as_ref(), e.kalender.as_ref()),
        }
    }

    /// Wonach eine Liste den Wert ordnet: ein Datumsfeld nach seinem Tag,
    /// sonst nach dem Beginn seiner Zeit.
    fn sortiertag(&self, e: &Eintrag, a: &Feldangabe) -> Option<i64> {
        if self.felddef(&e.typ, &a.feld).is_some_and(|d| d.art == Feldart::Datum) {
            let d = self.lies_datum(&Some(a.wert.clone()), e.kalender.as_ref()).ok().flatten()?;
            return self.tag_von(&d, e.kalender.as_ref());
        }
        let z = a.zeit.as_ref()?;
        self.tag_von(z.von.as_ref()?, z.kalender.as_ref())
    }

    /// Wertet eine Abfrage aus. Die Artikel stehen nach Titel geordnet.
    pub fn lebende_liste(&self, abfrage: &Abfrage) -> Listenergebnis {
        let kategorie = abfrage.kategorie.as_deref();
        let mut treffer: Vec<&Eintrag> = self
            .verzeichnis
            .eintraege()
            .filter(|e| kategorie.is_none_or(|k| e.typ == k) && !self.faellt_weg(e))
            .filter(|e| abfrage.unter.as_ref().is_none_or(|u| e.unter.as_deref() == Some(u.as_str())))
            .filter(|e| abfrage.bedingungen.iter().all(|b| e.such.angaben.iter().any(|a| passt(a, b))))
            .collect();
        treffer.sort_by(|a, b| vergleich(&a.titel, &b.titel));
        let zeilen = treffer
            .into_iter()
            .map(|e| Zeile {
                artikel: self.kurz(e),
                zellen: abfrage.spalten.iter().map(|s| e.such.angaben.iter().filter(|a| &a.feld == s).map(|a| self.feldwert(e, a)).collect()).collect(),
            })
            .collect();
        Listenergebnis {
            abfrage: abfrage.clone(),
            beschreibung: self.beschreibe(abfrage),
            spalten: abfrage.spalten.iter().map(|s| Spalte { kennung: s.clone(), name: self.feldname(kategorie, s) }).collect(),
            zeilen,
            namen: abfrage
                .bedingungen
                .iter()
                .filter_map(|b| Kennung::parse(&b.wert).ok().and_then(|k| self.verzeichnis.finde(&k)).map(|e| (b.wert.clone(), e.titel.clone())))
                .collect(),
        }
    }

    /// Die Abfrage in Worten.
    pub fn beschreibe(&self, abfrage: &Abfrage) -> String {
        let kategorie = abfrage.kategorie.as_deref();
        let mut teile = vec![match kategorie {
            Some(k) => {
                let name = self.aufbau.kategorie(k).map_or_else(|| gross(k), |c| c.name.clone());
                abfrage.unter.as_ref().map_or(name.clone(), |u| format!("{name} › {u}"))
            }
            None => "Alle Kategorien".to_string(),
        }];
        for b in &abfrage.bedingungen {
            let wert = Kennung::parse(&b.wert).ok().and_then(|k| self.verzeichnis.finde(&k)).map_or_else(|| b.wert.clone(), |e| e.titel.clone());
            teile.push(format!("{}: {wert}", self.feldname(kategorie, &b.feld)));
        }
        teile.join(" · ")
    }

    /// Wer über ein Verweisfeld zu diesem Artikel gehört, nach Titel.
    pub fn mitglieder(&self, kennung: &Kennung) -> Vec<Mitglied> {
        let gesucht = kennung.als_str();
        let mut liste: Vec<Mitglied> = self
            .verzeichnis
            .eintraege()
            .filter(|e| &e.kennung != kennung)
            .flat_map(|e| {
                e.such.angaben.iter().filter(|a| a.wert == gesucht && self.ist_verweis(&e.typ, &a.feld)).map(move |a| Mitglied {
                    artikel: self.kurz(e),
                    feld: self.feldname(Some(&e.typ), &a.feld),
                    rolle: a.rolle.clone(),
                    ehemalig: a.ehemalig,
                    zeit: a.zeit.as_ref().map(|z| self.zeitraum_im_kalender(z)),
                    nur_spielleitung: e.nur_spielleitung || a.geheim || self.felddef(&e.typ, &a.feld).is_some_and(|d| d.geheim),
                })
            })
            .collect();
        liste.sort_by(|a, b| vergleich(&a.artikel.titel, &b.artikel.titel).then_with(|| a.feld.cmp(&b.feld)));
        liste
    }

    /// Kurze Vorschau einer Liste für den Editor.
    pub fn listenvorschau(&self, text: &str) -> String {
        match Abfrage::lies(text) {
            Ok(abfrage) => {
                let n = self.lebende_liste(&abfrage).zeilen.len();
                let titel = abfrage.ueberschrift.as_deref().map(|u| format!("{} · ", esc(u))).unwrap_or_default();
                let art = if abfrage.form == Form::Tabelle { "Tabelle" } else { "Aufzählung" };
                let anzahl = if n == 1 { "1 Eintrag".to_string() } else { format!("{n} Einträge") };
                format!(
                    "<div class=\"listenblock\"><strong>Lebende Liste</strong> · {titel}{} · {anzahl} · {art}</div>",
                    esc(&self.beschreibe(&abfrage))
                )
            }
            Err(f) => format!("<div class=\"listenblock fehler\"><strong>Lebende Liste</strong> · nicht lesbar: {}</div>", esc(&f.to_string())),
        }
    }
}

// ---------- Gespeicherte Listen ----------

pub const DATEI: &str = "listen.toml";

/// Eine Liste, die als eigene Ansicht gespeichert ist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gespeicherte {
    pub name: String,
    #[serde(flatten)]
    pub abfrage: Abfrage,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Listendatei {
    #[serde(default, rename = "liste")]
    listen: Vec<Gespeicherte>,
}

impl Arbeitsbereich {
    /// Die gespeicherten Listen, nach Namen geordnet.
    pub fn listen(&self) -> Ergebnis<Vec<Gespeicherte>> {
        let pfad = self.ordner.join(DATEI);
        if !pfad.is_file() {
            return Ok(Vec::new());
        }
        let datei: Listendatei = toml::from_str(&ablage::lies_text(&pfad)?).map_err(|e| Fehler::AufbauUngueltig(format!("{DATEI}: {e}")))?;
        Ok(datei.listen)
    }

    pub fn speichere_listen(&self, listen: &[Gespeicherte]) -> Ergebnis<Vec<Gespeicherte>> {
        let mut sauber: Vec<Gespeicherte> = listen
            .iter()
            .filter(|l| !l.name.trim().is_empty())
            .map(|l| {
                let mut abfrage = l.abfrage.clone();
                abfrage.raeume_auf();
                Gespeicherte { name: l.name.trim().to_string(), abfrage }
            })
            .collect();
        sauber.sort_by(|a, b| vergleich(&a.name, &b.name));
        sauber.dedup_by(|a, b| grundform(&a.name) == grundform(&b.name));
        let text = toml::to_string(&Listendatei { listen: sauber.clone() }).map_err(|e| Fehler::KopfUnlesbar(e.to_string()))?;
        ablage::schreibe_atomar(&self.ordner.join(DATEI), text.as_bytes())?;
        Ok(sauber)
    }
}
