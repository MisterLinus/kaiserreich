//! Das gemeinsame Archiv auf dem Server (Phase 3, Schritt 12c), auf der
//! Seite der App.
//!
//! **Bei der Spielleitung:** Was ein Spieler sehen darf, steht im selben
//! Entwurf wie beim Spielerpaket (`spielerpaket.rs`): Geheimes ist
//! herausgeschnitten, nicht versteckt. Jede Datei daraus ist ein Teil. Sein
//! Name und sein Schlüssel ergeben sich aus dem Inhalt und einem Geheimnis,
//! das nur die Spielleitung kennt (HMAC-SHA-256). Darum liegt ein Teil, den
//! mehrere Spieler gleich sehen, nur einmal auf dem Server, und der Server
//! kann nicht raten, was darin steht.
//!
//! Je Spieler entsteht ein Schlüsselbund: welche Datei aus welchem Teil
//! kommt, mit dessen Schlüssel. Er ist mit dem Kontoschlüssel des Spielers
//! verschlossen. Bilder, die er noch nicht sehen darf, stehen darin nur als
//! Teil, ohne Pfad und ohne Schlüssel; er lädt sie verschlossen mit. Wird ein
//! Bild freigegeben, kommt nur noch sein Schlüssel.
//!
//! **Beim Spieler:** Die App holt den Bund, lädt nur die Teile, die ihr
//! fehlen, und legt jede Datei mit seinem Kontoschlüssel verschlüsselt in
//! seinen Datenordner, wie beim Einlesen eines Pakets. Was nicht im Bund
//! steht, verschwindet am Ende, auch nach einem abgebrochenen Laden; nur das
//! Eigene des Spielers bleibt. Bricht das Laden ab, geht es beim nächsten Mal
//! weiter: Fertige Dateien erkennt die App an ihrer Prüfsumme.
//!
//! **Live (Schritt 12d):** Die Zeiten im Kopf eines Artikels ändern sich in
//! der Fassung eines Spielers nur, wenn sich für ihn sichtbar etwas geändert
//! hat. Eine Änderung nur an Geheimem ergibt darum für ihn denselben Teil,
//! keinen neuen Stand und keinen Hinweis. Welche Artikel neu sind, erkennt
//! erst seine App beim Vergleich; der Server erfährt es nie. „Kleine
//! Änderungen“ der Spielleitung stehen im verschlossenen Bund und lösen
//! keinen Hinweis aus.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use jiff::Timestamp;

use crate::ablage;
use crate::artikel::Artikel;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::geraete::Wache;
use crate::kennung::Kennung;
use crate::krypto::{self, Schluessel, SchluesselId};
use crate::schutz;
use crate::spielerpaket::{self, GESPERRT, NEU_FUER_DICH, Neuigkeit, Quelle, Welt, schluessel_id};

const FORMATVERSION: u32 = 1;
/// Bei der Spielleitung, im Ordner der Spielerpakete: das Geheimnis und
/// was zuletzt hochgeladen wurde.
const MERKDATEI: &str = "archiv.toml";
/// Bei der Spielleitung: je Konto und Artikel, wann er sich für dieses Konto
/// zuletzt sichtbar geändert hat, und was zuletzt gesendet wurde (12d).
const ZEITEN: &str = "archiv-zeiten.json";
/// Bei der Spielleitung, nur auf diesem Gerät: welche Mediendatei zu welchem
/// Teil gehört. Größe und Zeit gelten nur hier; reiste die Liste mit, änderte
/// sie jedes Gerät für sich, und zwei Geräte sendeten sie ohne Ende hin und her.
pub(crate) const MEDIEN: &str = "archiv-medien.json";
/// Bei der Spielleitung: Artikel mit „Kleine Änderung, kein Hinweis“, die
/// noch nicht gesendet sind (12d).
const LEISE: &str = "archiv-leise.toml";
/// Beim Spieler: der zuletzt vollständig geladene Stand.
pub const STAND: &str = "archivstand.toml";
/// So viele Einträge behält „Neu für dich“ beim Spieler.
const NEU_HOECHSTENS: usize = 200;
/// Größer darf eine einzelne Datei nicht sein (4 GB). Linus, 20.12.: Auch
/// große Bilder sollen mit hochgeladen werden.
pub const TEIL_HOECHSTENS: u64 = 4 * 1024 * 1024 * 1024;

// ---------- Teile ----------

fn mac(geheimnis: &[u8], zweck: &[u8], bytes: &[u8]) -> [u8; 32] {
    let mut m =
        <Hmac<Sha256> as KeyInit>::new_from_slice(geheimnis).expect("HMAC nimmt jede Länge");
    m.update(zweck);
    m.update(&[0]);
    m.update(bytes);
    let r = m.finalize().into_bytes();
    let mut aus = [0u8; 32];
    aus.copy_from_slice(&r);
    aus
}

/// Name und Schlüssel eines Teils, aus seinem Inhalt.
fn teil_von(geheimnis: &[u8], bytes: &[u8]) -> (String, Schluessel) {
    let id = schutz::hex(&mac(geheimnis, b"kaiserreich/teil", bytes)[..16]);
    let schluessel =
        Schluessel::aus(&mac(geheimnis, b"kaiserreich/teilschluessel", bytes)).expect("32 Byte");
    (id, schluessel)
}

/// Unter dieser Kennung steht der Schlüssel eines Teils im Kopf des Teils.
fn teilschloss(s: &Schluessel) -> SchluesselId {
    let summe = Sha256::digest([b"kaiserreich/teil/".as_slice(), s.bytes()].concat());
    summe[..8].try_into().expect("lang genug")
}

fn summe(bytes: &[u8]) -> String {
    schutz::hex(&Sha256::digest(bytes)[..16])
}

