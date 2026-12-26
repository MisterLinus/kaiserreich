//! Sicherungen des Datenordners in einen zweiten Ordner.
//!
//! ```text
//! <Sicherungsordner>/
//!   daten-<Kennung des Datenordners>/
//!     sicherung-20261214-150322-start.zip   alle Texte samt Beleg
//!     medien/…                              Bilder, Musik und Videos
//!     medien.toml                           welcher Stand dort liegt
//!     fassungen/<Stand>/…                   frühere Stände davon
//! ```
//!
//! Texte (Einstellungen, Artikel und Ähnliches) wandern bei jeder Sicherung
//! vollständig in ein Archiv. Bilder, Musik und Videos sind groß und ändern
//! sich selten: Von ihnen liegt eine Kopie im Ordner `medien`, und nur neue
//! oder geänderte werden nachgetragen. Ändert sich ein Bild, wandert seine
//! bisherige Kopie nach `fassungen`. So behält jede Sicherung die Bilder,
//! die zu ihr gehören, und unveränderte Bilder liegen trotzdem nur einmal
//! da. Der Stand eines Bildes ist seine Größe mit seiner Änderungszeit. Was
//! in keiner der verbliebenen Sicherungen mehr vorkommt, räumt die App von
//! selbst weg. Videos lassen sich in den Einstellungen von der Sicherung
//! ausnehmen.
//!
//! Alles wird so gesichert, wie es auf der Platte liegt. Ist die
//! Verschlüsselung eingeschaltet, sind also auch die Sicherungen
//! verschlüsselt. Die Datei `schutz.toml` wird mitgesichert, beim
//! Zurückspielen aber nie überschrieben: Das jetzige Passwort bleibt gültig.
//!
//! Jedes Archiv wird nach dem Schreiben einmal ganz gelesen und geprüft.
//! Es bleiben die neuesten Sicherungen, ältere räumt die App weg. Hat sich
//! seit der letzten Sicherung nichts geändert, entsteht beim Start und beim
//! Schließen keine neue.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use crate::archiv::{self, Datei};
use crate::artikel::kopf::jetzt;
use crate::dateiname::freier_pfad;
use crate::datenordner::{Datenordner, Datenort, Ortsart, Umgebung};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::krypto::SchluesselId;

pub const STANDARD_ORDNER: &str = "Kaiserreich-Sicherungen";
pub(crate) const BELEG: &str = "sicherung.toml";
pub(crate) const MEDIEN: &str = "medien";
const MEDIENLISTE: &str = "medien.toml";
const FASSUNGEN: &str = "fassungen";
const VORSATZ: &str = "sicherung-";
/// Ändert sich bei jedem Lauf oder jeder Anmeldung und sagt nichts über
/// die Daten aus. Löst für sich allein keine neue Sicherung aus.
const FLUECHTIG: &[&str] = &["sitzung.toml", crate::schutz::DATEI, crate::nutzung::DATEI];
const VIDEO_ENDUNGEN: &[&str] = &["mp4", "webm", "mkv", "mov", "avi", "m4v", "wmv", "mpg", "mpeg"];

/// Der gemeinsame Stand mit den anderen Geräten und mit der persönlichen
/// Cloud. Er beschreibt, was der Server zuletzt hatte, nicht die Daten: Beim
/// Zurückspielen und Einspielen bleibt er, wie er hier ist, und kommt auch
/// nicht aus der Datei. Nur so gilt das Zurückgespielte als neue Änderung und
/// kommt auf alle Geräte, statt vom vorigen Stand überschrieben zu werden.
pub(crate) fn gehoert_zum_abgleich(rel: &str) -> bool {
    rel.split('/').next() == Some(crate::geraete::ORDNER) || ["cloud/basis.json", "cloud/boegen.json"].contains(&rel)
}

fn ist_video(rel: &str) -> bool {
    Path::new(rel).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).is_some_and(|e| VIDEO_ENDUNGEN.contains(&e.as_str()))
}

/// Entfernt Reste eines abgebrochenen Kopierens, etwa wenn der Rechner
/// mitten in einer Sicherung ausging. Liefert, wie viele es waren.
fn entferne_reste(ordner: &Path) -> usize {
    let mut entfernt = 0;
    for eintrag in fs::read_dir(ordner).into_iter().flatten().flatten() {
        let pfad = eintrag.path();
        if pfad.is_dir() {
            entfernt += entferne_reste(&pfad);
        } else if archiv::ist_hilfsdatei(&eintrag.file_name().to_string_lossy()) && crate::platte::remove_file(&pfad).is_ok() {
            entfernt += 1;
        }
    }
    entfernt
}

fn entferne_leere_ordner(ordner: &Path) {
    for eintrag in fs::read_dir(ordner).into_iter().flatten().flatten() {
        let pfad = eintrag.path();
        if pfad.is_dir() {
            entferne_leere_ordner(&pfad);
            // Schlägt fehl, wenn noch etwas darin liegt. Genau so soll es sein.
            let _ = crate::platte::remove_dir(&pfad);
        }
    }
}

pub const BEHALTEN_MIN: u32 = 5;
pub const BEHALTEN_MAX: u32 = 200;

fn wahr() -> bool {
    true
}
fn standard_behalten() -> u32 {
    30
}

/// Abschnitt `[sicherung]` der Einstellungen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sicherungseinstellung {
    #[serde(default = "wahr")]
    pub beim_start: bool,
    #[serde(default = "wahr")]
    pub beim_schliessen: bool,
    /// Selbst gewählter Ordner. Fehlt er, gilt der Standardordner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordner: Option<PathBuf>,
    /// So viele Sicherungen bleiben, ältere werden entfernt.
    #[serde(default = "standard_behalten")]
    pub behalten: u32,
    /// Ob Videos mitgesichert werden. Sie sind groß; wer sie anderswo
    /// aufbewahrt, kann sie hier ausnehmen.
    #[serde(default = "wahr")]
    pub videos: bool,
    /// Ob der Ordner der Sicherungen in Windows versteckt ist. Ein Schutz
    /// ist das nicht, nur Ordnung: Wer ausgeblendete Elemente zeigt, sieht ihn.
    #[serde(default = "wahr")]
    pub versteckt: bool,
    /// Wann zuletzt eine Probe-Rücksicherung lief.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letzte_probe: Option<Timestamp>,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Sicherungseinstellung {
    fn default() -> Self {
        Self {
            beim_start: true,
            beim_schliessen: true,
            ordner: None,
            behalten: standard_behalten(),
            videos: true,
            versteckt: true,
            letzte_probe: None,
            weitere: toml::Table::new(),
        }
    }
}

impl Sicherungseinstellung {
    pub fn bereinigt(mut self) -> Self {
        self.behalten = self.behalten.clamp(BEHALTEN_MIN, BEHALTEN_MAX);
        self.ordner = self.ordner.filter(|p| p.is_absolute());
        self
    }
}

