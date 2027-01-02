//! Der Abgleich zwischen den Geräten der Spielleitung (Schritt 12f).
//!
//! Haupt-PC, Zweit-PC und Stick halten denselben Datenordner. Jede Datei,
//! die dazugehört, ist auf dem Server ein Teil: Name und Schlüssel ergeben
//! sich aus dem Inhalt und einem Geheimnis, das aus dem Hauptschlüssel der
//! Spielleitung entsteht. Jedes ihrer Geräte kommt also zu denselben Teilen,
//! und der Server kann keinen lesen. Welche Datei aus welchem Teil kommt,
//! steht im Bund der Geräte, mit dem Hauptschlüssel versiegelt.
//!
//! Abgeglichen wird gegen den letzten gemeinsamen Stand (`geraete/basis.json`):
//! Was nur hier geändert ist, geht hinauf; was nur dort geändert ist, kommt
//! herunter; Gelöschtes verschwindet auch auf der anderen Seite. Haben beide
//! Seiten dieselbe Datei verschieden geändert, gilt:
//!
//! - **Artikel:** Die Fassung dieses Geräts bleibt stehen, die andere wartet
//!   unter `geraete/konflikte.json`, bis die Spielleitung wählt. Keine geht
//!   verloren.
//! - **Alles andere** (Kalender, Stammbaum-Anordnung …): Die neuere gewinnt.
//!   Die ältere wandert nach `geraete/ersetzt/`, mit Hinweis (Linus, 21.12.).
//!   Artikel gehören über ihre Kennung zusammen, nicht über den Pfad: Wurde
//!   einer auf der einen Seite umbenannt oder verschoben und auf der anderen
//!   geändert, ist das ein Konflikt desselben Artikels ([`Artikelort`]).
//! - Gegen ein Löschen gewinnt immer die Änderung.
//! - **Spielerkonten** werden vereint: Kein Konto geht verloren, eine Sperre
//!   bleibt bestehen (siehe `konten::vereine_kontendatei`).
//! - Bis ein Konflikt gelöst ist, gilt für den Artikel die engere
//!   Sichtbarkeit beider Fassungen.
//! - Nach dem Zurückspielen einer Sicherung gilt bis zum nächsten gelungenen
//!   Abgleich immer die Fassung dieses Geräts ([`Basis::zurueckgespielt`]).
//! - Passt der Bund auf dem Server nicht zum letzten gemeinsamen Stand, weil
//!   der Server leer ist oder auf einem älteren Stand steht, gilt der
//!   gemeinsame Stand nicht mehr ([`Basis::passt_zu`]): Es wird vereint wie
//!   beim ersten Abgleich, und hier verschwindet nichts.
//! - Was die KI zu einem Arbeitsbereich ablegte, verschwindet nur mit ihm.
//!   Holt ein Gerät ihn aus dem Papierkorb, während ein anderes ihn endgültig
//!   löscht, bleiben auch seine Berichte.
//!
//! Geschrieben wird immer unter der Schreibsperre der App, je Datei einzeln
//! und nie, während etwas vom Server kommt ([`Wache`]). Wird gesperrt oder der
//! Datenordner gewechselt, hört der Abgleich vor der nächsten Datei auf.
//!
//! Nicht abgeglichen wird, was zum Gerät gehört: die Erkennungsdatei, die
//! Schutzdatei (jedes Gerät hat ihr eigenes Fach; ein neues bekommt sie über
//! den Kasten), Einstellungen und Lese-Ecke (die reisen über die persönliche
//! Cloud aus 12e), Speicherplätze, Sicherungen und Exporte.
//!
//! **Der Kasten** ist für ein neues Gerät: die Schutzdatei und der mit dem
//! Hauptschlüssel versiegelte Zugang zum Dienst. Der Dienst gibt ihn nur
//! gegen einen Prüfwert heraus: aus dem Passwort (Argon2) oder aus einem
//! Notfall-Code. Wer ihn hat, braucht trotzdem Passwort oder Notfall-Code,
//! um die Schutzdatei aufzuschließen.
//!
//! ```text
//! <Datenordner>/geraete/basis.json      letzter gemeinsamer Stand
//! <Datenordner>/geraete/index.json      Teil je Datei, solange sie sich nicht ändert
//! <Datenordner>/geraete/konflikte.json  Fassungen anderer Geräte, die warten
//! <Datenordner>/geraete/ersetzt/…       ältere Fassungen, die verloren haben
//! <Datenordner>/geraetekasten.json      Salz und Prüfwerte für den Kasten (reist mit)
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::archiv;
use crate::datenordner::{ARBEITSBEREICH_DATEI, Datenordner};
use crate::dienstzugang::Dienstzugang;
use crate::fehler::{Ergebnis, Fehler};
use crate::ki::ordner::{Kiordner, ist_verwaltung};
use crate::ki::{akte, bildangaben};
use crate::kennung::Kennung;
use crate::krypto::{self, Kosten, Schluessel, SchluesselId};
use crate::schutz;

mod alte_ordner;
mod orte;
pub use alte_ordner::{AlterOrdner, Ordneruebernahme};
pub use orte::Orte;
pub(crate) use orte::raeume_leeren_ordner;
use orte::{Ortsplan, Raeumung, Seiten};

pub const ORDNER: &str = "geraete";
const BASIS: &str = "basis.json";
const INDEX: &str = "index.json";
const KONFLIKTE: &str = "konflikte.json";
const ERSETZT: &str = "ersetzt";
const ERSETZT_LISTE: &str = "ersetzt.json";
/// Salz und Prüfwerte des Kastens. Liegt im Datenordner selbst und reist
/// mit, damit jedes Gerät den Kasten erneuern kann.
pub const KASTENDATEI: &str = "geraetekasten.json";
const FORMATVERSION: u32 = 1;
/// Größer darf eine Datei nicht sein (wie im Spielerarchiv).
pub const DATEI_HOECHSTENS: u64 = 4 * 1024 * 1024 * 1024;

// ---------- Was dazugehört ----------

/// Gehört diese Datei (Pfad ab dem Datenordner) zum Abgleich?
pub fn gehoert_dazu(rel: &str) -> bool {
    let teile: Vec<&str> = rel.split('/').collect();
    let erstes = teile[0];
    const NUR_HIER: &[&str] = &[
        ORDNER,
        ".app",
        crate::cloud::ORDNER,
        "kaiserreich.toml",
        schutz::DATEI,
        "sitzung.toml",
        crate::nutzung::DATEI,
        crate::einstellungen::DATEI,
        crate::einrichtung::DATEI,
        crate::staende::ORDNER,
        crate::sicherung::STANDARD_ORDNER,
        "Sicherungen",
        "Exporte",
        crate::spielerarchiv::STAND,
        crate::spielerpaket::NEU_FUER_DICH,
        crate::spielerpaket::GESPERRT,
        crate::feedback::AUSGANG,
    ];
    if NUR_HIER.contains(&erstes) {
        return false;
    }
    // Lese-Ecke und Speicherplätze eines Arbeitsbereichs gehören zum Gerät
    // bzw. reisen über die persönliche Cloud.
    if teile.iter().any(|t| *t == "lese-ecke" || *t == crate::staende::ORDNER) {
        return false;
    }
    // Aus dem Ordner der Spielerpakete nur, was beide Geräte zum Senden brauchen.
    if erstes == crate::spielerpaket::ORDNER {
        return teile.len() == 2 && ["archiv.toml", "archiv-zeiten.json", "archiv-leise.toml"].contains(&teile[1]);
    }
    true
}

pub fn ist_artikel(rel: &str) -> bool {
    rel.contains("/artikel/") && rel.ends_with(".md")
}

/// Die Kennung, die im Kopf eines Artikels steht.
fn artikelkennung(text: &str) -> Option<Kennung> {
    crate::artikel::Artikel::lies(text).ok().map(|a| a.kopf.id)
}

/// Der Artikelordner, in dem ein Artikel liegt, ab dem Datenordner.
fn artikelordner(rel: &str) -> Option<String> {
    rel.split_once("/artikel/").map(|(w, _)| format!("{w}/artikel"))
}

/// Sind das zwei Schreibweisen derselben Datei? Windows unterscheidet nicht
/// zwischen Groß und Klein.
fn dieselbe_datei(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

/// Ein Pfad ab dem Datenordner, mit `/` getrennt.
fn ab_wurzel(pfad: &Path) -> String {
    pfad.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

/// Die Ordner dieses Geräts in ihrer eigenen Schreibweise. Heißt ein Ordner
/// anderswo „npc“ und hier „NPC“, ist es derselbe: Windows trennt sie nicht.
struct Ordnernamen<'a> {
    wurzel: &'a Path,
    /// Je Ordner die Namen der Ordner darin.
    darin: BTreeMap<String, Vec<String>>,
    /// Schon übersetzte Ordner.
    fertig: BTreeMap<String, String>,
}

impl<'a> Ordnernamen<'a> {
    fn neu(wurzel: &'a Path) -> Self {
        Self { wurzel, darin: BTreeMap::new(), fertig: BTreeMap::new() }
    }

    /// Der Ordner, wie er hier heißt. Gibt es ihn hier noch nicht, gilt die
    /// erste Schreibweise, nach der gefragt wurde.
    fn ordner(&mut self, ordner: &str) -> String {
        if let Some(f) = self.fertig.get(ordner) {
            return f.clone();
        }
        let mut hier = String::new();
        for teil in ordner.split('/') {
            let namen = self.darin.entry(hier.clone()).or_insert_with(|| {
                let da = std::fs::read_dir(self.wurzel.join(&hier)).into_iter().flatten().flatten();
                da.filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()
            });
            let klein = teil.to_lowercase();
            let name = match namen.iter().find(|n| *n == teil).or_else(|| namen.iter().find(|n| n.to_lowercase() == klein)) {
                Some(n) => n.clone(),
                None => {
                    namen.push(teil.to_string());
                    teil.to_string()
                }
            };
            hier = if hier.is_empty() { name } else { format!("{hier}/{name}") };
        }
        self.fertig.insert(ordner.to_string(), hier.clone());
        hier
    }

    /// Stellt die Pfade auf die Ordner dieses Geräts um; der Dateiname bleibt.
    /// Fielen dabei zwei zusammen, behält der zweite seinen Pfad und gilt als
    /// eigene Datei, damit keiner verloren geht.
    fn stelle_um<T>(&mut self, dateien: BTreeMap<String, T>) -> BTreeMap<String, T> {
        let mut neu = BTreeMap::new();
        let mut andere = Vec::new();
        for (rel, wert) in dateien {
            match rel.rsplit_once('/').map(|(o, name)| format!("{}/{name}", self.ordner(o))) {
                Some(hier) if hier != rel => andere.push((hier, rel, wert)),
                _ => {
                    neu.insert(rel, wert);
                }
            }
        }
        for (hier, rel, wert) in andere {
            let platz = if neu.contains_key(&hier) { rel } else { hier };
            neu.insert(platz, wert);
        }
        neu
    }
}

/// Artikel dieses Geräts, die der Server an ihrem Pfad nicht so hat, mit
/// ihrer Kennung. Kommt ein Artikel vom Server, zeigt sich hier, ob es ihn
/// auf diesem Gerät schon unter einem anderen Pfad gibt.
#[derive(Default)]
struct Eigene {
    /// Zähler der App nach der letzten eigenen Änderung.
    zaehler: Option<u64>,
    ordner: BTreeMap<String, BTreeMap<String, (Dateistand, Option<Kennung>)>>,
}

/// Wo ein Artikel vom Server auf diesem Gerät hingehört.
#[derive(Debug, PartialEq)]
enum Artikelort {
    /// Es gibt ihn hier nicht, oder nur an demselben Pfad.
    Neu,
    /// Er liegt hier unverändert an diesem alten Pfad und zieht um.
    Umzug(String),
    /// Er liegt hier an diesem Pfad, geändert oder umbenannt.
    Konflikt(String),
}

// ---------- Schlüssel ----------

fn mac(geheimnis: &[u8], zweck: &[u8], bytes: &[u8]) -> [u8; 32] {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(geheimnis).expect("HMAC nimmt jede Länge");
    m.update(zweck);
    m.update(&[0]);
    m.update(bytes);
    let mut aus = [0u8; 32];
    aus.copy_from_slice(&m.finalize().into_bytes());
    aus
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Was aus dem Hauptschlüssel der Spielleitung für den Abgleich entsteht.
#[derive(Clone)]
pub struct Geraeteschluessel {
    geheimnis: [u8; 32],
    bund: Schluessel,
}

impl Geraeteschluessel {
    pub fn aus(haupt: &Schluessel) -> Self {
        let geheimnis = mac(haupt.bytes(), b"kaiserreich/geraete/teile", b"");
        let bund = Schluessel::aus(&mac(haupt.bytes(), b"kaiserreich/geraete/bund", b"")).expect("32 Byte");
        Self { geheimnis, bund }
    }

    /// Name und Schlüssel des Teils zu einem Inhalt.
    pub fn teil(&self, bytes: &[u8]) -> (String, Schluessel) {
        let id = hex(&mac(&self.geheimnis, b"kaiserreich/geraete/teil", bytes)[..16]);
        let s = Schluessel::aus(&mac(&self.geheimnis, b"kaiserreich/geraete/teilschluessel", bytes)).expect("32 Byte");
        (id, s)
    }

    /// Der Teil, wie er auf den Server geht.
    pub fn verschliesse(&self, bytes: &[u8]) -> (String, Vec<u8>) {
        let (id, s) = self.teil(bytes);
        (id, krypto::versiegle(&s, bytes, b"kaiserreich/geraete/teil"))
    }

    pub fn versiegle_bund(&self, bund: &Bund) -> String {
        hex(&krypto::versiegle(&self.bund, &serde_json::to_vec(bund).expect("immer schreibbar"), b"kaiserreich/geraete/bund"))
    }

    pub fn oeffne_bund(&self, text: &str) -> Option<Bund> {
        let klar = krypto::entsiegle(&self.bund, &schutz::aus_hex(text.trim())?, b"kaiserreich/geraete/bund")?;
        serde_json::from_slice(&klar).ok()
    }
}

/// Hex in Bytes.
pub fn aus_hex(text: &str) -> Option<Vec<u8>> {
    schutz::aus_hex(text)
}

/// Öffnet einen Teil mit dem Schlüssel aus dem Bund und prüft ihn.
pub fn oeffne_teil(e: &Eintrag, verschlossen: &[u8]) -> Ergebnis<Vec<u8>> {
    let kaputt = || Fehler::Dienst { grund: format!("Ein Teil vom Server ist beschädigt ({}).", e.teil) };
    let s = schutz::aus_hex(&e.schluessel).and_then(|b| Schluessel::aus(&b)).ok_or_else(kaputt)?;
    krypto::entsiegle(&s, verschlossen, b"kaiserreich/geraete/teil").ok_or_else(kaputt)
}

// ---------- Bund, Basis, Index ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Eintrag {
    pub teil: String,
    pub schluessel: String,
    /// Wann diese Fassung entstand (Änderungszeit der Datei, Sekunden).
    pub zeit: u64,
    pub groesse: u64,
}

/// So viele Fassungen nennt der Bund höchstens in seinem Verlauf.
#[cfg(not(test))]
const VERLAUF_HOECHSTENS: usize = 1000;
#[cfg(test)]
const VERLAUF_HOECHSTENS: usize = 12;

/// Eine Fassung des Bundes. Die Nummer des Servers genügt nicht: Steht er
/// wieder auf einem älteren Stand, vergibt er dieselben Nummern noch einmal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fassung {
    /// Die Fassung des Servers, auf der sie aufbaut.
    pub auf: u64,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Bund {
    #[serde(default)]
    pub formatversion: u32,
    #[serde(default)]
    pub dateien: BTreeMap<String, Eintrag>,
    /// Die letzten Fassungen, die neueste hinten (ab 0.5.0). Leer, wenn eine
    /// ältere App zuletzt gesendet hat.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub verlauf: Vec<Fassung>,
    /// Kennung des letzten Neuanfangs (ab 0.5.0): Damals war der Server leer
    /// oder passte nicht zum gemeinsamen Stand des Geräts. Bleibt auch, wenn
    /// der Verlauf nicht mehr so weit zurückreicht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anfang: Option<String>,
    /// Welcher Ordner zu welchem Arbeitsbereich gehört (ab 0.5.2).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bereiche: Orte,
}

impl Bund {
    /// Hat noch kein Gerät etwas auf diesen Server gelegt?
    fn ist_unbenutzt(&self) -> bool {
        self.dateien.is_empty() && self.verlauf.is_empty()
    }

    fn stand(&self) -> Option<String> {
        self.verlauf.last().map(|f| f.id.clone())
    }

    pub fn teile(&self) -> BTreeSet<String> {
        self.dateien.values().map(|e| e.teil.clone()).collect()
    }
}

/// Der letzte gemeinsame Stand mit dem Server.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Basis {
    #[serde(default)]
    pub version: u64,
    /// Pfad → Teil.
    #[serde(default)]
    pub dateien: BTreeMap<String, String>,
    /// Zuletzt gelungen (Sekunden).
    #[serde(default)]
    pub zuletzt: Option<u64>,
    /// Was der Kasten zuletzt enthielt (Prüfsumme), damit er nur bei
    /// Änderungen neu hinaufgeht.
    #[serde(default)]
    pub kasten: Option<String>,
    /// Hier wurde eine Sicherung zurückgespielt, seither gab es keinen ganzen
    /// Abgleich: Dieser Stand soll auf allen Geräten gelten.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub zurueckgespielt: bool,
    /// Die Kennung der Fassung aus dem Verlauf des Bundes (ab 0.5.0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stand: Option<String>,
    /// Der letzte Neuanfang, von dem dieses Gerät weiß ([`Bund::anfang`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anfang: Option<String>,
    /// Der Server passte nicht zum gemeinsamen Stand, und der nächste Bund
    /// von hier sagt das den anderen Geräten.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub neuanfang: bool,
    /// Ein Bund, der gerade hinaufging und dessen Antwort noch fehlt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unterwegs: Option<Unterwegs>,
    /// Welcher Ordner damals zu welchem Arbeitsbereich gehörte (ab 0.5.2).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bereiche: Orte,
}

/// Was hier gemeinsamer Stand wird, falls der Server den Bund bekam. Reißt
/// die Verbindung vor der Antwort ab, erkennt der nächste Abgleich ihn an
/// seiner Kennung im Verlauf wieder. Sonst hielte dieses Gerät die eigene
/// Fassung für die eines anderen und überschriebe, was seither hier entstand.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unterwegs {
    id: String,
    version: u64,
    anfang: Option<String>,
    dateien: BTreeMap<String, String>,
    #[serde(default)]
    bereiche: Orte,
}

impl Basis {
    /// Kam der zuletzt gesendete Bund an, ohne dass die Antwort zurückkam?
    /// Dann gilt er als gemeinsamer Stand. Liefert, ob es so war.
    fn hole_nach(&mut self, fern: &Bund) -> bool {
        if !self.unterwegs.as_ref().is_some_and(|u| fern.verlauf.iter().any(|f| f.id == u.id)) {
            return false;
        }
        let Some(u) = self.unterwegs.take() else { return false };
        self.version = u.version;
        self.stand = Some(u.id);
        self.anfang = u.anfang;
        self.dateien = u.dateien;
        self.bereiche = u.bereiche;
        self.neuanfang = false;
        true
    }

    /// Dieses Gerät kennt jetzt diese Fassung des Bundes. Eine App bis 0.4.9
    /// lässt den Neuanfang beim Senden weg; dann bleibt der bekannte.
    fn steht_auf(&mut self, bund: &Bund) {
        self.stand = bund.stand();
        self.anfang = bund.anfang.clone().or(self.anfang.take());
    }

    /// Baut der Bund des Servers auf dem letzten gemeinsamen Stand auf? Sonst
    /// ist der Server neu aufgesetzt oder steht auf einem älteren Stand: Was
    /// dort fehlt oder anders ist, hat dann niemand gelöscht oder geändert.
    fn passt_zu(&self, fern_version: u64, fern: &Bund) -> bool {
        if self.dateien.is_empty() {
            return true;
        }
        if fern_version < self.version || fern.ist_unbenutzt() {
            return false;
        }
        // Ohne Kennung oder Verlauf (Apps bis 0.4.9) zählt nur die Nummer.
        let (Some(stand), Some(erste)) = (&self.stand, fern.verlauf.first()) else { return true };
        // Älter als der Verlauf zurückreicht: Dann gilt die Nummer, aber nur,
        // wenn es seither keinen Neuanfang gab. Danach zählt der Server anders.
        fern.verlauf.iter().any(|f| f.id == *stand) || self.anfang == fern.anfang && self.version <= erste.auf
    }
}

/// Hält einen Abgleich und den Rest der App auseinander: Jede Datei wird
/// unter der Schreibsperre geprüft und geschrieben, und nur, solange der
/// Abgleich noch gilt. Zählt jemand `lauf` weiter, endet er.
#[derive(Clone, Default)]
pub struct Wache {
    sperre: Arc<Mutex<()>>,
    lauf: Arc<AtomicU64>,
    gilt: u64,
}

impl Wache {
    pub fn neu(sperre: Arc<Mutex<()>>, lauf: Arc<AtomicU64>) -> Self {
        let gilt = lauf.load(Ordering::SeqCst);
        Self { sperre, lauf, gilt }
    }

    /// Gilt der Abgleich noch? Sonst [`Fehler::Abgebrochen`].
    pub fn pruefe(&self) -> Ergebnis<()> {
        if self.lauf.load(Ordering::SeqCst) == self.gilt { Ok(()) } else { Err(Fehler::Abgebrochen) }
    }

    /// Schreibt etwas, das über das Netz kam: unter der Schreibsperre, und
    /// nur, solange niemand gesperrt oder den Datenordner gewechselt hat.
    pub fn unter<T>(&self, tat: impl FnOnce() -> T) -> Ergebnis<T> {
        let _sperre = self.sperre.lock().unwrap_or_else(|e| e.into_inner());
        self.pruefe()?;
        Ok(tat())
    }
}

impl std::fmt::Debug for Wache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Wache")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Indexeintrag {
    groesse: u64,
    zeit_ns: u128,
    /// Wann die Datei gelesen wurde. Fehlt in Listen bis 0.6.27, dann wird sie neu gelesen.
    #[serde(default)]
    gelesen_ns: u128,
    eintrag: Eintrag,
}

/// FAT32 merkt sich Zeiten nur auf zwei Sekunden genau. Wurde eine Datei
/// gelesen, als sie jünger war, kann seither etwas anderes darin stehen, ohne
/// dass Größe oder Zeit es verraten.
const ZEITKORN_NS: u128 = 3_000_000_000;

impl Indexeintrag {
    fn gilt_noch(&self, groesse: u64, zeit_ns: u128) -> bool {
        self.groesse == groesse && self.zeit_ns == zeit_ns && self.gelesen_ns > zeit_ns + ZEITKORN_NS
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Index {
    #[serde(default)]
    dateien: BTreeMap<String, Indexeintrag>,
}

/// Eine Fassung eines anderen Geräts, die auf die Wahl wartet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Konflikt {
    pub id: String,
    pub pfad: String,
    /// Die andere Fassung, als Text.
    pub fern: String,
    pub fern_zeit: u64,
    pub erkannt: u64,
    /// Die Fassung dieses Geräts, falls ihre Sichtbarkeit bis zur Wahl
    /// enger gestellt ist, und die Fassung, die solange gilt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verengt: Option<String>,
}

/// Eine ältere Fassung, die gegen eine neuere verlor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ersetzt {
    pub id: String,
    pub pfad: String,
    /// Wo die ältere Fassung liegt, ab dem Datenordner.
    pub ablage: String,
    pub zeit: u64,
    /// Von diesem Gerät (sonst von einem anderen).
    pub von_hier: bool,
}

fn zeit_ns(m: Option<std::time::SystemTime>) -> u128 {
    m.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos()).unwrap_or(0)
}

/// Eine Datei dieses Geräts, wie sie jetzt ist.
#[derive(Debug, Clone)]
pub struct Lokal {
    pub eintrag: Eintrag,
    pub pfad: PathBuf,
    /// Größe und Zeit beim Lesen, um spätere Änderungen zu bemerken.
    stand: Dateistand,
}

/// Größe und Änderungszeit einer Datei.
type Dateistand = (u64, u128);

/// Alle Dateien dieses Geräts, dazu zu große und unlesbare.
pub type Bestand = (BTreeMap<String, Lokal>, Vec<String>, Vec<String>);

/// Was der Dienst als Kasten bekommt: Salz, Prüfwerte, Inhalt, Summe.
pub type Kastensendung = (String, Vec<String>, String, String);

