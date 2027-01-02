//! Der Charakterbogen als Datei (0.6.0).
//!
//! Gespeichert wird, was jemand entschieden hat, nie, was sich daraus
//! ergibt: gekaufte Punkte, gewählte Fähigkeiten, Abweichungen mit ihrem
//! Grund. Attacke, Parade oder Leben rechnet die App bei jedem Öffnen neu.
//! Zwei Ausnahmen gibt es: was gerade übrig ist (`vorraete`, `verbraucht`),
//! und was ein alter Bogen nur als Ergebnis nennt (`uebernommen`). Einen
//! übernommenen Wert rechnet die App nie um, bis ihn jemand ersetzt.
//!
//! Je Charakter liegt eine Datei `charakterboegen/<Kennung>/bogen.json` an
//! der Wurzel des Datenordners, seine Bilder daneben.
//!
//! **Zeilen.** Jede Liste besteht aus Zeilen mit fester `id`. Beim Speichern
//! vermerkt das `buch` zu jeder Zeile und jedem einzelnen Feld, wann es
//! zuletzt geändert wurde und welche Fassungen davor lagen. Daraus vereint
//! [`vereine`] zwei Fassungen eines Bogens, ohne eine gemeinsame frühere zu
//! brauchen:
//!
//! - Verschiedene Zeilen bleiben beide.
//! - Bei derselben Zeile gilt die neuere. Kannte sie die ältere nicht, haben
//!   zwei Geräte zugleich geändert, und die ältere kommt nach `ersetzt`.
//! - Gelöscht wird eine Zeile nur, wenn niemand sie zugleich geändert hat.
//!   Lebt so eine Stufe weiter, kommt auch ihre Seite zurück, aber ohne die
//!   übrigen gelöschten Stufen.
//! - Zähler (`vorraete`, `verbraucht`) sind einfacher: Der neuere Stand gilt.
//!
//! Ob eine Fassung die andere kannte, hängt an keiner Uhr: Jede Änderung nennt
//! ihr Gerät, und das Buch merkt sich je Gerät die letzte bekannte. Die Uhr
//! entscheidet nur, wer bei echter Gleichzeitigkeit gewinnt.
//!
//! **Unbekanntes** bleibt stehen, in jeder Ebene. Einen Bogen mit neuerer
//! `formatversion` liest, vereint und überschreibt die App nicht.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::ablage;
use crate::bruch::Bruch;
use crate::datenordner::{ARBEITSBEREICH_DATEI, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::krypto;

pub const ORDNER: &str = "charakterboegen";
pub const DATEI: &str = "bogen.json";
/// Zählt für sich, unabhängig vom übrigen Datenformat.
pub const BOGENFORMAT: u32 = 1;
/// So viele ersetzte Zeilen hebt ein Bogen auf, bis sie jemand erledigt.
pub const HOECHSTENS_ERSETZT: usize = 100;
/// So viele erledigte merkt er sich, ohne ihren Inhalt.
const HOECHSTENS_ERLEDIGT: usize = 300;
/// Listen, deren Zeilen eine `id` brauchen.
const ZEILENLISTEN: [&str; 88] =
    ["wahl", "grundwerte", "proben", "aufstiege", "faehigkeiten", "gegenstaende", "abweichungen", "uebernommen", "vorraete", "verbraucht", "seiten", "formeln", "kampagnenwerte", "stufen", "wirkung", "freigaben", "leitung", "mappen", "wurfbuch", "schutz", "pruefliste", "bausteine", "zeilen", "begleiter", "tabelle",
     // Kampagnen (0.6.8)
     "eingeladen", "plaetze", "bloecke", "voelker", "fraktionen", "charaktere", "ziele", "sympathien", "spruenge", "absagen",
     // Sitzungen und Blogs (0.6.9)
     "kapitel", "sitzungen", "ereignisse", "artikel", "quests", "schritte", "ablage", "blog", "bilder",
     // Startseite und Unterschriften (0.6.14)
     "tage", "punkte", "tore", "blaetter", "fassungen", "stimmen", "antworten", "abgaben", "antraege", "gezaehlt",
     // Besondere Gräber (0.6.17)
     "zitate", "dinge", "blattnotizen",
     // Machtapparat, Figuren und Gegner (0.6.19)
     "wissen", "ressourcen", "plaene", "termine", "vertretung", "figuren", "gegner", "aktionen", "stuecke", "passivwerte", "genutzt",
     // Auf Null (0.6.19)
     "ausgeschaltet",
     // Landkarten (0.6.20)
     "karten", "ortszeichen", "kartenbesitzer", "provinzen", "orte", "pins", "wechsel",
     // Reisen (0.6.21)
     "wege", "reisearten", "zuschlaege",
     // Waffenlose Angriffe (0.6.22)
     "schadensteile",
     // Ordner im Kampagnenordner (0.6.23)
     "dateiordner",
     // Beute (0.6.23)
     "beute", "anteile",
     // Lebenslauf und frühere Mitspieler (0.6.26)
     "lebenslauf", "ehemalige",
     // PDFs am Charakter (0.6.26)
     "anhaenge",
     // Spieltermine, die sich wiederholen (0.6.27)
     "serien", "abende"];

/// Was diese App nicht kennt. Anders als bei den TOML-Dateien bleibt auch
/// ein `null` stehen: Eine spätere App kann etwas damit meinen.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Weitere(pub Map<String, Value>);

pub(crate) fn leer<T: Default + PartialEq>(w: &T) -> bool {
    *w == T::default()
}

/// Ein Feld, das fehlen darf und nur dasteht, wenn etwas darin steht.
macro_rules! teil {
    ($(#[$doc:meta])* $name:ident { $($(#[$fdoc:meta])* $feld:ident: $typ:ty,)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct $name {
            $($(#[$fdoc])* #[serde(skip_serializing_if = "leer")] pub $feld: $typ,)*
            /// Nur die Spielleitung darf es sehen. Bevor ein Bogen zu einem
            /// Spieler geht, fällt es heraus, auch aus `buch` und `ersetzt`.
            #[serde(skip_serializing_if = "leer")]
            pub verdeckt: bool,
            #[serde(flatten)]
            pub weitere: Weitere,
        }
    };
}

pub(crate) use teil;

teil!(
    /// Ein Bild zu einem Blogbeitrag. Die `id` ist der Dateiname.
    Beitragsbild {
        id: String,
    }
);

teil!(
    /// Ein Beitrag im Blog eines Spielers (0.6.9).
    Beitrag {
        id: String,
        kampagne: String,
        titel: String,
        text: String,
        bilder: Vec<Beitragsbild>,
        /// Wann er erschien, in Millisekunden seit 1970.
        am: i64,
    }
);

teil!(
    /// Ein Versuch an einem Eintrag im Buch: wann, und ob er gelang.
    Versuch {
        id: String,
        am: String,
        gut: bool,
    }
);

teil!(
    /// Eine Angabe in einem Eintrag im Buch. Die `id` ist der Name des Felds.
    Buchfeld {
        id: String,
        wert: String,
    }
);

teil!(
    /// Was ein Spieler in ein Buch seiner Kampagne schreibt (0.6.12): ein
    /// Eintrag in einem Register des Werkzeugs. Er steht am Bogen des
    /// Spielers und reist so zur Spielleitung, die mitliest.
    Bucheintrag {
        id: String,
        /// `<Kampagne>/<Werkzeug>`.
        buch: String,
        register: String,
        name: String,
        felder: Vec<Buchfeld>,
        versuche: Vec<Versuch>,
        /// Wann er angelegt wurde, in Millisekunden seit 1970.
        am: i64,
    }
);

teil!(
    /// Was ein Spieler auf ein Blatt im Kampagnenordner zeichnet oder schreibt
    /// (0.6.17). Es steht an seinem Bogen und reist so nur zur Spielleitung.
    Blattnotiz {
        id: String,
        /// `<Kampagne>/<Datei im Ordner>`.
        blatt: String,
        /// Je Zeile ein Strich: Farbe, Dicke und seine Punkte. Ein Text statt
        /// einer Liste, sonst bekäme jeder Strich eigene Vermerke.
        striche: String,
        text: String,
        /// Wo ein Text steht, in Zehntausendsteln der Blattbreite.
        x: i64,
        y: i64,
        farbe: String,
        am: i64,
    }
);

teil!(
    /// Wie ein Spieler für seine Fraktion über ein Blatt entschied (0.6.14).
    /// Die `id` ist die des Blatts. Sie steht an seinem Bogen und reist so nur
    /// zur Spielleitung, siehe [`crate::unterschriften`].
    Abgabe {
        id: String,
        kampagne: String,
        /// Für welche Fraktion. Auf einem anderen Platz zählt sie nicht.
        fraktion: String,
        /// `unterschrieben`, `abgelehnt`, `bedingung`, `gestrichen` oder leer
        /// für zurückgenommen.
        stand: String,
        /// Bei `bedingung`: der gewünschte Wortlaut.
        text: String,
        /// Welche Fassung des Wortlauts er vor sich hatte.
        fassung: u32,
        am: i64,
    }
);

teil!(
    /// Eine eigene Vorlage eines Spielers (0.6.14). Ausgelegt wird sie erst
    /// von der Spielleitung.
    Antrag {
        id: String,
        kampagne: String,
        name: String,
        text: String,
        am: i64,
    }
);

teil!(
    /// Nach welchen Regeln der Bogen zuletzt gerechnet wurde.
    Regelstand {
        /// Kennung des Regelsatzes, etwa der Grundregeln.
        satz: String,
        fassung: String,
        /// Sonderregeln, die darüberliegen (ab 0.6.10).
        kampagne: String,
    }
);

teil!(
    /// Gekaufte Punkte. Die `id` ist die Kennung des Grundwerts oder der Probe.
    Punkte {
        id: String,
        punkte: i64,
    }
);

teil!(
    /// Etwas aus den Listen der Regeln: Volk, Klasse, Eigenschaft, Skill.
    Wahl {
        id: String,
        /// `volk`, `klasse`, `unterklasse`, `nebenklasse`, `herkunft`,
        /// `eigenschaft`, `skill` oder was spätere Regeln brauchen.
        art: String,
        /// Kennung in den Regeln. Leer bei einem eigenen Eintrag.
        vorlage: String,
        /// Eigener Name, oder wie der Eintrag in einem alten Bogen hieß.
        name: String,
        text: String,
        /// Die Spielleitung hat es gegeben, auch gegen die Regeln (0.6.4). Es
        /// wirkt wie sonst, zählt aber bei keiner Grenze mit. Der Grund steht
        /// in `text`.
        von_hand: bool,
        /// Zu welcher Besonderheit es gehört (0.6.21), wie bei einer
        /// [`Abweichung`]. Dann ist auch `von_hand` gesetzt, damit eine ältere
        /// App es bei keiner Grenze mitzählt.
        besonderheit: String,
        /// Auf welchem Level sie es gegeben hat (0.6.19). Bei allem anderen steht
        /// das beim Aufstieg.
        seit_level: u32,
        /// Gilt nicht mehr, belegt aber weiter ihren Platz (0.6.11): Eine
        /// Nebenklasse hat sie verdrängt. Sie wirkt nur noch dort, wo sie
        /// einen Wert festhält (`fest`).
        entfallen: bool,
    }
);

teil!(
    /// Ein Wurf, der zu einem Aufstieg gehört.
    Wurf {
        wofuer: String,
        wuerfel: String,
        ergebnis: i64,
    }
);

teil!(
    /// Ein erreichtes Level. Die `id` ist `stufe-<level>`, damit zwei Geräte
    /// denselben Aufstieg nicht doppelt anlegen.
    Aufstieg {
        id: String,
        level: u32,
        /// Zu welcher Klasse der Aufstieg zählt.
        klasse: String,
        wuerfe: Vec<Wurf>,
        /// Wofür er sich entschieden hat, als Kennungen der Regeln.
        gewaehlt: Vec<String>,
        /// Punkte, die bei diesem Aufstieg in Proben gingen (0.6.3). Sie
        /// stecken schon in `proben` und stehen hier zum Zurücknehmen.
        punkte: Vec<Punkte>,
        /// Kennungen der Zeilen, die dabei dazukamen (0.6.3).
        dazu: Vec<String>,
        /// Was dabei ersetzt wurde (0.6.3).
        weg: Vec<Wahl>,
        /// Kennungen der Zeilen aus `wahl`, die dabei entfallen sind (0.6.11).
        entfaellt: Vec<String>,
        /// Was dabei aus früheren Leveln herausfiel, als `<Level>:<Wahl>`,
        /// etwa `0:grundwert:kk` (0.6.11). Zum Zurücknehmen.
        genommen: Vec<String>,
        notiz: String,
        /// Wann er in der App aufstieg, in Millisekunden (0.6.26). Fehlt bei
        /// älteren und bei eingelesenen.
        am: i64,
    }
);

teil!(
    /// Ein eigener Eintrag im Lebenslauf (0.6.26).
    Lebenseintrag {
        id: String,
        titel: String,
        text: String,
        /// Ein Tag, `JJJJ-MM-TT`. Er bestimmt die Stelle in der Zeitleiste.
        datum: String,
        /// Frei geschrieben, etwa ein Datum der Spielwelt.
        wann: String,
    }
);

teil!(
    /// Eine PDF-Datei am Charakter (0.6.26). Sie liegt neben dem Bogen.
    Anhang {
        /// Steckt auch im Dateinamen: So weiß die Spielleitung, was vom
        /// Server kann, auch wenn sie die Datei selbst nie hatte.
        id: String,
        name: String,
        /// `datei-<id>.pdf`.
        datei: String,
        groesse: i64,
        /// Auch für die Mitspieler seiner laufenden Kampagne.
        geteilt: bool,
        am: i64,
    }
);

teil!(
    /// Wie oft etwas geht: `je` ist `kampf`, `tag`, `gegner` oder `runde`.
    Begrenzung {
        je: String,
        anzahl: u32,
    }
);

teil!(
    /// Was etwas kostet, aus einem der Vorräte.
    Kosten {
        vorrat: String,
        menge: Bruch,
    }
);

teil!(
    /// Kampfkunst, Zauber oder eine ganz eigene Fähigkeit. Die `id` ist
    /// zufällig und im ganzen Bogen einmalig, auch über die Pfade hinweg:
    /// `verbraucht` nennt sie.
    Faehigkeit {
        id: String,
        /// `kampfkunst`, `zauber`, `buff`, `eigen` oder `waffenlos` (0.6.22).
        /// Ein waffenloser Angriff trifft mit der Attacke ohne Waffe.
        art: String,
        vorlage: String,
        name: String,
        text: String,
        /// `haupt`, `neben`, `reaktiv`, `schnell`, bei mehreren geht jede davon.
        /// Leer steht sie unter „Ohne Aktionsart“.
        aktionsarten: Vec<String>,
        /// Alle zugleich, etwa einmal je Runde und zweimal je Kampf.
        begrenzungen: Vec<Begrenzung>,
        kosten: Vec<Kosten>,
        /// Kennung aus den Regeln oder ein eigenes Wort (0.6.3).
        element: String,
        /// Womit sie zuletzt gewirkt wurde, wenn ihr Element beim Wirken
        /// gewählt wird (0.6.7). Die Kennung eines Elements.
        gewirkt: String,
        /// Reichweite, Schaden, Dauer und was sonst noch zählt (0.6.3).
        felder: BTreeMap<String, String>,
        /// Bei `waffenlos`: jede Schadensart mit ihrer eigenen Höhe (0.6.22).
        /// Leer gilt der gewöhnliche waffenlose Schaden.
        schadensteile: Vec<Schadensteil>,
        /// Unter welchem Reiter sie im Kampf steht: `kampf`, `magie` oder
        /// `anderes`. Leer entscheidet ihre Art (0.6.22).
        gruppe: String,
    }
);

teil!(
    /// Ein Teil des Schadens (0.6.22), etwa `1W8+LVL` und `Klinge`.
    Schadensteil {
        id: String,
        hoehe: String,
        art: String,
    }
);

/// Was eine [`Abweichung`] tun kann.
pub const ABWEICHUNGSARTEN: [&str; 5] = ["plus", "mal", "setzt", "vorteil", "nachteil"];

teil!(
    /// Eine Abweichung von den Regeln, immer mit ihrem Grund. Treffen mehrere
    /// denselben Wert, gilt erst `setzt`, dann `plus`, dann `mal`, und
    /// gerundet wird einmal am Ende.
    Abweichung {
        id: String,
        /// Kennung des Werts, den sie trifft.
        ziel: String,
        /// `plus`, `mal`, `setzt`, oder `vorteil` und `nachteil` (0.6.22).
        art: String,
        wert: Bruch,
        grund: String,
        /// Ab welchem Level sie gilt. 0 heißt: von Anfang an.
        seit_level: u32,
        /// Zeitweilig, etwa eine Verwandlung. Sonst dauerhaft.
        zeitweilig: bool,
        /// Eine, die gerade nicht wirkt.
        ruht: bool,
        /// Ruht, seit der Bogen auf Null gesetzt wurde (0.6.19). „Alle wieder
        /// einschalten“ meint nur diese.
        genullt: bool,
        /// Zu welcher Besonderheit sie gehört (0.6.6): Alle mit derselben
        /// Kennung haben denselben Grund und werden zusammen geschaltet. Sie
        /// gelten auch auf Zahlen aus einem alten Bogen.
        besonderheit: String,
        /// Kommt auch auf eine Zahl aus einem alten Bogen obendrauf (0.6.22).
        /// Ohne das steckt sie dort schon drin, wie bei allem von früher.
        /// Besonderheiten und Formen brauchen es nicht, sie gelten dort immer.
        obendrauf: bool,
        /// Wer sie eingetragen hat: Kennung des Kontos oder `spielleitung`.
        von: String,
        /// Wann ein täglicher Wurf fiel, in Millisekunden (0.6.26).
        am: i64,
    }
);

teil!(
    /// Ein Wert aus einem alten Bogen, von dem nur das Ergebnis bekannt ist.
    /// Er gilt statt der Rechnung und wird nie still umgerechnet.
    Uebernommen {
        id: String,
        ziel: String,
        /// Wenn es eine Zahl ist.
        zahl: Option<Bruch>,
        /// Wie es im alten Bogen stand.
        text: String,
        /// Woher, etwa der Name der Datei und das Feld.
        quelle: String,
        /// Die Formel der Klasse sagt etwas anderes, und jemand hat sich für
        /// die alte Zahl entschieden (0.6.22).
        bleibt: bool,
    }
);

teil!(
    /// Waffe, Rüstung, Schild, Trank oder irgendetwas im Inventar.
    Gegenstand {
        id: String,
        /// `waffe`, `ruestung`, `schild`, `geld`, `trank` oder frei.
        art: String,
        vorlage: String,
        name: String,
        text: String,
        anzahl: Bruch,
        angelegt: bool,
        /// Auf welchem Platz er im Kampf liegt (ab 0.6.7).
        platz: String,
        /// Wirkt, solange er angelegt ist.
        wirkung: Vec<Abweichung>,
        /// Bei welchen Werten auch das, was die Regeln zu ihm sagen, auf eine
        /// Zahl aus einem alten Bogen obendrauf kommt (0.6.22). Was hier fehlt,
        /// steckt dort schon drin, wie bei allem von früher.
        regeln_obendrauf: Vec<String>,
        /// Was man damit kann, solange er angelegt ist, etwa die Tierformen
        /// eines Artefakts (0.6.22). Abgelegt bleiben sie gespeichert.
        faehigkeiten: Vec<Faehigkeit>,
        /// Wofür er im Kampf eine Aktion braucht (0.6.3). Leer steht er dort nicht.
        aktionsarten: Vec<String>,
        /// Schaden und Reichweite, wenn sie anders sind als in den Regeln (0.6.3).
        felder: BTreeMap<String, String>,
        /// In welchem Ordner des Inventars er liegt (0.6.3).
        ordner: String,
        /// Name der Bilddatei neben dem Bogen (0.6.3).
        bild: String,
    }
);

teil!(
    /// Leben, Mana und was die Regeln sonst kennen. Die `id` ist die Art. Das Höchste rechnet die App.
    Vorrat {
        id: String,
        /// Was gerade da ist. Fehlt es, ist er voll.
        aktuell: Option<Bruch>,
        /// Nur bei einem eigenen Vorrat, den die Regeln nicht kennen.
        name: String,
    }
);

teil!(
    /// Was die Spielleitung verteilt hat (0.6.23), siehe [`crate::beute`]. Das
    /// Geld darin zählt zum Geldbeutel dazu und wird nie in `vorraete`
    /// umgebucht: So kommt es genau einmal an, auch wenn der Spieler im selben
    /// Moment etwas ausgibt. Die `id` ist die der Verteilung.
    Beute {
        id: String,
        am: i64,
        /// Woher, in den Worten der Spielleitung.
        von: String,
        /// Die Gegenstände als Text. Sie selbst liegen im Inventar.
        was: String,
        /// Stück je Münze.
        geld: BTreeMap<String, i64>,
    }
);

teil!(
    /// Wie oft eine begrenzte Fähigkeit schon dran war. Die `id` ist
    /// `<Fähigkeit>@<je>`, damit jede Begrenzung für sich zählt.
    Verbrauch {
        id: String,
        faehigkeit: String,
        anzahl: u32,
        /// Wie bei der Begrenzung. Danach löscht „Kampf beenden“ oder „Geschlafen“.
        je: String,
    }
);

/// Was ein [`Schutz`] sein kann.
pub const SCHUTZARTEN: [&str; 3] = ["resistenz", "immunitaet", "schwaeche"];

teil!(
    /// Wogegen jemand geschützt oder anfällig ist (0.6.6), beliebig viele.
    Schutz {
        id: String,
        /// `resistenz`, `immunitaet` oder `schwaeche`.
        art: String,
        /// Wogegen.
        name: String,
        /// Woher es kommt oder was es genau heißt.
        text: String,
        /// Eine Wahl, die ein Eintrag der Regeln lässt (0.6.23), als
        /// `Eintrag/Level`. Leer: von Hand eingetragen. Eine ältere App zeigt
        /// sie wie einen eigenen Eintrag.
        aus: String,
    }
);

teil!(
    /// Was seit „Auf Null“ nicht wirkt und auf das Einschalten wartet (0.6.19).
    /// Genau eines der drei steht darin.
    Ausgeschaltet {
        id: String,
        wahl: Option<Wahl>,
        faehigkeit: Option<Faehigkeit>,
        schutz: Option<Schutz>,
        /// Jemand hat die Besonderheit selbst ausgeschaltet (0.6.21). Mit „Auf
        /// Null“ hat das nichts zu tun.
        selbst: bool,
    }
);

teil!(
    /// Was beim Einlesen eines alten Bogens nicht sicher war (0.6.6). Erledigt
    /// ist es, wenn die Zeile weg ist.
    Pruefpunkt {
        id: String,
        /// Etwa `Zauber` oder `Proben`.
        gruppe: String,
        name: String,
        /// Was zu klären ist.
        frage: String,
        /// Was im alten Bogen stand und in welchem Feld.
        wert: String,
        feld: String,
        /// Kennung der Fähigkeit, um die es geht. Sonst leer.
        zu: String,
    }
);

teil!(
    /// Eine Stufe eines Pfads. Ist sie geschafft, gelten ihre Fähigkeiten.
    Stufe {
        id: String,
        titel: String,
        /// Was sie bewirkt oder woher sie kommt (0.6.7).
        text: String,
        anforderung: String,
        geschafft: bool,
        /// War geschafft, bis der Bogen auf Null gesetzt wurde (0.6.19).
        genullt: bool,
        faehigkeiten: Vec<Faehigkeit>,
        wirkung: Vec<Abweichung>,
        /// Nur bei einer Form (0.6.22): Um so viel höher dürfen die Kampfwerte.
        deckel_plus: i64,
        /// Nur bei einer Form: Womit die Kosten in Mana malgenommen werden.
        kosten_mal: Option<Bruch>,
        /// Nur bei einer Form: Vorräte, die nach dem Schlaf voll sind, auch
        /// wenn er gerade nicht verwandelt ist.
        nach_schlaf_voll: Vec<String>,
        /// Nur bei einer Form: So viel Leben kommt beim Verwandeln dazu und
        /// geht beim Zurückverwandeln wieder weg.
        leben_dazu: i64,
        /// Wie oft man sich verwandeln kann.
        begrenzungen: Vec<Begrenzung>,
        /// Aus welchem Eintrag der Regeln sie stammt.
        vorlage: String,
    }
);

teil!(
    /// Ein Ordner des Charakters (0.6.5).
    Mappe {
        id: String,
        titel: String,
    }
);

teil!(
    /// Ein Anfangswurf, auch ein verworfener (0.6.5). Kommt nur dazu: Was ein
    /// Spieler wegnimmt oder ändert, stellt die Spielleitung wieder her.
    Wurfnotiz {
        id: String,
        /// `leben` oder `mana`.
        wofuer: String,
        /// Wie viele Seiten der Würfel hatte.
        wuerfel: i64,
        zahl: i64,
        /// Millisekunden seit 1970, nach der Uhr dessen, der würfelte.
        am: i64,
        /// Eingetippt statt in der App gewürfelt.
        von_hand: bool,
    }
);

teil!(
    /// Eine eigene Seite: `frei` mit Text oder `pfad` mit Stufen. Seit 0.6.5
    /// auch, was in den Ordnern liegt: `notiz`, `vorgeschichte`,
    /// `schriftstueck` und `artikel`. Seit 0.6.7 auch Kacheln: `effekte` und
    /// `form` mit Stufen, von denen die eingeschalteten `geschafft` sind,
    /// `zaehler` und `liste` mit Zeilen.
    Seite {
        id: String,
        art: String,
        titel: String,
        text: String,
        stufen: Vec<Stufe>,
        /// In welchem Ordner sie liegt (0.6.5). Gibt es ihn nicht mehr, steht
        /// sie bei denen ohne Ordner.
        mappe: String,
        /// Nur bei `artikel`: `Arbeitsbereich/Kennung`.
        ziel: String,
        /// Angaben einer Vorlage, etwa Beginn und Ende einer Sitzung.
        felder: BTreeMap<String, String>,
        /// `spielleitung`, wenn sie es hineingelegt hat. Nur zum Anzeigen:
        /// Was gilt, steht in `Bogen::leitung`.
        von: String,
        /// Vorbereitet, aber noch nicht übergeben. `verdeckt` ist es dann auch.
        geheim: bool,
        /// Die Überschriften einer freien Liste (0.6.7).
        spalten: Vec<String>,
        zeilen: Vec<Kachelzeile>,
    }
);

teil!(
    /// Eine Zeile einer Kachel (0.6.7): ein Zähler, eine Zeile einer freien
    /// Liste oder ein Level in der Tabelle eines Begleiters.
    Kachelzeile {
        id: String,
        name: String,
        aktuell: Option<Bruch>,
        hoechstens: Option<Bruch>,
        /// Je Spalte einer Liste ihr Inhalt, sonst je Wert seine Angabe.
        felder: BTreeMap<String, String>,
    }
);

teil!(
    /// Wo ein Baustein in der eigenen Anordnung steht (0.6.7). Die Folge der
    /// Liste ist die Folge am Bogen. Was hier fehlt, steht am gewohnten Platz.
    Baustein {
        /// Ein fester Baustein wie `grundwerte`, `vorrat:mana` oder `seite:<id>`.
        id: String,
        /// `kopf`, `links`, `reiter`, `mitte` oder `rechts`.
        ort: String,
        aus: bool,
        /// Untereinander statt nebeneinander.
        hochkant: bool,
    }
);

teil!(
    /// Ein Tier, ein Naturgeist oder wer sonst mitzieht (0.6.7).
    Begleiter {
        id: String,
        /// `naturgeist`, `tier` oder `einfach`. Sagt nur, womit er begann.
        vorlage: String,
        name: String,
        text: String,
        /// Name der Bilddatei neben dem Bogen.
        bild: String,
        /// Sein Wikiartikel, `Arbeitsbereich/Kennung`.
        ziel: String,
        level: i64,
        /// Gerade nicht dabei: Er wirkt nicht und steht nicht im Kampf.
        ruht: bool,
        /// Welche Angaben man sieht.
        zeigt: Vec<String>,
        /// Etwa `Leben`, `Bewegung` oder `Angriff`, so wie man es hinschreibt.
        werte: BTreeMap<String, String>,
        /// Was gerade da ist. Fehlt es, ist er voll.
        leben: Option<Bruch>,
        punkte: Option<Bruch>,
        schutz: Vec<Schutz>,
        faehigkeiten: Vec<Faehigkeit>,
        /// Was er seinem Besitzer bringt, solange er dabei ist.
        wirkung: Vec<Abweichung>,
        /// Je Level seine Werte. Der Name einer Zeile ist das Level.
        tabelle: Vec<Kachelzeile>,
    }
);

teil!(
    /// Eine eigene Formel (0.6.11): Sie gilt für ihr Ziel statt der Formel
    /// der Regeln. Das Ziel ist ein berechneter Wert, eine Waffe des Bogens
    /// (`waffe:<Zeile>`) oder etwas Eigenes wie der Höchstwert eines Zählers
    /// (`zaehler:<Seite>/<Zeile>`). Boni und Abweichungen kommen wie sonst dazu.
    Formel {
        id: String,
        ziel: String,
        /// Nur zum Lesen, die App rechnet mit `glieder`.
        ausdruck: String,
        grund: String,
        /// Faktor mal Wert, oder eine feste Zahl. `von` ist ein Grundwert, ein
        /// berechneter Wert, `probe:<Probe>` oder `level`.
        glieder: Vec<crate::regelwerk::Glied>,
        ruht: bool,
        /// Ruht, seit der Bogen auf Null gesetzt wurde (0.6.19). „Alle wieder
        /// einschalten“ meint nur diese.
        genullt: bool,
        /// Wer sie eingetragen hat: Kennung des Kontos oder `spielleitung`.
        von: String,
    }
);

teil!(
    /// Ein Wert, den nur eine Kampagne kennt (ab 0.6.10).
    Kampagnenwert {
        id: String,
        kampagne: String,
        ziel: String,
        zahl: Option<Bruch>,
        text: String,
    }
);

/// Was das Buch zu einer Stelle weiß.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Vermerk {
    /// Letzte Änderung, Millisekunden seit 1970. Mit `geraet` zusammen
    /// benennt es die Fassung.
    pub am: i64,
    /// Welches Gerät geändert hat.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub geraet: String,
    /// Je Gerät die letzte Änderung, die diese Fassung schon kannte.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub kennt: BTreeMap<String, i64>,
    /// Die Stelle ist gelöscht.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub weg: bool,
    /// Wer geändert hat: Kennung des Kontos oder `spielleitung`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub von: String,
    /// Die Stelle war immer nur für die Spielleitung da. Ein Spieler erfährt
    /// auch nicht, dass es sie gab (0.6.4). Geht nie zu ihm.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub nie: bool,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Eine Zeile, die beim Vereinen einer neueren wich.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ersetzt {
    pub id: String,
    pub ort: String,
    pub wert: Value,
    pub am: i64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub von: String,
    /// Wann jemand sie erledigt hat, sonst 0. Danach ist `wert` leer.
    #[serde(skip_serializing_if = "leer")]
    pub erledigt: i64,
    /// War beim Vereinen verdeckt und bleibt es, auch wenn die Zeile weg ist.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub geheim: bool,
    #[serde(flatten)]
    pub weitere: Weitere,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Freigabe {
    /// Kennung des Eintrags in den Regeln.
    pub id: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Wer gerade speichert.
#[derive(Debug, Clone, Copy)]
pub struct Schreiber<'a> {
    /// Kennung des Kontos oder `spielleitung`.
    pub wer: &'a str,
    /// Zufällige Kennung dieser Installation. Sie darf nicht im Datenordner
    /// liegen: Wer ihn kopiert, hätte sonst zwei Geräte mit derselben.
    pub geraet: &'a str,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bogen {
    pub formatversion: u32,
    pub id: Kennung,
    #[serde(default)]
    pub name: String,
    /// Etwa ein Adels- oder Ehrentitel, steht beim Namen (0.6.4).
    #[serde(default, skip_serializing_if = "leer")]
    pub titel: String,
    /// Wem er gehört: Kennung des Kontos oder `spielleitung`.
    #[serde(default, skip_serializing_if = "leer")]
    pub besitzer: String,
    /// `charakter` oder `baukasten`.
    #[serde(default, skip_serializing_if = "leer")]
    pub art: String,
    /// Leer im Spiel, sonst `gefallen` oder `ruhestand` (0.6.13). Setzt nur die Spielleitung.
    #[serde(default, skip_serializing_if = "leer")]
    pub zustand: String,
    /// Der Besitzer zeigt anderen die feste Fassung am Grab (0.6.13).
    #[serde(default, skip_serializing_if = "leer")]
    pub blume: bool,
    /// Nur bei der Art `profil`: das Profil des Spielers (0.6.13).
    #[serde(default, skip_serializing_if = "leer")]
    pub profil: Vec<Profilangabe>,
    /// Name der Bilddatei neben dem Bogen (0.6.2). Leer ohne Bild.
    #[serde(default, skip_serializing_if = "leer")]
    pub bild: String,
    /// Nur das Aussehen. Leer ist der Stil, mit dem ein Bogen beginnt.
    #[serde(default, skip_serializing_if = "leer")]
    pub stil: String,
    /// Kennungen der Kampagnen, in denen er spielt.
    #[serde(default, skip_serializing_if = "leer")]
    pub kampagnen: Vec<String>,
    #[serde(default, skip_serializing_if = "leer")]
    pub regeln: Regelstand,
    #[serde(default, skip_serializing_if = "leer")]
    pub wahl: Vec<Wahl>,
    #[serde(default, skip_serializing_if = "leer")]
    pub grundwerte: Vec<Punkte>,
    #[serde(default, skip_serializing_if = "leer")]
    pub proben: Vec<Punkte>,
    #[serde(default, skip_serializing_if = "leer")]
    pub aufstiege: Vec<Aufstieg>,
    #[serde(default, skip_serializing_if = "leer")]
    pub faehigkeiten: Vec<Faehigkeit>,
    #[serde(default, skip_serializing_if = "leer")]
    pub gegenstaende: Vec<Gegenstand>,
    #[serde(default, skip_serializing_if = "leer")]
    pub abweichungen: Vec<Abweichung>,
    #[serde(default, skip_serializing_if = "leer")]
    pub uebernommen: Vec<Uebernommen>,
    #[serde(default, skip_serializing_if = "leer")]
    pub vorraete: Vec<Vorrat>,
    #[serde(default, skip_serializing_if = "leer")]
    pub beute: Vec<Beute>,
    #[serde(default, skip_serializing_if = "leer")]
    pub verbraucht: Vec<Verbrauch>,
    #[serde(default, skip_serializing_if = "leer")]
    pub seiten: Vec<Seite>,
    /// Die Ordner des Charakters (0.6.5).
    #[serde(default, skip_serializing_if = "leer")]
    pub mappen: Vec<Mappe>,
    /// Alle Lebens- und Manawürfe der Erstellung (0.6.5).
    #[serde(default, skip_serializing_if = "leer")]
    pub wurfbuch: Vec<Wurfnotiz>,
    /// Resistenzen, Immunitäten und Schwächen (0.6.6).
    #[serde(default, skip_serializing_if = "leer")]
    pub schutz: Vec<Schutz>,
    /// Von Hand Gegebenes, eigene Fähigkeiten und Schutz, die seit „Auf Null“ warten (0.6.19).
    #[serde(default, skip_serializing_if = "leer")]
    pub ausgeschaltet: Vec<Ausgeschaltet>,
    /// Was nach dem Einlesen eines alten Bogens noch zu klären ist (0.6.6).
    #[serde(default, skip_serializing_if = "leer")]
    pub pruefliste: Vec<Pruefpunkt>,
    /// Die eigene Anordnung (0.6.7).
    #[serde(default, skip_serializing_if = "leer")]
    pub bausteine: Vec<Baustein>,
    /// `eigen`, wenn die Bausteine so stehen sollen wie in `bausteine`.
    #[serde(default, skip_serializing_if = "leer")]
    pub anordnung: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub begleiter: Vec<Begleiter>,
    #[serde(default, skip_serializing_if = "leer")]
    pub formeln: Vec<Formel>,
    #[serde(default, skip_serializing_if = "leer")]
    pub kampagnenwerte: Vec<Kampagnenwert>,
    /// Veröffentlichte Beiträge des Besitzers, je mit ihrer Kampagne (0.6.9).
    /// Entwürfe stehen nie hier, denn alles hier reist zur Spielleitung.
    #[serde(default, skip_serializing_if = "leer")]
    pub blog: Vec<Beitrag>,
    /// Einträge des Besitzers in Büchern seiner Kampagnen (0.6.12).
    #[serde(default, skip_serializing_if = "leer")]
    pub bucheintraege: Vec<Bucheintrag>,
    /// Was der Besitzer auf Blätter seiner Kampagnen zeichnet (0.6.17).
    #[serde(default, skip_serializing_if = "leer")]
    pub blattnotizen: Vec<Blattnotiz>,
    /// Was der Besitzer in seinen Kampagnen unterschrieben hat (0.6.14).
    #[serde(default, skip_serializing_if = "leer")]
    pub abgaben: Vec<Abgabe>,
    /// Was er selbst zum Unterschreiben eingebracht hat (0.6.14).
    #[serde(default, skip_serializing_if = "leer")]
    pub antraege: Vec<Antrag>,
    /// Eigene Einträge im Lebenslauf, etwa Kampagnen vor der App (0.6.26).
    #[serde(default, skip_serializing_if = "leer")]
    pub lebenslauf: Vec<Lebenseintrag>,
    /// PDFs des Besitzers (0.6.26).
    #[serde(default, skip_serializing_if = "leer")]
    pub anhaenge: Vec<Anhang>,
    /// Einträge der Regeln, die sonst niemand wählen kann und die die
    /// Spielleitung diesem Charakter gegeben hat (0.6.4). Geht nie zum Spieler.
    #[serde(default, skip_serializing_if = "leer")]
    pub freigaben: Vec<Freigabe>,
    /// Kennungen der Seiten, die die Spielleitung hineingelegt hat (0.6.5).
    /// Ein Spieler kann sie nur lesen. Geht nie zu ihm.
    #[serde(default, skip_serializing_if = "leer")]
    pub leitung: Vec<Freigabe>,
    #[serde(default, skip_serializing_if = "leer")]
    pub ersetzt: Vec<Ersetzt>,
    #[serde(default, skip_serializing_if = "leer")]
    pub buch: BTreeMap<String, Vermerk>,
    #[serde(flatten)]
    pub weitere: Weitere,
}

/// Was sich mit Buch und Zeilen vereinen lässt: ein Bogen oder das Regelwerk.
pub(crate) trait Vereinbar: Serialize + DeserializeOwned + Clone {
    const FORMAT: u32;
    const DATEI: &'static str;
    /// `formatversion`, Kennung, Buch und ersetzte Zeilen.
    fn teile(&self) -> (u32, &str, &BTreeMap<String, Vermerk>, &Vec<Ersetzt>);
    fn verwaltung(&mut self) -> (&mut BTreeMap<String, Vermerk>, &mut Vec<Ersetzt>);

    /// Liest den Inhalt einer Datei.
    fn aus_bytes(bytes: &[u8], pfad: &Path) -> Ergebnis<Self> {
        #[derive(Deserialize)]
        struct Kopf {
            formatversion: u32,
        }
        // Nur die Stelle: Der Text des Fehlers zitiert sonst den Inhalt.
        let unlesbar = |e: serde_json::Error| Fehler::EinstellungUnlesbar { pfad: pfad.to_path_buf(), grund: format!("Zeile {}, Spalte {}", e.line(), e.column()) };
        let Kopf { formatversion } = serde_json::from_slice(bytes).map_err(unlesbar)?;
        if formatversion > Self::FORMAT {
            return Err(Fehler::FormatZuNeu { gefunden: formatversion, bekannt: Self::FORMAT });
        }
        let mut neu: Self = serde_json::from_slice(bytes).map_err(unlesbar)?;
        neu.nach_dem_lesen();
        Ok(neu)
    }

    /// Bringt eine Datei einer älteren App auf die heutige Form. Aus demselben
    /// Inhalt muss auf jedem Gerät dasselbe werden.
    fn nach_dem_lesen(&mut self) {}

    fn text(&self) -> String {
        serde_json::to_string_pretty(self).expect("immer schreibbar")
    }
}

/// Eine Angabe im Profil eines Spielers, etwa `zitat`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Profilangabe {
    #[serde(default)]
    pub id: String,
    #[serde(default, skip_serializing_if = "leer")]
    pub wert: String,
    #[serde(flatten)]
    pub weitere: Weitere,
}

impl Vereinbar for Bogen {
    const FORMAT: u32 = BOGENFORMAT;
    const DATEI: &'static str = DATEI;
    fn teile(&self) -> (u32, &str, &BTreeMap<String, Vermerk>, &Vec<Ersetzt>) {
        (self.formatversion, self.id.als_str(), &self.buch, &self.ersetzt)
    }
    fn verwaltung(&mut self) -> (&mut BTreeMap<String, Vermerk>, &mut Vec<Ersetzt>) {
        (&mut self.buch, &mut self.ersetzt)
    }
}

impl Bogen {
    /// Wie viele Münzen einer Art er hat, verteilte Beute mitgezählt.
    pub fn muenzen(&self, art: &str) -> Bruch {
        let id = format!("geld:{art}");
        let zeile = self.vorraete.iter().find(|v| v.id == id).and_then(|v| v.aktuell).unwrap_or(Bruch::NULL);
        zeile + self.erbeutet(art)
    }

    pub fn erbeutet(&self, art: &str) -> Bruch {
        self.beute.iter().filter_map(|b| b.geld.get(art)).fold(Bruch::NULL, |a, n| Bruch::neu(*n, 1).and_then(|n| a.plus(n)).unwrap_or(a))
    }

    /// Setzt, wie viele es danach sind.
    pub fn setze_muenzen(&mut self, art: &str, zahl: Bruch) {
        let id = format!("geld:{art}");
        let aktuell = Some(zahl - self.erbeutet(art));
        match self.vorraete.iter_mut().find(|v| v.id == id) {
            Some(v) => v.aktuell = aktuell,
            None => self.vorraete.push(Vorrat { id, aktuell, ..Default::default() }),
        }
    }

    /// Zählt die Beute zum Geldbeutel und vergisst, woher sie kam. Nur für
    /// Fassungen, die niemand mehr ändert, etwa die für einen Besucher.
    pub fn ohne_beutebuch(&mut self) {
        let arten: BTreeSet<String> = self.beute.iter().flat_map(|b| b.geld.keys().cloned()).collect();
        let stand: Vec<_> = arten.into_iter().map(|a| (self.muenzen(&a), a)).collect();
        self.beute.clear();
        for (zahl, art) in stand {
            self.setze_muenzen(&art, zahl);
        }
    }

    pub fn neu(name: &str) -> Self {
        let kopf = serde_json::json!({ "formatversion": BOGENFORMAT, "id": Kennung::neu(), "name": name, "art": "charakter" });
        serde_json::from_value(kopf).expect("ein leerer Bogen ist lesbar")
    }

    /// Liest den Inhalt einer Bogendatei.
    pub fn lies(bytes: &[u8], pfad: &Path) -> Ergebnis<Self> {
        Self::aus_bytes(bytes, pfad)
    }

    pub fn als_text(&self) -> String {
        self.text()
    }

    /// Wann zuletzt etwas geändert wurde, Millisekunden seit 1970.
    pub fn geaendert(&self) -> i64 {
        self.buch.values().map(|v| v.am).max().unwrap_or(0)
    }
}

// ---------- Stellen eines Bogens ----------
//
// Eine Stelle ist ein einzelnes Feld oder eine Zeile ohne ihre inneren
// Listen: `name`, `regeln/satz`, `seiten/=abc`, `seiten/=abc/stufen/=def`.
// Die Reihenfolge einer Liste ist eine eigene Stelle, `seiten/#`.

pub(crate) type Stellen = BTreeMap<String, Value>;

/// Gehört zur Verwaltung der Datei und wird nicht wie ein Feld vereint.
const VERWALTUNG: [&str; 4] = ["formatversion", "id", "buch", "ersetzt"];

fn sicher(teil: &str) -> String {
    teil.replace('%', "%25").replace('/', "%2F").replace('=', "%3D").replace('#', "%23")
}

fn urspruenglich(teil: &str) -> String {
    teil.replace("%23", "#").replace("%3D", "=").replace("%2F", "/").replace("%25", "%")
}

/// Zu welchem Eintrag eines Buchs eine Stelle gehört und welche Angabe sie
/// meint; ohne Angabe ist es der Eintrag selbst mit seinem Titel (0.6.28).
pub fn buchstelle(ort: &str) -> Option<(String, Option<String>)> {
    let mut teile = ort.strip_prefix("bucheintraege/=")?.split('/');
    let eintrag = urspruenglich(teile.next()?);
    match (teile.next(), teile.next(), teile.next()) {
        (None, ..) => Some((eintrag, None)),
        (Some("felder"), Some(f), None) => Some((eintrag, Some(urspruenglich(f.strip_prefix('=')?)))),
        _ => None,
    }
}

/// Die Stelle dazu, Gegenstück zu [`buchstelle`].
pub fn als_buchstelle(eintrag: &str, feld: Option<&str>) -> String {
    let e = format!("bucheintraege/={}", sicher(eintrag));
    feld.map_or(e.clone(), |f| format!("{e}/felder/={}", sicher(f)))
}

fn zeilen(wert: &Value) -> Option<Vec<(&str, &Map<String, Value>)>> {
    let liste = wert.as_array().filter(|l| !l.is_empty())?;
    liste.iter().map(|z| Some((z.get("id")?.as_str()?, z.as_object()?))).collect()
}

fn sammle_liste(ort: &str, liste: &[(&str, &Map<String, Value>)], aus: &mut Stellen) {
    aus.insert(format!("{ort}/#"), liste.iter().map(|(id, _)| Value::from(*id)).collect());
    for (id, zeile) in liste {
        let hier = format!("{ort}/={}", sicher(id));
        let mut schlicht = Map::new();
        for (k, w) in *zeile {
            match zeilen(w) {
                Some(l) => sammle_liste(&format!("{hier}/{}", sicher(k)), &l, aus),
                None => drop(schlicht.insert(k.clone(), w.clone())),
            }
        }
        aus.insert(hier, Value::Object(schlicht));
    }
}

fn sammle_felder(vor: &str, felder: &Map<String, Value>, aus: &mut Stellen) {
    for (k, w) in felder {
        if vor.is_empty() && VERWALTUNG.contains(&k.as_str()) {
            continue;
        }
        let ort = format!("{vor}{}", sicher(k));
        match (zeilen(w), w) {
            (Some(l), _) => sammle_liste(&ort, &l, aus),
            (_, Value::Object(o)) if !o.is_empty() => sammle_felder(&format!("{ort}/"), o, aus),
            _ => drop(aus.insert(ort, w.clone())),
        }
    }
}

/// Zwei Zeilen mit derselben `id` wären eine Stelle, und eine ginge verloren.
/// Die zweite bekommt deshalb einen Zusatz, auf jedem Gerät denselben.
pub(crate) fn mache_eindeutig(wert: &mut Value) {
    match wert {
        Value::Object(o) => o.iter_mut().filter(|(k, _)| *k != "buch" && *k != "ersetzt").for_each(|(_, w)| mache_eindeutig(w)),
        Value::Array(l) => {
            let mut da: BTreeSet<String> = l.iter().filter_map(|z| z.get("id")?.as_str().map(String::from)).collect();
            let mut gesehen = BTreeSet::new();
            for z in l {
                if let Some(id) = z.get("id").and_then(Value::as_str).map(String::from) {
                    if !gesehen.insert(id.clone()) {
                        let frei = (2..).map(|n| format!("{id}-{n}")).find(|k| !da.contains(k)).expect("es gibt immer eine freie");
                        da.insert(frei.clone());
                        gesehen.insert(frei.clone());
                        z["id"] = frei.into();
                    }
                }
                mache_eindeutig(z);
            }
        }
        _ => {}
    }
}

/// Gibt jeder Zeile ohne `id` eine. Ohne sie wäre die ganze Liste ein
/// einziges Feld, und zwei Geräte überschrieben sie einander.
pub(crate) fn gib_kennungen(wert: &mut Value) {
    match wert {
        Value::Object(o) => {
            for (k, w) in o.iter_mut().filter(|(k, _)| !VERWALTUNG.contains(&k.as_str())) {
                if ZEILENLISTEN.contains(&k.as_str()) {
                    for z in w.as_array_mut().into_iter().flatten().filter_map(Value::as_object_mut) {
                        if !z.get("id").is_some_and(|id| id.as_str().is_some_and(|i| !i.is_empty())) {
                            z.insert("id".into(), Kennung::neu().als_str().into());
                        }
                    }
                }
                gib_kennungen(w);
            }
        }
        Value::Array(l) => l.iter_mut().for_each(gib_kennungen),
        _ => {}
    }
}

pub(crate) fn zerlege<T: Vereinbar>(b: &T) -> Stellen {
    let mut aus = Stellen::new();
    if let Value::Object(o) = als_wert(b) {
        sammle_felder("", &o, &mut aus);
    }
    aus
}

fn als_wert<T: Vereinbar>(b: &T) -> Value {
    let mut w = serde_json::to_value(b).expect("immer schreibbar");
    mache_eindeutig(&mut w);
    w
}

/// Der Platz, an dem eine Liste oder ein Feld steht. Legt an, was fehlt.
fn platz<'a>(wurzel: &'a mut Value, teile: &[&str]) -> &'a mut Value {
    teile.iter().fold(wurzel, |hier, teil| match teil.strip_prefix('=') {
        Some(id) => {
            if !hier.is_array() {
                *hier = Value::Array(Vec::new());
            }
            let (liste, id) = (hier.as_array_mut().expect("eben angelegt"), urspruenglich(id));
            let i = liste.iter().position(|z| z["id"] == id.as_str()).unwrap_or_else(|| {
                liste.push(serde_json::json!({ "id": id }));
                liste.len() - 1
            });
            &mut liste[i]
        }
        None => {
            if !hier.is_object() {
                *hier = Value::Object(Map::new());
            }
            hier.as_object_mut().expect("eben angelegt").entry(urspruenglich(teil)).or_insert(Value::Null)
        }
    })
}

