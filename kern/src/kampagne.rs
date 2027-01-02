//! Kampagnen im Arbeitsbereich „Pen & Paper“ (0.6.8).
//!
//! Je Kampagne liegt eine Datei `kampagnen/<Kennung>/kampagne.json` an, ihre
//! Bilder und ihre Schrift daneben. Vereint wird sie zwischen den Geräten der
//! Spielleitung Zeile für Zeile wie ein Bogen ([`crate::bogen::vereine`]).
//! Mit den Arbeitsbereichen der Art „Kampagne“ hat das nichts zu tun.
//!
//! **Plätze.** Ein Spieler bittet an seinem Bogen um einen Platz
//! (`Bogen::kampagnen`, als `<Kampagne>/<Platz>`). Wer ihn bekommt,
//! entscheidet die App der Spielleitung in [`Datenordner::ordne_plaetze`]:
//! Was in [`Platz::bogen`] steht, gilt.
//!
//! **Was Spieler sehen.** Zu ihnen geht nie diese Datei, sondern nur
//! [`Sicht`]. Sie wird Feld für Feld aus dem gebaut, was sie sehen dürfen.
//! Ein neues Feld bleibt also hier, bis es dort jemand ausdrücklich nennt.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::dateiordner;
use crate::ablage;
use crate::bogen::{Bogen, Bogenordner, Ersetzt, Freigabe, Mappe, Schreiber, Seite, Vereinbar, Vermerk, Weitere, gib_kennungen, kannte, leer, mache_eindeutig, schreibe_verschluesselt, teil, vereine, vermerke};
use crate::bogenreise::{fuer_spieler, kennungen_in};
use crate::datenordner::{ARBEITSBEREICH_DATEI, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::geschichte::{self, Weggang};
use crate::karte::{self, Karte, Kartensicht};
use crate::kennung::Kennung;
use crate::machtapparat::{Gegner, Plan, Ressource, Termin, Vertreter, Wissen};
use crate::papierkorb::{Art, Papierkorb};
use crate::regelwerk::{Eintrag, Regelwerk};
use crate::unterschriften::{self, Antwort, Antwortsicht, Blatt, Blattsicht};

pub const ORDNER: &str = "kampagnen";
pub const DATEI: &str = "kampagne.json";
pub const FORMAT: u32 = 1;
/// Wer so heißt, dem gehört ein Bogen der Spielleitung.
const SPIELLEITUNG: &str = "spielleitung";
pub const VORBEREITUNG: &str = "vorbereitung";
pub const BEENDET: &str = "beendet";
/// Der Server nimmt je Datei höchstens 6 MB verschlossen an.
pub const GROESSTES_BILD: usize = 2_500_000;
pub const GROESSTE_SCHRIFT: usize = 1_000_000;
/// Größer darf keine Datei im Kampagnenordner sein (0.6.9).
pub const GROESSTE_ABLAGE: usize = 10_000_000;
/// So große Stücke davon reisen zu den Spielern.
pub const STUECK: usize = 2_000_000;
/// So viele Stücke darf eine Kampagne gleichzeitig freigeben. Der Dienst nimmt
/// je Spieler 200 an, Bilder und Schriften zählen mit.
pub const STUECKE_FREI: usize = 120;
const GELOESCHT_BLEIBT: i64 = 30 * 24 * 60 * 60 * 1000;

teil!(
    /// Nur eine Kennung, etwa ein erlaubtes Volk oder ein eingeladenes Konto.
    Nennung {
        id: String,
    }
);

teil!(
    Platz {
        id: String,
        /// Leer heißt „Freier Charakter“.
        name: String,
        /// Für dieses Konto freigehalten. Leer ist er für alle Eingeladenen.
        konto: String,
        /// Wer ihn hat.
        bogen: String,
        /// Welche Fraktion er vertritt (0.6.14). Wer hier sitzt, gilt bei ihr
        /// als zugeordnet und stimmt für sie ab.
        fraktion: String,
        /// Höchstes vorgesehenes Level, 0 ohne Angabe. Gemeldet, nie gesperrt.
        level_bis: u32,
        /// Ob für diesen Platz statt der Auswahl der Kampagne `voelker` gilt.
        eigene_voelker: bool,
        voelker: Vec<Nennung>,
        /// Ein Blatt nur für den, der hier sitzt (0.6.14).
        auftrag: String,
    }
);

teil!(
    /// Wer hier einmal mitspielte und jetzt nicht mehr (0.6.26).
    Ehemalig {
        id: String,
        konto: String,
        bogen: String,
        /// Wie der Charakter hieß, als er ging.
        name: String,
        platz: String,
        /// Seit wann er mitspielte, in Millisekunden. 0, wenn es niemand weiß.
        von: i64,
        bis: i64,
        /// Die Datei mit dem, was er beim Weggang sehen durfte.
        sicht: String,
    }
);

teil!(
    /// Der Abschluss einer Kampagne (0.6.26).
    Abschluss {
        /// Wann sie abgeschlossen wurde. 0, solange sie offen ist.
        am: i64,
        /// Ob sie einen Friedhof hat. Er zeigt sich nur nach dem Abschluss.
        friedhof: bool,
        /// Ein eigenes Bild dafür, sonst gilt der Park mit ihrem Namen.
        friedhofsbild: String,
        /// Der Schmuckrahmen um die eingefrorenen Bögen.
        rahmen: String,
        /// Der Stand davor, für „Wieder öffnen“.
        vorher: String,
        /// Wie oft sie schon wieder geöffnet wurde.
        runde: u32,
    }
);

teil!(
    /// Ein Teil der Kampagnenseite: `text`, `bild`, `artikel`, `mitspieler`
    /// oder `fraktionen`.
    Block {
        id: String,
        art: String,
        titel: String,
        text: String,
        bild: String,
        /// Bei `artikel`: `Arbeitsbereich/Kennung`.
        ziel: String,
    }
);

teil!(
    /// Wem ein Platz abgesagt wurde. Das sieht nur dieses Konto.
    Absage {
        id: String,
        konto: String,
        bogen: String,
        /// `vergeben`, `schon_dabei`, `nicht_eingeladen` oder `weg`.
        grund: String,
        am: i64,
    }
);

teil!(
    /// Welchen Stand ein Ziel vorher hatte (0.6.9).
    Zielsprung {
        id: String,
        am: i64,
        stand: String,
        sitzung: String,
    }
);

teil!(
    Ziel {
        id: String,
        /// `haupt` oder `neben`, später auch andere.
        art: String,
        text: String,
        /// Bleibt über mehrere Lieferungen gleich (0.6.9).
        kennung: String,
        /// `offen`, `teilweise`, `erreicht` oder `gescheitert`.
        stand: String,
        /// Frühere Stände, der älteste zuerst. Nur für die Spielleitung.
        spruenge: Vec<Zielsprung>,
        /// Woran die Spielleitung es erkennt. Geht nie zu den Spielern.
        erreicht_wenn: String,
        teilweise_wenn: String,
        sicht: String,
    }
);

teil!(
    Sprung {
        id: String,
        am: i64,
        wert: i64,
        grund: String,
        /// In welcher Sitzung es sich änderte (0.6.9).
        sitzung: String,
    }
);

teil!(
    /// Wie eine Fraktion zu einer anderen steht, von −3 bis +3. Die `id` ist
    /// die Kennung der anderen.
    Sympathie {
        id: String,
        wert: i64,
        grund: String,
        sicht: String,
        /// Frühere Stände, der älteste zuerst. Nur für die Spielleitung.
        spruenge: Vec<Sprung>,
    }
);

teil!(
    /// Eine Fraktion. `sicht` und die Felder, die so enden, sind leer für
    /// niemanden, `zugeordnet` oder `alle`.
    Fraktion {
        id: String,
        /// Bleibt über mehrere Lieferungen gleich (0.6.9).
        kennung: String,
        name: String,
        farbe: String,
        wappen: String,
        artikel: String,
        artikel_sicht: String,
        text: String,
        text_sicht: String,
        notiz: String,
        /// Nur das Nötigste zeigen.
        stichpunkte: bool,
        /// Ob es sie für Spieler überhaupt gibt.
        sicht: String,
        /// Der eine Vertreter bis 0.6.18. Beim Lesen wird daraus eine Zeile in
        /// `vertretung`, siehe [`Fraktion::vertreter_alle`].
        vertreter: String,
        vertreter_sicht: String,
        portraet: String,
        portraet_sicht: String,
        /// Ob sie Blätter unterschreibt, siehe [`crate::unterschriften`].
        stimmt: bool,
        /// Kennungen von Bögen.
        charaktere: Vec<Nennung>,
        charaktere_sicht: String,
        ziele: Vec<Ziel>,
        sympathien: Vec<Sympathie>,
        /// Wer für sie spricht (0.6.19). Name, Rolle und Bild sind einzeln freigegeben.
        vertretung: Vec<Vertreter>,
        /// Das Folgende ist der Machtapparat (0.6.19) und nur für die Spielleitung.
        kurzlage: String,
        wissen: Vec<Wissen>,
        ressourcen: Vec<Ressource>,
        plaene: Vec<Plan>,
    }
);

/// Unter dieser Kennung steht der eine Vertreter aus der Zeit vor 0.6.19. Sie
/// ist fest, damit auf jedem Gerät dieselbe Zeile entsteht.
const FRUEHERER: &str = "vertreter";

impl Fraktion {
    /// Alle Vertreter, auch der eine, den eine ältere App eintrug.
    pub fn vertreter_alle(&self) -> Vec<Vertreter> {
        let mut aus = self.vertretung.clone();
        if !(self.vertreter.is_empty() && self.portraet.is_empty()) && !aus.iter().any(|v| v.id == FRUEHERER) {
            aus.insert(0, Vertreter { id: FRUEHERER.into(), name: self.vertreter.clone(), name_sicht: self.vertreter_sicht.clone(), bild: self.portraet.clone(), bild_sicht: self.portraet_sicht.clone(), ..Default::default() });
        }
        aus
    }
}

teil!(
    /// Fasst Sitzungen zusammen, freiwillig (0.6.9).
    Kapitel {
        id: String,
        titel: String,
    }
);

teil!(
    /// Ein Spielabend (0.6.9). Zu den Spielern geht nur die Zusammenfassung,
    /// und die erst mit `frei`.
    Sitzung {
        id: String,
        nummer: i64,
        titel: String,
        /// Der Tag am Tisch, `JJJJ-MM-TT`.
        datum: String,
        welt_von: String,
        welt_bis: String,
        kapitel: String,
        /// `geplant`, `laeuft` oder `beendet`.
        stand: String,
        /// Kennungen der anwesenden Charaktere.
        charaktere: Vec<Nennung>,
        plan: String,
        protokoll: String,
        zusammenfassung: String,
        frei: bool,
    }
);

teil!(
    /// Was geschah und noch nicht im Wiki steht (0.6.9). Geht nie zu den Spielern.
    Ereignis {
        id: String,
        am: i64,
        text: String,
        sitzung: String,
        welt: String,
        charaktere: Vec<Nennung>,
        /// Als `Arbeitsbereich/Kennung`.
        artikel: Vec<Nennung>,
        /// Der Artikel, in den es einging, als `Arbeitsbereich/Kennung`.
        wohin: String,
        /// Wann es gelöscht wurde. So lange lässt es sich zurückholen.
        weg: i64,
    }
);

teil!(
    Schritt {
        id: String,
        text: String,
        fertig: bool,
        geheim: bool,
    }
);

teil!(
    /// `sicht` ist leer für niemanden, `zugeordnet` oder `alle` (0.6.9).
    Quest {
        id: String,
        kennung: String,
        titel: String,
        /// `haupt` oder `neben`.
        art: String,
        text: String,
        auftrag: String,
        artikel: String,
        belohnung: String,
        belohnung_frei: bool,
        /// `offen`, `laeuft`, `erledigt` oder `gescheitert`.
        stand: String,
        sicht: String,
        charaktere: Vec<Nennung>,
        schritte: Vec<Schritt>,
        notiz: String,
    }
);

teil!(
    /// Eine Zeile in einem Werkzeug (0.6.12): ein Gegenstand in einem Fach,
    /// ein Siegel, ein Eintrag einer Nachschlagetabelle. `verdeckt` hält sie
    /// ganz bei der Spielleitung.
    Werkzeugzeile {
        id: String,
        /// Das Fach, von 1 an; 0 ohne festen Platz.
        platz: u32,
        /// Abschnitt oder Register, etwa „Lehre“.
        gruppe: String,
        name: String,
        text: String,
        /// Eine Datei der Kampagne.
        bild: String,
        /// Bei Siegeln: `offen`, `angemeldet` oder `bestanden`.
        status: String,
        /// Was die Spieler erst sehen, wenn es nicht mehr `offen` ist.
        spaeter: String,
        /// Freie Angaben, Name und Wert, in dieser Reihenfolge.
        felder: Vec<Feld>,
        /// Auf einer Sternkarte: der Ort. Von links 0 bis 1000, von oben 0 bis
        /// zur Höhe der Karte.
        x: u32,
        y: u32,
        /// Auf einer Sternkarte: die Sterne, die dieser voraussetzt. Zu jedem
        /// führt eine Linie. Daraus ergibt sich, was Spieler sehen: lesbar ist
        /// ein Stern, sobald alle seine Voraussetzungen entfacht sind; ein
        /// stummer Schemen, sobald eine davon lesbar ist; sonst unsichtbar.
        mit: Vec<String>,
        /// Auf einer Sternkarte: wann der Stern entfacht wurde. Daran erkennt
        /// die Karte der Spieler, was sie noch nicht aufleuchten ließ.
        entfacht: u64,
    }
);

teil!(
    /// Ein Bild einer Sternkarte (0.6.12). `art` sagt, wo es liegt: `himmel`
    /// (mehrere übereinander, von unten nach oben), `nebel`, `berge` (vorn am
    /// unteren Rand), `sternbild` (an einem Ort der Karte, gehört zur Gruppe
    /// `gruppe`), `stern` und `stern_an` (das Bild eines schlafenden und eines
    /// entfachten Sterns).
    Kartenbild {
        id: String,
        art: String,
        /// Eine Datei der Kampagne.
        bild: String,
        /// Bei einem Sternbild: die hellere Fassung für das Aufleuchten.
        hell: String,
        /// Bei einem Sternbild: zu welcher Gruppe von Sternen es gehört.
        gruppe: String,
        /// Bei einem Sternbild: die Mitte und die Breite in Einheiten der Karte.
        x: u32,
        y: u32,
        breite: u32,
    }
);

teil!(
    /// Eine freie Angabe an einer Werkzeugzeile. Die `id` ist ihr Name.
    Feld {
        id: String,
        wert: String,
    }
);

teil!(
    /// Ein Feld, das ein Register eines Buchs vorsieht. Die `id` ist sein Name.
    Felddef {
        id: String,
        /// `text` (eine Zeile), `lang`, `auswahl` oder `versuche`.
        art: String,
        /// Bei `auswahl`: was zur Wahl steht.
        wahl: Vec<Nennung>,
    }
);

teil!(
    /// Ein Register eines Buchs mit seinen Feldern. Die `id` ist sein Name.
    Register {
        id: String,
        felder: Vec<Felddef>,
    }
);

teil!(
    /// Ein Werkzeug einer Kampagne (0.6.12): Fächer mit Gegenständen, Siegel,
    /// ein Buch oder eine Nachschlagetabelle. Jede Kampagne baut sich ihre
    /// eigenen, ohne neuen Programmcode.
    Werkzeug {
        id: String,
        /// `faecher`, `siegel`, `buch` oder `tabelle`.
        art: String,
        name: String,
        text: String,
        /// Zu welchem Charakter es gehört; leer für alle in der Kampagne.
        bogen: String,
        /// Wer es sieht: leer nur die Spielleitung, `zugeordnet` sein Charakter, `alle`.
        sicht: String,
        /// Stand in der Spielwelt, als Text.
        stand: String,
        /// Hintergrund, eine Datei der Kampagne.
        bild: String,
        /// Wie es aussieht: leer schlicht, `urkunde` (Siegel auf einem Blatt
        /// Pergament) oder `rolle` (Fächer in einer Lederrolle).
        aussehen: String,
        /// Bei einer Urkunde die Zeile über dem Titel.
        kopf: String,
        /// Zu einer Gruppe von Zeilen ein erklärender Satz: `id` nennt die
        /// Gruppe, `wert` den Satz.
        gruppen: Vec<Feld>,
        /// So viele Fächer.
        anzahl: u32,
        /// Bei einer Tabelle die Namen der Spalten.
        spalten: Vec<Nennung>,
        /// Bei einem Buch: seine Register mit ihren Feldern. In sie schreibt
        /// der Spieler selbst, die Einträge stehen an seinem Bogen.
        register: Vec<Register>,
        /// Bei einer Sternkarte: ihre Bilder. Die Höhe der Karte steht in
        /// `anzahl` (leer: 1000, so hoch wie breit).
        bilder: Vec<Kartenbild>,
        zeilen: Vec<Werkzeugzeile>,
    }
);

teil!(
    /// Eine Datei im Kampagnenordner (0.6.9). Den Inhalt nennt `datei`.
    Ablage {
        id: String,
        name: String,
        /// So hieß der Ordner bis 0.6.22. Steht noch etwas darin, kam es von
        /// einer älteren App, und [`dateiordner::ordne`] macht `im` daraus.
        ordner: String,
        /// In welchem [`Dateiordner`] sie liegt (0.6.23). Leer: in keinem.
        im: String,
        datei: String,
        groesse: i64,
        frei: bool,
        /// Bleibt verborgen, auch wenn der Ordner frei ist (0.6.23).
        zurueck: bool,
        /// Für wessen Charaktere die Freigabe gilt (0.6.12). Leer: für alle,
        /// die dabei sind. Nennt auch Plätze (0.6.14): Dann gilt sie für den,
        /// der gerade dort sitzt.
        fuer: Vec<Nennung>,
        /// Spieler dürfen darauf zeichnen und schreiben (0.6.17). Nur bei Bildern.
        beschreibbar: bool,
    }
);

teil!(
    /// Ein Ordner im Reiter „Dateien“ (0.6.23), siehe [`crate::dateiordner`].
    Dateiordner {
        id: String,
        name: String,
        /// Der Ordner darüber. Leer: ganz oben.
        im: String,
        /// Gilt für alles darin, auch für später Dazugelegtes.
        frei: bool,
        /// Wie bei [`Ablage`]. Leer: für alle, die dabei sind.
        fuer: Vec<Nennung>,
    }
);

teil!(
    /// Was einer bei einer [`Verteilung`] bekommt.
    Anteil {
        id: String,
        bogen: String,
        dinge: Vec<crate::bogen::Gegenstand>,
        /// Was für eine Waffe darunter fest eingetragen ist, etwa ihre Attacke.
        abweichungen: Vec<crate::bogen::Abweichung>,
        /// Stück je Münze.
        geld: BTreeMap<String, i64>,
        /// So viel hatte er gleich danach. Weniger heißt: Er hat etwas ausgegeben.
        danach: BTreeMap<String, i64>,
    }
);

teil!(
    /// Verteilte Beute (0.6.23), siehe [`crate::beute`]. Nur für die Spielleitung.
    Verteilung {
        id: String,
        am: i64,
        quest: String,
        von: String,
        anteile: Vec<Anteil>,
        zurueck: bool,
        /// Noch nicht bei allen angekommen, oder noch nicht bei allen zurück.
        offen: bool,
    }
);

teil!(
    /// Ein Punkt der Tagesordnung (0.6.14).
    Punkt {
        id: String,
        text: String,
    }
);

teil!(
    /// Ein Tag auf der Startseite (0.6.14).
    Tag {
        id: String,
        /// Was auf der Leiste steht, etwa ein Datum.
        name: String,
        titel: String,
        /// Eine Zeile darunter, etwa der Wochentag.
        text: String,
        punkte: Vec<Punkt>,
    }
);

teil!(
    /// Ein Zugang auf der Startseite (0.6.14): `tage`, `auftrag`,
    /// `unterschriften`, seit 0.6.17 auch `werkzeug`, `bogen`, `sitzungen`,
    /// `dateien`, `quests` und `blogs`, seit 0.6.20 auch `karte`.
    Tor {
        id: String,
        art: String,
        titel: String,
        text: String,
        bild: String,
        /// Bei `werkzeug`: welches.
        ziel: String,
        /// Auf einer Startseite mit Szene: der Punkt auf dem Bild und die Mitte
        /// seines Schilds, je in Tausendsteln der Breite und der Höhe. Ohne
        /// Punkt (alles 0) steht der Zugang links in der Liste.
        x: u32,
        y: u32,
        schild_x: u32,
        schild_y: u32,
    }
);

teil!(
    /// Die Startseite einer Kampagne (0.6.14): Zeilen im Banner, Tage und
    /// Zugänge. Ohne `an` bleibt es bei der gewohnten Seite.
    Startseite {
        an: bool,
        zeilen: String,
        /// Die Szene (0.6.17): ein großes Bild, auf dem die Zugänge liegen.
        bild: String,
        /// Der Tag, der gerade läuft. Gestellt wird er von Hand.
        heute: String,
        tage: Vec<Tag>,
        tore: Vec<Tor>,
        /// Überschrift über den Fraktionen, etwa „Die Gäste“.
        gruppe: String,
    }
);

teil!(
    /// Banner, Rahmen, Schrift, Farbton und Zeichen (0.6.8).
    Aussehen {
        bild: String,
        banner: String,
        rahmen: String,
        zeichen: String,
        schrift: String,
        /// Je ein Farbton für Hell und Dunkel, `#rrggbb`.
        hell: String,
        dunkel: String,
    }
);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kampagne {
    pub formatversion: u32,
    pub id: Kennung,
    /// Kennung aus einer Lieferung, damit die nächste sie wiedererkennt (0.6.9).
    #[serde(default, skip_serializing_if = "leer")]
    pub kennung: String,
    /// Aus welcher Kampagne sie über ein Paket entstand (0.6.14).
    #[serde(default, skip_serializing_if = "leer")]
    pub herkunft: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub kurz: String,
    /// `vorbereitung`, `laeuft`, `pausiert` oder `beendet`.
    #[serde(default)]
    pub stand: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub aussehen: Aussehen,
    /// Eingeladene Konten.
    #[serde(default, skip_serializing_if = "leer")]
    pub eingeladen: Vec<Nennung>,
    #[serde(default, skip_serializing_if = "leer")]
    pub plaetze: Vec<Platz>,
    #[serde(default, skip_serializing_if = "leer")]
    pub absagen: Vec<Absage>,
    /// Frühere Mitspieler und der Abschluss (0.6.26), siehe [`crate::geschichte`].
    #[serde(default, skip_serializing_if = "leer")]
    pub ehemalige: Vec<Ehemalig>,
    #[serde(default, skip_serializing_if = "leer")]
    pub abschluss: Abschluss,
    /// Ob nur die Völker aus `voelker` erlaubt sind.
    #[serde(default, skip_serializing_if = "leer")]
    pub nur_voelker: bool,
    #[serde(default, skip_serializing_if = "leer")]
    pub voelker: Vec<Nennung>,
    /// Einträge der Regeln, die es sonst nicht gibt, hier aber schon.
    #[serde(default, skip_serializing_if = "leer")]
    pub freigaben: Vec<Nennung>,
    #[serde(default, skip_serializing_if = "leer")]
    pub bloecke: Vec<Block>,
    /// Ordner und Notizen der Spielleitung, gebaut wie am Bogen.
    #[serde(default, skip_serializing_if = "leer")]
    pub mappen: Vec<Mappe>,
    #[serde(default, skip_serializing_if = "leer")]
    pub seiten: Vec<Seite>,
    #[serde(default, skip_serializing_if = "leer")]
    pub mit_fraktionen: bool,
    #[serde(default, skip_serializing_if = "leer")]
    pub fraktionen: Vec<Fraktion>,
    #[serde(default, skip_serializing_if = "leer")]
    pub kapitel: Vec<Kapitel>,
    #[serde(default, skip_serializing_if = "leer")]
    pub sitzungen: Vec<Sitzung>,
    #[serde(default, skip_serializing_if = "leer")]
    pub ereignisse: Vec<Ereignis>,
    #[serde(default, skip_serializing_if = "leer")]
    pub quests: Vec<Quest>,
    #[serde(default, skip_serializing_if = "leer")]
    pub ablage: Vec<Ablage>,
    #[serde(default, skip_serializing_if = "leer")]
    pub dateiordner: Vec<Dateiordner>,
    #[serde(default, skip_serializing_if = "leer")]
    pub beute: Vec<Verteilung>,
    /// Fächer, Siegel, Bücher und Nachschlagetabellen (0.6.12).
    #[serde(default, skip_serializing_if = "leer")]
    pub werkzeuge: Vec<Werkzeug>,
    /// Der Platz für Sonderregeln, ab 0.6.12.
    #[serde(default, skip_serializing_if = "leer")]
    pub sonderregeln: Vec<Nennung>,
    /// Eigene Regeln dieser Kampagne (0.6.12): Sie liegen über den
    /// Grundregeln, siehe [`Regelwerk::mit_schicht`]. Wer hier spielt, rechnet
    /// danach, alle anderen nach den Grundregeln.
    #[serde(default, skip_serializing_if = "leer")]
    pub regeln: Vec<Eintrag>,
    /// Bis zu diesem Level darf ein Charakter hier aufsteigen; 0 heißt ohne Grenze.
    #[serde(default, skip_serializing_if = "leer")]
    pub level_bis: u32,
    /// Ob die Spieler die Zeilen der Leveltabelle hinter der Grenze schon sehen.
    #[serde(default, skip_serializing_if = "leer")]
    pub spaeter_zeigen: bool,
    #[serde(default, skip_serializing_if = "leer")]
    pub start: Startseite,
    /// Die Startseite zeigt die Karte in klein, außer hier ist es abgeschaltet (0.6.22).
    #[serde(default, skip_serializing_if = "leer")]
    pub ohne_kartenvorschau: bool,
    /// Was unterschrieben wird (0.6.14), siehe [`crate::unterschriften`].
    #[serde(default, skip_serializing_if = "leer")]
    pub blaetter: Vec<Blatt>,
    /// Ob Spieler eigene Vorlagen einbringen dürfen, und ab welchem Tag.
    #[serde(default, skip_serializing_if = "leer")]
    pub antraege: bool,
    #[serde(default, skip_serializing_if = "leer")]
    pub antraege_ab: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub antworten: Vec<Antwort>,
    /// Der Tag der Handlung (0.6.19), wie man ihn schreibt. Er gilt nur für
    /// diese Kampagne. Wie alles bis `gegner` nur für die Spielleitung, außer
    /// was an einer Figur ausdrücklich freigegeben ist.
    #[serde(default, skip_serializing_if = "leer")]
    pub heute: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub termine: Vec<Termin>,
    /// Figuren ohne Fraktion (0.6.19).
    #[serde(default, skip_serializing_if = "leer")]
    pub figuren: Vec<Vertreter>,
    #[serde(default, skip_serializing_if = "leer")]
    pub gegner: Vec<Gegner>,
    /// Die Landkarte (0.6.20). Gezeigt wird nur die erste, siehe [`crate::karte`].
    #[serde(default, skip_serializing_if = "leer")]
    pub karten: Vec<Karte>,
    #[serde(default, skip_serializing_if = "leer")]
    pub ersetzt: Vec<Ersetzt>,
    #[serde(default, skip_serializing_if = "leer")]
    pub buch: BTreeMap<String, Vermerk>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

impl Vereinbar for Kampagne {
    const FORMAT: u32 = FORMAT;
    const DATEI: &'static str = DATEI;
    fn teile(&self) -> (u32, &str, &BTreeMap<String, Vermerk>, &Vec<Ersetzt>) {
        (self.formatversion, self.id.als_str(), &self.buch, &self.ersetzt)
    }
    fn verwaltung(&mut self) -> (&mut BTreeMap<String, Vermerk>, &mut Vec<Ersetzt>) {
        (&mut self.buch, &mut self.ersetzt)
    }
    /// Aus dem einen Vertreter wird der erste einer Liste (0.6.19).
    fn nach_dem_lesen(&mut self) {
        dateiordner::ordne(self);
        for f in &mut self.fraktionen {
            f.vertretung = f.vertreter_alle();
            for alt in [&mut f.vertreter, &mut f.vertreter_sicht, &mut f.portraet, &mut f.portraet_sicht] {
                alt.clear();
            }
        }
    }
}

impl Kampagne {
    pub fn neu(name: &str) -> Self {
        let kopf = serde_json::json!({ "formatversion": FORMAT, "id": Kennung::neu(), "name": name, "stand": VORBEREITUNG });
        serde_json::from_value(kopf).expect("eine leere Kampagne ist lesbar")
    }

    pub fn platz_von(&self, bogen: &str) -> Option<&Platz> {
        self.plaetze.iter().find(|p| p.bogen == bogen)
    }

    /// Ob dieses Volk hier vorgesehen ist. Ein eigenes ohne Kennung ist es
    /// nicht, sobald es eine Auswahl gibt.
    pub fn erlaubt_volk(&self, volk: &str) -> bool {
        !self.nur_voelker || self.voelker.iter().any(|v| v.id == volk)
    }

    /// Alle Dateien, die sie nennt.
    pub(crate) fn dateien(&self) -> BTreeSet<&str> {
        let a = &self.aussehen;
        [&a.bild, &a.banner, &a.rahmen, &a.zeichen, &a.schrift]
            .into_iter()
            .chain(self.bloecke.iter().map(|b| &b.bild))
            .chain(self.fraktionen.iter().flat_map(|f| [&f.wappen, &f.portraet].into_iter().chain(f.vertretung.iter().map(|v| &v.bild))))
            .chain(self.figuren.iter().map(|v| &v.bild))
            .chain(self.gegner.iter().map(|g| &g.bild))
            .chain(std::iter::once(&self.start.bild).chain(self.start.tore.iter().map(|t| &t.bild)))
            .chain(self.ablage.iter().map(|a| &a.datei))
            .chain(self.beute.iter().flat_map(|v| &v.anteile).flat_map(|a| &a.dinge).map(|g| &g.bild))
            .chain(self.werkzeuge.iter().flat_map(|w| std::iter::once(&w.bild).chain(w.bilder.iter().flat_map(|b| [&b.bild, &b.hell])).chain(w.zeilen.iter().map(|z| &z.bild))))
            .chain(self.karten.iter().flat_map(Karte::dateien))
            .chain([&self.abschluss.friedhofsbild, &self.abschluss.rahmen])
            .map(String::as_str)
            .filter(|d| !d.is_empty())
            .collect()
    }

    /// Dieselben Stellen, zum Umbenennen.
    pub(crate) fn dateien_mut(&mut self) -> Vec<&mut String> {
        let a = &mut self.aussehen;
        let mut aus = vec![&mut a.bild, &mut a.banner, &mut a.rahmen, &mut a.zeichen, &mut a.schrift];
        aus.extend(self.bloecke.iter_mut().map(|b| &mut b.bild));
        aus.extend(self.fraktionen.iter_mut().flat_map(|f| [&mut f.wappen, &mut f.portraet].into_iter().chain(f.vertretung.iter_mut().map(|v| &mut v.bild))));
        aus.extend(self.figuren.iter_mut().map(|v| &mut v.bild));
        aus.extend(self.gegner.iter_mut().map(|g| &mut g.bild));
        aus.push(&mut self.start.bild);
        aus.extend(self.start.tore.iter_mut().map(|t| &mut t.bild));
        aus.extend(self.ablage.iter_mut().map(|a| &mut a.datei));
        aus.extend(self.beute.iter_mut().flat_map(|v| &mut v.anteile).flat_map(|a| &mut a.dinge).map(|g| &mut g.bild));
        for w in &mut self.werkzeuge {
            aus.push(&mut w.bild);
            aus.extend(w.bilder.iter_mut().flat_map(|b| [&mut b.bild, &mut b.hell]));
            aus.extend(w.zeilen.iter_mut().map(|z| &mut z.bild));
        }
        aus.extend(self.karten.iter_mut().flat_map(Karte::dateien_mut));
        aus.extend([&mut self.abschluss.friedhofsbild, &mut self.abschluss.rahmen]);
        aus.retain(|d| !d.is_empty());
        aus
    }
}

/// Kampagne und Platz, um die ein Bogen bittet oder die er hat.
pub fn wunsch(b: &Bogen) -> Option<(&str, &str)> {
    b.kampagnen.first().map(|k| k.split_once('/').unwrap_or((k, "")))
}

/// Kampagne und Platz, zu denen ein Charakter aus seiner abgeschlossenen
/// Kampagne wechseln möchte (0.6.26). Bis dahin gilt sein bisheriger Platz.
pub fn wechselwunsch(b: &Bogen) -> Option<(&str, &str)> {
    b.kampagnen.get(1).and_then(|k| k.split_once('/'))
}

pub fn volk(b: &Bogen) -> Option<&crate::bogen::Wahl> {
    b.wahl.iter().find(|w| w.art == "volk")
}

// ---------- Was ein Spieler sieht ----------

/// Wer auf einem Platz sitzt, so wie ihn die Mitspieler sehen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Person {
    pub bogen: String,
    pub name: String,
    pub bild: String,
    pub volk: String,
    pub klasse: String,
    pub level: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Platzsicht {
    pub id: String,
    pub name: String,
    /// Ob er für jemand anderen freigehalten wird.
    pub freigehalten: bool,
    pub mein: bool,
    pub person: Option<Person>,
    /// Die Grenzen dieses Platzes (0.6.14), nur am eigenen und an freien.
    #[serde(skip_serializing_if = "leer")]
    pub level_bis: u32,
    #[serde(skip_serializing_if = "leer")]
    pub eigene_voelker: bool,
    #[serde(skip_serializing_if = "leer")]
    pub voelker: Vec<String>,
    /// Welche Fraktion er vertritt, wenn der Spieler sie sehen darf.
    #[serde(skip_serializing_if = "leer")]
    pub fraktion: String,
    /// Das Blatt des Platzes, nur am eigenen.
    #[serde(skip_serializing_if = "leer")]
    pub auftrag: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zielsicht {
    pub id: String,
    pub art: String,
    pub text: String,
    pub stand: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sympathiesicht {
    pub id: String,
    pub wert: i64,
    pub grund: String,
}

/// Eine aufgedeckte Figur (0.6.19). Was verdeckt ist, fehlt ganz.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Figurensicht {
    pub id: String,
    #[serde(skip_serializing_if = "leer")]
    pub name: String,
    #[serde(skip_serializing_if = "leer")]
    pub rolle: String,
    #[serde(skip_serializing_if = "leer")]
    pub bild: String,
    #[serde(skip_serializing_if = "leer")]
    pub artikel: String,
}

/// Was von einer Figur zu einem Spieler geht. `None`, wenn alles verdeckt ist.
fn figurensicht(v: &Vertreter, darf: &dyn Fn(&str) -> bool, artikel: &dyn Fn(&str) -> String) -> Option<Figurensicht> {
    let wenn = |sicht: &str, wert: &String| if darf(sicht) { wert.clone() } else { String::new() };
    let mut aus = Figurensicht { id: v.id.clone(), name: wenn(&v.name_sicht, &v.name), bild: wenn(&v.bild_sicht, &v.bild), ..Default::default() };
    if aus.name.is_empty() && aus.bild.is_empty() || v.verdeckt {
        return None;
    }
    // Rolle und Artikel verrieten den Namen. Ohne ihn bleiben sie hier.
    if !aus.name.is_empty() {
        aus.rolle = wenn(&v.rolle_sicht, &v.rolle);
        aus.artikel = artikel(&v.artikel);
    }
    Some(aus)
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fraktionssicht {
    pub id: String,
    pub name: String,
    pub farbe: String,
    pub wappen: String,
    pub artikel: String,
    pub text: String,
    pub stichpunkte: bool,
    pub charaktere: Vec<String>,
    pub ziele: Vec<Zielsicht>,
    pub sympathien: Vec<Sympathiesicht>,
    /// Der erste aufgedeckte Vertreter, für Apps vor 0.6.19.
    #[serde(skip_serializing_if = "leer")]
    pub vertreter: String,
    #[serde(skip_serializing_if = "leer")]
    pub portraet: String,
    #[serde(skip_serializing_if = "leer")]
    pub vertretung: Vec<Figurensicht>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Blocksicht {
    pub id: String,
    pub art: String,
    pub titel: String,
    pub text: String,
    pub bild: String,
    pub ziel: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Schrittsicht {
    pub id: String,
    pub text: String,
    pub fertig: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Questsicht {
    pub id: String,
    pub titel: String,
    pub art: String,
    pub text: String,
    pub auftrag: String,
    pub artikel: String,
    pub belohnung: String,
    pub stand: String,
    pub schritte: Vec<Schrittsicht>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sitzungssicht {
    pub id: String,
    pub nummer: i64,
    pub titel: String,
    pub datum: String,
    pub welt_von: String,
    pub welt_bis: String,
    pub kapitel: String,
    pub text: String,
    /// Welche seiner eigenen Charaktere dabei waren (0.6.26).
    #[serde(default, skip_serializing_if = "leer")]
    pub meine: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ablagesicht {
    pub id: String,
    pub name: String,
    /// Der ganze Weg in einem Wort, für Apps vor 0.6.23.
    pub ordner: String,
    /// Kennung aus [`Sicht::dateiordner`].
    #[serde(skip_serializing_if = "leer")]
    pub im: String,
    pub datei: String,
    pub groesse: i64,
    /// Nur für bestimmte Charaktere oder Plätze freigegeben, also auch für ihn (0.6.14).
    pub nur_hier: bool,
    #[serde(skip_serializing_if = "leer")]
    pub beschreibbar: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Beitragssicht {
    pub id: String,
    /// In welchem Bogen er steht. Dort liegen auch die Bilder.
    pub bogen: String,
    pub titel: String,
    pub text: String,
    pub bilder: Vec<String>,
    pub am: i64,
}

/// Der Blog eines Spielers. Er heißt nach dem Charakter, nie nach dem Konto.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Blogsicht {
    pub id: String,
    pub name: String,
    pub mein: bool,
    /// Der neueste zuerst.
    pub beitraege: Vec<Beitragssicht>,
}

/// Eine PDF-Datei, die ein Mitspieler an seinem Charakter freigegeben hat (0.6.26).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Anhangsicht {
    pub bogen: String,
    pub name: String,
    pub datei: String,
    pub groesse: i64,
}

/// Eine Kampagne, wie sie zu einem Spieler geht.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sicht {
    pub id: String,
    pub name: String,
    pub kurz: String,
    pub stand: String,
    pub aussehen: Aussehen,
    pub plaetze: Vec<Platzsicht>,
    /// Warum er zuletzt keinen Platz bekam, leer ohne Absage.
    pub absage: String,
    /// Für welchen Bogen die Absage galt.
    pub absage_bogen: String,
    pub nur_voelker: bool,
    pub voelker: Vec<String>,
    pub freigaben: Vec<String>,
    /// Die eigenen Regeln der Kampagne, soweit dieser Spieler sie sehen darf (0.6.12).
    #[serde(default, skip_serializing_if = "leer")]
    pub regeln: Vec<Eintrag>,
    #[serde(default, skip_serializing_if = "leer")]
    pub level_bis: u32,
    pub bloecke: Vec<Blocksicht>,
    pub fraktionen: Vec<Fraktionssicht>,
    /// Aufgedeckte Figuren ohne Fraktion (0.6.19).
    #[serde(skip_serializing_if = "leer")]
    pub figuren: Vec<Figurensicht>,
    /// Das Folgende bekommt nur, wer einen Platz hat (0.6.9).
    #[serde(skip_serializing_if = "leer")]
    pub quests: Vec<Questsicht>,
    #[serde(skip_serializing_if = "leer")]
    pub sitzungen: Vec<Sitzungssicht>,
    #[serde(skip_serializing_if = "leer")]
    pub ablage: Vec<Ablagesicht>,
    /// Was Mitspieler an ihren Charakteren freigeben, nur in einer laufenden Kampagne (0.6.26).
    #[serde(skip_serializing_if = "leer")]
    pub anhaenge: Vec<Anhangsicht>,
    /// Nur die Ordner, in denen er etwas sieht, und nur freigegebene (0.6.23).
    #[serde(skip_serializing_if = "leer")]
    pub dateiordner: Vec<Dateiordner>,
    /// Die Werkzeuge, soweit dieser Spieler sie sehen darf (0.6.12).
    #[serde(default, skip_serializing_if = "leer")]
    pub werkzeuge: Vec<Werkzeug>,
    #[serde(default, skip_serializing_if = "leer")]
    pub start: Startseite,
    #[serde(default, skip_serializing_if = "leer")]
    pub ohne_kartenvorschau: bool,
    /// Alle Zugänge der Startseite, wenn einer davon zur Karte führt (0.6.20).
    /// Eine ältere App zeigte ihn als Knopf ins Leere: In `start` fehlt er.
    #[serde(default, skip_serializing_if = "leer")]
    pub zugaenge: Vec<Tor>,
    /// Die Landkarte (0.6.20), nur mit Platz und nur, was offen ist.
    #[serde(default, skip_serializing_if = "leer")]
    pub karten: Vec<Kartensicht>,
    /// Das Folgende bekommt nur, wer einen Platz hat (0.6.14).
    #[serde(default, skip_serializing_if = "leer")]
    pub blaetter: Vec<Blattsicht>,
    #[serde(default, skip_serializing_if = "leer")]
    pub antraege: bool,
    #[serde(default, skip_serializing_if = "leer")]
    pub antraege_ab: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub antraege_offen: bool,
    #[serde(default, skip_serializing_if = "leer")]
    pub antworten: Vec<Antwortsicht>,
    #[serde(skip_serializing_if = "leer")]
    pub blogs: Vec<Blogsicht>,
    /// Damit Blogs auch ohne die App der Spielleitung ankommen (0.6.10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blogtor: Option<crate::blogreise::Blogtor>,
    /// Beiträge, die die Spielleitung verborgen hat, nur ihre Kennungen.
    #[serde(skip_serializing_if = "leer")]
    pub verdeckte_beitraege: Vec<String>,
    /// Seit wann er hier nur noch früherer Mitspieler ist (0.6.26). Dann zeigt
    /// alles andere, was er an diesem Tag sehen durfte. 0, solange er mitspielt.
    #[serde(skip_serializing_if = "leer")]
    pub frueher_seit: i64,
    /// Wann welcher seiner eigenen Charaktere hier mitspielte.
    #[serde(skip_serializing_if = "leer")]
    pub zeiten: Vec<Zeit>,
    #[serde(skip_serializing_if = "leer")]
    pub abgeschlossen_am: i64,
    /// Der Schmuckrahmen um eingefrorene Bögen dieser Kampagne.
    #[serde(skip_serializing_if = "leer")]
    pub abschlussrahmen: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friedhof: Option<Friedhofsicht>,
    /// Was sich an seinen Charakteren änderte, wenn sie hier anfingen.
    #[serde(skip_serializing_if = "leer")]
    pub wechsel: Vec<Wechselwerte>,
}

/// Wann ein Charakter in einer Kampagne mitspielte (0.6.26).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zeit {
    pub bogen: String,
    pub name: String,
    /// In Millisekunden. 0, wenn es niemand weiß.
    pub von: i64,
    /// 0, solange er noch mitspielt.
    pub bis: i64,
}

/// Der Friedhof einer abgeschlossenen Kampagne (0.6.26): welche Gräber
/// dazugehören. Was an ihnen steht, kommt aus der Spielerwelt.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Friedhofsicht {
    pub graeber: Vec<String>,
    pub bild: String,
}

/// Was sich an einem Charakter durch andere Kampagnenregeln ändert: Name,
/// vorher, nachher (0.6.26).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wechselwerte {
    pub bogen: String,
    pub werte: Vec<(String, String, String)>,
}

impl Sicht {
    /// Alle Dateien, die dazugehören.
    pub fn dateien(&self) -> BTreeSet<String> {
        let a = &self.aussehen;
        [&a.bild, &a.banner, &a.rahmen, &a.zeichen, &a.schrift]
            .into_iter()
            .chain(self.bloecke.iter().map(|b| &b.bild))
            .chain(self.fraktionen.iter().flat_map(|f| [&f.wappen, &f.portraet].into_iter().chain(f.vertretung.iter().map(|v| &v.bild))))
            .chain(self.figuren.iter().map(|v| &v.bild))
            .chain(std::iter::once(&self.start.bild).chain(self.start.tore.iter().chain(&self.zugaenge).map(|t| &t.bild)))
            .chain(self.plaetze.iter().filter_map(|p| p.person.as_ref()).map(|p| &p.bild))
            .chain(self.blogs.iter().flat_map(|b| &b.beitraege).flat_map(|b| &b.bilder))
            .chain(self.werkzeuge.iter().flat_map(|w| std::iter::once(&w.bild).chain(w.bilder.iter().flat_map(|b| [&b.bild, &b.hell])).chain(w.zeilen.iter().map(|z| &z.bild))))
            .chain(self.karten.iter().flat_map(Kartensicht::dateien))
            .chain([&self.abschlussrahmen].into_iter().chain(self.friedhof.iter().map(|f| &f.bild)))
            .filter(|d| !d.is_empty())
            .cloned()
            .collect()
    }
}

pub(crate) fn person(b: &Bogen, r: &Regelwerk) -> Person {
    let b = fuer_spieler(b, None);
    // Der Name eines verdeckten Eintrags bleibt hier.
    let name = |art: &str| {
        b.wahl.iter().find(|w| w.art == art).map_or(String::new(), |w| match r.eintrag(&w.vorlage) {
            Some(e) if !e.verdeckt => e.name.clone(),
            Some(_) => String::new(),
            None => w.name.clone(),
        })
    };
    Person { bogen: b.id.to_string(), name: b.name.clone(), bild: b.bild.clone(), volk: name("volk"), klasse: name("unterklasse"), level: b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0) }
}

/// Die Beiträge aus diesen Bögen zu einer Kampagne, der neueste zuerst.
pub(crate) fn beitraege<'a>(kampagne: &Kennung, boegen: impl Iterator<Item = &'a Bogen>) -> Vec<Beitragssicht> {
    let mut aus: Vec<Beitragssicht> = boegen
        .flat_map(|b| b.blog.iter().filter(|x| x.kampagne == kampagne.als_str() && !x.verdeckt).map(|x| (b.id.to_string(), x)))
        .map(|(bogen, x)| Beitragssicht {
            id: x.id.clone(),
            bogen,
            titel: x.titel.clone(),
            text: x.text.clone(),
            // Nur Bilder nach der Art der App, nie eine Datei der Kampagne.
            bilder: x.bilder.iter().map(|b| b.id.clone()).filter(|n| n.starts_with("bild-") && kurzname(n).is_some()).collect(),
            am: x.am,
        })
        .collect();
    aus.sort_by(|a, b| b.am.cmp(&a.am).then_with(|| a.id.cmp(&b.id)));
    aus
}

/// Je Bogen mit einem Platz das Konto, dem er gehört.
pub(crate) fn mitglieder(k: &Kampagne, boegen: &BTreeMap<String, Bogen>) -> BTreeMap<String, String> {
    let von = |p: &Platz| boegen.get(&p.bogen).filter(|b| !b.besitzer.is_empty() && b.besitzer != SPIELLEITUNG).map(|b| (p.bogen.clone(), b.besitzer.clone()));
    k.plaetze.iter().filter_map(von).collect()
}

/// Die Blogs einer Kampagne, je Spieler höchstens einer. Leere fehlen.
/// Beiträge zählen nur von Konten, die dazugehören.
pub fn blogs(k: &Kampagne, boegen: &BTreeMap<String, Bogen>, konto: &str) -> Vec<Blogsicht> {
    let sitzt = |b: &Bogen| k.platz_von(b.id.als_str()).is_some();
    // Was ein früherer Mitspieler schrieb, bleibt stehen (0.6.26).
    let frueher = |konto: &str| k.ehemalige.iter().any(|e| e.konto == konto);
    let mut konten: BTreeMap<&str, Vec<&Bogen>> = BTreeMap::new();
    for b in boegen.values().filter(|b| !b.besitzer.is_empty() && b.besitzer != SPIELLEITUNG) {
        konten.entry(b.besitzer.as_str()).or_default().push(b);
    }
    let mut aus = vec![];
    for (wem, seine) in konten {
        if !(k.eingeladen.iter().any(|e| e.id == wem) || seine.iter().any(|b| sitzt(b)) || frueher(wem)) {
            continue;
        }
        let beitraege = beitraege(&k.id, seine.iter().copied());
        if beitraege.is_empty() {
            continue;
        }
        let bogen = seine.iter().find(|b| sitzt(b)).copied().or_else(|| boegen.get(&beitraege[0].bogen));
        let Some(bogen) = bogen else { continue };
        aus.push(Blogsicht { id: bogen.id.to_string(), name: bogen.name.clone(), mein: wem == konto, beitraege });
    }
    aus.sort_by_key(|b| b.name.to_lowercase());
    aus
}

/// Baut die Sicht eines Kontos. `None`, wenn es sie für dieses Konto nicht gibt.
pub fn sicht(k: &Kampagne, konto: &str, boegen: &BTreeMap<String, Bogen>, r: &Regelwerk, sieht: &dyn Fn(&str) -> bool) -> Option<Sicht> {
    let mein = |p: &Platz| boegen.get(&p.bogen).is_some_and(|b| b.besitzer == konto);
    if k.stand == VORBEREITUNG || !(k.eingeladen.iter().any(|e| e.id == konto) || k.plaetze.iter().any(mein)) {
        return None;
    }
    let meine: BTreeSet<&str> = k.plaetze.iter().filter(|p| mein(p)).map(|p| p.bogen.as_str()).collect();
    let besetzt: BTreeSet<&str> = k.plaetze.iter().map(|p| p.bogen.as_str()).filter(|b| boegen.contains_key(*b)).collect();
    let artikel = |a: &str| if !a.is_empty() && sieht(a) { a.to_string() } else { String::new() };
    let mein_platz = k.plaetze.iter().find(|p| mein(p));
    // Wer auf dem Platz einer Fraktion sitzt, gehört zu ihr (0.6.14).
    let zugeordnet = |f: &Fraktion| f.charaktere.iter().any(|c| meine.contains(c.id.as_str())) || k.plaetze.iter().any(|p| p.fraktion == f.id && mein(p));
    let darf = |sicht: &str, f: &Fraktion| sicht == "alle" || sicht == "zugeordnet" && zugeordnet(f);
    let sichtbare: BTreeSet<&str> = k.fraktionen.iter().filter(|f| k.mit_fraktionen && darf(&f.sicht, f)).map(|f| f.id.as_str()).collect();
    let fraktionen: Vec<Fraktionssicht> = k
        .fraktionen
        .iter()
        .filter(|f| sichtbare.contains(f.id.as_str()))
        .map(|f| (f, f.vertreter_alle().iter().filter_map(|v| figurensicht(v, &|s| darf(s, f), &artikel)).collect::<Vec<_>>()))
        .map(|(f, vertretung)| Fraktionssicht {
            id: f.id.clone(),
            name: f.name.clone(),
            farbe: f.farbe.clone(),
            wappen: f.wappen.clone(),
            vertreter: vertretung.first().map(|v| v.name.clone()).unwrap_or_default(),
            portraet: vertretung.first().map(|v| v.bild.clone()).unwrap_or_default(),
            vertretung,
            artikel: if darf(&f.artikel_sicht, f) { artikel(&f.artikel) } else { String::new() },
            text: if darf(&f.text_sicht, f) { f.text.clone() } else { String::new() },
            stichpunkte: f.stichpunkte,
            charaktere: if darf(&f.charaktere_sicht, f) { f.charaktere.iter().map(|c| c.id.clone()).filter(|c| besetzt.contains(c.as_str())).collect() } else { vec![] },
            ziele: f.ziele.iter().filter(|z| darf(&z.sicht, f)).map(|z| Zielsicht { id: z.id.clone(), art: z.art.clone(), text: z.text.clone(), stand: z.stand.clone() }).collect(),
            sympathien: f
                .sympathien
                .iter()
                .filter(|s| darf(&s.sicht, f) && sichtbare.contains(s.id.as_str()))
                .map(|s| Sympathiesicht { id: s.id.clone(), wert: s.wert, grund: s.grund.clone() })
                .collect(),
        })
        .collect();
    // Ohne Fraktion gibt es keine Zugeordneten, also nur „alle“.
    let figuren: Vec<Figurensicht> = k.figuren.iter().filter_map(|v| figurensicht(v, &|s| s == "alle", &artikel)).collect();
    let dabei = !meine.is_empty();
    let quests = k
        .quests
        .iter()
        .filter(|q| dabei && (q.sicht == "alle" || q.sicht == "zugeordnet" && q.charaktere.iter().any(|c| meine.contains(c.id.as_str()))))
        .map(|q| Questsicht {
            id: q.id.clone(),
            titel: q.titel.clone(),
            art: q.art.clone(),
            text: q.text.clone(),
            auftrag: q.auftrag.clone(),
            artikel: artikel(&q.artikel),
            belohnung: if q.belohnung_frei { q.belohnung.clone() } else { String::new() },
            stand: q.stand.clone(),
            schritte: q.schritte.iter().filter(|s| !s.geheim).map(|s| Schrittsicht { id: s.id.clone(), text: s.text.clone(), fertig: s.fertig }).collect(),
        })
        .collect::<Vec<_>>();
    let bloecke = k
        .bloecke
        .iter()
        .filter(|b| match b.art.as_str() {
            "artikel" => !b.ziel.is_empty() && sieht(&b.ziel),
            "quests" => !quests.is_empty(),
            "fraktionen" => !fraktionen.is_empty() || !figuren.is_empty(),
            "text" | "bild" | "mitspieler" => true,
            // Was diese App nicht kennt, prüft sie auch nicht.
            _ => false,
        })
        .map(|b| Blocksicht {
            id: b.id.clone(),
            art: b.art.clone(),
            titel: b.titel.clone(),
            text: if b.art == "text" { b.text.clone() } else { String::new() },
            bild: if b.art == "bild" { b.bild.clone() } else { String::new() },
            ziel: if b.art == "artikel" { b.ziel.clone() } else { String::new() },
        })
        .collect();
    let sitzungen: Vec<Sitzungssicht> = k
        .sitzungen
        .iter()
        .filter(|s| dabei && s.frei && !s.zusammenfassung.trim().is_empty())
        .map(|s| Sitzungssicht {
            id: s.id.clone(),
            nummer: s.nummer,
            titel: s.titel.clone(),
            datum: s.datum.clone(),
            welt_von: s.welt_von.clone(),
            welt_bis: s.welt_bis.clone(),
            kapitel: k.kapitel.iter().find(|x| x.id == s.kapitel).map(|x| x.titel.clone()).unwrap_or_default(),
            text: s.zusammenfassung.clone(),
            meine: s.charaktere.iter().map(|c| c.id.clone()).filter(|c| meine.contains(c.as_str())).collect(),
        })
        .collect();
    let fuer_ihn = |fuer: &[Nennung]| fuer.is_empty() || fuer.iter().any(|n| meine.contains(n.id.as_str()) || k.plaetze.iter().any(|p| p.id == n.id && mein(p)));
    let ablage: Vec<Ablagesicht> = k
        .ablage
        .iter()
        .filter(|a| dabei && !a.datei.is_empty())
        .filter_map(|a| dateiordner::freigabe(k, a, &fuer_ihn).map(|allen| (a, allen)))
        .map(|(a, allen)| {
            let weg = dateiordner::sichtbarer_weg(k, &a.im, &fuer_ihn);
            Ablagesicht {
                id: a.id.clone(),
                name: a.name.clone(),
                ordner: weg.iter().rev().map(|o| o.name.as_str()).collect::<Vec<_>>().join(" / "),
                im: weg.first().map(|o| o.id.clone()).unwrap_or_default(),
                datei: a.datei.clone(),
                groesse: a.groesse,
                nur_hier: !allen,
                beschreibbar: a.beschreibbar,
            }
        })
        .collect();
    let dateiordner = dateiordner::fuer_spieler(k, &ablage, &fuer_ihn);
    let werkzeuge = if dabei { werkzeuge_fuer_spieler(k, &meine) } else { vec![] };
    let blogs = if dabei { blogs(k, boegen, konto) } else { vec![] };
    let karten: Vec<Kartensicht> = k.karten.iter().take(1).filter(|_| dabei).filter_map(|x| karte::sicht(x, &artikel)).collect();
    let mut start = start_fuer_spieler(&k.start);
    // Ein Zugang reist nur mit dem, wohin er führt: Schon sein Titel könnte sonst verraten, dass es da etwas gibt (0.6.17).
    let hat_tage = start.tage.clone();
    start.tore.retain(|t| match t.art.as_str() {
        "werkzeug" => werkzeuge.iter().any(|w| w.id == t.ziel),
        "bogen" => !meine.is_empty(),
        "sitzungen" => !sitzungen.is_empty(),
        "dateien" => !ablage.is_empty(),
        "quests" => !quests.is_empty(),
        "blogs" => dabei || !blogs.is_empty(),
        "karte" => !karten.is_empty(),
        "tage" => !hat_tage.is_empty(),
        "auftrag" | "unterschriften" => dabei,
        _ => true,
    });
    let zugaenge = if start.tore.iter().any(|t| t.art == "karte") { start.tore.clone() } else { vec![] };
    start.tore.retain(|t| t.art != "karte");
    let a = &k.aussehen;
    let absage = k.absagen.iter().filter(|x| x.konto == konto).max_by_key(|x| x.am);
    Some(Sicht {
        id: k.id.to_string(),
        name: k.name.clone(),
        kurz: k.kurz.clone(),
        stand: k.stand.clone(),
        aussehen: Aussehen {
            bild: a.bild.clone(),
            banner: a.banner.clone(),
            rahmen: a.rahmen.clone(),
            zeichen: a.zeichen.clone(),
            schrift: a.schrift.clone(),
            hell: a.hell.clone(),
            dunkel: a.dunkel.clone(),
            ..Default::default()
        },
        plaetze: k
            .plaetze
            .iter()
            .map(|p| Platzsicht {
                id: p.id.clone(),
                name: p.name.clone(),
                freigehalten: !p.konto.is_empty() && p.konto != konto,
                mein: mein(p),
                person: boegen.get(&p.bogen).map(|b| person(b, r)),
                ..platzgrenzen(k, p, mein(p), !boegen.contains_key(&p.bogen) && (p.konto.is_empty() || p.konto == konto), &sichtbare, r)
            })
            .collect(),
        absage: absage.map(|x| x.grund.clone()).unwrap_or_default(),
        absage_bogen: absage.map(|x| x.bogen.clone()).unwrap_or_default(),
        nur_voelker: k.nur_voelker,
        // Ein verdecktes Volk bleibt auch hier unerwähnt, ein nicht wählbares, solange es dort niemand freigibt (0.6.19).
        voelker: k.voelker.iter().map(|v| v.id.clone()).filter(|v| r.eintrag(v).is_some_and(|e| e.ist_offen() || (!e.verdeckt && !meine.is_empty() && k.freigaben.iter().any(|f| f.id == *v)))).collect(),
        freigaben: if meine.is_empty() { vec![] } else { k.freigaben.iter().map(|f| f.id.clone()).filter(|f| r.eintrag(f).is_some_and(|e| !e.verdeckt)).collect() },
        regeln: schicht_fuer(k, r, &meine.iter().filter_map(|b| boegen.get(*b)).collect::<Vec<_>>(), sieht),
        level_bis: k.level_bis,
        bloecke,
        fraktionen,
        figuren,
        quests,
        sitzungen,
        ablage,
        anhaenge: k
            .plaetze
            .iter()
            .filter(|p| dabei && k.stand != BEENDET && !mein(p))
            .filter_map(|p| boegen.get(&p.bogen))
            .flat_map(|b| b.anhaenge.iter().filter(|a| a.geteilt && !a.verdeckt).map(|a| Anhangsicht { bogen: b.id.to_string(), name: a.name.clone(), datei: a.datei.clone(), groesse: a.groesse }))
            .collect(),
        dateiordner,
        werkzeuge,
        start,
        zugaenge,
        ohne_kartenvorschau: k.ohne_kartenvorschau,
        karten,
        blaetter: match mein_platz {
            Some(p) => unterschriften::sicht(k, &p.fraktion, &p.bogen, &|id| sichtbare.contains(id)),
            None => vec![],
        },
        antraege: dabei && k.antraege,
        antraege_ab: if dabei && k.antraege { k.antraege_ab.clone() } else { String::new() },
        antraege_offen: dabei && unterschriften::antraege_offen(k),
        antworten: mein_platz.map(|p| unterschriften::antworten(k, boegen.get(&p.bogen))).unwrap_or_default(),
        blogs,
        // Den Schlüssel legt `Kampagnenordner::sichten` dazu.
        blogtor: None,
        verdeckte_beitraege: if dabei {
            boegen.values().flat_map(|b| &b.blog).filter(|x| x.kampagne == k.id.als_str() && x.verdeckt).map(|x| x.id.clone()).collect()
        } else {
            vec![]
        },
        frueher_seit: 0,
        zeiten: geschichte::zeiten(k, boegen, konto),
        abgeschlossen_am: k.abschluss.am,
        abschlussrahmen: if k.abschluss.am > 0 { k.abschluss.rahmen.clone() } else { String::new() },
        // Beides legt `Kampagnenordner::sichten` dazu.
        friedhof: None,
        wechsel: vec![],
    })
}

/// Die eigenen Regeln der Kampagne, wie sie ein Spieler mit diesen
/// Charakteren bekommt. Ohne Charakter bekommt er keine.
pub(crate) fn schicht_fuer(k: &Kampagne, r: &Regelwerk, seine: &[&Bogen], sieht: &dyn Fn(&str) -> bool) -> Vec<Eintrag> {
    if seine.is_empty() || k.regeln.is_empty() {
        return vec![];
    }
    let hier = r.mit_schicht(&k.regeln);
    let gebracht: Vec<(String, String)> = seine.iter().flat_map(|b| crate::rechner::gebracht(&hier, b)).filter(|(_, von)| hier.eintrag(von).is_some_and(|v| !v.verdeckt)).collect();
    let gegeben = seine.iter().flat_map(|b| b.wahl.iter().map(|w| w.vorlage.as_str())).chain(gebracht.iter().map(|g| g.0.as_str())).collect();
    regeln_fuer_spieler(k, r, &gegeben, sieht)
}

/// Was ein Spieler von den Grenzen und dem Blatt eines Platzes erfährt (0.6.14).
fn platzgrenzen(k: &Kampagne, p: &Platz, mein: bool, frei: bool, sichtbare: &BTreeSet<&str>, r: &Regelwerk) -> Platzsicht {
    let fraktion = if k.mit_fraktionen && sichtbare.contains(p.fraktion.as_str()) { p.fraktion.clone() } else { String::new() };
    if !mein && !frei {
        return Platzsicht { fraktion, ..Default::default() };
    }
    Platzsicht {
        fraktion,
        level_bis: p.level_bis,
        eigene_voelker: p.eigene_voelker && !p.voelker.is_empty(),
        voelker: if p.eigene_voelker { p.voelker.iter().map(|v| v.id.clone()).filter(|v| r.eintrag(v).is_some_and(|e| e.ist_offen() || (mein && !e.verdeckt))).collect() } else { vec![] },
        auftrag: if mein { p.auftrag.clone() } else { String::new() },
        ..Default::default()
    }
}

/// Die Startseite, Feld für Feld (0.6.14).
fn start_fuer_spieler(s: &Startseite) -> Startseite {
    if !s.an {
        return Startseite::default();
    }
    Startseite {
        an: true,
        zeilen: s.zeilen.clone(),
        bild: s.bild.clone(),
        heute: s.heute.clone(),
        gruppe: s.gruppe.clone(),
        tage: s
            .tage
            .iter()
            .filter(|t| !t.verdeckt)
            .map(|t| Tag {
                id: t.id.clone(),
                name: t.name.clone(),
                titel: t.titel.clone(),
                text: t.text.clone(),
                punkte: t.punkte.iter().filter(|p| !p.verdeckt).map(|p| Punkt { id: p.id.clone(), text: p.text.clone(), ..Default::default() }).collect(),
                ..Default::default()
            })
            .collect(),
        tore: s.tore.iter().filter(|t| !t.verdeckt).map(|t| Tor { id: t.id.clone(), art: t.art.clone(), titel: t.titel.clone(), text: t.text.clone(), bild: t.bild.clone(), ziel: if t.art == "werkzeug" { t.ziel.clone() } else { String::new() }, x: t.x, y: t.y, schild_x: t.schild_x, schild_y: t.schild_y, ..Default::default() }).collect(),
        ..Default::default()
    }
}

/// Was ein Spieler von den Werkzeugen bekommt (0.6.12): nur freigegebene, bei
/// `zugeordnet` nur die seines Charakters. Verdeckte Zeilen fallen heraus, und
/// was erst später gilt, bleibt leer, solange die Zeile `offen` ist. Notizen
/// der Spielleitung in `weitere` reisen nie mit.
fn werkzeuge_fuer_spieler(k: &Kampagne, meine: &BTreeSet<&str>) -> Vec<Werkzeug> {
    k.werkzeuge
        .iter()
        // Ein Tagebuch, das jemandem gehört, bekommt sonst niemand, auch nicht leer (0.6.28).
        .filter(|w| !(w.aussehen == "tagebuch" && !w.bogen.is_empty() && !meine.contains(w.bogen.as_str())))
        .filter(|w| !w.verdeckt && (w.sicht == "alle" || w.sicht == "zugeordnet" && meine.contains(w.bogen.as_str())))
        .map(|w| if w.art == "sternkarte" { sternkarte_fuer_spieler(w) } else { w.clone() })
        .map(|w| {
            // Ein Satz zu einer Gruppe reist erst, wenn dort etwas zu sehen ist (0.6.15).
            let gruppen: BTreeSet<&str> = w.zeilen.iter().filter(|z| !z.verdeckt).map(|z| z.gruppe.as_str()).collect();
            // Der Wert unter einer verdeckten Spalte ist es auch, selbst wenn er am Eintrag offen steht.
            let zu: BTreeSet<&str> = w.spalten.iter().filter(|s| s.verdeckt).map(|s| s.id.as_str()).collect();
            // Zu einer umbenannten oder gelöschten Spalte steht der Wert noch an der Zeile. Zu sehen ist er nirgends.
            let spalten: BTreeSet<&str> = w.spalten.iter().filter(|s| !s.verdeckt).map(|s| s.id.as_str()).collect();
            Werkzeug {
                gruppen: w.gruppen.iter().filter(|g| !g.verdeckt && gruppen.contains(g.id.as_str())).map(|g| Feld { weitere: Default::default(), ..g.clone() }).collect(),
                zeilen: w
                    .zeilen
                    .iter()
                    .filter(|z| !z.verdeckt)
                    .map(|z| Werkzeugzeile {
                        // Ein Siegel ohne Stand gilt als offen: Auch dann bleibt die Beschreibung hier.
                        spaeter: if z.status == "offen" || w.art == "siegel" && z.status.is_empty() || w.art == "sternkarte" && z.status != "erfuellt" { String::new() } else { z.spaeter.clone() },
                        felder: z.felder.iter().filter(|f| !f.verdeckt && !zu.contains(f.id.as_str()) && (w.art != "tabelle" || spalten.contains(f.id.as_str()))).map(|f| Feld { weitere: Default::default(), ..f.clone() }).collect(),
                        weitere: Default::default(),
                        ..z.clone()
                    })
                    .collect(),
                spalten: w.spalten.iter().filter(|s| !s.verdeckt).map(|s| Nennung { weitere: Default::default(), ..s.clone() }).collect(),
                register: w.register.iter().filter(|r| !r.verdeckt).map(|r| Register { felder: r.felder.iter().filter(|f| !f.verdeckt).map(felddef_fuer_spieler).collect(), weitere: Default::default(), ..r.clone() }).collect(),
                bilder: w.bilder.iter().filter(|b| !b.verdeckt).map(|b| Kartenbild { weitere: Default::default(), ..b.clone() }).collect(),
                weitere: Default::default(),
                ..w.clone()
            }
        })
        .collect()
}

/// Ein Feld eines Registers ohne die verdeckten Möglichkeiten einer Auswahl.
fn felddef_fuer_spieler(f: &Felddef) -> Felddef {
    Felddef { wahl: f.wahl.iter().filter(|w| !w.verdeckt).map(|w| Nennung { weitere: Default::default(), ..w.clone() }).collect(), weitere: Default::default(), ..f.clone() }
}

/// Wie ein Spieler einen Stern sieht: `"lesbar"`, `"schemen"` oder gar nicht.
/// Lesbar ist er, sobald alle seine Voraussetzungen entfacht sind; ein Schemen,
/// sobald eine davon lesbar ist. `verdeckt` hält ihn immer bei der Spielleitung.
pub fn sternsicht(w: &Werkzeug) -> BTreeMap<&str, &'static str> {
    let nach: BTreeMap<&str, &Werkzeugzeile> = w.zeilen.iter().map(|z| (z.id.as_str(), z)).collect();
    let voraus = |z: &'_ Werkzeugzeile| z.mit.iter().filter_map(|m| nach.get(m.as_str()).copied()).filter(|v| v.id != z.id).collect::<Vec<_>>();
    let lesbar = |z: &Werkzeugzeile| !z.verdeckt && voraus(z).iter().all(|v| v.status == "erfuellt" && !v.verdeckt);
    w.zeilen
        .iter()
        .filter(|z| !z.verdeckt)
        .filter_map(|z| if lesbar(z) { Some((z.id.as_str(), "lesbar")) } else if voraus(z).iter().any(|v| lesbar(v)) { Some((z.id.as_str(), "schemen")) } else { None })
        .collect()
}

/// Die Sternkarte, wie sie zu einem Spieler reist: nur lesbare Sterne und
/// Schemen, Linien nur zwischen ihnen. Ein Schemen ist stumm: Ort und Linien,
/// sonst nichts. Ein Sternbild reist erst, wenn ein Stern seiner Gruppe lesbar
/// ist; sonst verriete das Bild, was dort noch liegt.
fn sternkarte_fuer_spieler(w: &Werkzeug) -> Werkzeug {
    let sicht = sternsicht(w);
    let gruppen: BTreeSet<&str> = w.zeilen.iter().filter(|z| sicht.get(z.id.as_str()) == Some(&"lesbar")).map(|z| z.gruppe.as_str()).collect();
    Werkzeug {
        zeilen: w
            .zeilen
            .iter()
            .filter_map(|z| {
                let mit: Vec<String> = z.mit.iter().filter(|m| sicht.contains_key(m.as_str())).cloned().collect();
                match *sicht.get(z.id.as_str())? {
                    "lesbar" => Some(Werkzeugzeile { mit, ..z.clone() }),
                    _ => Some(Werkzeugzeile { id: z.id.clone(), x: z.x, y: z.y, status: "schemen".into(), mit, ..Default::default() }),
                }
            })
            .collect(),
        bilder: w.bilder.iter().filter(|b| !b.verdeckt && (b.art != "sternbild" || !b.gruppe.is_empty() && gruppen.contains(b.gruppe.as_str()))).map(|b| Kartenbild { weitere: Default::default(), ..b.clone() }).collect(),
        ..w.clone()
    }
}

/// Das Level, zu dem eine Zeile der Leveltabelle gehört: ihre früheste Wirkung,
/// sonst die Zahl am Ende ihrer Kennung.
pub fn level_der_zeile(e: &Eintrag) -> Option<u32> {
    e.wirkungen.iter().map(|w| w.ab_level).filter(|l| *l > 0).min().or_else(|| e.id.rsplit('-').next().and_then(|n| n.parse().ok()))
}

/// Ob nichts an dieser Zeile über die Grenze hinausweist (0.6.13): weder ihre
/// Kennung noch eine ihrer Wirkungen. Eine Zeile ohne erkennbares Level gilt
/// als darüber, denn dann weiß niemand, wohin sie gehört.
fn liegt_sicher_unter(e: &Eintrag, grenze: u32) -> bool {
    let eigenes = e.id.rsplit('-').next().and_then(|n| n.parse::<u32>().ok());
    let hoechstes = e.wirkungen.iter().map(|w| w.ab_level).filter(|l| *l > 0).chain(eigenes).max();
    hoechstes.is_some_and(|l| l <= grenze)
}

/// Was von den eigenen Regeln zu den Spielern reist: Verdecktes nie, und
/// Zeilen der Leveltabelle hinter der Grenze nur, wenn die Spielleitung es will.
///
/// Sonst gilt dasselbe wie für die Grundregeln: nichts Verdecktes im Inneren
/// eines Eintrags, keine Pflegenotizen, kein Artikel, den der Spieler nicht
/// sieht, und was nicht offen ist, nur, wenn einer seiner Charaktere es hat.
fn regeln_fuer_spieler(k: &Kampagne, r: &Regelwerk, gegeben: &BTreeSet<&str>, sieht: &dyn Fn(&str) -> bool) -> Vec<Eintrag> {
    let zu = |e: &Eintrag| e.liste == "stufe" && k.level_bis > 0 && !k.spaeter_zeigen && !liegt_sicher_unter(e, k.level_bis);
    // Eine Grundregel, die er nicht kennt, erfährt er auch hier nicht: weder als
    // Ausschluss noch dadurch, dass die Kampagne sie herausnimmt (0.6.18).
    // Ein Volk, das er nicht kennt, nennt ihm auch kein anderer Eintrag. Ändert
    // die Kampagne ein Volk, gilt ihre Fassung (0.6.20).
    let fremd: BTreeSet<&str> = r.eintraege.iter().filter(|e| k.regeln.iter().all(|x| x.id != e.id)).chain(&k.regeln).filter(|e| e.liste == "volk" && !(e.ist_offen() || !e.verdeckt && gegeben.contains(e.id.as_str()))).map(|e| e.id.as_str()).collect();
    let gehoert_fremden = |e: &Eintrag| !e.bezug.is_empty() && e.bezug.iter().all(|b| fremd.contains(b.as_str()));
    let sichtbar = |e: &Eintrag| !e.verdeckt && (e.ist_offen() && !gehoert_fremden(e) || gegeben.contains(e.id.as_str()));
    let kennt = |id: &str| r.eintrag(id).is_none_or(sichtbar);
    let reist = |e: &&Eintrag| sichtbar(e) && !zu(e) && (e.liste != "entfaellt" || kennt(&e.id));
    let da: BTreeSet<&str> = k.regeln.iter().filter(reist).map(|e| e.id.as_str()).collect();
    k.regeln
        .iter()
        .filter(reist)
        .map(|e| {
            let mut w = serde_json::to_value(e).expect("immer schreibbar");
            crate::bogenreise::ohne_inneres(&mut w);
            let mut e: Eintrag = serde_json::from_value(w).expect("eben geschrieben");
            (e.gegenlesen, e.offen) = (false, vec![]);
            e.weitere = Default::default();
            e.schliesst_aus.retain(|id| da.contains(id.as_str()) || (k.regeln.iter().all(|x| x.id != *id) && kennt(id)));
            e.bezug.retain(|id| !fremd.contains(id.as_str()));
            e.ohne_fremde(&|id| !da.contains(id) && (k.regeln.iter().any(|x| x.id == id) || !kennt(id)));
            if !e.artikel.is_empty() && !sieht(&e.artikel) {
                e.artikel.clear();
            }
            e
        })
        .collect()
}

/// Ändert eine Kampagne, was ein Volk mitbringt, kann das Mitgebrachte in den
/// Grundregeln stehen. Der Spieler braucht es dann von dort (0.6.21).
pub(crate) fn bringt_mit(k: &Sicht, r: &Regelwerk, seine: &[Bogen]) -> Vec<String> {
    if k.regeln.is_empty() {
        return vec![];
    }
    let (hier, vorn) = (r.mit_schicht(&k.regeln), format!("{}/", k.id));
    seine
        .iter()
        .filter(|b| b.kampagnen.iter().any(|x| x.starts_with(&vorn)))
        .flat_map(|b| crate::rechner::gebracht(&hier, b))
        .filter(|(_, von)| k.regeln.iter().any(|e| e.id == *von))
        .map(|(id, _)| id)
        .collect()
}

/// Die Regeln, nach denen dieser Charakter rechnet (0.6.12): die Grundregeln,
/// darüber die eigenen Regeln seiner Kampagne. `schicht` liefert zu einer
/// Kampagne ihre Regeln, bei der Spielleitung aus dem Ordner, bei Spielern
/// aus dem, was beigelegt ist.
pub fn regeln_fuer(r: &Regelwerk, b: &Bogen, schicht: &dyn Fn(&str) -> Option<Vec<Eintrag>>) -> Regelwerk {
    // Am Bogen steht `<Kampagne>/<Platz>`.
    match b.kampagnen.iter().filter_map(|k| schicht(k.split('/').next().unwrap_or(k))).find(|s| !s.is_empty()) {
        Some(s) => r.mit_schicht(&s),
        None => r.clone(),
    }
}

/// Die eigenen Regeln der Kampagnen, so wie sie für die Bögen gelten (0.6.16).
/// Bogen, Vergleich und Regelvorschau fragen alle hier, sonst stünde an zwei
/// Stellen Verschiedenes. Jede Kampagne wird höchstens einmal gelesen.
pub struct Schichten {
    ordner: Option<Kampagnenordner>,
    beigelegt: Vec<Sicht>,
    gelesen: RefCell<BTreeMap<String, Option<Kampagne>>>,
}

impl Schichten {
    pub fn neu(daten: &Datenordner, r: &Regelwerk) -> Self {
        Self { ordner: Kampagnenordner::neu(daten).ok(), beigelegt: beigelegt(r), gelesen: RefCell::default() }
    }

    fn mit<T>(&self, id: &str, tu: impl FnOnce(&Kampagne) -> T) -> Option<T> {
        let mut da = self.gelesen.borrow_mut();
        let k = da.entry(id.into()).or_insert_with(|| self.ordner.as_ref()?.lies(&Kennung::parse(id).ok()?).ok());
        k.as_ref().map(tu)
    }

    /// Am Bogen steht nur die Bitte. Es gilt, wo er wirklich einen Platz hat.
    fn schicht(&self, b: &Bogen, id: &str) -> Option<Vec<Eintrag>> {
        let hier = self.mit(id, |k| k.plaetze.iter().any(|p| p.bogen == b.id.als_str()).then(|| k.regeln.clone())).flatten();
        hier.filter(|s| !s.is_empty()).or_else(|| self.beigelegt.iter().find(|s| s.id == id).map(|s| s.regeln.clone()))
    }

    /// Die Regeln, nach denen dieser Charakter rechnet.
    pub fn regeln(&self, r: &Regelwerk, b: &Bogen) -> Regelwerk {
        regeln_fuer(r, b, &|id| self.schicht(b, id))
    }

    /// Kennung und Name der Kampagne, in der er einen Platz hat. Hat er in
    /// mehreren einen, zählt die, nach deren Regeln er rechnet.
    pub fn kampagne(&self, b: &Bogen) -> Option<(String, String)> {
        let seine: Vec<(String, String, bool)> = b
            .kampagnen
            .iter()
            .filter_map(|k| {
                let id = k.split('/').next().unwrap_or(k);
                self.mit(id, |k| k.plaetze.iter().any(|p| p.bogen == b.id.als_str()).then(|| (id.to_string(), k.name.clone(), !k.regeln.is_empty()))).flatten()
            })
            .collect();
        seine.iter().find(|k| k.2).or(seine.first()).map(|k| (k.0.clone(), k.1.clone()))
    }

    /// Was bisher gelesen wurde und wer darin sitzt: Ändert es sich, stimmt
    /// auch eine Vorschau nicht mehr.
    pub fn stand(&self) -> String {
        let da = self.gelesen.borrow();
        let zeilen: Vec<_> = da.iter().map(|(id, k)| (id, k.as_ref().map(|k| (&k.name, &k.regeln, k.plaetze.iter().map(|p| &p.bogen).collect::<Vec<_>>())))).collect();
        serde_json::to_string(&zeilen).expect("immer schreibbar")
    }
}

/// Wen eine Änderung der eigenen Regeln trifft (0.6.12).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Betroffen {
    pub bogen: String,
    pub name: String,
    /// Was sich ändert: Name, vorher, nachher. Höchstens einige, der Rest zählt nur.
    pub werte: Vec<(String, String, String)>,
    pub anzahl: usize,
}

