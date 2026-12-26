//! Die Testwelt der Testversion (0.5.0, Schritt 1): eine Kopie der echten
//! Welt, an der sich ohne Folgen arbeiten lässt.
//!
//! ```text
//! <Ordner der Testversion>/
//!   Kaiserreich-Testversion.exe
//!   Testwelt/                    die Kopie, in der gearbeitet wird
//!   Anfang/                      unberührte Kopie für das Zurücksetzen
//!     .app/testwelt.json         woher, wann und die Prüfsumme jeder Datei
//!   Testprotokoll/schritt-1.json was beim Testen auffiel
//!   auftrag.json                 was beim nächsten Start zu tun ist
//! ```
//!
//! Aus der echten Welt liest nur [`Testordner::hole_echte_welt`]. Die Dateien
//! wandern so herüber, wie sie sind, also verschlüsselt. Zugänge zu Server
//! und Geräteabgleich bleiben draußen, siehe [`BLEIBT_DRAUSSEN`].
//!
//! Eine Kopie entsteht als `….unfertig`, heißt nach der Prüfung `….neu` und
//! nimmt erst dann den Platz der alten ein. Wo auch immer der Strom ausfällt:
//! [`Testordner::raeume_auf`] macht daraus beim nächsten Start wieder eine
//! ganze Welt, die alte oder die neue.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ablage;
use crate::artikel::kopf::jetzt;
use crate::datenordner::{Art, Datenordner};
use crate::fehler::{Ergebnis, Fehler};
use crate::kennung::Kennung;
use crate::platte;

pub const TESTWELT: &str = "Testwelt";
pub const ANFANG: &str = "Anfang";
/// So heißt die erfundene Welt für den Testserver.
pub const PROBEWELT: &str = "Probewelt";
const PROTOKOLL: &str = "Testprotokoll";
const AUFTRAG: &str = "auftrag.json";
const HERKUNFT: &str = ".app/testwelt.json";
const DATENORDNER_DATEI: &str = "kaiserreich.toml";
const EINSTELLUNGEN: &str = "einstellungen.toml";

/// Was nie in die Testwelt kommt, als Pfad ab dem Datenordner und ohne
/// Rücksicht auf Groß und Klein.
pub const BLEIBT_DRAUSSEN: &[&str] = &[
    // Zugänge und Abgleich.
    crate::dienstzugang::DATEI,
    crate::dienstzugang::SPIELERZUGANG,
    crate::konten::SPIELERKONTO,
    crate::geraete::KASTENDATEI,
    crate::geraete::ORDNER,
    crate::cloud::ORDNER,
    "spielerpakete",
    crate::spielerarchiv::STAND,
    crate::feedback::AUSGANG,
    // Was nur zu diesem Gerät gehört.
    "sitzung.toml",
    crate::nutzung::DATEI,
    ".app",
    // Sicherungen und Exporte, falls sie im Datenordner liegen.
    crate::sicherung::STANDARD_ORDNER,
    "Sicherungen",
    "Exporte",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Auftrag {
    /// Eine neue Kopie der echten Welt holen, auch beim allerersten Mal.
    Auffrischen,
    /// Die Testwelt wieder so machen wie am Anfang.
    Zuruecksetzen,
    /// Die erfundene Probewelt anlegen (0.6.0). Nur mit ihr geht es zum Testserver.
    Probewelt,
    /// Einen leeren Ordner anlegen, um dort als Spieler der Probewelt beizutreten.
    Spielerprobe,
}

/// Größe und Prüfsumme einer Datei.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Beleg {
    pub groesse: u64,
    pub sha256: String,
}

/// Steht in jeder Kopie und sagt, woher sie kommt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Herkunft {
    pub quelle: PathBuf,
    /// Wann aus der echten Welt gelesen wurde.
    pub vom: Timestamp,
    /// Alles darin ist erfunden, nichts stammt aus der echten Welt.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub probe: bool,
    pub dateien: BTreeMap<String, Beleg>,
}

impl Herkunft {
    pub fn bytes(&self) -> u64 {
        self.dateien.values().map(|b| b.groesse).sum()
    }

    /// Was sich seit einer früheren Kopie getan hat: neue, geänderte und
    /// entfernte Dateien. Was die Testversion selbst anpasst, zählt nicht.
    pub fn seit(&self, alt: &Herkunft) -> (usize, usize, usize) {
        let zaehlt = |rel: &&String| ![DATENORDNER_DATEI, EINSTELLUNGEN].contains(&rel.as_str());
        let neu = self.dateien.keys().filter(zaehlt).filter(|r| !alt.dateien.contains_key(*r)).count();
        let geaendert = self.dateien.iter().filter(|(r, _)| zaehlt(r)).filter(|(r, b)| alt.dateien.get(*r).is_some_and(|a| a != *b)).count();
        let weg = alt.dateien.keys().filter(zaehlt).filter(|r| !self.dateien.contains_key(*r)).count();
        (neu, geaendert, weg)
    }
}