fn ist_teilname(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// Öffnet einen verschlossenen Teil mit seinem Schlüssel.
fn oeffne(schluessel: &Schluessel, verschlossen: &[u8], pfad: &Path) -> Ergebnis<Vec<u8>> {
    let id = teilschloss(schluessel);
    let schon = krypto::bekannter_schluessel(&id).is_some();
    krypto::merke_schluessel(id, schluessel.clone());
    let offen = krypto::entschluessle(verschlossen, pfad);
    if !schon {
        krypto::vergiss_schluessel(id);
    }
    offen
}

// ---------- Der Schlüsselbund ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Eintrag {
    teil: String,
    schluessel: String,
    /// Prüfsumme des Inhalts: So erkennt die Spieler-App Fertiges.
    summe: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Bund {
    formatversion: u32,
    konto: Kennung,
    generation: u32,
    stand: String,
    erstellt: u64,
    welten: Vec<Welt>,
    /// Pfad ab dem Datenordner des Spielers: `<Welt>/…`.
    dateien: BTreeMap<String, Eintrag>,
    /// Bilder, die er noch nicht sehen darf: nur der Teil.
    #[serde(default)]
    gesperrt: BTreeSet<String>,
    /// Artikel (Pfade wie in `dateien`), deren letzte Änderung eine kleine
    /// war: Sie kommen an, aber ohne Hinweis (12d).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    leise: BTreeSet<String>,
    /// Lange Fassungen von Hintergründen, die der Spieler nur auf Wunsch lädt
    /// (0.5.4). Eine ältere App übergeht sie.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    auf_wunsch: BTreeMap<String, Angebot>,
}

/// Eine lange Fassung, die ein Spieler laden kann: wie groß, und woraus.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Angebot {
    groesse: u64,
    dateien: BTreeMap<String, Eintrag>,
}

impl Bund {
    /// Ändert sich am Inhalt nichts, bleibt der Fingerabdruck gleich.
    fn fingerabdruck(&self) -> String {
        let inhalt = serde_json::to_vec(&(
            &self.generation,
            &self.welten,
            &self.dateien,
            &self.gesperrt,
        ))
        .expect("immer schreibbar");
        if self.auf_wunsch.is_empty() {
            return summe(&inhalt);
        }
        // Nur mit Angeboten anders als bisher, sonst bekäme jeder Spieler
        // nach dem Update einen neuen Stand.
        let angebote = serde_json::to_vec(&self.auf_wunsch).expect("immer schreibbar");
        summe(&[inhalt, angebote].concat())
    }

    fn schluessel_zu(&self, teil: &str) -> Option<Schluessel> {
        self.dateien
            .values()
            .find(|e| e.teil == teil)
            .and_then(|e| schutz::aus_hex(&e.schluessel))
            .and_then(|b| Schluessel::aus(&b))
    }
}