pub(crate) fn setze_zusammen(stellen: &Stellen) -> Value {
    let mut wurzel = Value::Object(Map::new());
    let ist_folge = |ort: &str| ort.ends_with("/#");
    // Was außen steht, kommt im Alphabet zuerst: Eine Zeile vor ihren inneren Listen.
    for (ort, wert) in stellen.iter().filter(|(o, _)| !ist_folge(o)) {
        let teile: Vec<&str> = ort.split('/').collect();
        let hier = platz(&mut wurzel, &teile);
        if hier.is_null() {
            *hier = wert.clone();
        } else if let (Value::Object(da), Value::Object(neu)) = (hier, wert) {
            da.extend(neu.clone());
        }
    }
    for (ort, folge) in stellen.iter().filter(|(o, _)| ist_folge(o)) {
        let teile: Vec<&str> = ort.trim_end_matches("/#").split('/').collect();
        if let (Value::Array(liste), Some(folge)) = (platz(&mut wurzel, &teile), folge.as_array()) {
            liste.sort_by_key(|z| folge.iter().position(|f| *f == z["id"]).unwrap_or(usize::MAX));
        }
    }
    wurzel
}

// ---------- Verdecktes ----------

pub(crate) fn ist_verdeckt(w: &Value) -> bool {
    w.get("verdeckt") == Some(&Value::Bool(true))
}

