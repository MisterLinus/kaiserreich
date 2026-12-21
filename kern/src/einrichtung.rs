//! Der Einrichtungsassistent (Phase 3, Schritt 15), auf der Seite des Kerns.
//!
//! Welche Schritte es gibt, in welcher Stufe sie ab Werk stehen und was sie
//! empfehlen, steht im Schrittkatalog der Oberfläche
//! (`src/lib/einrichtung/katalog.json`). Der Kern bewahrt nur auf, was die
//! Spielleitung daran angepasst hat und wie weit dieses Gerät gekommen ist:
//! in `einrichtung.toml` im Datenordner, mit Formatversion. Unbekannte
//! Einträge bleiben erhalten, wie bei den übrigen Einstellungen.
//!
//! Die Datei gehört zum Gerät wie `einstellungen.toml` und reist nicht mit
//! dem Abgleich der Geräte. Die Anpassung des Spieler-Assistenten reist im
//! Spielerpaket und im Archiv auf dem Server zu den Spielern: als
//! `einrichtung-spieler.toml` in jeder Welt, die ein Spieler bekommt.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};

/// Die Datei im Datenordner.
pub const DATEI: &str = "einrichtung.toml";
/// Die Vorgaben für den Spieler-Assistenten, in jeder Welt eines Spielers.
pub const SPIELERDATEI: &str = "einrichtung-spieler.toml";
const FORMATVERSION: u32 = 1;

/// So viele Einträge nimmt eine Liste höchstens auf.
const HOECHSTENS: usize = 300;
/// So lang darf ein Text höchstens sein (Zeichen).
const TEXT_HOECHSTENS: usize = 2000;

fn formatversion() -> u32 {
    FORMATVERSION
}

/// Alles zum Assistenten auf diesem Gerät.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Einrichtung {
    #[serde(default = "formatversion")]
    pub formatversion: u32,
    /// Die Anpassung des Assistenten für die Spielleitung.
    #[serde(default)]
    pub admin: Anpassung,
    /// Die Anpassung des Spieler-Assistenten: nur Empfehlungen.
    #[serde(default)]
    pub spieler: Anpassung,
    /// Wie der Nachtrag nach einem Update erscheint.
    #[serde(default)]
    pub nachtrag: Nachtragsart,
    /// Wie weit dieses Gerät gekommen ist.
    #[serde(default)]
    pub stand: Fortschritt,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

/// Was die Spielleitung am Assistenten geändert hat. Fehlt eine Angabe,
/// gilt der Werkszustand aus dem Katalog.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Anpassung {
    /// Kennungen mit Klein-Haken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub klein: Option<Vec<String>>,
    /// Kennungen mit Groß-Haken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gross: Option<Vec<String>>,
    /// Die eigene Reihenfolge aller Schritte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reihenfolge: Option<Vec<String>>,
    /// Geänderte Empfehlungen je Kennung.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub empfehlungen: BTreeMap<String, Empfehlung>,
    /// Eigener Hinweistext je Kennung.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hinweise: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub willkommen: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abschluss: Option<String>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

/// Eine geänderte Empfehlung.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Empfehlung {
    /// Wahr: Dieser Schritt empfiehlt nichts.
    #[serde(default)]
    pub aus: bool,
    /// Der empfohlene Wert, wie ihn der Katalog für diesen Schritt kennt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wert: Option<toml::Value>,
    /// Die Begründung.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nachtragsart {
    /// Der Nachtrag öffnet sich beim ersten Start nach dem Update (ab Werk).
    #[default]
    Automatisch,
    /// Nur ein kleiner Hinweis unten rechts.
    Hinweis,
}

/// Wie weit dieses Gerät mit dem Assistenten ist.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fortschritt {
    /// Ein Lauf, der abgebrochen wurde und fortgesetzt werden kann.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offen: Option<Lauf>,
    /// Kennungen der Schritte, die schon einmal zu sehen waren. Nur ihnen
    /// setzt der Assistent beim Öffnen die Empfehlung.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gesehen: Vec<String>,
    /// Die zuletzt gewählte Stufe: klein, gross oder voll.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stufe: Option<String>,
    /// Der Stand des Katalogs, den dieses Gerät zuletzt gesehen hat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub katalog: Option<String>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

/// Ein unterbrochener Lauf.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Lauf {
    /// neu, geraet oder spieler.
    pub weg: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stufe: Option<String>,
    /// Kennung des Schritts, bei dem es weitergeht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stelle: Option<String>,
    /// Nur diese Gruppe einrichten.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gruppe: Option<String>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

/// Eine Kennung des Katalogs: klein, Ziffern, Punkt und Bindestrich.
fn ist_kennung(k: &str) -> bool {
    !k.is_empty()
        && k.len() <= 60
        && k.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
}

fn text(t: Option<String>) -> Option<String> {
    t.map(|t| t.chars().take(TEXT_HOECHSTENS).collect::<String>())
        .filter(|t| !t.trim().is_empty())
}

fn kennungen(liste: Option<Vec<String>>) -> Option<Vec<String>> {
    liste.map(|l| {
        let mut gesehen = std::collections::HashSet::new();
        l.into_iter()
            .filter(|k| ist_kennung(k) && gesehen.insert(k.clone()))
            .take(HOECHSTENS)
            .collect()
    })
}

fn schlicht(wort: Option<String>) -> Option<String> {
    wort.filter(|w| ist_kennung(w))
}

