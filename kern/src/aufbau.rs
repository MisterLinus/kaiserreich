//! Der Aufbau eines Arbeitsbereichs: Kategorien, Unter-Kategorien, Felder,
//! Bearbeitungsstände und Beziehungsarten.
//!
//! Er steht in `aufbau.toml` im Ordner des Arbeitsbereichs. Ein Artikel
//! nennt seine Kategorie im Kopf unter `typ` und seine Unter-Kategorie unter
//! `unter`. Der Aufbau sagt, welche Felder eine Kategorie hat und welcher
//! Art sie sind. Er ist frei; ändert er sich, bleiben die Artikel lesbar,
//! weil ihr Kopf alles Unbekannte behält.
//!
//! ```toml
//! formatversion = 1
//! staende = ["Altstand", "Neu"]
//! start_stand = "Altstand"
//!
//! [[kategorie]]
//! kennung = "lebewesen"
//! name = "Lebewesen"
//! unter = ["NPC", "Sonstiges"]
//!
//! [[kategorie.feld]]
//! kennung = "volk"
//! name = "Volk"
//! art = "verweis"
//! ziel = ["voelker"]
//! mehrfach = true
//!
//! [[beziehung]]
//! kennung = "eltern"
//! name = "Elternteil"
//! gegenstueck = "kind"
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::datenordner::Arbeitsbereich;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};