/// Was an den eigenen Regeln nicht stimmt, und wen sie treffen.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
pub struct Regelvorschau {
    pub fehler: Vec<String>,
    pub betroffen: Vec<Betroffen>,
    /// So viele Charaktere der Kampagne bleiben, wie sie sind.
    pub gleich: usize,
}

/// Was sich an einem Charakter ändert, wenn er statt nach `alt` nach `neu`
/// rechnet: Name, vorher, nachher.
pub fn unterschiede(alt: &Regelwerk, neu: &Regelwerk, b: &Bogen) -> Vec<(String, String, String)> {
    vergleiche(&crate::rechner::rechne(alt, b).uebersicht(), &crate::rechner::rechne(neu, b).uebersicht())
}

/// Zwei Übersichten aus dem Rechner: Name, vorher, nachher.
pub(crate) fn vergleiche(vorher: &[(String, String, String)], nachher: &[(String, String, String)]) -> Vec<(String, String, String)> {
    let mut werte: Vec<(String, String, String)> = nachher
        .iter()
        .filter_map(|(id, name, wert)| {
            let war = vorher.iter().find(|z| z.0 == *id).map(|z| z.2.clone()).unwrap_or_default();
            (war != *wert).then(|| (name.clone(), war, wert.clone()))
        })
        .collect();
    werte.extend(vorher.iter().filter(|v| !nachher.iter().any(|n| n.0 == v.0)).map(|v| (v.1.clone(), v.2.clone(), String::new())));
    werte
}

