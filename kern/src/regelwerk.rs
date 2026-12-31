//! Das Regelwerk der Charakterbögen als Daten (0.6.1).
//!
//! Die App bringt keine Regeln mit. Alles, was ein Spiel ausmacht, also
//! Grundwerte, Formeln, Völker, Klassen, Kampfkünste und jeder Text, steht in
//! einer Datei im Datenordner: `regelwerk/<Satz>/regeln.json`. Im Programm
//! stehen nur der Aufbau eines Eintrags und die Namen der wenigen Zahlen, die
//! der [`rechner`](crate::rechner) braucht.
//!
//! **Einträge.** Alles ist ein [`Eintrag`] in einer der [`LISTEN`]. Seine `id`
//! ändert sich nie, auch nicht beim Umbenennen: Bögen nennen sie.
//!
//! **Ändern.** Geändert wird nie direkt. Ein [`Entwurf`] sammelt die
//! Änderungen, [`Regelordner::pruefe`] zeigt, was sie bewirken, und erst
//! [`Regelordner::uebernimm`] macht daraus eine neue Fassung, und nur, wenn
//! sich seit dem Prüfen nichts geändert hat. Die vorige Fassung bleibt in
//! `fassungen/` liegen und lässt sich zurückholen.
//!
//! **Zwei Geräte** vereint dieselbe Rechnung wie bei den Bögen: Jeder Eintrag
//! ist eine Zeile. Haben beide denselben geändert, gilt der neuere, und der
//! andere steht unter `ersetzt`, bis ihn jemand erledigt.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::bogen::{Begrenzung, Bogen, Bogenordner, Ersetzt, Kosten, Schreiber, Stufe, Vereinbar, Vermerk, Weitere, leer, teil};
use crate::bogen::{mache_eindeutig, schreibe_verschluesselt, vereine, vermerke};
use crate::bruch::Bruch;
use crate::datenordner::{ARBEITSBEREICH_DATEI, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::kampagne::Schichten;
use crate::rechner::{self, Rechnung};
use crate::spielerwelt::{GEFALLEN, RUHESTAND};
use crate::{ablage, bogenpruefung, platte};

pub const ORDNER: &str = "regelwerk";
pub const DATEI: &str = "regeln.json";
/// Die Grundregeln. Sonderregeln einer Kampagne bekommen später einen eigenen Satz.
pub const GRUNDSATZ: &str = "grund";
pub const REGELFORMAT: u32 = 1;
/// So viele frühere Fassungen bleiben liegen.
const HOECHSTENS_FASSUNGEN: usize = 40;
/// Größer ist keine Regeldatei.
const GROESSTE_DATEI: usize = 20 * 1024 * 1024;

/// Die Listen, in dieser Reihenfolge, mit ihrer Überschrift.
pub const LISTEN: &[(&str, &str)] = &[
    ("grundwert", "Grundwerte"),
    ("wert", "Berechnete Werte"),
    ("zahl", "Zahlen und Tabellen"),
    ("vorrat", "Vorräte"),
    ("probengruppe", "Probengruppen"),
    ("probe", "Proben"),
    ("stufe", "Level"),
    ("volk", "Völker"),
    ("klasse", "Klassen"),
    ("unterklasse", "Unterklassen"),
    ("kombination", "Klassenkombinationen"),
    ("herkunft", "Herkunft"),
    ("eigenschaft", "Eigenschaften"),
    ("skill", "Skills"),
    ("kampfkunst", "Kampfkünste"),
    ("kampftechnik", "Kampftechniken"),
    ("zauber", "Zauber"),
    ("element", "Elemente"),
    ("faehigkeit", "Besondere Fähigkeiten"),
    ("waffe", "Waffen"),
    ("ruestung", "Rüstungen"),
    ("schild", "Schilde"),
    ("muenze", "Münzen"),
    ("sammelseite", "Sammelseiten"),
    ("regel", "Spielregeln"),
    ("ablauf", "Abläufe"),
];

teil!(
    /// Ein Glied einer Formel: `faktor` mal der Wert `von`. Ohne `von` ist es
    /// eine feste Zahl.
    Glied {
        von: String,
        faktor: Bruch,
    }
);

teil!(
    /// Eine Zeile einer Tabelle: Ab `ab` gilt `wert`.
    Tabellenzeile {
        ab: Bruch,
        wert: Bruch,
    }
);

teil!(
    /// Was ein Eintrag an den Zahlen ändert. Was sich nicht in Zahlen fassen
    /// lässt oder an einer Bedingung hängt, bleibt im Text des Eintrags.
    Wirkung {
        /// Ab diesem Level.
        ab_level: u32,
        /// Ab diesem Level, wenn die Klasse nur Nebenklasse ist. Fehlt es,
        /// wirkt es dann gar nicht.
        ab_level_neben: Option<u32>,
        /// Kennung eines Werts oder `gruppe:…`, `deckel:…`, `merkmal:…`,
        /// `wahl:…`. Siehe [`rechner`](crate::rechner).
        ziel: String,
        /// `plus`, `mal`, `setzt`, `mindestens`, `fest`, `formel`, `statt`,
        /// `vorteil`, `nachteil` oder `hat`.
        art: String,
        wert: Bruch,
        /// Womit der Wert malgenommen wird: ein Grundwert, `level` oder
        /// `level_seit`. Bei `statt`: wodurch ersetzt wird.
        je: String,
        /// Nur bei `statt`: was ersetzt wird.
        statt: String,
        /// Nur bei `formel`.
        glieder: Vec<Glied>,
        /// Nur bei `wahl:vorteil`: aus welchen Probengruppen gewählt wird (0.6.2).
        nur: Vec<String>,
        /// Nur bei `kosten:`: `eigenes_element` oder `anderes_element` (0.6.3).
        wenn: String,
    }
);

teil!(
    /// Ein dauerhafter Schutz oder eine Schwäche, die ein Eintrag mitbringt (0.6.21).
    Regelschutz {
        /// Wie am Bogen: `resistenz`, `immunitaet` oder `schwaeche`.
        art: String,
        /// Wogegen.
        name: String,
        ab_level: u32,
        /// Wie bei einer [`Wirkung`].
        ab_level_neben: Option<u32>,
        /// Wie genau, etwa „leicht“.
        text: String,
        /// Leer: immer. `schild`: nur mit angelegtem Schild.
        bei: String,
        /// Eines davon sucht man sich aus (0.6.23). `name` sagt dann, worum es
        /// geht, etwa „Elementresistenz“. Gleich benannte Auswahlen teilen sich
        /// die Möglichkeiten: Jede gibt es insgesamt nur einmal.
        auswahl: Vec<String>,
        /// Wie viele davon man sich aussucht. 0 heißt eines.
        anzahl: u32,
    }
);

teil!(
    /// Wirkungen, die nur unter einer Bedingung gelten oder die eine ältere App
    /// nicht versteht (0.6.21). Sie stehen neben `wirkungen`, damit die sie überliest.
    Bedingt {
        /// Eine von [`BEDINGUNGEN`].
        bei: String,
        wirkungen: Vec<Wirkung>,
    }
);

teil!(
    /// Eine fertige Form, die ein Eintrag anbietet (0.6.22), etwa die eines Volks.
    Formvorlage {
        ab_level: u32,
        /// Wie die Kachel heißt.
        titel: String,
        form: Stufe,
    }
);

/// Wann etwas unter `bedingt` gilt: immer, mit angelegtem Schild, zu Beginn
/// eines Kampfes, oder nur als Angabe im Kampf.
pub const BEDINGUNGEN: [&str; 4] = ["immer", "schild", "kampfbeginn", "kampf"];
/// Was unter `kennzeichen` stehen darf: wer sich darum kümmert.
pub const KENNZEICHEN: [&str; 3] = ["rechnet die App", "selbst eintragen", "gilt am Tisch"];

teil!(
    /// Ein Eintrag des Regelwerks. Welche Felder er braucht, hängt an der Liste.
    Eintrag {
        id: String,
        /// Eine der [`LISTEN`].
        liste: String,
        /// Untergruppe in der Liste, etwa bei Kampfkünsten oder Proben.
        gruppe: String,
        name: String,
        /// Weitere Schreibweisen, damit alte Bögen ihn wiederfinden.
        andere_namen: Vec<String>,
        /// Die Kurzfassung, wie sie auf dem Bogen steht.
        text: String,
        /// Die ausführliche Erklärung.
        erklaerung: String,
        /// Weitere Angaben unter ihrer Überschrift.
        felder: BTreeMap<String, String>,
        /// Kennungen, zu denen er gehört: die Klasse einer Unterklasse, das
        /// Volk einer Kampfkunst, die drei Grundwerte einer Probe.
        bezug: Vec<String>,
        aktionsarten: Vec<String>,
        begrenzungen: Vec<Begrenzung>,
        kosten: Vec<Kosten>,
        element: String,
        formel: Vec<Glied>,
        /// `halb` (Hälfte aufwärts, auch wenn nichts dasteht), `ab` oder `auf`.
        runden: String,
        deckel: Option<Bruch>,
        /// Nach welchem Wert die Tabelle geht.
        tabelle_nach: String,
        tabelle: Vec<Tabellenzeile>,
        wirkungen: Vec<Wirkung>,
        /// Was es braucht, eines davon genügt (0.6.2): `au>=16`,
        /// `merkmal:Schwere Rüstung` oder `feld:Größe=Groß`. Gerechnet wird
        /// ohne den Eintrag selbst.
        braucht: Vec<String>,
        /// Womit es sich nicht verträgt (0.6.2): Kennungen oder `liste:schild`
        /// für alles Angelegte aus einer Liste.
        schliesst_aus: Vec<String>,
        /// Bleibt in vorhandenen Bögen, lässt sich aber nicht mehr wählen.
        nicht_waehlbar: bool,
        /// Nur bei Zaubern (0.6.5): Steht im Regelbuch der Spieler. Ohne das
        /// sehen ihn nur die Spielleitung und wer ihn auf dem Bogen hat.
        oeffentlich: bool,
        /// Der Wikiartikel dazu als `Arbeitsbereich/Kennung` (0.6.5).
        artikel: String,
        /// Übernommen, aber noch nicht gegengelesen.
        gegenlesen: bool,
        /// Was hier noch ungeklärt ist.
        offen: Vec<String>,
        /// Resistenzen, Immunitäten und Schwächen (0.6.21).
        schutz: Vec<Regelschutz>,
        bedingt: Vec<Bedingt>,
        /// Je Überschrift aus `felder`, wer sich darum kümmert (0.6.21).
        kennzeichen: BTreeMap<String, String>,
        /// Nur bei Vorräten: Er füllt sich nicht von selbst, sondern aus diesem
        /// Vorrat, und beginnt leer (0.6.21).
        fuellt_aus: String,
        /// Fertige Formen für alle, die einen Eintrag aus `bezug` haben (0.6.22).
        formen: Vec<Formvorlage>,
    }
);

teil!(
    /// Eine übernommene Fassung. Die jüngste ist die geltende.
    Fassung {
        id: String,
        am: i64,
        von: String,
        notiz: String,
        geaendert: u32,
    }
);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Regelwerk {
    pub formatversion: u32,
    /// Der Satz, etwa [`GRUNDSATZ`].
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub eintraege: Vec<Eintrag>,
    #[serde(default, skip_serializing_if = "leer")]
    pub verlauf: Vec<Fassung>,
    #[serde(default, skip_serializing_if = "leer")]
    pub ersetzt: Vec<Ersetzt>,
    #[serde(default, skip_serializing_if = "leer")]
    pub buch: BTreeMap<String, Vermerk>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

impl Vereinbar for Regelwerk {
    const FORMAT: u32 = REGELFORMAT;
    const DATEI: &'static str = DATEI;
    fn teile(&self) -> (u32, &str, &BTreeMap<String, Vermerk>, &Vec<Ersetzt>) {
        (self.formatversion, &self.id, &self.buch, &self.ersetzt)
    }
    fn verwaltung(&mut self) -> (&mut BTreeMap<String, Vermerk>, &mut Vec<Ersetzt>) {
        (&mut self.buch, &mut self.ersetzt)
    }
}

/// Steht dieses Feld an einem Element, wählt man es bei jedem Wirken neu (0.6.7).
pub const BEIM_WIRKEN: &str = "Beim Wirken wählen";

impl Eintrag {
    /// Nimmt heraus, was auf Einträge zeigt, die der Leser nicht kennt (0.6.21).
    /// Bliebe von „nur aus …“ nichts übrig, fällt die Wirkung ganz weg: Ohne
    /// Einschränkung hieße sie etwas anderes.
    pub(crate) fn ohne_fremde(&mut self, fremd: &dyn Fn(&str) -> bool) {
        // Auch die Kennung in einer Formel oder einem Ziel verriete den Eintrag
        // (0.6.22). Beim Leser zählte so ein Glied ohnehin nichts.
        let nennt = |t: &str| fremd(t) || t.split_once(':').is_some_and(|(_, id)| fremd(id)) || t.rsplit_once(':').is_some_and(|(_, id)| fremd(id));
        let bleibt = |w: &mut Wirkung| {
            let vorher = w.nur.len();
            w.nur.retain(|n| !fremd(n));
            let glieder = w.glieder.len();
            w.glieder.retain(|g| !nennt(&g.von));
            (vorher == 0 || !w.nur.is_empty()) && (glieder == 0 || !w.glieder.is_empty()) && ![&w.ziel, &w.je, &w.statt].into_iter().any(|t| nennt(t))
        };
        self.wirkungen.retain_mut(bleibt);
        for b in &mut self.bedingt {
            b.wirkungen.retain_mut(bleibt);
        }
        self.bedingt.retain(|b| !b.wirkungen.is_empty());
        if fremd(&self.fuellt_aus) {
            self.fuellt_aus.clear();
        }
        self.formel.retain(|g| !nennt(&g.von));
        if nennt(&self.tabelle_nach) {
            self.tabelle_nach.clear();
            self.tabelle.clear();
        }
    }

    /// Ob ihn alle Spieler sehen dürfen (0.6.5).
    pub fn ist_offen(&self) -> bool {
        !self.verdeckt && self.ist_waehlbar() && (self.liste != "zauber" || self.oeffentlich)
    }

    /// Ob ihn jemand beim Bauen wählen kann. Eine Kampfkunst, die ein Volk
    /// nennt, das es in den Regeln nicht gibt, gehört niemandem (0.6.4).
    pub fn ist_waehlbar(&self) -> bool {
        !self.nicht_waehlbar && !(self.liste == "kampfkunst" && self.bezug.is_empty() && self.felder.contains_key("Volk"))
    }
}

impl Regelwerk {
    pub fn leer(satz: &str) -> Self {
        Self { formatversion: REGELFORMAT, id: satz.into(), name: String::new(), eintraege: vec![], verlauf: vec![], ersetzt: vec![], buch: BTreeMap::new(), weitere: Weitere::default() }
    }

    /// Diese Regeln mit einer Schicht darüber (0.6.12): Ein Eintrag der
    /// Schicht ersetzt den mit derselben Kennung, alle anderen kommen dazu.
    /// Ein Eintrag der Liste `ersetzt` nimmt die Liste, die seine Kennung
    /// nach `ersetzt:` nennt, aus den Grundregeln ganz heraus; einer der Liste
    /// `entfaellt` nimmt nur den Eintrag mit seiner Kennung heraus. Die Grundregeln
    /// selbst bleiben, wie sie sind.
    pub fn mit_schicht(&self, schicht: &[Eintrag]) -> Self {
        if schicht.is_empty() {
            return self.clone();
        }
        let weg: Vec<&str> = schicht.iter().filter(|e| e.liste == "ersetzt").filter_map(|e| e.id.strip_prefix("ersetzt:")).collect();
        let eigene = |id: &str| schicht.iter().any(|e| e.id == id);
        let mut aus = self.clone();
        aus.eintraege.retain(|e| !weg.contains(&e.liste.as_str()) && !eigene(&e.id));
        // `entfaellt` nimmt einen einzelnen Eintrag der Grundregeln heraus.
        aus.eintraege.extend(schicht.iter().filter(|e| e.liste != "ersetzt" && e.liste != "entfaellt").cloned());
        aus
    }

    pub fn eintrag(&self, id: &str) -> Option<&Eintrag> {
        self.eintraege.iter().find(|e| e.id == id)
    }

    pub fn liste<'a>(&'a self, liste: &'a str) -> impl Iterator<Item = &'a Eintrag> {
        self.eintraege.iter().filter(move |e| e.liste == liste)
    }

    /// Die geltende Fassung.
    pub fn fassung(&self) -> Option<&Fassung> {
        self.verlauf.iter().max_by_key(|f| (f.am, f.id.clone()))
    }

    /// Mit den Änderungen eines Entwurfs, ohne sie zu übernehmen.
    pub fn mit(&self, entwurf: &Entwurf) -> Self {
        let mut neu = self.clone();
        neu.eintraege.retain(|e| !entwurf.entfernt.contains(&e.id));
        for e in &entwurf.eintraege {
            match neu.eintraege.iter_mut().find(|x| x.id == e.id) {
                Some(da) => *da = e.clone(),
                None => neu.eintraege.push(e.clone()),
            }
        }
        neu
    }
}

/// Was die Spielleitung ändern will, bevor es gilt. Liegt je Gerät für sich,
/// damit ein angefangener Entwurf einen Neustart übersteht.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entwurf {
    /// Neue und geänderte Einträge, jeweils ganz.
    pub eintraege: Vec<Eintrag>,
    pub entfernt: Vec<String>,
    pub notiz: String,
}

impl Entwurf {
    pub fn ist_leer(&self) -> bool {
        self.eintraege.is_empty() && self.entfernt.is_empty()
    }

    /// Der Entwurf, der aus `von` genau die Einträge von `nach` macht.
    fn unterschied(von: &Regelwerk, nach: &[Eintrag], notiz: String) -> Self {
        let ziel: BTreeSet<&str> = nach.iter().map(|e| e.id.as_str()).collect();
        let da: BTreeMap<&str, &Eintrag> = von.eintraege.iter().map(|e| (e.id.as_str(), e)).collect();
        Self {
            eintraege: nach.iter().filter(|e| da.get(e.id.as_str()) != Some(e)).cloned().collect(),
            entfernt: von.eintraege.iter().filter(|e| !ziel.contains(e.id.as_str())).map(|e| e.id.clone()).collect(),
            notiz,
        }
    }
}

/// Was am Entwurf nicht stimmt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Befund {
    pub eintrag: String,
    pub name: String,
    /// Sonst ist es nur ein Hinweis.
    pub fehler: bool,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Aenderung {
    pub id: String,
    pub liste: String,
    pub name: String,
    /// `neu`, `geaendert` oder `entfernt`.
    pub was: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wertwechsel {
    pub id: String,
    pub name: String,
    pub alt: String,
    pub neu: String,
}

/// Ein Charakter, bei dem sich etwas ändert.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Betroffen {
    /// Kennung des Bogens, leer bei einer Probefigur (0.6.16).
    pub bogen: String,
    pub name: String,
    /// Name seiner Kampagne, leer ohne.
    pub kampagne: String,
    pub ruhestand: bool,
    /// Was die Regelprüfung danach neu bemängelt.
    pub hinweise: Vec<String>,
    /// Eine erfundene Figur zur Anschauung, kein echter Charakter.
    pub probefigur: bool,
    pub werte: Vec<Wertwechsel>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pruefung {
    pub befunde: Vec<Befund>,
    pub aenderungen: Vec<Aenderung>,
    pub betroffen: Vec<Betroffen>,
    /// So viele echte Charaktere wurden verglichen.
    pub charaktere: usize,
    /// Charaktere, die sich nicht lesen ließen.
    pub unlesbar: usize,
    /// Gehört zum Übernehmen: Es gilt nur, was hier zu sehen war.
    pub stand: String,
}

/// Der Platz eines Regelsatzes in einem Datenordner.
#[derive(Debug, Clone)]
pub struct Regelordner {
    daten: Datenordner,
    satz: String,
}

fn kaputt(grund: impl Into<String>) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

impl Regelordner {
    pub fn neu(daten: &Datenordner) -> Ergebnis<Self> {
        if daten.wurzel.join(ORDNER).join(ARBEITSBEREICH_DATEI).exists() {
            return Err(Fehler::NameReserviert(ORDNER.into()));
        }
        Ok(Self { daten: daten.clone(), satz: GRUNDSATZ.into() })
    }

    fn ordner(&self) -> PathBuf {
        self.daten.wurzel.join(ORDNER).join(&self.satz)
    }

    pub fn pfad(&self) -> PathBuf {
        self.ordner().join(DATEI)
    }

    fn fassungspfad(&self, id: &str) -> Ergebnis<PathBuf> {
        Ok(self.ordner().join("fassungen").join(format!("{}.json", Kennung::parse(id)?.als_str())))
    }

    fn entwurfspfad(&self, geraet: &str) -> PathBuf {
        let sauber: String = geraet.chars().filter(|z| z.is_ascii_alphanumeric()).collect();
        self.ordner().join(format!("entwurf-{sauber}.json"))
    }

    pub fn lies(&self) -> Ergebnis<Regelwerk> {
        let pfad = self.pfad();
        if !pfad.is_file() {
            return Ok(Regelwerk::leer(&self.satz));
        }
        Regelwerk::aus_bytes(&ablage::lies_bytes(&pfad)?, &pfad)
    }

    pub fn lies_entwurf(&self, geraet: &str) -> Ergebnis<Entwurf> {
        let pfad = self.entwurfspfad(geraet);
        if !pfad.is_file() {
            return Ok(Entwurf::default());
        }
        serde_json::from_slice(&ablage::lies_bytes(&pfad)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad, grund: format!("Zeile {}, Spalte {}", e.line(), e.column()) })
    }

    pub fn speichere_entwurf(&self, geraet: &str, entwurf: &Entwurf) -> Ergebnis<()> {
        let pfad = self.entwurfspfad(geraet);
        if entwurf.ist_leer() && entwurf.notiz.is_empty() {
            return match platte::remove_file(&pfad) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(kaputt(format!("Der Entwurf lässt sich nicht löschen: {e}"))),
                _ => Ok(()),
            };
        }
        schreibe_verschluesselt(&self.daten, &pfad, &serde_json::to_string(entwurf).expect("immer schreibbar"))
    }

    /// Eine fertige Regeldatei als Entwurf. Übernommen ist damit noch nichts.
    pub fn aus_datei(&self, bytes: &[u8]) -> Ergebnis<Entwurf> {
        if bytes.len() > GROESSTE_DATEI {
            return Err(kaputt("Diese Datei ist zu groß für ein Regelwerk."));
        }
        let neu = Regelwerk::aus_bytes(bytes, &PathBuf::from(DATEI)).map_err(|f| match f {
            Fehler::FormatZuNeu { .. } => f,
            _ => kaputt("Diese Datei ist kein Regelwerk."),
        })?;
        if neu.eintraege.is_empty() {
            return Err(kaputt("In dieser Datei steht kein einziger Eintrag."));
        }
        let notiz = if neu.name.is_empty() { "Aus einer Datei".into() } else { format!("Aus einer Datei: {}", neu.name) };
        let da = self.lies()?;
        Ok(Entwurf::unterschied(&da, &mit_eigenem(&da, neu.eintraege), notiz))
    }

    /// Die Regeln samt Entwurf als Regeldatei, so wie [`Self::aus_datei`] sie
    /// liest (0.6.16). Verlauf und Beilagen gehören nicht hinein. Zauber der
    /// anderen Welt bleiben dort beim Einlesen, auch wenn sie hier gelöscht sind.
    pub fn als_datei(&self, entwurf: &Entwurf) -> Ergebnis<String> {
        let neu = self.lies()?.mit(entwurf);
        Ok(Regelwerk { name: entwurf.notiz.trim().into(), eintraege: neu.eintraege, ..Regelwerk::leer(&self.satz) }.text())
    }

    /// Eine frühere Fassung als Entwurf.
    pub fn aus_fassung(&self, id: &str) -> Ergebnis<Entwurf> {
        let jetzt = self.lies()?;
        let wann = jetzt.verlauf.iter().find(|f| f.id == id).map(|f| f.am).unwrap_or_default();
        let pfad = self.fassungspfad(id)?;
        if !pfad.is_file() {
            return Err(kaputt("Diese Fassung ist nicht mehr da."));
        }
        let eintraege: Vec<Eintrag> = serde_json::from_slice(&ablage::lies_bytes(&pfad)?).map_err(|_| kaputt("Diese Fassung lässt sich nicht lesen."))?;
        let tag = Timestamp::from_millisecond(wann).map(|t| t.strftime("%d.%m.%Y").to_string()).unwrap_or_default();
        Ok(Entwurf::unterschied(&jetzt, &mit_eigenem(&jetzt, eintraege), format!("Zurück zur Fassung vom {tag}")))
    }

    /// Welche Fassungen noch daliegen, damit die Liste nur sie anbietet.
    pub fn vorhandene_fassungen(&self) -> BTreeSet<String> {
        std::fs::read_dir(self.ordner().join("fassungen")).into_iter().flatten().flatten().filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".json")?.to_string())).collect()
    }

    /// Prüft den Entwurf und zeigt, bei wem sich was ändert.
    pub fn pruefe(&self, entwurf: &Entwurf) -> Ergebnis<Pruefung> {
        self.pruefe_mit(entwurf).map(|(p, ..)| p)
    }

    fn pruefe_mit(&self, entwurf: &Entwurf) -> Ergebnis<(Pruefung, Regelwerk, Regelwerk)> {
        let alt = self.lies()?;
        let neu = alt.mit(entwurf);
        let gefunden = Bogenordner::neu(&self.daten)?.alle();
        let unlesbar = gefunden.iter().filter(|g| g.ergebnis.is_err()).count();
        let boegen: Vec<Bogen> = gefunden.into_iter().filter_map(|g| g.ergebnis.ok()).collect();
        // Jeder rechnet nach den Regeln seiner Kampagne, wie auf dem Bogen (0.6.16).
        let schichten = Schichten::neu(&self.daten, &alt);
        // Gefallene ändern sich nicht mehr, ein Profil ist kein Charakter.
        let im_spiel: Vec<&Bogen> = boegen.iter().filter(|b| b.zustand != GEFALLEN && b.art != "profil").collect();
        let aenderungen = aenderungen(&alt, entwurf);
        let geaendert: Vec<&str> = aenderungen.iter().map(|a| a.id.as_str()).collect();
        let mut betroffen: Vec<Betroffen> = Vec::new();
        for b in &im_spiel {
            let (vorher, nachher) = (schichten.regeln(&alt, b), schichten.regeln(&neu, b));
            let werte = vergleiche(&rechner::rechne(&vorher, b), &rechner::rechne(&nachher, b));
            let hinweise = neue_hinweise(&vorher, &nachher, b);
            if !werte.is_empty() || !hinweise.is_empty() {
                let kampagne = schichten.kampagne(b).map(|k| k.1).unwrap_or_default();
                betroffen.push(Betroffen { bogen: b.id.to_string(), name: b.name.clone(), kampagne, ruhestand: b.zustand == RUHESTAND, hinweise, probefigur: false, werte });
            }
        }
        for b in rechner::probefiguren(&neu, &geaendert) {
            let werte = vergleiche(&rechner::rechne(&alt, &b), &rechner::rechne(&neu, &b));
            if !werte.is_empty() {
                betroffen.push(Betroffen { bogen: String::new(), name: b.name, kampagne: String::new(), ruhestand: false, hinweise: vec![], probefigur: true, werte });
            }
        }
        let befunde = befunde(&alt, &neu, entwurf, &boegen);
        let mut h = DefaultHasher::new();
        // Bögen gehören dazu: Ein neuer Charakter kann betroffen sein.
        serde_json::to_string(&(&alt, entwurf, &boegen, schichten.stand())).expect("immer schreibbar").hash(&mut h);
        let pruefung = Pruefung { befunde, aenderungen, betroffen, charaktere: im_spiel.len(), unlesbar, stand: format!("{:016x}", h.finish()) };
        Ok((pruefung, alt, neu))
    }

    /// Macht aus dem Entwurf die neue Fassung. `stand` ist der der Prüfung,
    /// die die Spielleitung bestätigt hat: Hat sich seitdem etwas geändert,
    /// geschieht nichts. Wer das hier ruft, hält die Schreibsperre der App.
    pub fn uebernimm(&self, entwurf: &Entwurf, stand: &str, s: Schreiber) -> Ergebnis<Regelwerk> {
        self.uebernimm_um(entwurf, stand, s, Timestamp::now().as_millisecond())
    }

    fn uebernimm_um(&self, entwurf: &Entwurf, stand: &str, s: Schreiber, jetzt: i64) -> Ergebnis<Regelwerk> {
        let (pruefung, alt, mut neu) = self.pruefe_mit(entwurf)?;
        if pruefung.stand != stand {
            return Err(kaputt("Seit dem Prüfen hat sich etwas geändert. Bitte noch einmal prüfen."));
        }
        if let Some(b) = pruefung.befunde.iter().find(|b| b.fehler) {
            return Err(kaputt(format!("{}: {}", b.name, b.text)));
        }
        if pruefung.aenderungen.is_empty() {
            return Err(kaputt("Der Entwurf ändert nichts."));
        }
        let mut wert = serde_json::to_value(&neu).expect("immer schreibbar");
        mache_eindeutig(&mut wert);
        neu = serde_json::from_value(wert).expect("eben geschrieben");
        // Immer nach der vorigen, auch wenn die Uhr nachgeht.
        let am = jetzt.max(alt.fassung().map_or(0, |f| f.am + 1));
        let fassung = Fassung { id: Kennung::neu().als_str().into(), am, von: s.wer.into(), notiz: entwurf.notiz.trim().into(), geaendert: pruefung.aenderungen.len() as u32, ..Default::default() };
        neu.verlauf.push(fassung.clone());
        vermerke(Some(&alt), &mut neu, s, jetzt);
        // Erst die Fassung, dann das Regelwerk: So nennt der Verlauf nie eine,
        // die es nicht gibt.
        schreibe_verschluesselt(&self.daten, &self.fassungspfad(&fassung.id)?, &serde_json::to_string(&neu.eintraege).expect("immer schreibbar"))?;
        schreibe_verschluesselt(&self.daten, &self.pfad(), &neu.text())?;
        self.raeume_auf(&neu);
        Ok(neu)
    }

    /// Alte Fassungen gehen, ohne dass etwas davon abhinge.
    fn raeume_auf(&self, r: &Regelwerk) {
        let mut verlauf: Vec<&Fassung> = r.verlauf.iter().collect();
        verlauf.sort_by_key(|f| std::cmp::Reverse(f.am));
        for f in verlauf.iter().skip(HOECHSTENS_FASSUNGEN) {
            if let Ok(pfad) = self.fassungspfad(&f.id) {
                let _ = platte::remove_file(pfad);
            }
        }
    }

    /// Ändert Angaben, die nichts am Rechnen ändern, sofort und ohne neue
    /// Fassung (0.6.5): wer einen Zauber sieht, welcher Artikel dazugehört.
    fn setze(&self, ids: &[String], s: Schreiber, tu: impl Fn(&mut Eintrag)) -> Ergebnis<(Regelwerk, Regelwerk)> {
        let alt = self.lies()?;
        let mut neu = alt.clone();
        neu.eintraege.iter_mut().filter(|e| ids.contains(&e.id)).for_each(&tu);
        if neu != alt {
            vermerke(Some(&alt), &mut neu, s, Timestamp::now().as_millisecond());
            schreibe_verschluesselt(&self.daten, &self.pfad(), &neu.text())?;
        }
        // Ein offener Entwurf soll es beim Übernehmen nicht zurückdrehen.
        let mut entwurf = self.lies_entwurf(s.geraet)?;
        let vorher = entwurf.clone();
        entwurf.eintraege.iter_mut().filter(|e| ids.contains(&e.id)).for_each(&tu);
        if entwurf != vorher {
            self.speichere_entwurf(s.geraet, &entwurf)?;
        }
        Ok((alt, neu))
    }

    /// Welcher Wikiartikel zu einem Eintrag gehört, leer für keinen.
    pub fn setze_artikel(&self, paare: &BTreeMap<String, String>, s: Schreiber) -> Ergebnis<Regelwerk> {
        let ids: Vec<String> = paare.keys().cloned().collect();
        self.setze(&ids, s, |e| e.artikel = paare[&e.id].clone()).map(|(_, neu)| neu)
    }

    /// Zeigt Zauber allen Spielern oder nur noch denen, die sie schon haben.
    pub fn setze_oeffentlich(&self, ids: &[String], an: bool, s: Schreiber) -> Ergebnis<Regelwerk> {
        if !an {
            // Erst die Bögen: Wer den Zauber hat, behält ihn.
            let boegen = Bogenordner::neu(&self.daten)?;
            for alt in boegen.alle().into_iter().filter_map(|g| g.ergebnis.ok()) {
                let mut neu = alt.clone();
                crate::bogenreise::behalte(ids, &mut neu);
                if neu != alt {
                    boegen.speichere(Some(&alt), &neu, s)?;
                }
            }
        }
        self.setze(ids, s, |e| e.oeffentlich = an && e.liste == "zauber").map(|(_, neu)| neu)
    }

    /// Ein ersetzter Eintrag ist gesehen und braucht keinen Hinweis mehr.
    pub fn erledige(&self, id: &str, s: Schreiber) -> Ergebnis<Regelwerk> {
        let jetzt = Timestamp::now().as_millisecond();
        let alt = self.lies()?;
        let mut neu = alt.clone();
        neu.ersetzt.iter_mut().filter(|e| e.id == id && e.erledigt == 0).for_each(|e| e.erledigt = jetzt);
        vermerke(Some(&alt), &mut neu, s, jetzt);
        schreibe_verschluesselt(&self.daten, &self.pfad(), &neu.text())?;
        Ok(neu)
    }
}