pub(crate) fn liegt_in(ort: &str, orte: &BTreeSet<String>) -> bool {
    orte.contains(ort) || ort.match_indices('/').any(|(i, _)| orte.contains(&ort[..i]))
}

/// Die Stellen, die nur die Spielleitung sehen darf. Alles darunter auch.
/// Dazu gehört, was an einer verdeckten Fähigkeit verbraucht ist, und die
/// Folge einer Liste, in der sonst nichts steht.
pub(crate) fn geheime(s: &Stellen) -> BTreeSet<String> {
    let mut aus: BTreeSet<String> = s
        .iter()
        .filter_map(|(ort, w)| match ort.strip_suffix("/verdeckt") {
            Some(vor) if *w == Value::Bool(true) => Some(vor.to_string()),
            _ => ist_verdeckt(w).then(|| ort.clone()),
        })
        .collect();
    if aus.is_empty() {
        return aus;
    }
    let kennungen = verdeckte_kennungen(s, &aus);
    let verbraucht: Vec<String> = s.iter().filter(|(ort, w)| (ort.starts_with("verbraucht/=") || ort.starts_with("bausteine/=")) && gehoert_zu(w, &kennungen)).map(|(ort, _)| ort.clone()).collect();
    aus.extend(verbraucht);
    let folgen: Vec<String> = s
        .keys()
        .filter_map(|ort| ort.strip_suffix("/#").map(|liste| (ort, format!("{liste}/="))))
        .filter(|(ort, vor)| !liegt_in(ort, &aus) && s.range(vor.clone()..).take_while(|(o, _)| o.starts_with(vor)).filter(|(o, _)| !o[vor.len()..].contains('/')).all(|(o, _)| liegt_in(o, &aus)))
        .map(|(ort, _)| ort.clone())
        .collect();
    aus.extend(folgen);
    aus
}

