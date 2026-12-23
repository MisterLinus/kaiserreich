//! Komplett-Export: der ganze Datenordner als eine komprimierte .zip-Datei.
//!
//! Der Export enthält alles, was im Datenordner liegt: Einstellungen,
//! Arbeitsbereiche mit Artikeln, Bilder, Musik, Videos, Papierkorb und
//! Speicherplätze. Nicht dabei sind der Zwischenspeicher der Fenster,
//! frühere Exporte und der Sicherungsordner, falls er im Datenordner liegt.
//!
//! Die Dateien kommen so ins Archiv, wie sie auf der Platte liegen. Ist die
//! Verschlüsselung eingeschaltet, bleibt also auch der Export verschlüsselt.
//! Die Datei `schutz.toml` ist dabei, damit er sich mit dem Admin-Passwort
//! wieder öffnen lässt.
//!
//! Texte werden zusammengedrückt. Bilder, Musik, Videos und verschlüsselte
//! Dateien sind schon dicht gepackt und werden nur abgelegt; das spart Zeit.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::ablage;
use crate::archiv;
use crate::artikel::kopf::jetzt;
use crate::dateiname::freier_pfad;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::krypto;

pub const VORSATZ: &str = "Kaiserreich-Export-";
/// Endungen, bei denen Zusammendrücken nichts mehr bringt.
const DICHT: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "gif", "avif", "mp4", "webm", "mkv", "mov", "avi", "m4v", "mp3", "ogg", "oga", "opus", "flac", "m4a", "zip", "7z", "pdf",
];
const PUFFER: usize = 256 * 1024;

/// Abschnitt `[export]` der Einstellungen.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Exporteinstellung {
    /// Der zuletzt gewählte Zielordner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordner: Option<PathBuf>,
    /// Wann zuletzt exportiert wurde.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zuletzt: Option<Timestamp>,
    /// Wie lange der letzte Export gedauert hat, in Sekunden.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dauer_sekunden: Option<u64>,
    /// Wie groß der Datenordner beim letzten Export war, in Byte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub umfang: Option<u64>,
    /// Ob zuletzt unverschlüsselt exportiert wurde. Nur als Vorbelegung.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub klartext: bool,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Exporteinstellung {
    pub fn bereinigt(mut self) -> Self {
        self.ordner = self.ordner.filter(|p| p.is_absolute());
        self
    }
}

/// Ein fertiger Export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Export {
    pub datei: PathBuf,
    pub erstellt: Timestamp,
    pub dateien: usize,
    /// Größe aller Dateien zusammen, in Byte.
    pub umfang: u64,
    /// Größe der .zip-Datei in Byte.
    pub groesse: u64,
    /// Wahr, wenn verschlüsselte Dateien dafür entschlüsselt wurden.
    pub klartext: bool,
}

/// Wie exportiert wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Alles so, wie es auf der Platte liegt.
    WieGespeichert,
    /// Verschlüsselte Dateien werden entschlüsselt, der Admin-Schutz bleibt
    /// draußen. Der Export lässt sich dann ohne Kaiserreich öffnen.
    Klartext,
}

/// Eine Datei, die nur während des Exports neben ihm liegt.
struct Zwischendatei(PathBuf);

impl Drop for Zwischendatei {
    fn drop(&mut self) {
        let _ = crate::platte::remove_file(&self.0);
    }
}

/// Zählt mit, was aus einer Datei gelesen wird, und bricht auf Wunsch ab.
struct Mitleser<'a, R> {
    quelle: R,
    abbruch: &'a AtomicBool,
    gelesen: &'a mut dyn FnMut(u64),
}

impl<R: Read> Read for Mitleser<'_, R> {
    fn read(&mut self, puffer: &mut [u8]) -> std::io::Result<usize> {
        if self.abbruch.load(Ordering::Relaxed) {
            return Err(std::io::Error::other("abgebrochen"));
        }
        let anzahl = self.quelle.read(puffer)?;
        (self.gelesen)(anzahl as u64);
        Ok(anzahl)
    }
}