/// Rechnet jeden Charakter der Kampagne mit den bisherigen und den neuen
/// eigenen Regeln und nennt die Unterschiede. Geändert wird nichts.
pub fn pruefe_regeln(r: &Regelwerk, k: &Kampagne, neu: &[Eintrag], boegen: &BTreeMap<String, Bogen>) -> Regelvorschau {
    let (alt, danach) = (r.mit_schicht(&k.regeln), r.mit_schicht(neu));
    let mut aus = Regelvorschau::default();
    for e in neu.iter().filter(|e| e.liste != "ersetzt" && e.liste != "entfaellt") {
        for w in &e.wirkungen {
            if let Err(grund) = crate::rechner::pruefe_wirkung(&danach, w) {
                aus.fehler.push(format!("{}: {grund}", e.name));
            }
        }
    }
    let id = k.id.als_str();
    for b in boegen.values().filter(|b| wunsch(b).is_some_and(|w| w.0 == id)) {
        let mut werte = unterschiede(&alt, &danach, b);
        if werte.is_empty() {
            aus.gleich += 1;
        } else {
            let anzahl = werte.len();
            werte.truncate(12);
            aus.betroffen.push(Betroffen { bogen: b.id.to_string(), name: b.name.clone(), werte, anzahl });
        }
    }
    aus
}