/// Die `id` jeder verdeckten Zeile.
pub(crate) fn verdeckte_kennungen(s: &Stellen, geheim: &BTreeSet<String>) -> BTreeSet<String> {
    s.iter().filter(|(ort, _)| liegt_in(ort, geheim)).filter_map(|(_, w)| w.get("id")?.as_str().map(String::from)).collect()
}

/// Ob ein Eintrag aus `verbraucht` oder `bausteine` eine dieser Zeilen meint.
fn gehoert_zu(w: &Value, kennungen: &BTreeSet<String>) -> bool {
    let feld = |f: &str| w.get(f).and_then(Value::as_str).unwrap_or_default();
    let id = feld("id");
    kennungen.contains(feld("faehigkeit")) || kennungen.contains(id.split('@').next().unwrap_or_default()) || id.strip_prefix("seite:").is_some_and(|s| kennungen.contains(s))
}

// ---------- Vermerken und Vereinen ----------

fn folge_von(w: Option<&Value>) -> Vec<&str> {
    w.and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).collect()).unwrap_or_default()
}

/// Ob sich nur geändert hat, was in der Liste steht, nicht die Folge selbst.
fn gleiche_folge(a: Option<&Value>, b: Option<&Value>) -> bool {
    let (a, b) = (folge_von(a), folge_von(b));
    a.iter().filter(|x| b.contains(x)).eq(b.iter().filter(|x| a.contains(x)))
}