/// Was hinauf und herunter muss.
#[derive(Debug, Clone, Default)]
pub struct Geraeteplan {
    /// Die Fassung des Servers, auf der der Plan aufbaut. Die Ordner stehen im
    /// ganzen Plan in der Schreibweise dieses Geräts.
    pub fern_version: u64,
    pub fern: Bund,
    /// Was danach im Bund steht.
    pub neu: Bund,
    /// Dateien, deren Teil hinauf muss (sofern der Server ihn nicht hat).
    pub hochladen: Vec<(String, Eintrag)>,
    /// Dateien, die vom Server kommen.
    pub holen: Vec<(String, Eintrag)>,
    /// Dateien, die hier verschwinden.
    pub loeschen: Vec<String>,
    /// Artikel, deren andere Fassung warten muss.
    pub konflikte: Vec<(String, Eintrag)>,
    /// Ältere Fassungen, die hier verlieren (die neuere kommt mit `holen`).
    pub ersetzt_hier: Vec<String>,
    /// Ältere Fassungen vom Server, die gegen diese hier verlieren.
    pub ersetzt_fern: Vec<(String, Eintrag)>,
    /// Zu groß für den Abgleich.
    pub zu_gross: Vec<String>,
    /// Nicht lesbar (etwa mit einem fremden Schlüssel verschlüsselt).
    pub unlesbar: Vec<String>,
    /// Wie die Dateien aus `holen` und `loeschen` hier beim Planen waren
    /// (`None`: gab es nicht).
    stand: BTreeMap<String, Option<Dateistand>>,
    /// Beim Planen wurde hier verschlüsselt geschrieben.
    verschluesselt: bool,
    /// Eine Sicherung wurde zurückgespielt: Dieses Gerät gewinnt.
    zurueckgespielt: bool,
    /// Die Ordner der Arbeitsbereiche hier beim Planen.
    hier_war: BTreeSet<String>,
    /// Die Ordner der Arbeitsbereiche auf dem Server, in den Pfaden des Plans.
    fern_orte: Orte,
    /// Der Server passte nicht zum gemeinsamen Stand ([`Basis::passt_zu`]).
    neuanfang: bool,
    /// Wo die Arbeitsbereiche liegen und was dafür umzog.
    orte: Ortsplan,
    /// Dort endgültig gelöschte Arbeitsbereiche, die hier verschwinden.
    raeumen: Vec<Raeumung>,
    /// Hier endgültig gelöscht, dort seither geändert: nur beiseitelegen.
    nachtrag: Vec<(String, Eintrag)>,
    /// Gelöschte Arbeitsbereiche, zu denen noch geänderte Artikel kamen.
    nachzuegler: BTreeMap<String, usize>,
    wache: Wache,
}

impl Geraeteplan {
    pub fn aendert_fern(&self) -> bool {
        self.neu.dateien != self.fern.dateien || self.neu.bereiche != self.fern.bereiche || !self.orte.fern.is_empty()
    }

    pub fn ist_leer(&self) -> bool {
        self.orte.hier.is_empty() && self.raeumen.is_empty() && self.nachtrag.is_empty() && !self.aendert_fern() && self.holen.is_empty() && self.loeschen.is_empty() && self.konflikte.is_empty() && self.ersetzt_fern.is_empty()
    }
}

/// Der Kern des Abgleichs: je Datei Basis, hier und dort vergleichen.
pub fn plane(basis: &Basis, lokal: &BTreeMap<String, Lokal>, fern_version: u64, fern: &Bund) -> Geraeteplan {
    let mut p = Geraeteplan { fern_version, fern: fern.clone(), neu: Bund { formatversion: FORMATVERSION, ..Bund::default() }, zurueckgespielt: basis.zurueckgespielt, ..Default::default() };
    let alle: BTreeSet<&String> = basis.dateien.keys().chain(lokal.keys()).chain(fern.dateien.keys()).collect();
    for rel in alle {
        let b = basis.dateien.get(rel);
        let l = lokal.get(rel).map(|x| &x.eintrag);
        let r = fern.dateien.get(rel);
        let lt = l.map(|e| &e.teil);
        let rt = r.map(|e| &e.teil);
        let nimm_lokal = |p: &mut Geraeteplan| {
            if let Some(e) = l {
                p.neu.dateien.insert(rel.clone(), e.clone());
                if rt != lt {
                    p.hochladen.push((rel.clone(), e.clone()));
                }
            }
        };
        if lt == rt {
            if let Some(e) = r {
                p.neu.dateien.insert(rel.clone(), e.clone());
            }
        } else if rt == b {
            // Nur hier geändert (oder hier gelöscht).
            nimm_lokal(&mut p);
        } else if lt == b && !(basis.zurueckgespielt && l.is_some()) {
            // Nur dort geändert.
            match r {
                Some(e) => {
                    p.neu.dateien.insert(rel.clone(), e.clone());
                    p.holen.push((rel.clone(), e.clone()));
                }
                None => p.loeschen.push(rel.clone()),
            }
        } else {
            // Beide Seiten verschieden geändert.
            match (l, r) {
                (None, Some(e)) => {
                    p.neu.dateien.insert(rel.clone(), e.clone());
                    p.holen.push((rel.clone(), e.clone()));
                }
                (Some(_), None) => nimm_lokal(&mut p),
                (Some(_), Some(re)) if ist_artikel(rel) => {
                    nimm_lokal(&mut p);
                    p.konflikte.push((rel.clone(), re.clone()));
                }
                (Some(le), Some(re)) => {
                    if re.zeit > le.zeit && !basis.zurueckgespielt {
                        p.neu.dateien.insert(rel.clone(), re.clone());
                        p.holen.push((rel.clone(), re.clone()));
                        p.ersetzt_hier.push(rel.clone());
                    } else {
                        nimm_lokal(&mut p);
                        p.ersetzt_fern.push((rel.clone(), re.clone()));
                    }
                }
                (None, None) => {}
            }
        }
    }
    p
}

// ---------- Kasten ----------

/// Was eine Eingabe als Notfall-Code wäre: groß, ohne Striche und Leerzeichen.
pub fn als_notfallcode(eingabe: &str) -> String {
    eingabe.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect()
}

/// Prüfwert aus dem Passwort: teuer, damit Raten am Server nichts bringt.
pub fn pruefwert_passwort(passwort: &str, salz: &[u8], kosten: Kosten) -> Ergebnis<String> {
    let s = krypto::leite_ab(passwort.as_bytes(), &[b"kaiserreich/geraete/kasten/".as_slice(), salz].concat(), kosten)?;
    Ok(hex(s.bytes()))
}

/// Prüfwert aus einem Notfall-Code: Die Codes sind lang und zufällig.
pub fn pruefwert_code(code: &str, salz: &[u8]) -> String {
    let code = als_notfallcode(code);
    hex(&Sha256::digest([b"kaiserreich/geraete/code/".as_slice(), salz, code.as_bytes()].concat()))
}

/// Salz und Prüfwerte für den Kasten, auf diesem Gerät.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Kastenangaben {
    #[serde(default)]
    pub salz: String,
    #[serde(default)]
    pub passwort: Option<String>,
    #[serde(default)]
    pub codes: Vec<String>,
    /// Die Schutzdatei, zu der der Prüfwert des Passworts zuletzt passte
    /// (spart das teure Neuberechnen bei jeder Anmeldung).
    #[serde(default)]
    pub schutz_summe: Option<String>,
    /// Welches Gerät (Kennung des Datenordners) den Prüfwert des Passworts
    /// gesetzt hat. Nur dieses Gerät sendet den Kasten: Seine Schutzdatei
    /// passt zum Passwort.
    #[serde(default)]
    pub passwort_von: Option<String>,
    /// Auf welchem Gerät die Notfall-Codes entstanden. Sie gehen nur mit,
    /// wenn dasselbe Gerät den Kasten sendet, denn nur dessen Schutzdatei
    /// kennt sie.
    #[serde(default)]
    pub codes_von: Option<String>,
}

impl Kastenangaben {
    /// Die Notfall-Codes, die mit dem Kasten gelten.
    pub fn gueltige_codes(&self) -> &[String] {
        if self.codes_von.is_some() && self.codes_von == self.passwort_von { &self.codes } else { &[] }
    }

    pub fn pruefwerte(&self) -> Vec<String> {
        self.passwort.iter().chain(self.gueltige_codes()).cloned().collect()
    }
}

#[derive(Serialize, Deserialize)]
struct Kasteninhalt {
    formatversion: u32,
    /// Die Schutzdatei, Hex.
    schutz: String,
    /// Der Zugang zum Dienst, mit dem Hauptschlüssel versiegelt, Hex.
    zugang: String,
}

// ---------- Auf diesem Gerät ----------

impl Datenordner {
    fn geraete_datei(&self, name: &str) -> PathBuf {
        self.wurzel.join(ORDNER).join(name)
    }