/// Ein Prüfpunkt im Testprotokoll. Leer heißt: noch nicht ausprobiert.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Punkt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geht: Option<bool>,
    #[serde(default)]
    pub notiz: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Protokoll {
    #[serde(default)]
    pub punkte: BTreeMap<String, Punkt>,
    /// Was sonst noch auffiel.
    #[serde(default)]
    pub sonstiges: String,
}

/// Wie weit ein Auftrag ist: was gerade geschieht, erledigte und gesamte Byte.
pub type Melder<'a> = &'a mut dyn FnMut(&'static str, u64, u64);

struct Fund {
    rel: String,
    pfad: PathBuf,
    groesse: u64,
    geaendert: Option<SystemTime>,
}

/// Alle Dateien unter `basis`, nach Pfad sortiert. Hilfsdateien halber
/// Schreibvorgänge zählen nicht.
fn sammle(basis: &Path, draussen: &[&str]) -> Ergebnis<Vec<Fund>> {
    fn hinein(ordner: &Path, vorsatz: &str, draussen: &[&str], liste: &mut Vec<Fund>) -> Ergebnis<()> {
        for eintrag in fs::read_dir(ordner).map_err(Fehler::datei(ordner))? {
            let eintrag = eintrag.map_err(Fehler::datei(ordner))?;
            let name = eintrag.file_name().into_string().map_err(|_| Fehler::Testwelt(format!("In „{}“ liegt eine Datei mit einem unlesbaren Namen.", ordner.display())))?;
            let rel = if vorsatz.is_empty() { name.clone() } else { format!("{vorsatz}/{name}") };
            if (name.starts_with('.') && name.ends_with(".tmp")) || draussen.iter().any(|d| d.to_lowercase() == rel.to_lowercase()) {
                continue;
            }
            let pfad = eintrag.path();
            let angaben = eintrag.metadata().map_err(Fehler::datei(&pfad))?;
            if angaben.is_dir() {
                hinein(&pfad, &rel, draussen, liste)?;
            } else if angaben.is_file() {
                liste.push(Fund { rel, pfad, groesse: angaben.len(), geaendert: angaben.modified().ok() });
            } else {
                return Err(Fehler::Testwelt(format!("„{}“ ist eine Verknüpfung. Damit kann das Kopieren nicht umgehen.", pfad.display())));
            }
        }
        Ok(())
    }
    let mut liste = Vec::new();
    hinein(basis, "", draussen, &mut liste)?;
    liste.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(liste)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Liest einen Strom ganz, reicht jedes Stück weiter und liefert Größe und Prüfsumme.
fn lies_ganz(quelle: &Path, puffer: &mut [u8], abbruch: &AtomicBool, mut weiter: impl FnMut(&[u8]) -> Ergebnis<()>) -> Ergebnis<Beleg> {
    let mut ein = fs::File::open(quelle).map_err(Fehler::datei(quelle))?;
    let (mut summe, mut groesse) = (Sha256::new(), 0u64);
    loop {
        if abbruch.load(Ordering::Relaxed) {
            return Err(Fehler::Abgebrochen);
        }
        let n = ein.read(puffer).map_err(Fehler::datei(quelle))?;
        if n == 0 {
            return Ok(Beleg { groesse, sha256: hex(&summe.finalize()) });
        }
        summe.update(&puffer[..n]);
        groesse += n as u64;
        weiter(&puffer[..n])?;
    }
}

/// Kopiert die Dateien nach `ziel` und liest jede Kopie zur Probe zurück.
fn kopiere(dateien: &[Fund], ziel: &Path, abbruch: &AtomicBool, was: &'static str, melde: Melder) -> Ergebnis<BTreeMap<String, Beleg>> {
    let gesamt = dateien.iter().map(|d| d.groesse).sum();
    let (mut fertig, mut belege) = (0u64, BTreeMap::new());
    let mut puffer = vec![0u8; 1024 * 1024];
    platte::create_dir_all(ziel).map_err(Fehler::datei(ziel))?;
    melde(was, 0, gesamt);
    for d in dateien {
        let platz = ziel.join(&d.rel);
        if let Some(ordner) = platz.parent() {
            platte::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
        }
        ablage::probe_scheitern().map_err(Fehler::datei(&platz))?;
        let mut aus = platte::erstelle(&platz).map_err(Fehler::datei(&platz))?;
        let beleg = lies_ganz(&d.pfad, &mut puffer, abbruch, |stueck| aus.write_all(stueck).map_err(Fehler::datei(&platz)))?;
        drop(aus);
        if let Some(zeit) = d.geaendert {
            platte::setze_zeit(&platz, zeit).map_err(Fehler::datei(&platz))?;
        }
        if lies_ganz(&platz, &mut puffer, abbruch, |_| Ok(()))? != beleg {
            return Err(Fehler::Testwelt(format!("Die Kopie von „{}“ gleicht dem Original nicht. Die neue Kopie wurde verworfen.", d.rel)));
        }
        fertig += beleg.groesse;
        belege.insert(d.rel.clone(), beleg);
        melde(was, fertig, gesamt);
    }
    Ok(belege)
}

fn lies_tabelle(pfad: &Path) -> Ergebnis<toml::Table> {
    if !pfad.is_file() {
        return Ok(toml::Table::new());
    }
    toml::from_str(&ablage::lies_text(pfad)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: pfad.to_path_buf(), grund: e.to_string() })
}

fn schreibe_tabelle(pfad: &Path, tabelle: &toml::Table) -> Ergebnis<()> {
    platte::write(pfad, toml::to_string(tabelle).expect("eine Tabelle ist immer schreibbar")).map_err(Fehler::datei(pfad))
}

fn abschnitt<'a>(tabelle: &'a mut toml::Table, name: &str) -> &'a mut toml::Table {
    let platz = tabelle.entry(name).or_insert_with(|| toml::Table::new().into());
    if !platz.is_table() {
        *platz = toml::Table::new().into();
    }
    platz.as_table_mut().expect("eben sichergestellt")
}

