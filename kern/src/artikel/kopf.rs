//! Der Kopfbereich eines Artikels.
//!
//! Er steht am Anfang der Datei zwischen zwei Zeilen `---` und ist in YAML
//! geschrieben, einer verbreiteten, gut lesbaren Schreibweise für Angaben.
//!
//! Fest sind nur die Grundangaben (Kennung, Titel, Typ, Sichtbarkeit, Zeit).
//! Welche `felder` ein Typ hat, ist frei und wird später über Vorlagen je
//! Arbeitsbereich bestimmt. Unbekannte Angaben bleiben beim Speichern
//! erhalten, damit weder eine neuere App-Version noch ein anderes Programm
//! Daten verliert.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::format::FORMATVERSION;
use crate::kennung::{AbsatzId, Kennung};
use crate::sicht::Sicht;
use crate::zeit::Zeitraum;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kopf {
    /// Formatversion dieser Datei.
    #[serde(rename = "kaiserreich")]
    pub formatversion: u32,
    /// Feste Kennung. Ändert sich nie, auch nicht beim Umbenennen.
    pub id: Kennung,
    pub titel: String,
    /// Kategorie, zum Beispiel `lebewesen` oder `welt` (Kennung aus dem Aufbau). Frei wählbar.
    pub typ: String,
    /// Unter-Kategorie innerhalb der Kategorie, zum Beispiel „NPC“.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unter: Option<String>,
    /// Wer den Artikel sehen darf. Fehlt die Angabe, nur die Spielleitung.
    #[serde(default)]
    pub sicht: Sicht,
    /// Bearbeitungsstand, zum Beispiel „Altstand“ oder „Stand 1252“.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stand: Option<String>,
    /// Übergeordneter Artikel in der Hierarchie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uebergeordnet: Option<Kennung>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Weitere Namen (Beiname, Kurzform). Die Suche und die Auto-Verlinkung
    /// erkennen sie wie den Titel.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub namen: Vec<String>,
    /// Bis zu fünf Schlagworte, unter denen die Suche den Artikel findet.
    /// Ein Skript schlägt sie beim Speichern vor, solange sie nicht
    /// festgeschrieben sind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub schlagworte: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub schlagworte_fest: bool,
    /// Der Haupttext ist ein durchgehender Block (0.6.5): Der Editor teilt ihn
    /// nicht an Leerzeilen, Zeilen enden darin mit `\`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fliesstext: bool,
    /// Familien und Organisationen: die Liste der Mitglieder unten ausblenden.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mitglieder_verbergen: bool,
    /// Gilt in jedem Weltjahr, etwa „Der Rabe“: Der Zeitfilter blendet nichts
    /// davon aus und nennt keinen Hinweis wie „gegründet 1260“.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub zeitlos: bool,
    /// Hauptbild, als Pfad im Medienordner des Arbeitsbereichs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bild: Option<String>,
    /// Breites Kopfbild über dem Artikel, als Pfad im Medienordner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kopfbild: Option<String>,
    /// Wann es den Gegenstand des Artikels in der Welt gibt (Lebensdaten,
    /// Bestehen eines Reiches).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zeit: Option<Zeitraum>,
    /// Frei definierbare Angaben wie Alter, Rang oder Titel.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub felder: BTreeMap<String, Feld>,
    /// Verbindungen zu anderen Artikeln, etwa Eltern oder Ehe für Stammbäume.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beziehungen: Vec<Beziehung>,
    /// Eigener Rahmen im Stammbaum, etwa `hoher-adel-gold`. Fehlt er, gilt
    /// der Standardrahmen des jeweiligen Baumes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rahmen: Option<String>,
    /// Nur bei Stammbäumen: wer darin steht und wo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stammbaum: Option<Stammbaum>,
    /// Nur bei Historikbäumen: welche Zeilen darin stehen und wann.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub historik: Option<Historikbaum>,
    /// Geheimnisstufe und Gültigkeit einzelner Absätze, nach Absatz-ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub absaetze: BTreeMap<AbsatzId, AbsatzAngaben>,
    /// Artikel, die in diesem aufgegangen sind (0.4.3). Verweise auf ihre
    /// alten Kennungen führen hierher.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frueher: Vec<Frueher>,
    /// Woher der Artikel stammt, zum Beispiel die Kanka-Nummern.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub herkunft: Map<String, Value>,
    pub erstellt: Timestamp,
    /// Wann die Datei zuletzt geschrieben wurde, aus welchem Grund auch immer.
    pub geaendert: Timestamp,
    /// Wann sich zuletzt Titel, Text oder Beiträge geändert haben. Danach
    /// richtet sich „Kürzlich geändert“. Fehlt die Angabe, gilt `geaendert`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inhalt_geaendert: Option<Timestamp>,
    /// Alles, was diese App-Version nicht kennt. Bleibt unverändert erhalten.
    #[serde(flatten)]
    pub weitere: Map<String, Value>,
}