/// Wie viel ein Export umfassen würde. Dient der Schätzung vorab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Umfang {
    pub dateien: usize,
    pub bytes: u64,
}

fn ist_dicht(rel: &str) -> bool {
    Path::new(rel).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).is_some_and(|e| DICHT.contains(&e.as_str()))
}

fn ist_export(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    name.starts_with(VORSATZ) && name.ends_with(".zip")
}

fn rel_in(basis: &Path, pfad: &Path) -> Option<String> {
    let rel = pfad.strip_prefix(basis).ok()?;
    let text = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
    (!text.is_empty()).then_some(text)
}

impl Datenordner {
    fn dateien_zum_export(&self, auslassen: &[&Path], form: Form) -> Ergebnis<Vec<archiv::Datei>> {
        let innen: Vec<String> = auslassen.iter().filter_map(|p| rel_in(&self.wurzel, p)).collect();
        let ohne_schutz = form == Form::Klartext;
        archiv::sammle(&self.wurzel, &|rel| ist_export(rel) || innen.iter().any(|i| i == rel) || (ohne_schutz && rel == crate::schutz::DATEI))
    }

    /// Wie viele Dateien und Byte ein Export jetzt umfassen würde.
    pub fn exportumfang(&self, auslassen: &[&Path]) -> Ergebnis<Umfang> {
        let dateien = self.dateien_zum_export(auslassen, Form::WieGespeichert)?;
        Ok(Umfang { dateien: dateien.len(), bytes: dateien.iter().map(|d| d.groesse).sum() })
    }

    /// Schreibt den ganzen Datenordner als .zip in den Zielordner.
    /// `auslassen` nennt Ordner, die nicht hineingehören (der
    /// Sicherungsordner). `melde` bekommt laufend erledigte und gesamte
    /// Byte. Wird `abbruch` gesetzt, hört der Export auf und hinterlässt
    /// keine halbe Datei.
    pub fn exportiere(&self, zielordner: &Path, auslassen: &[&Path], abbruch: &AtomicBool, melde: &mut dyn FnMut(u64, u64)) -> Ergebnis<Export> {
        self.exportiere_als(Form::WieGespeichert, zielordner, auslassen, abbruch, melde)
    }