    fn lies_geraete<T: serde::de::DeserializeOwned + Default>(&self, name: &str) -> T {
        let d = self.geraete_datei(name);
        ablage::lies_text(&d).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    /// Wie [`Self::lies_geraete`], aber nur eine fehlende Datei gilt als leer.
    /// Lässt sie sich nicht lesen, etwa weil gerade gesperrt wurde, ist das
    /// ein Fehler: Sonst ginge verloren, was darin steht.
    fn lies_geraete_sicher<T: serde::de::DeserializeOwned + Default>(&self, name: &str) -> Ergebnis<T> {
        let d = self.geraete_datei(name);
        match ablage::lies_text(&d) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| Fehler::EinstellungUnlesbar { pfad: d, grund: e.to_string() }),
            Err(Fehler::Datei { quelle, .. }) if quelle.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
            Err(f) => Err(f),
        }
    }

    fn schreibe_geraete(&self, name: &str, wert: &impl Serialize) -> Ergebnis<()> {
        let d = self.geraete_datei(name);
        if let Some(o) = d.parent() {
            crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
        }
        ablage::schreibe_atomar(&d, &serde_json::to_vec(wert).expect("immer schreibbar"))
    }

    pub fn geraetebasis(&self) -> Basis {
        self.lies_geraete(BASIS)
    }

    pub fn speichere_geraetebasis(&self, b: &Basis) -> Ergebnis<()> {
        self.schreibe_geraete(BASIS, b)
    }

    /// Ob dieses Gerät schon einmal abgeglichen hat.
    pub fn geraeteabgleich_eingerichtet(&self) -> bool {
        self.geraete_datei(BASIS).is_file()
    }

    /// Nach einem Tausch vieler Dateien: Beim nächsten Mal wird alles neu gelesen.
    pub(crate) fn vergiss_geraeteindex(&self) {
        let _ = crate::platte::remove_file(self.geraete_datei(INDEX));
    }

    /// Vergisst den Abgleich auf diesem Gerät (die Dateien bleiben).
    pub fn vergiss_geraeteabgleich(&self) {
        for n in [BASIS, INDEX] {
            let _ = crate::platte::remove_file(self.geraete_datei(n));
        }
    }

    /// Alle Dateien, die zum Abgleich gehören, mit Teil. Was sich seit dem
    /// letzten Mal nicht geändert hat (Größe und Zeit), wird nicht neu gelesen.
    pub fn geraetedateien(&self, gs: &Geraeteschluessel, wache: &Wache) -> Ergebnis<Bestand> {
        let mut index: Index = self.lies_geraete(INDEX);
        let dateien = archiv::sammle(&self.wurzel, &|rel| rel != crate::spielerpaket::ORDNER && !gehoert_dazu(rel))?;
        let mut aus = BTreeMap::new();
        let (mut zu_gross, mut unlesbar) = (Vec::new(), Vec::new());
        let mut neu_index = Index::default();
        let mut geaendert = false;
        for d in dateien {
            if !gehoert_dazu(&d.rel) {
                continue;
            }
            wache.pruefe()?;
            let ns = zeit_ns(d.geaendert);
            let mut gelesen_ns = zeit_ns(Some(std::time::SystemTime::now()));
            let e = match index.dateien.remove(&d.rel) {
                Some(i) if i.gilt_noch(d.groesse, ns) => {
                    gelesen_ns = i.gelesen_ns;
                    i.eintrag
                }
                _ => {
                    geaendert = true;
                    if d.groesse > DATEI_HOECHSTENS + 1024 {
                        zu_gross.push(d.rel);
                        continue;
                    }
                    let Ok(bytes) = ablage::lies_bytes(&d.pfad) else {
                        unlesbar.push(d.rel);
                        continue;
                    };
                    let (teil, s) = gs.teil(&bytes);
                    Eintrag { teil, schluessel: hex(s.bytes()), zeit: (ns / 1_000_000_000) as u64, groesse: bytes.len() as u64 }
                }
            };
            neu_index.dateien.insert(d.rel.clone(), Indexeintrag { groesse: d.groesse, zeit_ns: ns, gelesen_ns, eintrag: e.clone() });
            aus.insert(d.rel, Lokal { eintrag: e, pfad: d.pfad, stand: (d.groesse, ns) });
        }
        if geaendert || !index.dateien.is_empty() {
            self.schreibe_unter(wache, false, || self.schreibe_geraete(INDEX, &neu_index))?;
        }
        Ok((aus, zu_gross, unlesbar))
    }

    /// Plant den Abgleich gegen den Bund des Servers. Die `wache` gilt auch
    /// für alles, was der Plan später schreibt.
    pub fn plane_geraeteabgleich(&self, gs: &Geraeteschluessel, fern_version: u64, fern: &Bund, wache: &Wache) -> Ergebnis<Geraeteplan> {
        self.pruefe_noch_offen(false)?;
        let verschluesselt = self.schreibt_verschluesselt();
        let mut basis: Basis = self.lies_geraete_sicher(BASIS)?;
        if basis.unterwegs.is_some() {
            basis = self.schreibe_unter(wache, verschluesselt, || {
                let mut b: Basis = self.lies_geraete_sicher(BASIS)?;
                if b.hole_nach(fern) {
                    self.speichere_geraetebasis(&b)?;
                }
                Ok(b)
            })?;
        }
        let neuanfang = !basis.passt_zu(fern_version, fern);
        if neuanfang {
            (basis.dateien, basis.bereiche) = (BTreeMap::new(), Orte::new());
        }
        // Erst liegt jeder Arbeitsbereich an seinem Ort, dann zählen die Dateien.
        let (orte, fern_orte) = self.richte_orte_aus(&mut basis, fern, wache, verschluesselt)?;
        let hier = self.orte_hier()?.0;
        let (lokal, zu_gross, unlesbar) = self.geraetedateien(gs, wache)?;
        if self.orte_hier()?.0 != hier {
            // Beim Lesen umbenannt oder gelöscht: Die Liste kann halb sein.
            return Err(Fehler::TeilGeaendert(ARBEITSBEREICH_DATEI.into()));
        }
        let mut namen = Ordnernamen::neu(&self.wurzel);
        let mut umgeschrieben = |o: Orte| -> Orte { o.into_iter().map(|(ort, id)| (namen.ordner(&ort), id)).collect() };
        let (gemeldet, bekannt) = (umgeschrieben(orte::verlege(fern.bereiche.clone(), &orte.fern)), umgeschrieben(orte::verlege(fern_orte, &orte.fern)));
        let fern = &Bund { dateien: namen.stelle_um(orte::verlege(fern.dateien.clone(), &orte.fern)), bereiche: gemeldet, ..fern.clone() };
        basis.dateien = namen.stelle_um(orte::verlege(basis.dateien, &orte.basis));
        let mut p = plane(&basis, &lokal, fern_version, fern);
        p.neuanfang = neuanfang;
        self.plane_geloeschte(&mut p, &orte, &basis, &lokal);
        (p.fern_orte, p.hier_war) = (bekannt.clone(), hier.keys().cloned().collect());
        p.neu.bereiche = bekannt.into_iter().chain(hier).filter(|(ort, _)| p.neu.dateien.contains_key(&format!("{ort}/{ARBEITSBEREICH_DATEI}"))).collect();
        p.orte = orte;
        // Der Verlauf geht auch nach einem Neuanfang weiter: Die neue Fassung
        // baut auf der des Servers auf. Finge er neu an, fehlte darin der Stand
        // der anderen Geräte, und sie begännen einander ohne Ende neu.
        let id = hex(&krypto::zufall::<8>());
        p.neu.anfang = if neuanfang || basis.neuanfang || fern.ist_unbenutzt() { Some(id.clone()) } else { fern.anfang.clone().or(basis.anfang) };
        p.neu.verlauf = fern.verlauf[(fern.verlauf.len() + 1).saturating_sub(VERLAUF_HOECHSTENS)..].to_vec();
        p.neu.verlauf.push(Fassung { auf: fern_version, id });
        self.behalte_ki(&mut p, &lokal);
        // Was hier nicht lesbar oder zu groß ist, darf dort nicht als gelöscht gelten.
        for rel in zu_gross.iter().chain(&unlesbar) {
            if let Some(e) = fern.dateien.get(rel) {
                p.neu.dateien.insert(rel.clone(), e.clone());
            }
            p.holen.retain(|(r, _)| r != rel);
            p.loeschen.retain(|r| r != rel);
        }
        p.stand = p.holen.iter().map(|(r, _)| r).chain(&p.loeschen).map(|r| (r.clone(), lokal.get(r).map(|l| l.stand))).collect();
        p.zu_gross = zu_gross;
        p.unlesbar = unlesbar;
        p.verschluesselt = verschluesselt;
        p.wache = wache.clone();
        Ok(p)
    }

    /// Stellt fest, wo die Arbeitsbereiche liegen, und lässt sie hier umziehen.
    /// Liefert dazu, welcher Ordner auf dem Server zu welchem gehört.
    fn richte_orte_aus(&self, basis: &mut Basis, fern: &Bund, wache: &Wache, verschluesselt: bool) -> Ergebnis<(Ortsplan, Orte)> {
        self.schreibe_unter(wache, verschluesselt, || {
            let (hier, ordner_hier, hier_klar) = self.orte_hier()?;
            let angaben = |ort: &str| format!("{ort}/{ARBEITSBEREICH_DATEI}");
            // Was eine ältere App nicht nannte, ergibt sich oft aus dem Pfad.
            let mut b: Orte = Orte::new();
            for ort in basis.dateien.keys().filter_map(|r| orte::ort_der_angaben(r)) {
                if let Some(id) = basis.bereiche.get(ort).or_else(|| hier.get(ort)).or_else(|| fern.bereiche.get(ort)) {
                    b.insert(ort.to_string(), id.clone());
                }
            }
            let (mut f, mut fern_klar) = (Orte::new(), true);
            for ort in fern.dateien.keys().filter_map(|r| orte::ort_der_angaben(r)) {
                let teil = &fern.dateien[&angaben(ort)].teil;
                let selbe_datei = || b.iter().find(|(o, _)| basis.dateien.get(&angaben(o)) == Some(teil)).map(|(_, id)| id);
                match fern.bereiche.get(ort).or_else(|| b.get(ort)).or_else(selbe_datei).or_else(|| hier.get(ort)) {
                    Some(id) => drop(f.insert(ort.to_string(), id.clone())),
                    None => fern_klar = false,
                }
            }
            let neuer_dort = |l: &str, f: &str| {
                let hier = std::fs::metadata(self.wurzel.join(angaben(l))).ok().and_then(|m| m.modified().ok());
                fern.dateien.get(&angaben(f)).is_some_and(|e| e.zeit > (zeit_ns(hier) / 1_000_000_000) as u64)
            };
            let p = orte::plane_orte(&Seiten { hier: &hier, ordner_hier: &ordner_hier, hier_klar, basis: &b, fern: &f, fern_klar, zurueckgespielt: basis.zurueckgespielt }, &neuer_dort);
            self.ziehe_ordner_um(&p.hier)?;
            Ok((p, f))
        })
    }

    /// Endgültig gelöschte Arbeitsbereiche bleiben fort, und zu Gelöschtem im
    /// Papierkorb kommt, was andere Geräte seither änderten.
    fn plane_geloeschte(&self, p: &mut Geraeteplan, orte: &Ortsplan, basis: &Basis, lokal: &BTreeMap<String, Lokal>) {
        for ort in &orte.dort_fort {
            let fach = orte::mit_fach(ort);
            let darin = |rel: &str| orte::liegt_in(rel, fach);
            p.neu.dateien.retain(|r, _| !darin(r));
            p.hochladen.retain(|(r, _)| !darin(r));
            p.loeschen.retain(|r| !darin(r));
            let bekannt = lokal.iter().filter(|(r, l)| darin(r) && basis.dateien.get(*r) == Some(&l.eintrag.teil)).map(|(r, l)| (r.clone(), l.stand)).collect();
            p.raeumen.push(Raeumung { ort: ort.clone(), bekannt });
        }
        for ort in &orte.hier_fort {
            let fach = orte::mit_fach(ort);
            p.neu.dateien.retain(|r, _| !orte::liegt_in(r, fach));
            let (fort, bleiben) = std::mem::take(&mut p.holen).into_iter().partition(|(r, _)| orte::liegt_in(r, fach));
            p.holen = bleiben;
            p.nachtrag.extend(Vec::into_iter(fort).filter(|(r, _)| !orte::gehoert_zum_fach(r)));
        }
        for ort in orte.orte.keys().filter(|o| orte::im_papierkorb(o) && lokal.contains_key(&format!("{o}/{ARBEITSBEREICH_DATEI}"))) {
            let hinein = orte.hier.iter().any(|(alt, neu)| neu == ort && !orte::im_papierkorb(alt));
            let zaehlt = |r: &str| orte::liegt_in(r, ort) && ist_artikel(r);
            let anzahl = if hinein {
                lokal.iter().filter(|(r, l)| zaehlt(r) && basis.dateien.get(*r) != Some(&l.eintrag.teil)).count()
            } else {
                p.holen.iter().chain(&p.konflikte).filter(|(r, _)| zaehlt(r)).count()
            };
            if anzahl > 0 {
                *p.nachzuegler.entry(orte::name_von(ort).to_string()).or_default() += anzahl;
            }
        }
    }

    /// Dort endgültig gelöscht, hier aber aus dem Papierkorb geholt: Dann
    /// bleibt, was die KI zu dem Arbeitsbereich ablegte, und geht wieder hinauf.
    fn behalte_ki(&self, p: &mut Geraeteplan, lokal: &BTreeMap<String, Lokal>) {
        for bereich in geloeschte_kibereiche(p.loeschen.iter()) {
            let geht = |o: &Path| o.strip_prefix(&self.wurzel).is_ok_and(|o| {
                let ort = ab_wurzel(o);
                p.raeumen.iter().any(|r| r.ort == ort) || p.loeschen.contains(&format!("{ort}/{ARBEITSBEREICH_DATEI}"))
            });
            if !self.kennt_bereich(&bereich, &geht) {
                continue;
            }
            let (bleiben, loeschen) = std::mem::take(&mut p.loeschen).into_iter().partition(|r| kibereich(r).as_ref() == Some(&bereich));
            p.loeschen = loeschen;
            for (rel, l) in Vec::into_iter(bleiben).filter_map(|r| lokal.get(&r).map(|l| (r, l))) {
                p.neu.dateien.insert(rel.clone(), l.eintrag.clone());
                p.hochladen.push((rel, l.eintrag.clone()));
            }
        }
    }

    /// Umgekehrt: hier endgültig gelöscht, dort aus dem Papierkorb geholt und
    /// jetzt wieder da. Liefert, was von der KI dazu noch einmal kommen muss.
    fn fehlende_ki(&self, plan: &Geraeteplan) -> Vec<String> {
        let weg: Vec<&String> = plan.fern.dateien.keys().filter(|r| !plan.neu.dateien.contains_key(*r)).collect();
        let da: Vec<Kennung> = geloeschte_kibereiche(weg.iter().copied()).into_iter().filter(|b| self.kennt_bereich(b, &|_| false)).collect();
        weg.into_iter().filter(|r| kibereich(r).is_some_and(|b| da.contains(&b))).cloned().collect()
    }

    fn schreibt_verschluesselt(&self) -> bool {
        krypto::schreibschluessel(&self.geraete_datei(BASIS)).is_some()
    }

    /// Darf hier geschrieben werden? Ob verschlüsselt gehört, sagt die
    /// Schutzdatei: Sie gilt auch, wenn der Schlüssel schon vergessen ist.
    /// `verschluesselt`: So wurde beim Planen geschrieben.
    pub(crate) fn pruefe_noch_offen(&self, verschluesselt: bool) -> Ergebnis<()> {
        let soll = verschluesselt || self.schutzstand()?.verschluesselung;
        if soll && !self.schreibt_verschluesselt() { Err(Fehler::Gesperrt) } else { Ok(()) }
    }

    /// Prüft und schreibt in einem Zug unter der Schreibsperre. Dazwischen
    /// kann niemand sperren und niemand anderes speichern.
    pub(crate) fn schreibe_unter<T>(&self, wache: &Wache, verschluesselt: bool, tat: impl FnOnce() -> Ergebnis<T>) -> Ergebnis<T> {
        let _sperre = wache.sperre.lock().unwrap_or_else(|e| e.into_inner());
        wache.pruefe()?;
        self.pruefe_noch_offen(verschluesselt)?;
        tat()
    }

    /// Weicht hier etwas vom letzten gemeinsamen Stand ab, etwa weil während
    /// des Abgleichs gespeichert wurde?
    pub fn geraete_abweichung(&self, gs: &Geraeteschluessel, wache: &Wache) -> Ergebnis<bool> {
        self.weicht_ab(gs, wache, &|_| true)
    }

    /// Wartet hier etwas, das die anderen Geräte noch nicht haben und das die
    /// Spieler betreffen kann? Die Merklisten des Spielerarchivs zählen nicht:
    /// Sie ändern sich mit jedem Senden und zeigen niemandem etwas. Auch die
    /// Verwaltung der KI sieht nie ein Spieler.
    pub fn wartet_auf_geraete(&self, gs: &Geraeteschluessel, wache: &Wache) -> Ergebnis<bool> {
        self.weicht_ab(gs, wache, &|rel| rel.split('/').next() != Some(crate::spielerpaket::ORDNER) && !ist_verwaltung(rel))
    }

    fn weicht_ab(&self, gs: &Geraeteschluessel, wache: &Wache, zaehlt: &dyn Fn(&str) -> bool) -> Ergebnis<bool> {
        let basis: Basis = self.lies_geraete_sicher(BASIS)?;
        let (lokal, _, _) = self.geraetedateien(gs, wache)?;
        Ok(lokal.iter().any(|(rel, l)| zaehlt(rel) && basis.dateien.get(rel) != Some(&l.eintrag.teil))
            || basis.dateien.keys().any(|rel| zaehlt(rel) && !self.wurzel.join(rel).exists()))
    }

    /// Verschlüsselt nachträglich, was trotz eingeschalteter Verschlüsselung
    /// offen liegt. Jede Datei für sich unter der Schreibsperre; ihr Datum
    /// bleibt. Was gerade nicht geht, kommt beim nächsten Mal dran. Liefert,
    /// wie viele es waren und ob nichts übrig blieb.
    pub fn verschluessle_offene(&self, wache: &Wache) -> Ergebnis<(usize, bool)> {
        if !self.schutzstand()?.verschluesselung {
            return Ok((0, true));
        }
        let gemeint = |rel: &str| gehoert_dazu(rel) || [ORDNER, crate::cloud::ORDNER].contains(&rel.split('/').next().unwrap_or("")) || rel.split('/').any(|t| t == "lese-ecke")
            || rel.split_once('/') == Some((crate::spielerpaket::ORDNER, crate::spielerarchiv::MEDIEN));
        let (mut anzahl, mut alle) = (0, true);
        for d in archiv::sammle(&self.wurzel, &|rel| rel != crate::spielerpaket::ORDNER && !gemeint(rel))? {
            wache.pruefe()?;
            if !gemeint(&d.rel) || krypto::ist_ausgenommen(Path::new(&d.rel)) || krypto::datei_ist_verschluesselt(&d.pfad) {
                continue;
            }
            let r = self.schreibe_unter(wache, true, || {
                let zeit = std::fs::metadata(&d.pfad).and_then(|m| m.modified()).map_err(Fehler::datei(&d.pfad))?;
                ablage::uebernimm(&d.pfad, &d.pfad, ablage::Zustand::WieAmPlatz)?;
                let _ = crate::platte::setze_zeit(&d.pfad, zeit);
                Ok(())
            });
            match r {
                Ok(()) => anzahl += 1,
                Err(f @ (Fehler::Gesperrt | Fehler::Abgebrochen)) => return Err(f),
                Err(_) => alle = false,
            }
        }
        Ok((anzahl, alle))
    }

    /// Die Datei, die am Platz `rel` wirklich liegt, in ihrer eigenen
    /// Schreibweise: Windows findet sie auch in anderer Groß- und
    /// Kleinschreibung.
    fn liegt_dort(&self, rel: &str) -> Option<String> {
        let pfad = self.wurzel.join(rel);
        if !pfad.is_file() {
            return None;
        }
        let echt = self.wurzel.canonicalize().ok().zip(pfad.canonicalize().ok()).and_then(|(w, p)| p.strip_prefix(w).ok().map(ab_wurzel));
        Some(echt.unwrap_or_else(|| rel.to_string()))
    }

    /// Hat sich die Datei seit dem Planen geändert? Dann gilt sie als eigene
    /// Änderung und wird weder überschrieben noch gelöscht. Gefragt wird nach
    /// genau dieser Schreibweise; siehe [`Self::liegt_dort`].
    fn seither_geaendert(&self, plan: &Geraeteplan, rel: &str) -> bool {
        if self.liegt_dort(rel).is_some_and(|p| p != rel) {
            return false;
        }
        let jetzt = std::fs::metadata(self.wurzel.join(rel)).ok().map(|m| (m.len(), zeit_ns(m.modified().ok())));
        // Inzwischen gelöscht: Dann gilt wie sonst die Änderung des anderen Geräts.
        jetzt.is_some() && plan.stand.get(rel).is_some_and(|s| *s != jetzt)
    }

    /// Bytes einer Datei für das Hochladen, verschlossen. Hat sie sich seit
    /// dem Planen geändert, scheitert das.
    pub fn geraeteteil(&self, gs: &Geraeteschluessel, rel: &str, e: &Eintrag) -> Ergebnis<Vec<u8>> {
        let pfad = self.wurzel.join(rel);
        if !pfad.exists() {
            return Err(Fehler::TeilGeaendert(rel.to_string()));
        }
        let bytes = ablage::lies_bytes(&pfad)?;
        let (id, verschlossen) = gs.verschliesse(&bytes);
        if id != e.teil {
            // Stand sie so in der Merkliste, ist die veraltet: Beim nächsten
            // Planen wird die Datei neu gelesen.
            let mut index: Index = self.lies_geraete(INDEX);
            if index.dateien.remove(rel).is_some() {
                self.schreibe_geraete(INDEX, &index)?;
            }
            return Err(Fehler::TeilGeaendert(rel.to_string()));
        }
        Ok(verschlossen)
    }

    /// Wendet den Plan hier an: holt, löscht, legt Konflikte und ältere
    /// Fassungen beiseite. `hole` liefert einen Teil vom Server, verschlossen.
    /// Danach gilt der Stand des Servers als gemeinsamer Stand, außer für
    /// Dateien, die hier nicht zu lesen waren. Wird dabei gesperrt, bricht es
    /// ab; der nächste Abgleich macht weiter.
    pub fn wende_geraeteplan_an(&self, plan: &Geraeteplan, jetzt: u64, hole: &mut dyn FnMut(&str) -> Ergebnis<Vec<u8>>) -> Ergebnis<Angewandt> {
        let mut a = Angewandt { umgezogen: plan.orte.hier.clone(), nachzuegler: plan.nachzuegler.clone(), ..Angewandt::default() };
        match self.wende_an(plan, jetzt, hole, &mut a) {
            // Ein Arbeitsbereich zog währenddessen um. Der gemeinsame Stand ist
            // noch der alte: Der nächste Plan sieht, was schon geholt ist.
            Err(Fehler::TeilGeaendert(_)) => a.neu_planen = true,
            r => r?,
        }
        Ok(a)
    }

    /// Liegt der Arbeitsbereich dieser Datei noch dort, wo der Plan ihn sah?
    /// Sonst entstünde sein alter Ordner neu.
    fn pruefe_ort(&self, plan: &Geraeteplan, rel: &str) -> Ergebnis<()> {
        let da = |ort: &String| {
            let angaben = format!("{ort}/{ARBEITSBEREICH_DATEI}");
            !plan.hier_war.contains(ort) || plan.loeschen.contains(&angaben) || self.wurzel.join(&angaben).is_file()
        };
        match plan.orte.orte.keys().filter(|o| orte::liegt_in(rel, o)).all(da) {
            true => Ok(()),
            false => Err(Fehler::TeilGeaendert(rel.to_string())),
        }
    }

    fn wende_an(&self, plan: &Geraeteplan, jetzt: u64, hole: &mut dyn FnMut(&str) -> Ergebnis<Vec<u8>>, a: &mut Angewandt) -> Ergebnis<()> {
        self.pruefe_noch_offen(plan.verschluesselt)?;
        let mut index: Index = self.lies_geraete(INDEX);
        // Vor dem ersten Schreiben: Ist eine der Listen nicht lesbar, bleibt alles, wie es ist.
        let _: Vec<Konflikt> = self.lies_geraete_sicher(KONFLIKTE)?;
        let _: Vec<Ersetzt> = self.lies_geraete_sicher(ERSETZT_LISTE)?;
        let _: Basis = self.lies_geraete_sicher(BASIS)?;
        let mut nummer = 0u32;
        // Ein Abgleich kann mit derselben Zeit neu planen; der zufällige Teil
        // hält die Kennungen auch dann auseinander.
        let mut neue_id = || {
            nummer += 1;
            format!("{jetzt}-{nummer}-{}", crate::kennung::AbsatzId::neu())
        };

        let mut eigene = Eigene::default();
        let mut umgezogen: BTreeSet<String> = BTreeSet::new();

        for (rel, e) in &plan.holen {
            let bytes = oeffne_teil(e, &hole(&e.teil)?)?;
            let id = neue_id();
            // Prüfen und Schreiben in einem Zug: Speichert jemand gleichzeitig,
            // ist seine Fassung vorher fertig und gilt als eigene Änderung.
            self.schreibe_unter(&plan.wache, plan.verschluesselt, || {
                self.pruefe_ort(plan, rel)?;
                // Die ältere Fassung dieses Geräts beiseitelegen, bevor sie
                // überschrieben wird. Lässt sie sich nicht lesen, wird sie auch
                // nicht überschrieben.
                if plan.ersetzt_hier.contains(rel) {
                    match ablage::lies_bytes(&self.wurzel.join(rel)) {
                        Ok(alt) => self.lege_beiseite(format!("{id}-hier"), rel, &alt, jetzt, true)?,
                        Err(Fehler::Datei { quelle, .. }) if quelle.kind() == std::io::ErrorKind::NotFound => {}
                        Err(f) => return Err(f),
                    }
                }
                // Dort nur in Groß und Klein umbenannt: Hier ist es dieselbe Datei.
                let schreibweise = plan.loeschen.iter().find(|r| *r != rel && r.to_lowercase() == rel.to_lowercase() && dieselbe_datei(&self.wurzel.join(r), &self.wurzel.join(rel)));
                let da = self.liegt_dort(rel);
                let andere_schreibweise = da.as_deref().filter(|d| *d != rel);
                let geaendert = match schreibweise {
                    _ if ist_artikel(rel) => self.seither_geaendert(plan, rel),
                    Some(r) => self.seither_geaendert(plan, r),
                    // Hier eine eigene Datei, die nur anders geschrieben ist: Sie bleibt.
                    None => andere_schreibweise.is_some() || self.seither_geaendert(plan, rel),
                };
                if !ist_artikel(rel) && andere_schreibweise.is_some() && geaendert {
                    a.neu_planen = true;
                }
                // Was der Plan hier ohnehin ersetzt oder löscht, macht Platz.
                let raeumt = |d: &str| if d == rel { !geaendert } else { plan.loeschen.iter().any(|l| l == d) && !self.seither_geaendert(plan, d) };
                // Sonst behält ein anderer Artikel seinen Platz.
                let mut belegt = false;
                if let Some(d) = da.as_deref().filter(|d| ist_artikel(rel) && !raeumt(d)) {
                    let hier = ablage::lies_text(&self.wurzel.join(d)).ok().and_then(|t| artikelkennung(&t));
                    let dort = artikelkennung(&String::from_utf8_lossy(&bytes));
                    if d != rel && hier.is_none() && dort.is_none() {
                        // Beide ohne lesbare Kennung, nur anders geschrieben: ein
                        // Konflikt wie bei gleichem Namen.
                        a.neu_planen = true;
                        return self.merke_konflikt(plan, id, d, e, &bytes, jetzt, a);
                    }
                    belegt = hier != dort && (d != rel || hier.is_some() && dort.is_some());
                }
                if (!geaendert || belegt) && (ist_artikel(rel) || schreibweise.is_some()) {
                    let ort = match schreibweise {
                        Some(alt) if !ist_artikel(rel) => Artikelort::Umzug(alt.clone()),
                        _ => self.artikelort(plan, rel, &bytes, &mut eigene)?,
                    };
                    match ort {
                        Artikelort::Konflikt(_) => {}
                        ref ort if belegt => {
                            let frei = self.lege_an_freien_platz(rel, ort, &bytes)?;
                            if let Artikelort::Umzug(alt) = ort {
                                index.dateien.remove(alt);
                                a.geloescht.push(alt.clone());
                                umgezogen.insert(alt.clone());
                            }
                            a.geholt.push(frei);
                            a.neu_planen = true;
                            return Ok(());
                        }
                        // Der alte Artikel ist dort fort oder umgezogen, der neue
                        // schreibt sich nur anders.
                        _ => {
                            if let Some(d) = andere_schreibweise.filter(|d| ist_artikel(rel) && !matches!(&ort, Artikelort::Umzug(alt) if alt == d)) {
                                let p = self.wurzel.join(d);
                                ablage::entferne(&p).map_err(Fehler::datei(&p))?;
                                index.dateien.remove(d);
                                a.geloescht.push(d.to_string());
                                umgezogen.insert(d.to_string());
                            }
                        }
                    }
                    match ort {
                        Artikelort::Neu => {}
                        Artikelort::Umzug(alt) => {
                            self.ziehe_um(&alt, rel, &bytes)?;
                            index.dateien.remove(&alt);
                            index.dateien.remove(rel);
                            eigene.zaehler = Some(ablage::aenderungen());
                            a.geholt.push(rel.clone());
                            a.geloescht.push(alt.clone());
                            umgezogen.insert(alt);
                            return Ok(());
                        }
                        Artikelort::Konflikt(hier) => {
                            self.merke_konflikt(plan, id, &hier, e, &bytes, jetzt, a)?;
                            // Dieselbe Kennung bleibt nur an einem Platz. Was
                            // sonst dort liegt, ist nicht gemeint.
                            if !belegt && andere_schreibweise.is_none() && da.is_some() {
                                let p = self.wurzel.join(rel);
                                ablage::entferne(&p).map_err(Fehler::datei(&p))?;
                            }
                            index.dateien.remove(rel);
                            a.neu_planen = true;
                            return Ok(());
                        }
                    }
                }
                if (geaendert || plan.ersetzt_hier.contains(rel)) && self.vereine(plan, rel, &bytes, geaendert, a)? {
                    // Von zwei Akten bleibt auch die hier unterlegene erhalten.
                    if geaendert && akte::ist_akte(rel) {
                        self.lege_beiseite(id, rel, &bytes, jetzt, false)?;
                        a.ersetzt += 1;
                    }
                    index.dateien.remove(rel);
                    a.geholt.push(rel.clone());
                    return Ok(());
                }
                if geaendert {
                    // Während des Abgleichs hier gespeichert: Diese Fassung bleibt,
                    // die andere wartet.
                    if ist_artikel(rel) {
                        self.merke_konflikt(plan, id, rel, e, &bytes, jetzt, a)?;
                    } else {
                        self.lege_beiseite(id, rel, &bytes, jetzt, false)?;
                        a.ersetzt += 1;
                    }
                    return Ok(());
                }
                self.schreibe_datei(rel, &bytes)?;
                if eigene.zaehler.is_some() {
                    eigene.zaehler = Some(ablage::aenderungen());
                }
                if let Ok(m) = std::fs::metadata(self.wurzel.join(rel)) {
                    index.dateien.insert(rel.clone(), Indexeintrag { groesse: m.len(), zeit_ns: zeit_ns(m.modified().ok()), gelesen_ns: zeit_ns(Some(std::time::SystemTime::now())), eintrag: e.clone() });
                }
                a.geholt.push(rel.clone());
                Ok(())
            })?;
        }
        for rel in plan.loeschen.iter().filter(|r| !umgezogen.contains(*r)) {
            self.schreibe_unter(&plan.wache, plan.verschluesselt, || {
                self.pruefe_ort(plan, rel)?;
                if self.seither_geaendert(plan, rel) {
                    return Ok(());
                }
                let p = self.wurzel.join(rel);
                if self.liegt_dort(rel).as_deref() == Some(rel) {
                    ablage::entferne(&p).map_err(Fehler::datei(&p))?;
                    self.raeume_leeres_fach(rel);
                }
                index.dateien.remove(rel);
                a.geloescht.push(rel.clone());
                Ok(())
            })?;
        }
        for r in &plan.raeumen {
            self.schreibe_unter(&plan.wache, plan.verschluesselt, || {
                self.pruefe_ort(plan, &r.ort)?;
                self.raeume_bereich(r, jetzt, a, &mut neue_id)
            })?;
        }
        for (rel, e) in &plan.nachtrag {
            let bytes = oeffne_teil(e, &hole(&e.teil)?)?;
            let id = neue_id();
            self.schreibe_unter(&plan.wache, plan.verschluesselt, || self.lege_beiseite(id, rel, &bytes, jetzt, false))?;
            a.ersetzt += 1;
        }
        for (rel, e) in &plan.konflikte {
            let bytes = oeffne_teil(e, &hole(&e.teil)?)?;
            let id = neue_id();
            self.schreibe_unter(&plan.wache, plan.verschluesselt, || {
                self.pruefe_ort(plan, rel)?;
                // Liegt dort inzwischen ein anderer Artikel, ist es kein
                // Konflikt: Beide gelten, der vom Server bekommt einen freien Platz.
                let hier = ablage::lies_text(&self.wurzel.join(rel)).ok().and_then(|t| artikelkennung(&t));
                let dort = artikelkennung(&String::from_utf8_lossy(&bytes));
                if hier.is_none() || dort.is_none() || hier == dort {
                    return self.merke_konflikt(plan, id, rel, e, &bytes, jetzt, a);
                }
                a.neu_planen = true;
                match self.artikelort(plan, rel, &bytes, &mut eigene)? {
                    Artikelort::Konflikt(ort) => self.merke_konflikt(plan, id, &ort, e, &bytes, jetzt, a),
                    ort => {
                        a.geholt.push(self.lege_an_freien_platz(rel, &ort, &bytes)?);
                        Ok(())
                    }
                }
            })?;
        }
        for (rel, e) in &plan.ersetzt_fern {
            let bytes = oeffne_teil(e, &hole(&e.teil)?)?;
            let id = neue_id();
            self.schreibe_unter(&plan.wache, plan.verschluesselt, || {
                self.pruefe_ort(plan, rel)?;
                self.lege_beiseite(id, rel, &bytes, jetzt, false)?;
                self.vereine(plan, rel, &bytes, true, a).map(|_| ())
            })?;
        }
        a.ersetzt += plan.ersetzt_hier.len() + plan.ersetzt_fern.len();
        self.schreibe_unter(&plan.wache, plan.verschluesselt, || {
            for ort in plan.orte.orte.keys() {
                self.pruefe_ort(plan, ort).or_else(|f| if plan.orte.dort_fort.contains(ort) { Ok(()) } else { Err(f) })?;
            }
            self.schreibe_geraete(INDEX, &index)?;
            let mut b: Basis = self.lies_geraete_sicher(BASIS)?;
            if plan.neuanfang {
                // Auch der Kasten muss wieder hinauf.
                (b.dateien, b.kasten, b.anfang, b.neuanfang) = (BTreeMap::new(), None, None, true);
            }
            b.version = plan.fern_version;
            b.steht_auf(&plan.fern);
            b.dateien = orte::verlege(b.dateien, &plan.orte.basis);
            b.dateien = gemeinsame_dateien(&b, plan, &plan.fern);
            for rel in self.fehlende_ki(plan) {
                b.dateien.remove(&rel);
                a.neu_planen = true;
            }
            // Auf dem Server liegen die Arbeitsbereiche noch, wo sie lagen.
            let zurueck = orte::umgekehrt(&plan.orte.fern);
            b.dateien = orte::verlege(b.dateien, &zurueck);
            b.bereiche = orte::verlege(plan.fern_orte.clone(), &zurueck);
            self.speichere_geraetebasis(&b)
        })
    }

    /// Wo der Artikel, der als `rel` vom Server kommt, auf diesem Gerät liegt.
    /// Gesucht wird über die Kennung und nur unter Dateien, die der Server an
    /// ihrem Pfad nicht so hat.
    fn artikelort(&self, plan: &Geraeteplan, rel: &str, bytes: &[u8], eigene: &mut Eigene) -> Ergebnis<Artikelort> {
        let Some(ordner) = artikelordner(rel) else { return Ok(Artikelort::Neu) };
        // Neu nachsehen nur, wenn seither jemand anderes geschrieben hat.
        let jetzt = Some(ablage::aenderungen());
        if eigene.zaehler != jetzt || !eigene.ordner.contains_key(&ordner) {
            let vorher = eigene.ordner.remove(&ordner).unwrap_or_default();
            if eigene.zaehler != jetzt {
                eigene.ordner.clear();
            }
            let mut neu = BTreeMap::new();
            for d in archiv::sammle(&self.wurzel.join(&ordner), &|_| false)? {
                let pfad = format!("{ordner}/{}", d.rel);
                if !ist_artikel(&pfad) || plan.fern.dateien.contains_key(&pfad) && !plan.hochladen.iter().any(|(r, _)| *r == pfad) {
                    continue;
                }
                let stand = (d.groesse, zeit_ns(d.geaendert));
                let kennung = match vorher.get(&pfad) {
                    Some((s, k)) if *s == stand => k.clone(),
                    _ => ablage::lies_text(&d.pfad).ok().and_then(|t| artikelkennung(&t)),
                };
                neu.insert(pfad, (stand, kennung));
            }
            eigene.ordner.insert(ordner.clone(), neu);
            eigene.zaehler = jetzt;
        }
        let liste = &eigene.ordner[&ordner];
        if liste.is_empty() {
            return Ok(Artikelort::Neu);
        }
        let Some(kennung) = artikelkennung(&String::from_utf8_lossy(bytes)) else { return Ok(Artikelort::Neu) };
        let mut hier: Vec<&String> = Vec::new();
        for (p, _) in liste.iter().filter(|(p, (_, k))| *p != rel && k.as_ref() == Some(&kennung) && self.liegt_dort(p).as_ref() == Some(p)) {
            // Die Liste kennt eigene Änderungen dieses Laufs nicht: Dort kann
            // inzwischen ein anderer Artikel liegen.
            if artikelkennung(&ablage::lies_text(&self.wurzel.join(p))?).as_ref() == Some(&kennung) {
                hier.push(p);
            }
        }
        let zieht_um = |p: &String| plan.loeschen.contains(p) && !self.seither_geaendert(plan, p);
        Ok(match hier.iter().find(|p| !zieht_um(p)) {
            Some(p) => Artikelort::Konflikt(p.to_string()),
            None => hier.first().map_or(Artikelort::Neu, |p| Artikelort::Umzug(p.to_string())),
        })
    }

    /// Am Platz `rel` liegt hier ein anderer Artikel: Der vom Server bekommt
    /// einen freien Namen daneben. Liefert seinen Pfad.
    fn lege_an_freien_platz(&self, rel: &str, ort: &Artikelort, bytes: &[u8]) -> Ergebnis<String> {
        let ziel = self.wurzel.join(rel);
        let name = ziel.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let frei = crate::dateiname::freier_pfad(ziel.parent().unwrap_or(&self.wurzel), &name, "md");
        let frei = ab_wurzel(frei.strip_prefix(&self.wurzel).unwrap_or(&frei));
        match ort {
            Artikelort::Umzug(alt) => self.ziehe_um(alt, &frei, bytes)?,
            _ => self.schreibe_datei(&frei, bytes)?,
        }
        Ok(frei)
    }

    /// Ein Artikel wechselt den Pfad. Gelesen wird er danach nur vom neuen.
    fn ziehe_um(&self, alt: &str, neu: &str, bytes: &[u8]) -> Ergebnis<()> {
        let (von, nach) = (self.wurzel.join(alt), self.wurzel.join(neu));
        if dieselbe_datei(&von, &nach) {
            // Nur Groß- und Kleinschreibung: erst weg, dann neu.
            ablage::entferne(&von).map_err(Fehler::datei(&von))?;
            return self.schreibe_datei(neu, bytes);
        }
        self.schreibe_datei(neu, bytes)?;
        ablage::entferne(&von).map_err(Fehler::datei(&von))
    }

    /// Dateien, die sich vereinen lassen: der Rätselplan, die
    /// Spielerkonten, die Bildangaben, die Akten der KI und die Charakterbögen. Falsch, wenn es
    /// dafür nichts zu tun gibt; dann gilt eine der beiden Fassungen ganz.
    fn vereine(&self, plan: &Geraeteplan, rel: &str, fremd: &[u8], hier_gilt: bool, a: &mut Angewandt) -> Ergebnis<bool> {
        let pfad = self.wurzel.join(rel);
        if ist_raetselplan(rel) {
            return crate::raetsel::vereine_plandatei(&pfad, fremd, hier_gilt);
        }
        if dateiname_von(rel) == crate::spiele::PLANDATEI {
            return crate::spiele::vereine_plandatei(&pfad, fremd, hier_gilt);
        }
        if dateiname_von(rel) == crate::spiele::tages::PLANDATEI {
            return crate::spiele::tages::vereine_plandatei(&pfad, fremd, hier_gilt);
        }
        if dateiname_von(rel) == crate::raetsel::TIPPDATEI && !plan.zurueckgespielt {
            return crate::raetsel::vereine_tippdatei(&pfad, fremd);
        }
        if rel == crate::konten::DATEI && !plan.zurueckgespielt {
            let vereint = crate::konten::vereine_kontendatei(&pfad, fremd, hier_gilt)?;
            a.neu_planen |= vereint;
            return Ok(vereint);
        }
        if bildangaben::ist_bildangaben(rel) && !plan.zurueckgespielt {
            // Gehört der Ordner einem Arbeitsbereich, sind es keine Bildangaben.
            return Kiordner::neu(self).map_or(Ok(false), |ordner| bildangaben::vereine_datei(&ordner, &pfad, fremd));
        }
        let regeln = crate::regelwerk::ist_regelwerk(rel);
        let kampagne = crate::kampagne::ist_kampagne(rel);
        let spielerwelt = crate::spielerwelt::ist_spielerwelt(rel);
        if (regeln || kampagne || spielerwelt || crate::bogen::ist_bogen(rel)) && !plan.zurueckgespielt {
            use crate::bogen::Vereint;
            // Ein Bogen aus einer neueren App gilt immer, egal wer zuletzt
            // speicherte: Diese hier verstünde und behielte nicht alles.
            let jetzt = jiff::Timestamp::now().as_second().max(0) as u64;
            let vereint = if regeln {
                crate::bogen::vereine_datei::<crate::regelwerk::Regelwerk>(self, &pfad, fremd)?
            } else if spielerwelt {
                crate::spielerwelt::Weltordner::neu(self)?;
                crate::bogen::vereine_datei::<crate::spielerwelt::Spielerwelt>(self, &pfad, fremd)?
            } else if kampagne {
                crate::kampagne::Kampagnenordner::neu(self)?;
                crate::bogen::vereine_datei::<crate::kampagne::Kampagne>(self, &pfad, fremd)?
            } else if self.wurzel.join(crate::bogen::ORDNER).join(crate::datenordner::ARBEITSBEREICH_DATEI).exists() {
                return Err(Fehler::NameReserviert(crate::bogen::ORDNER.into()));
            } else {
                crate::bogen::vereine_datei::<crate::bogen::Bogen>(self, &pfad, fremd)?
            };
            return match vereint {
                Vereint::Ja => Ok(true),
                Vereint::Nein => Ok(false),
                Vereint::HierNeuer => {
                    self.lege_beiseite(crate::kennung::Kennung::neu().als_str().into(), rel, fremd, jetzt, false)?;
                    Ok(true)
                }
                Vereint::DortNeuer => {
                    self.lege_beiseite(crate::kennung::Kennung::neu().als_str().into(), rel, &ablage::lies_bytes(&pfad)?, jetzt, true)?;
                    self.schreibe_datei(rel, fremd)?;
                    a.neu_planen = true;
                    Ok(true)
                }
            };
        }
        if akte::ist_akte(rel) && !plan.zurueckgespielt {
            return Kiordner::neu(self).map_or(Ok(false), |ordner| akte::vereine_datei(&ordner, &pfad, fremd));
        }
        Ok(false)
    }

    /// Die Fassung eines anderen Geräts wartet auf die Wahl. Damit bis dahin
    /// kein Gerät mehr zeigt, als beide Fassungen erlauben, gilt solange die
    /// engere Sichtbarkeit.
    #[allow(clippy::too_many_arguments)]
    fn merke_konflikt(&self, plan: &Geraeteplan, id: String, rel: &str, e: &Eintrag, bytes: &[u8], jetzt: u64, a: &mut Angewandt) -> Ergebnis<()> {
        let fern = String::from_utf8_lossy(bytes).into_owned();
        if orte::im_papierkorb(rel) {
            return self.waehle_im_papierkorb(id, rel, e, &fern, jetzt, a);
        }
        let mut k = Konflikt { id, pfad: rel.to_string(), fern, fern_zeit: e.zeit, erkannt: jetzt, hier: None, verengt: None };
        let mut alle: Vec<Konflikt> = self.lies_geraete_sicher(KONFLIKTE)?;
        // Riss der letzte Abgleich danach ab, steht dieser Konflikt schon da.
        let jetzt_hier = ablage::lies_text(&self.wurzel.join(rel)).ok();
        // Beide Fassungen gleich (nach einem Abbruch): nichts zu wählen.
        if jetzt_hier.as_deref() == Some(k.fern.as_str()) {
            a.neu_planen = true;
            return Ok(());
        }
        if alle.iter().any(|x| x.pfad == rel && x.fern == k.fern && x.verengt.is_some() && x.verengt == jetzt_hier) {
            a.konflikte.push(rel.to_string());
            a.neu_planen = true;
            return Ok(());
        }
        let kennung = artikelkennung(&k.fern);
        let selber = |x: &Konflikt| x.pfad == rel || kennung.is_some() && artikelkennung(&x.fern) == kennung;
        if !plan.zurueckgespielt
            && let Some(hier) = jetzt_hier
            && let Some(eng) = crate::artikel::mit_engerer_sicht(&hier, &k.fern)
        {
            // Wartet hier schon ein Konflikt, bleibt dessen ursprüngliche Fassung gemerkt.
            let vorher = alle.iter().find(|x| selber(x) && x.verengt.as_deref() == Some(hier.as_str())).and_then(|x| x.hier.clone());
            for x in alle.iter_mut().filter(|x| selber(x) && x.verengt.as_deref() == Some(hier.as_str())) {
                x.verengt = Some(eng.clone());
            }
            k.hier = Some(vorher.unwrap_or(hier));
            k.verengt = Some(eng);
        }
        let eng = k.verengt.clone();
        alle.retain(|x| !(x.pfad == rel && x.fern == k.fern));
        alle.push(k);
        // Erst die Liste: Reißt es danach ab, ist die eigene Fassung noch da.
        self.schreibe_geraete(KONFLIKTE, &alle)?;
        if let Some(eng) = eng {
            self.schreibe_datei(rel, eng.as_bytes())?;
            a.neu_planen = true;
        }
        a.konflikte.push(rel.to_string());
        Ok(())
    }

    /// In einem gelöschten Arbeitsbereich gibt es nichts zu wählen: Die neuere
    /// Fassung gilt, mit der engeren Sichtbarkeit beider, die ältere liegt bei
    /// den ersetzten.
    fn waehle_im_papierkorb(&self, id: String, rel: &str, e: &Eintrag, fern: &str, jetzt: u64, a: &mut Angewandt) -> Ergebnis<()> {
        let pfad = self.wurzel.join(rel);
        let hier = ablage::lies_text(&pfad)?;
        a.neu_planen = true;
        if hier == fern {
            return Ok(());
        }
        let zeit = (zeit_ns(std::fs::metadata(&pfad).ok().and_then(|m| m.modified().ok())) / 1_000_000_000) as u64;
        let fern_gilt = e.zeit > zeit;
        let (gilt, weicht) = if fern_gilt { (fern, hier.as_str()) } else { (hier.as_str(), fern) };
        self.lege_beiseite(id, rel, weicht.as_bytes(), jetzt, fern_gilt)?;
        a.ersetzt += 1;
        match crate::artikel::mit_engerer_sicht(gilt, weicht) {
            Some(eng) => self.schreibe_datei(rel, eng.as_bytes()),
            None if fern_gilt => self.schreibe_datei(rel, fern.as_bytes()),
            None => Ok(()),
        }
    }

    /// Gleich geht der neue Bund des Plans hinauf. Was dann gilt, steht vorher
    /// fest, falls die Antwort ausbleibt.
    pub fn merke_unterwegs(&self, plan: &Geraeteplan) -> Ergebnis<()> {
        self.schreibe_unter(&plan.wache, plan.verschluesselt, || {
            let mut b: Basis = self.lies_geraete_sicher(BASIS)?;
            let bisher = Basis { dateien: orte::verlege(b.dateien.clone(), &plan.orte.fern), ..Basis::default() };
            let dateien = gemeinsame_dateien(&bisher, plan, &plan.neu);
            b.unterwegs = plan.neu.stand().map(|id| Unterwegs { id, version: plan.fern_version + 1, anfang: plan.neu.anfang.clone(), dateien, bereiche: plan.neu.bereiche.clone() });
            self.speichere_geraetebasis(&b)
        })
    }

    /// Der Server steht jetzt auf dem neuen Bund des Plans.
    pub fn merke_geraeteabgleich(&self, version: u64, plan: &Geraeteplan, jetzt: u64) -> Ergebnis<()> {
        self.schreibe_unter(&plan.wache, plan.verschluesselt, || {
            let mut b: Basis = self.lies_geraete_sicher(BASIS)?;
            b.version = version;
            b.steht_auf(if plan.aendert_fern() { &plan.neu } else { &plan.fern });
            b.neuanfang = false;
            b.unterwegs = None;
            b.dateien = orte::verlege(b.dateien, &plan.orte.fern);
            b.dateien = gemeinsame_dateien(&b, plan, &plan.neu);
            b.bereiche = plan.neu.bereiche.clone();
            b.zuletzt = Some(jetzt);
            b.zurueckgespielt = false;
            self.speichere_geraetebasis(&b)
        })
    }

    /// Vor dem Zurückspielen einer Sicherung: Der neue Stand soll danach auf
    /// allen Geräten gelten. Nur wo es schon einen gemeinsamen Stand gibt.
    /// Liefert, was vorher galt.
    pub(crate) fn merke_zurueckgespielt(&self, an: bool) -> bool {
        if !self.geraeteabgleich_eingerichtet() {
            return false;
        }
        let Ok(mut b) = self.lies_geraete_sicher::<Basis>(BASIS) else {
            return false;
        };
        let vorher = std::mem::replace(&mut b.zurueckgespielt, an);
        if vorher != an {
            let _ = self.speichere_geraetebasis(&b);
        }
        vorher
    }

    /// Legt eine Fassung beiseite, die gegen eine andere verlor.
    /// Die Liste gleich mit: Reißt danach die Verbindung ab, bleibt sie
    /// auffindbar.
    fn lege_beiseite(&self, id: String, rel: &str, bytes: &[u8], zeit: u64, von_hier: bool) -> Ergebnis<()> {
        let ablage = format!("{ORDNER}/{ERSETZT}/{id}/{}", dateiname_von(rel));
        let mut alle: Vec<Ersetzt> = self.lies_geraete_sicher(ERSETZT_LISTE)?;
        self.schreibe_datei(&ablage, bytes)?;
        alle.push(Ersetzt { id, pfad: rel.to_string(), ablage, zeit, von_hier });
        self.schreibe_geraete(ERSETZT_LISTE, &alle)
    }

    fn schreibe_datei(&self, rel: &str, bytes: &[u8]) -> Ergebnis<()> {
        if rel.split('/').any(|t| t == ".." || t.is_empty()) || Path::new(rel).is_absolute() {
            return Err(Fehler::Dienst { grund: format!("Ein ungültiger Pfad kam vom Server: {rel}") });
        }
        let ziel = self.wurzel.join(rel);
        if let Some(o) = ziel.parent() {
            crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
        }
        ablage::schreibe_atomar(&ziel, bytes)
    }

    // ----- Konflikte und ersetzte Fassungen -----

    pub fn geraetekonflikte(&self) -> Vec<Konflikt> {
        self.lies_geraete(KONFLIKTE)
    }

    /// Löst einen Konflikt: `text` ist die Fassung, die gelten soll (`None`:
    /// die dieses Geräts bleibt).
    pub fn loese_geraetekonflikt(&self, id: &str, text: Option<&str>) -> Ergebnis<Option<String>> {
        let mut alle: Vec<Konflikt> = self.lies_geraete_sicher(KONFLIKTE)?;
        let Some(k) = alle.iter().position(|k| k.id == id).map(|i| alle.remove(i)) else {
            return Ok(None);
        };
        // Der Artikel kann seither umgezogen sein; er behält seinen Platz.
        let pfad = self.konfliktpfad(&k);
        let kennung = artikelkennung(&k.fern);
        let selber = |x: &Konflikt| x.pfad == k.pfad || kennung.is_some() && artikelkennung(&x.fern) == kennung;
        // Die Fassung dieses Geräts bleibt: mit ihrer eigenen Sichtbarkeit,
        // außer für den Artikel wartet noch eine andere Fassung oder er wurde
        // inzwischen geändert.
        let eigene = k.hier.as_deref().filter(|_| {
            !alle.iter().any(selber) && ablage::lies_text(&self.wurzel.join(&pfad)).ok() == k.verengt
        });
        if let Some(t) = text.or(eigene) {
            self.schreibe_datei(&pfad, t.as_bytes())?;
        }
        self.schreibe_geraete(KONFLIKTE, &alle)?;
        Ok(Some(pfad))
    }

    /// Wo der Artikel eines Konflikts heute liegt. Gesucht wird über seine
    /// Kennung; gibt es ihn nicht mehr, gilt der gemerkte Pfad.
    pub fn konfliktpfad(&self, k: &Konflikt) -> String {
        let (Some(kennung), Some(ordner)) = (artikelkennung(&k.fern), artikelordner(&k.pfad)) else { return k.pfad.clone() };
        let ist_er = |p: &Path| ablage::lies_text(p).ok().and_then(|t| artikelkennung(&t)) == Some(kennung.clone());
        if ist_er(&self.wurzel.join(&k.pfad)) {
            return k.pfad.clone();
        }
        let dateien = archiv::sammle(&self.wurzel.join(&ordner), &|_| false).unwrap_or_default();
        dateien.iter().find(|d| ist_artikel(&format!("{ordner}/{}", d.rel)) && ist_er(&d.pfad)).map_or_else(|| k.pfad.clone(), |d| format!("{ordner}/{}", d.rel))
    }

    pub fn geraete_ersetzt(&self) -> Vec<Ersetzt> {
        let mut l: Vec<Ersetzt> = self.lies_geraete(ERSETZT_LISTE);
        l.reverse();
        l
    }

    /// Holt eine ältere Fassung zurück: Sie gilt dann als neueste.
    pub fn stelle_ersetzt_wieder_her(&self, id: &str) -> Ergebnis<Option<String>> {
        let alle: Vec<Ersetzt> = self.lies_geraete(ERSETZT_LISTE);
        let Some(e) = alle.iter().find(|e| e.id == id) else {
            return Ok(None);
        };
        let bytes = ablage::lies_bytes(&self.wurzel.join(&e.ablage))?;
        self.schreibe_datei(&e.pfad, &bytes)?;
        Ok(Some(e.pfad.clone()))
    }

    pub fn vergiss_ersetzt(&self, id: &str) -> Ergebnis<()> {
        let mut alle: Vec<Ersetzt> = self.lies_geraete_sicher(ERSETZT_LISTE)?;
        if let Some(i) = alle.iter().position(|e| e.id == id) {
            let e = alle.remove(i);
            if let Some(o) = self.wurzel.join(&e.ablage).parent() {
                let _ = crate::platte::remove_dir_all(o);
            }
            self.schreibe_geraete(ERSETZT_LISTE, &alle)?;
        }
        Ok(())
    }

    // ----- Kasten -----

    pub fn kastenangaben(&self) -> Kastenangaben {
        ablage::lies_text(&self.wurzel.join(KASTENDATEI)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn speichere_kastenangaben(&self, k: &Kastenangaben) -> Ergebnis<()> {
        self.pruefe_noch_offen(false)?;
        ablage::schreibe_atomar(&self.wurzel.join(KASTENDATEI), &serde_json::to_vec(k).expect("immer schreibbar"))
    }

    /// Prüfsumme der Schutzdatei dieses Geräts.
    pub fn schutzsumme(&self) -> Option<String> {
        std::fs::read(self.wurzel.join(schutz::DATEI)).ok().map(|b| hex(&Sha256::digest(b)))
    }

    fn kastenangaben_mit_salz(&self) -> Kastenangaben {
        let mut k = self.kastenangaben();
        if k.salz.is_empty() {
            k.salz = hex(&krypto::zufall::<16>());
        }
        k
    }

    /// Nach einer Anmeldung oder einem neuen Passwort: Prüfwert des Passworts
    /// für den Kasten. Teuer, daher nur, wenn sich die Schutzdatei seit dem
    /// letzten Mal geändert hat (oder `immer`).
    pub fn merke_passwort_fuer_kasten(&self, passwort: &str, kosten: Kosten, immer: bool) -> Ergebnis<bool> {
        let mut k = self.kastenangaben_mit_salz();
        let summe = self.schutzsumme();
        let hier = self.kennung();
        if !immer && k.passwort.is_some() && k.schutz_summe == summe && k.passwort_von == hier {
            return Ok(false);
        }
        let salz = schutz::aus_hex(&k.salz).unwrap_or_default();
        k.passwort = Some(pruefwert_passwort(passwort, &salz, kosten)?);
        k.schutz_summe = summe;
        k.passwort_von = hier;
        self.speichere_kastenangaben(&k)?;
        Ok(true)
    }

    /// Neue Notfall-Codes: Ab jetzt öffnen genau diese den Kasten.
    pub fn merke_codes_fuer_kasten(&self, codes: &[String]) -> Ergebnis<()> {
        let mut k = self.kastenangaben_mit_salz();
        let salz = schutz::aus_hex(&k.salz).unwrap_or_default();
        k.codes = codes.iter().map(|c| pruefwert_code(c, &salz)).collect();
        k.codes_von = self.kennung();
        self.speichere_kastenangaben(&k)
    }

    /// Ein Notfall-Code wurde verbraucht: Er öffnet den Kasten nicht mehr.
    pub fn vergiss_code_fuer_kasten(&self, code: &str) -> Ergebnis<()> {
        let mut k = self.kastenangaben();
        let salz = schutz::aus_hex(&k.salz).unwrap_or_default();
        let weg = pruefwert_code(code, &salz);
        let vorher = k.codes.len();
        k.codes.retain(|c| *c != weg);
        if k.codes.len() != vorher {
            self.speichere_kastenangaben(&k)?;
        }
        Ok(())
    }

    /// Was der Dienst als Kasten bekommt, falls es neu hinauf muss:
    /// (Salz, Prüfwerte, Inhalt, Summe). `None`, wenn dieses Gerät ihn nicht
    /// erneuern soll (kein Passwort-Prüfwert, oder eine andere Schutzdatei).
    pub fn kasten_zum_senden(&self, haupt: &Schluessel) -> Ergebnis<Option<Kastensendung>> {
        let k = self.kastenangaben();
        if k.passwort.is_none() || k.passwort_von.is_none() || k.passwort_von != self.kennung() {
            return Ok(None);
        }
        let (inhalt, summe) = self.kasteninhalt(haupt)?;
        let pruefwerte = k.pruefwerte();
        let gesamt = hex(&Sha256::digest(format!("{summe}|{}|{}", k.salz, pruefwerte.join(",")).as_bytes()));
        if self.geraetebasis().kasten.as_deref() == Some(gesamt.as_str()) {
            return Ok(None);
        }
        Ok(Some((k.salz, pruefwerte, inhalt, gesamt)))
    }

    pub fn merke_kasten_gesendet(&self, summe: &str, wache: &Wache) -> Ergebnis<()> {
        self.schreibe_unter(wache, false, || {
            let mut b: Basis = self.lies_geraete_sicher(BASIS)?;
            b.kasten = Some(summe.to_string());
            self.speichere_geraetebasis(&b)
        })
    }

    /// Der Inhalt des Kastens, und seine Prüfsumme (ändert sie sich, muss er
    /// neu hinauf).
    pub fn kasteninhalt(&self, haupt: &Schluessel) -> Ergebnis<(String, String)> {
        let schutzdatei = self.wurzel.join(schutz::DATEI);
        let schutz = std::fs::read(&schutzdatei).map_err(Fehler::datei(&schutzdatei))?;
        let zugang = self.dienstzugang()?.ok_or(Fehler::DienstFehlt)?;
        let zugang = toml::to_string(&zugang).expect("immer schreibbar");
        let summe = hex(&Sha256::digest([schutz.as_slice(), zugang.as_bytes()].concat()));
        let inhalt = Kasteninhalt {
            formatversion: FORMATVERSION,
            schutz: hex(&schutz),
            zugang: hex(&krypto::versiegle(haupt, zugang.as_bytes(), b"kaiserreich/geraete/zugang")),
        };
        Ok((serde_json::to_string(&inhalt).expect("immer schreibbar"), summe))
    }

    /// Ein neues Gerät: legt die Schutzdatei aus dem Kasten ab. Geht nur in
    /// einem Datenordner ohne eigene Schutzdatei und ohne Arbeitsbereiche.
    /// Liefert den versiegelten Zugang, der sich nach der Anmeldung öffnet.
    pub fn richte_aus_kasten_ein(&self, inhalt: &str) -> Ergebnis<String> {
        let k: Kasteninhalt = serde_json::from_str(inhalt).map_err(|e| Fehler::Dienst { grund: format!("Der Kasten ist unlesbar ({e}).") })?;
        if self.wurzel.join(schutz::DATEI).exists() || self.arbeitsbereiche().map(|a| !a.is_empty()).unwrap_or(false) {
            return Err(Fehler::Dienst {
                grund: "Dieser Datenordner hat schon eigene Daten. Für ein neues Gerät bitte einen leeren Datenordner wählen.".into(),
            });
        }
        let schutz = schutz::aus_hex(&k.schutz).ok_or_else(|| Fehler::Dienst { grund: "Der Kasten ist beschädigt.".into() })?;
        self.stelle_wurzel_sicher()?;
        let ziel = self.wurzel.join(schutz::DATEI);
        crate::platte::write(&ziel, schutz).map_err(Fehler::datei(&ziel))?;
        Ok(k.zugang)
    }

    /// Öffnet nach der Anmeldung den Zugang aus dem Kasten und legt ihn ab.
    pub fn uebernimm_zugang_aus_kasten(&self, haupt: &Schluessel, versiegelt: &str) -> Ergebnis<Dienstzugang> {
        let kaputt = || Fehler::Dienst { grund: "Der Zugang im Kasten ließ sich nicht öffnen.".into() };
        let klar = krypto::entsiegle(haupt, &schutz::aus_hex(versiegelt).ok_or_else(kaputt)?, b"kaiserreich/geraete/zugang").ok_or_else(kaputt)?;
        let z: Dienstzugang = toml::from_str(&String::from_utf8_lossy(&klar)).map_err(|_| kaputt())?;
        self.speichere_dienstzugang(&z)?;
        Ok(z)
    }

    /// Der Hauptschlüssel der angemeldeten Spielleitung.
    pub fn hauptschluessel(&self) -> Option<Schluessel> {
        let id: SchluesselId = self.schluessel_kennung()?;
        krypto::bekannter_schluessel(&id)
    }
}

/// Die Dateien des gemeinsamen Stands nach einem Abgleich mit `bund`. Was
/// hier nicht zu lesen oder zu groß war, wurde nicht abgeglichen und behält
/// seinen bisherigen Eintrag.
fn gemeinsame_dateien(bisher: &Basis, plan: &Geraeteplan, bund: &Bund) -> BTreeMap<String, String> {
    let mut neu: BTreeMap<String, String> = bund.dateien.iter().map(|(k, e)| (k.clone(), e.teil.clone())).collect();
    for rel in plan.zu_gross.iter().chain(&plan.unlesbar) {
        match bisher.dateien.get(rel) {
            Some(teil) => neu.insert(rel.clone(), teil.clone()),
            None => neu.remove(rel),
        };
    }
    neu
}

/// Zu welchem Arbeitsbereich eine Datei der KI gehört.
fn kibereich(rel: &str) -> Option<Kennung> {
    match rel.split('/').collect::<Vec<_>>()[..] {
        [crate::ki::ordner::ORDNER, "bereiche", b, _, ..] => Kennung::parse(b).ok(),
        _ => None,
    }
}

/// Arbeitsbereiche, zu denen unter diesen gelöschten Dateien welche der KI
/// sind, die nur mit dem ganzen Arbeitsbereich verschwinden. Einzeln löscht
/// die App nur Einträge im Protokoll.
fn geloeschte_kibereiche<'a>(geloescht: impl Iterator<Item = &'a String>) -> Vec<Kennung> {
    let mut alle: Vec<Kennung> = geloescht.filter(|r| r.split('/').nth(3) != Some("protokoll")).filter_map(|r| kibereich(r)).collect();
    alle.dedup();
    alle
}