/// Macht aus der Kopie einen eigenen Datenordner. Mit der alten Kennung
/// teilte sie sich Sicherungen und „Angemeldet bleiben“ mit der echten Welt.
fn loese_von_der_echten(kopie: &Path) -> Ergebnis<()> {
    let datei = kopie.join(DATENORDNER_DATEI);
    let mut ordner = lies_tabelle(&datei)?;
    ordner.insert("id".into(), Kennung::neu().als_str().into());
    schreibe_tabelle(&datei, &ordner)?;

    let datei = kopie.join(EINSTELLUNGEN);
    let mut einstellungen = lies_tabelle(&datei)?;
    einstellungen.entry("formatversion").or_insert_with(|| i64::from(crate::format::FORMATVERSION).into());
    let sicherung = abschnitt(&mut einstellungen, "sicherung");
    sicherung.remove("ordner");
    sicherung.remove("letzte_probe");
    sicherung.insert("beim_start".into(), false.into());
    sicherung.insert("beim_schliessen".into(), false.into());
    abschnitt(&mut einstellungen, "updates").insert("beim_start".into(), false.into());
    schreibe_tabelle(&datei, &einstellungen)
}

/// Benennt um und hat Geduld: Ein Virenscanner hält frische Ordner gern kurz fest.
fn benenne_um(von: &Path, nach: &Path) -> Ergebnis<()> {
    for versuch in 0.. {
        match platte::rename(von, nach) {
            Err(e) if versuch < 20 && e.kind() == std::io::ErrorKind::PermissionDenied && platte::erlaubt(nach).is_ok() => std::thread::sleep(std::time::Duration::from_millis(250)),
            anderes => return anderes.map_err(Fehler::datei(von)),
        }
    }
    unreachable!()
}

fn weg_damit(ordner: &Path) -> Ergebnis<()> {
    if ordner.exists() { platte::remove_dir_all(ordner).map_err(Fehler::datei(ordner)) } else { Ok(()) }
}

/// Der Ordner, in dem die Testversion liegt und alles Ihre aufbewahrt.
#[derive(Debug, Clone)]
pub struct Testordner {
    pub wurzel: PathBuf,
}

impl Testordner {
    pub fn neu(wurzel: &Path) -> Self {
        Self { wurzel: wurzel.to_path_buf() }
    }

    pub fn testwelt(&self) -> PathBuf {
        self.wurzel.join(TESTWELT)
    }

    fn platz(&self, name: &str, zusatz: &str) -> PathBuf {
        self.wurzel.join(format!("{name}{zusatz}"))
    }

    /// Woher die Testwelt oder der Anfang stammt. Fehlt die Angabe, ist dort
    /// keine brauchbare Kopie.
    pub fn herkunft(&self, name: &str) -> Option<Herkunft> {
        let ordner = self.wurzel.join(name);
        let text = fs::read(ordner.join(HERKUNFT)).ok()?;
        ordner.join(DATENORDNER_DATEI).is_file().then(|| serde_json::from_slice(&text).ok())?
    }

    // ----- Auftrag -----

    pub fn auftrag(&self) -> Option<Auftrag> {
        serde_json::from_slice(&fs::read(self.wurzel.join(AUFTRAG)).ok()?).ok()
    }

    pub fn beauftrage(&self, auftrag: Option<Auftrag>) -> Ergebnis<()> {
        let datei = self.wurzel.join(AUFTRAG);
        match auftrag {
            Some(a) => platte::write(&datei, serde_json::to_vec(&a).expect("immer schreibbar")).map_err(Fehler::datei(&datei)),
            None if datei.exists() => platte::remove_file(&datei).map_err(Fehler::datei(&datei)),
            None => Ok(()),
        }
    }

