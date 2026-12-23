//! Ein Auftrag und was dabei herauskam, so wie er gespeichert wird.
//!
//! Ein [`Wunsch`] ist, was die Spielleitung bestellt. Die [`Akte`] ist der gespeicherte
//! Auftrag mit seinem [`Bericht`]. „Angenommen“ steht nicht darin: Das ergibt
//! sich aus dem Protokoll der Annahmen und kann ihm deshalb nie widersprechen.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use super::geraet::Geraet;
use super::ordner::{self, Kiordner};
use super::preise::Betrag;
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::{AbsatzId, Kennung};

/// Was eine neuere App dazuschrieb. Jeder Teil einer Akte hebt es auf und
/// schreibt es wieder mit.
pub type Weitere = serde_json::Map<String, serde_json::Value>;

/// Formatversion aller Dateien unter `ki-verwaltung`. Neue Felder brauchen
/// keine neue, ein neuer Wert in einer der Aufzählungen schon: Den kann eine
/// ältere App nicht lesen.
pub const FORMAT: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Art {
    Widerspruch,
    Korrektur,
    Bildbeschreibung,
    Kreativ,
    Bauauftrag,
    Eigener,
}

impl Art {
    /// So steht die Art im Testprotokoll und in den Ereignissen.
    pub fn name(self) -> &'static str {
        match self {
            Art::Widerspruch => "widerspruch",
            Art::Korrektur => "korrektur",
            Art::Bildbeschreibung => "bildbeschreibung",
            Art::Kreativ => "kreativ",
            Art::Bauauftrag => "bauauftrag",
            Art::Eigener => "eigener",
        }
    }
}

/// Was ein Auftrag aus der Welt sieht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Blick {
    Alles,
    /// Nur, was auch ein Zuschauer sehen darf.
    NurOffenes,
}