/// Trägt ins Buch ein, was sich von `alt` auf `neu` geändert hat.
pub(crate) fn vermerke<T: Vereinbar>(alt: Option<&T>, neu: &mut T, s: Schreiber, jetzt: i64) {
    let (vorher, nachher) = (alt.map(zerlege).unwrap_or_default(), zerlege(neu));
    let mut buch = alt.map(|a| a.teile().2.clone()).unwrap_or_default();
    let (geheim_vorher, geheim) = (geheime(&vorher), geheime(&nachher));
    for ort in vorher.keys().chain(nachher.keys()).collect::<BTreeSet<_>>() {
        let (a, n) = (vorher.get(ort), nachher.get(ort));
        let (war_zu, ist_zu) = (a.is_some() && liegt_in(ort, &geheim_vorher), n.is_some() && liegt_in(ort, &geheim));
        // Verdeckt oder zeigt jemand eine Zeile, gilt das als Änderung an allem darin.
        let gleich = a == n || ort.ends_with("/#") && a.is_some() && n.is_some() && gleiche_folge(a, n);
        if gleich && (war_zu == ist_zu || a.is_none() || n.is_none()) {
            continue;
        }
        let v = buch.entry(ort.clone()).or_default();
        v.nie = if n.is_some() { ist_zu } else { war_zu } && (v.nie || v.am == 0 && a.is_none());
        if !v.geraet.is_empty() {
            v.kennt.insert(v.geraet.clone(), v.am);
        }
        // Geht die Uhr nach, ist die neue Fassung trotzdem die neuere.
        v.am = jetzt.max(v.am + 1).max(v.kennt.values().max().map_or(0, |m| m + 1));
        v.geraet = s.geraet.to_string();
        v.kennt.remove(s.geraet);
        v.weg = n.is_none();
        v.von = s.wer.to_string();
    }
    let mut ersetzt = alt.map(|a| a.teile().3.clone()).unwrap_or_default();
    let (neues_buch, neue_ersetzt) = neu.verwaltung();
    *neues_buch = buch;
    // Von den ersetzten Zeilen lässt sich nur eines ändern: dass sie erledigt sind.
    let erledigt: BTreeMap<&str, i64> = neue_ersetzt.iter().filter(|e| e.erledigt > 0).map(|e| (e.id.as_str(), e.erledigt)).collect();
    for e in &mut ersetzt {
        if let Some(wann) = erledigt.get(e.id.as_str()) {
            (e.erledigt, e.wert) = (*wann, Value::Null);
        }
    }
    *neue_ersetzt = ersetzt;
}