/// Unter diesem Namen reisen die Kampagnen im Regelpaket eines Kontos.
const REISENAME: &str = "kampagnen";

/// Legt die Kampagnen ins Regelpaket eines Spielers.
pub fn lege_bei(r: &mut Regelwerk, sichten: &[Sicht]) {
    r.weitere.0.remove(REISENAME);
    if !sichten.is_empty() {
        r.weitere.0.insert(REISENAME.into(), serde_json::to_value(sichten).expect("immer schreibbar"));
    }
}

/// Was beim Spieler ankam.
pub fn beigelegt(r: &Regelwerk) -> Vec<Sicht> {
    r.weitere.0.get(REISENAME).and_then(|w| serde_json::from_value(w.clone()).ok()).unwrap_or_default()
}

// ---------- Auf der Platte ----------

fn kaputt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

#[derive(Debug, Clone)]
pub struct Kampagnenordner {
    daten: Datenordner,
}

/// Ist das, ab dem Datenordner, die Datei einer Kampagne?
pub(crate) fn ist_kampagne(rel: &str) -> bool {
    matches!(rel.split('/').collect::<Vec<_>>()[..], [ORDNER, id, DATEI] if Kennung::parse(id).is_ok())
}

/// Die Endung einer erlaubten Datei nach ihrem Anfang.
fn endung(b: &[u8]) -> Option<&'static str> {
    match b {
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [b'w', b'O', b'F', b'2', ..] => Some("woff2"),
        [0, 1, 0, 0, ..] => Some("ttf"),
        [b'O', b'T', b'T', b'O', ..] => Some("otf"),
        _ => None,
    }
}

