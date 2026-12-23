//! Dateien einsammeln, in ein Zip-Archiv packen und wieder auspacken.
//!
//! Darauf bauen die Sicherungen und die Speicherplätze der Arbeitsbereiche
//! auf. Ein Archiv enthält nur Textdateien (Einstellungen, Artikel und
//! Ähnliches). Bilder, Musik und Videos sind groß und ändern sich selten;
//! sie werden nicht bei jedem Mal neu verpackt, sondern getrennt behandelt.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::ablage;
use crate::fehler::{Ergebnis, Fehler};

const TEXT_ENDUNGEN: &[&str] = &["toml", "md", "txt", "json", "yaml", "yml", "csv"];

/// Eine Datei unterhalb eines Grundordners.
#[derive(Debug, Clone)]
pub struct Datei {
    /// Pfad ab dem Grundordner, mit `/` getrennt.
    pub rel: String,
    pub pfad: PathBuf,
    pub groesse: u64,
    pub geaendert: Option<SystemTime>,
}

impl Datei {
    /// Ob die Datei ins Archiv gehört (Text) oder zu den Medien zählt.
    pub fn ist_text(&self) -> bool {
        ist_text(&self.rel)
    }
}

pub fn ist_text(rel: &str) -> bool {
    Path::new(rel).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).is_some_and(|e| TEXT_ENDUNGEN.contains(&e.as_str()))
}

/// Hilfsdateien vom Schreiben und der Zwischenspeicher der Fenster gehören
/// in kein Archiv.
pub(crate) fn ist_hilfsdatei(name: &str) -> bool {
    name == ".app" || (name.starts_with('.') && name.ends_with(".tmp"))
}

/// Alle Dateien unterhalb von `basis`, nach Pfad sortiert. `auslassen`
/// bekommt den Pfad ab `basis` und entscheidet, was samt Inhalt wegbleibt.
pub fn sammle(basis: &Path, auslassen: &dyn Fn(&str) -> bool) -> Ergebnis<Vec<Datei>> {
    let mut liste = Vec::new();
    if basis.is_dir() {
        sammle_in(basis, "", auslassen, &mut liste)?;
    }
    liste.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(liste)
}

fn sammle_in(ordner: &Path, vorsatz: &str, auslassen: &dyn Fn(&str) -> bool, liste: &mut Vec<Datei>) -> Ergebnis<()> {
    for eintrag in fs::read_dir(ordner).map_err(Fehler::datei(ordner))?.flatten() {
        let name = eintrag.file_name().to_string_lossy().into_owned();
        let rel = if vorsatz.is_empty() { name.clone() } else { format!("{vorsatz}/{name}") };
        if ist_hilfsdatei(&name) || auslassen(&rel) {
            continue;
        }
        let pfad = eintrag.path();
        // Was inzwischen verschwunden ist, fehlt zu Recht. Alles andere, was
        // sich nicht lesen lässt, ist ein Fehler, sonst fehlte die Datei still.
        let angaben = match eintrag.metadata() {
            Ok(a) => a,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(quelle) => return Err(Fehler::Datei { pfad, quelle }),
        };
        if angaben.is_dir() {
            sammle_in(&pfad, &rel, auslassen, liste)?;
        } else if angaben.is_file() {
            liste.push(Datei { rel, pfad, groesse: angaben.len(), geaendert: angaben.modified().ok() });
        }
    }
    Ok(())
}

fn archivfehler(pfad: &Path) -> impl Fn(zip::result::ZipError) -> Fehler + '_ {
    move |e| Fehler::Archiv { pfad: pfad.to_path_buf(), grund: e.to_string() }
}