/// Wohin gesichert wird, wenn nichts gewählt ist: im Stick-Modus neben die
/// App auf den Stick, sonst nach `Dokumente/Kaiserreich-Sicherungen`.
pub fn standard_sicherungsordner(umgebung: &Umgebung, ort: &Datenort) -> PathBuf {
    let daneben = || {
        let name = ort.pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Kaiserreich".into());
        ort.pfad.with_file_name(format!("{name}-Sicherungen"))
    };
    match ort.art {
        Ortsart::Stick => umgebung.exe_ordner.as_ref().map(|o| o.join(STANDARD_ORDNER)).unwrap_or_else(daneben),
        Ortsart::Vorgabe => daneben(),
        Ortsart::Standard | Ortsart::Gewaehlt => umgebung.dokumente.as_ref().map(|d| d.join(STANDARD_ORDNER)).unwrap_or_else(daneben),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Anlass {
    Start,
    Schliessen,
    /// Über den Knopf „Jetzt sichern“.
    Hand,
    /// Der Stand unmittelbar, bevor etwas Älteres zurückgespielt wurde.
    Vorher,
    /// Der Stand unmittelbar vor einem Update der App.
    Update,
    /// Der Stand unmittelbar vor einem Import aus Kanka.
    Import,
}

impl Anlass {
    fn kuerzel(self) -> &'static str {
        match self {
            Anlass::Start => "start",
            Anlass::Schliessen => "ende",
            Anlass::Hand => "hand",
            Anlass::Vorher => "vorher",
            Anlass::Update => "update",
            Anlass::Import => "import",
        }
    }

    /// Von selbst entstandene Sicherungen fallen aus, wenn nichts neu ist.
    fn von_selbst(self) -> bool {
        matches!(self, Anlass::Start | Anlass::Schliessen)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Mediendatei {
    pub(crate) pfad: String,
    pub(crate) groesse: u64,
    /// Größe und Änderungszeit, wie bei [`stand_von`]. Fehlt bei Sicherungen
    /// aus Versionen vor 0.4.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) stand: Option<String>,
}

/// Der Stand einer Datei: ihre Größe mit ihrer Änderungszeit.
pub(crate) fn stand_von(groesse: u64, geaendert: Option<std::time::SystemTime>) -> String {
    let zeit = geaendert.and_then(|z| z.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    format!("{groesse}-{zeit}")
}

/// Welcher Stand jedes Bildes gerade im Ordner `medien` der Sicherungen liegt.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Medienliste {
    #[serde(default)]
    staende: std::collections::BTreeMap<String, String>,
}

impl Medienliste {
    pub(crate) fn lies(fach: &Path) -> Self {
        crate::ablage::lies_text(&fach.join(MEDIENLISTE)).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
    }

    fn speichere(&self, fach: &Path) -> Ergebnis<()> {
        let text = toml::to_string(self).expect("Die Liste ist immer schreibbar");
        crate::ablage::schreibe_atomar(&fach.join(MEDIENLISTE), text.as_bytes())
    }
}

/// Wo im Sicherungsordner der Stand eines Bildes liegt, den eine Sicherung
/// nennt. Bei Sicherungen ohne Stand zählt die Größe.
pub(crate) fn fundort(fach: &Path, liste: &Medienliste, m: &Mediendatei) -> Option<PathBuf> {
    let hier = fach.join(MEDIEN).join(&m.pfad);
    let groesse_passt = |p: &Path| fs::metadata(p).is_ok_and(|a| a.is_file() && a.len() == m.groesse);
    match &m.stand {
        Some(stand) => {
            if liste.staende.get(&m.pfad) == Some(stand) && hier.is_file() {
                return Some(hier);
            }
            let frueher = fach.join(FASSUNGEN).join(stand).join(&m.pfad);
            if frueher.is_file() {
                return Some(frueher);
            }
            groesse_passt(&hier).then_some(hier)
        }
        None => {
            if groesse_passt(&hier) {
                return Some(hier);
            }
            let fassungen = fs::read_dir(fach.join(FASSUNGEN)).into_iter().flatten().flatten();
            fassungen.map(|f| f.path().join(&m.pfad)).find(|p| groesse_passt(p)).or_else(|| hier.is_file().then_some(hier))
        }
    }
}

/// Holt ein Bild aus dem Sicherungsordner nach `schreibort`. Ob es dabei
/// ver- oder entschlüsselt wird, richtet sich nach `platz`, seinem
/// endgültigen Ort im Datenordner. Passt es schon, wird nur kopiert.
pub(crate) fn hole_medium(quelle: &Path, schreibort: &Path, platz: &Path) -> Ergebnis<()> {
    let ist = crate::krypto::datei_ist_verschluesselt(quelle);
    let soll = crate::krypto::schreibschluessel(platz).is_some();
    if ist == soll {
        return archiv::kopiere(quelle, schreibort);
    }
    let mut ein = std::io::BufReader::new(fs::File::open(quelle).map_err(Fehler::datei(quelle))?);
    crate::ablage::uebertrage(&mut ein, schreibort, platz).map(|_| ())
}

/// Liegt in jedem Archiv und beschreibt es.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Beleg {
    formatversion: u32,
    datenordner: String,
    pub(crate) erstellt: Timestamp,
    anlass: Anlass,
    app_version: String,
    fingerabdruck: String,
    texte: usize,
    #[serde(default)]
    pub(crate) medien: Vec<Mediendatei>,
}

/// Eine Sicherung, wie sie die Oberfläche zeigt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sicherung {
    /// Dateiname des Archivs, zugleich sein Schlüssel.
    pub datei: String,
    pub erstellt: Option<Timestamp>,
    pub anlass: Option<Anlass>,
    /// Größe des Archivs in Byte.
    pub groesse: u64,
    pub texte: usize,
    pub medien: usize,
    /// Gesetzt, wenn das Archiv nicht lesbar ist.
    pub problem: Option<String>,
    /// Wahr, wenn die Sicherung mit einem früheren Admin-Schutz
    /// verschlüsselt wurde und sich mit dem jetzigen nicht öffnen lässt.
    #[serde(default)]
    pub fremder_schutz: bool,
}

/// Was ein Sicherungslauf getan hat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lauf {
    /// Fehlt, wenn sich seit der letzten Sicherung nichts geändert hat.
    pub neu: Option<Sicherung>,
    /// So viele Bilder, Musikstücke und Videos wurden nachgetragen.
    pub medien_kopiert: usize,
    /// So viele alte Sicherungen wurden weggeräumt.
    pub entfernt: usize,
    /// So viele Bilder, Musikstücke und Videos wurden aus dem
    /// Sicherungsordner entfernt, weil keine Sicherung sie mehr braucht.
    pub medien_entfernt: usize,
}

fn ist_archivname(name: &str) -> bool {
    name.starts_with(VORSATZ) && name.ends_with(".zip") && !name.contains(['/', '\\'])
}

pub(crate) fn lies_beleg(archiv: &Path) -> Ergebnis<Beleg> {
    let unlesbar = |grund: String| Fehler::Archiv { pfad: archiv.to_path_buf(), grund };
    let bytes = archiv::lies_eintrag(archiv, BELEG)?.ok_or_else(|| unlesbar("Der Beleg fehlt.".into()))?;
    let text = String::from_utf8(bytes).map_err(|_| unlesbar("Der Beleg ist kein Text.".into()))?;
    let beleg: Beleg = toml::from_str(&text).map_err(|e| unlesbar(e.to_string()))?;
    format::pruefe_version(beleg.formatversion)?;
    Ok(beleg)
}

/// Ob dieses Archiv mit einem anderen Schlüssel verschlüsselt wurde als
/// dem, der jetzt gilt. Ohne jetzigen Schutz ist das nie so: Dann kommt der
/// Schutz von damals beim Zurückspielen mit zurück.
pub(crate) fn hat_fremden_schutz(archiv: &Path, jetzt: Option<SchluesselId>) -> bool {
    let Some(jetzt) = jetzt else { return false };
    let damals = archiv::lies_eintrag(archiv, crate::schutz::DATEI).ok().flatten().and_then(|b| String::from_utf8(b).ok()).and_then(|t| crate::schutz::schluessel_in(&t));
    matches!(damals, Some((id, true)) if id != jetzt)
}

fn beschreibe(archiv: &Path, schluessel: Option<SchluesselId>) -> Sicherung {
    let datei = archiv.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let groesse = fs::metadata(archiv).map(|m| m.len()).unwrap_or(0);
    match lies_beleg(archiv) {
        Ok(b) => Sicherung {
            datei,
            erstellt: Some(b.erstellt),
            anlass: Some(b.anlass),
            groesse,
            texte: b.texte,
            medien: b.medien.len(),
            problem: None,
            fremder_schutz: hat_fremden_schutz(archiv, schluessel),
        },
        Err(fehler) => Sicherung { datei, erstellt: None, anlass: None, groesse, texte: 0, medien: 0, problem: Some(fehler.to_string()), fremder_schutz: false },
    }
}

/// Wonach Archive geordnet werden: Zeitstempel im Namen, dann die Nummer,
/// die zwei Sicherungen derselben Sekunde unterscheidet.
fn reihenfolge(name: &str) -> (String, u32) {
    let stamm = name.strip_suffix(".zip").unwrap_or(name);
    match stamm.rsplit_once(" (").and_then(|(vorn, nr)| nr.strip_suffix(')').and_then(|nr| nr.parse().ok()).map(|nr: u32| (vorn, nr))) {
        Some((vorn, nr)) => (vorn.to_string(), nr),
        None => (stamm.to_string(), 1),
    }
}

/// Wonach Archive geordnet werden: erst die Zeit im Namen, dann die Zeit,
/// zu der die Datei geschrieben wurde, zuletzt die Nummer. So stehen auch
/// mehrere Sicherungen derselben Sekunde in der richtigen Reihenfolge.
fn rang(pfad: &Path) -> (String, Option<std::time::SystemTime>, u32) {
    let (stamm, nr) = reihenfolge(&pfad.file_name().unwrap_or_default().to_string_lossy());
    let stempel: String = stamm.strip_prefix(VORSATZ).unwrap_or(&stamm).chars().take(15).collect();
    (stempel, fs::metadata(pfad).and_then(|m| m.modified()).ok(), nr)
}