impl Kopf {
    pub fn neu(titel: impl Into<String>, typ: impl Into<String>) -> Self {
        let jetzt = jetzt();
        Self {
            formatversion: FORMATVERSION,
            id: Kennung::neu(),
            titel: titel.into(),
            typ: typ.into(),
            unter: None,
            sicht: Sicht::default(),
            stand: None,
            uebergeordnet: None,
            tags: Vec::new(),
            namen: Vec::new(),
            schlagworte: Vec::new(),
            schlagworte_fest: false,
            fliesstext: false,
            mitglieder_verbergen: false,
            zeitlos: false,
            bild: None,
            kopfbild: None,
            zeit: None,
            felder: BTreeMap::new(),
            beziehungen: Vec::new(),
            rahmen: None,
            stammbaum: None,
            historik: None,
            absaetze: BTreeMap::new(),
            frueher: Vec::new(),
            herkunft: Map::new(),
            erstellt: jetzt,
            geaendert: jetzt,
            inhalt_geaendert: None,
            weitere: Map::new(),
        }
    }
}

/// Aktuelle Uhrzeit auf die Sekunde, damit die Dateien ruhig bleiben.
pub fn jetzt() -> Timestamp {
    Timestamp::from_second(Timestamp::now().as_second()).expect("gültige Uhrzeit")
}

/// Ein frei definiertes Feld: entweder ein schlichter Wert oder mehrere
/// Angaben, jede mit eigener Gültigkeit und Sichtbarkeit.
///
/// ```yaml
/// felder:
///   geschlecht: Männlich
///   titel:
///     - wert: Herzog von Randurin
///       zeit: { von: 1230, bis: 1248 }
///     - wert: Verräter der Krone
///       sicht: spielleiter
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Feld {
    Angaben(Vec<Angabe>),
    Einfach(Wert),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Angabe {
    pub wert: Wert,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zeit: Option<Zeitraum>,
    /// Fehlt die Angabe, gilt die Sichtbarkeit des Artikels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sicht: Option<Sicht>,
    /// Rolle, etwa „Hohepriester“ bei einer Mitgliedschaft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rolle: Option<String>,
    /// Eine Mitgliedschaft, die vorbei ist (0.4.8). Steht in der Datei nicht
    /// hier, sondern gesammelt im Kopf, siehe [`super::ehemalig`].
    #[serde(skip)]
    pub ehemalig: bool,
}

/// Ein Artikel, der beim Zusammenführen in einem anderen aufging.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frueher {
    pub kennung: Kennung,
    pub titel: String,
    /// War er geheimer als der Artikel, in dem er aufging, steht hier seine
    /// Sicht: Wer ihn nicht sehen durfte, erfährt auch jetzt nichts von ihm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sicht: Option<Sicht>,
}

/// Eine Verbindung zu einem anderen Artikel, etwa Elternteil oder Ehe.
/// Die Art ist eine Kennung aus den Beziehungsarten des Aufbaus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Beziehung {
    pub art: String,
    pub ziel: Kennung,
    /// Frei gewählter Name bei Beziehungsarten wie „Eigenes“.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zeit: Option<Zeitraum>,
    /// Fehlt die Angabe, gilt die Sichtbarkeit des Artikels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sicht: Option<Sicht>,
}

/// Ein Stammbaum: wer darin steht und wo. Die Beziehungen selbst stehen bei
/// den Charakteren und gelten in jedem Baum; nur Linien zu Platzhaltern
/// stehen im Baum.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stammbaum {
    /// Der Rahmen für alle, die keinen eigenen haben.
    #[serde(default)]
    pub rahmen: String,
    /// Die Familie, aus der der Baum entstand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub familie: Option<Kennung>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub personen: Vec<Baumperson>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linien: Vec<Baumlinie>,
    /// Die Wappen der Häuser an den Personen sind ausgeblendet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wappen_aus: bool,
    /// Die Namen an den Linien (etwa „Schwurbruder“) sind ausgeblendet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub namen_aus: bool,
    /// Schriftgröße der Namen in Prozent; fehlt sie, gilt 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub textgroesse: Option<u16>,
    /// Beim Ziehen rasten Personen nicht ein.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub einrasten_aus: bool,
    /// Hier geht eine Linie in einem anderen Baum weiter (Verweis-Pfeil).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weiter: Vec<Baumverweis>,
    /// Das Familienoberhaupt (Schritt 9): die Person, bei der der Baum
    /// beim Öffnen in der Mitte steht. Eine Personen-ID des Baums.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oberhaupt: Option<String>,
    /// Wie sich der Baum öffnet, wenn die Spielleitung es gemerkt hat (0.4.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Startansicht>,
}