/// Was in den Kampagnenordner darf, nach Inhalt und Endung. Programme und
/// alles Unbekannte bleiben draußen.
pub fn ablageart(name: &str, b: &[u8]) -> Option<&'static str> {
    match b {
        [0xFF, 0xD8, 0xFF, ..] => return Some("jpg"),
        [0x89, b'P', b'N', b'G', ..] => return Some("png"),
        [b'%', b'P', b'D', b'F', b'-', ..] => return Some("pdf"),
        _ => {}
    }
    let ende = name.rsplit_once('.').map(|(_, e)| e.to_lowercase())?;
    let text = !b.contains(&0) && std::str::from_utf8(b).is_ok();
    ["txt", "md"].into_iter().find(|e| *e == ende && text)
}

/// In wie vielen Stücken eine Datei reist.
pub fn stuecke(groesse: i64) -> usize {
    usize::try_from(groesse).unwrap_or(0).min(GROESSTE_ABLAGE).div_ceil(STUECK)
}

/// Eine Datei des Kampagnenordners, etwa `datei-<Kennung>.pdf`.
pub fn ist_ablage(name: &str) -> bool {
    ablagename(name).is_some()
}

/// Ihr Name ohne Endung.
pub(crate) fn ablagename(name: &str) -> Option<&str> {
    let (kurz, ende) = name.rsplit_once('.')?;
    (["jpg", "png", "pdf", "txt", "md"].contains(&ende) && Kennung::parse(kurz.strip_prefix("datei-")?).is_ok()).then_some(kurz)
}