/// Der Pfad ab `basis`, mit `/` getrennt, falls `pfad` darin liegt.
fn rel_in(basis: &Path, pfad: &Path) -> Option<String> {
    let rel = pfad.strip_prefix(basis).ok()?;
    Some(rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
}

impl Datenordner {
    /// Der Unterordner des Sicherungsordners für diesen Datenordner.
    pub(crate) fn sicherungsfach(&self, basis: &Path) -> Ergebnis<PathBuf> {
        let kennung = self.kennung().ok_or(Fehler::NichtsZuSichern)?;
        let sauber: String = kennung.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        if sauber.is_empty() {
            return Err(Fehler::NichtsZuSichern);
        }
        Ok(basis.join(format!("daten-{sauber}")))
    }

    /// Der Unterordner des Sicherungsordners für diesen Datenordner, falls es ihn schon gibt.
    pub fn sicherungsfach_pfad(&self, basis: &Path) -> Option<PathBuf> {
        self.sicherungsfach(basis).ok().filter(|p| p.is_dir())
    }

    /// Alle Dateien des Datenordners außer dem Sicherungsordner selbst,
    /// falls der darin liegt.
    pub(crate) fn dateien_zum_sichern(&self, basis: &Path) -> Ergebnis<Vec<Datei>> {
        let innen = rel_in(&self.wurzel, basis).filter(|rel| !rel.is_empty());
        archiv::sammle(&self.wurzel, &|rel| innen.as_deref() == Some(rel))
    }

    fn archive(&self, basis: &Path) -> Vec<PathBuf> {
        let Ok(fach) = self.sicherungsfach(basis) else { return Vec::new() };
        let mut liste: Vec<PathBuf> = fs::read_dir(fach)
            .map(|e| e.flatten().map(|e| e.path()).filter(|p| p.is_file() && ist_archivname(&p.file_name().unwrap_or_default().to_string_lossy())).collect())
            .unwrap_or_default();
        // Der Name beginnt mit Datum und Uhrzeit, also steht das Neueste oben.
        liste.sort_by_cached_key(|p| std::cmp::Reverse(rang(p)));
        liste
    }

    /// Die vorhandenen Sicherungen, die neueste zuerst.
    pub fn sicherungen(&self, basis: &Path) -> Vec<Sicherung> {
        let schluessel = self.schluessel_kennung();
        self.archive(basis).iter().map(|p| beschreibe(p, schluessel)).collect()
    }

    /// Entfernt aus den Ordnern `medien` und `fassungen` alles, was in
    /// keiner verbliebenen Sicherung mehr vorkommt. Ist eine Sicherung nicht
    /// lesbar, bleibt vorsichtshalber alles liegen.
    fn raeume_medien_auf(&self, basis: &Path) -> usize {
        let Ok(fach) = self.sicherungsfach(basis) else { return 0 };
        // Je Bild die Stände, die eine Sicherung braucht. Sicherungen ohne
        // Stand nennen nur die Größe.
        let mut mit_stand: HashSet<(String, String)> = HashSet::new();
        let mut ohne_stand: HashSet<(String, u64)> = HashSet::new();
        for archiv in self.archive(basis) {
            match lies_beleg(&archiv) {
                Ok(beleg) => {
                    for m in beleg.medien {
                        match m.stand {
                            Some(s) => mit_stand.insert((m.pfad, s)),
                            None => ohne_stand.insert((m.pfad, m.groesse)),
                        };
                    }
                }
                Err(_) => return 0,
            }
        }
        let rel_ohne: HashSet<&str> = ohne_stand.iter().map(|(p, _)| p.as_str()).collect();
        let rel_mit: HashSet<&str> = mit_stand.iter().map(|(p, _)| p.as_str()).collect();
        let mut liste = Medienliste::lies(&fach);
        let mut entfernt = 0;

        let ordner = fach.join(MEDIEN);
        let Ok(vorhanden) = archiv::sammle(&ordner, &|_| false) else { return 0 };
        for d in &vorhanden {
            let stand = liste.staende.get(&d.rel).cloned();
            let gebraucht = stand.as_ref().is_some_and(|s| mit_stand.contains(&(d.rel.clone(), s.clone())))
                || rel_ohne.contains(d.rel.as_str())
                || (stand.is_none() && rel_mit.contains(d.rel.as_str()));
            if !gebraucht && crate::platte::remove_file(&d.pfad).is_ok() {
                liste.staende.remove(&d.rel);
                entfernt += 1;
            }
        }
        // Gesichert wird immer nur einmal zur selben Zeit. Was jetzt noch
        // als halbe Kopie herumliegt, stammt von einem Abbruch.
        entfernt += entferne_reste(&ordner);
        entferne_leere_ordner(&ordner);

        let fassungen = fach.join(FASSUNGEN);
        for stand_ordner in fs::read_dir(&fassungen).into_iter().flatten().flatten() {
            let stand = stand_ordner.file_name().to_string_lossy().into_owned();
            let Ok(dateien) = archiv::sammle(&stand_ordner.path(), &|_| false) else { continue };
            for d in dateien {
                let gebraucht = mit_stand.contains(&(d.rel.clone(), stand.clone())) || (stand.starts_with("alt-") && ohne_stand.contains(&(d.rel.clone(), d.groesse)));
                if !gebraucht && crate::platte::remove_file(&d.pfad).is_ok() {
                    entfernt += 1;
                }
            }
            entfernt += entferne_reste(&stand_ordner.path());
        }
        entferne_leere_ordner(&fassungen);
        let _ = liste.speichere(&fach);
        entfernt
    }

    /// Legt eine Sicherung an. Die Regeln sagen, wie viele Sicherungen
    /// danach höchstens übrig sind und ob Videos dazugehören.
    pub fn sichere(&self, basis: &Path, anlass: Anlass, regeln: &Sicherungseinstellung) -> Ergebnis<Lauf> {
        self.sichere_mit(basis, anlass, regeln, None, &[])
    }

    /// Wie [`Datenordner::sichere`]. Solange die Texte gelesen und gepackt
    /// werden, hält die Sicherung `schreibsperre`, damit niemand mitten
    /// hinein schreibt. Die Archive in `schonen` räumt sie nie weg, auch
    /// wenn sie zu den ältesten gehören.
    pub fn sichere_mit(
        &self,
        basis: &Path,
        anlass: Anlass,
        regeln: &Sicherungseinstellung,
        schreibsperre: Option<&std::sync::Mutex<()>>,
        schonen: &[PathBuf],
    ) -> Ergebnis<Lauf> {
        let behalten = regeln.behalten;
        // Ein von Hand zusammengestellter Datenordner hat noch keine
        // Erkennungsdatei. Liegt schon etwas darin, bekommt er sie jetzt,
        // damit auch er gesichert wird.
        let hat_inhalt = fs::read_dir(&self.wurzel).map(|mut inhalt| inhalt.next().is_some()).unwrap_or(false);
        if hat_inhalt && self.kennung().is_none() {
            self.stelle_wurzel_sicher()?;
        }
        let fach = self.sicherungsfach(basis)?;
        let medien: Vec<Datei> = self
            .dateien_zum_sichern(basis)?
            .into_iter()
            .filter(|d| !d.ist_text())
            .filter(|d| regeln.videos || !ist_video(&d.rel))
            .collect();

        // Erst die Medien, damit der Beleg nur nennt, was wirklich gesichert
        // ist. Das braucht keine Sperre: Ein Bild wird immer als Ganzes ersetzt.
        let mut liste = Medienliste::lies(&fach);
        let mut medien_kopiert = 0;
        for d in &medien {
            let stand = stand_von(d.groesse, d.geaendert);
            let ziel = fach.join(MEDIEN).join(&d.rel);
            let angaben = fs::metadata(&ziel).ok().filter(|a| a.is_file());
            match (liste.staende.get(&d.rel), &angaben) {
                (Some(bekannt), Some(_)) if *bekannt == stand => continue,
                (None, Some(z)) => {
                    // Aus einer Version ohne Liste: wie früher nach Größe und Zeit.
                    let aktuell = z.len() == d.groesse && z.modified().ok().zip(d.geaendert).is_none_or(|(z, q)| z >= q);
                    if aktuell {
                        liste.staende.insert(d.rel.clone(), stand);
                        continue;
                    }
                }
                _ => {}
            }
            if let Some(z) = &angaben {
                // Die bisherige Kopie bleibt als frühere Fassung für ältere Sicherungen.
                let alt = liste.staende.get(&d.rel).cloned().unwrap_or_else(|| format!("alt-{}", z.len()));
                let platz = fach.join(FASSUNGEN).join(&alt).join(&d.rel);
                if !platz.exists() {
                    if let Some(o) = platz.parent() {
                        crate::platte::create_dir_all(o).map_err(Fehler::datei(o))?;
                    }
                    crate::platte::rename(&ziel, &platz).map_err(Fehler::datei(&ziel))?;
                }
            }
            archiv::kopiere(&d.pfad, &ziel)?;
            liste.staende.insert(d.rel.clone(), stand);
            medien_kopiert += 1;
            if medien_kopiert % 200 == 0 {
                liste.speichere(&fach)?;
            }
        }
        if medien_kopiert > 0 || !fach.join(MEDIENLISTE).is_file() {
            crate::platte::create_dir_all(&fach).map_err(Fehler::datei(&fach))?;
            liste.speichere(&fach)?;
        }

        // Die Texte liest und packt die Sicherung, während niemand schreibt.
        let _gesperrt = schreibsperre.map(|s| s.lock().unwrap_or_else(|e| e.into_inner()));
        let texte: Vec<Datei> = self.dateien_zum_sichern(basis)?.into_iter().filter(Datei::ist_text).collect();
        let bestaendig: Vec<Datei> = texte.iter().filter(|d| !FLUECHTIG.contains(&d.rel.as_str())).cloned().collect();
        // Auch ein neues, geändertes oder entferntes Bild zählt als Änderung.
        // Sonst stünde es in keinem Beleg und würde beim Aufräumen übersehen.
        let medienliste: String = medien.iter().map(|d| format!("{}\0{}\n", d.rel, stand_von(d.groesse, d.geaendert))).collect();
        let fingerabdruck = format!("{}-{:016x}", archiv::fingerabdruck(&bestaendig)?, archiv::pruefwert(medienliste.as_bytes()));
        let bisher = self.archive(basis);
        let unveraendert = anlass.von_selbst() && bisher.first().and_then(|p| lies_beleg(p).ok()).is_some_and(|b| b.fingerabdruck == fingerabdruck);
        if unveraendert {
            return Ok(Lauf { neu: None, medien_kopiert, entfernt: 0, medien_entfernt: 0 });
        }

        let erstellt = jetzt();
        let beleg = Beleg {
            formatversion: FORMATVERSION,
            datenordner: self.kennung().unwrap_or_default(),
            erstellt,
            anlass,
            app_version: crate::APP_VERSION.to_string(),
            fingerabdruck,
            texte: texte.len(),
            medien: medien
                .iter()
                .map(|d| Mediendatei { pfad: d.rel.clone(), groesse: d.groesse, stand: Some(stand_von(d.groesse, d.geaendert)) })
                .collect(),
        };
        let stempel = erstellt.to_zoned_datetime(TimeZone::system()).strftime("%Y%m%d-%H%M%S").to_string();
        crate::platte::create_dir_all(&fach).map_err(Fehler::datei(&fach))?;
        let ziel = freier_pfad(&fach, &format!("{VORSATZ}{stempel}-{}", anlass.kuerzel()), "zip");
        let text = toml::to_string(&beleg).expect("Ein Beleg ist immer schreibbar");
        archiv::packe(&ziel, &texte, &[(BELEG, text.as_bytes())])?;
        drop(_gesperrt);
        // Selbsttest: Lässt sich das Archiv nicht vollständig lesen, zählt es nicht.
        if let Err(fehler) = archiv::pruefe(&ziel) {
            let _ = crate::platte::remove_file(&ziel);
            return Err(fehler);
        }

        let mut entfernt = 0;
        let uebrig = self.archive(basis).into_iter().filter(|p| !schonen.iter().any(|s| s == p));
        for alt in uebrig.skip(behalten.clamp(1, BEHALTEN_MAX) as usize) {
            if crate::platte::remove_file(&alt).is_ok() {
                entfernt += 1;
            }
        }
        let medien_entfernt = self.raeume_medien_auf(basis);
        Ok(Lauf { neu: Some(beschreibe(&ziel, self.schluessel_kennung())), medien_kopiert, entfernt, medien_entfernt })
    }

    fn archiv_namens(&self, basis: &Path, datei: &str) -> Ergebnis<PathBuf> {
        let pfad = self.sicherungsfach(basis).map_err(|_| Fehler::SicherungFehlt)?.join(datei);
        if ist_archivname(datei) && pfad.is_file() { Ok(pfad) } else { Err(Fehler::SicherungFehlt) }
    }

    /// Spielt eine Sicherung zurück. Vorher wird der jetzige Stand selbst
    /// gesichert, damit sich auch dieser Schritt zurücknehmen lässt. Danach
    /// entsprechen alle Texte der Sicherung, und jedes Bild, das sie nennt,
    /// hat wieder den Stand von damals. Alles wird erst in einen Nebenordner
    /// ausgepackt und dann in einem Zug getauscht; scheitert etwas, bleibt
    /// der jetzige Stand. Aus der Verwaltung der KI bleibt, was die Sicherung
    /// nicht kennt, und jede Entscheidung, die hier neuer ist. Liefert die
    /// Sicherung des Standes von vorher.
    ///
    /// Der gemeinsame Stand mit den anderen Geräten bleibt, wie er ist
    /// ([`gehoert_zum_abgleich`]): Der nächste Abgleich bringt das
    /// Zurückgespielte auf alle Geräte.
    pub fn spiele_sicherung_zurueck(&self, basis: &Path, datei: &str, regeln: &Sicherungseinstellung) -> Ergebnis<Option<Sicherung>> {
        let archiv_pfad = self.archiv_namens(basis, datei)?;
        let beleg = lies_beleg(&archiv_pfad)?;
        if hat_fremden_schutz(&archiv_pfad, self.schluessel_kennung()) {
            return Err(Fehler::FremderSchutz);
        }
        let enthalten = archiv::pruefe(&archiv_pfad)?;
        // Die gewählte Sicherung wird beim Aufräumen nie weggeräumt.
        let vorher = self.sichere_mit(basis, Anlass::Vorher, regeln, None, std::slice::from_ref(&archiv_pfad))?.neu;

        // Der Admin-Schutz von jetzt bleibt, wie er ist. Nur wenn es hier
        // gar keinen gibt, kommt der aus der Sicherung zurück, denn ohne
        // ihn ließen sich verschlüsselte Dateien daraus nicht öffnen.
        let schutz = crate::schutz::DATEI;
        let ausser: &[&str] = if self.ist_geschuetzt() { &[BELEG, schutz] } else { &[BELEG] };
        let mut entfernen: Vec<String> = self
            .dateien_zum_sichern(basis)?
            .into_iter()
            .filter(|d| d.ist_text() && !enthalten.contains(&d.rel) && d.rel != schutz && !gehoert_zum_abgleich(&d.rel))
            .map(|d| d.rel)
            .collect();
        let tausch = crate::tausch::Tausch::beginne(&self.wurzel)?;
        archiv::entpacke_strom_nach(&archiv_pfad, &self.wurzel, &tausch.neu(), &|name| !ausser.contains(&name) && !gehoert_zum_abgleich(name), &mut |_| {})?;
        let fach = self.sicherungsfach(basis)?;
        let liste = Medienliste::lies(&fach);
        for m in &beleg.medien {
            let harmlos = Path::new(&m.pfad).components().all(|c| matches!(c, std::path::Component::Normal(_)));
            if !harmlos || gehoert_zum_abgleich(&m.pfad) {
                continue;
            }
            let hier = self.wurzel.join(&m.pfad);
            let angaben = fs::metadata(&hier).ok().filter(|a| a.is_file());
            let passt = match (&m.stand, &angaben) {
                (Some(stand), Some(a)) => stand_von(a.len(), a.modified().ok()) == *stand,
                (None, Some(_)) => true,
                (_, None) => false,
            };
            if passt {
                continue;
            }
            if let Some(dort) = fundort(&fach, &liste, m) {
                hole_medium(&dort, &tausch.platz(&m.pfad), &hier)?;
            }
        }
        crate::ki::entscheidungen::behalte(self, &tausch.neu(), &mut entfernen)?;
        self.tausche_zurueckgespieltes(tausch, &entfernen)?;
        Ok(vorher)
    }

    /// Tauscht den Stand aus einer Datei ein und merkt sich, dass er auf
    /// allen Geräten gelten soll. Scheitert der Tausch, gilt das nicht.
    pub(crate) fn tausche_zurueckgespieltes(&self, tausch: crate::tausch::Tausch, entfernen: &[String]) -> Ergebnis<()> {
        let vorher = self.merke_zurueckgespielt(true);
        if let Err(f) = tausch.vollziehe(entfernen) {
            self.merke_zurueckgespielt(vorher);
            return Err(f);
        }
        self.vergiss_geraeteindex();
        Ok(())
    }

    /// Spielt eine Sicherung probehalber in einen leeren Ordner ein und
    /// vergleicht alles mit dem, was die Sicherung verspricht: Jede Textdatei
    /// muss sich auspacken und unverändert wieder lesen lassen, jedes Bild
    /// muss vollständig und lesbar im Sicherungsordner liegen. Der
    /// Datenordner bleibt dabei unberührt, der leere Ordner verschwindet
    /// danach wieder.
    pub fn probiere_sicherung(&self, basis: &Path, datei: &str) -> Ergebnis<Probe> {
        let archiv_pfad = self.archiv_namens(basis, datei)?;
        let fach = self.sicherungsfach(basis)?;
        let beleg = lies_beleg(&archiv_pfad)?;
        let leer = fach.join(format!(".probe-{}", crate::kennung::AbsatzId::neu()));
        crate::platte::create_dir_all(&leer).map_err(Fehler::datei(&leer))?;
        let ergebnis = (|| -> Ergebnis<Probe> {
            let (texte, mut abweichungen) = archiv::probe_auspacken(&archiv_pfad, &leer, &[BELEG])?;
            if texte != beleg.texte {
                abweichungen.push(format!("Die Sicherung nennt {} Textdateien, ausgepackt wurden {texte}.", beleg.texte));
            }
            let liste = Medienliste::lies(&fach);
            let mut medien = 0;
            for m in &beleg.medien {
                let Some(dort) = fundort(&fach, &liste, m) else {
                    abweichungen.push(format!("„{}“ fehlt im Sicherungsordner.", m.pfad));
                    continue;
                };
                match fs::File::open(&dort).and_then(|mut d| std::io::copy(&mut d, &mut std::io::sink())) {
                    Ok(n) if n == m.groesse => medien += 1,
                    Ok(n) => abweichungen.push(format!("„{}“ hat {n} statt {} Byte.", m.pfad, m.groesse)),
                    Err(e) => abweichungen.push(format!("„{}“ ließ sich nicht lesen ({e}).", m.pfad)),
                }
            }
            Ok(Probe { datei: datei.to_string(), texte, medien, vollstaendig: abweichungen.is_empty(), abweichungen })
        })();
        let _ = crate::platte::remove_dir_all(&leer);
        ergebnis
    }

    /// Entfernt eine einzelne Sicherung.
    pub fn loesche_sicherung(&self, basis: &Path, datei: &str) -> Ergebnis<()> {
        let pfad = self.archiv_namens(basis, datei)?;
        crate::platte::remove_file(&pfad).map_err(Fehler::datei(&pfad))?;
        self.raeume_medien_auf(basis);
        Ok(())
    }
}

/// Was eine Probe-Rücksicherung ergeben hat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Probe {
    pub datei: String,
    /// So viele Textdateien ließen sich auspacken und unverändert lesen.
    pub texte: usize,
    /// So viele Bilder, Musikstücke und Videos lagen vollständig bereit.
    pub medien: usize,
    pub vollstaendig: bool,
    pub abweichungen: Vec<String>,
}