pub const DATEI: &str = "aufbau.toml";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Aufbau {
    #[serde(default = "eins")]
    pub formatversion: u32,
    /// Bearbeitungsstände in ihrer Reihenfolge. Nur die Spielleitung sieht sie.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub staende: Vec<String>,
    /// Stand, mit dem neue und eingelesene Artikel beginnen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_stand: Option<String>,
    #[serde(default, rename = "kategorie", skip_serializing_if = "Vec::is_empty")]
    pub kategorien: Vec<Kategorie>,
    /// Arten von Verbindungen zwischen Lebewesen, etwa für Stammbäume.
    #[serde(default, rename = "beziehung", skip_serializing_if = "Vec::is_empty")]
    pub beziehungsarten: Vec<Beziehungsart>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

fn eins() -> u32 {
    1
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kategorie {
    /// Feste Kennung, steht im Kopf der Artikel unter `typ`.
    pub kennung: String,
    pub name: String,
    /// Unter-Kategorien in ihrer Reihenfolge.
    #[serde(default)]
    pub unter: Vec<String>,
    #[serde(default, rename = "feld", skip_serializing_if = "Vec::is_empty")]
    pub felder: Vec<Felddef>,
    /// Gewähltes Symbol (Name aus dem Symbolsatz der App). Fehlt es, gilt
    /// das Symbol, das zum Namen passt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Gewählte Symbole der Unter-Kategorien, nach ihrem Namen.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub symbole: BTreeMap<String, String>,
    /// Frühere Namen. Ein späterer Kanka-Import findet die Kategorie auch darunter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frueher: Vec<String>,
    /// Umbenannte Unter-Kategorien: alter Name zu neuem, für spätere Importe.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unter_frueher: BTreeMap<String, String>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Kategorie {
    /// Der heutige Name einer Unter-Kategorie, auch wenn sie inzwischen umbenannt ist.
    pub fn unter_heute<'a>(&'a self, name: &'a str) -> &'a str {
        let mut name = name;
        // Mehrfach umbenannt: der Kette folgen, aber nie im Kreis.
        for _ in 0..10 {
            match self.unter_frueher.get(name) {
                Some(neu) if neu != name => name = neu,
                _ => break,
            }
        }
        name
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Feldart {
    /// Freier Text. Mit `vorschlaege` schlägt der Editor beim Tippen die
    /// schon vorhandenen Werte vor.
    #[default]
    Text,
    Zahl,
    /// Ein Datum der Spielwelt, etwa „3.7.1215“ oder „200 v.d.g.K“.
    Datum,
    /// Ein Wert aus `optionen`.
    Auswahl,
    /// Kennung eines Artikels aus den Kategorien in `ziel`.
    Verweis,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Felddef {
    /// Schlüssel im Kopf der Artikel unter `felder`.
    pub kennung: String,
    pub name: String,
    #[serde(default)]
    pub art: Feldart,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optionen: Vec<String>,
    /// Bei Verweisen: Kennungen der Kategorien, auf die das Feld zeigen darf.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ziel: Vec<String>,
    /// Mehrere Werte erlaubt, etwa mehrere Völker oder Titel.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mehrfach: bool,
    /// Jeder Wert darf eine eigene Gültigkeit von … bis … haben.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mit_zeit: bool,
    /// Jeder Wert darf eine Rolle tragen, etwa „Hohepriester“ bei einer Mitgliedschaft.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mit_rolle: bool,
    /// Beim Tippen die schon vorhandenen Werte vorschlagen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vorschlaege: bool,
    /// Neue Werte sind zuerst nur für die Spielleitung.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub geheim: bool,
    /// Erscheint im Stammbaum als Zeichen unter dem Namen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub im_stammbaum: bool,
    /// Zeichen auf den Kacheln je Wert, etwa „aufgelöst“ → `aufgeloest`;
    /// `keins` zeigt keines. Ohne Eintrag gelten beim Status die üblichen
    /// (siehe [`Felddef::zeichen_fuer`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub zeichen: BTreeMap<String, String>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

/// Die Zeichen, die eine Kachel tragen kann.
pub const KACHELZEICHEN: [&str; 5] = ["aufgeloest", "zerstoert", "ausgeloescht", "verschollen", "vergangenheit"];

impl Felddef {
    /// Das Zeichen für einen Wert dieses Feldes. Beim Status haben die
    /// üblichen Werte von Haus aus eines.
    pub fn zeichen_fuer(&self, wert: &str) -> Option<&str> {
        let gleich = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
        if let Some((_, z)) = self.zeichen.iter().find(|(w, _)| gleich(w, wert)) {
            return KACHELZEICHEN.iter().find(|x| *x == z).copied();
        }
        if self.kennung != "status" {
            return None;
        }
        [("aufgelöst", 0), ("zerstört", 1), ("ausgelöscht", 2), ("verschollen", 3), ("vergangenheit", 4)]
            .into_iter()
            .find(|(w, _)| gleich(w, wert))
            .map(|(_, i)| KACHELZEICHEN[i])
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Beziehungsart {
    pub kennung: String,
    pub name: String,
    /// Die Art, die beim anderen Ende steht (Elternteil zu Kind). Fehlt sie,
    /// ist die Beziehung von beiden Seiten gleich, etwa eine Ehe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gegenstueck: Option<String>,
    /// Die Beziehung trägt einen frei gewählten Namen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub frei: bool,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

/// Kennungen bestehen aus Kleinbuchstaben, Ziffern und Bindestrichen.
pub fn kennung_gueltig(k: &str) -> bool {
    !k.is_empty() && k.len() <= 40 && k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl Aufbau {
    pub fn aus_toml(text: &str) -> Ergebnis<Self> {
        let aufbau: Aufbau = toml::from_str(text).map_err(|e| Fehler::AufbauUngueltig(e.message().to_string()))?;
        format::pruefe_version(aufbau.formatversion)?;
        Ok(aufbau)
    }

    pub fn zu_toml(&self) -> String {
        toml::to_string(self).expect("Ein Aufbau ist immer schreibbar")
    }

    pub fn kategorie(&self, kennung: &str) -> Option<&Kategorie> {
        self.kategorien.iter().find(|k| k.kennung == kennung)
    }

    /// Sucht eine Kategorie nach Name oder Kennung, ohne Groß- und Kleinschreibung.
    pub fn kategorie_namens(&self, name: &str) -> Option<&Kategorie> {
        let name = name.to_lowercase();
        self.kategorien
            .iter()
            .find(|k| k.name.to_lowercase() == name || k.kennung == name)
            .or_else(|| self.kategorien.iter().find(|k| k.frueher.iter().any(|f| f.to_lowercase() == name)))
    }

    /// Alles, was an diesem Aufbau nicht stimmt. Leer heißt: in Ordnung.
    pub fn maengel(&self) -> Vec<String> {
        let mut m = Vec::new();
        let mut doppelt = |was: &str, wo: &str, liste: Vec<&str>| {
            let mut gesehen = BTreeSet::new();
            for x in liste {
                if !gesehen.insert(x.to_lowercase()) {
                    m.push(format!("{was} „{x}“ kommt {wo}doppelt vor."));
                }
            }
        };
        doppelt("Der Stand", "", self.staende.iter().map(String::as_str).collect());
        doppelt("Die Kategorie", "", self.kategorien.iter().map(|k| k.kennung.as_str()).collect());
        doppelt("Die Kategorie", "dem Namen nach ", self.kategorien.iter().map(|k| k.name.as_str()).collect());
        doppelt("Die Beziehungsart", "", self.beziehungsarten.iter().map(|b| b.kennung.as_str()).collect());
        for k in &self.kategorien {
            doppelt("Die Unter-Kategorie", &format!("in {} ", k.name), k.unter.iter().map(String::as_str).collect());
            doppelt("Das Feld", &format!("in {} ", k.name), k.felder.iter().map(|f| f.kennung.as_str()).collect());
        }
        if let Some(s) = &self.start_stand {
            if !self.staende.contains(s) {
                m.push(format!("Der Startstand „{s}“ steht nicht in der Liste der Stände."));
            }
        }
        for k in &self.kategorien {
            if !kennung_gueltig(&k.kennung) {
                m.push(format!("„{}“ ist keine gültige Kennung für eine Kategorie (erlaubt: Kleinbuchstaben, Ziffern, Bindestrich).", k.kennung));
            }
            if k.name.trim().is_empty() {
                m.push(format!("Die Kategorie „{}“ hat keinen Namen.", k.kennung));
            }
            if k.unter.iter().any(|u| u.trim().is_empty()) {
                m.push(format!("In {} gibt es eine Unter-Kategorie ohne Namen.", k.name));
            }
            for f in &k.felder {
                if !kennung_gueltig(&f.kennung) {
                    m.push(format!("„{}“ in {} ist keine gültige Kennung für ein Feld.", f.kennung, k.name));
                }
                match f.art {
                    Feldart::Auswahl if f.optionen.is_empty() => m.push(format!("Das Auswahlfeld {} in {} hat keine Optionen.", f.name, k.name)),
                    Feldart::Verweis if f.ziel.is_empty() => m.push(format!("Das Verweisfeld {} in {} nennt keine Ziel-Kategorie.", f.name, k.name)),
                    _ => {}
                }
                for z in &f.ziel {
                    if self.kategorie(z).is_none() {
                        m.push(format!("Das Feld {} in {} zeigt auf die Kategorie „{z}“, die es nicht gibt.", f.name, k.name));
                    }
                }
            }
        }
        for b in &self.beziehungsarten {
            if !kennung_gueltig(&b.kennung) {
                m.push(format!("„{}“ ist keine gültige Kennung für eine Beziehungsart.", b.kennung));
            }
            if let Some(g) = &b.gegenstueck {
                match self.beziehungsarten.iter().find(|x| &x.kennung == g) {
                    None => m.push(format!("Die Beziehungsart {} nennt das Gegenstück „{g}“, das es nicht gibt.", b.name)),
                    Some(x) if x.gegenstueck.as_ref() != Some(&b.kennung) => {
                        m.push(format!("Die Beziehungsarten {} und {} sind nicht gegenseitig als Gegenstück eingetragen.", b.name, x.name))
                    }
                    _ => {}
                }
            }
        }
        m
    }
}

impl Arbeitsbereich {
    /// Der Aufbau dieses Bereichs. Ohne Datei ein leerer Aufbau.
    pub fn aufbau(&self) -> Ergebnis<Aufbau> {
        let datei = self.ordner.join(DATEI);
        if !datei.is_file() {
            return Ok(Aufbau { formatversion: FORMATVERSION, ..Default::default() });
        }
        Aufbau::aus_toml(&ablage::lies_text(&datei)?)
    }

    /// Speichert den Aufbau, wenn er in sich stimmig ist.
    pub fn speichere_aufbau(&self, aufbau: &Aufbau) -> Ergebnis<()> {
        let maengel = aufbau.maengel();
        if !maengel.is_empty() {
            return Err(Fehler::AufbauUngueltig(maengel.join(" ")));
        }
        fs::create_dir_all(&self.ordner).map_err(Fehler::datei(&self.ordner))?;
        let mut aufbau = aufbau.clone();
        aufbau.formatversion = FORMATVERSION;
        ablage::schreibe_atomar(&self.ordner.join(DATEI), aufbau.zu_toml().as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROBE: &str = r#"
        formatversion = 1
        staende = ["Alt", "Neu"]
        start_stand = "Alt"
        eigenes = "bleibt"

        [[kategorie]]
        kennung = "wesen"
        name = "Wesen"
        unter = ["Held", "Sonstiges"]

        [[kategorie.feld]]
        kennung = "heimat"
        name = "Heimat"
        art = "verweis"
        ziel = ["orte"]
        mehrfach = true

        [[kategorie.feld]]
        kennung = "zustand"
        name = "Zustand"
        art = "auswahl"
        optionen = ["wach", "schlafend"]

        [[kategorie]]
        kennung = "orte"
        name = "Orte"

        [[beziehung]]
        kennung = "eltern"
        name = "Elternteil"
        gegenstueck = "kind"

        [[beziehung]]
        kennung = "kind"
        name = "Kind"
        gegenstueck = "eltern"

        [[beziehung]]
        kennung = "eigenes"
        name = "Eigenes"
        frei = true
    "#;

    #[test]
    fn liest_prueft_und_schreibt_einen_aufbau() {
        let a = Aufbau::aus_toml(PROBE).unwrap();
        assert!(a.maengel().is_empty(), "{:?}", a.maengel());
        assert_eq!(a.kategorie("wesen").unwrap().felder[0].art, Feldart::Verweis);
        assert_eq!(a.kategorie_namens("ORTE").unwrap().kennung, "orte");
        let wieder = Aufbau::aus_toml(&a.zu_toml()).unwrap();
        assert_eq!(wieder, a, "nichts geht verloren, auch Unbekanntes nicht");
        assert_eq!(wieder.weitere["eigenes"].as_str(), Some("bleibt"));
    }

    #[test]
    fn findet_maengel() {
        let mut a = Aufbau::aus_toml(PROBE).unwrap();
        a.start_stand = Some("Fehlt".into());
        a.kategorien[0].felder[0].ziel = vec!["gibtsnicht".into()];
        a.kategorien[0].felder[1].optionen.clear();
        a.kategorien[1].kennung = "Orte Groß".into();
        a.kategorien[0].unter.push("held".into());
        a.beziehungsarten[1].gegenstueck = None;
        let m = a.maengel().join("\n");
        for teil in ["Startstand „Fehlt“", "„gibtsnicht“", "keine Optionen", "„Orte Groß“", "„held“ kommt in Wesen doppelt", "nicht gegenseitig"] {
            assert!(m.contains(teil), "{teil} fehlt in:\n{m}");
        }
    }

    #[test]
    fn arbeitsbereich_speichert_nur_stimmige_aufbauten() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = crate::datenordner::Datenordner::neu(tmp.path());
        let bereich = daten.lege_arbeitsbereich_an("Welt", crate::datenordner::Art::Welt).unwrap();
        assert!(bereich.aufbau().unwrap().kategorien.is_empty(), "ohne Datei leer");
        let a = Aufbau::aus_toml(PROBE).unwrap();
        bereich.speichere_aufbau(&a).unwrap();
        assert_eq!(bereich.aufbau().unwrap(), a);
        let mut kaputt = a.clone();
        kaputt.kategorien[0].felder[0].ziel = vec!["nichts".into()];
        assert!(matches!(bereich.speichere_aufbau(&kaputt), Err(Fehler::AufbauUngueltig(_))));
        assert_eq!(bereich.aufbau().unwrap(), a, "der alte Stand bleibt");
    }

    #[test]
    fn zu_neue_version_wird_nicht_gelesen() {
        assert!(matches!(Aufbau::aus_toml("formatversion = 99"), Err(Fehler::FormatZuNeu { .. })));
    }
}