/// Was die Spielleitung in der App dazugetan hat, bleibt beim Einlesen einer
/// Datei: ihre Zauber, wer sie sieht, und die Verweise aufs Wiki (0.6.5).
fn mit_eigenem(da: &Regelwerk, mut neu: Vec<Eintrag>) -> Vec<Eintrag> {
    let ids: BTreeSet<String> = neu.iter().map(|e| e.id.clone()).collect();
    for e in &mut neu {
        let Some(alt) = da.eintrag(&e.id) else { continue };
        e.oeffentlich |= alt.oeffentlich;
        if e.artikel.is_empty() {
            e.artikel = alt.artikel.clone();
        }
    }
    neu.extend(da.liste("zauber").filter(|z| !ids.contains(&z.id)).cloned());
    neu
}

/// Ist das, ab dem Datenordner, die Datei eines Regelwerks?
pub fn ist_regelwerk(rel: &str) -> bool {
    matches!(rel.split('/').collect::<Vec<_>>()[..], [ORDNER, _, DATEI])
}

fn aenderungen(alt: &Regelwerk, entwurf: &Entwurf) -> Vec<Aenderung> {
    let zeile = |e: &Eintrag, was| Aenderung { id: e.id.clone(), liste: e.liste.clone(), name: e.name.clone(), was };
    let da: BTreeMap<&str, &Eintrag> = alt.eintraege.iter().map(|e| (e.id.as_str(), e)).collect();
    let mut aus: Vec<Aenderung> = entwurf
        .eintraege
        .iter()
        .filter_map(|e| match da.get(e.id.as_str()) {
            None => Some(zeile(e, "neu")),
            Some(a) if *a != e => Some(zeile(e, "geaendert")),
            _ => None,
        })
        .collect();
    aus.extend(entwurf.entfernt.iter().filter_map(|id| da.get(id.as_str())).map(|e| zeile(e, "entfernt")));
    aus
}