#[cfg(test)]
mod tests {
    #[test]
    fn sichert_auch_einen_ordner_ohne_erkennungsdatei() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(&tmp.path().join("Daten"));
        let basis = tmp.path().join("Sicherungen");
        assert!(matches!(daten.sichere(&basis, Anlass::Hand, &regeln(30)), Err(Fehler::NichtsZuSichern)), "ohne Daten gibt es nichts zu sichern");
        assert!(!daten.wurzel.exists(), "dabei entsteht kein Datenordner");

        fs::create_dir_all(daten.wurzel.join("Welt")).unwrap();
        fs::write(daten.wurzel.join("Welt").join("notiz.md"), "von Hand angelegt").unwrap();
        let lauf = daten.sichere(&basis, Anlass::Start, &regeln(30)).unwrap();
        assert!(lauf.neu.is_some());
        assert!(daten.kennung().is_some(), "der Ordner hat jetzt seine Erkennungsdatei");
    }

    use super::*;
    use crate::datenordner::Art;

    #[test]
    fn sicherung_eines_frueheren_schutzes_wird_erkannt_und_nicht_eingespielt() {
        use crate::krypto::Kosten;
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let basis = tmp.path().join("Sicherungen");
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        crate::ablage::schreibe_atomar(&artikel, b"Der Kaiser von damals").unwrap();

        // Erster Schutz mit Verschlüsselung, dann eine Sicherung.
        let (erste, _) = daten.richte_schutz_ein_mit("Passwort von damals", Kosten::PROBE, Kosten::PROBE).unwrap();
        daten.schliesse_auf(&erste);
        daten.setze_verschluesselung(&erste, true, &mut |_, _| {}).unwrap();
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        assert!(!alt.fremder_schutz, "mit dem Schutz von jetzt ist sie lesbar");

        // Schutz entfernen und neu einrichten: ein neuer Schlüssel.
        daten.setze_verschluesselung(&erste, false, &mut |_, _| {}).unwrap();
        daten.entferne_schutz("Passwort von damals").unwrap();
        assert!(!daten.sicherungen(&basis)[0].fremder_schutz, "ohne Schutz käme der von damals mit zurück");
        let (zweite, _) = daten.richte_schutz_ein_mit("Passwort von heute", Kosten::PROBE, Kosten::PROBE).unwrap();
        daten.schliesse_auf(&zweite);
        crate::ablage::schreibe_atomar(&artikel, b"Der Kaiser von heute").unwrap();

        let liste = daten.sicherungen(&basis);
        assert!(liste.iter().find(|s| s.datei == alt.datei).unwrap().fremder_schutz);
        assert!(matches!(daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)), Err(Fehler::FremderSchutz)));
        assert_eq!(crate::ablage::lies_bytes(&artikel).unwrap(), b"Der Kaiser von heute", "nichts wurde angefasst");
        assert_eq!(daten.sicherungen(&basis).len(), liste.len(), "auch keine Sicherung von vorher entsteht");

        // Der beschriebene Weg: jetzigen Schutz entfernen, dann gilt das Passwort von damals.
        daten.entferne_schutz("Passwort von heute").unwrap();
        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)).unwrap();
        let wieder = daten.melde_an("Passwort von damals", None, 1_800_000_000).unwrap();
        daten.schliesse_auf(&wieder);
        assert_eq!(crate::ablage::lies_bytes(&artikel).unwrap(), b"Der Kaiser von damals");
        daten.schliesse_ab();
    }

    /// Schreibt eine erfundene Entscheidung und liefert ihre Datei.
    fn entscheidung(daten: &Datenordner, id: &str, text: &str, tag: u32) -> PathBuf {
        let ordner = crate::ki::ordner::Kiordner::neu(daten).unwrap();
        let datei = ordner.entscheidungen(&crate::kennung::Kennung::parse("bereich000001").unwrap()).join(format!("{id}.json"));
        let wann = format!("2026-12-{tag:02}T00:00:00Z");
        ordner.schreibe(&datei, &serde_json::json!({ "format": 1, "id": id, "thema": "Tore", "entscheidung": text, "status": "gilt", "erstellt": "2026-12-01T00:00:00Z", "geaendert": wann })).unwrap();
        datei
    }

    fn text_in(datei: &Path) -> String {
        crate::ki::ordner::lies::<crate::ki::entscheidungen::Entscheidung>(datei).map(|e| e.entscheidung).unwrap_or_default()
    }

    #[test]
    fn entscheidungen_ueberstehen_das_zurueckspielen() {
        let (_tmp, daten, basis) = aufbau();
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        fs::write(&artikel, "damals").unwrap();
        let geloescht = entscheidung(&daten, "entscheid0001", "von damals", 1);
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();

        fs::write(&artikel, "heute").unwrap();
        fs::remove_file(&geloescht).unwrap();
        let neu = entscheidung(&daten, "entscheid0002", "kam später", 2);
        let akte = neu.parent().unwrap().parent().unwrap().join("auftraege").join("aktea00000001.json");
        fs::create_dir_all(akte.parent().unwrap()).unwrap();
        fs::write(&akte, "{}").unwrap();
        let bytes = fs::read(&neu).unwrap();
        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)).unwrap();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "damals");
        assert_eq!(fs::read(&neu).unwrap(), bytes, "was die Sicherung nicht kennt, bleibt");
        assert_eq!(text_in(&geloescht), "von damals", "was hier fehlt, kommt zurück");
        assert_eq!(fs::read_to_string(&akte).unwrap(), "{}", "auch ein Bericht, den die Sicherung nicht kennt");
    }

    #[test]
    fn die_verwaltung_der_ki_uebersteht_das_zurueckspielen() {
        let (_tmp, daten, basis) = aufbau();
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let ki = daten.wurzel.join("ki-verwaltung");
        let lege = |rel: &str, text: &str| {
            let p = ki.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, text).unwrap();
        };
        let bekannt = ["bereiche/b/auftraege/alt.json", "bereiche/b/bildangaben.json", "profile/lektor.json"];
        bekannt.iter().for_each(|rel| lege(rel, "damals"));
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();

        bekannt.iter().for_each(|rel| lege(rel, "heute"));
        let unbekannt = ["bereiche/b/auftraege/neu.json", "bereiche/b/protokoll/neu.json", "bereiche/b/blickwinkel/neu.json", "bereiche/neu/bildangaben.json", "profile/meins.json", "profile/bilder/figur.png", "vorlagen/v.json"];
        unbekannt.iter().for_each(|rel| lege(rel, "heute"));
        let weg = welt.artikel_ordner().join("Neu.md");
        fs::write(&weg, "heute").unwrap();
        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)).unwrap();
        for rel in unbekannt {
            assert_eq!(fs::read_to_string(ki.join(rel)).unwrap(), "heute", "{rel}: kennt die Sicherung nicht");
        }
        for rel in bekannt {
            assert_eq!(fs::read_to_string(ki.join(rel)).unwrap(), "damals", "{rel}: gilt wie in der Sicherung");
        }
        assert!(!weg.exists(), "das Wiki entspricht der Sicherung");
    }

    /// Vor 0.5.0 durfte ein Arbeitsbereich so heißen wie der Ordner der KI.
    #[test]
    fn ein_arbeitsbereich_namens_ki_verwaltung_entspricht_der_sicherung() {
        let (_tmp, daten, basis) = aufbau();
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let ki = daten.wurzel.join("ki-verwaltung");
        fs::rename(&welt.ordner, &ki).unwrap();
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        let neu = ki.join("artikel").join("Neu.md");
        fs::write(&neu, "heute").unwrap();
        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)).unwrap();
        assert!(!neu.exists());
    }

    #[test]
    fn neuere_entscheidung_gilt() {
        let (_tmp, daten, basis) = aufbau();
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        entscheidung(&daten, "entscheid0001", "alt", 1);
        entscheidung(&daten, "entscheid0002", "in der Sicherung neuer", 9);
        let von_morgen = entscheidung(&daten, "entscheid0003", "alt", 1);
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        let eins = entscheidung(&daten, "entscheid0001", "hier neuer", 5);
        let zwei = entscheidung(&daten, "entscheid0002", "hier älter", 5);
        // Eine neuere App schrieb sie: Diese hier versteht nur, dass sie neuer ist.
        let text = r#"{ "format": 99, "geaendert": "2026-12-05T00:00:00Z", "ganz": "anders" }"#;
        fs::write(&von_morgen, text).unwrap();
        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)).unwrap();
        assert_eq!((text_in(&eins), text_in(&zwei)), ("hier neuer".into(), "in der Sicherung neuer".into()));
        assert_eq!(fs::read_to_string(&von_morgen).unwrap(), text);
    }

    #[test]
    fn beschaedigte_entscheidung_kommt_aus_der_sicherung() {
        let (_tmp, daten, basis) = aufbau();
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let eins = entscheidung(&daten, "entscheid0001", "heil", 1);
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        fs::write(&eins, "{ kaputt").unwrap();
        // Diese kennt die Sicherung nicht. Sie bleibt liegen, vielleicht lässt sie sich noch retten.
        let zwei = eins.with_file_name("entscheid0002.json");
        fs::write(&zwei, "{ auch kaputt").unwrap();
        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)).unwrap();
        assert_eq!((text_in(&eins).as_str(), fs::read_to_string(&zwei).unwrap().as_str()), ("heil", "{ auch kaputt"));
    }

    #[test]
    fn behaltene_entscheidung_wird_mit_fremdem_schutz_verschluesselt() {
        use crate::krypto::{Kosten, datei_ist_verschluesselt};
        let (_tmp, daten, basis) = aufbau();
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let eins = entscheidung(&daten, "entscheid0001", "geschützt", 1);
        let (anmeldung, _) = daten.richte_schutz_ein_mit("Rabe mit Krone 1252", Kosten::PROBE, Kosten::PROBE).unwrap();
        daten.schliesse_auf(&anmeldung);
        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        daten.setze_verschluesselung(&anmeldung, false, &mut |_, _| {}).unwrap();
        daten.entferne_schutz("Rabe mit Krone 1252").unwrap();
        daten.schliesse_ab();
        let neu = entscheidung(&daten, "entscheid0002", "offen geschrieben", 2);
        assert!(!datei_ist_verschluesselt(&neu));

        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)).unwrap();
        assert!(daten.ist_geschuetzt() && neu.is_file());
        // So macht es auch die Hülle beim Anmelden.
        let wieder = daten.melde_an("Rabe mit Krone 1252", None, 1_800_000_000).unwrap();
        daten.schliesse_auf(&wieder);
        assert!(wieder.umstellung, "die Anmeldung weiß, dass noch etwas offen daliegt");
        daten.setze_verschluesselung(&wieder, true, &mut |_, _| {}).unwrap();
        assert!(datei_ist_verschluesselt(&neu) && datei_ist_verschluesselt(&eins));
        assert_eq!((text_in(&neu), text_in(&eins)), ("offen geschrieben".into(), "geschützt".into()));
        assert!(!daten.melde_an("Rabe mit Krone 1252", None, 1_800_000_100).unwrap().umstellung);

        // Gesperrt lässt sich nicht vergleichen: Die hiesige Fassung bleibt.
        let bytes = { entscheidung(&daten, "entscheid0001", "neuer", 7); fs::read(&eins).unwrap() };
        daten.schliesse_ab();
        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(30)).unwrap();
        assert!(datei_ist_verschluesselt(&eins) && datei_ist_verschluesselt(&neu));
        assert!(fs::read(&eins).unwrap() == bytes);
    }

    #[test]
    fn sicherung_vor_einem_update_entsteht_immer() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let basis = tmp.path().join("Sicherungen");
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        daten.sichere(&basis, Anlass::Start, &regeln(30)).unwrap().neu.unwrap();
        let update = daten.sichere(&basis, Anlass::Update, &regeln(30)).unwrap().neu.expect("auch ohne Änderung");
        assert_eq!(update.anlass, Some(Anlass::Update));
        assert!(update.datei.ends_with("-update.zip"), "{}", update.datei);
    }

    #[test]
    fn nutzungszeit_allein_loest_keine_sicherung_aus() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let basis = tmp.path().join("Sicherungen");
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        daten.sichere(&basis, Anlass::Start, &regeln(30)).unwrap().neu.unwrap();
        daten.zaehle_nutzung("2026-12-14T18:00:00Z".parse().unwrap(), "2026-12-14", 60, None).unwrap();
        assert!(daten.sichere(&basis, Anlass::Schliessen, &regeln(30)).unwrap().neu.is_none());
        let hand = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        assert!(archiv::pruefe(&basis.join(format!("daten-{}", daten.kennung().unwrap())).join(&hand.datei)).unwrap().iter().any(|n| n == "nutzung.toml"), "gesichert wird sie trotzdem");
    }

    fn regeln(behalten: u32) -> Sicherungseinstellung {
        Sicherungseinstellung { behalten, ..Default::default() }
    }

    #[test]
    fn reste_einer_abgebrochenen_sicherung_verschwinden() {
        let (_tmp, daten, basis) = aufbau();
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let bereich = welt.ordner.join("medien");
        fs::create_dir_all(&bereich).unwrap();
        fs::write(bereich.join("Karte.png"), b"bild").unwrap();
        daten.sichere(&basis, Anlass::Hand, &regeln(5)).unwrap();
        let ordner = daten.sicherungsfach(&basis).unwrap().join(MEDIEN).join("Welt").join("medien");
        let rest = ordner.join(".Film.mp4.ab12cd.tmp");
        fs::write(&rest, b"halbe Kopie").unwrap();

        fs::write(bereich.join("Wappen.png"), b"zweites bild").unwrap();
        let lauf = daten.sichere(&basis, Anlass::Hand, &regeln(5)).unwrap();
        assert_eq!(lauf.medien_entfernt, 1, "die halbe Kopie zählt als entfernt");
        assert!(!rest.exists());
        assert!(ordner.join("Karte.png").exists() && ordner.join("Wappen.png").exists());
    }

    #[test]
    fn medien_werden_aufgeraeumt_und_videos_lassen_sich_ausnehmen() {
        let (_tmp, daten, basis) = aufbau();
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let medien = welt.ordner.join("medien");
        fs::create_dir_all(medien.join("karten")).unwrap();
        fs::write(medien.join("karten").join("alt.png"), b"alte karte").unwrap();
        fs::write(medien.join("bleibt.png"), b"bleibt").unwrap();
        fs::write(medien.join("film.MP4"), b"ein video").unwrap();
        let fach_medien = |daten: &Datenordner| daten.sicherungsfach(&basis).unwrap().join(MEDIEN).join("Welt").join("medien");

        let erster = daten.sichere(&basis, Anlass::Hand, &regeln(5)).unwrap();
        assert_eq!((erster.medien_kopiert, erster.medien_entfernt), (3, 0));
        assert!(fach_medien(&daten).join("film.MP4").is_file());

        fs::write(medien.join("neu.png"), b"neu").unwrap();
        assert_eq!(daten.sichere(&basis, Anlass::Hand, &regeln(5)).unwrap().medien_kopiert, 1);

        // Das alte Bild verschwindet aus den Daten. Solange eine Sicherung es
        // noch kennt, bleibt es im Sicherungsordner.
        fs::remove_file(medien.join("karten").join("alt.png")).unwrap();
        let ohne_videos = Sicherungseinstellung { videos: false, ..regeln(5) };
        for _ in 0..4 {
            assert_eq!(daten.sichere(&basis, Anlass::Hand, &ohne_videos).unwrap().medien_entfernt, 0);
        }
        assert!(fach_medien(&daten).join("karten").join("alt.png").is_file());
        assert!(fach_medien(&daten).join("film.MP4").is_file());

        // Mit der nächsten Sicherung fällt die letzte heraus, die beides kannte. Jetzt
        // kennt keine mehr das alte Bild oder das Video: Beides wird weggeräumt.
        let lauf = daten.sichere(&basis, Anlass::Hand, &ohne_videos).unwrap();
        assert_eq!(lauf.entfernt, 1);
        assert_eq!(lauf.medien_entfernt, 2);
        assert!(!fach_medien(&daten).join("karten").exists(), "auch der leere Ordner ist weg");
        assert!(!fach_medien(&daten).join("film.MP4").exists());
        assert!(fach_medien(&daten).join("bleibt.png").is_file() && fach_medien(&daten).join("neu.png").is_file());
        assert!(medien.join("film.MP4").is_file(), "in den Daten selbst bleibt das Video");

        // Ein unlesbares Archiv: Vorsichtshalber wird nichts aufgeräumt.
        fs::remove_file(medien.join("neu.png")).unwrap();
        fs::write(daten.sicherungsfach(&basis).unwrap().join("sicherung-20990101-000000-hand.zip"), b"kein zip").unwrap();
        for _ in 0..6 {
            assert_eq!(daten.sichere(&basis, Anlass::Hand, &regeln(5)).unwrap().medien_entfernt, 0);
        }
    }

    #[test]
    fn ein_neues_bild_allein_loest_eine_sicherung_aus() {
        let (_tmp, daten, basis) = aufbau();
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        assert!(daten.sichere(&basis, Anlass::Start, &regeln(5)).unwrap().neu.is_some());
        assert!(daten.sichere(&basis, Anlass::Start, &regeln(5)).unwrap().neu.is_none());
        fs::create_dir_all(welt.ordner.join("medien")).unwrap();
        fs::write(welt.ordner.join("medien").join("neu.png"), b"neu").unwrap();
        let lauf = daten.sichere(&basis, Anlass::Schliessen, &regeln(5)).unwrap();
        assert!(lauf.neu.is_some_and(|s| s.medien == 1), "sonst stünde das Bild in keinem Beleg");
        assert!(daten.sichere(&basis, Anlass::Start, &regeln(5)).unwrap().neu.is_none());
    }

    #[test]
    fn zurueckspielen_laesst_den_admin_schutz_in_ruhe() {
        let (_tmp, daten, basis) = aufbau();
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        fs::write(&artikel, "ohne Schutz").unwrap();
        let ohne = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();

        let kosten = crate::krypto::Kosten::PROBE;
        daten.richte_schutz_ein_mit("Erstes Passwort 1", kosten, kosten).unwrap();
        fs::write(&artikel, "mit Schutz").unwrap();
        let mit = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        daten.aendere_passwort("Erstes Passwort 1", "Zweites Passwort 2").unwrap();
        // Die Anmeldung allein löst beim Start keine neue Sicherung aus.
        assert!(daten.sichere(&basis, Anlass::Start, &regeln(30)).unwrap().neu.is_none());

        // Zurück auf den Stand ohne Schutz: Der Schutz bleibt trotzdem.
        daten.spiele_sicherung_zurueck(&basis, &ohne.datei, &regeln(30)).unwrap();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "ohne Schutz");
        assert!(daten.melde_an("Zweites Passwort 2", None, 0).is_ok());
        // Zurück auf den Stand mit altem Passwort: Es gilt weiter das neue.
        daten.spiele_sicherung_zurueck(&basis, &mit.datei, &regeln(30)).unwrap();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "mit Schutz");
        assert!(daten.melde_an("Zweites Passwort 2", None, 0).is_ok());
        assert!(matches!(daten.melde_an("Erstes Passwort 1", None, 0), Err(Fehler::FalschesPasswort)));
    }

    fn aufbau() -> (tempfile::TempDir, Datenordner, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Kaiserreich"));
        let basis = tmp.path().join("Sicherungen");
        (tmp, daten, basis)
    }

    #[test]
    fn sichern_aendern_und_zurueckspielen() {
        let (_tmp, daten, basis) = aufbau();
        assert!(matches!(daten.sichere(&basis, Anlass::Start, &regeln(30)), Err(Fehler::NichtsZuSichern)));
        assert!(!basis.exists(), "ohne Daten entsteht auch kein Sicherungsordner");

        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        let karte = welt.ordner.join("medien").join("Karte.png");
        fs::write(&artikel, "erste Fassung").unwrap();
        fs::write(&karte, b"karte").unwrap();

        let erster = daten.sichere(&basis, Anlass::Start, &regeln(30)).unwrap();
        let sicherung = erster.neu.expect("die erste Sicherung entsteht immer");
        assert_eq!((sicherung.anlass, sicherung.medien, erster.medien_kopiert), (Some(Anlass::Start), 1, 1));
        assert!(sicherung.texte >= 3 && sicherung.problem.is_none());
        assert_eq!(daten.sicherungen(&basis).len(), 1);

        // Nichts geändert: Beim Schließen entsteht keine zweite Sicherung.
        let zweiter = daten.sichere(&basis, Anlass::Schliessen, &regeln(30)).unwrap();
        assert_eq!((zweiter.neu, zweiter.medien_kopiert), (None, 0));
        // Von Hand entsteht trotzdem eine.
        assert!(daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.is_some());

        // Danach geht einiges kaputt.
        fs::write(&artikel, "verdorben").unwrap();
        fs::write(welt.artikel_ordner().join("Neu.md"), "kam später").unwrap();
        fs::remove_file(&karte).unwrap();
        let spaeter = daten.lege_arbeitsbereich_an("Später", Art::Kampagne).unwrap();

        let vorher = daten.spiele_sicherung_zurueck(&basis, &sicherung.datei, &regeln(30)).unwrap().unwrap();
        assert_eq!(vorher.anlass, Some(Anlass::Vorher));
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "erste Fassung");
        assert!(!welt.artikel_ordner().join("Neu.md").exists());
        assert_eq!(fs::read(&karte).unwrap(), b"karte", "das fehlende Bild kommt aus dem Medienordner zurück");
        let namen: Vec<String> = daten.arbeitsbereiche().unwrap().iter().map(|e| e.ergebnis.as_ref().unwrap().angaben.name.clone()).collect();
        assert_eq!(namen, ["Welt"]);

        // Auch das Zurückspielen lässt sich zurücknehmen.
        daten.spiele_sicherung_zurueck(&basis, &vorher.datei, &regeln(30)).unwrap();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "verdorben");
        assert!(daten.arbeitsbereich(&spaeter.angaben.id.to_string()).is_ok());
    }

    /// Der gemeinsame Stand mit den anderen Geräten und der Cloud beschreibt
    /// den Server, nicht die Daten: Er kommt nicht zurück und verschwindet nicht.
    #[test]
    fn der_gemeinsame_stand_bleibt_beim_zurueckspielen_und_einspielen() {
        for einspielen in [false, true] {
            let (_tmp, daten, basis) = aufbau();
            let datei = |rel: &str| daten.wurzel.join(rel);
            let schreibe = |rel: &str, t: &str| {
                fs::create_dir_all(datei(rel).parent().unwrap()).unwrap();
                fs::write(datei(rel), t).unwrap();
            };
            let stand = |v: u32| format!(r#"{{"version":{v},"dateien":{{}}}}"#);
            schreibe("geraete/basis.json", &stand(1));
            schreibe("geraete/index.json", "{}");
            schreibe("geraete/konflikte.json", "[]");
            schreibe("cloud/basis.json", "alt");
            schreibe("cloud/privat.json", "damals");
            let regeln = Sicherungseinstellung::default();
            let sicherung = daten.sichere(&basis, Anlass::Hand, &regeln).unwrap().neu.unwrap();
            schreibe("geraete/basis.json", &stand(7));
            schreibe("geraete/ersetzt.json", "[]");
            schreibe("cloud/basis.json", "neu");
            schreibe("cloud/privat.json", "heute");
            fs::remove_file(datei("geraete/konflikte.json")).unwrap();
            if einspielen {
                let archiv = daten.sicherungsfach(&basis).unwrap().join(&sicherung.datei);
                daten.spiele_ein(&archiv, &basis, &regeln, &std::sync::atomic::AtomicBool::new(false), &mut |_, _, _| {}).unwrap();
            } else {
                daten.spiele_sicherung_zurueck(&basis, &sicherung.datei, &regeln).unwrap();
            }
            let b = daten.geraetebasis();
            assert_eq!((b.version, b.zurueckgespielt), (7, true));
            assert!(datei("geraete/ersetzt.json").is_file() && !datei("geraete/konflikte.json").exists());
            assert_eq!(fs::read_to_string(datei("cloud/basis.json")).unwrap(), "neu");
            assert_eq!(fs::read_to_string(datei("cloud/privat.json")).unwrap(), "damals");
        }
    }

    #[test]
    fn alte_sicherungen_werden_weggeraeumt() {
        let (_tmp, daten, basis) = aufbau();
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        for _ in 0..7 {
            daten.sichere(&basis, Anlass::Hand, &regeln(5)).unwrap();
        }
        let liste = daten.sicherungen(&basis);
        assert_eq!(liste.len(), 5);
        assert!(liste.windows(2).all(|p| p[0].erstellt >= p[1].erstellt), "die neueste steht oben");

        daten.loesche_sicherung(&basis, &liste[0].datei).unwrap();
        assert_eq!(daten.sicherungen(&basis).len(), 4);
        for boese in ["../x.zip", "sicherung-../../x.zip", "einstellungen.toml", ""] {
            assert!(matches!(daten.loesche_sicherung(&basis, boese), Err(Fehler::SicherungFehlt)), "{boese}");
            assert!(matches!(daten.spiele_sicherung_zurueck(&basis, boese, &regeln(30)), Err(Fehler::SicherungFehlt)), "{boese}");
        }
    }

    #[test]
    fn sicherungsordner_im_datenordner_und_kaputtes_archiv() {
        let (_tmp, daten, _) = aufbau();
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let basis = daten.wurzel.join("Sicherungen");
        let erste = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        fs::write(daten.wurzel.join("notiz.md"), "x").unwrap();
        let zweite = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        assert_eq!(zweite.texte, erste.texte + 1, "Sicherungen sichern sich nicht gegenseitig");
        assert!(!basis.join(format!("daten-{}", daten.kennung().unwrap())).join(MEDIEN).exists());

        let fach = daten.sicherungsfach(&basis).unwrap();
        fs::write(fach.join("sicherung-20990101-000000-hand.zip"), b"kein zip").unwrap();
        let liste = daten.sicherungen(&basis);
        assert!(liste[0].problem.is_some(), "ein kaputtes Archiv wird gemeldet");
        assert!(matches!(daten.spiele_sicherung_zurueck(&basis, &liste[0].datei, &regeln(30)), Err(Fehler::Archiv { .. })));
        assert!(daten.wurzel.join("notiz.md").is_file(), "ein kaputtes Archiv verändert nichts");
        // Die kaputte zählt nicht als „unverändert“: Der nächste Start sichert trotzdem.
        assert!(daten.sichere(&basis, Anlass::Start, &regeln(30)).unwrap().neu.is_some());
    }

    #[test]
    fn standardordner_je_nach_ort() {
        let u = Umgebung { vorgabe: None, exe_ordner: Some("S:/App".into()), merkdatei: None, dokumente: Some("C:/Nutzer/Dokumente".into()) };
        let ort = |pfad: &str, art| Datenort { pfad: pfad.into(), art };
        assert_eq!(standard_sicherungsordner(&u, &ort("S:/App/Kaiserreich-Daten", Ortsart::Stick)), PathBuf::from("S:/App").join(STANDARD_ORDNER));
        assert_eq!(standard_sicherungsordner(&u, &ort("C:/Nutzer/Dokumente/Kaiserreich", Ortsart::Standard)), PathBuf::from("C:/Nutzer/Dokumente").join(STANDARD_ORDNER));
        assert_eq!(standard_sicherungsordner(&u, &ort("D:/Welten", Ortsart::Gewaehlt)), PathBuf::from("C:/Nutzer/Dokumente").join(STANDARD_ORDNER));
        assert_eq!(standard_sicherungsordner(&u, &ort("T:/probe", Ortsart::Vorgabe)), PathBuf::from("T:/probe-Sicherungen"));
        let e = Sicherungseinstellung { behalten: 1, ordner: Some("relativ/ordner".into()), ..Default::default() }.bereinigt();
        assert_eq!((e.behalten, e.ordner), (BEHALTEN_MIN, None));
    }

    // ---------- Fehlerblock A1 ----------

    /// Alle Dateien des Datenordners mit Inhalt, ohne den Ordner der App.
    fn unterschiede(a: &std::collections::BTreeMap<String, Vec<u8>>, b: &std::collections::BTreeMap<String, Vec<u8>>) -> Vec<String> {
        let mut aus: Vec<String> = a.keys().chain(b.keys()).filter(|k| a.get(*k) != b.get(*k)).cloned().collect();
        aus.dedup();
        aus
    }

    fn schnappschuss(daten: &Datenordner) -> std::collections::BTreeMap<String, Vec<u8>> {
        archiv::sammle(&daten.wurzel, &|rel| rel == ".app" || rel.starts_with(".app/"))
            .unwrap()
            .into_iter()
            .map(|d| (d.rel.clone(), fs::read(&d.pfad).unwrap()))
            .collect()
    }

    fn welt_mit_karte(daten: &Datenordner) -> (PathBuf, PathBuf) {
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        let karte = welt.ordner.join("medien").join("Karte.png");
        fs::create_dir_all(karte.parent().unwrap()).unwrap();
        fs::write(&artikel, "erste Fassung").unwrap();
        fs::write(&karte, b"alte karte").unwrap();
        (artikel, karte)
    }

    /// B-10: Eine Sicherung behält ihre Bilder, auch wenn sich ein Bild
    /// später ändert, gleich ob mit anderer oder gleicher Größe.
    #[test]
    fn alte_sicherung_behaelt_das_alte_bild() {
        let (_tmp, daten, basis) = aufbau();
        let (artikel, karte) = welt_mit_karte(&daten);
        let erste = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();

        fs::write(&karte, b"ganz neue, groessere karte").unwrap();
        fs::write(&artikel, "zweite Fassung").unwrap();
        let zweite = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        // Gleiche Größe, anderer Inhalt: Auch das ist eine eigene Fassung.
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&karte, b"GANZ NEUE, GROESSERE KARTE").unwrap();
        fs::write(&artikel, "dritte Fassung").unwrap();
        daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();

        for (s, text, bild) in [(&erste, "erste Fassung", &b"alte karte"[..]), (&zweite, "zweite Fassung", &b"ganz neue, groessere karte"[..])] {
            assert!(daten.probiere_sicherung(&basis, &s.datei).unwrap().vollstaendig);
            daten.spiele_sicherung_zurueck(&basis, &s.datei, &regeln(30)).unwrap();
            assert_eq!(fs::read_to_string(&artikel).unwrap(), text);
            assert_eq!(fs::read(&karte).unwrap(), bild, "die Sicherung bringt ihr eigenes Bild zurück");
        }
    }

    /// Abnahme: Ist der Datenträger beim Zurückspielen voll, bleibt der
    /// vorige Stand ganz erhalten, egal an welcher Stelle es scheitert.
    #[test]
    fn voller_datentraeger_beim_zurueckspielen_laesst_alles_wie_es_war() {
        let (_tmp, daten, basis) = aufbau();
        let (artikel, karte) = welt_mit_karte(&daten);
        let welt = artikel.parent().unwrap().to_path_buf();
        fs::write(welt.join("Zweiter.md"), "bleibt in der Sicherung").unwrap();
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(50)).unwrap().neu.unwrap();
        fs::write(&artikel, "verdorben").unwrap();
        fs::remove_file(welt.join("Zweiter.md")).unwrap();
        fs::write(welt.join("Neu.md"), "kam später").unwrap();
        fs::write(&karte, b"neue karte mit anderer groesse").unwrap();
        let vorher = schnappschuss(&daten);

        let mut gescheitert = 0;
        for n in 0.. {
            crate::ablage::scheitere_nach(Some(n));
            let ergebnis = daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(50));
            crate::ablage::scheitere_nach(None);
            match ergebnis {
                Err(_) => {
                    gescheitert += 1;
                    assert_eq!(unterschiede(&vorher, &schnappschuss(&daten)), Vec::<String>::new(), "nach {n} Schreibvorgängen voll: nichts darf sich ändern");
                }
                Ok(_) => break,
            }
            assert!(n < 500, "das Zurückspielen muss irgendwann gelingen");
        }
        assert!(gescheitert > 3, "die Probe hat mehrere Stellen getroffen");
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "erste Fassung");
        assert_eq!(fs::read(&karte).unwrap(), b"alte karte");
        assert!(!welt.join("Neu.md").exists() && welt.join("Zweiter.md").exists());
    }

    /// B-11: Räumt die Sicherung vor dem Zurückspielen alte Sicherungen
    /// weg, bleibt die gewählte trotzdem stehen.
    #[test]
    fn die_gewaehlte_sicherung_wird_nie_weggeraeumt() {
        let (_tmp, daten, basis) = aufbau();
        let (artikel, _) = welt_mit_karte(&daten);
        let alt = daten.sichere(&basis, Anlass::Hand, &regeln(BEHALTEN_MIN)).unwrap().neu.unwrap();
        for i in 1..BEHALTEN_MIN {
            fs::write(&artikel, format!("Fassung {i}")).unwrap();
            daten.sichere(&basis, Anlass::Hand, &regeln(BEHALTEN_MIN)).unwrap();
        }
        assert!(daten.sicherungen(&basis).iter().any(|s| s.datei == alt.datei), "noch ist die älteste da");
        fs::write(&artikel, "ganz neu").unwrap();
        daten.spiele_sicherung_zurueck(&basis, &alt.datei, &regeln(BEHALTEN_MIN)).unwrap();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "erste Fassung");
        assert!(daten.sicherungen(&basis).iter().any(|s| s.datei == alt.datei), "die gewählte überlebt das Aufräumen");
    }

    /// Z-02: Die Probe-Rücksicherung meldet eine heile Sicherung als
    /// vollständig und findet, was fehlt oder verändert ist.
    #[test]
    fn probe_findet_jede_abweichung() {
        let (_tmp, daten, basis) = aufbau();
        let (_, karte) = welt_mit_karte(&daten);
        fs::write(karte.with_file_name("Wappen.png"), b"wappen").unwrap();
        let s = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        let vorher = schnappschuss(&daten);

        let probe = daten.probiere_sicherung(&basis, &s.datei).unwrap();
        assert!(probe.vollstaendig && probe.abweichungen.is_empty(), "{:?}", probe.abweichungen);
        assert_eq!(probe.medien, 2);
        assert!(probe.texte >= 3);

        let fach = daten.sicherungsfach(&basis).unwrap();
        let medien = fach.join(MEDIEN).join("Welt/medien");
        fs::remove_file(medien.join("Wappen.png")).unwrap();
        fs::write(medien.join("Karte.png"), b"falsche Groesse").unwrap();
        let probe = daten.probiere_sicherung(&basis, &s.datei).unwrap();
        assert!(!probe.vollstaendig);
        assert!(probe.abweichungen.iter().any(|a| a.contains("Wappen.png")), "{:?}", probe.abweichungen);
        assert!(probe.abweichungen.iter().any(|a| a.contains("Karte.png")), "{:?}", probe.abweichungen);

        // Ein beschädigtes Archiv ist nie vollständig.
        let archiv = daten.archiv_namens(&basis, &s.datei).unwrap();
        let mut bytes = fs::read(&archiv).unwrap();
        let mitte = bytes.len() / 2;
        for b in &mut bytes[mitte..mitte + 64] {
            *b ^= 0xff;
        }
        fs::write(&archiv, bytes).unwrap();
        assert!(daten.probiere_sicherung(&basis, &s.datei).map(|p| !p.vollstaendig).unwrap_or(true));

        assert_eq!(unterschiede(&vorher, &schnappschuss(&daten)), Vec::<String>::new(), "die Probe ändert am Datenordner nichts");
        assert!(fs::read_dir(&fach).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with(".probe")), "kein Probeordner bleibt zurück");
    }

    /// Sicherungen von vor diesem Schritt (ohne Fassungen in der Liste) lassen sich weiter zurückspielen.
    #[test]
    fn alte_belege_ohne_stand_gehen_weiter() {
        let (_tmp, daten, basis) = aufbau();
        let (artikel, karte) = welt_mit_karte(&daten);
        let s = daten.sichere(&basis, Anlass::Hand, &regeln(30)).unwrap().neu.unwrap();
        // So sah es früher aus: keine Medienliste, kein Stand im Beleg.
        let fach = daten.sicherungsfach(&basis).unwrap();
        let _ = fs::remove_file(fach.join(MEDIENLISTE));
        fs::write(&artikel, "verdorben").unwrap();
        fs::remove_file(&karte).unwrap();
        daten.spiele_sicherung_zurueck(&basis, &s.datei, &regeln(30)).unwrap();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "erste Fassung");
        assert_eq!(fs::read(&karte).unwrap(), b"alte karte");
    }

    /// B-39: Lässt sich eine Datei nicht lesen, ist die Sicherung gescheitert, nicht gelungen.
    #[cfg(windows)]
    #[test]
    fn eine_gesperrte_datei_laesst_die_sicherung_scheitern() {
        use std::os::windows::fs::OpenOptionsExt;
        let (_tmp, daten, basis) = aufbau();
        let (artikel, _) = welt_mit_karte(&daten);
        let gesperrt = artikel.with_file_name("Gesperrt.md");
        fs::write(&gesperrt, "geheim").unwrap();
        let griff = fs::OpenOptions::new().read(true).share_mode(0).open(&gesperrt).unwrap();
        let ergebnis = daten.sichere(&basis, Anlass::Hand, &regeln(30));
        drop(griff);
        assert!(ergebnis.is_err(), "eine Sicherung mit Lücke darf nicht als gelungen gelten");
        assert!(daten.sicherungen(&basis).iter().all(|s| s.problem.is_none()), "es bleibt kein halbes Archiv liegen");
    }

}