/// Was die Spielleitung bestellt. Mehr kann auch ein eigener Auftrag nicht verlangen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wunsch {
    pub bereich: Kennung,
    pub art: Art,
    /// Kennung des Profils.
    pub profil: String,
    /// Der geprüfte Artikel.
    #[serde(default)]
    pub artikel: Option<Kennung>,
    /// Die Zielstelle.
    #[serde(default)]
    pub absatz: Option<AbsatzId>,
    /// Von Hand dazugenommen.
    #[serde(default)]
    pub dazu: Vec<Kennung>,
    /// Fehlt die Zahl, gilt die aus dem Profil.
    #[serde(default)]
    pub verwandte: Option<u8>,
    /// Eigener Auftrag, Beobachtung oder Wunsch zur Stelle.
    #[serde(default)]
    pub text: String,
    /// Pfade ab dem Medienordner.
    #[serde(default)]
    pub bilder: Vec<String>,
    /// „Neu schreiben lassen“: woher.
    #[serde(default)]
    pub aus: Option<Punkt>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Ein einzelner Punkt eines Berichts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Punkt {
    pub akte: Kennung,
    pub was: Punktart,
    pub nr: u32,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Punktart {
    Fund,
    Vorschlag,
    Bild,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aktenstand {
    /// Läuft, oder wurde unterbrochen, wenn kein Auftrag mehr dazu läuft.
    Begonnen,
    Fertig,
    Abgebrochen,
    Gescheitert,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Akte {
    pub format: u32,
    pub id: Kennung,
    pub wunsch: Wunsch,
    pub profil_name: String,
    /// „Claude“.
    pub anbieter: String,
    /// Das bestellte Modell.
    pub modell: String,
    pub blick: Blick,
    pub begonnen: Timestamp,
    pub beendet: Option<Timestamp>,
    pub stand: Aktenstand,
    /// Text aus `Kifehler` oder ein fester Satz, nie ein Pfad oder Weltinhalt.
    pub meldung: Option<String>,
    /// `Kifehler::art()`, sonst „datei“. Nur das kommt ins Testprotokoll.
    pub fehler: Option<String>,
    pub hoechstens: Betrag,
    pub kosten: Option<Betrag>,
    /// Der geprüfte Artikel zuerst.
    pub artikel: Vec<Mitgeschickt>,
    pub ausgelassen: Vec<Ausgelassen>,
    pub entscheidungen: Vec<Kennung>,
    /// Der Abdruck jeder dieser Entscheidungen, wie sie mitging. Berichte aus
    /// früheren Testversionen haben keinen.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub entscheidungsabdruecke: BTreeMap<Kennung, String>,
    /// Fehlt, solange der Auftrag läuft oder wenn er unterbrochen wurde.
    #[serde(default)]
    pub uebertragen: Option<Uebertragung>,
    pub bericht: Option<Bericht>,
    /// Wo der Auftrag läuft oder lief. Ältere Akten nennen es nicht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geraet: Option<Geraet>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Wie weit der Text eines Auftrags kam. Im Zweifel gilt das Weitere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Uebertragung {
    /// Er hat den PC nicht verlassen.
    Nichts,
    /// Er ging nur zum Zählen an Claude.
    Gezaehlt,
    Gesendet,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mitgeschickt {
    pub kennung: Kennung,
    pub titel: String,
    pub grund: Grund,
    pub geheim: bool,
    pub fassung: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ausgelassen {
    pub kennung: Kennung,
    pub titel: String,
    pub warum: Auslassung,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Warum ein Artikel mitgeht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Grund {
    Geprueft,
    Gewaehlt,
    Beziehung,
    Verweis,
    Erwaehnung,
    Oberartikel,
    Unterartikel,
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Auslassung {
    ZuTeuer,
    Unlesbar,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bericht {
    /// Aus der Antwort, sonst das bestellte.
    pub modell: String,
    pub zusammenfassung: String,
    pub funde: Vec<Fund>,
    pub vorschlaege: Vec<Vorschlag>,
    pub bilder: Vec<Bildvorschlag>,
    /// Markdown zum Kopieren.
    pub bauauftrag: Option<String>,
    pub verworfen: Verworfen,
    #[serde(flatten)]
    pub weitere: Weitere,
}

fn ist_null(zahl: &u32) -> bool {
    *zahl == 0
}

/// Was die App weggelassen hat, weil es nicht zu den Artikeln passt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Verworfen {
    pub stellen: u32,
    pub funde: u32,
    pub vorschlaege: u32,
    /// Wörtlich dieselben Funde und Vorschläge noch einmal.
    #[serde(default, skip_serializing_if = "ist_null")]
    pub doppelt: u32,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stufe {
    Widerspruch,
    Unklar,
    Hinweis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fund {
    pub nr: u32,
    pub stufe: Stufe,
    pub titel: String,
    pub erklaerung: String,
    /// Mindestens zwei. Nur ein Hinweis aus einem eigenen Auftrag darf eine haben.
    pub stellen: Vec<Fundstelle>,
    pub bescheid: Bescheid,
    pub bescheid_am: Option<Timestamp>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ort {
    Absatz,
    Angaben,
    Entscheidung,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fundstelle {
    pub ort: Ort,
    /// Der Artikel, bei [`Ort::Entscheidung`] der Eintrag.
    pub kennung: Kennung,
    pub titel: String,
    /// Fehlt bei Angaben, Entscheidungen und Absätzen ohne Kennung.
    pub absatz: Option<AbsatzId>,
    /// Wörtlich, von der App gefunden.
    pub zitat: String,
    /// Des Absatzes, sonst des Textes.
    pub abdruck: String,
    pub geheim: bool,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vorschlag {
    pub nr: u32,
    pub fund: Option<u32>,
    pub artikel: Kennung,
    pub titel: String,
    /// Fehlt sie, muss der Artikel erst einmal gespeichert werden.
    pub absatz: Option<AbsatzId>,
    /// Immer der ganze Absatz, wie in der Datei, auch bei [`Blick::NurOffenes`].
    pub alt: String,
    pub neu: String,
    pub grund: String,
    /// Des Absatzes beim Zusammenstellen.
    pub abdruck: String,
    /// Des Artikels beim Zusammenstellen.
    pub fassung: String,
    pub offene_stelle: bool,
    pub sah_geheimes: bool,
    pub verdacht: Vec<Verdacht>,
    /// Wörter und Zahlen aus `neu`, die schon beim Auftrag nur in Geheimem
    /// standen, ohne dass er etwas davon kannte. Sie verraten nichts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zufall: Vec<String>,
    /// Verweise aus `alt`, die in `neu` fehlen.
    pub verliert: u32,
    /// Davon auf geheime Artikel.
    pub verliert_geheim: u32,
    pub bescheid: Bescheid,
    pub bescheid_am: Option<Timestamp>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Ein Wort im Vorschlag, das Geheimes verraten könnte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Verdacht {
    pub wort: String,
    pub grund: Verdachtsgrund,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdachtsgrund {
    GeheimerArtikel,
    NurImGeheimen,
    Verweis,
}

/// Was die Spielleitung zu einem Punkt gesagt hat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bescheid {
    Offen,
    Zurueckgestellt,
    Beabsichtigt,
    FalschVerstanden,
    AendereSelbst,
    NichtWichtig,
    Entschieden,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bildvorschlag {
    pub nr: u32,
    pub pfad: String,
    pub pruefwert: String,
    pub beschreibung: String,
    pub schlagworte: Vec<String>,
    /// Nur aus den mitgeschickten.
    pub artikel: Vec<Kennung>,
    pub bescheid: Bescheid,
    pub bescheid_am: Option<Timestamp>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Damit ein neuer Bescheid beim Vereinen gewinnt, auch wenn die Uhr
/// zurückgestellt wurde.
pub fn spaeter_als(wann: Timestamp, bisher: Option<Timestamp>) -> Timestamp {
    bisher.map_or(wann, |b| wann.max(b.checked_add(SignedDuration::from_millis(1)).unwrap_or(b)))
}

// ---------- Zwei Geräte ----------

/// Ob dieser Pfad ab dem Datenordner eine Akte ist.
pub(crate) fn ist_akte(rel: &str) -> bool {
    matches!(rel.split('/').collect::<Vec<_>>()[..], [ordner::ORDNER, "bereiche", _, "auftraege", datei] if datei.ends_with(".json"))
}

/// Ein Punkt eines Berichts, der einen Bescheid trägt.
trait Beschieden: Serialize {
    fn nr(&self) -> u32;
    fn am(&self) -> Option<Timestamp>;
}

macro_rules! beschieden {
    ($($art:ty),*) => { $(impl Beschieden for $art {
        fn nr(&self) -> u32 { self.nr }
        fn am(&self) -> Option<Timestamp> { self.bescheid_am }
    })* };
}
beschieden!(Fund, Vorschlag, Bildvorschlag);

fn als_text(wert: &impl Serialize) -> String {
    serde_json::to_string(wert).expect("immer schreibbar")
}

/// Je Nummer gilt der Punkt mit dem neueren Bescheid. Bei gleicher Zeit
/// entscheidet der Text, damit beide Geräte denselben nehmen.
fn vereine_punkte<T: Beschieden>(hier: &mut [T], dort: Vec<T>) {
    for d in dort {
        if let Some(h) = hier.iter_mut().find(|h| h.nr() == d.nr())
            && (d.am(), als_text(&d)) > (h.am(), als_text(h))
        {
            *h = d;
        }
    }
}

/// Vereint zwei Fassungen derselben Akte. Eine beendete schlägt eine begonnene,
/// von zwei beendeten gilt die spätere, und zu jedem Punkt der neuere Bescheid.
/// Die Reihenfolge der beiden ist gleich.
fn vereine(eine: Akte, andere: Akte) -> Akte {
    let rang = |a: &Akte| (a.stand != Aktenstand::Begonnen, a.beendet, als_text(a));
    let (mut gilt, unterlegen) = if rang(&eine) >= rang(&andere) { (eine, andere) } else { (andere, eine) };
    // Nur Fassungen desselben Laufs zählen ihre Punkte gleich.
    if gilt.beendet == unterlegen.beendet
        && let (Some(b), Some(u)) = (&mut gilt.bericht, unterlegen.bericht)
    {
        vereine_punkte(&mut b.funde, u.funde);
        vereine_punkte(&mut b.vorschlaege, u.vorschlaege);
        vereine_punkte(&mut b.bilder, u.bilder);
    }
    for (name, wert) in unterlegen.weitere {
        gilt.weitere.entry(name).or_insert(wert);
    }
    gilt.weitere.sort_keys();
    gilt
}

/// Vereint die Datei mit der eines anderen Geräts. Beide Geräte kommen dabei
/// zum selben Ergebnis. `false`, wenn sich eine der beiden nicht lesen lässt
/// oder es zwei verschiedene Akten sind.
pub(crate) fn vereine_datei(ordner: &Kiordner, pfad: &Path, fremd: &[u8]) -> Ergebnis<bool> {
    let dort = match serde_json::from_slice::<Akte>(fremd) {
        Ok(d) if d.format <= FORMAT => d,
        _ => return Ok(false),
    };
    let hier: Akte = match ordner::lies(pfad) {
        Ok(h) => h,
        Err(Fehler::Gesperrt) => return Err(Fehler::Gesperrt),
        Err(_) => return Ok(false),
    };
    if hier.id != dort.id {
        return Ok(false);
    }
    let vorher = als_text(&hier);
    let neu = vereine(hier, dort);
    // Verglichen wird samt der Reihenfolge: Sonst schickten zwei Geräte die
    // Akte einander immer wieder zu.
    if als_text(&neu) != vorher {
        ordner.schreibe(pfad, &neu)?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Zwei Geräte, zwei Stände: Das ältere darf dem neueren nichts löschen.
    #[test]
    fn jeder_teil_hebt_unbekanntes_auf() {
        let neu = |mut v: serde_json::Value| {
            v["von_morgen"] = 7.into();
            v
        };
        use serde_json::json;
        let k = "artikel000001";
        let verdacht = neu(json!({ "wort": "Bund", "grund": "verweis" }));
        let stelle = neu(json!({ "ort": "absatz", "kennung": k, "titel": "T", "absatz": null, "zitat": "z", "abdruck": "a", "geheim": false }));
        let roh = neu(json!({
            "format": 1, "id": "aktea00000001", "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "m", "blick": "alles",
            "wunsch": neu(json!({ "bereich": "bereich000001", "art": "widerspruch", "profil": "wiki-lektor", "aus": neu(json!({ "akte": "aktea00000002", "was": "fund", "nr": 1 })) })),
            "begonnen": "2026-12-22T12:00:00Z", "stand": "fertig", "hoechstens": 5, "uebertragen": "gesendet",
            "artikel": [neu(json!({ "kennung": k, "titel": "T", "grund": "geprueft", "geheim": false, "fassung": "f" }))],
            "ausgelassen": [neu(json!({ "kennung": k, "titel": "T", "warum": "zu_teuer" }))], "entscheidungen": [],
            "bericht": neu(json!({
                "modell": "m", "zusammenfassung": "z", "bauauftrag": null, "verworfen": neu(json!({ "stellen": 0, "funde": 0, "vorschlaege": 0 })),
                "funde": [neu(json!({ "nr": 1, "stufe": "unklar", "titel": "t", "erklaerung": "e", "stellen": [stelle], "bescheid": "offen", "bescheid_am": null }))],
                "vorschlaege": [neu(json!({
                    "nr": 1, "fund": 1, "artikel": k, "titel": "T", "absatz": null, "alt": "a", "neu": "n", "grund": "g", "abdruck": "a", "fassung": "f", "offene_stelle": true,
                    "sah_geheimes": true, "verdacht": [verdacht], "verliert": 0, "verliert_geheim": 0, "bescheid": "offen", "bescheid_am": null
                }))],
                "bilder": [neu(json!({ "nr": 1, "pfad": "p", "pruefwert": "w", "beschreibung": "b", "schlagworte": [], "artikel": [], "bescheid": "offen", "bescheid_am": null }))],
            })),
        }));
        let wieder = serde_json::to_value(serde_json::from_value::<Akte>(roh.clone()).unwrap()).unwrap();
        assert_eq!(roh.to_string().matches("von_morgen").count(), 12);
        assert_eq!(wieder.to_string().matches("von_morgen").count(), 12);
        assert_eq!((&wieder["bericht"], &wieder["artikel"], &wieder["ausgelassen"]), (&roh["bericht"], &roh["artikel"], &roh["ausgelassen"]));
        assert_eq!(wieder["wunsch"]["aus"], roh["wunsch"]["aus"]);
    }

    /// Eine fertige Akte mit drei Funden und je einem Vorschlag und Bild.
    fn fertige() -> Akte {
        use serde_json::json;
        let fund = |nr: u32| json!({ "nr": nr, "stufe": "unklar", "titel": "t", "erklaerung": "e", "stellen": [], "bescheid": "offen", "bescheid_am": null });
        serde_json::from_value(json!({
            "format": 1, "id": "aktea00000001", "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "m", "blick": "alles",
            "wunsch": { "bereich": "bereich000001", "art": "widerspruch", "profil": "wiki-lektor" },
            "begonnen": "2026-12-22T12:00:00Z", "beendet": "2026-12-22T12:01:00Z", "stand": "fertig", "hoechstens": 5, "artikel": [], "ausgelassen": [], "entscheidungen": [],
            "bericht": {
                "modell": "m", "zusammenfassung": "z", "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 }, "funde": [fund(1), fund(2), fund(3)],
                "vorschlaege": [{
                    "nr": 1, "fund": 1, "artikel": "stadt0001", "titel": "T", "absatz": null, "alt": "a", "neu": "n", "grund": "g", "abdruck": "a", "fassung": "f", "offene_stelle": true,
                    "sah_geheimes": true, "verdacht": [], "verliert": 0, "verliert_geheim": 0, "bescheid": "offen", "bescheid_am": null
                }],
                "bilder": [{ "nr": 1, "pfad": "p", "pruefwert": "w", "beschreibung": "b", "schlagworte": [], "artikel": [], "bescheid": "offen", "bescheid_am": null }]
            }
        }))
        .unwrap()
    }

    fn am(sekunde: i64) -> Option<Timestamp> {
        Some(Timestamp::from_second(1_800_000_000 + sekunde).unwrap())
    }

    /// Vereint in beiden Richtungen. Das Ergebnis muss Zeichen für Zeichen dasselbe sein.
    fn beidseitig(a: &Akte, b: &Akte) -> Akte {
        let (hier, dort) = (vereine(a.clone(), b.clone()), vereine(b.clone(), a.clone()));
        assert_eq!(als_text(&hier), als_text(&dort));
        assert_eq!(als_text(&vereine(hier.clone(), a.clone())), als_text(&hier), "danach ist Ruhe");
        hier
    }

    #[test]
    fn je_punkt_gilt_der_neuere_bescheid() {
        let (mut a, mut b) = (fertige(), fertige());
        {
            let (x, y) = (a.bericht.as_mut().unwrap(), b.bericht.as_mut().unwrap());
            (x.funde[0].bescheid, x.funde[0].bescheid_am) = (Bescheid::NichtWichtig, am(5));
            (y.funde[0].bescheid, y.funde[0].bescheid_am) = (Bescheid::Zurueckgestellt, am(9));
            // Dort danach wieder geöffnet.
            (x.funde[1].bescheid, x.funde[1].bescheid_am) = (Bescheid::FalschVerstanden, am(5));
            (y.funde[1].bescheid, y.funde[1].bescheid_am) = (Bescheid::Offen, am(6));
            (x.vorschlaege[0].bescheid, x.vorschlaege[0].bescheid_am) = (Bescheid::AendereSelbst, am(1));
            (y.bilder[0].bescheid, y.bilder[0].bescheid_am) = (Bescheid::Entschieden, am(1));
        }
        a.weitere.insert("von_morgen".into(), 1.into());
        b.weitere.insert("anders".into(), 2.into());
        let v = beidseitig(&a, &b);
        assert_eq!(v.weitere.keys().collect::<Vec<_>>(), ["anders", "von_morgen"]);
        let r = v.bericht.unwrap();
        assert_eq!(r.funde.iter().map(|f| f.bescheid).collect::<Vec<_>>(), [Bescheid::Zurueckgestellt, Bescheid::Offen, Bescheid::Offen]);
        assert_eq!((r.vorschlaege[0].bescheid, r.bilder[0].bescheid), (Bescheid::AendereSelbst, Bescheid::Entschieden));
        // Zur selben Zeit Verschiedenes: Beide Geräte nehmen dasselbe.
        for (akte, bescheid) in [(&mut a, Bescheid::NichtWichtig), (&mut b, Bescheid::AendereSelbst)] {
            let f = &mut akte.bericht.as_mut().unwrap().funde[2];
            (f.bescheid, f.bescheid_am) = (bescheid, am(7));
        }
        beidseitig(&a, &b);
    }

    #[test]
    fn eine_beendete_akte_schlaegt_eine_begonnene() {
        let fertig = fertige();
        let begonnen = Akte { stand: Aktenstand::Begonnen, beendet: None, bericht: None, ..fertig.clone() };
        assert_eq!(beidseitig(&begonnen, &fertig), fertig);
        for stand in [Aktenstand::Abgebrochen, Aktenstand::Gescheitert] {
            // Auch ohne Zeitpunkt, wie nach einem Start, der nicht gelang.
            let ende = Akte { stand, ..begonnen.clone() };
            assert_eq!(beidseitig(&begonnen, &ende).stand, stand);
        }
        // Zwei verschiedene Läufe zählen ihre Punkte verschieden: Da mischt sich nichts.
        let mut spaeter = Akte { beendet: am(0), ..fertig.clone() };
        spaeter.bericht.as_mut().unwrap().funde.truncate(1);
        let mut frueher = fertig;
        (frueher.bericht.as_mut().unwrap().funde[0].bescheid, frueher.bericht.as_mut().unwrap().funde[0].bescheid_am) = (Bescheid::NichtWichtig, am(5));
        assert_eq!(beidseitig(&spaeter, &frueher), spaeter);
    }

    #[test]
    fn unlesbares_und_fremdes_wird_nicht_vereint() {
        let tmp = tempfile::tempdir().unwrap();
        let ordner = Kiordner::neu(&crate::datenordner::Datenordner::neu(tmp.path())).unwrap();
        let akte = fertige();
        let pfad = ordner.auftraege(&akte.wunsch.bereich).join("aktea00000001.json");
        let gut = serde_json::to_vec(&akte).unwrap();
        assert!(!vereine_datei(&ordner, &pfad, &gut).unwrap(), "hier gibt es noch keine");
        ordner.schreibe(&pfad, &akte).unwrap();
        let bytes = std::fs::read(&pfad).unwrap();
        let andere = Akte { id: Kennung::parse("aktea00000002").unwrap(), ..akte.clone() };
        let neuer = Akte { format: 2, ..akte.clone() };
        for fremd in [b"{".to_vec(), serde_json::to_vec(&andere).unwrap(), serde_json::to_vec(&neuer).unwrap()] {
            assert!(!vereine_datei(&ordner, &pfad, &fremd).unwrap());
        }
        assert!(vereine_datei(&ordner, &pfad, &gut).unwrap());
        assert_eq!(std::fs::read(&pfad).unwrap(), bytes, "gleich heißt: nichts geschrieben");
        ordner.schreibe(&pfad, &neuer).unwrap();
        assert!(!vereine_datei(&ordner, &pfad, &gut).unwrap());
    }

    #[test]
    fn erkennt_eine_akte() {
        assert!(ist_akte("ki-verwaltung/bereiche/b/auftraege/a.json"));
        for rel in ["ki-verwaltung/bereiche/b/protokoll/a.json", "ki-verwaltung/bereiche/b/auftraege/a.txt", "Welt/bereiche/b/auftraege/a.json", "ki-verwaltung/auftraege/a.json"] {
            assert!(!ist_akte(rel), "{rel}");
        }
    }

    #[test]
    fn eine_alte_akte_ohne_geraet_bleibt_wie_sie_ist() {
        let alt = fertige();
        assert_eq!(alt.geraet, None);
        assert!(!als_text(&alt).contains("geraet"));
        let geraet: Geraet = serde_json::from_value(serde_json::json!({ "kennung": "geraet0000001", "name": "Windows-PC (20.12.2026)", "von_morgen": 1 })).unwrap();
        let neu = Akte { geraet: Some(geraet), ..alt };
        assert!(als_text(&neu).contains("von_morgen"));
        assert_eq!(serde_json::from_str::<Akte>(&als_text(&neu)).unwrap(), neu);
    }

    #[test]
    fn unbekannte_angaben_bleiben_erhalten() {
        let roh = serde_json::json!({
            "format": 1, "id": "aktea00000001", "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "claude-sonnet-5-6",
            "wunsch": { "bereich": "bereich000001", "art": "widerspruch", "profil": "wiki-lektor" },
            "blick": "nur_offenes", "begonnen": "2026-12-22T12:00:00Z", "stand": "begonnen", "hoechstens": 5,
            "artikel": [], "ausgelassen": [], "entscheidungen": [], "von_morgen": { "x": 1 }
        });
        let akte: Akte = serde_json::from_value(roh).unwrap();
        assert_eq!((akte.wunsch.art.name(), akte.blick, akte.beendet), ("widerspruch", Blick::NurOffenes, None));
        let wieder = serde_json::to_value(&akte).unwrap();
        assert_eq!(wieder["von_morgen"]["x"], 1);
        assert_eq!(serde_json::from_value::<Akte>(wieder).unwrap(), akte);
        for art in [Art::Widerspruch, Art::Korrektur, Art::Bildbeschreibung, Art::Kreativ, Art::Bauauftrag, Art::Eigener] {
            assert_eq!(serde_json::to_value(art).unwrap(), art.name());
        }
    }
}