/// Schreibt ein Archiv mit den gegebenen Dateien und einigen Beigaben, die
/// nur im Archiv stehen (etwa der Beleg einer Sicherung). Das Archiv
/// entsteht unter einem Hilfsnamen und bekommt erst am Ende seinen Namen.
pub fn packe(ziel: &Path, dateien: &[Datei], beigaben: &[(&str, &[u8])]) -> Ergebnis<()> {
    let ordner = ziel.parent().unwrap_or(Path::new("."));
    crate::platte::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
    let name = ziel.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let hilfsdatei = ordner.join(format!(".{name}.{}.tmp", crate::kennung::AbsatzId::neu()));
    let schreiben = || -> Ergebnis<()> {
        let datei = crate::platte::erstelle(&hilfsdatei).map_err(Fehler::datei(&hilfsdatei))?;
        let mut zip = ZipWriter::new(datei);
        let art = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, inhalt) in beigaben {
            zip.start_file(*name, art).map_err(archivfehler(ziel))?;
            zip.write_all(inhalt).map_err(Fehler::datei(ziel))?;
        }
        for d in dateien {
            let inhalt = fs::read(&d.pfad).map_err(Fehler::datei(&d.pfad))?;
            zip.start_file(d.rel.as_str(), art).map_err(archivfehler(ziel))?;
            zip.write_all(&inhalt).map_err(Fehler::datei(ziel))?;
        }
        let datei = zip.finish().map_err(archivfehler(ziel))?;
        datei.sync_all().map_err(Fehler::datei(ziel))?;
        drop(datei);
        stelle_fertig(&hilfsdatei, ziel)
    };
    schreiben().inspect_err(|_| {
        let _ = crate::platte::remove_file(&hilfsdatei);
    })
}

/// Gibt einem fertig geschriebenen Archiv seinen Namen. Liegt es an einem
/// Platz, an dem verschlüsselt wird, wird es dabei als Ganzes verschlüsselt.
fn stelle_fertig(hilfsdatei: &Path, ziel: &Path) -> Ergebnis<()> {
    if crate::krypto::schreibschluessel(ziel).is_none() {
        return crate::platte::rename(hilfsdatei, ziel).map_err(Fehler::datei(ziel));
    }
    ablage::uebernimm(hilfsdatei, ziel, ablage::Zustand::WieAmPlatz)?;
    crate::platte::remove_file(hilfsdatei).map_err(Fehler::datei(hilfsdatei))
}

/// Ein Archiv zum Lesen: gewöhnlich direkt von der Platte. Nur ein Archiv,
/// das als Ganzes verschlüsselt ist, wird dafür in den Speicher geholt.
enum Quelle {
    Datei(fs::File),
    Speicher(std::io::Cursor<Vec<u8>>),
}

impl Read for Quelle {
    fn read(&mut self, puffer: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Quelle::Datei(d) => d.read(puffer),
            Quelle::Speicher(s) => s.read(puffer),
        }
    }
}

impl std::io::Seek for Quelle {
    fn seek(&mut self, stelle: std::io::SeekFrom) -> std::io::Result<u64> {
        match self {
            Quelle::Datei(d) => d.seek(stelle),
            Quelle::Speicher(s) => s.seek(stelle),
        }
    }
}

fn oeffne(archiv: &Path) -> Ergebnis<ZipArchive<Quelle>> {
    let quelle = if crate::krypto::datei_ist_verschluesselt(archiv) {
        Quelle::Speicher(std::io::Cursor::new(ablage::lies_bytes(archiv)?))
    } else {
        Quelle::Datei(fs::File::open(archiv).map_err(Fehler::datei(archiv))?)
    };
    ZipArchive::new(quelle).map_err(archivfehler(archiv))
}

/// Liest das ganze Archiv einmal durch. Dabei prüft es die Prüfsummen jeder
/// Datei. Liefert die Namen aller enthaltenen Dateien.
pub fn pruefe(archiv: &Path) -> Ergebnis<Vec<String>> {
    let mut zip = oeffne(archiv)?;
    let mut namen = Vec::new();
    for i in 0..zip.len() {
        let mut eintrag = zip.by_index(i).map_err(archivfehler(archiv))?;
        if eintrag.is_dir() {
            continue;
        }
        std::io::copy(&mut eintrag, &mut std::io::sink())
            .map_err(|e| Fehler::Archiv { pfad: archiv.to_path_buf(), grund: format!("„{}“ ist beschädigt ({e})", eintrag.name()) })?;
        namen.push(eintrag.name().to_string());
    }
    Ok(namen)
}

/// Eine Datei in einem Archiv, ohne ihren Inhalt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eintrag {
    pub name: String,
    /// Größe des Inhalts in Byte, ausgepackt.
    pub groesse: u64,
}