fn vergleiche(alt: &Rechnung, neu: &Rechnung) -> Vec<Wertwechsel> {
    let (a, n) = (alt.uebersicht(), neu.uebersicht());
    let wert = |l: &[(String, String, String)], id: &str| l.iter().find(|z| z.0 == id).map(|z| z.2.clone());
    let mut aus = Vec::new();
    for (id, name, w) in &n {
        let vorher = wert(&a, id);
        if vorher.as_ref() != Some(w) {
            aus.push(Wertwechsel { id: id.clone(), name: name.clone(), alt: vorher.unwrap_or_else(|| "–".into()), neu: w.clone() });
        }
    }
    aus.extend(a.iter().filter(|z| wert(&n, &z.0).is_none()).map(|(id, name, w)| Wertwechsel { id: id.clone(), name: name.clone(), alt: w.clone(), neu: "–".into() }));
    aus
}

/// Was die Regelprüfung an diesem Bogen erst nach der Änderung bemängelt.
fn neue_hinweise(alt: &Regelwerk, neu: &Regelwerk, b: &Bogen) -> Vec<String> {
    // Bei Punkten und Werten ändert sich oft nur die Zahl im Satz: Sie steht
    // schon in der Tabelle. Neu ist, was es an dieser Stelle vorher nicht gab.
    let kern = |x: &bogenpruefung::Befund| {
        let zaehlt = x.stelle.starts_with("budget:") || x.stelle.starts_with("wert:");
        (x.gruppe, x.stelle.clone(), if zaehlt { String::new() } else { x.text.chars().filter(|c| !c.is_ascii_digit()).collect() })
    };
    let bisher: Vec<_> = bogenpruefung::befunde(alt, b).iter().map(kern).collect();
    let mut aus: Vec<String> = Vec::new();
    for x in bogenpruefung::befunde(neu, b) {
        if !bisher.contains(&kern(&x)) && !aus.contains(&x.text) {
            aus.push(x.text);
        }
    }
    aus
}