/// Zoom und Stelle, mit denen sich ein Baum öffnet. Im Stammbaum sind `x`
/// und `y` die Mitte der Ansicht und `zoom` 1 für 100 %. Im Historikbaum ist
/// `x` der Tag in der Mitte, `y` die oberste sichtbare Reihe und `zoom`
/// Bildpunkte je Jahr.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Startansicht {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Startansicht {
    pub fn brauchbar(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.zoom.is_finite() && self.zoom > 0.0
    }
}

/// Unter einer Person oder einem Paar geht die Linie in einem anderen
/// Stammbaum weiter, etwa weil eine Tochter in eine andere Familie einheiratet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Baumverweis {
    /// Die Person oder das Paar (Kennungen im Baum).
    pub personen: Vec<String>,
    /// Der Stammbaum, in dem es weitergeht.
    pub baum: Kennung,
}

/// Ein Historikbaum: Zeilen für Länder, Dynastien oder Organisationen auf
/// einem Zeitstrahl. Wo ein Balken steht, bestimmt der Baum selbst; der
/// Artikel der Zeile ändert sich nur, wenn man es beim Verschieben will.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Historikbaum {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zeilen: Vec<Historikzeile>,
    /// Geburten und Tode der zugeordneten Personen sind ausgeblendet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lebensdaten_aus: bool,
    /// Beim Ziehen rasten Balken nicht ein.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub einrasten_aus: bool,
    /// Der Kalender der Zeitachse; fehlt er, gilt der Standardkalender.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kalender: Option<Kennung>,
    /// Erster Tag des Zeitstrahls; ohne Angabe richtet er sich nach den Balken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anfang: Option<i64>,
    /// Letzter Tag des Zeitstrahls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ende: Option<i64>,
    /// Wie sich der Baum öffnet, wenn die Spielleitung es gemerkt hat (0.4.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Startansicht>,
}

/// Eine Zeile im Historikbaum. Zeiten sind durchgezählte Tage (wie im Kern
/// üblich), damit sie in jedem Kalender dasselbe meinen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Historikzeile {
    pub id: String,
    /// Der Artikel der Zeile, etwa ein Land.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artikel: Option<Kennung>,
    /// Ein eigener Name, nur für Zeilen ohne Artikel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Die Zeile, unter der diese hängt, etwa eine Dynastie unter ihrem Land.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unter: Option<String>,
    /// Farbe des Balkens, etwa `#7a3b2e`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub farbe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub von: Option<i64>,
    /// Fehlt das Ende, läuft der Balken bis heute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bis: Option<i64>,
    /// Von Hand zugeordnete Ereignisse und Personen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eintraege: Vec<Kennung>,
    /// Die Höhe des Balkens: 0 ist die oberste Reihe, mehrere Balken teilen
    /// sich eine. Fehlt sie, gilt die Reihenfolge der Zeilen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reihe: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sicht: Option<Sicht>,
}

/// Eine Person im Baum: ein Artikel oder ein Platzhalter (Kennung beginnt
/// mit `platz-`), etwa „unbekannte Mutter“.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Baumperson {
    pub id: String,
    /// Der Name eines Platzhalters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Der Rahmen eines Platzhalters, der einmal ein Artikel war.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rahmen: Option<String>,
    pub x: f64,
    pub y: f64,
    /// Fehlt die Angabe, gilt die Sichtbarkeit des Baums (0.4.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sicht: Option<Sicht>,
}

/// Eine Linie zu einem Platzhalter. Gelesen wie eine Beziehung: `nach` ist
/// für `von` die `art`, etwa der Elternteil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Baumlinie {
    pub von: String,
    pub art: String,
    pub nach: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sicht: Option<Sicht>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Wert {
    Leer,
    Wahr(bool),
    Ganzzahl(i64),
    Zahl(f64),
    Text(String),
    Liste(Vec<String>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbsatzAngaben {
    /// Fehlt die Angabe, gilt die Sichtbarkeit des Artikels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sicht: Option<Sicht>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zeit: Option<Zeitraum>,
    /// Hier beginnt ein Beitrag (aus Kanka: ein Post). Er reicht bis zum
    /// nächsten Beitrag oder zur nächsten gleich hohen Überschrift.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub beitrag: bool,
}

impl AbsatzAngaben {
    pub fn ist_leer(&self) -> bool {
        self.sicht.is_none() && self.zeit.is_none() && !self.beitrag
    }
}