    // ----- Kopieren -----

    /// Bringt nach einem Abbruch oder Stromausfall alles in Ordnung. Halbe
    /// Kopien verschwinden, ein angefangener Tausch wird zu Ende gebracht.
    pub fn raeume_auf(&self) -> Ergebnis<()> {
        for name in [ANFANG, TESTWELT] {
            weg_damit(&self.platz(name, ".unfertig"))?;
            self.tausche(name)?;
        }
        Ok(())
    }

    /// Setzt eine geprüfte Kopie an die Stelle der alten.
    fn tausche(&self, name: &str) -> Ergebnis<()> {
        let (platz, neu, alt) = (self.platz(name, ""), self.platz(name, ".neu"), self.platz(name, ".alt"));
        if neu.exists() {
            if platz.exists() {
                weg_damit(&alt)?;
                benenne_um(&platz, &alt)?;
            }
            benenne_um(&neu, &platz)?;
        } else if alt.exists() && !platz.exists() {
            benenne_um(&alt, &platz)?;
        }
        weg_damit(&alt)
    }

    /// Liest die echte Welt und macht daraus den neuen Anfang.
    pub fn hole_echte_welt(&self, quelle: &Path, abbruch: &AtomicBool, melde: Melder) -> Ergebnis<()> {
        self.pruefe_quelle(quelle)?;
        self.raeume_auf()?;
        let baustelle = self.platz(ANFANG, ".unfertig");
        let mut holen = || -> Ergebnis<()> {
            let vom = jetzt();
            let vorher = sammle(quelle, BLEIBT_DRAUSSEN)?;
            let mut belege = kopiere(&vorher, &baustelle, abbruch, "Die echte Welt wird gelesen", melde)?;
            // Hat inzwischen jemand gespeichert, passen die Dateien womöglich
            // nicht zueinander.
            let nachher = sammle(quelle, BLEIBT_DRAUSSEN)?;
            let gleich = |a: &Fund, b: &Fund| a.rel == b.rel && a.groesse == b.groesse && a.geaendert == b.geaendert;
            if vorher.len() != nachher.len() || !vorher.iter().zip(&nachher).all(|(a, b)| gleich(a, b)) {
                return Err(Fehler::Testwelt("Die echte Welt hat sich während des Kopierens geändert. Bitte schließe die normale App und versuche es noch einmal.".into()));
            }
            loese_von_der_echten(&baustelle)?;
            let mut puffer = vec![0u8; 64 * 1024];
            for rel in [DATENORDNER_DATEI, EINSTELLUNGEN] {
                belege.insert(rel.into(), lies_ganz(&baustelle.join(rel), &mut puffer, abbruch, |_| Ok(()))?);
            }
            self.lege_neuen_anfang_hin(&baustelle, Herkunft { quelle: quelle.to_path_buf(), vom, probe: false, dateien: belege })
        };
        holen().inspect_err(|_| {
            let _ = weg_damit(&baustelle);
        })?;
        self.tausche(ANFANG)
    }

    /// Schreibt den Zettel und macht die fertige Baustelle zum neuen Anfang.
    fn lege_neuen_anfang_hin(&self, baustelle: &Path, herkunft: Herkunft) -> Ergebnis<()> {
        let (ordner, zettel) = (baustelle.join(".app"), baustelle.join(HERKUNFT));
        platte::create_dir_all(&ordner).map_err(Fehler::datei(&ordner))?;
        platte::write(&zettel, serde_json::to_vec(&herkunft).expect("immer schreibbar")).map_err(Fehler::datei(&zettel))?;
        benenne_um(baustelle, &self.platz(ANFANG, ".neu"))
    }

    /// Macht aus der erfundenen Probewelt den neuen Anfang, oder aus einem
    /// leeren Ordner für einen Spieler. Aus der echten Welt wird nichts gelesen.
    fn lege_probe_an(&self, mit_welt: bool, abbruch: &AtomicBool) -> Ergebnis<()> {
        self.raeume_auf()?;
        let baustelle = self.platz(ANFANG, ".unfertig");
        let anlegen = || -> Ergebnis<()> {
            let daten = Datenordner::neu(&baustelle);
            daten.stelle_wurzel_sicher()?;
            if mit_welt {
                crate::ki::messung::schreibe_probewelt(&daten.lege_arbeitsbereich_an(PROBEWELT, Art::Welt)?.ordner)?;
            }
            loese_von_der_echten(&baustelle)?;
            let mut puffer = vec![0u8; 64 * 1024];
            let mut dateien = BTreeMap::new();
            for d in sammle(&baustelle, BLEIBT_DRAUSSEN)? {
                dateien.insert(d.rel, lies_ganz(&d.pfad, &mut puffer, abbruch, |_| Ok(()))?);
            }
            self.lege_neuen_anfang_hin(&baustelle, Herkunft { quelle: PathBuf::new(), vom: jetzt(), probe: true, dateien })
        };
        anlegen().inspect_err(|_| {
            let _ = weg_damit(&baustelle);
        })?;
        self.tausche(ANFANG)
    }