/// Was im Archiv liegt, ohne die Inhalte zu lesen.
pub fn liste(archiv: &Path) -> Ergebnis<Vec<Eintrag>> {
    let mut zip = oeffne(archiv)?;
    let mut eintraege = Vec::new();
    for i in 0..zip.len() {
        let eintrag = zip.by_index_raw(i).map_err(archivfehler(archiv))?;
        if !eintrag.is_dir() {
            eintraege.push(Eintrag { name: eintrag.name().to_string(), groesse: eintrag.size() });
        }
    }
    Ok(eintraege)
}

/// Zählt mit, wie viel gelesen wurde, und hört auf, sobald abgebrochen wird.
struct Zaehler<'a, R> {
    quelle: R,
    abbruch: Option<&'a std::sync::atomic::AtomicBool>,
    melde: &'a mut dyn FnMut(u64),
}

impl<R: Read> Read for Zaehler<'_, R> {
    fn read(&mut self, puffer: &mut [u8]) -> std::io::Result<usize> {
        if self.abbruch.is_some_and(|a| a.load(std::sync::atomic::Ordering::Relaxed)) {
            return Err(std::io::Error::other("abgebrochen"));
        }
        let gelesen = self.quelle.read(puffer)?;
        (self.melde)(gelesen as u64);
        Ok(gelesen)
    }
}

/// Wie [`pruefe`], aber für große Archive: meldet jedes gelesene Stück und
/// lässt sich abbrechen.
pub fn pruefe_mit(archiv: &Path, abbruch: &std::sync::atomic::AtomicBool, melde: &mut dyn FnMut(u64)) -> Ergebnis<Vec<String>> {
    let mut zip = oeffne(archiv)?;
    let mut namen = Vec::new();
    for i in 0..zip.len() {
        let eintrag = zip.by_index(i).map_err(archivfehler(archiv))?;
        if eintrag.is_dir() {
            continue;
        }
        let name = eintrag.name().to_string();
        let mut quelle = Zaehler { quelle: eintrag, abbruch: Some(abbruch), melde: &mut *melde };
        let ergebnis = std::io::copy(&mut quelle, &mut std::io::sink());
        if abbruch.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(Fehler::Abgebrochen);
        }
        ergebnis.map_err(|e| Fehler::Archiv { pfad: archiv.to_path_buf(), grund: format!("„{name}“ ist beschädigt ({e})") })?;
        namen.push(name);
    }
    Ok(namen)
}

/// Packt das Archiv nach `ziel` aus, ohne eine Datei ganz in den Speicher zu
/// holen. Damit gehen auch große Videos. `nimm` entscheidet je Name, ob die
/// Datei ausgepackt wird. Wo am Ziel verschlüsselt wird, werden offene
/// Dateien beim Auspacken verschlüsselt; verschlüsselte bleiben, wie sie
/// sind. Einträge, die aus `ziel` hinaus zeigen, und Hilfsdateien werden
/// übergangen. Liefert die Namen der ausgepackten Dateien.
pub fn entpacke_strom(archiv: &Path, ziel: &Path, nimm: &dyn Fn(&str) -> bool, melde: &mut dyn FnMut(u64)) -> Ergebnis<Vec<String>> {
    entpacke_strom_nach(archiv, ziel, ziel, nimm, melde)
}

/// Wie [`entpacke_strom`], schreibt aber nach `schreibort`, etwa in einen
/// Nebenordner. Ob verschlüsselt wird, richtet sich nach dem endgültigen
/// Platz unter `ziel`. Kommt eine Datei verschlüsselt an, wo offen
/// geschrieben wird, wird sie entschlüsselt, sofern ihr Schlüssel bekannt ist.
pub fn entpacke_strom_nach(archiv: &Path, ziel: &Path, schreibort: &Path, nimm: &dyn Fn(&str) -> bool, melde: &mut dyn FnMut(u64)) -> Ergebnis<Vec<String>> {
    let mut zip = oeffne(archiv)?;
    let mut namen = Vec::new();
    for i in 0..zip.len() {
        let eintrag = zip.by_index(i).map_err(archivfehler(archiv))?;
        if eintrag.is_dir() || !nimm(eintrag.name()) {
            continue;
        }
        let Some(rel) = eintrag.enclosed_name() else { continue };
        if rel.components().any(|c| ist_hilfsdatei(&c.as_os_str().to_string_lossy())) {
            continue;
        }
        let name = eintrag.name().to_string();
        let platz = ziel.join(&rel);
        let mut quelle = Zaehler { quelle: eintrag, abbruch: None, melde: &mut *melde };
        ablage::uebertrage(&mut quelle, &schreibort.join(&rel), &platz).map_err(|f| match f {
            Fehler::Datei { quelle, .. } if quelle.kind() != std::io::ErrorKind::StorageFull => {
                Fehler::Archiv { pfad: archiv.to_path_buf(), grund: format!("„{name}“ ließ sich nicht auspacken ({quelle})") }
            }
            anders => anders,
        })?;
        namen.push(name);
    }
    Ok(namen)
}