    /// Wie [`Datenordner::exportiere`], aber mit Wahl der Form. Für
    /// [`Form::Klartext`] muss die Spielleitung angemeldet sein, sonst
    /// lassen sich verschlüsselte Dateien nicht öffnen.
    pub fn exportiere_als(&self, form: Form, zielordner: &Path, auslassen: &[&Path], abbruch: &AtomicBool, melde: &mut dyn FnMut(u64, u64)) -> Ergebnis<Export> {
        let dateien = self.dateien_zum_export(auslassen, form)?;
        if dateien.is_empty() {
            return Err(Fehler::NichtsZuSichern);
        }
        let umfang: u64 = dateien.iter().map(|d| d.groesse).sum();
        crate::platte::create_dir_all(zielordner).map_err(Fehler::datei(zielordner))?;
        let erstellt = jetzt();
        let stempel = erstellt.to_zoned_datetime(TimeZone::system()).strftime("%Y%m%d-%H%M%S").to_string();
        // Ein offener Export aus einem geschützten Ordner sagt das im Namen.
        let klartext = form == Form::Klartext && self.ist_geschuetzt();
        let zusatz = if klartext { "-unverschluesselt" } else { "" };
        let ziel = freier_pfad(zielordner, &format!("{VORSATZ}{stempel}{zusatz}"), "zip");
        let name = ziel.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let hilfsdatei = zielordner.join(format!(".{name}.{}.tmp", crate::kennung::AbsatzId::neu()));
        let archivfehler = |e: zip::result::ZipError| Fehler::Archiv { pfad: ziel.clone(), grund: e.to_string() };

        let eigener = self.schluessel_kennung();

        let mut schreiben = || -> Ergebnis<()> {
            let datei = crate::platte::erstelle(&hilfsdatei).map_err(Fehler::datei(&hilfsdatei))?;
            let mut zip = ZipWriter::new(std::io::BufWriter::with_capacity(PUFFER, datei));
            let mut puffer = vec![0u8; PUFFER];
            let mut fertig: u64 = 0;
            melde(0, umfang);
            for d in &dateien {
                let mut verschluesselt = krypto::datei_ist_verschluesselt(&d.pfad);
                // In einem Speicherplatz sind auch die Texte im Archiv einzeln
                // verschlüsselt. Er wird dafür neben dem Export neu gepackt.
                let mut kopie = None;
                if form == Form::Klartext && crate::staende::ist_platzarchiv(&d.rel) && (verschluesselt || archiv::hat_verschluesseltes(&d.pfad)?) {
                    let k = kopie.insert(Zwischendatei(zielordner.join(format!(".{name}.{}.tmp", crate::kennung::AbsatzId::neu()))));
                    ablage::uebernimm(&d.pfad, &k.0, ablage::Zustand::Offen)?;
                    archiv::mache_offen(&k.0, eigener, Some(abbruch))?;
                    verschluesselt = false;
                }
                let pfad = kopie.as_ref().map_or(&d.pfad, |k| &k.0);
                if verschluesselt && form == Form::Klartext {
                    let art = SimpleFileOptions::default()
                        .compression_method(if ist_dicht(&d.rel) { CompressionMethod::Stored } else { CompressionMethod::Deflated })
                        .large_file(d.groesse >= 0xffff_0000);
                    zip.start_file(d.rel.as_str(), art).map_err(archivfehler)?;
                    let vorher = fertig;
                    let mut gelesen = |anzahl: u64| {
                        fertig += anzahl;
                        melde(fertig.min(umfang), umfang);
                    };
                    let datei = fs::File::open(&d.pfad).map_err(Fehler::datei(&d.pfad))?;
                    let mut quelle = Mitleser { quelle: std::io::BufReader::with_capacity(PUFFER, datei), abbruch, gelesen: &mut gelesen };
                    let ergebnis = krypto::entschluessle_strom(&mut quelle, &mut zip, &d.pfad);
                    if abbruch.load(Ordering::Relaxed) {
                        return Err(Fehler::Abgebrochen);
                    }
                    ergebnis?;
                    debug_assert!(fertig >= vorher);
                    continue;
                }
                let dicht = ist_dicht(&d.rel) || verschluesselt;
                let art = SimpleFileOptions::default()
                    .compression_method(if dicht { CompressionMethod::Stored } else { CompressionMethod::Deflated })
                    .large_file(d.groesse >= 0xffff_0000);
                zip.start_file(d.rel.as_str(), art).map_err(archivfehler)?;
                let mut quelle = fs::File::open(pfad).map_err(Fehler::datei(&d.pfad))?;
                loop {
                    if abbruch.load(Ordering::Relaxed) {
                        return Err(Fehler::Abgebrochen);
                    }
                    let gelesen = quelle.read(&mut puffer).map_err(Fehler::datei(&d.pfad))?;
                    if gelesen == 0 {
                        break;
                    }
                    zip.write_all(&puffer[..gelesen]).map_err(Fehler::datei(&ziel))?;
                    fertig += gelesen as u64;
                    // Wächst eine Datei währenddessen, bleibt der Balken trotzdem unter 100 %.
                    melde(fertig.min(umfang), umfang);
                }
            }
            let puffer = zip.finish().map_err(archivfehler)?;
            let datei = puffer.into_inner().map_err(|e| Fehler::Datei { pfad: ziel.clone(), quelle: e.into_error() })?;
            datei.sync_all().map_err(Fehler::datei(&ziel))?;
            drop(datei);
            crate::platte::rename(&hilfsdatei, &ziel).map_err(Fehler::datei(&ziel))
        };
        schreiben().inspect_err(|_| {
            let _ = crate::platte::remove_file(&hilfsdatei);
        })?;
        melde(umfang, umfang);
        let groesse = fs::metadata(&ziel).map(|m| m.len()).unwrap_or(0);
        Ok(Export { datei: ziel, erstellt, dateien: dateien.len(), umfang, groesse, klartext })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datenordner::Art;

    fn aufbau() -> (tempfile::TempDir, Datenordner) {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Kaiserreich"));
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        fs::write(welt.artikel_ordner().join("Kaiser.md"), "Der Kaiser. ".repeat(5000)).unwrap();
        fs::create_dir_all(welt.ordner.join("medien")).unwrap();
        fs::write(welt.ordner.join("medien").join("film.mp4"), vec![9u8; 700_000]).unwrap();
        daten.speichere_einstellungen(&Default::default()).unwrap();
        fs::create_dir_all(daten.wurzel.join(".app")).unwrap();
        fs::write(daten.wurzel.join(".app").join("fenster.toml"), "x = 1").unwrap();
        (tmp, daten)
    }

    fn namen(zip: &Path) -> Vec<String> {
        archiv::pruefe(zip).unwrap()
    }

    #[test]
    fn exportiert_alles_mit_fortschritt() {
        let (tmp, daten) = aufbau();
        let ziel = tmp.path().join("Exporte");
        let umfang = daten.exportumfang(&[]).unwrap();
        let mut verlauf = Vec::new();
        let export = daten.exportiere(&ziel, &[], &AtomicBool::new(false), &mut |f, g| verlauf.push((f, g))).unwrap();

        assert_eq!((export.dateien, export.umfang), (umfang.dateien, umfang.bytes));
        assert!(export.datei.file_name().unwrap().to_string_lossy().starts_with(VORSATZ));
        assert!(export.groesse > 700_000 && export.groesse < umfang.bytes, "Texte werden zusammengedrückt");
        assert_eq!(verlauf.first(), Some(&(0, umfang.bytes)));
        assert_eq!(verlauf.last(), Some(&(umfang.bytes, umfang.bytes)));
        assert!(verlauf.windows(2).all(|p| p[0].0 <= p[1].0), "der Balken läuft nie rückwärts");

        let inhalt = namen(&export.datei);
        for erwartet in ["kaiserreich.toml", "einstellungen.toml", "Welt/arbeitsbereich.toml", "Welt/artikel/Kaiser.md", "Welt/medien/film.mp4"] {
            assert!(inhalt.iter().any(|n| n == erwartet), "{erwartet} fehlt in {inhalt:?}");
        }
        assert!(!inhalt.iter().any(|n| n.starts_with(".app")), "der Zwischenspeicher bleibt draußen");
        assert_eq!(archiv::lies_eintrag(&export.datei, "Welt/medien/film.mp4").unwrap().unwrap(), vec![9u8; 700_000]);
        assert_eq!(fs::read_dir(&ziel).unwrap().count(), 1, "keine Hilfsdatei bleibt zurück");
    }

    #[test]
    fn export_im_datenordner_und_sicherungen_bleiben_draussen() {
        let (_tmp, daten) = aufbau();
        let sicherungen = daten.wurzel.join("Sicherungen");
        fs::create_dir_all(&sicherungen).unwrap();
        fs::write(sicherungen.join("alt.zip"), b"sicherung").unwrap();
        let ziel = daten.wurzel.join("Exporte");
        let erster = daten.exportiere(&ziel, &[&sicherungen], &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        let zweiter = daten.exportiere(&ziel, &[&sicherungen], &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        assert_ne!(erster.datei, zweiter.datei, "zwei Exporte derselben Sekunde überschreiben sich nicht");
        assert_eq!(erster.dateien, zweiter.dateien, "ein Export enthält keine früheren Exporte");
        assert!(!namen(&zweiter.datei).iter().any(|n| n.starts_with("Sicherungen") || n.starts_with("Exporte")));
    }

    #[test]
    fn abbrechen_hinterlaesst_nichts() {
        let (tmp, daten) = aufbau();
        let ziel = tmp.path().join("Exporte");
        let abbruch = AtomicBool::new(false);
        let ergebnis = daten.exportiere(&ziel, &[], &abbruch, &mut |fertig, _| {
            if fertig > 0 {
                abbruch.store(true, Ordering::Relaxed);
            }
        });
        assert!(matches!(ergebnis, Err(Fehler::Abgebrochen)));
        assert_eq!(fs::read_dir(&ziel).unwrap().count(), 0);

        let leer = Datenordner::neu(tmp.path().join("Leer"));
        assert!(matches!(leer.exportiere(&ziel, &[], &AtomicBool::new(false), &mut |_, _| {}), Err(Fehler::NichtsZuSichern)));
    }

    #[test]
    fn verschluesseltes_bleibt_im_export_verschluesselt() {
        let (tmp, daten) = aufbau();
        let (anmeldung, _) = daten.richte_schutz_ein_mit("Rabe mit Krone 1252", krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        let export = daten.exportiere(&tmp.path().join("Exporte"), &[], &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        let roh = fs::read(&export.datei).unwrap();
        assert!(!String::from_utf8_lossy(&roh).contains("Der Kaiser."), "im Export steht nichts im Klartext");
        let artikel = archiv::lies_eintrag(&export.datei, "Welt/artikel/Kaiser.md").unwrap().unwrap();
        assert!(krypto::ist_verschluesselt(&artikel));
        assert!(namen(&export.datei).iter().any(|n| n == "schutz.toml"), "der Schlüssel zum Öffnen reist mit");
        assert!(!export.klartext);
        daten.schliesse_ab();
    }

    #[test]
    fn export_im_klartext_oeffnet_sich_ohne_die_app() {
        let (tmp, daten) = aufbau();
        let (anmeldung, _) = daten.richte_schutz_ein_mit("Rabe mit Krone 1252", krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        daten.schliesse_auf(&anmeldung);
        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        let umfang = daten.exportumfang(&[]).unwrap();
        let mut verlauf = Vec::new();
        let export = daten.exportiere_als(Form::Klartext, &tmp.path().join("Exporte"), &[], &AtomicBool::new(false), &mut |f, g| verlauf.push((f, g))).unwrap();

        assert!(export.klartext);
        assert!(export.datei.file_name().unwrap().to_string_lossy().ends_with("-unverschluesselt.zip"));
        let inhalt = namen(&export.datei);
        assert!(!inhalt.iter().any(|n| n == "schutz.toml"), "der Admin-Schutz bleibt draußen");
        assert_eq!(export.dateien, umfang.dateien - 1);
        let artikel = archiv::lies_eintrag(&export.datei, "Welt/artikel/Kaiser.md").unwrap().unwrap();
        assert_eq!(String::from_utf8(artikel).unwrap(), "Der Kaiser. ".repeat(5000));
        assert_eq!(archiv::lies_eintrag(&export.datei, "Welt/medien/film.mp4").unwrap().unwrap(), vec![9u8; 700_000]);
        assert!(verlauf.windows(2).all(|p| p[0].0 <= p[1].0) && verlauf.last().map(|l| l.0 == l.1).unwrap_or(false));
        assert!(krypto::datei_ist_verschluesselt(&daten.wurzel.join("Welt").join("artikel").join("Kaiser.md")), "im Datenordner bleibt alles verschlüsselt");

        // Abbrechen geht auch mitten in einer verschlüsselten Datei.
        let abbruch = AtomicBool::new(false);
        let ziel = tmp.path().join("Abbruch");
        let ergebnis = daten.exportiere_als(Form::Klartext, &ziel, &[], &abbruch, &mut |fertig, _| {
            if fertig > 0 {
                abbruch.store(true, Ordering::Relaxed);
            }
        });
        assert!(matches!(ergebnis, Err(Fehler::Abgebrochen)));
        assert_eq!(fs::read_dir(&ziel).unwrap().count(), 0);

        // Gesperrt lässt sich nichts im Klartext herausgeben.
        daten.schliesse_ab();
        let gesperrt = daten.exportiere_als(Form::Klartext, &ziel, &[], &AtomicBool::new(false), &mut |_, _| {});
        // Welche der beiden Meldungen kommt, hängt davon ab, ob ein anderer Test
        // nebenher angemeldet ist; beide heißen: nichts kommt heraus.
        assert!(matches!(gesperrt, Err(Fehler::NichtEntschluesselbar(_) | Fehler::Gesperrt)), "{gesperrt:?}");
        assert_eq!(fs::read_dir(&ziel).unwrap().count(), 0);
    }

    #[test]
    fn klartext_ohne_schutz_ist_ein_gewoehnlicher_export() {
        let (tmp, daten) = aufbau();
        let export = daten.exportiere_als(Form::Klartext, &tmp.path().join("Exporte"), &[], &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        assert!(!export.klartext);
        assert!(!export.datei.to_string_lossy().contains("unverschluesselt"));
    }

    #[test]
    fn speicherplaetze_im_klartext_export_lassen_sich_laden() {
        let (tmp, daten) = aufbau();
        let (anmeldung, _) = daten.richte_schutz_ein_mit("Rabe mit Krone 1252", krypto::Kosten::PROBE, krypto::Kosten::PROBE).unwrap();
        daten.schliesse_auf(&anmeldung);
        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        let welt = daten.arbeitsbereiche().unwrap().remove(0).ergebnis.unwrap();
        for platz in 1..=5 {
            welt.speichere_auf_platz(platz, "Vor dem Umbau").unwrap();
        }
        let zip = welt.ordner.join("speicherplaetze/platz-1.zip");
        let vorher = fs::read(&zip).unwrap();
        let ziel = tmp.path().join("Exporte");
        let export = daten.exportiere_als(Form::Klartext, &ziel, &[], &AtomicBool::new(false), &mut |f, g| assert!(f <= g)).unwrap();
        assert_eq!(fs::read(&zip).unwrap(), vorher, "im Datenordner bleibt der Platz verschlüsselt");
        assert_eq!(fs::read_dir(&ziel).unwrap().count(), 1, "keine Zwischendatei bleibt zurück");

        // Der Export ergibt einen Datenordner ohne Schutz, dessen Plätze laden.
        let neu = Datenordner::neu(tmp.path().join("Neu"));
        archiv::entpacke_strom(&export.datei, &neu.wurzel, &|_| true, &mut |_| {}).unwrap();
        let welt = neu.arbeitsbereiche().unwrap().remove(0).ergebnis.unwrap();
        for platz in 1..=5 {
            assert!(!archiv::hat_verschluesseltes(&welt.ordner.join(format!("speicherplaetze/platz-{platz}.zip"))).unwrap());
            fs::write(welt.artikel_ordner().join("Kaiser.md"), "anders").unwrap();
            welt.lade_von_platz(platz).unwrap();
            assert_eq!(fs::read_to_string(welt.artikel_ordner().join("Kaiser.md")).unwrap(), "Der Kaiser. ".repeat(5000));
        }

        // Scheitert es mittendrin, bleibt nichts Offenes liegen.
        for n in 0..5 {
            crate::ablage::scheitere_nach(Some(n));
            let ergebnis = daten.exportiere_als(Form::Klartext, &ziel, &[], &AtomicBool::new(false), &mut |_, _| {});
            crate::ablage::scheitere_nach(None);
            assert!(ergebnis.is_err());
            assert_eq!(fs::read_dir(&ziel).unwrap().count(), 1);
        }
        daten.schliesse_ab();
    }
}