    /// Ob in der Testwelt nur Erfundenes liegt. Im Zweifel nicht.
    pub fn ist_probe(&self) -> bool {
        self.auftrag().is_none() && self.herkunft(TESTWELT).is_some_and(|h| h.probe)
    }

    /// Macht aus dem Anfang eine frische Testwelt.
    pub fn setze_zurueck(&self, abbruch: &AtomicBool, melde: Melder) -> Ergebnis<()> {
        self.raeume_auf()?;
        let beschaedigt = || Fehler::Testwelt("Der gespeicherte Anfang ist nicht mehr unberührt. Bitte frische die Testwelt stattdessen auf.".into());
        let soll = self.herkunft(ANFANG).ok_or_else(beschaedigt)?;
        let baustelle = self.platz(TESTWELT, ".unfertig");
        let mut machen = || -> Ergebnis<()> {
            let dateien = sammle(&self.wurzel.join(ANFANG), &[])?;
            let mut belege = kopiere(&dateien, &baustelle, abbruch, "Die Testwelt wird angelegt", melde)?;
            belege.remove(HERKUNFT);
            if belege != soll.dateien {
                return Err(beschaedigt());
            }
            benenne_um(&baustelle, &self.platz(TESTWELT, ".neu"))
        };
        machen().inspect_err(|_| {
            let _ = weg_damit(&baustelle);
        })?;
        self.tausche(TESTWELT)
    }

    /// Wie viele Dateien der Testwelt vom Anfang abweichen, nach Größe und
    /// Änderungszeit. Was die App nur für sich ablegt, zählt nicht.
    pub fn abweichungen(&self) -> Ergebnis<usize> {
        let stand = |name: &str| -> Ergebnis<BTreeMap<String, (u64, Option<SystemTime>)>> { Ok(sammle(&self.wurzel.join(name), BLEIBT_DRAUSSEN)?.into_iter().map(|f| (f.rel, (f.groesse, f.geaendert))).collect()) };
        let (anfang, welt) = (stand(ANFANG)?, stand(TESTWELT)?);
        let anders = welt.iter().filter(|(rel, w)| anfang.get(*rel) != Some(*w)).count();
        Ok(anders + anfang.keys().filter(|rel| !welt.contains_key(*rel)).count())
    }

    /// Führt einen Auftrag aus und hakt ihn ab, wenn er gelungen ist.
    pub fn fuehre_aus(&self, auftrag: Auftrag, quelle: &Path, abbruch: &AtomicBool, melde: Melder) -> Ergebnis<()> {
        if auftrag == Auftrag::Auffrischen {
            self.hole_echte_welt(quelle, abbruch, melde)?;
        }
        if matches!(auftrag, Auftrag::Probewelt | Auftrag::Spielerprobe) {
            self.lege_probe_an(auftrag == Auftrag::Probewelt, abbruch)?;
        }
        if auftrag != Auftrag::Zuruecksetzen {
            // Ab hier genügt der neue Anfang, auch wenn gleich der Strom ausfällt.
            self.beauftrage(Some(Auftrag::Zuruecksetzen))?;
        }
        self.setze_zurueck(abbruch, melde)?;
        self.beauftrage(None)
    }

    fn pruefe_quelle(&self, quelle: &Path) -> Ergebnis<()> {
        if !quelle.join(DATENORDNER_DATEI).is_file() {
            return Err(Fehler::Testwelt(format!("In „{}“ liegt keine Welt von Kaiserreich.", quelle.display())));
        }
        let (q, w) = (fs::canonicalize(quelle).map_err(Fehler::datei(quelle))?, fs::canonicalize(&self.wurzel).map_err(Fehler::datei(&self.wurzel))?);
        if q.starts_with(&w) || w.starts_with(&q) {
            return Err(Fehler::Testwelt("Die Testversion darf nicht im selben Ordner liegen wie die echte Welt.".into()));
        }
        Ok(())
    }

    // ----- Testprotokoll -----

    fn protokolldatei(&self, schritt: u32) -> PathBuf {
        self.wurzel.join(PROTOKOLL).join(format!("schritt-{schritt}.json"))
    }

    pub fn protokoll(&self, schritt: u32) -> Ergebnis<Protokoll> {
        let datei = self.protokolldatei(schritt);
        if !datei.is_file() {
            return Ok(Protokoll::default());
        }
        serde_json::from_str(&ablage::lies_text(&datei)?).map_err(|e| Fehler::EinstellungUnlesbar { pfad: datei, grund: e.to_string() })
    }