/// Liest eine einzelne Datei aus dem Archiv. Fehlt sie, kommt nichts zurück.
pub fn lies_eintrag(archiv: &Path, name: &str) -> Ergebnis<Option<Vec<u8>>> {
    lies_eintrag_aus(&mut oeffne(archiv)?, archiv, name)
}

/// Wie [`lies_eintrag`], für mehrere Dateien auf einmal.
pub(crate) fn lies_eintraege<const N: usize>(archiv: &Path, namen: [&str; N]) -> Ergebnis<[Option<Vec<u8>>; N]> {
    let mut zip = oeffne(archiv)?;
    let mut aus = [const { None }; N];
    for (platz, name) in aus.iter_mut().zip(namen) {
        *platz = lies_eintrag_aus(&mut zip, archiv, name)?;
    }
    Ok(aus)
}

fn lies_eintrag_aus(zip: &mut ZipArchive<Quelle>, archiv: &Path, name: &str) -> Ergebnis<Option<Vec<u8>>> {
    let mut eintrag = match zip.by_name(name) {
        Ok(e) => e,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(archivfehler(archiv)(e)),
    };
    let mut inhalt = Vec::new();
    eintrag.read_to_end(&mut inhalt).map_err(|e| Fehler::Archiv { pfad: archiv.to_path_buf(), grund: e.to_string() })?;
    Ok(Some(inhalt))
}

/// Liest jede Datei des Archivs einmal ganz und reicht sie weiter, so wie sie
/// darin liegt. Dabei prüft es die Prüfsummen. Ein Fehler von `sieh` beendet
/// das Lesen.
pub fn sieh_durch(archiv: &Path, sieh: &mut dyn FnMut(&str, Vec<u8>) -> Ergebnis<()>) -> Ergebnis<()> {
    let mut zip = oeffne(archiv)?;
    for i in 0..zip.len() {
        let mut eintrag = zip.by_index(i).map_err(archivfehler(archiv))?;
        if eintrag.is_dir() {
            continue;
        }
        let name = eintrag.name().to_string();
        let kaputt = |grund: String| Fehler::Archiv { pfad: archiv.to_path_buf(), grund };
        if eintrag.enclosed_name().is_none() {
            return Err(kaputt(format!("„{name}“ zeigt aus dem Ordner hinaus")));
        }
        let mut inhalt = Vec::new();
        eintrag.read_to_end(&mut inhalt).map_err(|e| kaputt(format!("„{name}“ ist beschädigt ({e})")))?;
        sieh(&name, inhalt)?;
    }
    Ok(())
}

/// Der Anfang eines Eintrags, gerade so viel, dass sich eine Verschlüsselung zeigt.
fn anfang(zip: &mut ZipArchive<Quelle>, i: usize) -> Vec<u8> {
    let mut kopf = Vec::new();
    if let Ok(eintrag) = zip.by_index(i) {
        let _ = eintrag.take(crate::krypto::KOPF as u64).read_to_end(&mut kopf);
    }
    kopf
}

/// Ob in diesem Archiv verschlüsselte Dateien liegen. Ein Archiv, das sich
/// nicht öffnen lässt, weil es kein Archiv oder beschädigt ist, hat keine.
pub(crate) fn hat_verschluesseltes(archiv: &Path) -> Ergebnis<bool> {
    let mut zip = match oeffne(archiv) {
        Ok(z) => z,
        Err(Fehler::Archiv { .. }) => return Ok(false),
        Err(f) => return Err(f),
    };
    Ok((0..zip.len()).any(|i| crate::krypto::ist_verschluesselt(&anfang(&mut zip, i))))
}