/// Kannte die eine Fassung die andere, oder ist es dieselbe?
pub(crate) fn kannte(eine: &Vermerk, andere: &Vermerk) -> bool {
    let bis = if eine.geraet == andere.geraet { eine.am } else { 0 };
    andere.geraet.is_empty() || bis.max(eine.kennt.get(&andere.geraet).copied().unwrap_or(0)) >= andere.am
}

/// Die Fassung `v`, die ab jetzt auch alles kennt, was `andere` kannte.
pub(crate) fn mit_vorgaengern(mut v: Vermerk, andere: &Vermerk) -> Vermerk {
    for (g, am) in andere.kennt.iter().map(|(g, am)| (g, *am)).chain([(&andere.geraet, andere.am)]) {
        if !g.is_empty() && !(*g == v.geraet && am <= v.am) {
            let bis = v.kennt.entry(g.clone()).or_default();
            *bis = am.max(*bis);
        }
    }
    v
}

/// Zwei Folgen zu einer: die führende, und was ihr fehlt, hinter seinem Vorgänger.
fn vereine_folgen(fuehrend: &[&str], andere: &[&str], da: &BTreeSet<String>) -> Vec<String> {
    let lebt = |l: &[&str]| l.iter().filter(|x| da.contains(**x)).map(|x| x.to_string()).collect::<Vec<_>>();
    let (mut aus, dort) = (lebt(fuehrend), lebt(andere));
    for (i, x) in dort.iter().enumerate() {
        if !aus.contains(x) {
            let stelle = i.checked_sub(1).and_then(|v| aus.iter().position(|y| *y == dort[v])).map_or(0, |p| p + 1);
            aus.insert(stelle, x.clone());
        }
    }
    let rest: Vec<String> = da.iter().filter(|x| !aus.contains(x)).cloned().collect();
    aus.extend(rest);
    aus
}