    pub fn speichere_protokoll(&self, schritt: u32, protokoll: &Protokoll) -> Ergebnis<()> {
        ablage::schreibe_atomar(&self.protokolldatei(schritt), crate::ki::schwaerze(&serde_json::to_string_pretty(protokoll).expect("immer schreibbar")).as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::krypto::Kosten;

    const LEICHT: Kosten = Kosten { speicher_kib: 8, durchlaeufe: 1, faeden: 1 };
    const NIE: AtomicBool = AtomicBool::new(false);

    /// Zustand eines Ordners: Pfad, Inhalt und Änderungszeit jeder Datei.
    fn abdruck(ordner: &Path) -> Vec<(String, Vec<u8>, Option<SystemTime>)> {
        sammle(ordner, &[]).unwrap().into_iter().map(|f| (f.rel, fs::read(&f.pfad).unwrap(), f.geaendert)).collect()
    }

    fn lege(ordner: &Path, rel: &str, inhalt: &str) {
        let p = ordner.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, inhalt).unwrap();
    }

    fn echte_welt(echt: &Path) {
        Datenordner::neu(echt).lege_arbeitsbereich_an("Probe", Art::Welt).unwrap();
        lege(echt, "Probe/artikel/Kaiser.md", "geheim");
        lege(echt, "Probe/artikel/Größe/Ödland.md", "äöü");
        lege(echt, "einstellungen.toml", "eigenes = 7\n[sicherung]\nordner = 'C:\\echte Sicherungen'\nbehalten = 9\nbeim_start = true\n");
        lege(echt, "konten.toml", "konten");
        for rel in ["dienst.toml", "Geraetekasten.json", "geraete/index.json", "cloud/spielerkonten.json", "spielerpakete/a.krp", "sitzung.toml", "nutzung.toml", ".app/zaehler.json", "spielerzugang.toml", "spielerkonto.toml"] {
            lege(echt, rel, "bleibt draußen");
        }
    }

    fn auffrischen(t: &Testordner, echt: &Path) -> Ergebnis<()> {
        t.fuehre_aus(Auftrag::Auffrischen, echt, &NIE, &mut |_, _, _| {})
    }

    #[test]
    fn die_probewelt_ist_erfunden_und_weicht_einer_kopie_ganz() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        fs::create_dir_all(&t.wurzel).unwrap();
        echte_welt(&echt);
        assert!(!t.ist_probe());
        for auftrag in [Auftrag::Probewelt, Auftrag::Spielerprobe] {
            auffrischen(&t, &echt).unwrap();
            assert!(!t.ist_probe(), "eine Kopie der echten Welt ist nie eine Probe");
            // Ohne Quelle: Die echte Welt wird nicht einmal gesucht.
            t.fuehre_aus(auftrag, Path::new(""), &NIE, &mut |_, _, _| {}).unwrap();
            assert!(t.ist_probe());
            let daten = Datenordner::neu(&t.testwelt());
            assert_eq!(daten.arbeitsbereiche().unwrap().len(), usize::from(auftrag == Auftrag::Probewelt));
            assert!(!abdruck(&t.testwelt()).iter().any(|(rel, inhalt, _)| rel.contains("Kaiser.md") || inhalt == b"geheim"));
            // Zurücksetzen bleibt bei der Probe, samt Zugang ist danach alles weg.
            lege(&t.testwelt(), "dienst.toml", "zugang");
            t.fuehre_aus(Auftrag::Zuruecksetzen, Path::new(""), &NIE, &mut |_, _, _| {}).unwrap();
            assert!(t.ist_probe() && !t.testwelt().join("dienst.toml").exists());
        }
        // Ein Zugang aus der Probe überlebt den Wechsel zur Kopie nicht.
        lege(&t.testwelt(), "dienst.toml", "zugang");
        t.beauftrage(Some(Auftrag::Auffrischen)).unwrap();
        assert!(!t.ist_probe(), "mit einem wartenden Auftrag gibt es keinen Weg hinaus");
        auffrischen(&t, &echt).unwrap();
        assert!(!t.ist_probe() && !t.testwelt().join("dienst.toml").exists());
    }

    #[test]
    fn kopie_ist_vollstaendig_und_ohne_zugaenge() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        fs::create_dir_all(&t.wurzel).unwrap();
        echte_welt(&echt);
        let vorher = abdruck(&echt);
        let mut stand = (0, 0);
        t.fuehre_aus(Auftrag::Auffrischen, &echt, &NIE, &mut |_, f, g| stand = (f, g)).unwrap();
        assert!(stand.0 == stand.1 && stand.1 > 0);
        assert_eq!(abdruck(&echt), vorher, "die echte Welt bleibt, samt Änderungszeiten");