/// Packt ein Archiv neu, sodass seine verschlüsselten Dateien offen darin
/// stehen. Es selbst muss schon offen auf der Platte liegen. Das neue Archiv
/// entsteht daneben, wird zurückgelesen und tritt erst dann in einem Schritt
/// an die Stelle des alten; bis dahin bleibt das alte ganz.
///
/// Was mit einem fremden, hier unbekannten Schlüssel verschlüsselt oder
/// beschädigt ist, bleibt unverändert darin: Es ließe sich auch vorher nicht
/// lesen. Fehlt dagegen der Schlüssel `eigener`, bricht es ab, ohne etwas zu
/// ändern. Liefert, ob neu gepackt wurde.
pub(crate) fn mache_offen(archiv: &Path, eigener: Option<crate::krypto::SchluesselId>, abbruch: Option<&std::sync::atomic::AtomicBool>) -> Ergebnis<bool> {
    use crate::krypto;
    if !hat_verschluesseltes(archiv)? {
        return Ok(false);
    }
    let hilfsdatei = ablage::hilfsdatei_fuer(archiv)?;
    let schreiben = || -> Ergebnis<bool> {
        let mut zip = oeffne(archiv)?;
        let datei = crate::platte::erstelle(&hilfsdatei).map_err(Fehler::datei(&hilfsdatei))?;
        let mut neu = ZipWriter::new(std::io::BufWriter::new(datei));
        let art = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let mut geoeffnet: Vec<String> = Vec::new();
        for i in 0..zip.len() {
            if abbruch.is_some_and(|a| a.load(std::sync::atomic::Ordering::Relaxed)) {
                return Err(Fehler::Abgebrochen);
            }
            let kopf = anfang(&mut zip, i);
            if let Some(id) = krypto::schluessel_von(&kopf) {
                if krypto::schluessel_bekannt(&kopf) {
                    // Es sind Texte: Einer nach dem anderen passt in den Speicher.
                    let mut eintrag = zip.by_index(i).map_err(archivfehler(archiv))?;
                    let name = eintrag.name().to_string();
                    let mut inhalt = Vec::new();
                    let klar = eintrag.read_to_end(&mut inhalt).ok().and_then(|_| krypto::entschluessle(&inhalt, archiv).ok());
                    if let Some(klar) = klar {
                        neu.start_file(name.as_str(), art).map_err(archivfehler(archiv))?;
                        neu.write_all(&klar).map_err(Fehler::datei(archiv))?;
                        geoeffnet.push(name);
                        continue;
                    }
                } else if eigener == Some(id) {
                    return Err(Fehler::Gesperrt);
                }
            }
            neu.raw_copy_file(zip.by_index_raw(i).map_err(archivfehler(archiv))?).map_err(archivfehler(archiv))?;
        }
        ablage::probe_scheitern().map_err(Fehler::datei(archiv))?;
        let datei = neu.finish().map_err(archivfehler(archiv))?.into_inner().map_err(|e| Fehler::Datei { pfad: archiv.to_path_buf(), quelle: e.into_error() })?;
        datei.sync_all().map_err(Fehler::datei(archiv))?;
        drop(datei);
        if geoeffnet.is_empty() {
            return Ok(false);
        }
        // Erst wenn sich das Neue lesen lässt, verschwindet das Alte.
        let anzahl = zip.len();
        drop(zip);
        let mut probe = oeffne(&hilfsdatei)?;
        if probe.len() != anzahl {
            return Err(Fehler::Archiv { pfad: archiv.to_path_buf(), grund: "Beim Neupacken fehlte etwas.".into() });
        }
        for name in &geoeffnet {
            let mut eintrag = probe.by_name(name).map_err(archivfehler(archiv))?;
            std::io::copy(&mut eintrag, &mut std::io::sink()).map_err(Fehler::datei(archiv))?;
        }
        drop(probe);
        ablage::benenne_um(&hilfsdatei, archiv).map_err(Fehler::datei(archiv))?;
        Ok(true)
    };
    let ergebnis = schreiben();
    if !matches!(ergebnis, Ok(true)) {
        let _ = crate::platte::remove_file(&hilfsdatei);
    }
    ergebnis
}