/// Ob hinter diesem Namen eine Datei steckt, die die App annimmt.
pub(crate) fn inhalt_passt(name: &str, bytes: &[u8]) -> bool {
    if ist_ablage(name) { ablageart(name, bytes).is_some_and(|e| name.ends_with(&format!(".{e}"))) } else { kurzname(name).is_some() && endung(bytes).is_some() }
}

/// Der Name ohne Endung, so wie ihn der Server kennt.
pub(crate) fn kurzname(name: &str) -> Option<&str> {
    let (kurz, ende) = name.rsplit_once('.')?;
    let kennung = kurz.strip_prefix("bild-").or_else(|| kurz.strip_prefix("schrift-"))?;
    (["jpg", "png", "woff2", "ttf", "otf"].contains(&ende) && Kennung::parse(kennung).is_ok()).then_some(kurz)
}

impl Kampagnenordner {
    pub fn neu(daten: &Datenordner) -> Ergebnis<Self> {
        if daten.wurzel.join(ORDNER).join(ARBEITSBEREICH_DATEI).exists() {
            return Err(Fehler::NameReserviert(ORDNER.into()));
        }
        Ok(Self { daten: daten.clone() })
    }

    pub(crate) fn daten(&self) -> &Datenordner {
        &self.daten
    }

    fn ordner(&self, id: &Kennung) -> PathBuf {
        self.daten.wurzel.join(ORDNER).join(id.als_str())
    }