/// Alles, was ein Bogen aus den Regeln nennt.
fn nennt(b: &Bogen) -> BTreeSet<&str> {
    let faehigkeiten = b.faehigkeiten.iter().chain(b.seiten.iter().flat_map(|s| &s.stufen).flat_map(|s| &s.faehigkeiten)).chain(b.gegenstaende.iter().flat_map(|g| &g.faehigkeiten));
    b.wahl
        .iter()
        .map(|w| w.vorlage.as_str())
        .chain(b.grundwerte.iter().chain(&b.proben).map(|p| p.id.as_str()))
        .chain(faehigkeiten.map(|f| f.vorlage.as_str()))
        .chain(b.gegenstaende.iter().map(|g| g.vorlage.as_str()))
        .chain(b.abweichungen.iter().map(|a| a.ziel.as_str()))
        .chain(b.uebernommen.iter().map(|u| u.ziel.as_str()))
        .chain(b.vorraete.iter().map(|v| v.id.as_str()))
        .chain(b.aufstiege.iter().flat_map(|a| a.gewaehlt.iter().map(|g| g.rsplit(':').next().unwrap_or(g)).chain([a.klasse.as_str()])))
        .filter(|v| !v.is_empty())
        .collect()
}

fn befunde(alt: &Regelwerk, neu: &Regelwerk, entwurf: &Entwurf, boegen: &[Bogen]) -> Vec<Befund> {
    let mut aus = Vec::new();
    let mut melde = |e: &Eintrag, fehler: bool, text: String| aus.push(Befund { eintrag: e.id.clone(), name: if e.name.is_empty() { "Ohne Namen".into() } else { e.name.clone() }, fehler, text });
    let ids: BTreeSet<&str> = neu.eintraege.iter().map(|e| e.id.as_str()).collect();
    let vorher: BTreeMap<&str, &Eintrag> = alt.eintraege.iter().map(|e| (e.id.as_str(), e)).collect();
    let name_von = |id: &str| neu.eintrag(id).or(vorher.get(id).copied()).map_or_else(|| id.to_string(), |e| e.name.clone());
    for id in &entwurf.entfernt {
        let Some(e) = vorher.get(id.as_str()) else { continue };
        let nutzer = boegen.iter().filter(|b| nennt(b).contains(id.as_str())).count();
        if nutzer > 0 {
            melde(e, true, format!("{} noch damit. Stell den Eintrag auf „nicht mehr wählbar“, statt ihn zu löschen.", if nutzer == 1 { "1 Charakter spielt".into() } else { format!("{nutzer} Charaktere spielen") }));
        }
        let verweise: Vec<&str> = neu.eintraege.iter().filter(|x| verweise(x).contains(&id.as_str())).map(|x| x.name.as_str()).take(4).collect();
        if !verweise.is_empty() {
            melde(e, true, format!("Darauf verweisen noch: {}.", verweise.join(", ")));
        }
    }
    let mut gesehen = BTreeSet::new();
    for e in &entwurf.eintraege {
        if !gesehen.insert(&e.id) {
            melde(e, true, "Dieselbe Kennung steht zweimal im Entwurf.".into());
        }
        if e.id.trim().is_empty() || e.id.contains([':', '/', ' ']) {
            melde(e, true, "Die Kennung ist leer oder enthält ein unerlaubtes Zeichen.".into());
        }
        if e.name.trim().is_empty() {
            melde(e, true, "Der Name fehlt.".into());
        }
        if !LISTEN.iter().any(|(l, _)| *l == e.liste) {
            melde(e, true, "Diese Liste kennt die App nicht.".into());
        }
        if vorher.get(e.id.as_str()).is_some_and(|v| v.liste != e.liste) {
            melde(e, true, "Ein Eintrag kann nicht in eine andere Liste wechseln.".into());
        }
        if e.liste == "zauber" {
            let fehlt: Vec<&str> = [("Aktionsart", e.aktionsarten.is_empty()), ("Begrenzung", e.begrenzungen.is_empty()), ("Element", e.element.is_empty())].into_iter().filter(|x| x.1).map(|x| x.0).collect();
            if !fehlt.is_empty() {
                melde(e, true, format!("Ein Zauber braucht noch: {}.", fehlt.join(", ")));
            }
        }
        if e.liste == "probe" && e.bezug.len() != 3 {
            melde(e, true, "Eine Probe braucht genau drei Werte, auf die gewürfelt wird.".into());
        }
        for v in verweise(e).into_iter().filter(|v| !ids.contains(v) && !entwurf.entfernt.iter().any(|x| x == v)) {
            melde(e, true, format!("„{v}“ gibt es im Regelwerk nicht."));
        }
        for w in &e.wirkungen {
            if let Err(grund) = rechner::pruefe_wirkung(neu, w) {
                melde(e, true, grund);
            }
        }
        for b in &e.bedingt {
            if !BEDINGUNGEN.contains(&b.bei.as_str()) {
                melde(e, true, format!("Die Bedingung „{}“ kennt die App nicht.", b.bei));
            }
            for w in &b.wirkungen {
                if let Err(grund) = rechner::pruefe_bedingt(neu, w) {
                    melde(e, true, grund);
                }
            }
        }
        for s in &e.schutz {
            if !crate::bogen::SCHUTZARTEN.contains(&s.art.as_str()) || s.name.trim().is_empty() || !matches!(s.bei.as_str(), "" | "schild") {
                melde(e, true, format!("Der Schutz „{}“ ist unvollständig oder hat eine unbekannte Art.", s.name));
            }
            if !s.auswahl.is_empty() {
                let doppelt = s.auswahl.iter().enumerate().any(|(i, n)| n.trim().is_empty() || s.auswahl[..i].contains(n));
                if doppelt || s.auswahl.len() < 2 || s.anzahl as usize > s.auswahl.len() || e.schutz.iter().filter(|x| !x.auswahl.is_empty() && x.ab_level == s.ab_level).count() > 1 {
                    melde(e, true, format!("Die Auswahl „{}“ braucht mindestens zwei verschiedene Möglichkeiten und nicht weniger, als man sich aussuchen soll. Je Level darf es nur eine geben, mehrere Plätze stehen als „anzahl“.", s.name));
                }
            }
        }
        if let Some((_, w)) = e.kennzeichen.iter().find(|(_, w)| !KENNZEICHEN.contains(&w.as_str())) {
            melde(e, true, format!("Das Kennzeichen „{w}“ kennt die App nicht."));
        }
        for f in &e.formen {
            if f.form.titel.trim().is_empty() || e.bezug.is_empty() {
                melde(e, true, "Eine Form braucht einen Namen und unter „Gehört zu“, wer sie bekommt.".into());
            }
            for a in &f.form.wirkung {
                if !neu.eintrag(&a.ziel).is_some_and(|x| matches!(x.liste.as_str(), "grundwert" | "wert" | "vorrat" | "probe")) || !crate::bogen::ABWEICHUNGSARTEN.contains(&a.art.as_str()) {
                    melde(e, true, format!("Die Form „{}“ ändert „{}“, das geht nicht.", f.form.titel, a.ziel));
                }
            }
            let vorraete = f.form.faehigkeiten.iter().flat_map(|x| &x.kosten).map(|k| &k.vorrat).chain(&f.form.nach_schlaf_voll);
            for v in vorraete.filter(|v| neu.eintrag(v).is_none_or(|x| x.liste != "vorrat")) {
                melde(e, true, format!("Die Form „{}“ nennt den Vorrat „{v}“, den es nicht gibt.", f.form.titel));
            }
        }
        if !e.fuellt_aus.is_empty() && (e.liste != "vorrat" || e.fuellt_aus == e.id || neu.eintrag(&e.fuellt_aus).is_none_or(|v| v.liste != "vorrat")) {
            melde(e, true, "Er kann sich nur aus einem anderen Vorrat füllen.".into());
        }
        if let Some(kreis) = rechner::kreis(neu, &e.id) {
            melde(e, true, format!("Diese Formel braucht sich selbst: {}.", kreis.iter().map(|i| name_von(i)).collect::<Vec<_>>().join(", ")));
        }
        if neu.eintraege.iter().any(|x| x.id != e.id && x.liste == e.liste && x.gruppe == e.gruppe && x.bezug == e.bezug && x.name.trim().to_lowercase() == e.name.trim().to_lowercase()) {
            melde(e, false, "In dieser Liste gibt es den Namen schon.".into());
        }
    }
    aus
}