/// Entfernt halbe Fassungen dieses Archivs, die ein abgebrochenes Schreiben
/// daneben hinterlassen hat.
pub(crate) fn raeume_halbe_weg(archiv: &Path) {
    let (Some(ordner), Some(name)) = (archiv.parent(), archiv.file_name()) else { return };
    let vorsatz = format!(".{}.", name.to_string_lossy());
    for e in fs::read_dir(ordner).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if n.starts_with(&vorsatz) && n.ends_with(".tmp") {
            let _ = crate::platte::remove_file(e.path());
        }
    }
}

/// Packt alle Dateien so aus, wie sie im Archiv liegen, ohne etwas zu ver-
/// oder entschlüsseln, und liest jede danach wieder von der Platte. Liefert
/// die Zahl der Dateien und was dabei nicht stimmte. Für die
/// Probe-Rücksicherung.
pub fn probe_auspacken(archiv: &Path, ziel: &Path, ausser: &[&str]) -> Ergebnis<(usize, Vec<String>)> {
    let mut zip = oeffne(archiv)?;
    let (mut anzahl, mut abweichungen) = (0, Vec::new());
    for i in 0..zip.len() {
        let mut eintrag = match zip.by_index(i) {
            Ok(e) => e,
            Err(e) => {
                abweichungen.push(format!("Eintrag {} im Archiv ist unlesbar ({e}).", i + 1));
                continue;
            }
        };
        if eintrag.is_dir() || ausser.contains(&eintrag.name()) {
            continue;
        }
        let name = eintrag.name().to_string();
        let Some(rel) = eintrag.enclosed_name() else {
            abweichungen.push(format!("„{name}“ zeigt aus dem Ordner hinaus."));
            continue;
        };
        let mut inhalt = Vec::new();
        // Das Lesen prüft auch die Prüfsumme des Eintrags.
        if let Err(e) = eintrag.read_to_end(&mut inhalt) {
            abweichungen.push(format!("„{name}“ ist beschädigt ({e})."));
            continue;
        }
        let platz = ziel.join(&rel);
        let geschrieben = platz.parent().map_or(Ok(()), crate::platte::create_dir_all).and_then(|_| crate::platte::write(&platz, &inhalt)).and_then(|_| fs::read(&platz));
        match geschrieben {
            Ok(zurueck) if zurueck == inhalt => anzahl += 1,
            Ok(_) => abweichungen.push(format!("„{name}“ kam nach dem Auspacken anders zurück.")),
            Err(e) => abweichungen.push(format!("„{name}“ ließ sich nicht auspacken ({e}).")),
        }
    }
    Ok((anzahl, abweichungen))
}

