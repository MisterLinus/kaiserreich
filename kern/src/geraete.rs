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
//! - Gegen ein Löschen gewinnt immer die Änderung.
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

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::archiv;
use crate::datenordner::Datenordner;
use crate::dienstzugang::Dienstzugang;
use crate::fehler::{Ergebnis, Fehler};
use crate::krypto::{self, Kosten, Schluessel, SchluesselId};
use crate::schutz;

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

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Bund {
    #[serde(default)]
    pub formatversion: u32,
    #[serde(default)]
    pub dateien: BTreeMap<String, Eintrag>,
}

impl Bund {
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Indexeintrag {
    groesse: u64,
    zeit_ns: u128,
    eintrag: Eintrag,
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
    /// Die Fassung des Servers, auf der der Plan aufbaut.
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
}

impl Geraeteplan {
    pub fn aendert_fern(&self) -> bool {
        self.neu.dateien != self.fern.dateien
    }

    pub fn ist_leer(&self) -> bool {
        !self.aendert_fern() && self.holen.is_empty() && self.loeschen.is_empty() && self.konflikte.is_empty() && self.ersetzt_fern.is_empty()
    }
}

/// Der Kern des Abgleichs: je Datei Basis, hier und dort vergleichen.
pub fn plane(basis: &Basis, lokal: &BTreeMap<String, Lokal>, fern_version: u64, fern: &Bund) -> Geraeteplan {
    let mut p = Geraeteplan { fern_version, fern: fern.clone(), neu: Bund { formatversion: FORMATVERSION, dateien: BTreeMap::new() }, ..Default::default() };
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
        } else if lt == b {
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
                    if re.zeit > le.zeit {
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
            std::fs::create_dir_all(o).map_err(Fehler::datei(o))?;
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

    /// Vergisst den Abgleich auf diesem Gerät (die Dateien bleiben).
    pub fn vergiss_geraeteabgleich(&self) {
        for n in [BASIS, INDEX] {
            let _ = std::fs::remove_file(self.geraete_datei(n));
        }
    }

    /// Alle Dateien, die zum Abgleich gehören, mit Teil. Was sich seit dem
    /// letzten Mal nicht geändert hat (Größe und Zeit), wird nicht neu gelesen.
    pub fn geraetedateien(&self, gs: &Geraeteschluessel) -> Ergebnis<Bestand> {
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
            let ns = zeit_ns(d.geaendert);
            let e = match index.dateien.remove(&d.rel) {
                Some(i) if i.groesse == d.groesse && i.zeit_ns == ns => i.eintrag,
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
            neu_index.dateien.insert(d.rel.clone(), Indexeintrag { groesse: d.groesse, zeit_ns: ns, eintrag: e.clone() });
            aus.insert(d.rel, Lokal { eintrag: e, pfad: d.pfad, stand: (d.groesse, ns) });
        }
        if geaendert || !index.dateien.is_empty() {
            self.schreibe_geraete(INDEX, &neu_index)?;
        }
        Ok((aus, zu_gross, unlesbar))
    }

    /// Plant den Abgleich gegen den Bund des Servers.
    pub fn plane_geraeteabgleich(&self, gs: &Geraeteschluessel, fern_version: u64, fern: &Bund) -> Ergebnis<Geraeteplan> {
        let verschluesselt = self.schreibt_verschluesselt();
        let basis: Basis = self.lies_geraete_sicher(BASIS)?;
        let (lokal, zu_gross, unlesbar) = self.geraetedateien(gs)?;
        let mut p = plane(&basis, &lokal, fern_version, fern);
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
        Ok(p)
    }

    fn schreibt_verschluesselt(&self) -> bool {
        krypto::schreibschluessel(&self.geraete_datei(BASIS)).is_some()
    }

    /// Wurde seit dem Planen gesperrt? Dann hört das Anwenden auf.
    fn pruefe_noch_offen(&self, plan: &Geraeteplan) -> Ergebnis<()> {
        if plan.verschluesselt && !self.schreibt_verschluesselt() { Err(Fehler::Gesperrt) } else { Ok(()) }
    }

    /// Weicht hier etwas vom letzten gemeinsamen Stand ab, etwa weil während
    /// des Abgleichs gespeichert wurde?
    pub fn geraete_abweichung(&self, gs: &Geraeteschluessel) -> Ergebnis<bool> {
        let basis: Basis = self.lies_geraete_sicher(BASIS)?;
        let (lokal, _, _) = self.geraetedateien(gs)?;
        Ok(lokal.iter().any(|(rel, l)| basis.dateien.get(rel) != Some(&l.eintrag.teil)) || basis.dateien.keys().any(|rel| !self.wurzel.join(rel).exists()))
    }

    /// Hat sich die Datei seit dem Planen geändert? Dann gilt sie als eigene
    /// Änderung und wird weder überschrieben noch gelöscht.
    fn seither_geaendert(&self, plan: &Geraeteplan, rel: &str) -> bool {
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
        self.pruefe_noch_offen(plan)?;
        let mut hole = |teil: &str| {
            let bytes = hole(teil)?;
            // Das Holen kann dauern.
            self.pruefe_noch_offen(plan)?;
            Ok::<_, Fehler>(bytes)
        };
        let mut a = Angewandt::default();
        let mut index: Index = self.lies_geraete(INDEX);
        // Vor dem ersten Schreiben: Ist eine der Listen nicht lesbar, bleibt alles, wie es ist.
        let mut konflikte: Vec<Konflikt> = self.lies_geraete_sicher(KONFLIKTE)?;
        let mut ersetzt: Vec<Ersetzt> = self.lies_geraete_sicher(ERSETZT_LISTE)?;
        let mut b: Basis = self.lies_geraete_sicher(BASIS)?;
        let mut nummer = 0u32;
        // Ein Abgleich kann mit derselben Zeit neu planen; der zufällige Teil
        // hält die Kennungen auch dann auseinander.
        let neue_id = |n: &mut u32| {
            *n += 1;
            format!("{jetzt}-{n}-{}", crate::kennung::AbsatzId::neu())
        };

        for (rel, e) in &plan.holen {
            let bytes = oeffne_teil(e, &hole(&e.teil)?)?;
            // Die ältere Fassung dieses Geräts beiseitelegen, bevor sie
            // überschrieben wird. Die Liste gleich mit: Reißt danach die
            // Verbindung ab, bleibt die Fassung auffindbar. Lässt sie sich
            // nicht lesen, wird sie auch nicht überschrieben.
            if plan.ersetzt_hier.contains(rel) {
                match ablage::lies_bytes(&self.wurzel.join(rel)) {
                    Ok(alt) => {
                        ersetzt.push(self.lege_beiseite(neue_id(&mut nummer), rel, &alt, jetzt, true)?);
                        self.schreibe_geraete(ERSETZT_LISTE, &ersetzt)?;
                    }
                    Err(Fehler::Datei { quelle, .. }) if quelle.kind() == std::io::ErrorKind::NotFound => {}
                    Err(f) => return Err(f),
                }
            }
            let geaendert = self.seither_geaendert(plan, rel);
            if ist_raetselplan(rel) && (geaendert || plan.ersetzt_hier.contains(rel)) && crate::raetsel::vereine_plandatei(&self.wurzel.join(rel), &bytes, geaendert)? {
                index.dateien.remove(rel);
                a.geholt.push(rel.clone());
                continue;
            }
            if geaendert {
                // Während des Abgleichs hier gespeichert: Diese Fassung bleibt,
                // die andere wartet.
                if ist_artikel(rel) {
                    merke_konflikt(&mut konflikte, neue_id(&mut nummer), rel, e, &bytes, jetzt);
                    a.konflikte.push(rel.clone());
                } else {
                    ersetzt.push(self.lege_beiseite(neue_id(&mut nummer), rel, &bytes, jetzt, false)?);
                    a.ersetzt += 1;
                }
                continue;
            }
            self.schreibe_datei(rel, &bytes)?;
            if let Ok(m) = std::fs::metadata(self.wurzel.join(rel)) {
                index.dateien.insert(rel.clone(), Indexeintrag { groesse: m.len(), zeit_ns: zeit_ns(m.modified().ok()), eintrag: e.clone() });
            }
            a.geholt.push(rel.clone());
        }
        for rel in &plan.loeschen {
            if self.seither_geaendert(plan, rel) {
                continue;
            }
            let p = self.wurzel.join(rel);
            if p.is_file() {
                ablage::entferne(&p).map_err(Fehler::datei(&p))?;
            }
            index.dateien.remove(rel);
            a.geloescht.push(rel.clone());
        }
        for (rel, e) in &plan.konflikte {
            let bytes = oeffne_teil(e, &hole(&e.teil)?)?;
            merke_konflikt(&mut konflikte, neue_id(&mut nummer), rel, e, &bytes, jetzt);
            a.konflikte.push(rel.clone());
        }
        for (rel, e) in &plan.ersetzt_fern {
            let bytes = oeffne_teil(e, &hole(&e.teil)?)?;
            ersetzt.push(self.lege_beiseite(neue_id(&mut nummer), rel, &bytes, jetzt, false)?);
            if ist_raetselplan(rel) {
                crate::raetsel::vereine_plandatei(&self.wurzel.join(rel), &bytes, true)?;
            }
        }
        a.ersetzt += plan.ersetzt_hier.len() + plan.ersetzt_fern.len();
        self.pruefe_noch_offen(plan)?;
        self.schreibe_geraete(INDEX, &index)?;
        if !a.konflikte.is_empty() {
            self.schreibe_geraete(KONFLIKTE, &konflikte)?;
        }
        if a.ersetzt > 0 {
            self.schreibe_geraete(ERSETZT_LISTE, &ersetzt)?;
        }
        b.version = plan.fern_version;
        b.dateien = gemeinsame_dateien(&b, plan, &plan.fern);
        self.speichere_geraetebasis(&b)?;
        Ok(a)
    }

    /// Der Server steht jetzt auf dem neuen Bund des Plans.
    pub fn merke_geraeteabgleich(&self, version: u64, plan: &Geraeteplan, jetzt: u64) -> Ergebnis<()> {
        let mut b: Basis = self.lies_geraete_sicher(BASIS)?;
        b.version = version;
        b.dateien = gemeinsame_dateien(&b, plan, &plan.neu);
        b.zuletzt = Some(jetzt);
        self.speichere_geraetebasis(&b)
    }

    /// Legt eine Fassung beiseite, die gegen eine andere verlor.
    fn lege_beiseite(&self, id: String, rel: &str, bytes: &[u8], zeit: u64, von_hier: bool) -> Ergebnis<Ersetzt> {
        let ablage = format!("{ORDNER}/{ERSETZT}/{id}/{}", dateiname_von(rel));
        self.schreibe_datei(&ablage, bytes)?;
        Ok(Ersetzt { id, pfad: rel.to_string(), ablage, zeit, von_hier })
    }

    fn schreibe_datei(&self, rel: &str, bytes: &[u8]) -> Ergebnis<()> {
        if rel.split('/').any(|t| t == ".." || t.is_empty()) || Path::new(rel).is_absolute() {
            return Err(Fehler::Dienst { grund: format!("Ein ungültiger Pfad kam vom Server: {rel}") });
        }
        let ziel = self.wurzel.join(rel);
        if let Some(o) = ziel.parent() {
            std::fs::create_dir_all(o).map_err(Fehler::datei(o))?;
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
        let mut alle: Vec<Konflikt> = self.lies_geraete(KONFLIKTE);
        let Some(k) = alle.iter().position(|k| k.id == id).map(|i| alle.remove(i)) else {
            return Ok(None);
        };
        if let Some(t) = text {
            self.schreibe_datei(&k.pfad, t.as_bytes())?;
        }
        self.schreibe_geraete(KONFLIKTE, &alle)?;
        Ok(Some(k.pfad))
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
        let mut alle: Vec<Ersetzt> = self.lies_geraete(ERSETZT_LISTE);
        if let Some(i) = alle.iter().position(|e| e.id == id) {
            let e = alle.remove(i);
            if let Some(o) = self.wurzel.join(&e.ablage).parent() {
                let _ = std::fs::remove_dir_all(o);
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

    pub fn merke_kasten_gesendet(&self, summe: &str) -> Ergebnis<()> {
        let mut b: Basis = self.lies_geraete_sicher(BASIS)?;
        b.kasten = Some(summe.to_string());
        self.speichere_geraetebasis(&b)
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
        std::fs::write(&ziel, schutz).map_err(Fehler::datei(&ziel))?;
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

fn ist_raetselplan(rel: &str) -> bool {
    dateiname_von(rel) == crate::raetsel::PLANDATEI
}

fn merke_konflikt(konflikte: &mut Vec<Konflikt>, id: String, rel: &str, e: &Eintrag, bytes: &[u8], jetzt: u64) {
    let text = String::from_utf8_lossy(bytes).into_owned();
    konflikte.retain(|k| !(k.pfad == rel && k.fern == text));
    konflikte.push(Konflikt { id, pfad: rel.to_string(), fern: text, fern_zeit: e.zeit, erkannt: jetzt });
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
        Bund { formatversion: 1, dateien: paare.iter().map(|(r, t, z)| (r.to_string(), e(t, *z))).collect() }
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
            self.d.plane_geraeteabgleich(&self.gs, 2, fern)
        }

        fn wende_an(&self, plan: &Geraeteplan) -> Ergebnis<Angewandt> {
            self.d.wende_geraeteplan_an(plan, 7, &mut |id| Ok(self.teile[id].clone()))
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
        assert!(g.d.merke_kasten_gesendet("summe").is_err());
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
}