/// Kennungen anderer Einträge, die dieser nennt.
fn verweise(e: &Eintrag) -> Vec<&str> {
    // Auch, was er mitbringt, gibt oder woraus er sich füllt (0.6.21).
    let ziele = e.wirkungen.iter().chain(e.bedingt.iter().flat_map(|b| &b.wirkungen)).filter_map(|w| w.ziel.split_once(':').filter(|(vor, _)| matches!(*vor, "bringt" | "gibt" | "geuebt" | "wurf")).map(|(_, id)| id));
    let glieder = e.formel.iter().chain(e.wirkungen.iter().flat_map(|w| &w.glieder)).map(|g| rechner::ohne_vorsatz(&g.von));
    e.bezug.iter().map(String::as_str).chain(glieder).chain(ziele).chain([e.element.as_str(), e.tabelle_nach.as_str(), e.fuellt_aus.as_str()]).filter(|v| !v.is_empty() && !rechner::EIGENE.contains(v)).collect()
}

/// Aus einem ersetzten Stück der Eintrag, wie er auf dem anderen Gerät war.
pub fn ersetzter_eintrag(e: &Ersetzt) -> Option<Eintrag> {
    match &e.wert {
        Value::Null => None,
        w => serde_json::from_value(w.clone()).ok().filter(|_| e.ort.starts_with("eintraege/=")),
    }
}

/// Vereint zwei Regelwerke, für Tests und den Abgleich.
pub fn vereine_regeln(a: &Regelwerk, b: &Regelwerk) -> Ergebnis<Regelwerk> {
    vereine(a, b)
}

#[cfg(test)]
#[path = "regelwerk_tests.rs"]
pub(crate) mod tests;