/// Kurzer Prüfwert über beliebige Byte. Dient nur dem Vergleich.
pub fn pruefwert(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |wert: u64, b| (wert ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Kurzer Fingerabdruck über Namen und Inhalt der Dateien. Zwei gleiche
/// Stände ergeben denselben Wert. Dient nur dem Vergleich, nicht dem Schutz.
pub fn fingerabdruck(dateien: &[Datei]) -> Ergebnis<String> {
    let mut wert: u64 = 0xcbf2_9ce4_8422_2325;
    let mut nimm = |bytes: &[u8]| {
        for b in bytes {
            wert ^= u64::from(*b);
            wert = wert.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for d in dateien {
        nimm(d.rel.as_bytes());
        nimm(&[0]);
        nimm(&fs::read(&d.pfad).map_err(Fehler::datei(&d.pfad))?);
        nimm(&[0xff]);
    }
    Ok(format!("{wert:016x}"))
}

/// Kopiert eine Datei so, dass am Ziel nie eine halbe Datei liegt.
pub fn kopiere(quelle: &Path, ziel: &Path) -> Ergebnis<()> {
    let ordner = ziel.parent().unwrap_or(Path::new("."));
    crate::platte::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
    let name = ziel.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let hilfsdatei = ordner.join(format!(".{name}.{}.tmp", crate::kennung::AbsatzId::neu()));
    // Die Änderungszeit kommt mit, damit die Kopie als derselbe Stand erkennbar bleibt.
    let zeit = fs::metadata(quelle).and_then(|m| m.modified()).ok();
    let setze_zeit = |pfad: &Path| -> std::io::Result<()> {
        match zeit {
            Some(z) => crate::platte::setze_zeit(pfad, z),
            None => Ok(()),
        }
    };
    ablage::probe_scheitern()
        .and_then(|_| crate::platte::copy(quelle, &hilfsdatei))
        .and_then(|_| setze_zeit(&hilfsdatei))
        .and_then(|_| crate::platte::rename(&hilfsdatei, ziel))
        .map_err(|quelle| {
        let _ = crate::platte::remove_file(&hilfsdatei);
        Fehler::Datei { pfad: ziel.to_path_buf(), quelle }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packen_pruefen_und_auspacken() {
        let tmp = tempfile::tempdir().unwrap();
        let quelle = tmp.path().join("quelle");
        fs::create_dir_all(quelle.join("artikel/Größe")).unwrap();
        fs::create_dir_all(quelle.join(".app/fenster")).unwrap();
        fs::create_dir_all(quelle.join("geheim")).unwrap();
        fs::write(quelle.join("einstellungen.toml"), "a = 1").unwrap();
        fs::write(quelle.join("artikel/Größe/Ödland.md"), "äöü").unwrap();
        fs::write(quelle.join("artikel/karte.png"), [0u8, 1, 2]).unwrap();
        fs::write(quelle.join(".app/fenster/cache.txt"), "x").unwrap();
        fs::write(quelle.join(".halb.toml.abc.tmp"), "x").unwrap();
        fs::write(quelle.join("geheim/x.md"), "x").unwrap();

        let alle = sammle(&quelle, &|rel| rel == "geheim").unwrap();
        let namen: Vec<&str> = alle.iter().map(|d| d.rel.as_str()).collect();
        assert_eq!(namen, ["artikel/Größe/Ödland.md", "artikel/karte.png", "einstellungen.toml"]);
        let texte: Vec<Datei> = alle.into_iter().filter(Datei::ist_text).collect();
        assert_eq!(texte.len(), 2);

        let archiv = tmp.path().join("ziel").join("stand.zip");
        packe(&archiv, &texte, &[("beleg.toml", b"x = 1")]).unwrap();
        assert_eq!(fs::read_dir(archiv.parent().unwrap()).unwrap().count(), 1, "keine Hilfsdatei bleibt zurück");
        assert_eq!(pruefe(&archiv).unwrap().len(), 3);
        assert_eq!(lies_eintrag(&archiv, "beleg.toml").unwrap().as_deref(), Some(b"x = 1".as_slice()));
        assert_eq!(lies_eintrag(&archiv, "fehlt.toml").unwrap(), None);

        let ziel = tmp.path().join("neu");
        fs::create_dir_all(ziel.join("artikel/Größe")).unwrap();
        fs::write(ziel.join("artikel/Größe/Ödland.md"), "alt").unwrap();
        let ausgepackt = entpacke_strom(&archiv, &ziel, &|n| n != "beleg.toml", &mut |_| {}).unwrap();
        assert_eq!(ausgepackt.len(), 2);
        assert_eq!(fs::read_to_string(ziel.join("artikel/Größe/Ödland.md")).unwrap(), "äöü");
        assert!(!ziel.join("beleg.toml").exists());

        let vorher = fingerabdruck(&texte).unwrap();
        assert_eq!(vorher, fingerabdruck(&texte).unwrap());
        fs::write(quelle.join("einstellungen.toml"), "a = 2").unwrap();
        assert_ne!(vorher, fingerabdruck(&texte).unwrap());
    }

    #[test]
    fn beschaedigtes_archiv_wird_erkannt() {
        let tmp = tempfile::tempdir().unwrap();
        let datei = tmp.path().join("a.md");
        fs::write(&datei, "Inhalt ".repeat(200)).unwrap();
        let archiv = tmp.path().join("stand.zip");
        packe(&archiv, &sammle(tmp.path(), &|_| false).unwrap(), &[]).unwrap();
        assert!(pruefe(&archiv).is_ok());

        let mut bytes = fs::read(&archiv).unwrap();
        let mitte = bytes.len() / 3;
        bytes[mitte] ^= 0xff;
        bytes[mitte + 1] ^= 0xff;
        fs::write(&archiv, &bytes).unwrap();
        assert!(matches!(pruefe(&archiv), Err(Fehler::Archiv { .. })));
        fs::write(&archiv, b"kein zip").unwrap();
        assert!(matches!(pruefe(&archiv), Err(Fehler::Archiv { .. })));
    }
}