impl Anpassung {
    pub fn bereinigt(self) -> Self {
        Self {
            klein: kennungen(self.klein),
            gross: kennungen(self.gross),
            reihenfolge: kennungen(self.reihenfolge),
            empfehlungen: self
                .empfehlungen
                .into_iter()
                .filter(|(k, _)| ist_kennung(k))
                .take(HOECHSTENS)
                .map(|(k, e)| {
                    (
                        k,
                        Empfehlung {
                            aus: e.aus,
                            wert: e.wert.filter(|w| !w.is_table() && !w.is_datetime()),
                            text: text(e.text),
                        },
                    )
                })
                .collect(),
            hinweise: self
                .hinweise
                .into_iter()
                .filter(|(k, _)| ist_kennung(k))
                .filter_map(|(k, t)| text(Some(t)).map(|t| (k, t)))
                .take(HOECHSTENS)
                .collect(),
            willkommen: text(self.willkommen),
            abschluss: text(self.abschluss),
            weitere: self.weitere,
        }
    }

    /// Ob nichts geändert ist.
    pub fn ist_werkszustand(&self) -> bool {
        *self == Self::default()
    }
}

impl Fortschritt {
    pub fn bereinigt(self) -> Self {
        Self {
            offen: self.offen.and_then(|l| {
                ["neu", "geraet", "spieler", "nachtrag"]
                    .contains(&l.weg.as_str())
                    .then(|| Lauf {
                        weg: l.weg,
                        stufe: schlicht(l.stufe),
                        stelle: schlicht(l.stelle),
                        gruppe: schlicht(l.gruppe),
                        weitere: l.weitere,
                    })
            }),
            gesehen: kennungen(Some(self.gesehen)).unwrap_or_default(),
            stufe: schlicht(self.stufe),
            katalog: self.katalog.filter(|k| {
                k.len() <= 20 && k.bytes().all(|b| b.is_ascii_digit() || b == b'.')
            }),
            weitere: self.weitere,
        }
    }
}

impl Einrichtung {
    pub fn bereinigt(self) -> Self {
        Self {
            formatversion: FORMATVERSION,
            admin: self.admin.bereinigt(),
            spieler: self.spieler.bereinigt(),
            nachtrag: self.nachtrag,
            stand: self.stand.bereinigt(),
            weitere: self.weitere,
        }
    }
}

impl Datenordner {
    fn einrichtung_datei(&self) -> std::path::PathBuf {
        self.wurzel.join(DATEI)
    }

    /// Liest `einrichtung.toml`. Gibt es sie nicht, gilt der Werkszustand.
    pub fn lies_einrichtung(&self) -> Ergebnis<Einrichtung> {
        let datei = self.einrichtung_datei();
        if !datei.is_file() {
            return Ok(Einrichtung::default());
        }
        let unlesbar = |grund: String| Fehler::EinstellungUnlesbar {
            pfad: datei.clone(),
            grund,
        };
        let tabelle: toml::Table =
            toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| unlesbar(e.to_string()))?;
        let version = tabelle
            .get("formatversion")
            .and_then(|v| v.as_integer())
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(1);
        crate::format::pruefe_version(version)?;
        let e: Einrichtung = tabelle
            .try_into()
            .map_err(|e: toml::de::Error| unlesbar(e.to_string()))?;
        Ok(e.bereinigt())
    }

    pub fn speichere_einrichtung(&self, einrichtung: &Einrichtung) -> Ergebnis<()> {
        self.stelle_wurzel_sicher()?;
        let sauber = einrichtung.clone().bereinigt();
        let text = toml::to_string(&sauber).expect("die Einrichtung ist immer schreibbar");
        ablage::schreibe_atomar(&self.einrichtung_datei(), text.as_bytes())
    }

    /// Ändert nur den Fortschritt dieses Geräts. Das dürfen auch Spieler.
    pub fn merke_einrichtungsstand(&self, stand: Fortschritt) -> Ergebnis<Einrichtung> {
        let mut e = self.lies_einrichtung().unwrap_or_default();
        e.stand = stand;
        self.speichere_einrichtung(&e)?;
        self.lies_einrichtung()
    }

    /// Ändert die Anpassung, den Fortschritt lässt es stehen. Nur die
    /// Spielleitung.
    pub fn passe_einrichtung_an(
        &self,
        admin: Anpassung,
        spieler: Anpassung,
        nachtrag: Nachtragsart,
    ) -> Ergebnis<Einrichtung> {
        let mut e = self.lies_einrichtung().unwrap_or_default();
        e.admin = admin;
        e.spieler = spieler;
        e.nachtrag = nachtrag;
        self.speichere_einrichtung(&e)?;
        self.lies_einrichtung()
    }

    /// Beim Spieler: die Vorgaben der Spielleitung für seinen Assistenten,
    /// aus der ersten Welt, in der sie liegen. Fehlen sie (etwa solange das
    /// Archiv noch lädt), gilt der Werkszustand.
    pub fn spielervorgabe(&self) -> Option<Anpassung> {
        let bereiche = self.arbeitsbereiche().ok()?;
        bereiche
            .into_iter()
            .filter_map(|e| e.ergebnis.ok())
            .map(|b| b.ordner.join(SPIELERDATEI))
            .filter(|p| p.is_file())
            .find_map(|p| ablage::lies_text(&p).ok())
            .and_then(|t| toml::from_str::<Anpassung>(&t).ok())
            .map(Anpassung::bereinigt)
    }

    /// Bei der Spielleitung: was als `einrichtung-spieler.toml` zu den
    /// Spielern geht. Nichts, solange der Spieler-Assistent im Werkszustand ist.
    pub(crate) fn spielervorgabe_fuer_paket(&self) -> Option<Vec<u8>> {
        let e = self.lies_einrichtung().ok()?;
        if e.spieler.ist_werkszustand() {
            return None;
        }
        Some(
            toml::to_string(&e.spieler)
                .expect("die Anpassung ist immer schreibbar")
                .into_bytes(),
        )
    }
}

#[cfg(test)]
mod tests;