/// Was sich dauernd ändert, hebt niemand auf.
fn ist_zaehler(ort: &str) -> bool {
    ort.ends_with("/#") || ort.starts_with("vorraete/") || ort.starts_with("verbraucht/")
}

/// Vereint zwei Fassungen desselben Bogens. Das Ergebnis hängt nicht davon
/// ab, welche zuerst genannt ist, und ein zweites Mal ändert es nichts.
pub(crate) fn vereine<T: Vereinbar>(a: &T, b: &T) -> Ergebnis<T> {
    let ((format_a, id, buch_a, ersetzt_a), (format_b, _, buch_b, ersetzt_b)) = (a.teile(), b.teile());
    if let Some(gefunden) = [format_a, format_b].into_iter().find(|f| *f > T::FORMAT) {
        return Err(Fehler::FormatZuNeu { gefunden, bekannt: T::FORMAT });
    }
    let (sa, sb) = (zerlege(a), zerlege(b));
    let (geheim_a, geheim_b) = (geheime(&sa), geheime(&sb));
    let (mut stellen, mut buch) = (Stellen::new(), BTreeMap::<String, Vermerk>::new());
    let mut ersetzt: BTreeMap<String, Ersetzt> = BTreeMap::new();
    for e in ersetzt_a.iter().chain(ersetzt_b) {
        // Einmal erledigt, bleibt erledigt.
        let da = ersetzt.entry(e.id.clone()).or_insert_with(|| e.clone());
        let geheim = da.geheim || e.geheim;
        if e.erledigt > da.erledigt {
            *da = e.clone();
        }
        da.geheim = geheim;
    }
    let keiner = Vermerk::default();
    let orte: BTreeSet<&String> = sa.keys().chain(sb.keys()).chain(buch_a.keys()).chain(buch_b.keys()).collect();
    for ort in orte.iter().filter(|o| !o.ends_with("/#")) {
        let (x, y) = ((sa.get(*ort), buch_a.get(*ort).unwrap_or(&keiner)), (sb.get(*ort), buch_b.get(*ort).unwrap_or(&keiner)));
        let rang = |s: &(Option<&Value>, &Vermerk)| (s.1.am, s.0.map(Value::to_string), s.1.von.clone());
        let x_gilt = match (kannte(x.1, y.1), kannte(y.1, x.1)) {
            (true, false) => true,
            (false, true) => false,
            _ => rang(&x) >= rang(&y),
        };
        // Keine der beiden ist sicher die spätere.
        let offen = kannte(x.1, y.1) == kannte(y.1, x.1);
        let (mut neuere, mut aeltere) = if x_gilt { (x, y) } else { (y, x) };
        if neuere.0 != aeltere.0 && !kannte(neuere.1, aeltere.1) && !ist_zaehler(ort) {
            match (neuere.0, aeltere.0) {
                // Hier gelöscht, dort zugleich geändert: Die Zeile bleibt.
                (None, Some(_)) => (neuere, aeltere) = (aeltere, neuere),
                (Some(_), Some(alt)) => {
                    let id = format!("{ort}@{}:{}", aeltere.1.geraet, aeltere.1.am);
                    let geheim = liegt_in(ort, &geheim_a) || liegt_in(ort, &geheim_b);
                    ersetzt.entry(id.clone()).or_insert(Ersetzt { id, ort: ort.to_string(), wert: alt.clone(), am: aeltere.1.am, von: aeltere.1.von.clone(), ..Default::default() }).geheim |= geheim;
                }
                _ => {}
            }
        }
        if let Some(w) = neuere.0 {
            let mut w = w.clone();
            // Hat eine Seite gerade verdeckt, bleibt es verdeckt.
            if offen && let Some(o) = w.as_object_mut().filter(|_| aeltere.0.is_some_and(ist_verdeckt)) {
                o.insert("verdeckt".into(), true.into());
            } else if offen && ort.ends_with("/verdeckt") && aeltere.0 == Some(&Value::Bool(true)) {
                w = true.into();
            }
            stellen.insert(ort.to_string(), w);
        }
        let nie = if offen { neuere.1.nie && aeltere.1.nie } else { neuere.1.nie };
        let v = Vermerk { nie, ..mit_vorgaengern(neuere.1.clone(), aeltere.1) };
        if v != keiner {
            buch.insert(ort.to_string(), Vermerk { weg: neuere.0.is_none(), ..v });
        }
    }
    // Ein Eintrag in einem Buch, hier gelöscht und dort zugleich geändert,
    // bleibt ganz: nicht nur die geänderte Angabe, auch Tag und Text (0.6.28).
    let eintrag_von = |ort: &str| ort.strip_prefix("bucheintraege/=").map(|r| format!("bucheintraege/={}", r.split('/').next().unwrap_or_default()));
    for eintrag in stellen.keys().filter_map(|o| eintrag_von(o)).collect::<BTreeSet<_>>() {
        let (voll, buch_voll) = match (sa.contains_key(&eintrag), sb.contains_key(&eintrag)) {
            (true, false) => (&sa, buch_a),
            (false, true) => (&sb, buch_b),
            _ => continue,
        };
        let innen = format!("{eintrag}/");
        for (ort, w) in voll.range(innen.clone()..).take_while(|(o, _)| o.starts_with(&innen)).filter(|(o, _)| !o.ends_with("/#")) {
            if !stellen.contains_key(ort) {
                stellen.insert(ort.clone(), w.clone());
                let geloescht = buch.get(ort).cloned().unwrap_or_default();
                buch.insert(ort.clone(), Vermerk { weg: false, ..mit_vorgaengern(buch_voll.get(ort).cloned().unwrap_or_default(), &geloescht) });
            }
        }
    }
    // Lebt eine innere Zeile weiter, braucht sie ihre äußere.
    for ort in stellen.keys().cloned().collect::<Vec<_>>() {
        for (i, _) in ort.match_indices('/') {
            let aussen = &ort[..i];
            if aussen.rsplit('/').next().is_some_and(|t| t.starts_with('=')) && !stellen.contains_key(aussen) {
                let seite = |s: &Stellen, buch: &BTreeMap<String, Vermerk>| s.get(aussen).map(|w| (w.clone(), buch.get(aussen).cloned().unwrap_or_default()));
                if let Some((w, v)) = [seite(&sa, buch_a), seite(&sb, buch_b)].into_iter().flatten().max_by_key(|(w, v)| (v.am, w.to_string())) {
                    stellen.insert(aussen.to_string(), w);
                    // Mit ihrem eigenen Vermerk, nicht dem der Löschung: Sonst
                    // schlüge der alte Inhalt eine neuere Änderung.
                    let geloescht = buch.get(aussen).cloned().unwrap_or_default();
                    buch.insert(aussen.to_string(), Vermerk { weg: false, ..mit_vorgaengern(v, &geloescht) });
                }
            }
        }
    }
    for ort in orte.iter().filter(|o| o.ends_with("/#")) {
        let vor = format!("{}/=", ort.trim_end_matches("/#"));
        let da: BTreeSet<String> = stellen.keys().filter_map(|o| o.strip_prefix(&vor)).filter(|r| !r.contains('/')).map(urspruenglich).collect();
        let (va, vb) = (buch_a.get(*ort).unwrap_or(&keiner), buch_b.get(*ort).unwrap_or(&keiner));
        let (fa, fb) = (folge_von(sa.get(*ort)), folge_von(sb.get(*ort)));
        // Bei gleicher Zeit führt die vollständigere Folge.
        let rang = |f: &[&str], v: &Vermerk| (v.am, f.iter().filter(|x| da.contains(**x)).count(), f.join("\n"), v.von.clone());
        let a_fuehrt = rang(&fa, va) >= rang(&fb, vb);
        let ((f, v), (g, w)) = if a_fuehrt { ((&fa, va), (&fb, vb)) } else { ((&fb, vb), (&fa, va)) };
        let folge = vereine_folgen(f, g, &da);
        let nie = if kannte(v, w) == kannte(w, v) { v.nie && w.nie } else if kannte(v, w) { v.nie } else { w.nie };
        let v = Vermerk { weg: folge.is_empty(), nie, ..mit_vorgaengern(v.clone(), w) };
        if v.am > 0 {
            buch.insert(ort.to_string(), v);
        }
        if !folge.is_empty() {
            stellen.insert(ort.to_string(), folge.into());
        }
    }
    if buch.values().any(|v| v.nie) {
        let geheim = geheime(&stellen);
        buch.iter_mut().filter(|(ort, _)| stellen.contains_key(*ort) && !liegt_in(ort, &geheim)).for_each(|(_, v)| v.nie = false);
    }
    let mut wert = setze_zusammen(&stellen);
    wert["formatversion"] = T::FORMAT.into();
    wert["id"] = id.into();
    let mut aus: T = serde_json::from_value(wert).map_err(|_| Fehler::EinstellungUnlesbar { pfad: PathBuf::from(T::DATEI), grund: "Die zwei Fassungen passen nicht zusammen.".into() })?;
    let mut alte: Vec<Ersetzt> = ersetzt.into_values().collect();
    alte.sort_by(|x, y| (x.erledigt > 0).cmp(&(y.erledigt > 0)).then(y.am.cmp(&x.am)).then_with(|| x.id.cmp(&y.id)));
    let offen = alte.iter().filter(|e| e.erledigt == 0).count();
    alte.drain(offen.min(HOECHSTENS_ERSETZT)..offen);
    alte.truncate(offen.min(HOECHSTENS_ERSETZT) + HOECHSTENS_ERLEDIGT);
    let (neues_buch, neue_ersetzt) = aus.verwaltung();
    (*neue_ersetzt, *neues_buch) = (alte, buch);
    Ok(aus)
}