fn ist_raetselplan(rel: &str) -> bool {
    dateiname_von(rel) == crate::raetsel::PLANDATEI
}

fn dateiname_von(rel: &str) -> String {
    rel.rsplit('/').next().unwrap_or(rel).to_string()
}

/// Was ein Abgleich hier getan hat.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Angewandt {
    pub geholt: Vec<String>,
    pub geloescht: Vec<String>,
    pub konflikte: Vec<String>,
    pub ersetzt: usize,
    /// Arbeitsbereiche, deren Ordner hier umzog: von, nach (0.5.2).
    pub umgezogen: Vec<(String, String)>,
    /// Gelöschte Arbeitsbereiche, zu denen im Papierkorb noch geänderte Artikel
    /// kamen: Name und Anzahl (0.5.2).
    pub nachzuegler: BTreeMap<String, usize>,
    /// Dabei entstand hier eine vereinte oder engere Fassung: Vor dem Senden
    /// noch einmal planen, damit gleich sie hinaufgeht.
    #[serde(skip)]
    pub neu_planen: bool,
}

impl Angewandt {
    /// Was eine weitere Runde desselben Abgleichs tat.
    pub fn nimm_dazu(&mut self, a: Angewandt) {
        self.geholt.extend(a.geholt);
        self.geloescht.extend(a.geloescht);
        self.konflikte.extend(a.konflikte);
        self.ersetzt += a.ersetzt;
        self.umgezogen.extend(a.umgezogen);
        for (name, zahl) in a.nachzuegler {
            *self.nachzuegler.entry(name).or_default() += zahl;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(teil: &str, zeit: u64) -> Eintrag {
        Eintrag { teil: teil.into(), schluessel: String::new(), zeit, groesse: 1 }
    }

    fn lokal(paare: &[(&str, &str, u64)]) -> BTreeMap<String, Lokal> {
        paare.iter().map(|(r, t, z)| (r.to_string(), Lokal { eintrag: e(t, *z), pfad: PathBuf::new(), stand: (0, 0) })).collect()
    }

    fn bund(paare: &[(&str, &str, u64)]) -> Bund {
        Bund { formatversion: 1, dateien: paare.iter().map(|(r, t, z)| (r.to_string(), e(t, *z))).collect(), ..Bund::default() }
    }

    fn basis(paare: &[(&str, &str)]) -> Basis {
        Basis { version: 1, dateien: paare.iter().map(|(r, t)| (r.to_string(), t.to_string())).collect(), ..Basis::default() }
    }

    const A: &str = "W/artikel/a.md";
    const K: &str = "W/kalender.toml";

    /// Ein Gerät mit leerem Datenordner und dem, was der Server hat.
    struct Probe {
        _tmp: tempfile::TempDir,
        d: Datenordner,
        gs: Geraeteschluessel,
        teile: BTreeMap<String, Vec<u8>>,
    }

    impl Probe {
        fn neu() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let d = Datenordner::neu(tmp.path().join("Daten"));
            Self { _tmp: tmp, d, gs: Geraeteschluessel::aus(&Schluessel::neu()), teile: BTreeMap::new() }
        }

        /// Ein Bund des Servers mit diesen Dateien, alle neuer als die hiesigen.
        fn bund(&mut self, dateien: &[(&str, &str)]) -> Bund {
            let mut b = Bund { formatversion: 1, ..Bund::default() };
            for (rel, text) in dateien {
                let (teil, s) = self.gs.teil(text.as_bytes());
                self.teile.insert(teil.clone(), self.gs.verschliesse(text.as_bytes()).1);
                b.dateien.insert(rel.to_string(), Eintrag { teil, schluessel: hex(s.bytes()), zeit: 9_000_000_000, groesse: text.len() as u64 });
            }
            b
        }

        fn gemeinsam(&self, dateien: &[(&str, &str)]) {
            for (rel, text) in dateien {
                self.schreibe(rel, text);
            }
            let dateien = dateien.iter().map(|(r, t)| (r.to_string(), self.gs.teil(t.as_bytes()).0)).collect();
            self.d.speichere_geraetebasis(&Basis { version: 1, dateien, ..Basis::default() }).unwrap();
        }

        fn lies(&self, rel: &str) -> String {
            ablage::lies_text(&self.d.wurzel.join(rel)).unwrap()
        }

        fn schreibe(&self, rel: &str, text: &str) {
            ablage::schreibe_atomar(&self.d.wurzel.join(rel), text.as_bytes()).unwrap();
        }

        fn text(&self, rel: &str) -> String {
            ablage::lies_text(&self.d.wurzel.join(rel)).unwrap()
        }

        /// Verschlüsselt eine Datei mit einem Schlüssel, den hier niemand kennt.
        fn verriegle(&self, rel: &str) -> Vec<u8> {
            let p = self.d.wurzel.join(rel);
            let zu = krypto::verschluessle(&Schluessel::neu(), krypto::zufall(), &std::fs::read(&p).unwrap());
            std::fs::write(&p, &zu).unwrap();
            zu
        }

        fn plan(&self, fern: &Bund) -> Ergebnis<Geraeteplan> {
            self.d.plane_geraeteabgleich(&self.gs, 2, fern, &Wache::default())
        }

        fn wende_an(&self, plan: &Geraeteplan) -> Ergebnis<Angewandt> {
            self.d.wende_geraeteplan_an(plan, 7, &mut |id| Ok(self.teile[id].clone()))
        }
    }

    /// Ein USB-Stick (FAT32) merkt sich Zeiten nur auf zwei Sekunden genau:
    /// Gleich lang und im selben Augenblick noch einmal gespeichert, sieht eine
    /// Datei unverändert aus. Der Abgleich drehte sich dann ohne Ende.
    #[test]
    fn zweimal_im_selben_augenblick_gespeichert_geht_trotzdem_hinauf() {
        for (erst_abgleichen, aus_alter_app) in [(false, false), (true, false), (false, true), (true, true)] {
            let g = Probe::neu();
            let mut dienst = Dienst::default();
            let p = g.d.wurzel.join(A);
            g.schreibe(A, "eins");
            let zeit = std::fs::metadata(&p).unwrap().modified().unwrap();
            if erst_abgleichen {
                dienst.gleiche_ab(&g);
            } else {
                g.plan(&Bund::default()).unwrap();
            }
            // Auch eine Liste aus 0.6.27 heilt sich, sie nennt keine Lesezeit.
            if aus_alter_app {
                let mut i: Index = g.d.lies_geraete(INDEX);
                i.dateien.values_mut().for_each(|e| e.gelesen_ns = 0);
                g.d.schreibe_geraete(INDEX, &i).unwrap();
            }
            g.schreibe(A, "zwei");
            crate::platte::setze_zeit(&p, zeit).unwrap();
            dienst.gleiche_ab(&g);
            assert_eq!(dienst.bund.dateien[A].teil, g.gs.teil(b"zwei").0, "{erst_abgleichen} {aus_alter_app}");
        }
    }

    #[test]
    fn eine_unlesbare_datei_gilt_nicht_als_abgeglichen() {
        for danach in ["alt", "hier geändert"] {
            let mut g = Probe::neu();
            g.gemeinsam(&[(A, "alt")]);
            let fern = g.bund(&[(A, "neu von dort")]);
            g.verriegle(A);
            let p = g.plan(&fern).unwrap();
            assert_eq!(p.unlesbar, vec![A]);
            g.wende_an(&p).unwrap();
            g.d.merke_geraeteabgleich(2, &p, 7).unwrap();

            // Wieder lesbar: Die neue Fassung kommt, oder beide bleiben erhalten.
            g.schreibe(A, danach);
            let p = g.plan(&fern).unwrap();
            if danach == "alt" {
                assert!(p.hochladen.is_empty(), "die alte Fassung ist keine eigene Änderung");
                g.wende_an(&p).unwrap();
                assert_eq!(g.text(A), "neu von dort");
            } else {
                assert_eq!(p.konflikte.len(), 1);
            }
        }
    }

    #[test]
    fn ohne_lesbaren_gemeinsamen_stand_gibt_es_keinen_abgleich() {
        let mut g = Probe::neu();
        g.gemeinsam(&[(A, "alt")]);
        let fern = g.bund(&[(A, "neu von dort")]);
        let p = g.plan(&fern).unwrap();
        let vorher = g.verriegle("geraete/basis.json");
        assert!(g.plan(&fern).is_err());
        assert!(g.wende_an(&p).is_err());
        assert!(g.d.merke_geraeteabgleich(2, &p, 7).is_err());
        assert!(g.d.merke_kasten_gesendet("summe", &Wache::default()).is_err());
        assert_eq!(g.text(A), "alt");
        assert_eq!(std::fs::read(g.d.wurzel.join("geraete/basis.json")).unwrap(), vorher);
    }

    #[test]
    fn unlesbare_listen_werden_nicht_neu_angefangen() {
        for liste in ["geraete/konflikte.json", "geraete/ersetzt.json"] {
            let mut g = Probe::neu();
            let (eins, zwei) = ("W/artikel/eins.md", "W/artikel/zwei.md");
            g.gemeinsam(&[(eins, "1"), (zwei, "2"), (K, "k")]);
            g.schreibe(eins, "1 hier");
            g.schreibe(K, "k hier");
            let fern = g.bund(&[(eins, "1 dort"), (zwei, "2"), (K, "k dort")]);
            g.wende_an(&g.plan(&fern).unwrap()).unwrap();

            g.schreibe(zwei, "2 hier");
            g.schreibe(K, "k wieder hier");
            let fern = g.bund(&[(eins, "1 dort"), (zwei, "2 dort"), (K, "k wieder dort")]);
            let p = g.plan(&fern).unwrap();
            let vorher = g.verriegle(liste);
            assert!(g.wende_an(&p).is_err(), "{liste}");
            assert_eq!(std::fs::read(g.d.wurzel.join(liste)).unwrap(), vorher, "{liste} bleibt");
            assert_eq!(g.text(K), "k wieder hier", "vorher wird nichts geschrieben");
        }
    }

    #[test]
    fn konflikte_aus_zwei_runden_mit_derselben_zeit_bleiben_getrennt() {
        let mut g = Probe::neu();
        let (eins, zwei) = ("W/artikel/eins.md", "W/artikel/zwei.md");
        g.gemeinsam(&[(eins, "1"), (zwei, "2")]);
        g.schreibe(eins, "1 hier");
        g.schreibe(zwei, "2 hier");
        let fern = g.bund(&[(eins, "1 dort"), (zwei, "2")]);
        g.wende_an(&g.plan(&fern).unwrap()).unwrap();
        let fern = g.bund(&[(eins, "1 dort"), (zwei, "2 dort")]);
        g.wende_an(&g.plan(&fern).unwrap()).unwrap();

        let k = g.d.geraetekonflikte();
        assert_eq!(k.len(), 2);
        assert_ne!(k[0].id, k[1].id);
        let z = k.iter().find(|k| k.pfad == zwei).unwrap();
        g.d.loese_geraetekonflikt(&z.id, Some(&z.fern)).unwrap();
        assert_eq!((g.text(eins), g.text(zwei)), ("1 hier".into(), "2 dort".into()));
        assert_eq!(g.d.geraetekonflikte()[0].pfad, eins, "der andere wartet weiter");
    }

    #[test]
    fn nach_einem_abbruch_steht_die_aeltere_fassung_in_der_liste() {
        let mut g = Probe::neu();
        let z = "W/zuletzt.toml";
        g.gemeinsam(&[(K, "k"), (z, "z")]);
        g.schreibe(K, "k hier");
        let fern = g.bund(&[(K, "k dort"), (z, "z dort")]);
        let p = g.plan(&fern).unwrap();
        assert_eq!(p.ersetzt_hier, vec![K]);
        // Nach dem ersten Teil reißt die Verbindung ab.
        let mut n = 0;
        let r = g.d.wende_geraeteplan_an(&p, 7, &mut |id| {
            n += 1;
            if n > 1 { Err(Fehler::ServerWeg { grund: "abgerissen".into() }) } else { Ok(g.teile[id].clone()) }
        });
        assert!(r.is_err());
        assert_eq!(g.text(K), "k dort");
        g.wende_an(&g.plan(&fern).unwrap()).unwrap();
        let e = g.d.geraete_ersetzt();
        assert_eq!(e.iter().map(|e| e.pfad.as_str()).collect::<Vec<_>>(), [K]);
        assert_eq!(g.text(&e[0].ablage), "k hier");
    }

    #[test]
    fn sperren_waehrend_des_holens_ueberschreibt_nichts() {
        // Mit und ohne gemeinsamen Stand (der erste Abgleich eines Geräts).
        for erster in [false, true] {
            let mut g = Probe::neu();
            let (id, s) = (krypto::zufall(), Schluessel::neu());
            let oeffne = |g: &Probe| {
                krypto::merke_schluessel(id, s.clone());
                krypto::verschluessle_unter(&g.d.wurzel, id);
            };
            oeffne(&g);
            if !erster {
                g.gemeinsam(&[(K, "k")]);
            }
            g.schreibe(K, "k hier");
            let z = "W/zuletzt.toml";
            let fern = g.bund(&[(A, "a dort"), (K, "k dort"), (z, "z dort")]);
            let p = g.plan(&fern).unwrap();
            assert_eq!(p.ersetzt_hier, vec![K]);
            let vorher = std::fs::read(g.d.wurzel.join(K)).unwrap();
            // Gesperrt wird, während der Teil für K kommt; A ist dann schon da.
            let k_teil = &fern.dateien[K].teil;
            let r = g.d.wende_geraeteplan_an(&p, 7, &mut |teil| {
                if teil == k_teil {
                    krypto::vergiss_schluessel(id);
                }
                Ok(g.teile[teil].clone())
            });
            assert!(matches!(r, Err(Fehler::Gesperrt)), "{r:?}");
            assert_eq!(std::fs::read(g.d.wurzel.join(K)).unwrap(), vorher, "die eigene Fassung bleibt");
            assert!(krypto::datei_ist_verschluesselt(&g.d.wurzel.join(A)));
            assert!(!g.d.wurzel.join(z).exists());
            // Schon vor dem Anwenden gesperrt: Es wird nichts geschrieben.
            assert!(matches!(g.wende_an(&p), Err(Fehler::Gesperrt)));
            assert!(!g.d.wurzel.join(z).exists());

            // Nach der Anmeldung geht es weiter, und die eigene Fassung bleibt auffindbar.
            oeffne(&g);
            g.wende_an(&g.plan(&fern).unwrap()).unwrap();
            assert_eq!(g.text(K), "k dort");
            let e = g.d.geraete_ersetzt();
            assert_eq!(e.len(), 1);
            assert_eq!(g.text(&e[0].ablage), "k hier");
            krypto::vergiss_schluessel(id);
        }
    }

    /// Die Schutzdatei verlangt Verschlüsselung, der Schlüssel ist aber schon
    /// vergessen: Auch der erste Abgleich schreibt dann nichts, schon gar nicht offen.
    #[test]
    fn gesperrt_schreibt_auch_der_erste_abgleich_nichts() {
        let mut g = Probe::neu();
        let (a, _) = g.d.richte_schutz_ein_mit("Probe Passwort 1", Kosten::PROBE, Kosten::PROBE).unwrap();
        g.d.schliesse_auf(&a);
        g.d.setze_verschluesselung(&a, true, &mut |_, _| {}).unwrap();
        let fern = g.bund(&[(A, "a dort"), (K, "k dort")]);
        g.d.schliesse_ab();
        assert!(matches!(g.plan(&fern), Err(Fehler::Gesperrt)));
        assert!(!g.d.wurzel.join("geraete").exists(), "auch kein Verzeichnis der Dateien");

        g.d.schliesse_auf(&schutz::Anmeldung { verschluesselung: true, ..a });
        let p = g.plan(&fern).unwrap();
        g.d.schliesse_ab();
        assert!(matches!(g.wende_an(&p), Err(Fehler::Gesperrt)));
        assert!(matches!(g.d.merke_geraeteabgleich(2, &p, 7), Err(Fehler::Gesperrt)));
        assert!(matches!(g.d.merke_kasten_gesendet("x", &Wache::default()), Err(Fehler::Gesperrt)));
        assert!(!g.d.wurzel.join("W").exists());
    }

    /// Geholt wird ohne die Schreibsperre, geschrieben nur mit ihr; wer
    /// sperrt, wartet also nie auf den Server.
    #[test]
    fn beim_holen_ist_die_schreibsperre_frei_und_ein_neuer_lauf_beendet_den_abgleich() {
        let mut g = Probe::neu();
        let z = "W/zuletzt.toml";
        let fern = g.bund(&[(K, "k dort"), (z, "z dort")]);
        let (sperre, lauf) = (Arc::new(Mutex::new(())), Arc::new(AtomicU64::new(0)));
        let p = g.d.plane_geraeteabgleich(&g.gs, 2, &fern, &Wache::neu(sperre.clone(), lauf.clone())).unwrap();
        let mut n = 0;
        let r = g.d.wende_geraeteplan_an(&p, 7, &mut |id| {
            assert!(sperre.try_lock().is_ok(), "beim Holen ist sie frei");
            n += 1;
            if n == 2 {
                lauf.fetch_add(1, Ordering::SeqCst);
            }
            Ok(g.teile[id].clone())
        });
        assert!(matches!(r, Err(Fehler::Abgebrochen)));
        assert_eq!(g.text(K), "k dort");
        assert!(!g.d.wurzel.join(z).exists());
        assert!(!g.d.geraeteabgleich_eingerichtet(), "nicht als fertig vermerkt");

        // Hält jemand die Schreibsperre, wartet der Abgleich vor der Datei.
        let p = g.d.plane_geraeteabgleich(&g.gs, 2, &fern, &Wache::neu(sperre.clone(), lauf.clone())).unwrap();
        let halt = sperre.lock().unwrap();
        std::thread::scope(|s| {
            let f = s.spawn(|| g.wende_an(&p));
            std::thread::sleep(std::time::Duration::from_millis(80));
            assert!(!g.d.wurzel.join(z).exists());
            // Während er wartet, wird gesperrt: Danach schreibt er nichts mehr.
            lauf.fetch_add(1, Ordering::SeqCst);
            drop(halt);
            assert!(matches!(f.join().unwrap(), Err(Fehler::Abgebrochen)));
        });
        assert!(!g.d.wurzel.join(z).exists());
    }

    #[test]
    fn ein_geloester_konflikt_kommt_nach_dem_abgleich_nicht_wieder() {
        let mut g = Probe::neu();
        let (eins, zwei) = ("W/artikel/eins.md", "W/artikel/zwei.md");
        g.gemeinsam(&[(eins, "1"), (zwei, "2")]);
        g.schreibe(eins, "1 hier");
        let fern = g.bund(&[(eins, "1 dort"), (zwei, "2")]);
        g.wende_an(&g.plan(&fern).unwrap()).unwrap();
        g.schreibe(zwei, "2 hier");
        let fern = g.bund(&[(eins, "1 dort"), (zwei, "2 dort")]);
        let p = g.plan(&fern).unwrap();
        // Während die andere Fassung kommt, wird der erste Konflikt gelöst.
        g.d.wende_geraeteplan_an(&p, 8, &mut |id| {
            let k = g.d.geraetekonflikte().into_iter().find(|k| k.pfad == eins).unwrap();
            g.d.loese_geraetekonflikt(&k.id, None).unwrap();
            Ok(g.teile[id].clone())
        })
        .unwrap();
        assert_eq!(g.d.geraetekonflikte().iter().map(|k| k.pfad.as_str()).collect::<Vec<_>>(), [zwei]);
    }

    fn artikel(sicht: &str, text: &str) -> String {
        format!("---\nkaiserreich: 1\nid: hafen0001\ntitel: Hafen\ntyp: welt\nsicht: {sicht}\nerstellt: \"2026-01-01T00:00:00Z\"\ngeaendert: \"2026-01-02T00:00:00Z\"\n---\n\n{text}\n")
    }

    /// Alle Artikeldateien dieses Geräts.
    fn artikeldateien(g: &Probe) -> Vec<String> {
        archiv::sammle(&g.d.wurzel, &|_| false).unwrap().into_iter().map(|d| d.rel).filter(|r| ist_artikel(r)).collect()
    }

    /// Neue Plätze für `HAFEN`: vor und hinter dem alten Namen, in einem
    /// anderen Ordner und nur in anderer Schreibweise.
    const HAFEN: &str = "W/artikel/Orte/Hafen.md";
    const NEUE_PLAETZE: [&str; 5] = ["W/artikel/Orte/Anleger.md", "W/artikel/Orte/Zollhafen.md", "W/artikel/Karten/Hafen.md", "W/artikel/Orte/hafen.md", "W/artikel/Hafen.md"];

    #[test]
    fn dort_umbenannt_hier_geaendert_ist_ein_konflikt_desselben_artikels() {
        for neu in NEUE_PLAETZE {
            let mut g = Probe::neu();
            g.gemeinsam(&[(HAFEN, &artikel("alle", "Alt."))]);
            let (dort, hier) = (artikel("spielleiter", "Dort umbenannt."), artikel("alle", "Hier geändert."));
            let fern = g.bund(&[(neu, &dort)]);
            g.schreibe(HAFEN, &hier);
            let p = g.plan(&fern).unwrap();
            let a = g.wende_an(&p).unwrap();
            assert_eq!((a.konflikte.as_slice(), a.neu_planen), ([HAFEN.to_string()].as_slice(), true), "{neu}");
            assert_eq!(artikeldateien(&g), [HAFEN], "{neu}: nur eine Datei je Kennung");
            let jetzt = crate::artikel::Artikel::lies(&g.text(HAFEN)).unwrap();
            assert_eq!((jetzt.kopf.sicht, jetzt.absaetze[0].text.as_str()), (crate::sicht::Sicht::Spielleiter, "Hier geändert."), "{neu}");
            let k = g.d.geraetekonflikte();
            assert_eq!((k.len(), k[0].fern.as_str(), k[0].hier.as_deref()), (1, dort.as_str(), Some(hier.as_str())), "{neu}");
            // Danach steht der Artikel auch auf dem Server nur einmal.
            let p = g.plan(&fern).unwrap();
            assert!(p.holen.is_empty() && p.konflikte.is_empty(), "{neu}: {p:?}");
            assert_eq!(p.neu.dateien.keys().collect::<Vec<_>>(), [HAFEN], "{neu}");
            // Die Wahl der anderen Fassung lässt es bei einer Datei.
            assert!(g.d.loese_geraetekonflikt(&k[0].id, Some(&k[0].fern)).unwrap().is_some());
            assert_eq!((artikeldateien(&g), g.text(HAFEN)), (vec![HAFEN.to_string()], dort), "{neu}");
        }
    }

    #[test]
    fn hier_umbenannt_dort_geaendert_ist_ein_konflikt_desselben_artikels() {
        for neu in NEUE_PLAETZE {
            let mut g = Probe::neu();
            g.gemeinsam(&[(HAFEN, &artikel("alle", "Alt."))]);
            let (dort, hier) = (artikel("alle", "Dort geändert."), artikel("spielleiter", "Hier umbenannt."));
            let fern = g.bund(&[(HAFEN, &dort)]);
            std::fs::remove_file(g.d.wurzel.join(HAFEN)).unwrap();
            g.schreibe(neu, &hier);
            for runde in 0..2 {
                let p = g.plan(&fern).unwrap();
                let a = g.wende_an(&p).unwrap();
                assert_eq!(artikeldateien(&g), [neu], "{neu} {runde}");
                assert_eq!(g.text(neu), hier, "{neu}: der Artikel bleibt geheim");
                assert_eq!(a.neu_planen, runde == 0 , "{neu}");
            }
            let k = g.d.geraetekonflikte();
            assert_eq!((k.len(), k[0].fern.as_str()), (1, dort.as_str()), "{neu}");
            assert_eq!(g.plan(&fern).unwrap().neu.dateien.keys().collect::<Vec<_>>(), [neu], "{neu}");
        }
    }

    #[test]
    fn auf_beiden_seiten_anders_umbenannt_bleibt_ein_artikel() {
        for (a, b) in [(0, 1), (1, 0), (2, 3), (3, 4)] {
            let (dort, hier) = (NEUE_PLAETZE[a], NEUE_PLAETZE[b]);
            let mut g = Probe::neu();
            g.gemeinsam(&[(HAFEN, &artikel("alle", "Alt."))]);
            let fern = g.bund(&[(dort, &artikel("spielleiter", "Dort."))]);
            std::fs::remove_file(g.d.wurzel.join(HAFEN)).unwrap();
            g.schreibe(hier, &artikel("alle", "Hier."));
            let p = g.plan(&fern).unwrap();
            g.wende_an(&p).unwrap();
            assert_eq!(artikeldateien(&g), [hier]);
            assert!(g.text(hier).contains("sicht: spielleiter"), "{dort} {hier}");
            // Umgezogen, während der Konflikt wartet: Er findet den Artikel.
            let k = g.d.geraetekonflikte().remove(0);
            g.schreibe("W/artikel/Neuer Ort.md", &g.text(hier));
            std::fs::remove_file(g.d.wurzel.join(hier)).unwrap();
            assert_eq!(g.d.loese_geraetekonflikt(&k.id, None).unwrap().as_deref(), Some("W/artikel/Neuer Ort.md"));
            assert_eq!(artikeldateien(&g), ["W/artikel/Neuer Ort.md"]);
            assert!(g.text("W/artikel/Neuer Ort.md").contains("sicht: alle"), "die eigene Fassung gilt wieder ganz");
        }
    }

    #[test]
    fn ein_blosser_umzug_geht_ohne_konflikt_hinueber() {
        for neu in NEUE_PLAETZE {
            let mut g = Probe::neu();
            g.gemeinsam(&[(HAFEN, &artikel("alle", "Alt."))]);
            let dort = artikel("spielleiter", "Neu.");
            let fern = g.bund(&[(neu, &dort)]);
            let p = g.plan(&fern).unwrap();
            let a = g.wende_an(&p).unwrap();
            assert_eq!((a.konflikte.len(), a.neu_planen, artikeldateien(&g)), (0, false, vec![neu.to_string()]));
            assert_eq!(g.text(neu), dort);
            assert!(g.plan(&fern).unwrap().ist_leer(), "{neu}");
        }
    }

    #[test]
    fn ein_bild_in_neuer_schreibweise_bleibt_da() {
        let mut g = Probe::neu();
        g.gemeinsam(&[("W/medien/Hafen.png", "bild")]);
        let fern = g.bund(&[("W/medien/hafen.png", "bild")]);
        let p = g.plan(&fern).unwrap();
        g.wende_an(&p).unwrap();
        assert_eq!(archiv::sammle(&g.d.wurzel.join("W"), &|_| false).unwrap().iter().map(|d| d.rel.as_str()).collect::<Vec<_>>(), ["medien/hafen.png"]);
        assert!(g.plan(&fern).unwrap().ist_leer());
    }

    /// Dort liegt am alten Platz inzwischen ein anderer Artikel.
    #[test]
    fn verschiedene_artikel_am_selben_platz_sind_kein_konflikt() {
        let mut g = Probe::neu();
        g.gemeinsam(&[(HAFEN, &artikel("alle", "Alt."))]);
        let anderer = artikel("alle", "Ein anderer.").replace("hafen0001", "kran00001");
        let fern = g.bund(&[(HAFEN, &anderer), (NEUE_PLAETZE[0], &artikel("spielleiter", "Umgezogen."))]);
        g.schreibe(HAFEN, &artikel("alle", "Hier geändert."));
        let p = g.plan(&fern).unwrap();
        g.wende_an(&p).unwrap();
        assert_eq!(artikeldateien(&g), ["W/artikel/Orte/Hafen (2).md", HAFEN]);
        assert_eq!(g.text("W/artikel/Orte/Hafen (2).md"), anderer);
        assert!(g.text(HAFEN).contains("sicht: spielleiter") && g.text(HAFEN).contains("Hier geändert."));
        assert_eq!(g.d.geraetekonflikte().len(), 1);
    }

    /// Zwei verschiedene Artikel, deren Dateinamen sich nur in Groß und Klein
    /// unterscheiden, auf jedem Gerät einer: Beide bleiben.
    #[test]
    fn verschiedene_artikel_in_anderer_schreibweise_bleiben_beide() {
        const EINS: &str = "W/artikel/Orte/Eins.md";
        let neuer = artikel("alle", "Ein neuer.").replace("hafen0001", "neuer0001");
        for (dort, hier) in [("haus am See", "Haus am See"), ("Haus am See", "haus am see"), ("Haus am See", "Haus am See")] {
            let (dort, hier) = (format!("W/artikel/Orte/{dort}.md"), format!("W/artikel/Orte/{hier}.md"));
            for fall in ["umbenannt und geändert", "umbenannt", "beide neu"] {
                let mut g = Probe::neu();
                let alt = artikel("alle", "Alt.");
                g.gemeinsam(&[(EINS, alt.as_str())][..usize::from(fall != "beide neu")]);
                let fern = g.bund(&[(&dort, &alt)]);
                g.schreibe(&hier, &neuer);
                if fall == "umbenannt und geändert" {
                    g.schreibe(EINS, &artikel("alle", "Hier geändert."));
                }
                for runde in 0..3 {
                    let p = g.plan(&fern).unwrap();
                    g.wende_an(&p).unwrap();
                    assert_eq!(g.text(&hier), neuer, "{fall} {dort} {hier} {runde}: der neue Artikel bleibt");
                }
                let texte: Vec<String> = artikeldateien(&g).iter().map(|r| g.text(r)).collect();
                assert_eq!(texte.len(), 2, "{fall} {dort} {hier}: {:?}", artikeldateien(&g));
                let erwartet = if fall == "umbenannt und geändert" { artikel("alle", "Hier geändert.") } else { alt };
                assert!(texte.contains(&erwartet), "{fall} {dort} {hier}");
                assert_eq!(g.d.geraetekonflikte().len(), usize::from(fall == "umbenannt und geändert"), "{fall}");
                // Der Server bekommt danach genau das, was hier liegt.
                assert_eq!(g.plan(&fern).unwrap().neu.dateien.keys().cloned().collect::<Vec<_>>(), artikeldateien(&g), "{fall}");
            }
        }
    }

    /// Dort gelöscht oder umbenannt, und ein anderer Artikel trägt den Namen
    /// jetzt in anderer Schreibweise.
    #[test]
    fn ein_frei_gewordener_name_in_anderer_schreibweise_wird_uebernommen() {
        for umgezogen in [false, true] {
            let mut g = Probe::neu();
            let alt = artikel("alle", "Alt.");
            g.gemeinsam(&[(HAFEN, &alt)]);
            let anderer = artikel("alle", "Ein anderer.").replace("hafen0001", "kran00001");
            let mut dort = vec![("W/artikel/Orte/hafen.md", anderer.as_str())];
            if umgezogen {
                dort.push(("W/artikel/Orte/zoll.md", &alt));
            }
            let fern = g.bund(&dort);
            let p = g.plan(&fern).unwrap();
            g.wende_an(&p).unwrap();
            assert_eq!(artikeldateien(&g), dort.iter().map(|d| d.0.to_string()).collect::<Vec<_>>());
            assert_eq!(g.text("W/artikel/Orte/hafen.md"), anderer);
            assert!(g.d.geraetekonflikte().is_empty() && g.plan(&fern).unwrap().ist_leer(), "{umgezogen}");
        }
    }

    #[test]
    fn ein_eigenes_bild_in_anderer_schreibweise_wird_nicht_ueberschrieben() {
        let mut g = Probe::neu();
        g.gemeinsam(&[(K, "k")]);
        g.schreibe("W/medien/Hafen.png", "eigenes");
        let fern = g.bund(&[(K, "k"), ("W/medien/hafen.png", "von dort")]);
        let p = g.plan(&fern).unwrap();
        g.wende_an(&p).unwrap();
        assert_eq!(g.text("W/medien/Hafen.png"), "eigenes");
        if cfg!(windows) {
            let e = g.d.geraete_ersetzt();
            assert_eq!(e.iter().map(|e| g.text(&e.ablage)).collect::<Vec<_>>(), ["von dort"], "die andere Fassung liegt bei den ersetzten");
        }
    }

    /// Ein Server für mehrere Geräte mit demselben Schlüssel.
    #[derive(Default, Clone)]
    struct Dienst {
        bund: Bund,
        teile: BTreeMap<String, Vec<u8>>,
        version: u64,
    }

    impl Dienst {
        /// Ein ganzer Abgleich wie in der App. Liefert, ob sich dabei auf dem
        /// Gerät oder auf dem Server etwas bewegt hat.
        fn gleiche_ab(&mut self, p: &Probe) -> bool {
            let mut bewegt = false;
            for _ in 0..6 {
                let plan = p.d.plane_geraeteabgleich(&p.gs, self.version, &self.bund, &Wache::default()).unwrap();
                bewegt |= !plan.ist_leer();
                if p.d.wende_geraeteplan_an(&plan, 7, &mut |id| Ok(self.teile[id].clone())).unwrap().neu_planen {
                    continue;
                }
                let teile: Ergebnis<Vec<_>> = plan.hochladen.iter().map(|(rel, e)| Ok((e.teil.clone(), p.d.geraeteteil(&p.gs, rel, e)?))).collect();
                match teile {
                    Err(Fehler::TeilGeaendert(_)) => continue,
                    t => self.teile.extend(t.unwrap()),
                }
                if plan.aendert_fern() {
                    self.version += 1;
                    self.bund = plan.neu.clone();
                }
                p.d.merke_geraeteabgleich(self.version, &plan, 7).unwrap();
                return bewegt;
            }
            panic!("Das Gerät kommt nicht zur Ruhe");
        }
    }

    impl Dienst {
        /// Der Bund kommt an, die Antwort nicht.
        fn antwort_geht_verloren(&mut self, p: &Probe) {
            let plan = p.d.plane_geraeteabgleich(&p.gs, self.version, &self.bund, &Wache::default()).unwrap();
            assert!(plan.aendert_fern());
            assert!(!p.d.wende_geraeteplan_an(&plan, 7, &mut |id| Ok(self.teile[id].clone())).unwrap().neu_planen);
            for (rel, e) in &plan.hochladen {
                self.teile.insert(e.teil.clone(), p.d.geraeteteil(&p.gs, rel, e).unwrap());
            }
            p.d.merke_unterwegs(&plan).unwrap();
            self.version += 1;
            self.bund = plan.neu.clone();
        }
    }

    #[test]
    fn nach_verlorener_antwort_bleibt_was_seither_hier_entstand() {
        let [a, b] = zwei_geraete();
        let mut s = Dienst::default();
        let haus = "W/artikel/Haus.md";
        a.schreibe(haus, &artikel("alle", "eins"));
        s.gleiche_ab(&a);
        s.gleiche_ab(&b);
        // Beide ändern: B hat danach die Wahl.
        a.schreibe(haus, &artikel("alle", "von A"));
        s.gleiche_ab(&a);
        b.schreibe(haus, &artikel("alle", "von B"));
        let plan = b.d.plane_geraeteabgleich(&b.gs, s.version, &s.bund, &Wache::default()).unwrap();
        b.d.wende_geraeteplan_an(&plan, 7, &mut |id| Ok(s.teile[id].clone())).unwrap();
        if plan.konflikte.is_empty() { panic!("kein Konflikt") }
        s.antwort_geht_verloren(&b);
        // Erst danach fällt die Wahl auf die Fassung von A.
        let k = b.d.geraetekonflikte().remove(0);
        b.d.loese_geraetekonflikt(&k.id, Some(&k.fern)).unwrap();
        s.gleiche_ab(&b);
        s.gleiche_ab(&a);
        for g in [&a, &b] {
            assert!(g.text(haus).contains("von A"), "die gewählte Fassung gilt: {}", g.text(haus));
            assert!(g.d.geraetekonflikte().is_empty());
        }
    }

    #[test]
    fn nach_verlorener_antwort_gibt_es_keinen_konflikt_mit_sich_selbst() {
        let [a, b] = zwei_geraete();
        let mut s = Dienst::default();
        let haus = "W/artikel/Haus.md";
        a.schreibe(haus, &artikel("alle", "eins"));
        s.gleiche_ab(&a);
        a.schreibe(haus, &artikel("alle", "zwei"));
        s.antwort_geht_verloren(&a);
        // Ein anderes Gerät kommt dazwischen, der eigene Bund steht nur noch im Verlauf.
        b.schreibe("W/zuletzt.toml", "von B");
        s.gleiche_ab(&b);
        a.schreibe(haus, &artikel("alle", "drei"));
        s.gleiche_ab(&a);
        s.gleiche_ab(&b);
        for g in [&a, &b] {
            assert!(g.text(haus).contains("drei"));
            assert!(g.d.geraetekonflikte().is_empty(), "kein Konflikt mit der eigenen Fassung");
        }
        assert!(a.d.geraetebasis().unterwegs.is_none());
    }

    /// Zwei Geräte mit demselben Schlüssel.
    fn zwei_geraete() -> [Probe; 2] {
        let a = Probe::neu();
        let b = Probe { gs: a.gs.clone(), ..Probe::neu() };
        [a, b]
    }

    fn benenne_um(g: &Probe, von: &str, nach: &str) {
        std::fs::rename(g.d.wurzel.join(von), g.d.wurzel.join(nach)).unwrap();
    }

    /// Derselbe Ordner heißt auf einem Gerät „NPC“, auf dem anderen „npc“, und
    /// zwei Artikel tauschen ihre Namen: Beide bleiben, ohne Konflikt.
    #[test]
    fn getauschte_namen_in_verschieden_geschriebenen_ordnern() {
        for (hier, dort) in [("NPC", "npc"), ("npc", "NPC")] {
            for geaendert in [false, true] {
                let [eins, zwei] = zwei_geraete();
                let mut dienst = Dienst::default();
                let (a, b) = (artikel("alle", "Artikel A."), artikel("alle", "Der Artikel B.").replace("hafen0001", "kran00001"));
                let pfad = |ordner: &str, name: &str| format!("W/artikel/{ordner}/{name}.md");
                eins.schreibe(&pfad(hier, "Wache"), &a);
                eins.schreibe(&pfad(hier, "Wache (2)"), &b);
                std::fs::create_dir_all(zwei.d.wurzel.join("W/artikel").join(dort)).unwrap();
                for g in [&eins, &zwei, &eins, &zwei] {
                    dienst.gleiche_ab(g);
                }
                benenne_um(&eins, &pfad(hier, "Wache"), &pfad(hier, "x"));
                benenne_um(&eins, &pfad(hier, "Wache (2)"), &pfad(hier, "Wache"));
                benenne_um(&eins, &pfad(hier, "x"), &pfad(hier, "Wache (2)"));
                let a = if geaendert { artikel("alle", "Artikel A, dazu geändert.") } else { a };
                eins.schreibe(&pfad(hier, "Wache (2)"), &a);
                for g in [&eins, &zwei, &eins, &zwei] {
                    dienst.gleiche_ab(g);
                }
                for (g, ordner) in [(&eins, hier), (&zwei, dort)] {
                    assert_eq!(artikeldateien(g), [pfad(ordner, "Wache (2)"), pfad(ordner, "Wache")], "{hier} {geaendert}: der Ordner behält seine Schreibweise");
                    assert_eq!((g.text(&pfad(ordner, "Wache")), g.text(&pfad(ordner, "Wache (2)"))), (b.clone(), a.clone()), "{hier} {geaendert}");
                    assert!(g.d.geraetekonflikte().is_empty(), "{hier} {geaendert}");
                }
            }
        }
    }

    /// Verschieden geschriebene Ordner: Nach einer Runde bewegt sich nichts
    /// mehr, und eine Umbenennung bleibt bestehen.
    #[test]
    fn verschieden_geschriebene_ordner_kommen_zur_ruhe() {
        let [eins, zwei] = zwei_geraete();
        let mut dienst = Dienst::default();
        eins.schreibe("W/artikel/Lebewesen/NPC/Wache.md", &artikel("alle", "Wache."));
        eins.schreibe("W/medien/Bilder/a.png", "bild a");
        zwei.schreibe("W/artikel/lebewesen/npc/Koch.md", &artikel("alle", "Der Koch.").replace("hafen0001", "koch00001"));
        zwei.schreibe("W/medien/bilder/b.png", "ein bild b");
        let ruhig = |dienst: &mut Dienst| {
            for g in [&eins, &zwei, &eins] {
                dienst.gleiche_ab(g);
            }
            for g in [&eins, &zwei, &eins, &zwei] {
                assert!(!dienst.gleiche_ab(g), "ohne Änderung bewegt sich nichts");
            }
        };
        ruhig(&mut dienst);
        assert_eq!(artikeldateien(&eins), ["W/artikel/Lebewesen/NPC/Koch.md", "W/artikel/Lebewesen/NPC/Wache.md"]);
        assert_eq!(artikeldateien(&zwei), ["W/artikel/lebewesen/npc/Koch.md", "W/artikel/lebewesen/npc/Wache.md"]);
        assert_eq!((eins.text("W/medien/Bilder/b.png"), zwei.text("W/medien/bilder/a.png")), ("ein bild b".into(), "bild a".into()));

        // Umbenannt, einmal ganz und einmal nur in Groß und Klein.
        benenne_um(&eins, "W/artikel/Lebewesen/NPC/Wache.md", "W/artikel/Lebewesen/NPC/Zofe.md");
        benenne_um(&zwei, "W/artikel/lebewesen/npc/Koch.md", "W/artikel/lebewesen/npc/koch.md");
        ruhig(&mut dienst);
        assert_eq!(artikeldateien(&eins), ["W/artikel/Lebewesen/NPC/Zofe.md", "W/artikel/Lebewesen/NPC/koch.md"]);
        assert_eq!(artikeldateien(&zwei), ["W/artikel/lebewesen/npc/Zofe.md", "W/artikel/lebewesen/npc/koch.md"]);
        assert!(eins.d.geraetekonflikte().is_empty() && zwei.d.geraetekonflikte().is_empty());

        // Gelöscht wird auch im anders geschriebenen Ordner.
        std::fs::remove_file(eins.d.wurzel.join("W/artikel/Lebewesen/NPC/koch.md")).unwrap();
        ruhig(&mut dienst);
        assert_eq!(artikeldateien(&zwei), ["W/artikel/lebewesen/npc/Zofe.md"]);
    }

    /// Ein Stand, in dem derselbe Ordner schon zweimal vorkommt, mit zwei
    /// Artikeln am selben Platz: Beide kommen an, danach ist Ruhe.
    #[test]
    fn ein_doppelt_geschriebener_ordner_auf_dem_server_verliert_nichts() {
        let (a, b) = (artikel("alle", "Artikel A."), artikel("alle", "Der Artikel B.").replace("hafen0001", "kran00001"));
        for vorhanden in [None, Some("NPC"), Some("npc")] {
            let mut g = Probe::neu();
            if let Some(o) = vorhanden {
                std::fs::create_dir_all(g.d.wurzel.join("W/artikel").join(o)).unwrap();
            }
            let bund = g.bund(&[("W/artikel/NPC/Wache.md", &a), ("W/artikel/npc/Wache.md", &b)]);
            let mut dienst = Dienst { bund, teile: g.teile.clone(), version: 1 };
            dienst.gleiche_ab(&g);
            let texte: BTreeSet<String> = artikeldateien(&g).iter().map(|r| g.text(r)).collect();
            assert_eq!(texte, BTreeSet::from([a.clone(), b.clone()]), "{vorhanden:?}");
            assert!(!dienst.gleiche_ab(&g), "{vorhanden:?}");
        }
    }

    /// Dateien ohne lesbaren Kopf: Unterscheidet sich nur die Schreibweise des
    /// Namens, wartet die andere Fassung wie bei gleichem Namen.
    #[test]
    fn ohne_kennung_wird_in_anderer_schreibweise_nichts_ueberschrieben() {
        for dort in ["W/artikel/Haus.md", "W/artikel/haus.md"] {
            let mut g = Probe::neu();
            g.gemeinsam(&[(K, "k")]);
            g.schreibe("W/artikel/Haus.md", "Von Hand abgelegt.");
            let bund = g.bund(&[(K, "k"), (dort, "Etwas anderes von dort.")]);
            let mut dienst = Dienst { bund, teile: g.teile.clone(), version: 2 };
            dienst.gleiche_ab(&g);
            assert_eq!(g.text("W/artikel/Haus.md"), "Von Hand abgelegt.", "{dort}");
            if cfg!(windows) {
                assert_eq!(artikeldateien(&g), ["W/artikel/Haus.md"], "{dort}");
                let k = g.d.geraetekonflikte();
                assert_eq!(k.iter().map(|k| (k.pfad.as_str(), k.fern.as_str())).collect::<Vec<_>>(), [("W/artikel/Haus.md", "Etwas anderes von dort.")], "{dort}");
            }
            assert!(!dienst.gleiche_ab(&g), "{dort}");
        }
    }

    /// Zwei Geräte legen an, ändern, benennen um und tauschen Namen, wie es
    /// kommt, auch auf Namen, die sich nur in Groß und Klein unterscheiden. In
    /// jedem zweiten Lauf schreibt das zweite Gerät auch den Ordner anders.
    /// Kein Artikel und keine Fassung verschwindet spurlos.
    #[test]
    fn zwei_geraete_verlieren_im_zufallslauf_keinen_artikel() {
        const NAMEN: [&str; 9] = ["Haus", "haus", "HAUS", "Orte/Haus", "Orte/haus", "Orte/Turm", "Turm", "turm", "Haus (2)"];
        for lauf in 0..12u64 {
            let mut zustand = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(lauf + 1);
            let mut wuerfel = |n: usize| {
                zustand ^= zustand << 13;
                zustand ^= zustand >> 7;
                zustand ^= zustand << 17;
                (zustand >> 20) as usize % n
            };
            let geraete = zwei_geraete();
            let ordner = ["Orte", if lauf % 2 == 0 { "Orte" } else { "orte" }];
            let mut dienst = Dienst::default();
            // Je Artikel die letzte Fassung, die auf jedem Gerät entstand.
            let mut letzte: BTreeMap<(String, usize), String> = BTreeMap::new();
            let mut nr = 0;
            // Jede ist verschieden lang: Zwei im selben Augenblick geschriebene
            // unterscheiden sich sonst weder in Größe noch in Zeit.
            let fassung = |nr: usize| format!("Fassung {nr}.{}", "x".repeat(nr));
            let kennung_in = |t: &str| artikelkennung(t).unwrap().to_string();
            for runde in 0..40 {
                let g = wuerfel(2);
                for _ in 0..1 + wuerfel(3) {
                    nr += 1;
                    let da = artikeldateien(&geraete[g]);
                    let ziel = format!("W/artikel/{}.md", NAMEN[wuerfel(NAMEN.len())].replace("Orte", ordner[g]));
                    let frei = !geraete[g].d.wurzel.join(&ziel).exists();
                    if da.len() < 3 || wuerfel(4) == 0 {
                        if frei {
                            let t = artikel("alle", &fassung(nr)).replace("hafen0001", &format!("artikel{nr:04}"));
                            letzte.insert((kennung_in(&t), g), t.clone());
                            geraete[g].schreibe(&ziel, &t);
                        }
                        continue;
                    }
                    let alt = &da[wuerfel(da.len())];
                    let anderer = &da[wuerfel(da.len())];
                    if alt != anderer && wuerfel(4) == 0 {
                        for (von, nach) in [(alt.as_str(), "W/tausch"), (anderer, alt), ("W/tausch", anderer)] {
                            benenne_um(&geraete[g], von, nach);
                        }
                        continue;
                    }
                    let kennung = kennung_in(&geraete[g].text(alt));
                    let t = artikel("alle", &fassung(nr)).replace("hafen0001", &kennung);
                    let nur_schreibweise = dieselbe_datei(&geraete[g].d.wurzel.join(alt), &geraete[g].d.wurzel.join(&ziel));
                    let um = wuerfel(2) == 0 && (frei || nur_schreibweise);
                    if um {
                        std::fs::remove_file(geraete[g].d.wurzel.join(alt)).unwrap();
                    }
                    geraete[g].schreibe(if um { &ziel } else { alt }, &t);
                    letzte.insert((kennung, g), t);
                }
                // Ab und zu gleichen beide ab, am Ende bis zur Ruhe.
                for i in if runde == 39 { vec![0, 1, 0, 1, 0, 1] } else if wuerfel(2) == 0 { vec![wuerfel(2)] } else { vec![] } {
                    dienst.gleiche_ab(&geraete[i]);
                }
            }
            for g in &geraete {
                assert!(!dienst.gleiche_ab(g), "Lauf {lauf}: am Ende ist Ruhe");
            }
            let [a, b] = [0, 1].map(|i| artikeldateien(&geraete[i]).into_iter().map(|r| (r.replace("/orte/", "/Orte/"), geraete[i].text(&r))).collect::<BTreeMap<_, _>>());
            assert_eq!(a, b, "Lauf {lauf}: beide Geräte gleich");
            let kennungen: Vec<String> = a.values().map(|t| kennung_in(t)).collect();
            assert_eq!(kennungen.iter().collect::<BTreeSet<_>>().len(), kennungen.len(), "Lauf {lauf}: jede Kennung einmal");
            for (kennung, _) in letzte.keys() {
                assert!(kennungen.contains(kennung), "Lauf {lauf}: {kennung} ist fort");
            }
            let auffindbar = |t: &String| a.values().any(|x| x == t) || geraete.iter().any(|g| g.d.geraetekonflikte().iter().any(|k| k.fern == *t || k.hier.as_ref() == Some(t)));
            for (kennung, t) in letzte.iter().map(|((k, _), t)| (k, t)) {
                // Die ältere von zwei Fassungen kann bewusst abgelöst sein, die neueste nie.
                let neueste = letzte.iter().filter(|((k, _), _)| k == kennung).map(|(_, t)| t).max_by_key(|t| t.split("Fassung ").nth(1).and_then(|r| r.split('.').next()).and_then(|n| n.parse::<u32>().ok())).unwrap();
                assert!(t != neueste || auffindbar(t), "Lauf {lauf}: die neueste Fassung von {kennung} ist fort");
            }
        }
    }

    /// Dort inzwischen geheim, hier nur am Text geändert: Bis zur Wahl zeigt
    /// auch dieses Gerät nicht mehr als dort.
    #[test]
    fn bis_zur_wahl_gilt_die_engere_sichtbarkeit() {
        let mut g = Probe::neu();
        let (alt, hier, dort) = (artikel("alle", "Alt."), artikel("alle", "Hier."), artikel("spielleiter", "Alt."));
        g.gemeinsam(&[(A, &alt)]);
        g.schreibe(A, &hier);
        let fern = g.bund(&[(A, &dort)]);
        let a = g.wende_an(&g.plan(&fern).unwrap()).unwrap();
        assert!(a.neu_planen, "die engere Fassung geht gleich mit hinauf");
        assert!(g.text(A).contains("sicht: spielleiter") && g.text(A).contains("Hier."));
        let p = g.plan(&fern).unwrap();
        assert!(p.konflikte.is_empty() && p.hochladen.len() == 1);
        // Die Spielleitung behält ihre Fassung: Sie gilt wieder, wie sie war.
        let k = g.d.geraetekonflikte();
        assert_eq!((k.len(), k[0].fern.as_str()), (1, dort.as_str()));
        g.d.loese_geraetekonflikt(&k[0].id, None).unwrap();
        assert_eq!(g.text(A), hier);

        // Ist hier schon weniger zu sehen, bleibt die Datei, wie sie ist.
        let mut g = Probe::neu();
        g.gemeinsam(&[(A, &alt)]);
        g.schreibe(A, &dort);
        let fern = g.bund(&[(A, &hier)]);
        assert!(!g.wende_an(&g.plan(&fern).unwrap()).unwrap().neu_planen);
        assert_eq!(g.text(A), dort);
    }

    #[test]
    fn nach_dem_zurueckspielen_gewinnt_dieses_geraet() {
        let b = Basis { zurueckgespielt: true, ..basis(&[(A, "1"), (K, "1"), ("W/weg.md", "w")]) };
        // Dort ist alles weiter und neuer; hier steht der Stand der Sicherung.
        let p = plane(&b, &lokal(&[(A, "1", 1), (K, "0", 1), ("W/weg.md", "w", 1)]), 5, &bund(&[(A, "2", 9), (K, "2", 9), ("W/neu.md", "n", 9)]));
        assert_eq!((p.neu.dateien[A].teil.as_str(), p.neu.dateien[K].teil.as_str(), p.neu.dateien["W/weg.md"].teil.as_str()), ("1", "0", "w"));
        assert_eq!(p.konflikte.len(), 1, "die neuere Fassung von dort wartet");
        assert_eq!(p.ersetzt_fern.len(), 1);
        assert_eq!(p.holen.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["W/neu.md"], "was hier nie bekannt war, geht nicht verloren");
        assert!(p.loeschen.is_empty());
    }

    #[test]
    fn eine_nicht_lesbare_eigene_fassung_wird_nicht_ueberschrieben() {
        let mut g = Probe::neu();
        g.gemeinsam(&[(K, "k")]);
        g.schreibe(K, "k hier");
        let fern = g.bund(&[(K, "k dort")]);
        let p = g.plan(&fern).unwrap();
        // Erst während des Holens wird sie unlesbar.
        let mut zu = Vec::new();
        let r = g.d.wende_geraeteplan_an(&p, 7, &mut |teil| {
            zu = g.verriegle(K);
            Ok(g.teile[teil].clone())
        });
        assert!(r.is_err());
        assert_eq!(std::fs::read(g.d.wurzel.join(K)).unwrap(), zu);

        // Fehlt sie nur, kommt die andere.
        g.schreibe(K, "k hier");
        let p = g.plan(&fern).unwrap();
        std::fs::remove_file(g.d.wurzel.join(K)).unwrap();
        g.wende_an(&p).unwrap();
        assert_eq!(g.text(K), "k dort");
    }

    #[test]
    fn was_nur_eine_seite_aendert_geht_hinueber() {
        let b = basis(&[(A, "1"), (K, "k1"), ("W/medien/x.png", "x")]);
        let p = plane(&b, &lokal(&[(A, "2", 5), (K, "k1", 1), ("W/medien/x.png", "x", 1)]), 1, &bund(&[(A, "1", 1), (K, "k2", 9)]));
        assert_eq!(p.hochladen.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), vec![A]);
        assert_eq!(p.holen.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), vec![K]);
        // x.png wurde dort gelöscht, hier nicht geändert: verschwindet hier.
        assert_eq!(p.loeschen, vec!["W/medien/x.png"]);
        assert!(p.konflikte.is_empty());
        assert_eq!(p.neu.dateien[A].teil, "2");
        assert!(!p.neu.dateien.contains_key("W/medien/x.png"));
    }

    #[test]
    fn zwei_aenderungen_am_selben_artikel_verlieren_keine_fassung() {
        let b = basis(&[(A, "1")]);
        let p = plane(&b, &lokal(&[(A, "hier", 5)]), 2, &bund(&[(A, "dort", 6)]));
        assert_eq!(p.neu.dateien[A].teil, "hier", "diese Fassung bleibt stehen");
        assert_eq!(p.konflikte.len(), 1);
        assert_eq!(p.konflikte[0].1.teil, "dort", "die andere wartet");
        assert!(p.holen.is_empty());
    }

    #[test]
    fn bei_anderen_dateien_gewinnt_die_neuere() {
        let b = basis(&[(K, "1")]);
        let p = plane(&b, &lokal(&[(K, "hier", 5)]), 2, &bund(&[(K, "dort", 9)]));
        assert_eq!(p.neu.dateien[K].teil, "dort");
        assert_eq!(p.ersetzt_hier, vec![K]);
        let p = plane(&b, &lokal(&[(K, "hier", 10)]), 2, &bund(&[(K, "dort", 9)]));
        assert_eq!(p.neu.dateien[K].teil, "hier");
        assert_eq!(p.ersetzt_fern.len(), 1);
    }

    #[test]
    fn eine_aenderung_schlaegt_ein_loeschen() {
        let b = basis(&[(A, "1")]);
        let p = plane(&b, &lokal(&[]), 2, &bund(&[(A, "2", 1)]));
        assert_eq!(p.holen.len(), 1);
        let p = plane(&b, &lokal(&[(A, "2", 1)]), 2, &bund(&[]));
        assert_eq!(p.neu.dateien[A].teil, "2");
        assert!(p.loeschen.is_empty());
    }

    #[test]
    fn ein_neues_geraet_mit_eigenen_dateien_verliert_nichts() {
        let p = plane(&Basis::default(), &lokal(&[(A, "hier", 1), ("W/neu.md", "n", 1)]), 3, &bund(&[(A, "dort", 1), ("W/alt.md", "a", 1)]));
        assert_eq!(p.konflikte.len(), 1);
        assert!(p.neu.dateien.contains_key("W/neu.md") && p.neu.dateien.contains_key("W/alt.md"));
        assert!(p.loeschen.is_empty());
    }

    #[test]
    fn was_zum_geraet_gehoert_bleibt_hier() {
        for rel in ["schutz.toml", "kaiserreich.toml", "einstellungen.toml", "geraete/basis.json", "cloud/basis.json", "W/lese-ecke/admin.toml", "spielerpakete/bena.krp", "spielerpakete"] {
            assert!(!gehoert_dazu(rel), "{rel}");
        }
        for rel in ["konten.toml", "dienst.toml", "W/artikel/a.md", "W/medien/b.png", "spielerpakete/archiv.toml"] {
            assert!(gehoert_dazu(rel), "{rel}");
        }
    }

    #[test]
    fn notfallcodes_gelten_mit_und_ohne_striche() {
        assert_eq!(pruefwert_code("abcd-efgh-jklm-npqr", b"s"), pruefwert_code("ABCDEFGHJKLMNPQR", b"s"));
        assert_ne!(pruefwert_code("ABCDEFGHJKLMNPQR", b"s"), pruefwert_code("ABCDEFGHJKLMNPQR", b"t"));
    }

    /// Ein Server im Speicher: Fassung, Bund und Teile.
    type Server = (u64, Bund, BTreeMap<String, Vec<u8>>);

    fn gleiche_ab(d: &Datenordner, gs: &Geraeteschluessel, server: &mut Server) -> Angewandt {
        let plan = d.plane_geraeteabgleich(gs, server.0, &server.1, &Wache::default()).unwrap();
        for (rel, e) in &plan.hochladen {
            server.2.insert(e.teil.clone(), d.geraeteteil(gs, rel, e).unwrap());
        }
        let a = d.wende_geraeteplan_an(&plan, 1, &mut |id| Ok(server.2[id].clone())).unwrap();
        if plan.aendert_fern() {
            (server.0, server.1) = (server.0 + 1, plan.neu.clone());
        }
        d.merke_geraeteabgleich(server.0, &plan, 1).unwrap();
        a
    }

    #[test]
    fn bildangaben_zweier_geraete_gehen_nicht_verloren() {
        // Einmal ist die Datei des ersten Geräts die neuere, einmal die des zweiten.
        for erstes_spaeter in [true, false] {
            let tmp = tempfile::tempdir().unwrap();
            let pcs = ["eins", "zwei"].map(|n| Datenordner::neu(tmp.path().join(n)));
            pcs.iter().for_each(|d| std::fs::create_dir_all(&d.wurzel).unwrap());
            let gs = Geraeteschluessel::aus(&Schluessel::neu());
            let mut server = Server::default();
            let bereich = crate::kennung::Kennung::parse("bereich000001").unwrap();
            let ordner = pcs.each_ref().map(|d| Kiordner::neu(d).unwrap());
            let beschreibe = |pc: usize, bild: &str| {
                let angabe = serde_json::from_value(serde_json::json!({
                    "pruefwert": "aa", "beschreibung": format!("{bild} von {pc}"), "schlagworte": [], "artikel": [], "modell": null, "akte": null, "geaendert": jiff::Timestamp::now()
                }));
                bildangaben::uebernimm(&ordner[pc], &bereich, bild, angabe.unwrap()).unwrap();
            };
            let stelle_uhr = |pc: usize, sekunden: u64| {
                let zeit = std::time::UNIX_EPOCH + std::time::Duration::from_secs(sekunden);
                crate::platte::setze_zeit(ordner[pc].bildangaben(&bereich), zeit).unwrap();
            };
            beschreibe(0, "beide.png");
            gleiche_ab(&pcs[0], &gs, &mut server);
            gleiche_ab(&pcs[1], &gs, &mut server);

            beschreibe(0, "eins.png");
            beschreibe(0, "beide.png");
            bildangaben::entferne(&ordner[1], &bereich, "beide.png").unwrap();
            beschreibe(1, "zwei.png");
            stelle_uhr(0, if erstes_spaeter { 2_000_000_000 } else { 1_900_000_000 });
            stelle_uhr(1, 1_950_000_000);
            for pc in [0, 1, 1, 0] {
                gleiche_ab(&pcs[pc], &gs, &mut server);
            }
            let [a, b] = ordner.each_ref().map(|o| bildangaben::lies(o, &bereich).unwrap());
            assert_eq!(a, b, "{erstes_spaeter}");
            assert_eq!(a.bilder.keys().collect::<Vec<_>>(), ["beide.png", "eins.png", "zwei.png"]);
            assert!(a.bilder["beide.png"].entfernt, "die jüngere Änderung am Bild gilt, nicht die jüngere Datei");
            // Danach ist Ruhe.
            for pc in &pcs {
                let plan = pc.plane_geraeteabgleich(&gs, server.0, &server.1, &Wache::default()).unwrap();
                assert!(plan.ist_leer(), "{erstes_spaeter}");
            }
        }
    }

    #[test]
    fn charakterboegen_zweier_geraete_werden_vereint_und_ein_neueres_format_gilt() {
        const BOGEN: &str = "charakterboegen/bogen00000001/bogen.json";
        let bogen = |format: u32, name: &str, wert: &str, uhr: [i64; 2]| {
            serde_json::json!({ "formatversion": format, "id": "bogen00000001", "name": name, "besitzer": wert,
                "buch": { "name": { "am": uhr[0], "geraet": format!("g{}", uhr[0]) }, "besitzer": { "am": uhr[1], "geraet": format!("g{}", uhr[1]) } } }).to_string()
        };
        let start = bogen(1, "Alt", "alt", [1, 2]);
        for (hier, dort, neuer) in [(bogen(1, "Eins", "alt", [11, 2]), bogen(1, "Alt", "zwei", [1, 12]), false), (bogen(2, "Neu", "alt", [11, 2]), bogen(1, "Alt", "zwei", [1, 12]), true)] {
            for spaeter in [0, 1] {
                let tmp = tempfile::tempdir().unwrap();
                let pcs = ["eins", "zwei"].map(|n| Datenordner::neu(tmp.path().join(n)));
                let gs = Geraeteschluessel::aus(&Schluessel::neu());
                let mut server = Server::default();
                let lege = |pc: usize, inhalt: &str, sekunden: u64| {
                    let p = pcs[pc].wurzel.join(BOGEN);
                    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                    std::fs::write(&p, inhalt).unwrap();
                    crate::platte::setze_zeit(p, std::time::UNIX_EPOCH + std::time::Duration::from_secs(sekunden)).unwrap();
                };
                std::fs::create_dir_all(&pcs[1].wurzel).unwrap();
                lege(0, &start, 1_800_000_000);
                gleiche_ab(&pcs[0], &gs, &mut server);
                gleiche_ab(&pcs[1], &gs, &mut server);
                lege(0, &hier, 1_900_000_000 + if spaeter == 0 { 9 } else { 0 });
                lege(1, &dort, 1_900_000_000 + if spaeter == 1 { 9 } else { 0 });
                for pc in [0, 1, 1, 0, 1, 0] {
                    gleiche_ab(&pcs[pc], &gs, &mut server);
                }
                let [a, b] = pcs.each_ref().map(|d| std::fs::read_to_string(d.wurzel.join(BOGEN)).unwrap());
                assert_eq!(a, b, "{neuer} {spaeter}");
                if neuer {
                    assert_eq!(a, hier, "die neuere App hat das Wort, Zeichen für Zeichen");
                } else {
                    let v: serde_json::Value = serde_json::from_str(&a).unwrap();
                    assert_eq!((v["name"].as_str(), v["besitzer"].as_str()), (Some("Eins"), Some("zwei")));
                }
            }
        }
    }

    /// Eine Akte mit zwei Funden, als Datei.
    fn akte(stand: &str, funde: [(&str, Option<&str>); 2]) -> serde_json::Value {
        let fund = |i: usize| serde_json::json!({ "nr": i + 1, "stufe": "unklar", "titel": "t", "erklaerung": "e", "stellen": [], "bescheid": funde[i].0, "bescheid_am": funde[i].1 });
        let bericht = serde_json::json!({ "modell": "m", "zusammenfassung": "z", "funde": [fund(0), fund(1)], "vorschlaege": [], "bilder": [], "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 } });
        serde_json::json!({
            "format": 1, "id": "aktea00000001", "profil_name": "Wiki-Lektor", "anbieter": "Claude", "modell": "m", "blick": "alles",
            "wunsch": { "bereich": "bereich000001", "art": "widerspruch", "profil": "wiki-lektor" }, "begonnen": "2026-12-22T12:00:00Z",
            "beendet": (stand == "fertig").then_some("2026-12-22T12:01:00Z"), "stand": stand, "hoechstens": 5, "artikel": [], "ausgelassen": [], "entscheidungen": [],
            "bericht": (stand == "fertig").then_some(bericht)
        })
    }

    #[test]
    fn akten_zweier_geraete_werden_vereint() {
        const AKTE: &str = "ki-verwaltung/bereiche/bereich000001/auftraege/aktea00000001.json";
        let offen = ("offen", None);
        let (frueh, spaet) = (Some("2026-12-22T13:00:00Z"), Some("2026-12-22T14:00:00Z"));
        // Was die Geräte zuletzt gemeinsam hatten, was jedes daraus machte, und
        // welcher Bescheid danach auf beiden gilt.
        let faelle = [
            (akte("fertig", [offen, offen]), akte("fertig", [("nicht_wichtig", frueh), offen]), akte("fertig", [("zurueckgestellt", spaet), ("falsch_verstanden", frueh)]), ["zurueckgestellt", "falsch_verstanden"]),
            (akte("begonnen", [offen, offen]), akte("fertig", [("nicht_wichtig", frueh), offen]), akte("gescheitert", [offen, offen]), ["nicht_wichtig", "offen"]),
            (akte("fertig", [("nicht_wichtig", frueh), offen]), akte("fertig", [("offen", spaet), offen]), akte("fertig", [("nicht_wichtig", frueh), ("zurueckgestellt", spaet)]), ["offen", "zurueckgestellt"]),
        ];
        for (i, (vorher, eins, zwei, soll)) in faelle.into_iter().enumerate() {
            for erstes_spaeter in [true, false] {
                let fall = format!("{i} {erstes_spaeter}");
                let tmp = tempfile::tempdir().unwrap();
                let pcs = ["eins", "zwei"].map(|n| Datenordner::neu(tmp.path().join(n)));
                pcs.iter().for_each(|d| std::fs::create_dir_all(&d.wurzel).unwrap());
                let gs = Geraeteschluessel::aus(&Schluessel::neu());
                let mut server = Server::default();
                let schreibe = |pc: usize, wert: &serde_json::Value, sekunden: u64| {
                    let pfad = pcs[pc].wurzel.join(AKTE);
                    let wert: crate::ki::akte::Akte = serde_json::from_value(wert.clone()).unwrap();
                    Kiordner::neu(&pcs[pc]).unwrap().schreibe(&pfad, &wert).unwrap();
                    crate::platte::setze_zeit(&pfad, std::time::UNIX_EPOCH + std::time::Duration::from_secs(sekunden)).unwrap();
                };
                schreibe(0, &vorher, 1_800_000_000);
                gleiche_ab(&pcs[0], &gs, &mut server);
                gleiche_ab(&pcs[1], &gs, &mut server);
                schreibe(0, &eins, if erstes_spaeter { 2_000_000_000 } else { 1_900_000_000 });
                schreibe(1, &zwei, 1_950_000_000);
                for pc in [0, 1, 1, 0] {
                    gleiche_ab(&pcs[pc], &gs, &mut server);
                }
                let [a, b] = pcs.each_ref().map(|d| std::fs::read_to_string(d.wurzel.join(AKTE)).unwrap());
                assert_eq!(a, b, "{fall}");
                let da: serde_json::Value = serde_json::from_str(&a).unwrap();
                assert_eq!([0, 1].map(|n| da["bericht"]["funde"][n]["bescheid"].as_str().unwrap().to_string()), soll, "{fall}");
                // Vereint hat das zweite Gerät. Was dabei unterlag, liegt dort.
                let beiseite: Vec<serde_json::Value> = pcs[1].geraete_ersetzt().iter().map(|e| serde_json::from_slice(&ablage::lies_bytes(&pcs[1].wurzel.join(&e.ablage)).unwrap()).unwrap()).collect();
                assert_eq!(beiseite.len(), 1, "{fall}");
                let unterlegen = if erstes_spaeter { &zwei } else { &eins };
                assert_eq!(beiseite[0]["bericht"], unterlegen["bericht"], "{fall}");
                for pc in &pcs {
                    assert!(pc.plane_geraeteabgleich(&gs, server.0, &server.1, &Wache::default()).unwrap().ist_leer(), "{fall}: danach ist Ruhe");
                }
            }
        }
    }

    #[test]
    fn waehrend_des_abgleichs_beschieden_geht_kein_bescheid_verloren() {
        const AKTE: &str = "ki-verwaltung/bereiche/bereich000001/auftraege/aktea00000001.json";
        let offen = ("offen", None);
        let text = |funde| akte("fertig", funde).to_string();
        let mut g = Probe::neu();
        g.gemeinsam(&[(AKTE, &text([offen, offen]))]);
        let dort = text([("nicht_wichtig", Some("2026-12-22T13:00:00Z")), offen]);
        let fern = g.bund(&[(AKTE, &dort)]);
        let p = g.plan(&fern).unwrap();
        g.schreibe(AKTE, &text([offen, ("zurueckgestellt", Some("2026-12-22T13:00:00Z"))]));
        let a = g.wende_an(&p).unwrap();
        let da: serde_json::Value = serde_json::from_str(&g.text(AKTE)).unwrap();
        assert_eq!([0, 1].map(|n| da["bericht"]["funde"][n]["bescheid"].as_str().unwrap().to_string()), ["nicht_wichtig", "zurueckgestellt"]);
        assert_eq!((a.ersetzt, g.d.geraete_ersetzt().len()), (1, 1));
        assert_eq!(g.text(&g.d.geraete_ersetzt()[0].ablage), dort);
    }

    #[test]
    fn nach_dem_zurueckspielen_gilt_die_akte_dieses_geraets() {
        const AKTE: &str = "ki-verwaltung/bereiche/bereich000001/auftraege/aktea00000001.json";
        let offen = ("offen", None);
        let mut g = Probe::neu();
        let hier = akte("fertig", [offen, offen]).to_string();
        g.gemeinsam(&[(AKTE, "{}")]);
        g.schreibe(AKTE, &hier);
        assert!(!g.d.merke_zurueckgespielt(true));
        let fern = g.bund(&[(AKTE, &akte("fertig", [("nicht_wichtig", Some("2026-12-22T13:00:00Z")), offen]).to_string())]);
        g.wende_an(&g.plan(&fern).unwrap()).unwrap();
        assert_eq!(g.text(AKTE), hier);
        assert_eq!(g.d.geraete_ersetzt().len(), 1);
    }

    #[test]
    fn die_ki_haelt_das_senden_an_spieler_nicht_auf() {
        let g = Probe::neu();
        g.gemeinsam(&[(A, "alt"), ("ki-verwaltung/profile/alt.json", "{}")]);
        let wartet = || {
            let w = Wache::default();
            (g.d.wartet_auf_geraete(&g.gs, &w).unwrap(), g.d.geraete_abweichung(&g.gs, &w).unwrap())
        };
        assert_eq!(wartet(), (false, false));
        g.schreibe("ki-verwaltung/bereiche/bereich000001/auftraege/a.json", "{}");
        std::fs::remove_file(g.d.wurzel.join("ki-verwaltung/profile/alt.json")).unwrap();
        assert_eq!(wartet(), (false, true), "die anderen Geräte bekommen es trotzdem");
        g.schreibe(A, "neu");
        assert_eq!(wartet(), (true, true));
        g.schreibe(A, "alt");
        // Ein alter Arbeitsbereich, der so heißt, geht die Spieler an.
        g.schreibe("ki-verwaltung/artikel/a.md", "neu");
        assert_eq!(wartet(), (true, true));
    }

    /// Der Server ist leer oder steht auf einem älteren Stand: Kein Gerät
    /// löscht oder überschreibt deshalb etwas, auch wenn die Nummer des
    /// Servers die alte wieder erreicht. Danach gilt Löschen wie sonst.
    #[test]
    fn ein_zurueckgesetzter_server_nimmt_den_geraeten_nichts() {
        const NEU: &str = "W/artikel/neu.md";
        let kran = |t: &str| artikel("alle", t).replace("hafen0001", "kran00001");
        for fall in ["leer", "ohne Bund", "älter", "älter, ein drittes Gerät zuerst"] {
            let [eins, zwei] = zwei_geraete();
            let drei = Probe { gs: eins.gs.clone(), ..Probe::neu() };
            let mut dienst = Dienst::default();
            eins.schreibe(A, &artikel("alle", "Alt."));
            eins.schreibe(K, "alt");
            for g in [&eins, &zwei, &drei] {
                dienst.gleiche_ab(g);
            }
            let sicherung = dienst.clone();
            eins.schreibe(A, &artikel("alle", "Neuer Text."));
            eins.schreibe(K, "neu und länger");
            dienst.gleiche_ab(&eins);
            eins.schreibe(NEU, &kran("Seither dazu."));
            dienst.gleiche_ab(&eins);
            dienst.gleiche_ab(&zwei);
            match fall {
                "leer" => dienst = Dienst::default(),
                "ohne Bund" => dienst.bund = Bund::default(),
                _ => dienst = sicherung,
            }
            if fall.ends_with("zuerst") {
                // Ihm fällt nichts auf, und die Nummern holen die alten ein.
                for i in 0..4 {
                    drei.schreibe("W/listen.toml", &"x".repeat(i + 1));
                    dienst.gleiche_ab(&drei);
                }
                assert!(dienst.version > eins.d.geraetebasis().version);
            }
            for g in [&eins, &zwei, &eins, &zwei] {
                dienst.gleiche_ab(g);
            }
            for g in [&eins, &zwei] {
                assert!(g.text(A).contains("Neuer Text."), "{fall}");
                assert!(g.text(NEU).contains("Seither dazu."), "{fall}");
                assert_eq!(g.text(K), "neu und länger", "{fall}");
                assert!(!dienst.gleiche_ab(g), "{fall}: danach ist Ruhe");
            }
            std::fs::remove_file(eins.d.wurzel.join(NEU)).unwrap();
            dienst.gleiche_ab(&eins);
            dienst.gleiche_ab(&zwei);
            assert!(!zwei.d.wurzel.join(NEU).exists(), "{fall}: Gelöschtes bleibt gelöscht");
        }
    }

    /// Eine App bis 0.4.9 lässt den Verlauf im Bund und die Kennung in der
    /// Basis weg. Dann zählt die Nummer, und Löschen gilt wie bisher.
    #[test]
    fn ohne_verlauf_zaehlt_die_nummer() {
        for ohne in ["Bund", "Basis"] {
            let [eins, zwei] = zwei_geraete();
            let mut dienst = Dienst::default();
            eins.schreibe(A, "a");
            eins.schreibe(K, "k");
            for g in [&eins, &zwei] {
                dienst.gleiche_ab(g);
            }
            std::fs::remove_file(eins.d.wurzel.join(A)).unwrap();
            dienst.gleiche_ab(&eins);
            if ohne == "Bund" {
                altes_geraet_sendet(&mut dienst);
            } else {
                let b = zwei.d.geraetebasis();
                zwei.d.speichere_geraetebasis(&Basis { version: b.version, dateien: b.dateien, ..Basis::default() }).unwrap();
            }
            dienst.gleiche_ab(&zwei);
            assert!(!zwei.d.wurzel.join(A).exists(), "{ohne}");
        }
    }

    /// Ein PC löscht einen Arbeitsbereich endgültig, der andere holt ihn aus
    /// dem Papierkorb, beides vor dem Abgleich: Es gibt ihn weiter, also
    /// bleibt auch, was die KI zu ihm ablegte.
    #[test]
    fn aus_dem_papierkorb_geholt_bleiben_die_berichte_der_ki() {
        for holt_ihn_zurueck in [true, false] {
            for loescher_zuerst in [true, false] {
                let fall = format!("{holt_ihn_zurueck} {loescher_zuerst}");
                let [eins, zwei] = zwei_geraete();
                let mut dienst = Dienst::default();
                let welt = eins.d.lege_arbeitsbereich_an("Welt", crate::datenordner::Art::Welt).unwrap().angaben.id;
                let ki = format!("ki-verwaltung/bereiche/{welt}");
                let dateien = [format!("{ki}/auftraege/a.json"), format!("{ki}/protokoll/p.json"), format!("{ki}/bildangaben.json"), format!("{ki}/blickwinkel/b.json")];
                for d in &dateien {
                    eins.schreibe(d, "{}");
                }
                let eintrag = eins.d.loesche_arbeitsbereich(welt.als_str()).unwrap();
                for g in [&eins, &zwei] {
                    dienst.gleiche_ab(g);
                }
                eins.d.loesche_endgueltig(&eintrag).unwrap();
                assert!(!eins.d.wurzel.join(&ki).exists());
                if holt_ihn_zurueck {
                    zwei.d.stelle_wieder_her(&eintrag).unwrap();
                }
                let (a, b) = if loescher_zuerst { (&eins, &zwei) } else { (&zwei, &eins) };
                dienst.gleiche_ab(a);
                dienst.gleiche_ab(b);
                for d in &dateien {
                    // Danach meldet sich ein PC vielleicht wochenlang nicht.
                    assert_eq!(dienst.bund.dateien.contains_key(d), holt_ihn_zurueck, "{fall}: {d} auf dem Server");
                }
                dienst.gleiche_ab(a);
                dienst.gleiche_ab(b);
                for g in [&eins, &zwei] {
                    assert_eq!(g.d.arbeitsbereiche().unwrap().len(), usize::from(holt_ihn_zurueck), "{fall}");
                    for d in &dateien {
                        assert_eq!(g.d.wurzel.join(d).is_file(), holt_ihn_zurueck, "{fall}: {d}");
                    }
                    assert!(!dienst.gleiche_ab(g), "{fall}: danach ist Ruhe");
                }
            }
        }
    }

    // ---------- Der Server wurde zurückgesetzt, und die Geräte sind verschieden ----------

    const NOTIZ: &str = "W/artikel/notiz.md";

    /// Drei Geräte auf demselben Stand, dazu der Server.
    fn drei_geraete() -> ([Probe; 3], Dienst) {
        let [a, b] = zwei_geraete();
        let c = Probe { gs: a.gs.clone(), ..Probe::neu() };
        let mut dienst = Dienst::default();
        a.schreibe(A, &artikel("alle", "Alt."));
        a.schreibe(NOTIZ, &artikel("alle", "Notiz.").replace("hafen0001", "notiz0001"));
        for g in [&a, &b, &c] {
            dienst.gleiche_ab(g);
        }
        ([a, b, c], dienst)
    }

    /// Eine App bis 0.4.9 ändert etwas: Im Bund fehlt danach, was sie nicht kennt.
    fn altes_geraet_sendet(dienst: &mut Dienst) {
        dienst.bund = Bund { formatversion: dienst.bund.formatversion, dateien: dienst.bund.dateien.clone(), ..Bund::default() };
        dienst.version += 1;
    }

    /// Ein Gerät ändert so oft etwas, dass der Verlauf mehrfach voll wird.
    fn fuelle_verlauf(dienst: &mut Dienst, g: &Probe) {
        for i in 0..2 * VERLAUF_HOECHSTENS + 5 {
            g.schreibe("W/listen.toml", &"x".repeat(i % 7 + 1));
            dienst.gleiche_ab(g);
        }
    }

    /// Diese Fassung steht noch auf einem Gerät oder wartet dort auf die Wahl.
    fn ist_auffindbar(geraete: &[&Probe], text: &str) -> bool {
        geraete.iter().any(|g| ablage::lies_text(&g.d.wurzel.join(A)).is_ok_and(|t| t.contains(text)) || g.d.geraetekonflikte().iter().any(|k| k.fern.contains(text)))
    }

    /// Nach einer Runde, in der jedes Gerät abglich, entsteht keine Fassung
    /// mehr. Danach gelten Wahl, Löschen und neue Änderungen wie sonst.
    fn kommt_zur_ruhe(fall: &str, dienst: &mut Dienst, geraete: &[&Probe]) {
        let runde = |dienst: &mut Dienst| geraete.iter().for_each(|g| {
            dienst.gleiche_ab(g);
        });
        let ruhig = |dienst: &mut Dienst, was: &str| {
            runde(dienst);
            let (version, konflikte) = (dienst.version, geraete.iter().map(|g| g.d.geraetekonflikte().len()).collect::<Vec<_>>());
            runde(dienst);
            for g in geraete {
                assert!(!dienst.gleiche_ab(g), "{fall}, {was}: es bewegt sich noch etwas");
                assert_eq!(g.text(A), geraete[0].text(A), "{fall}, {was}: alle gleich");
            }
            assert_eq!(dienst.version, version, "{fall}, {was}: keine neue Fassung");
            assert_eq!(geraete.iter().map(|g| g.d.geraetekonflikte().len()).collect::<Vec<_>>(), konflikte, "{fall}, {was}: kein neuer Konflikt");
        };
        ruhig(dienst, "erste Runde");
        for g in geraete {
            // Einmal die eigene, sonst die andere Fassung.
            while let Some(k) = g.d.geraetekonflikte().first().cloned() {
                let andere = (k.id.len() + geraete.len()) % 2 == 0;
                g.d.loese_geraetekonflikt(&k.id, andere.then_some(k.fern.as_str())).unwrap();
                let gewaehlt = g.text(A);
                ruhig(dienst, "nach der Wahl");
                assert_eq!(geraete[0].text(A), gewaehlt, "{fall}: die Wahl gilt überall");
            }
        }
        let [erstes, .., letztes] = geraete else { panic!("mindestens zwei Geräte") };
        std::fs::remove_file(erstes.d.wurzel.join(NOTIZ)).unwrap();
        ruhig(dienst, "nach dem Löschen");
        letztes.schreibe(A, &artikel("alle", "Ganz neu geschrieben."));
        ruhig(dienst, "nach dem Ändern");
        for g in geraete {
            assert!(!g.d.wurzel.join(NOTIZ).exists(), "{fall}: Gelöschtes bleibt gelöscht");
            assert!(g.text(A).contains("Ganz neu geschrieben."), "{fall}: Neues kommt an");
            assert!(g.d.geraetekonflikte().is_empty(), "{fall}");
        }
    }

    /// Jedes Gerät hat eine andere Fassung, wenn der Server zurückgesetzt wird.
    #[test]
    fn verschiedene_fassungen_kommen_nach_dem_zuruecksetzen_zur_ruhe() {
        for anzahl in [2, 3] {
            for server in ["leer", "älter", "leer, 0.4.9 dazwischen", "älter, 0.4.9 dazwischen"] {
                for rueckwaerts in [false, true] {
                    let fall = format!("{anzahl} Geräte, {server}, {rueckwaerts}");
                    let ([a, b, c], mut dienst) = drei_geraete();
                    let sicherung = dienst.clone();
                    a.schreibe(A, &artikel("alle", "Fassung von a."));
                    dienst.gleiche_ab(&a);
                    // Ohne Verlauf (0.4.9) zählt die Nummer: Sie darf nicht aufholen.
                    for i in 1..5 {
                        a.schreibe(K, &"k".repeat(i));
                        dienst.gleiche_ab(&a);
                    }
                    a.schreibe(A, &artikel("alle", "Neue Fassung von a."));
                    dienst.gleiche_ab(&a);
                    b.schreibe(A, &artikel("alle", "Die von b."));
                    c.schreibe(A, &artikel("alle", "Und c."));
                    dienst = if server.starts_with("leer") { Dienst::default() } else { sicherung };
                    let mut geraete = vec![&a, &b, &c];
                    geraete.truncate(anzahl);
                    if rueckwaerts {
                        geraete.reverse();
                    }
                    if server.ends_with("dazwischen") {
                        dienst.gleiche_ab(geraete[0]);
                        altes_geraet_sendet(&mut dienst);
                    }
                    for g in &geraete {
                        dienst.gleiche_ab(g);
                    }
                    for t in &["Neue Fassung von a.", "Die von b.", "Und c."][..anzahl] {
                        assert!(ist_auffindbar(&geraete, t), "{fall}: {t}");
                    }
                    kommt_zur_ruhe(&fall, &mut dienst, &geraete);
                }
            }
        }
    }

    /// Der Server wird zweimal zurückgesetzt, einmal davon auf leer, und ein
    /// Gerät war die ganze Zeit aus. Die Sicherung ist aus der Zeit, als schon
    /// viele Fassungen gezählt waren: Die Nummern der Geräte sind kleiner.
    #[test]
    fn zweimal_zurueckgesetzt_geht_nichts_verloren() {
        for zuletzt in ["leer", "alte Sicherung", "alte Sicherung aus 0.4.9", "Sicherung von dazwischen"] {
            for voll in [false, true] {
                let fall = format!("{zuletzt}, Verlauf voll: {voll}");
                let ([a, b, c], mut dienst) = drei_geraete();
                if zuletzt.ends_with("0.4.9") {
                    dienst.version = 800;
                    altes_geraet_sendet(&mut dienst);
                    a.schreibe(K, "k");
                } else {
                    fuelle_verlauf(&mut dienst, &a);
                }
                for g in [&a, &b, &c] {
                    dienst.gleiche_ab(g);
                }
                let sicherung = dienst.clone();
                c.schreibe(A, &artikel("alle", "Und c."));
                // Auf leer: a und b füllen ihn neu.
                dienst = Dienst::default();
                a.schreibe(A, &artikel("alle", "Neue Fassung von a."));
                a.schreibe("W/artikel/seither.md", &artikel("alle", "Seither.").replace("hafen0001", "seither01"));
                dienst.gleiche_ab(&a);
                let dazwischen = dienst.clone();
                for g in [&b, &a, &b] {
                    dienst.gleiche_ab(g);
                }
                b.schreibe(A, &artikel("alle", "Danach von b."));
                dienst.gleiche_ab(&b);
                dienst.gleiche_ab(&a);
                match zuletzt {
                    "leer" => dienst = Dienst::default(),
                    "Sicherung von dazwischen" => dienst = dazwischen,
                    _ => dienst = sicherung,
                }
                dienst.gleiche_ab(&a);
                if voll {
                    fuelle_verlauf(&mut dienst, &a);
                }
                for g in [&b, &c] {
                    dienst.gleiche_ab(g);
                }
                for t in ["Danach von b.", "Und c."] {
                    assert!(ist_auffindbar(&[&a, &b, &c], t), "{fall}: {t}");
                }
                for g in [&a, &b, &c] {
                    dienst.gleiche_ab(g);
                    assert!(g.d.wurzel.join("W/artikel/seither.md").is_file(), "{fall}: gelöscht hat es niemand");
                }
                kommt_zur_ruhe(&fall, &mut dienst, &[&a, &b, &c]);
            }
        }
    }

    /// Wer den Stand des zurückgesetzten Servers kennt, gleicht weiter ab wie
    /// sonst: Seine ältere Fassung schlägt die neue nicht, und was er löschte,
    /// bleibt gelöscht. Dasselbe gilt für ein Gerät, das nur lange aus war.
    #[test]
    fn wer_den_verlauf_kennt_vereint_nicht_neu() {
        for fall in ["älterer Server", "lange aus"] {
            let ([a, b, c], mut dienst) = drei_geraete();
            let sicherung = dienst.clone();
            a.schreibe(A, &artikel("alle", "Neue Fassung von a."));
            dienst.gleiche_ab(&a);
            if fall == "älterer Server" {
                dienst.gleiche_ab(&b);
                dienst = sicherung;
                dienst.gleiche_ab(&a);
                dienst.gleiche_ab(&b);
            } else {
                fuelle_verlauf(&mut dienst, &a);
            }
            std::fs::remove_file(c.d.wurzel.join(NOTIZ)).unwrap();
            for g in [&c, &b, &a] {
                dienst.gleiche_ab(g);
            }
            for g in [&a, &b, &c] {
                assert!(g.text(A).contains("Neue Fassung von a."), "{fall}");
                assert!(!dienst.gleiche_ab(g), "{fall}: danach ist Ruhe");
            }
            // Nur a sah den alten Stand des Servers gegen seinen eigenen.
            assert!(b.d.geraetekonflikte().is_empty() && c.d.geraetekonflikte().is_empty(), "{fall}");
            assert!(!c.d.wurzel.join(NOTIZ).exists() && !a.d.wurzel.join(NOTIZ).exists(), "{fall}");
        }
    }

    /// Nach einem Neuanfang sendet eine App bis 0.4.9, und dann ein Gerät, das
    /// den Neuanfang kennt: Für das andere gilt Löschen weiter.
    #[test]
    fn ein_altes_geraet_macht_den_neuanfang_nicht_vergessen() {
        let ([a, b, _], mut dienst) = drei_geraete();
        dienst = Dienst { teile: dienst.teile, ..Dienst::default() };
        for g in [&a, &b, &a] {
            dienst.gleiche_ab(g);
        }
        altes_geraet_sendet(&mut dienst);
        std::fs::remove_file(a.d.wurzel.join(NOTIZ)).unwrap();
        for g in [&a, &b] {
            dienst.gleiche_ab(g);
            assert!(!g.d.wurzel.join(NOTIZ).exists());
        }
        assert!(!dienst.gleiche_ab(&a) && !dienst.gleiche_ab(&b));
    }

    /// Ein neues Gerät füllt den leeren Server, und erst dann kommt die alte
    /// Sicherung darauf, mit weit höheren Nummern: Sie überschreibt nichts.
    #[test]
    fn eine_alte_sicherung_nach_dem_ersten_abgleich_ueberschreibt_nichts() {
        let ([a, b, _], mut dienst) = drei_geraete();
        dienst.version = 800;
        altes_geraet_sendet(&mut dienst);
        a.schreibe(K, "k");
        dienst.gleiche_ab(&a);
        // Neu eingerichtet: Es kennt noch keinen gemeinsamen Stand.
        b.d.vergiss_geraeteabgleich();
        b.schreibe(A, &artikel("alle", "Danach von b."));
        Dienst::default().gleiche_ab(&b);
        dienst.gleiche_ab(&b);
        assert!(b.text(A).contains("Danach von b."));
        dienst.gleiche_ab(&a);
        kommt_zur_ruhe("neues Gerät", &mut dienst, &[&a, &b]);
    }

    // ----- Umbenannte, gelöschte und zurückgeholte Arbeitsbereiche (0.5.2) -----

    fn bereich(g: &Probe, name: &str) -> String {
        g.d.lege_arbeitsbereich_an(name, crate::datenordner::Art::Welt).unwrap().angaben.id.to_string()
    }

    fn nenne(g: &Probe, id: &str, name: &str) {
        let b = g.d.arbeitsbereich(id).unwrap();
        g.d.aendere_arbeitsbereich(id, name, b.angaben.art, b.angaben.einstellungen).unwrap();
    }

    fn namen(g: &Probe) -> Vec<String> {
        g.d.arbeitsbereiche().unwrap().into_iter().map(|e| e.ergebnis.unwrap().ordnername()).collect()
    }

    fn ruhe(s: &mut Dienst, alle: &[&Probe]) {
        for _ in 0..3 {
            for g in alle {
                s.gleiche_ab(g);
            }
        }
        for g in alle {
            assert!(!s.gleiche_ab(g), "danach ist Ruhe");
            assert!(g.d.verwaiste_ordner().unwrap().is_empty(), "kein Ordner ohne Arbeitsbereich");
        }
    }

    /// Zwei Geräte kennen den Arbeitsbereich „Welt“ mit einem Artikel.
    fn zwei_mit_welt() -> ([Probe; 2], Dienst, String) {
        let [a, b] = zwei_geraete();
        let mut s = Dienst::default();
        let id = bereich(&a, "Welt");
        a.schreibe("Welt/artikel/Haus.md", &artikel("alle", "eins"));
        ruhe(&mut s, &[&a, &b]);
        assert_eq!(namen(&b), ["Welt"]);
        ([a, b], s, id)
    }

    #[test]
    fn umbenannter_bereich_nimmt_aenderungen_anderer_mit() {
        for zuerst in [0, 1] {
            let ([a, b], mut s, id) = zwei_mit_welt();
            nenne(&a, &id, "Reich");
            b.schreibe("Welt/artikel/Haus.md", &artikel("alle", "zwei, länger"));
            b.schreibe("Welt/artikel/Neu.md", &artikel("alle", "neu").replace("hafen0001", "neu000001"));
            let folge = if zuerst == 0 { [&a, &b] } else { [&b, &a] };
            ruhe(&mut s, &folge);
            for g in [&a, &b] {
                assert_eq!(namen(g), ["Reich"], "{zuerst}");
                assert!(g.lies("Reich/artikel/Haus.md").contains("zwei"), "{zuerst}");
                assert!(g.d.wurzel.join("Reich/artikel/Neu.md").is_file(), "{zuerst}");
                assert!(!g.d.wurzel.join("Welt").exists() && g.d.geraetekonflikte().is_empty(), "{zuerst}");
            }
        }
    }

    #[test]
    fn nach_dem_umbenennen_waehlt_man_wie_gewohnt() {
        let ([a, b], mut s, id) = zwei_mit_welt();
        nenne(&a, &id, "Reich");
        a.schreibe("Reich/artikel/Haus.md", &artikel("alle", "vom ersten"));
        b.schreibe("Welt/artikel/Haus.md", &artikel("alle", "vom zweiten Gerät"));
        s.gleiche_ab(&a);
        s.gleiche_ab(&b);
        let k = b.d.geraetekonflikte();
        assert_eq!((k.len(), k[0].pfad.as_str()), (1, "Reich/artikel/Haus.md"));
        assert!(k[0].fern.contains("vom ersten") && b.lies("Reich/artikel/Haus.md").contains("vom zweiten"));
        // Auch danach umbenannt findet die Wahl ihren Artikel.
        nenne(&b, &id, "Nord");
        b.d.loese_geraetekonflikt(&k[0].id, Some(&k[0].fern)).unwrap();
        assert!(b.lies("Nord/artikel/Haus.md").contains("vom ersten"));
        assert!(!b.d.wurzel.join("Reich").exists());
    }

    #[test]
    fn zwei_neue_namen_der_letzte_gilt() {
        for spaeter in [0, 1] {
            let ([a, b], mut s, id) = zwei_mit_welt();
            nenne(&a, &id, "Reich");
            nenne(&b, &id, "Nord");
            let zeit = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
            let (g, ort) = if spaeter == 0 { (&a, "Reich") } else { (&b, "Nord") };
            std::fs::File::options().write(true).open(g.d.wurzel.join(ort).join(ARBEITSBEREICH_DATEI)).unwrap().set_modified(zeit).unwrap();
            ruhe(&mut s, &[&a, &b]);
            assert_eq!((namen(&a), namen(&b)), (vec![ort.to_string()], vec![ort.to_string()]));
        }
    }

    #[test]
    fn geloeschter_bereich_bleibt_geloescht_und_behaelt_spaete_aenderungen() {
        let ([a, b], mut s, id) = zwei_mit_welt();
        let fach = a.d.loesche_arbeitsbereich(&id).unwrap();
        b.schreibe("Welt/artikel/Haus.md", &artikel("alle", "noch geändert"));
        s.gleiche_ab(&a);
        let plan = b.d.plane_geraeteabgleich(&b.gs, s.version, &s.bund, &Wache::default()).unwrap();
        assert_eq!(plan.nachzuegler, BTreeMap::from([("Welt".to_string(), 1)]));
        ruhe(&mut s, &[&b, &a]);
        for g in [&a, &b] {
            assert!(namen(g).is_empty() && !g.d.wurzel.join("Welt").exists());
            assert!(g.lies(&format!("papierkorb/{fach}/inhalt/Welt/artikel/Haus.md")).contains("noch geändert"));
            assert_eq!(g.d.papierkorb().unwrap().len(), 1);
        }
        // Zurückgeholt kommt alles wieder, auch auf dem anderen Gerät.
        a.d.stelle_wieder_her(&fach).unwrap();
        ruhe(&mut s, &[&a, &b]);
        for g in [&a, &b] {
            assert_eq!(namen(g), ["Welt"]);
            assert!(g.lies("Welt/artikel/Haus.md").contains("noch geändert"));
            assert!(g.d.papierkorb().unwrap().is_empty(), "kein leeres Fach bleibt");
        }
    }

    #[test]
    fn endgueltig_geloeschter_bereich_kommt_nicht_wieder() {
        let ([a, b], mut s, id) = zwei_mit_welt();
        let fach = a.d.loesche_arbeitsbereich(&id).unwrap();
        a.d.loesche_endgueltig(&fach).unwrap();
        b.schreibe("Welt/artikel/Haus.md", &artikel("alle", "zu spät"));
        ruhe(&mut s, &[&a, &b]);
        for g in [&a, &b] {
            assert!(namen(g).is_empty() && g.d.papierkorb().unwrap().is_empty());
        }
        let e = b.d.geraete_ersetzt();
        assert_eq!(e.len(), 1, "die späte Änderung ist nicht verloren");
        assert!(b.lies(&e[0].ablage).contains("zu spät"));
    }

    #[test]
    fn vertauschte_namen_mischen_nichts() {
        let ([a, b], mut s, welt) = zwei_mit_welt();
        let nord = bereich(&a, "Nord");
        a.schreibe("Nord/artikel/Turm.md", &artikel("alle", "Turm").replace("hafen0001", "turm00001"));
        ruhe(&mut s, &[&a, &b]);
        for (id, name) in [(&welt, "Zwischen"), (&nord, "Welt"), (&welt, "Nord")] {
            nenne(&a, id, name);
        }
        b.schreibe("Welt/artikel/Haus.md", &artikel("alle", "geändert"));
        ruhe(&mut s, &[&a, &b]);
        for g in [&a, &b] {
            assert_eq!(namen(g), ["Nord", "Welt"]);
            assert!(g.lies("Nord/artikel/Haus.md").contains("geändert"));
            assert!(g.d.wurzel.join("Welt/artikel/Turm.md").is_file() && !g.d.wurzel.join("Welt/artikel/Haus.md").exists());
        }
    }

    /// Umbenannt, während der Abgleich gerade holt: Der alte Ordner entsteht
    /// nicht neu.
    #[test]
    fn umbenennen_mitten_im_holen() {
        let ([a, b], mut s, id) = zwei_mit_welt();
        for n in 0..3 {
            a.schreibe(&format!("Welt/artikel/N{n}.md"), &artikel("alle", "x").replace("hafen0001", &format!("neu00000{n}")));
        }
        s.gleiche_ab(&a);
        let plan = b.d.plane_geraeteabgleich(&b.gs, s.version, &s.bund, &Wache::default()).unwrap();
        let mut n = 0;
        let ergebnis = b.d.wende_geraeteplan_an(&plan, 7, &mut |t| {
            n += 1;
            if n == 2 {
                nenne(&b, &id, "Reich");
            }
            Ok(s.teile[t].clone())
        });
        assert!(ergebnis.unwrap().neu_planen);
        assert!(!b.d.wurzel.join("Welt").exists());
        ruhe(&mut s, &[&b, &a]);
        for g in [&a, &b] {
            assert_eq!(namen(g), ["Reich"]);
            assert_eq!(artikeldateien(g).len(), 4);
        }
    }

    /// Gelöscht, während der Abgleich gerade holt: Der Bereich bleibt
    /// gelöscht, und was noch ankam, liegt bei ihm im Papierkorb.
    #[test]
    fn loeschen_mitten_im_holen() {
        for wann in 1..=3 {
            let ([a, b], mut s, id) = zwei_mit_welt();
            for n in 0..3 {
                a.schreibe(&format!("Welt/artikel/N{n}.md"), &artikel("alle", "spät").replace("hafen0001", &format!("neu00000{n}")));
            }
            s.gleiche_ab(&a);
            let plan = b.d.plane_geraeteabgleich(&b.gs, s.version, &s.bund, &Wache::default()).unwrap();
            let (mut n, mut fach) = (0, String::new());
            let ergebnis = b.d.wende_geraeteplan_an(&plan, 7, &mut |t| {
                n += 1;
                if n == wann {
                    fach = b.d.loesche_arbeitsbereich(&id).unwrap();
                }
                Ok(s.teile[t].clone())
            });
            assert!(ergebnis.unwrap().neu_planen, "{wann}");
            ruhe(&mut s, &[&b, &a]);
            for g in [&a, &b] {
                assert!(namen(g).is_empty() && !g.d.wurzel.join("Welt").exists(), "{wann}");
                assert_eq!(g.d.papierkorb().unwrap().len(), 1, "{wann}");
                for datei in ["Haus", "N0", "N1", "N2"] {
                    assert!(g.d.wurzel.join(format!("papierkorb/{fach}/inhalt/Welt/artikel/{datei}.md")).is_file(), "{wann} {datei}");
                }
            }
        }
    }

    /// Was ein Spieler aus dem Stand dieses Geräts bekäme, als Text.
    fn spielersicht(g: &Probe) -> String {
        let e = g.d.entwurf(&crate::sicht::Betrachter::Zuschauer).unwrap();
        e.dateien
            .values()
            .map(|(_, q)| match q {
                crate::spielerpaket::Quelle::Text(t) => String::from_utf8_lossy(t).into_owned(),
                _ => String::new(),
            })
            .collect()
    }

    /// Umbenennen, Löschen und Zurückholen zeigen Spielern zu keinem
    /// Zeitpunkt mehr als vorher, auch nicht mitten im Abgleich (0.5.2, B8).
    #[test]
    fn spieler_sehen_beim_umziehen_nie_mehr() {
        for fall in ["umbenennen", "loeschen"] {
            for zuerst in [0, 1] {
                let ([a, b], mut s, id) = zwei_mit_welt();
                a.schreibe("Welt/artikel/Geheim.md", &artikel("spielleiter", "GEHEIM eins").replace("hafen0001", "geheim001").replace("Hafen", "Gruft"));
                ruhe(&mut s, &[&a, &b]);
                let pruefe = |g: &Probe, wo: &str| {
                    let t = spielersicht(g);
                    assert!(!t.contains("GEHEIM") && !t.contains("Gruft"), "{fall} {zuerst} {wo}");
                };
                assert!(spielersicht(&a).contains("eins"), "Offenes kommt an, sonst prüft der Test nichts");
                let fach = if fall == "umbenennen" {
                    nenne(&a, &id, "Reich");
                    None
                } else {
                    Some(a.d.loesche_arbeitsbereich(&id).unwrap())
                };
                b.schreibe("Welt/artikel/Geheim.md", &artikel("spielleiter", "GEHEIM zwei").replace("hafen0001", "geheim001").replace("Hafen", "Gruft"));
                b.schreibe("Welt/artikel/Neu.md", &artikel("spielleiter", "GEHEIM neu").replace("hafen0001", "geheim002"));
                let mut runde = |folge: [&Probe; 2]| {
                    for g in folge.into_iter().chain(folge) {
                        let plan = g.d.plane_geraeteabgleich(&g.gs, s.version, &s.bund, &Wache::default()).unwrap();
                        let teile = s.teile.clone();
                        g.d.wende_geraeteplan_an(&plan, 7, &mut |t| {
                            pruefe(g, "mitten im Abgleich");
                            Ok(teile[t].clone())
                        })
                        .unwrap();
                        pruefe(g, "nach dem Holen");
                        s.gleiche_ab(g);
                        pruefe(g, "nach dem Abgleich");
                    }
                };
                runde(if zuerst == 0 { [&a, &b] } else { [&b, &a] });
                if let Some(fach) = fach {
                    a.d.stelle_wieder_her(&fach).unwrap();
                    pruefe(&a, "nach dem Zurückholen");
                    runde([&a, &b]);
                }
                for g in [&a, &b] {
                    assert_eq!(namen(g), [if fall == "umbenennen" { "Reich" } else { "Welt" }]);
                    assert!(spielersicht(g).contains("eins"), "{fall}: Offenes bleibt sichtbar");
                }
            }
        }
    }

    /// Eine App bis 0.5.1 nennt keine Kennungen: Der Abgleich läuft trotzdem.
    #[test]
    fn bund_ohne_kennungen_bleibt_lesbar() {
        let ([a, b], mut s, id) = zwei_mit_welt();
        s.bund.bereiche.clear();
        let alt: Bund = serde_json::from_str(&serde_json::to_string(&s.bund).unwrap()).unwrap();
        assert_eq!(alt.dateien, s.bund.dateien);
        nenne(&a, &id, "Reich");
        b.schreibe("Welt/artikel/Haus.md", &artikel("alle", "zwei"));
        ruhe(&mut s, &[&a, &b]);
        assert!(a.lies("Reich/artikel/Haus.md").contains("zwei"));
        assert_eq!(s.bund.bereiche.len(), 1, "danach stehen sie darin");
    }
}