    pub fn pfad(&self, id: &Kennung) -> PathBuf {
        self.ordner(id).join(DATEI)
    }

    pub fn lies(&self, id: &Kennung) -> Ergebnis<Kampagne> {
        let pfad = self.pfad(id);
        if !pfad.is_file() {
            return Err(kaputt("Diese Kampagne gibt es nicht (mehr)."));
        }
        Kampagne::aus_bytes(&ablage::lies_bytes(&pfad)?, &pfad)
    }

    /// Alle Kampagnen. Eine unlesbare hält die anderen nicht auf.
    pub fn alle(&self) -> Vec<(Kennung, Ergebnis<Kampagne>)> {
        let mut aus: Vec<_> = std::fs::read_dir(self.daten.wurzel.join(ORDNER))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| Kennung::parse(&e.file_name().to_string_lossy()).ok())
            .filter(|k| self.pfad(k).is_file())
            .map(|k| (k.clone(), self.lies(&k)))
            .collect();
        aus.sort_by(|a, b| a.0.cmp(&b.0));
        aus
    }

    pub(crate) fn lesbare(&self) -> Vec<Kampagne> {
        self.alle().into_iter().filter_map(|(_, k)| k.ok()).collect()
    }

    /// Wie [`Bogenordner::speichere`]: Was inzwischen ein anderes Fenster
    /// schrieb, bleibt. Wer das ruft, hält die Schreibsperre.
    pub fn speichere(&self, gelesen: Option<&Kampagne>, neu: &Kampagne, s: Schreiber) -> Ergebnis<Kampagne> {
        let mut wert = serde_json::to_value(neu).expect("immer schreibbar");
        gib_kennungen(&mut wert);
        mache_eindeutig(&mut wert);
        let mut neu: Kampagne = serde_json::from_value(wert).expect("eben geschrieben");
        let alt = Timestamp::now().as_millisecond() - GELOESCHT_BLEIBT;
        neu.ereignisse.retain(|e| e.weg == 0 || e.weg > alt);
        let pfad = self.pfad(&neu.id);
        let da = if pfad.is_file() { Some(self.lies(&neu.id)?) } else { None };
        let ohne = Vermerk::default();
        let selbst = da.iter().flat_map(|d| &d.buch).any(|(ort, v)| v.geraet == s.geraet && !kannte(gelesen.and_then(|g| g.buch.get(ort)).unwrap_or(&ohne), v));
        let zweites = format!("{}~{}", s.geraet, Kennung::neu().als_str());
        vermerke(gelesen, &mut neu, Schreiber { geraet: if selbst { &zweites } else { s.geraet }, ..s }, Timestamp::now().as_millisecond());
        if let Some(da) = &da {
            neu = vereine(da, &neu)?;
        }
        schreibe_verschluesselt(&self.daten, &pfad, &neu.text())?;
        Ok(neu)
    }

    /// Legt die Kampagne in den Papierkorb. An den Charakteren ändert das nichts.
    pub fn wirf_weg(&self, id: &Kennung) -> Ergebnis<String> {
        let name = self.lies(id).map(|k| k.name).unwrap_or_default();
        let name = if name.trim().is_empty() { "Kampagne ohne Namen" } else { name.trim() };
        Papierkorb::neu(&self.daten.wurzel).wirf_weg(&self.ordner(id), Art::Kampagne, name)
    }

    /// Legt ein Bild oder eine Schrift daneben und liefert den Namen.
    pub fn lege_datei(&self, id: &Kennung, bytes: &[u8]) -> Ergebnis<String> {
        let ende = endung(bytes).ok_or_else(|| kaputt("Diese Datei ist weder ein Bild noch eine Schrift, die die App verwenden kann."))?;
        let bild = matches!(ende, "jpg" | "png");
        if bytes.len() > if bild { GROESSTES_BILD } else { GROESSTE_SCHRIFT } {
            return Err(kaputt(if bild { "Dieses Bild ist zu groß." } else { "Diese Schrift ist größer als 1 MB. Sie müsste zu jedem Spieler mitreisen." }));
        }
        let name = format!("{}-{}.{ende}", if bild { "bild" } else { "schrift" }, Kennung::neu().als_str());
        self.schreibe_datei(id, &name, bytes)?;
        Ok(name)
    }

    /// Legt eine Datei in den Kampagnenordner und liefert den Namen (0.6.9).
    pub fn lege_ablage(&self, id: &Kennung, name: &str, bytes: &[u8]) -> Ergebnis<String> {
        let ende = ablageart(name, bytes).ok_or_else(|| kaputt("In den Kampagnenordner passen Bilder (JPG, PNG), PDF und Text (TXT, MD)."))?;
        if bytes.len() > GROESSTE_ABLAGE {
            return Err(kaputt("Diese Datei ist größer als 10 MB."));
        }
        let name = format!("datei-{}.{ende}", Kennung::neu().als_str());
        self.schreibe_datei(id, &name, bytes)?;
        Ok(name)
    }

    /// Schreibt eine Datei unter ihrem Namen, verschlüsselt wie alles andere.
    pub(crate) fn schreibe_datei(&self, id: &Kennung, name: &str, bytes: &[u8]) -> Ergebnis<()> {
        if !inhalt_passt(name, bytes) {
            return Err(kaputt("Diese Datei kennt die App nicht."));
        }
        let pfad = self.ordner(id).join(name);
        let bytes = match crate::krypto::schreibschluessel(&pfad) {
            Some((kennung, schluessel)) => crate::krypto::verschluessle(&schluessel, kennung, bytes),
            None if self.daten.schutzstand()?.verschluesselung => return Err(Fehler::Gesperrt),
            None => bytes.to_vec(),
        };
        ablage::schreibe_atomar(&pfad, &bytes)
    }

    /// Wo eine Datei liegt. `None`, wenn es sie nicht gibt oder der Name nicht von hier stammt.
    pub fn dateipfad(&self, id: &Kennung, name: &str) -> Option<PathBuf> {
        kurzname(name).or_else(|| ablagename(name))?;
        Some(self.ordner(id).join(name)).filter(|p| p.is_file())
    }

    /// Räumt beim Spieler weg, was die Spielleitung zurückgezogen hat (0.6.9).
    pub(crate) fn raeume_ablage(&self, id: &Kennung, bleibt: &BTreeSet<&str>) -> bool {
        let mut weg = false;
        for e in std::fs::read_dir(self.ordner(id)).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if ist_ablage(&name) && !bleibt.contains(name.as_str()) {
                weg |= crate::platte::remove_file(e.path()).is_ok();
            }
        }
        weg
    }

    /// Kennungen aller Kampagnen, zu denen hier Dateien liegen.
    pub(crate) fn mit_dateien(&self) -> Vec<Kennung> {
        std::fs::read_dir(self.daten.wurzel.join(ORDNER)).into_iter().flatten().flatten().filter_map(|e| Kennung::parse(&e.file_name().to_string_lossy()).ok()).collect()
    }

    /// Welche der Kampagnen, die dieser Spieler schon hat, jetzt nur fehlten
    /// oder schrumpften, weil sich hier gerade etwas nicht lesen lässt
    /// (0.6.15): sie selbst oder sein Bogen auf einem ihrer Plätze.
    /// Zurückgezogen ist damit nichts.
    pub(crate) fn unlesbar_statt_zurueckgezogen(&self, dort: Vec<Sicht>) -> Ergebnis<Vec<Sicht>> {
        let kaputt = unlesbare_boegen(&self.daten)?;
        let fehlt = |s: &Sicht| {
            let Ok(id) = Kennung::parse(&s.id) else { return false };
            let meiner = |p: &Platz| kaputt.contains(&p.bogen) && s.plaetze.iter().any(|x| x.mein && x.id == p.id);
            self.pfad(&id).is_file() && self.lies(&id).map_or(true, |k| k.plaetze.iter().any(meiner))
        };
        Ok(dort.into_iter().filter(fehlt).collect())
    }

    /// Was ein Konto sieht. Läuft nur bei der Spielleitung.
    pub fn sichten(&self, konto: &str, r: &Regelwerk, sieht: &dyn Fn(&str) -> bool) -> Ergebnis<Vec<Sicht>> {
        let alle = self.lesbare();
        if alle.is_empty() {
            return Ok(vec![]);
        }
        let boegen = boegen(&self.daten)?;
        let welt = crate::spielerwelt::Weltordner::neu(&self.daten)?.lies()?;
        let mit_tor = |k: &Kampagne| {
            let mut s = geschichte::sicht_mit_geschichte(self, k, konto, &boegen, r, sieht)?;
            s.friedhof = geschichte::friedhof(k, &welt.akten);
            s.wechsel = geschichte::wechselwerte(k, &s, &alle, konto, &boegen, r, sieht);
            let konten: BTreeSet<String> = mitglieder(k, &boegen).into_values().collect();
            if konten.contains(konto) {
                s.blogtor = crate::blogreise::tor(&self.daten, k.id.als_str(), &konten);
            }
            Some(s)
        };
        Ok(alle.iter().filter_map(mit_tor).collect())
    }

    /// Dateien, die keine Kampagne mehr nennt.
    pub fn unbenutzt(&self, id: &Kennung) -> Ergebnis<Vec<String>> {
        let k = self.lies(id)?;
        let da = k.dateien();
        // Auch was nur noch ein früherer Mitspieler sieht, wird gebraucht (0.6.26).
        let frueher: BTreeSet<String> = k.ehemalige.iter().filter_map(|e| self.lies_sicht(id, &e.sicht)).flat_map(|s| s.dateien().into_iter().chain(s.ablage.into_iter().map(|a| a.datei))).collect();
        Ok(std::fs::read_dir(self.ordner(id)).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| kurzname(n).or_else(|| ablagename(n)).is_some() && !da.contains(n.as_str()) && !frueher.contains(n)).collect())
    }

    /// Hält fest, was ein Mitspieler bei seinem Weggang sehen durfte (0.6.26).
    pub(crate) fn lege_sicht(&self, id: &Kennung, e: &Ehemalig, s: &Sicht) -> Ergebnis<()> {
        schreibe_verschluesselt(&self.daten, &self.ordner(id).join(&e.sicht), &serde_json::to_string(s).expect("immer schreibbar"))
    }

    pub(crate) fn lies_sicht(&self, id: &Kennung, name: &str) -> Option<Sicht> {
        Kennung::parse(name.strip_prefix("sicht-")?.strip_suffix(".json")?).ok()?;
        serde_json::from_slice(&ablage::lies_bytes(&self.ordner(id).join(name)).ok()?).ok()
    }
}

pub fn boegen(daten: &Datenordner) -> Ergebnis<BTreeMap<String, Bogen>> {
    Ok(Bogenordner::neu(daten)?.alle().into_iter().filter_map(|g| g.ergebnis.ok()).map(|b| (b.id.to_string(), b)).collect())
}

/// Bögen, die da sind, sich aber gerade nicht lesen lassen.
fn unlesbare_boegen(daten: &Datenordner) -> Ergebnis<BTreeSet<String>> {
    Ok(Bogenordner::neu(daten)?.alle().into_iter().filter(|g| g.ergebnis.is_err()).map(|g| g.kennung.to_string()).collect())
}

// ---------- Plätze ----------

/// Was beim Ordnen der Plätze geschah.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ordnung {
    pub kampagnen: BTreeSet<String>,
    pub boegen: BTreeSet<String>,
}

impl Ordnung {
    pub fn etwas(&self) -> bool {
        !self.kampagnen.is_empty() || !self.boegen.is_empty()
    }
}