// ---------- Ablage ----------

/// Der Platz aller Bögen in einem Datenordner.
#[derive(Debug, Clone)]
pub struct Bogenordner {
    pub(crate) daten: Datenordner,
}

/// Ein Bogen, wie ihn eine Liste zeigt.
#[derive(Debug)]
pub struct Gefunden {
    pub kennung: Kennung,
    pub ergebnis: Ergebnis<Bogen>,
}

impl Bogenordner {
    pub fn neu(daten: &Datenordner) -> Ergebnis<Self> {
        if daten.wurzel.join(ORDNER).join(ARBEITSBEREICH_DATEI).exists() {
            return Err(Fehler::NameReserviert(ORDNER.into()));
        }
        Ok(Self { daten: daten.clone() })
    }

    pub fn daten(&self) -> &Datenordner {
        &self.daten
    }

    pub fn pfad(&self, id: &Kennung) -> PathBuf {
        self.daten.wurzel.join(ORDNER).join(id.als_str()).join(DATEI)
    }

    pub fn lies(&self, id: &Kennung) -> Ergebnis<Bogen> {
        let pfad = self.pfad(id);
        Bogen::lies(&ablage::lies_bytes(&pfad)?, &pfad)
    }

    /// Alle Bögen. Einer, der sich nicht lesen lässt, hält die anderen nicht auf.
    pub fn alle(&self) -> Vec<Gefunden> {
        let mut aus: Vec<Gefunden> = std::fs::read_dir(self.daten.wurzel.join(ORDNER))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| Kennung::parse(&e.file_name().to_string_lossy()).ok())
            .filter(|k| self.pfad(k).is_file())
            .map(|kennung| Gefunden { ergebnis: self.lies(&kennung), kennung })
            .collect();
        aus.sort_by(|a, b| a.kennung.cmp(&b.kennung));
        aus
    }

    /// Speichert `neu`, das aus `gelesen` entstand. Hat inzwischen ein
    /// anderes Fenster oder ein Abgleich die Datei geändert, bleibt beides.
    /// Liefert den Bogen, wie er jetzt daliegt; er ist das `gelesen` für das
    /// nächste Mal. Wer das hier ruft, hält die Schreibsperre der App.
    pub fn speichere(&self, gelesen: Option<&Bogen>, neu: &Bogen, s: Schreiber) -> Ergebnis<Bogen> {
        self.speichere_um(gelesen, neu, s, Timestamp::now().as_millisecond())
    }

    pub(crate) fn speichere_um(&self, gelesen: Option<&Bogen>, neu: &Bogen, s: Schreiber, jetzt: i64) -> Ergebnis<Bogen> {
        let mut wert = serde_json::to_value(neu).expect("immer schreibbar");
        gib_kennungen(&mut wert);
        mache_eindeutig(&mut wert);
        let mut neu: Bogen = serde_json::from_value(wert).expect("eben geschrieben");
        let pfad = self.pfad(&neu.id);
        // Aus einer neueren App oder unlesbar: Dann bleibt die Datei, wie sie ist.
        let da = if pfad.is_file() { Some(self.lies(&neu.id)?) } else { None };
        // Hat dieses Gerät inzwischen selbst gespeichert, etwa aus einem
        // zweiten Fenster, zählt das hier wie ein eigenes Gerät.
        let leer = Vermerk::default();
        let selbst = da.iter().flat_map(|d| &d.buch).any(|(ort, v)| v.geraet == s.geraet && !kannte(gelesen.and_then(|g| g.buch.get(ort)).unwrap_or(&leer), v));
        let zweites = format!("{}~{}", s.geraet, Kennung::neu().als_str());
        vermerke(gelesen, &mut neu, Schreiber { geraet: if selbst { &zweites } else { s.geraet }, ..s }, jetzt);
        if let Some(da) = &da {
            neu = vereine(da, &neu)?;
        }
        self.schreibe(&pfad, &neu)?;
        // Der Bogen liegt schon da: Ein Fehler hier darf nicht so aussehen, als fehlte er.
        let _ = self.vermerke_verlauf(da.as_ref(), &neu, s, jetzt);
        Ok(neu)
    }

    /// Verschlüsselt selbst: Fehlt nach dem Sperren der Schlüssel, wird
    /// nichts geschrieben, auch nicht offen.
    pub(crate) fn schreibe(&self, pfad: &Path, bogen: &Bogen) -> Ergebnis<()> {
        schreibe_verschluesselt(&self.daten, pfad, &bogen.als_text())
    }
}

/// Wie [`Bogenordner::schreibe`], für jeden Text im Datenordner.
pub(crate) fn schreibe_verschluesselt(daten: &Datenordner, pfad: &Path, text: &str) -> Ergebnis<()> {
    match krypto::schreibschluessel(pfad) {
        Some((id, schluessel)) => ablage::schreibe_atomar(pfad, &krypto::verschluessle(&schluessel, id, text.as_bytes())),
        None if daten.schutzstand()?.verschluesselung => Err(Fehler::Gesperrt),
        None => ablage::schreibe_atomar(pfad, text.as_bytes()),
    }
}

/// Ist das, ab dem Datenordner, die Datei eines Charakterbogens?
pub(crate) fn ist_bogen(rel: &str) -> bool {
    matches!(rel.split('/').collect::<Vec<_>>()[..], [ORDNER, id, DATEI] if Kennung::parse(id).is_ok())
}

/// Was aus zwei Fassungen einer Datei wurde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Vereint {
    Ja,
    /// Eine lässt sich nicht lesen. Hier hat sich nichts geändert.
    Nein,
    /// Die hier stammt aus einer neueren App und muss bleiben.
    HierNeuer,
    /// Die andere stammt aus einer neueren App und muss gelten.
    DortNeuer,
}

/// Vereint die Fassung eines anderen Geräts in die Datei hier.
pub(crate) fn vereine_datei<T: Vereinbar>(daten: &Datenordner, pfad: &Path, fremd: &[u8]) -> Ergebnis<Vereint> {
    let format = |b: &Ergebnis<T>| match b {
        Err(Fehler::FormatZuNeu { gefunden, .. }) => *gefunden,
        _ => T::FORMAT,
    };
    let (hier, dort) = (ablage::lies_bytes(pfad).and_then(|b| T::aus_bytes(&b, pfad)), T::aus_bytes(fremd, pfad));
    if let Err(Fehler::Gesperrt) = hier {
        return Err(Fehler::Gesperrt);
    }
    match format(&hier).cmp(&format(&dort)) {
        std::cmp::Ordering::Greater => return Ok(Vereint::HierNeuer),
        std::cmp::Ordering::Less => return Ok(Vereint::DortNeuer),
        std::cmp::Ordering::Equal => {}
    }
    let (Ok(hier), Ok(dort)) = (hier, dort) else { return Ok(Vereint::Nein) };
    if hier.teile().1 != dort.teile().1 {
        return Ok(Vereint::Nein);
    }
    let neu = vereine(&hier, &dort)?;
    if neu.text() != hier.text() {
        schreibe_verschluesselt(daten, pfad, &neu.text())?;
    }
    Ok(Vereint::Ja)
}

#[cfg(test)]
#[path = "bogen_tests.rs"]
mod tests;