// ---------- Bei der Spielleitung ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Merkliste {
    #[serde(default)]
    geheimnis: String,
    /// Bis 0.4.8 stand die Liste der Medien hier; seither liegt sie in
    /// [`MEDIEN`]. Gelesen wird sie noch einmal, geschrieben nicht mehr.
    #[serde(default, skip_serializing)]
    medien: BTreeMap<String, Medienteil>,
    /// Je Konto: was zuletzt hochgeladen wurde.
    #[serde(default)]
    buende: BTreeMap<String, Hochgeladen>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Medienteil {
    pruefwert: String,
    teil: String,
    schluessel: String,
    summe: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Hochgeladen {
    fingerabdruck: String,
    stand: String,
}

/// Ob sich zwei Fassungen eines Artikels nur in Tags, Schlagworten und
/// Zeiten unterscheiden (0.4.1: so etwas gehört nicht in „Neu für dich“).
///
/// Seit 0.4.2 zählen auch Verweise auf Artikel nicht, die in diesem Abgleich
/// erst sichtbar werden oder wegfallen (`wechselnde`), und nicht, wohin der
/// Artikel gehängt wurde: Gibt die Spielleitung X frei, meldet sich nur X
/// (E-143), nicht jeder Artikel, der auf X verweist.
fn nur_nebenbei_anders(vorher: &[u8], nachher: &[u8], wechselnde: &BTreeSet<String>) -> bool {
    let niemand = crate::sicht::Betrachter::Spieler {
        konto: Kennung::neu(),
        gruppen: Vec::new(),
    };
    let sicht = |k: &str| Some(!wechselnde.contains(k));
    let ohne = |b: &[u8]| {
        let a = Artikel::lies(&String::from_utf8_lossy(b)).ok()?;
        a.fuer_im(&niemand, &sicht).map(|mut a| {
            a.kopf.typ.clear();
            a.kopf.unter = None;
            a.kopf.tags.clear();
            a.kopf.schlagworte.clear();
            a.kopf.schlagworte_fest = false;
            a.kopf.geaendert = a.kopf.erstellt;
            a.kopf.inhalt_geaendert = None;
            a
        })
    };
    matches!((ohne(vorher), ohne(nachher)), (Some(a), Some(b)) if a == b)
}

/// Wann sich ein Artikel für ein Konto zuletzt sichtbar geändert hat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Sichtzeit {
    /// Prüfsumme seiner Fassung ohne die Zeiten.
    summe: String,
    geaendert: Timestamp,
    #[serde(default)]
    inhalt_geaendert: Option<Timestamp>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Zeitenliste {
    /// Konto → Pfad beim Spieler → Zeit.
    #[serde(default)]
    konten: BTreeMap<String, BTreeMap<String, Sichtzeit>>,
    /// Was zuletzt gesendet wurde: je Artikel ein Fingerabdruck über alle
    /// Konten. Daran zählt „Änderungen senden (n)“.
    #[serde(default)]
    gesendet: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Leiseliste {
    /// Kennung des Artikels → wann er zuletzt leise gespeichert wurde.
    #[serde(default)]
    artikel: BTreeMap<String, u64>,
}

/// Zählt eine Änderung an dieser Datei als etwas, das auf das Senden wartet?
/// Neben den Artikeln auch freigegebene Kommentare (0.5.3) und geteilte Ordner (0.6.5).
fn zaehlt_als_aenderung(rel: &str) -> bool {
    ist_artikelpfad(rel) || (rel.contains("/kommentare/") && rel.ends_with(".json")) || rel.ends_with("/geteilt/ordner.json")
}

fn ist_artikelpfad(rel: &str) -> bool {
    rel.contains("/artikel/") && rel.ends_with(".md")
}

/// Die Kennung eines Artikels aus seinem Pfad beim Spieler.
fn kennung_aus(rel: &str) -> Option<&str> {
    rel.rsplit('/').next()?.strip_suffix(".md")
}

/// Ein Artikel, wie ihn ein Spieler bekommt: Seine Zeiten ändern sich nur,
/// wenn sich für ihn sichtbar etwas geändert hat. Liefert die Bytes und die
/// Zeit, die ab jetzt gilt.
fn mit_sichtbaren_zeiten(
    bytes: Vec<u8>,
    gemerkt: Option<&Sichtzeit>,
) -> (Vec<u8>, Option<Sichtzeit>) {
    let Ok(mut a) = Artikel::lies(&String::from_utf8_lossy(&bytes)) else {
        return (bytes, None);
    };
    let mut ohne = a.clone();
    ohne.kopf.geaendert = Timestamp::UNIX_EPOCH;
    ohne.kopf.inhalt_geaendert = None;
    let Ok(text) = ohne.schreibe() else {
        return (bytes, None);
    };
    let s = summe(text.as_bytes());
    match gemerkt {
        Some(g) if g.summe == s => {
            if a.kopf.geaendert == g.geaendert && a.kopf.inhalt_geaendert == g.inhalt_geaendert {
                return (bytes, Some(g.clone()));
            }
            a.kopf.geaendert = g.geaendert;
            a.kopf.inhalt_geaendert = g.inhalt_geaendert;
            match a.schreibe() {
                Ok(t) => (t.into_bytes(), Some(g.clone())),
                Err(_) => (bytes, Some(g.clone())),
            }
        }
        _ => {
            let neu = Sichtzeit {
                summe: s,
                geaendert: a.kopf.geaendert,
                inhalt_geaendert: a.kopf.inhalt_geaendert,
            };
            (bytes, Some(neu))
        }
    }
}

enum Teilquelle {
    Text(Vec<u8>),
    Datei(PathBuf),
}

/// Ein Teil, bereit zum Hochladen.
pub struct Archivteil {
    pub id: String,
    /// Wofür er gebraucht wird, für Meldungen (Pfad beim Spieler).
    pub pfad: String,
    quelle: Teilquelle,
    schluessel: Schluessel,
    geheimnis: Arc<Vec<u8>>,
}

impl Archivteil {
    /// Der Teil, wie er auf den Server geht: verschlossen. Hat sich die
    /// Datei seit der Planung geändert, scheitert das.
    pub fn verschlossen(&self) -> Ergebnis<Vec<u8>> {
        let gelesen;
        let bytes: &[u8] = match &self.quelle {
            Teilquelle::Text(b) => b,
            Teilquelle::Datei(p) => {
                gelesen = ablage::lies_bytes(p)?;
                &gelesen
            }
        };
        if teil_von(&self.geheimnis, bytes).0 != self.id {
            return Err(Fehler::TeilGeaendert(self.pfad.clone()));
        }
        Ok(krypto::verschluessle(
            &self.schluessel,
            teilschloss(&self.schluessel),
            bytes,
        ))
    }
}

/// Der Bund eines Kontos, bereit zum Hochladen.
pub struct Archivbund {
    pub konto: String,
    pub anzeigename: String,
    pub stand: String,
    /// Alle Teile, die dieses Konto laden darf.
    pub teile: Vec<String>,
    /// Was der Server bekommt: Länge des offenen Kopfs (u32, LE), der Kopf
    /// (JSON: Stand und Teile), dann der verschlossene Bund.
    pub inhalt: Vec<u8>,
    /// Seit dem letzten Hochladen hat sich für ihn nichts geändert.
    pub unveraendert: bool,
    fingerabdruck: String,
}

/// Was hochzuladen ist.
pub struct Archivplan {
    /// Jeder Teil nur einmal.
    pub teile: Vec<Archivteil>,
    pub buende: Vec<Archivbund>,
    /// Dateien über 4 GB bleiben daheim.
    pub zu_gross: Vec<String>,
    /// Konten, die noch keinen Paketschlüssel haben (von vor Schritt 10).
    pub ohne_schluessel: Vec<String>,
    /// Je Artikel ein Fingerabdruck über alle Konten (für die Zählung).
    artikel: BTreeMap<String, String>,
}

impl Datenordner {
    fn merkdatei(&self) -> PathBuf {
        self.wurzel.join(spielerpaket::ORDNER).join(MERKDATEI)
    }

    fn lies_merkliste(&self) -> Merkliste {
        ablage::lies_text(&self.merkdatei())
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Wie [`Self::lies_merkliste`], aber nur eine fehlende Datei gilt als leer.
    fn lies_merkliste_sicher(&self) -> Ergebnis<Merkliste> {
        let pfad = self.merkdatei();
        if !pfad.exists() {
            return Ok(Merkliste::default());
        }
        toml::from_str(&ablage::lies_text(&pfad)?).map_err(|e| Fehler::EinstellungUnlesbar {
            pfad,
            grund: e.to_string(),
        })
    }

    fn mediendatei(&self) -> PathBuf {
        self.wurzel.join(spielerpaket::ORDNER).join(MEDIEN)
    }

    /// Je Mediendatei (Pfad beim Spieler): Teil, solange sie sich nicht ändert.
    fn lies_medienteile(&self) -> Option<BTreeMap<String, Medienteil>> {
        ablage::lies_bytes(&self.mediendatei())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
    }

    fn schreibe_merkliste(&self, m: &Merkliste) -> Ergebnis<()> {
        // Wurde mitten im Senden gesperrt, entsteht hier nichts Offenes.
        self.pruefe_noch_offen(false)?;
        ablage::schreibe_atomar(
            &self.merkdatei(),
            toml::to_string(m).expect("immer schreibbar").as_bytes(),
        )
    }

    fn zeitendatei(&self) -> PathBuf {
        self.wurzel.join(spielerpaket::ORDNER).join(ZEITEN)
    }

    fn lies_zeiten(&self) -> Zeitenliste {
        ablage::lies_bytes(&self.zeitendatei())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn schreibe_zeiten(&self, z: &Zeitenliste) -> Ergebnis<()> {
        self.pruefe_noch_offen(false)?;
        ablage::schreibe_atomar(
            &self.zeitendatei(),
            &serde_json::to_vec(z).expect("immer schreibbar"),
        )
    }

    fn leisedatei(&self) -> PathBuf {
        self.wurzel.join(spielerpaket::ORDNER).join(LEISE)
    }

    fn lies_leise(&self) -> Leiseliste {
        ablage::lies_text(&self.leisedatei())
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Merkt, ob die letzte Änderung an einem Artikel eine kleine war
    /// („Kleine Änderung, kein Hinweis“, 12d). Ein normales Speichern danach
    /// hebt das wieder auf.
    pub fn merke_leise(&self, kennung: &str, leise: bool, jetzt: u64) -> Ergebnis<()> {
        let mut l = self.lies_leise();
        let vorher = l.artikel.contains_key(kennung);
        if leise {
            l.artikel.insert(kennung.to_string(), jetzt);
        } else if vorher {
            l.artikel.remove(kennung);
        } else {
            return Ok(());
        }
        if let Some(o) = self.leisedatei().parent() {
            crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
        }
        ablage::schreibe_atomar(
            &self.leisedatei(),
            toml::to_string(&l).expect("immer schreibbar").as_bytes(),
        )
    }

    /// Nach dem Senden: Was bis `bis` leise gespeichert wurde, ist unterwegs.
    pub fn vergiss_leise(&self, bis: u64) -> Ergebnis<()> {
        self.pruefe_noch_offen(false)?;
        let mut l = self.lies_leise();
        let vorher = l.artikel.len();
        l.artikel.retain(|_, zeit| *zeit > bis);
        if l.artikel.len() == vorher {
            return Ok(());
        }
        ablage::schreibe_atomar(
            &self.leisedatei(),
            toml::to_string(&l).expect("immer schreibbar").as_bytes(),
        )
    }

    /// Wie viele Artikel sich seit dem letzten Senden geändert haben, neu
    /// dazukamen oder wegfielen, über alle Konten. `None`, solange nicht
    /// bekannt ist, was zuletzt gesendet wurde.
    pub fn offene_aenderungen(&self, plan: &Archivplan) -> Option<usize> {
        let z = self.lies_zeiten();
        let gesendet = z.gesendet.as_ref()?;
        let anders = plan
            .artikel
            .iter()
            .filter(|(rel, fp)| gesendet.get(*rel) != Some(*fp))
            .count();
        let weg = gesendet
            .keys()
            .filter(|rel| !plan.artikel.contains_key(*rel))
            .count();
        Some(anders + weg)
    }

    /// Nach dem Senden eines ganzen Plans: Er gilt als gesendet.
    pub fn merke_gesendet(&self, plan: &Archivplan) -> Ergebnis<()> {
        let mut z = self.lies_zeiten();
        z.gesendet = Some(plan.artikel.clone());
        self.schreibe_zeiten(&z)
    }

    /// Plant das Hochladen: je Konto, was es sehen darf, als Teile und Bund.
    /// Geht nur, solange die Spielleitung angemeldet ist.
    ///
    /// Was es sich merkt, schreibt es unter der Schreibsperre der `wache`:
    /// frisch gelesen, geprüft und geschrieben in einem Zug. Der Aufrufer darf
    /// die Sperre nicht selbst halten.
    pub fn plane_spielerarchiv(&self, jetzt: u64, wache: &Wache) -> Ergebnis<Archivplan> {
        let brauchbar = |m: &Merkliste| schutz::aus_hex(&m.geheimnis).filter(|g| g.len() == 32);
        let mut merk = self.lies_merkliste();
        if brauchbar(&merk).is_none() {
            // Sofort sichern: Ohne dasselbe Geheimnis wäre beim nächsten Mal
            // jeder Teil neu.
            merk = self.schreibe_unter(wache, false, || {
                let mut m = self.lies_merkliste_sicher()?;
                if brauchbar(&m).is_none() {
                    m.geheimnis = schutz::hex(&krypto::zufall::<32>());
                    self.schreibe_merkliste(&m)?;
                }
                Ok(m)
            })?;
        }
        let geheimnis = brauchbar(&merk).ok_or(Fehler::Gesperrt)?;
        let gemerkte_medien = self.lies_medienteile();
        let mut medien_geaendert = gemerkte_medien.is_none();
        let mut medien = gemerkte_medien.unwrap_or_else(|| std::mem::take(&mut merk.medien));
        let geheimnis = Arc::new(geheimnis);
        let mut plan = Archivplan {
            teile: Vec::new(),
            buende: Vec::new(),
            zu_gross: Vec::new(),
            ohne_schluessel: Vec::new(),
            artikel: BTreeMap::new(),
        };
        let mut zeiten = self.lies_zeiten();
        let zeiten_vorher = zeiten.konten.clone();
        let mut neue_zeiten: BTreeMap<String, BTreeMap<String, Sichtzeit>> = BTreeMap::new();
        let leise = self.lies_leise();
        let mut je_artikel: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut teile: BTreeMap<String, Archivteil> = BTreeMap::new();
        for konto in self.archivkonten()? {
            let pk = match self.paketkonto(&konto) {
                Ok(pk) => pk,
                Err(Fehler::PaketOhneSchluessel) => {
                    plan.ohne_schluessel.push(konto.to_string());
                    continue;
                }
                Err(f) => return Err(f),
            };
            let entwurf = self.entwurf(&pk.betrachter)?;
            let mut bund = Bund {
                formatversion: FORMATVERSION,
                konto: pk.kennung.clone(),
                generation: pk.generation,
                stand: String::new(),
                erstellt: jetzt,
                welten: entwurf.welten.clone(),
                dateien: BTreeMap::new(),
                gesperrt: BTreeSet::new(),
                leise: BTreeSet::new(),
                auf_wunsch: BTreeMap::new(),
            };
            let gemerkte_zeiten = zeiten.konten.remove(konto.als_str()).unwrap_or_default();
            let kontozeiten = neue_zeiten.entry(konto.to_string()).or_default();
            let auf_wunsch = entwurf.auf_wunsch.into_iter().flat_map(|(video, dateien)| dateien.into_iter().map(move |d| (Some(video.clone()), d)));
            for (wunsch, (rel, (pruefwert, quelle))) in entwurf.dateien.into_iter().map(|d| (None, d)).chain(auf_wunsch) {
                let groesse = match (&wunsch, &quelle) {
                    (Some(_), Quelle::Medium { pfad, .. }) => krypto::inhaltsgroesse(pfad).unwrap_or(0),
                    _ => 0,
                };
                let (eintrag, gesperrt, teilquelle) = match quelle {
                    Quelle::Text(bytes) => {
                        let bytes = if ist_artikelpfad(&rel) {
                            let (b, z) = mit_sichtbaren_zeiten(bytes, gemerkte_zeiten.get(&rel));
                            if let Some(z) = z {
                                kontozeiten.insert(rel.clone(), z);
                            }
                            if kennung_aus(&rel).is_some_and(|k| leise.artikel.contains_key(k)) {
                                bund.leise.insert(rel.clone());
                            }
                            b
                        } else {
                            bytes
                        };
                        let (id, s) = teil_von(&geheimnis, &bytes);
                        let e = Eintrag {
                            teil: id,
                            schluessel: schutz::hex(s.bytes()),
                            summe: summe(&bytes),
                        };
                        (e, false, Teilquelle::Text(bytes))
                    }
                    Quelle::Medium { pfad, gesperrt } => {
                        let bekannt = medien
                            .get(&rel)
                            .filter(|m| m.pruefwert == pruefwert)
                            .cloned();
                        let m = match bekannt {
                            Some(m) => m,
                            None => {
                                let groesse = krypto::inhaltsgroesse(&pfad).unwrap_or(0);
                                if groesse > TEIL_HOECHSTENS {
                                    if !plan.zu_gross.contains(&rel) {
                                        plan.zu_gross.push(rel.clone());
                                    }
                                    continue;
                                }
                                let bytes = ablage::lies_bytes(&pfad)?;
                                let (id, s) = teil_von(&geheimnis, &bytes);
                                let m = Medienteil {
                                    pruefwert: pruefwert.clone(),
                                    teil: id,
                                    schluessel: schutz::hex(s.bytes()),
                                    summe: summe(&bytes),
                                };
                                medien.insert(rel.clone(), m.clone());
                                medien_geaendert = true;
                                m
                            }
                        };
                        let e = Eintrag {
                            teil: m.teil,
                            schluessel: m.schluessel,
                            summe: m.summe,
                        };
                        (e, gesperrt, Teilquelle::Datei(pfad))
                    }
                };
                let schluessel = schutz::aus_hex(&eintrag.schluessel)
                    .and_then(|b| Schluessel::aus(&b))
                    .ok_or(Fehler::TeilGeaendert(rel.clone()))?;
                teile.entry(eintrag.teil.clone()).or_insert(Archivteil {
                    id: eintrag.teil.clone(),
                    pfad: rel.clone(),
                    quelle: teilquelle,
                    schluessel,
                    geheimnis: geheimnis.clone(),
                });
                if let Some(video) = wunsch {
                    let angebot = bund.auf_wunsch.entry(video).or_default();
                    angebot.groesse += groesse;
                    angebot.dateien.insert(rel, eintrag);
                } else if gesperrt {
                    bund.gesperrt.insert(eintrag.teil);
                } else {
                    if zaehlt_als_aenderung(&rel) {
                        je_artikel
                            .entry(rel.clone())
                            .or_default()
                            .push(format!("{konto}:{}", eintrag.teil));
                    }
                    bund.dateien.insert(rel, eintrag);
                }
            }
            let offen: BTreeSet<&String> = bund.dateien.values().map(|e| &e.teil).collect();
            bund.gesperrt.retain(|t| !offen.contains(t));

            let fingerabdruck = bund.fingerabdruck();
            let vorher = merk.buende.get(konto.als_str());
            let unveraendert = vorher.is_some_and(|h| h.fingerabdruck == fingerabdruck);
            bund.stand = match vorher {
                Some(h) if unveraendert => h.stand.clone(),
                _ => schutz::hex(&krypto::zufall::<8>()),
            };
            let teilliste: Vec<String> = bund
                .dateien
                .values()
                .map(|e| e.teil.clone())
                .chain(bund.gesperrt.iter().cloned())
                .chain(bund.auf_wunsch.values().flat_map(|a| a.dateien.values()).map(|e| e.teil.clone()))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let kopf = serde_json::to_vec(&serde_json::json!({
                "stand": bund.stand,
                "teile": teilliste,
            }))
            .expect("immer schreibbar");
            let verschlossen = krypto::verschluessle(
                &pk.schluessel,
                schluessel_id(&pk.kennung, pk.generation),
                &serde_json::to_vec(&bund).expect("immer schreibbar"),
            );
            let mut inhalt = (kopf.len() as u32).to_le_bytes().to_vec();
            inhalt.extend_from_slice(&kopf);
            inhalt.extend_from_slice(&verschlossen);
            plan.buende.push(Archivbund {
                konto: konto.to_string(),
                anzeigename: pk.anzeigename.clone(),
                stand: bund.stand.clone(),
                teile: teilliste,
                inhalt,
                unveraendert,
                fingerabdruck,
            });
        }
        // Medien, die es nicht mehr gibt, vergisst die Liste.
        let gebraucht: BTreeSet<&String> = teile.values().map(|t| &t.pfad).collect();
        let vorher = medien.len();
        medien.retain(|rel, m| gebraucht.contains(rel) || teile.contains_key(&m.teil));
        if medien_geaendert || medien.len() != vorher {
            self.schreibe_unter(wache, false, || {
                ablage::schreibe_atomar(
                    &self.mediendatei(),
                    &serde_json::to_vec(&medien).expect("immer schreibbar"),
                )
            })?;
        }
        plan.teile = teile.into_values().collect();
        plan.artikel = je_artikel
            .into_iter()
            .map(|(rel, mut l)| {
                l.sort();
                (rel, summe(l.join("\n").as_bytes()))
            })
            .collect();
        // Konten und Artikel, die es nicht mehr gibt, fallen aus der Liste.
        // Kam sie inzwischen von einem anderen Gerät, gilt dessen Stand.
        if zeiten_vorher != neue_zeiten {
            self.schreibe_unter(wache, false, || {
                let mut z = self.lies_zeiten();
                if z.konten == zeiten_vorher {
                    z.konten = neue_zeiten;
                    self.schreibe_zeiten(&z)?;
                }
                Ok(())
            })?;
        }
        Ok(plan)
    }

    /// Nach dem Hochladen eines Bundes: Er gilt als aktuell.
    pub fn merke_spielerarchiv(&self, bund: &Archivbund) -> Ergebnis<()> {
        let mut merk = self.lies_merkliste_sicher()?;
        merk.buende.insert(
            bund.konto.clone(),
            Hochgeladen {
                fingerabdruck: bund.fingerabdruck.clone(),
                stand: bund.stand.clone(),
            },
        );
        self.schreibe_merkliste(&merk)
    }

    /// Wann zuletzt hochgeladen wurde, ist für die Spielleitung nicht
    /// wichtig; wohl aber, ob ein Konto schon einen Bund hat.
    pub fn hat_archivbund(&self, konto: &str) -> bool {
        self.lies_merkliste().buende.contains_key(konto)
    }
}

// ---------- Beim Spieler ----------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Archivstand {
    #[serde(default)]
    stand: String,
    /// Welt → Ordner ab dem Datenordner.
    #[serde(default)]
    orte: BTreeMap<String, String>,
    /// Pfad beim Spieler → Teil.
    #[serde(default)]
    dateien: BTreeMap<String, String>,
    #[serde(default)]
    gesperrt: BTreeSet<String>,
    /// Was seit dem letzten vollständigen Stand zu laden begonnen wurde: Pfade
    /// und verschlossene Teile. Bricht das Laden ab, weiß der nächste
    /// Abgleich, was schon hier liegen kann.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    angefangen: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    angefangen_gesperrt: BTreeSet<String>,
    /// Lange Fassungen, die es gibt: Video → Größe in Byte (0.5.4).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    angebote: BTreeMap<String, u64>,
    /// Videos, deren lange Fassung dieser Spieler geladen haben will.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    wuensche: BTreeSet<String>,
    /// Kennt die App, die diesen Stand schrieb, die Angebote? Sonst sieht der
    /// nächste Abgleich nach, auch wenn sich auf dem Server nichts getan hat.
    #[serde(default)]
    mit_angeboten: bool,
}

/// Was ein Abgleich gebracht hat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Archivergebnis {
    pub stand: String,
    pub welten: Vec<String>,
    pub neu: usize,
    pub geaendert: usize,
    pub entfernt: usize,
    /// Die Artikel, auf die ein Hinweis zeigen darf (12d): neu sichtbar oder
    /// sichtbar geändert, ohne kleine Änderungen.
    pub neuigkeiten: Vec<Neuigkeit>,
    /// Wahr beim allerersten Laden: Dann ist alles „neu“, und es braucht
    /// keinen Hinweis.
    pub erster: bool,
}

/// Ein laufender Abgleich beim Spieler.
pub struct Archivabgleich {
    bund: Bund,
    alt: Archivstand,
    orte: HashMap<String, PathBuf>,
    /// Teil → die Pfade, die ihn brauchen; leer bei einem verschlossenen Bild.
    bedarf: BTreeMap<String, Vec<String>>,
    /// Pfade, deren verschlossenes Bild schon da ist und jetzt frei wird.
    freigaben: Vec<String>,
    neu: Vec<Neuigkeit>,
    /// Artikel, die mit diesem Abgleich dazukommen oder wegfallen.
    wechselnde: BTreeSet<String>,
    zahl_neu: usize,
    zahl_anders: usize,
}

impl Datenordner {
    fn lies_archivstand(&self) -> Archivstand {
        ablage::lies_text(&self.wurzel.join(STAND))
            .ok()
            .and_then(|t| toml::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn schreibe_archivstand(&self, stand: &Archivstand) -> Ergebnis<()> {
        ablage::schreibe_atomar(
            &self.wurzel.join(STAND),
            toml::to_string(stand).expect("immer schreibbar").as_bytes(),
        )
    }

    /// Welt → Ordner ab dem Datenordner.
    fn orte_als_text(&self, orte: &HashMap<String, PathBuf>) -> BTreeMap<String, String> {
        orte.iter()
            .filter_map(|(w, o)| {
                o.strip_prefix(&self.wurzel)
                    .ok()
                    .map(|r| (w.clone(), r.to_string_lossy().replace('\\', "/")))
            })
            .collect()
    }

    /// Ein Paket hat hier etwas entfernt: Der nächste Abgleich sieht jede
    /// Datei wieder nach, auch wenn sich auf dem Server nichts getan hat.
    pub(crate) fn archivstand_nachsehen(&self) -> Ergebnis<()> {
        let mut stand = self.lies_archivstand();
        if stand.stand.is_empty() {
            return Ok(());
        }
        stand.stand = "nachsehen".into();
        self.schreibe_archivstand(&stand)
    }

    /// Der Stand, den dieser Spieler zuletzt vollständig geladen hat.
    pub fn archivstand(&self) -> Option<String> {
        let stand = self.lies_archivstand();
        Some(if stand.mit_angeboten || stand.stand.is_empty() { stand.stand } else { "nachsehen".into() }).filter(|s| !s.is_empty())
    }

    /// Welche langen Fassungen dieser Spieler laden kann, wie groß sie sind
    /// und ob er sie haben will (0.5.4).
    pub fn langfassungen_im_angebot(&self) -> BTreeMap<String, (u64, bool)> {
        let stand = self.lies_archivstand();
        stand.angebote.iter().map(|(v, g)| (v.clone(), (*g, stand.wuensche.contains(v)))).collect()
    }

    /// Merkt, ob dieser Spieler die lange Fassung eines Videos haben will. Der
    /// nächste Abgleich lädt oder entfernt sie.
    pub fn wuensche_langfassung(&self, video: &str, an: bool) -> Ergebnis<()> {
        let mut stand = self.lies_archivstand();
        if an && !stand.angebote.contains_key(video) {
            return Err(Fehler::KeinHintergrund);
        }
        let anders = if an { stand.wuensche.insert(video.to_string()) } else { stand.wuensche.remove(video) };
        if anders {
            stand.stand = "nachsehen".into();
            self.schreibe_archivstand(&stand)?;
        }
        Ok(())
    }

    fn gesperrt_pfad(&self, teil: &str) -> PathBuf {
        self.wurzel.join(GESPERRT).join(teil)
    }

    /// Öffnet den Bund vom Server und stellt fest, was fehlt. Geht nur
    /// angemeldet, mit dem eigenen Kontoschlüssel.
    pub fn beginne_archivabgleich(&self, roh: &[u8]) -> Ergebnis<Archivabgleich> {
        let (konto, _) = self
            .eigenes_spielerkonto()
            .ok_or_else(|| Fehler::KeinSpielerordner(self.wurzel.clone()))?;
        let offen = krypto::entschluessle(roh, &self.wurzel.join(STAND))
            .map_err(|_| Fehler::ArchivPasstNicht)?;
        let mut bund: Bund = serde_json::from_slice(&offen).map_err(|_| Fehler::ArchivPasstNicht)?;
        if bund.konto != konto || bund.formatversion > FORMATVERSION {
            return Err(Fehler::ArchivPasstNicht);
        }
        let orte = self.welt_orte(&bund.welten)?;
        let mut alt = self.lies_archivstand();
        // Was er sich gewünscht hat, gehört ab hier zu seinen Dateien.
        for video in &alt.wuensche {
            if let Some(a) = bund.auf_wunsch.get(video) {
                bund.dateien.extend(a.dateien.clone());
            }
        }
        let mut bedarf: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut freigaben = Vec::new();
        for (pfad, e) in &bund.dateien {
            if !ist_teilname(&e.teil) {
                continue;
            }
            let Some(ziel) = self.ziel_in(&orte, pfad) else {
                continue;
            };
            if ziel.is_file()
                && (alt.dateien.get(pfad) == Some(&e.teil)
                    || ablage::lies_bytes(&ziel).is_ok_and(|b| summe(&b) == e.summe))
            {
                continue;
            }
            if self.gesperrt_pfad(&e.teil).is_file() {
                freigaben.push(pfad.clone());
            } else {
                bedarf.entry(e.teil.clone()).or_default().push(pfad.clone());
            }
        }
        for teil in &bund.gesperrt {
            if ist_teilname(teil) && !self.gesperrt_pfad(teil).is_file() {
                bedarf.entry(teil.clone()).or_default();
            }
        }
        let kennungen = |pfade: &mut dyn Iterator<Item = &String>| -> BTreeSet<String> {
            pfade
                .filter(|p| ist_artikelpfad(p))
                .filter_map(|p| kennung_aus(p).map(str::to_string))
                .collect()
        };
        let wechselnde = kennungen(&mut bund.dateien.keys())
            .symmetric_difference(&kennungen(&mut alt.dateien.keys()))
            .cloned()
            .collect();
        // Vor dem ersten Schreiben merken, was gleich entsteht.
        let vorher = (alt.angefangen.len(), alt.angefangen_gesperrt.len());
        for pfad in bedarf.values().flatten().chain(&freigaben) {
            if !alt.dateien.contains_key(pfad) {
                alt.angefangen.insert(pfad.clone());
            }
        }
        for (teil, _) in bedarf.iter().filter(|(_, pfade)| pfade.is_empty()) {
            if !alt.gesperrt.contains(teil) {
                alt.angefangen_gesperrt.insert(teil.clone());
            }
        }
        if vorher != (alt.angefangen.len(), alt.angefangen_gesperrt.len()) {
            for (welt, ort) in self.orte_als_text(&orte) {
                alt.orte.entry(welt).or_insert(ort);
            }
            self.schreibe_archivstand(&alt)?;
        }
        Ok(Archivabgleich {
            bund,
            alt,
            orte,
            bedarf,
            freigaben,
            neu: Vec::new(),
            wechselnde,
            zahl_neu: 0,
            zahl_anders: 0,
        })
    }
}

impl Archivabgleich {
    pub fn stand(&self) -> &str {
        &self.bund.stand
    }

    /// Die Teile, die noch vom Server kommen müssen.
    pub fn fehlende(&self) -> Vec<String> {
        self.bedarf.keys().cloned().collect()
    }

    fn schreibe(&mut self, daten: &Datenordner, pfad: &str, bytes: &[u8]) -> Ergebnis<()> {
        let Some(ziel) = daten.ziel_in(&self.orte, pfad) else {
            return Ok(());
        };
        if ist_artikelpfad(pfad) {
            let vorher = ablage::lies_bytes(&ziel).ok();
            if vorher.as_deref() != Some(bytes) {
                let art = if vorher.is_some() { "geaendert" } else { "neu" };
                if vorher.is_some() {
                    self.zahl_anders += 1;
                } else {
                    self.zahl_neu += 1;
                }
                // Eine kleine Änderung kommt an, aber ohne Hinweis; ebenso
                // eine, die nur Tags oder Schlagworte betrifft (0.4.1).
                let leise = vorher.as_deref().is_some_and(|v| {
                    self.bund.leise.contains(pfad) || nur_nebenbei_anders(v, bytes, &self.wechselnde)
                });
                let welt = pfad.split('/').next().unwrap_or_default();
                let bereich = self
                    .bund
                    .welten
                    .iter()
                    .find(|w| w.ordner == welt)
                    .map(|w| w.id.clone());
                if let (Ok(a), Some(bereich), false) = (
                    Artikel::lies(&String::from_utf8_lossy(bytes)),
                    bereich,
                    leise,
                ) {
                    self.neu.push(Neuigkeit {
                        bereich,
                        kennung: a.kopf.id.clone(),
                        titel: a.kopf.titel.clone(),
                        art: art.into(),
                        zeit: 0,
                    });
                }
            }
        }
        if let Some(ordner) = ziel.parent() {
            crate::platte::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
        }
        ablage::schreibe_atomar(&ziel, bytes)
    }

    /// Legt einen Teil ab, wie er vom Server kam.
    pub fn lege_ab(
        &mut self,
        daten: &Datenordner,
        teil: &str,
        verschlossen: &[u8],
    ) -> Ergebnis<()> {
        let Some(pfade) = self.bedarf.get(teil).cloned() else {
            return Ok(());
        };
        if pfade.is_empty() {
            // Ein Bild, das er noch nicht sehen darf: verschlossen ablegen.
            if !krypto::ist_verschluesselt(verschlossen) {
                return Err(Fehler::ArchivPasstNicht);
            }
            let ziel = daten.gesperrt_pfad(teil);
            if let Some(o) = ziel.parent() {
                crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
            }
            ablage::schreibe_atomar(&ziel, verschlossen)?;
        } else {
            let s = self
                .bund
                .schluessel_zu(teil)
                .ok_or(Fehler::ArchivPasstNicht)?;
            let offen = oeffne(&s, verschlossen, &daten.wurzel.join(teil))
                .map_err(|_| Fehler::ArchivPasstNicht)?;
            let erwartet = summe(&offen);
            for pfad in &pfade {
                if self.bund.dateien.get(pfad).map(|e| &e.summe) != Some(&erwartet) {
                    return Err(Fehler::ArchivPasstNicht);
                }
                self.schreibe(daten, pfad, &offen)?;
            }
        }
        self.bedarf.remove(teil);
        Ok(())
    }

    /// Schließt ab, wenn alles da ist: Freigaben öffnen, Weggefallenes
    /// entfernen, den Stand merken.
    pub fn schliesse(mut self, daten: &Datenordner, jetzt: u64) -> Ergebnis<Archivergebnis> {
        if !self.bedarf.is_empty() {
            return Err(Fehler::ArchivUnvollstaendig);
        }
        let mut geoeffnet: BTreeSet<String> = BTreeSet::new();
        for pfad in std::mem::take(&mut self.freigaben) {
            let Some(e) = self.bund.dateien.get(&pfad).cloned() else {
                continue;
            };
            let quelle = daten.gesperrt_pfad(&e.teil);
            let Ok(verschlossen) = std::fs::read(&quelle) else {
                return Err(Fehler::ArchivUnvollstaendig);
            };
            let s = self
                .bund
                .schluessel_zu(&e.teil)
                .ok_or(Fehler::ArchivPasstNicht)?;
            let offen = oeffne(&s, &verschlossen, &quelle).map_err(|_| Fehler::ArchivPasstNicht)?;
            if summe(&offen) != e.summe {
                return Err(Fehler::ArchivPasstNicht);
            }
            self.schreibe(daten, &pfad, &offen)?;
            geoeffnet.insert(e.teil);
        }

        // Was nicht mehr im Bund steht, fällt weg; auch in Welten, die er
        // gar nicht mehr sieht.
        let mut alte_orte = self.orte.clone();
        for (welt, ort) in &self.alt.orte {
            alte_orte
                .entry(welt.clone())
                .or_insert_with(|| daten.wurzel.join(ort));
        }
        let soll: std::collections::HashSet<String> = self
            .bund
            .dateien
            .keys()
            .filter_map(|p| daten.ziel_in(&self.orte, p))
            .map(|z| spielerpaket::vergleichspfad(&z))
            .collect();
        let mut entfernt = 0;
        for pfad in self.alt.dateien.keys().chain(&self.alt.angefangen) {
            if let Some(ziel) = daten.ziel_in(&alte_orte, pfad)
                && !soll.contains(&spielerpaket::vergleichspfad(&ziel))
                && ziel.is_file()
            {
                ablage::entferne(&ziel).map_err(Fehler::datei(&ziel))?;
                entfernt += 1;
            }
        }
        // Dazu alles, was frühere Versionen nach einem Abbruch liegen ließen.
        let orte: BTreeSet<&PathBuf> = alte_orte.values().collect();
        entfernt += daten.raeume_welten_auf(orte.into_iter(), &soll)?;
        let offen: BTreeSet<&String> = self.bund.dateien.values().map(|e| &e.teil).collect();
        let liegt = daten.gesperrte_ohne_paket();
        for teil in self.alt.gesperrt.iter().chain(&self.alt.angefangen_gesperrt).chain(&geoeffnet).chain(&liegt) {
            if ist_teilname(teil) && (!self.bund.gesperrt.contains(teil) || offen.contains(teil)) {
                let p = daten.gesperrt_pfad(teil);
                if p.is_file() {
                    ablage::entferne(&p).map_err(Fehler::datei(&p))?;
                }
            }
        }

        // Kam inzwischen ein Wunsch dazu oder fiel einer weg, gilt der, und
        // der nächste Abgleich sieht noch einmal nach.
        let wuensche = daten.lies_archivstand().wuensche;
        let stand = if wuensche == self.alt.wuensche { self.bund.stand.clone() } else { "nachsehen".into() };
        daten.schreibe_archivstand(&Archivstand {
            stand,
            angebote: self.bund.auf_wunsch.iter().map(|(v, a)| (v.clone(), a.groesse)).collect(),
            wuensche: wuensche.into_iter().filter(|v| self.bund.auf_wunsch.contains_key(v)).collect(),
            mit_angeboten: true,
            orte: daten.orte_als_text(&self.orte),
            dateien: self
                .bund
                .dateien
                .iter()
                .map(|(p, e)| (p.clone(), e.teil.clone()))
                .collect(),
            gesperrt: self.bund.gesperrt.clone(),
            ..Archivstand::default()
        })?;
        let mut neuigkeiten = std::mem::take(&mut self.neu);
        for n in &mut neuigkeiten {
            n.zeit = jetzt;
        }
        // „Neu für dich“ sammelt: Das Neueste steht oben, jeder Artikel nur
        // einmal, und nur, was er jetzt noch sehen darf.
        let sichtbar: BTreeSet<(String, String)> = self
            .bund
            .dateien
            .keys()
            .filter(|p| ist_artikelpfad(p))
            .filter_map(|p| {
                let welt = p.split('/').next()?;
                let id = self
                    .bund
                    .welten
                    .iter()
                    .find(|w| w.ordner == welt)?
                    .id
                    .to_string();
                Some((id, kennung_aus(p)?.to_string()))
            })
            .collect();
        let mut liste = daten.neu_fuer_dich();
        let vorher = liste.eintraege.len();
        liste.eintraege.retain(|e| {
            sichtbar.contains(&(e.bereich.to_string(), e.kennung.to_string()))
                && !neuigkeiten
                    .iter()
                    .any(|n| n.bereich == e.bereich && n.kennung == e.kennung)
        });
        let entfiel = liste.eintraege.len() != vorher;
        if !neuigkeiten.is_empty() || entfiel {
            if !neuigkeiten.is_empty() {
                liste.erstellt = jetzt;
            }
            let mut alle = neuigkeiten.clone();
            alle.append(&mut liste.eintraege);
            alle.truncate(NEU_HOECHSTENS);
            liste.eintraege = alle;
            ablage::schreibe_atomar(
                &daten.wurzel.join(NEU_FUER_DICH),
                toml::to_string(&liste)
                    .expect("immer schreibbar")
                    .as_bytes(),
            )?;
        }
        Ok(Archivergebnis {
            stand: self.bund.stand.clone(),
            welten: self.bund.welten.iter().map(|w| w.name.clone()).collect(),
            neu: self.zahl_neu,
            geaendert: self.zahl_anders,
            entfernt,
            neuigkeiten,
            erster: self.alt.stand.is_empty(),
        })
    }
}

#[cfg(test)]
mod tests;