/// Ob ein Bogen der Spielleitung gehört und nicht einem Spieler.
pub(crate) fn ist_leitung(besitzer: &str) -> bool {
    matches!(besitzer, "" | SPIELLEITUNG)
}

/// Wann ein Bogen zuletzt um einen Platz bat.
fn gebeten(b: &Bogen) -> i64 {
    b.buch.get("kampagnen").map_or(0, |v| v.am)
}

/// Entscheidet, wer welchen Platz bekommt. Ändert nur, was sich ändern muss:
/// Ein zweiter Lauf tut nichts. Wer auf seinem Platz einen Bogen hat, der sich
/// gerade nicht lesen lässt (`unlesbar`), behält ihn (0.6.15).
fn ordne(kampagnen: &mut [Kampagne], boegen: &mut BTreeMap<String, Bogen>, unlesbar: &BTreeSet<String>, jetzt: i64) -> Vec<Weggang> {
    let mut weg = vec![];
    // Aus einer Kampagne nimmt ihn nur die Spielleitung oder ein bestätigter
    // Wechsel (0.6.26). Wer selbst ging oder woanders anfragte, sitzt wieder.
    for k in kampagnen.iter() {
        for p in k.plaetze.iter().filter(|p| !p.bogen.is_empty()) {
            let Some(b) = boegen.get_mut(&p.bogen) else { continue };
            let hier = format!("{}/{}", k.id, p.id);
            let selbst = !ist_leitung(&b.besitzer) && b.buch.get("kampagnen").is_some_and(|v| v.von == b.besitzer);
            if selbst && b.kampagnen.first() != Some(&hier) {
                let andere = b.kampagnen.first().filter(|w| w.split('/').next() != Some(k.id.als_str())).cloned();
                b.kampagnen = std::iter::once(hier).chain(andere).collect();
            }
        }
    }
    // Wer gegangen ist oder keinen Bogen mehr hat, macht seinen Platz frei.
    for k in kampagnen.iter_mut() {
        let id = k.id.to_string();
        let mut gesehen = BTreeSet::new();
        for p in k.plaetze.iter_mut().filter(|p| !p.bogen.is_empty() && !unlesbar.contains(&p.bogen)) {
            let hat = boegen.get(&p.bogen).and_then(wunsch).is_some_and(|w| w == (id.as_str(), p.id.as_str()));
            if !hat || !gesehen.insert(p.bogen.clone()) {
                p.bogen.clear();
            }
        }
    }
    let mut bitten: Vec<(i64, String)> = boegen.values().filter(|b| wunsch(b).is_some()).map(|b| (gebeten(b), b.id.to_string())).collect();
    bitten.sort();
    for (_, id) in bitten {
        let b = &boegen[&id];
        let eigener = |(k, p): (&str, &str)| (k.to_string(), p.to_string());
        let Some(erster) = wunsch(b).map(eigener) else { continue };
        let sitzt = kampagnen.iter().position(|k| k.id.als_str() == erster.0 && k.platz_von(&id).is_some());
        // Sitzt er schon, zählt nur noch, ob er wechseln möchte (0.6.26).
        let (kampagne, platz) = match sitzt {
            None => erster,
            Some(_) => match wechselwunsch(b).map(eigener) {
                Some(w) => w,
                None => continue,
            },
        };
        let laeuft_noch = sitzt.is_some_and(|i| kampagnen[i].stand != BEENDET);
        // Eine Kampagne im Papierkorb lässt den Charakter, wie er ist.
        let Some(k) = kampagnen.iter_mut().find(|k| k.id.als_str() == kampagne).filter(|k| k.platz_von(&id).is_none()) else {
            if sitzt.is_some() {
                boegen.get_mut(&id).expect("eben gelesen").kampagnen.truncate(1);
            }
            continue;
        };
        let konto = b.besitzer.clone();
        let leitung = ist_leitung(&konto);
        let schon_dabei = !leitung && k.plaetze.iter().any(|p| boegen.get(&p.bogen).is_some_and(|x| x.besitzer == konto));
        let eingeladen = leitung || k.eingeladen.iter().any(|e| e.id == konto);
        let grund = match k.plaetze.iter_mut().find(|p| p.id == platz) {
            _ if !eingeladen || b.art == "baukasten" => "nicht_eingeladen",
            _ if laeuft_noch => "spielt_noch",
            _ if schon_dabei => "schon_dabei",
            None => "weg",
            Some(p) if !p.bogen.is_empty() || !p.konto.is_empty() && p.konto != konto => "vergeben",
            Some(p) => {
                p.bogen = id.clone();
                k.absagen.retain(|a| a.konto != konto);
                if let Some(i) = sitzt {
                    weg.extend(geschichte::geht(&mut kampagnen[i], b, true, gebeten(b), jetzt));
                }
                boegen.get_mut(&id).expect("eben gelesen").kampagnen = vec![format!("{kampagne}/{platz}")];
                continue;
            }
        };
        if !leitung {
            k.absagen.retain(|a| a.konto != konto);
            k.absagen.push(Absage { id: Kennung::neu().als_str().into(), konto, bogen: id.clone(), grund: grund.into(), am: jetzt, ..Default::default() });
        }
        // Wer schon woanders sitzt, bleibt dort.
        boegen.get_mut(&id).expect("eben gelesen").kampagnen.truncate(usize::from(sitzt.is_some()));
    }
    // Was Spieler unterschrieben haben, trägt die App hier ein (0.6.14).
    for k in kampagnen.iter_mut() {
        unterschriften::uebernimm(k, boegen, jetzt);
    }
    // Mehr als ein Platz und ein Wechselwunsch kann nur jemand von Hand hineingeschrieben haben.
    boegen.values_mut().filter(|b| b.kampagnen.len() > 2).for_each(|b| b.kampagnen.truncate(2));
    // Was ein Charakter dank seiner Kampagne gelernt hat, behält er auch, wenn
    // er sie verlässt.
    for k in kampagnen.iter().filter(|k| !k.freigaben.is_empty()) {
        for p in &k.plaetze {
            let Some(b) = boegen.get_mut(&p.bogen) else { continue };
            let hat = kennungen_in(b);
            for f in k.freigaben.iter().filter(|f| hat.contains(&f.id)) {
                if !b.freigaben.iter().any(|x| x.id == f.id) {
                    b.freigaben.push(Freigabe { id: f.id.clone(), ..Default::default() });
                }
            }
        }
    }
    weg
}

impl Datenordner {
    /// Gleicht Plätze und Bögen ab, bei der Spielleitung und unter der
    /// Schreibsperre.
    /// `sieht` sagt, ob ein Konto einen Artikel sehen darf.
    pub fn ordne_plaetze(&self, sieht: &dyn Fn(&str, &str) -> bool, s: Schreiber) -> Ergebnis<Ordnung> {
        let ordner = Kampagnenordner::neu(self)?;
        let vorher = ordner.lesbare();
        let mut aus = Ordnung::default();
        if vorher.is_empty() {
            return Ok(aus);
        }
        let alt = boegen(self)?;
        let (mut kampagnen, mut neu) = (vorher.clone(), alt.clone());
        let weg = ordne(&mut kampagnen, &mut neu, &unlesbare_boegen(self)?, Timestamp::now().as_millisecond());
        // Erst festhalten, was er sehen durfte. Scheitert das, hat sich nichts geändert.
        geschichte::halte_sichten_fest(&ordner, &vorher, &alt, &weg, sieht)?;
        for (v, n) in vorher.iter().zip(&kampagnen).filter(|(v, n)| v != n) {
            ordner.speichere(Some(v), n, s)?;
            aus.kampagnen.insert(n.id.to_string());
        }
        let boegen = Bogenordner::neu(self)?;
        for (id, n) in neu.iter().filter(|(id, n)| alt.get(*id) != Some(n)) {
            boegen.speichere(alt.get(id), n, s)?;
            aus.boegen.insert(id.clone());
        }
        Ok(aus)
    }

    /// Setzt einen Charakter auf einen Platz oder macht ihn frei (`None`).
    /// Sitzt er noch in einer anderen Kampagne, geht es nur mit `wechsel`.
    pub fn setze_platz(&self, kampagne: &Kennung, platz: &str, bogen: Option<&Kennung>, wechsel: bool, sieht: &dyn Fn(&str, &str) -> bool, s: Schreiber) -> Ergebnis<Ordnung> {
        let ordner = Kampagnenordner::neu(self)?;
        let boegen = Bogenordner::neu(self)?;
        let alt = ordner.lies(kampagne)?;
        let mut neu = alt.clone();
        let p = neu.plaetze.iter_mut().find(|p| p.id == platz).ok_or_else(|| kaputt("Diesen Platz gibt es nicht (mehr)."))?;
        let bisher = std::mem::take(&mut p.bogen);
        let jetzt = Timestamp::now().as_millisecond();
        let (mut vorher, mut weg, mut verlassen) = (vec![alt.clone()], vec![], None);
        let mut aus = Ordnung::default();
        if let Some(id) = bogen {
            let b = boegen.lies(id)?;
            if b.art == "baukasten" {
                return Err(kaputt("Der Baukasten bleibt frei von Kampagnen. Kopiere den Charakter zuerst."));
            }
            let konto = b.besitzer.clone();
            let andere = wunsch(&b).filter(|(k, _)| *k != kampagne.als_str()).and_then(|(k, _)| ordner.lies(&Kennung::parse(k).ok()?).ok());
            if let Some(da) = andere.filter(|k| k.platz_von(id.als_str()).is_some()) {
                if !wechsel {
                    return Err(kaputt(&format!("Dieser Charakter spielt schon in der Kampagne „{}“.", da.name)));
                }
                let mut ohne = da.clone();
                weg.extend(geschichte::geht(&mut ohne, &b, true, gebeten(&b), jetzt));
                vorher.push(da.clone());
                verlassen = Some((da, ohne));
            }
            let leitung = ist_leitung(&konto);
            if !leitung {
                for x in neu.plaetze.iter().filter(|x| x.id != platz && !x.bogen.is_empty() && x.bogen != id.als_str()) {
                    if Kennung::parse(&x.bogen).is_ok_and(|k| boegen.lies(&k).is_ok_and(|b| b.besitzer == konto)) {
                        return Err(kaputt("Dieser Spieler hat in der Kampagne schon einen Platz."));
                    }
                }
                if !neu.eingeladen.iter().any(|e| e.id == konto) {
                    neu.eingeladen.push(Nennung { id: konto.clone(), ..Default::default() });
                }
            }
            for p in &mut neu.plaetze {
                if p.id == platz {
                    p.bogen = id.to_string();
                    if !p.konto.is_empty() && p.konto != konto {
                        p.konto.clear();
                    }
                } else if p.bogen == id.als_str() {
                    p.bogen.clear();
                }
            }
            neu.absagen.retain(|a| a.konto != konto);
        }
        let raus = Kennung::parse(&bisher).ok().filter(|id| bogen != Some(id));
        if let Some(b) = raus.as_ref().filter(|id| boegen.pfad(id).is_file()).map(|id| boegen.lies(id)).transpose()? {
            // Der Platz ist hier schon frei, deshalb aus der Fassung davor.
            let mut ohne = alt.clone();
            weg.extend(geschichte::geht(&mut ohne, &b, false, gebeten(&b), jetzt));
            neu.ehemalige = ohne.ehemalige;
        }
        if !weg.is_empty() {
            geschichte::halte_sichten_fest(&ordner, &vorher, &self::boegen(self)?, &weg, sieht)?;
        }
        if let Some((da, ohne)) = &verlassen {
            ordner.speichere(Some(da), ohne, s)?;
            aus.kampagnen.insert(da.id.to_string());
        }
        // Erst jetzt ändert sich etwas an den Bögen.
        let mut aendere = |id: &Kennung, kampagnen: Vec<String>| -> Ergebnis<()> {
            if !boegen.pfad(id).is_file() {
                return Ok(());
            }
            let da = boegen.lies(id)?;
            if da.kampagnen != kampagnen {
                boegen.speichere(Some(&da), &Bogen { kampagnen, ..da.clone() }, s)?;
                aus.boegen.insert(id.to_string());
            }
            Ok(())
        };
        if let Some(id) = bogen {
            aendere(id, vec![format!("{kampagne}/{platz}")])?;
        }
        if let Some(id) = &raus {
            aendere(id, vec![])?;
        }
        if neu != alt {
            ordner.speichere(Some(&alt), &neu, s)?;
            aus.kampagnen.insert(kampagne.to_string());
        }
        Ok(aus)
    }
}

/// Was an einem Charakter nicht zu seiner Kampagne passt (0.6.8). Gesperrt wird nichts.
pub fn passt_nicht(k: &Kampagne, b: &Bogen, r: &Regelwerk) -> Option<String> {
    let p = k.platz_von(b.id.als_str()).filter(|_| k.stand != BEENDET)?;
    let mut saetze = vec![];
    // Ein Platz mit eigener Auswahl geht vor (0.6.14). Leer gilt die der Kampagne.
    let eigene = p.eigene_voelker && !p.voelker.is_empty();
    if let Some(v) = volk(b) {
        let geht = if eigene { p.voelker.iter().any(|x| x.id == v.vorlage) } else { k.erlaubt_volk(&v.vorlage) };
        if !geht {
            let name = r.eintrag(&v.vorlage).map_or(v.name.as_str(), |e| e.name.as_str());
            let wo = if eigene { "auf diesem Platz der" } else { "in der" };
            saetze.push(format!("Das Volk „{name}“ ist {wo} Kampagne „{}“ nicht vorgesehen.", k.name));
        }
    }
    let level = b.aufstiege.iter().map(|a| a.level).max().unwrap_or(0);
    if p.level_bis > 0 && level > p.level_bis {
        saetze.push(format!("Level {level} liegt über der Grenze dieses Platzes in der Kampagne „{}“ (Level {}).", k.name, p.level_bis));
    }
    (!saetze.is_empty()).then(|| saetze.join(" "))
}

/// Vereint zwei Fassungen, für den Abgleich der Geräte und Tests.
pub fn vereine_kampagnen(a: &Kampagne, b: &Kampagne) -> Ergebnis<Kampagne> {
    vereine(a, b)
}

#[cfg(test)]
#[path = "kampagne_tests.rs"]
mod tests;