        for name in [ANFANG, TESTWELT] {
            let kopie = t.wurzel.join(name);
            let namen: Vec<String> = abdruck(&kopie).into_iter().map(|d| d.0).collect();
            for (rel, inhalt, zeit) in &vorher {
                let draussen = BLEIBT_DRAUSSEN.iter().any(|d| rel.to_lowercase() == *d || rel.to_lowercase().starts_with(&format!("{d}/")));
                assert_eq!(namen.contains(rel), !draussen, "{name}: {rel}");
                if !draussen && ![DATENORDNER_DATEI, EINSTELLUNGEN].contains(&rel.as_str()) {
                    assert_eq!(&fs::read(kopie.join(rel)).unwrap(), inhalt);
                    assert_eq!(fs::metadata(kopie.join(rel)).unwrap().modified().ok(), *zeit);
                }
            }
            assert!(!namen.iter().any(|n| n.contains("dienst") || n.to_lowercase().contains("geraete")));
        }

        // Eigene Kennung, eigene Sicherungen; alles andere in den Einstellungen bleibt.
        let (alt, neu) = (Datenordner::neu(&echt), Datenordner::neu(&t.testwelt()));
        assert!(neu.kennung().is_some() && neu.kennung() != alt.kennung());
        let e = lies_tabelle(&t.testwelt().join(EINSTELLUNGEN)).unwrap();
        assert_eq!(e["eigenes"].as_integer(), Some(7));
        let s = neu.lies_einstellungen().unwrap().sicherung;
        assert_eq!((s.ordner, s.beim_start, s.beim_schliessen, s.behalten), (None, false, false, 9));
        assert!(!neu.lies_einstellungen().unwrap().updates.beim_start);
        assert_eq!(t.auftrag(), None);
        assert_eq!(t.herkunft(TESTWELT).unwrap().quelle, echt);
    }

    #[test]
    fn verschluesselte_welt_oeffnet_sich_mit_demselben_passwort() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        fs::create_dir_all(&t.wurzel).unwrap();
        echte_welt(&echt);
        for spieler in ["spielerzugang.toml", "spielerkonto.toml"] {
            fs::remove_file(echt.join(spieler)).unwrap();
        }
        let daten = Datenordner::neu(&echt);
        let (anmeldung, _) = daten.richte_schutz_ein_mit("nur eine Probe", LEICHT, LEICHT).unwrap();
        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        auffrischen(&t, &echt).unwrap();
        let kopie = Datenordner::neu(&t.testwelt());
        assert!(kopie.ist_geschuetzt());
        assert!(kopie.melde_an("falsches Passwort", None, 1).is_err());
        kopie.schliesse_auf(&kopie.melde_an("nur eine Probe", None, 1).unwrap());
        let artikel = t.testwelt().join("Probe/artikel/Kaiser.md");
        assert!(crate::krypto::datei_ist_verschluesselt(&artikel));
        assert_eq!(ablage::lies_text(&artikel).unwrap(), "geheim");
        // Auch was in der Testwelt entsteht, liegt verschlüsselt da.
        ablage::schreibe_atomar(&artikel, b"in der Testwelt").unwrap();
        assert!(crate::krypto::datei_ist_verschluesselt(&artikel));
        assert_eq!(ablage::lies_text(&echt.join("Probe/artikel/Kaiser.md")).unwrap(), "geheim");
    }

    #[test]
    fn zuruecksetzen_stellt_den_anfang_genau_her() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        fs::create_dir_all(&t.wurzel).unwrap();
        echte_welt(&echt);
        auffrischen(&t, &echt).unwrap();
        let (vorher, am_anfang) = (abdruck(&echt), abdruck(&t.testwelt()));
        let protokoll = Protokoll { punkte: BTreeMap::from([("a".into(), Punkt { geht: Some(false), notiz: "hakt".into() })]), sonstiges: "sonst gut".into() };
        t.speichere_protokoll(1, &protokoll).unwrap();

        // Geändert, gelöscht, neu angelegt.
        lege(&t.testwelt(), "Probe/artikel/Kaiser.md", "umgeschrieben");
        lege(&t.testwelt(), "Probe/artikel/Neu.md", "neu");
        fs::remove_dir_all(t.testwelt().join("Probe/artikel/Größe")).unwrap();
        assert_ne!(abdruck(&t.testwelt()), am_anfang);
        assert_eq!(t.abweichungen().unwrap(), 3);
        // Der Weg zurück liest die echte Welt nicht einmal.
        t.fuehre_aus(Auftrag::Zuruecksetzen, Path::new("gibt es nicht"), &NIE, &mut |_, _, _| {}).unwrap();
        assert_eq!(abdruck(&t.testwelt()), am_anfang);
        assert_eq!(t.abweichungen().unwrap(), 0);
        assert_eq!(abdruck(&t.wurzel.join(ANFANG)), am_anfang);
        assert_eq!(abdruck(&echt), vorher);
        assert_eq!(t.protokoll(1).unwrap(), protokoll, "das Protokoll überlebt");

        // Neues aus der echten Welt kommt erst mit dem Auffrischen.
        lege(&echt, "Probe/artikel/Frisch.md", "frisch");
        assert!(!t.testwelt().join("Probe/artikel/Frisch.md").exists());
        let alt = t.herkunft(ANFANG).unwrap();
        auffrischen(&t, &echt).unwrap();
        assert_eq!(t.herkunft(ANFANG).unwrap().seit(&alt), (1, 0, 0));
        assert!(t.testwelt().join("Probe/artikel/Frisch.md").exists());
        assert_eq!(t.protokoll(1).unwrap(), protokoll);

        // Ein veränderter Anfang fällt auf und ersetzt nichts.
        lege(&t.wurzel, "Anfang/Probe/artikel/Kaiser.md", "verfälscht");
        let jetzt = abdruck(&t.testwelt());
        assert!(matches!(t.setze_zurueck(&NIE, &mut |_, _, _| {}), Err(Fehler::Testwelt(_))));
        assert_eq!(abdruck(&t.testwelt()), jetzt);
    }

    #[test]
    fn abbruch_und_volle_platte_lassen_eine_ganze_welt_stehen() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        fs::create_dir_all(&t.wurzel).unwrap();
        echte_welt(&echt);
        // Schon beim ersten Mal bleibt nichts Halbes zurück.
        assert!(matches!(t.fuehre_aus(Auftrag::Auffrischen, &echt, &AtomicBool::new(true), &mut |_, _, _| {}), Err(Fehler::Abgebrochen)));
        assert!(t.herkunft(TESTWELT).is_none() && fs::read_dir(&t.wurzel).unwrap().next().is_none());

        auffrischen(&t, &echt).unwrap();
        lege(&t.testwelt(), "Probe/artikel/Eigenes.md", "meins");
        let meine = abdruck(&t.testwelt());
        // Die Platte läuft nach jeder möglichen Datei einmal voll.
        let anzahl = t.herkunft(ANFANG).unwrap().dateien.len();
        for nach in 0..=2 * anzahl {
            ablage::scheitere_nach(Some(nach));
            let ergebnis = auffrischen(&t, &echt);
            ablage::scheitere_nach(None);
            assert!(ergebnis.is_err(), "nach {nach} Dateien");
            t.raeume_auf().unwrap();
            assert_eq!(abdruck(&t.testwelt()), meine, "nach {nach} Dateien");
            assert!(t.herkunft(ANFANG).is_some());
            let reste: Vec<_> = fs::read_dir(&t.wurzel).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).filter(|n| n.contains('.') && n != AUFTRAG).collect();
            assert!(reste.is_empty(), "{reste:?}");
        }
    }

    #[test]
    fn stromausfall_mitten_im_tausch() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        fs::create_dir_all(&t.wurzel).unwrap();
        echte_welt(&echt);
        auffrischen(&t, &echt).unwrap();
        let ganz = abdruck(&t.testwelt());
        let (platz, neu, alt, halb) = (t.testwelt(), t.platz(TESTWELT, ".neu"), t.platz(TESTWELT, ".alt"), t.platz(TESTWELT, ".unfertig"));
        // Die alte ist schon beiseite, die neue noch nicht am Platz.
        fs::rename(&platz, &neu).unwrap();
        lege(&alt, "alt.md", "alt");
        lege(&halb, "halb.md", "halb");
        t.raeume_auf().unwrap();
        assert_eq!(abdruck(&platz), ganz);
        assert!(!neu.exists() && !alt.exists() && !halb.exists());
        // Nur die alte ist noch da.
        fs::rename(&platz, &alt).unwrap();
        t.raeume_auf().unwrap();
        assert_eq!(abdruck(&platz), ganz);
    }

    #[test]
    fn aenderung_waehrend_des_kopierens_faellt_auf() {
        let tmp = tempfile::tempdir().unwrap();
        let (echt, t) = (tmp.path().join("echt"), Testordner::neu(&tmp.path().join("Test")));
        fs::create_dir_all(&t.wurzel).unwrap();
        echte_welt(&echt);
        let mut einmal = true;
        let ergebnis = t.hole_echte_welt(&echt, &NIE, &mut |_, fertig, _| {
            if fertig > 0 && std::mem::take(&mut einmal) {
                lege(&echt, "Probe/artikel/Dazwischen.md", "eben gespeichert");
            }
        });
        assert!(ergebnis.unwrap_err().to_string().contains("während des Kopierens"));
        assert!(t.herkunft(ANFANG).is_none());
    }

    #[test]
    fn falsche_quellen_werden_abgelehnt() {
        let tmp = tempfile::tempdir().unwrap();
        let echt = tmp.path().join("echt");
        echte_welt(&echt);
        fs::create_dir_all(tmp.path().join("leer")).unwrap();
        let t = Testordner::neu(&tmp.path().join("leer"));
        assert!(auffrischen(&t, &tmp.path().join("leer")).is_err());
        assert!(auffrischen(&Testordner::neu(&echt), &echt).is_err());
        fs::create_dir_all(echt.join("Test")).unwrap();
        assert!(auffrischen(&Testordner::neu(&echt.join("Test")), &echt).is_err(), "die Testversion liegt in der echten Welt");
    }
}
