//! Das Archiv der Rück-Sicherung: alle Dateien unter dem Datenordner des
//! Dienstes in einem Strom, damit auch viele Gigabyte ohne Zwischendatei
//! auf den PC der Spielleitung wandern.
//!
//! ```text
//! KRSICHER1\n
//! je Datei: Länge des Pfads (u16, LE), Pfad (UTF-8, mit /),
//!           Größe (u64, LE), Inhalt
//! Ende:     0 (u16)
//! SHA-256 über alles davor (32 Byte)
//! ```
//!
//! Der Fingerabdruck am Ende verrät, ob das Archiv vollständig und
//! unbeschädigt ist. Zurückgespielt wird nur in einen leeren Ordner, und
//! erst, wenn alles gelesen und geprüft ist, tritt der neue Ordner an seine
//! Stelle.

use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

pub const KENNUNG: &[u8] = b"KRSICHER1\n";

/// `None`, wenn es die Datei oder den Ordner nicht mehr gibt: Der Dienst
/// läuft weiter, während gelesen wird. Jeder andere Fehler bleibt einer.
fn falls_da<T>(ergebnis: io::Result<T>) -> io::Result<Option<T>> {
    match ergebnis {
        Ok(wert) => Ok(Some(wert)),
        Err(f) if f.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(f) => Err(f),
    }
}

/// Alle Dateien unter `wurzel`, sortiert, mit Pfad relativ zu ihr.
pub fn dateien(wurzel: &Path) -> io::Result<Vec<(String, PathBuf, u64)>> {
    let mut aus = Vec::new();
    if !wurzel.exists() {
        return Ok(aus);
    }
    let mut offen = vec![wurzel.to_path_buf()];
    while let Some(ordner) = offen.pop() {
        let Some(eintraege) = falls_da(fs::read_dir(&ordner))? else {
            continue;
        };
        for e in eintraege {
            let e = e?;
            let Some(art) = falls_da(e.file_type())? else {
                continue;
            };
            if art.is_dir() {
                offen.push(e.path());
            } else if art.is_file() {
                let rel = e
                    .path()
                    .strip_prefix(wurzel)
                    .map_err(io::Error::other)?
                    .to_string_lossy()
                    .replace('\\', "/");
                if let Some(m) = falls_da(e.metadata())? {
                    aus.push((rel, e.path(), m.len()));
                }
            }
        }
    }
    aus.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(aus)
}

/// Wie viel Platz die Daten belegen, in Byte.
pub fn belegt(wurzel: &Path) -> u64 {
    dateien(wurzel)
        .map(|d| d.iter().map(|x| x.2).sum())
        .unwrap_or(0)
}

/// Schreibt alles unter `wurzel` als Archiv. Liefert die Zahl der Dateien.
/// Was währenddessen verschwindet, fehlt darin.
pub fn schreibe(wurzel: &Path, ziel: impl Write) -> io::Result<usize> {
    schreibe_ohne(wurzel, ziel, &|_| false)
}

/// Wie [`schreibe`], aber ohne die Dateien, für die `ohne` zutrifft.
pub fn schreibe_ohne(
    wurzel: &Path,
    ziel: impl Write,
    ohne: &dyn Fn(&str) -> bool,
) -> io::Result<usize> {
    let mut ziel = Pruefend {
        innen: ziel,
        summe: Sha256::new(),
    };
    ziel.write_all(KENNUNG)?;
    let mut liste = dateien(wurzel)?;
    liste.retain(|(rel, _, _)| !ohne(rel));
    let mut anzahl = 0;
    for (rel, pfad, _) in &liste {
        let Some(mut datei) = falls_da(fs::File::open(pfad))? else {
            continue;
        };
        let groesse = datei.metadata()?.len();
        let name = rel.as_bytes();
        let laenge = u16::try_from(name.len())
            .map_err(|_| io::Error::other(format!("Pfad zu lang: {rel}")))?;
        ziel.write_all(&laenge.to_le_bytes())?;
        ziel.write_all(name)?;
        ziel.write_all(&groesse.to_le_bytes())?;
        let kopiert = io::copy(&mut (&mut datei).take(groesse), &mut ziel)?;
        if kopiert != groesse {
            return Err(io::Error::other(format!("{rel} wurde beim Sichern kürzer")));
        }
        anzahl += 1;
    }
    ziel.write_all(&0u16.to_le_bytes())?;
    let summe = ziel.summe.finalize_reset();
    ziel.innen.write_all(&summe)?;
    ziel.innen.flush()?;
    Ok(anzahl)
}

/// Ist der Ordner leer oder fehlt er?
pub fn ist_leer(wurzel: &Path) -> bool {
    !wurzel.exists()
        || fs::read_dir(wurzel)
            .map(|mut d| d.next().is_none())
            .unwrap_or(false)
}

/// Spielt ein Archiv nach `wurzel` zurück, das leer sein muss. Liefert die
/// Zahl der Dateien. Bei jedem Fehler bleibt `wurzel` unberührt.
pub fn lies(quelle: impl Read, wurzel: &Path) -> io::Result<usize> {
    if !ist_leer(wurzel) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Der Dienst hat schon Daten. Zurückgespielt wird nur auf einen leeren Dienst.",
        ));
    }
    let neu = wurzel.with_extension("zurueck");
    if neu.exists() {
        fs::remove_dir_all(&neu)?;
    }
    fs::create_dir_all(&neu)?;
    let ergebnis = lies_nach(quelle, &neu);
    match ergebnis {
        Ok(n) => {
            if wurzel.exists() {
                fs::remove_dir(wurzel)?;
            }
            fs::rename(&neu, wurzel)?;
            Ok(n)
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&neu);
            Err(e)
        }
    }
}

fn lies_nach(quelle: impl Read, ziel: &Path) -> io::Result<usize> {
    let mut q = Pruefend {
        innen: quelle,
        summe: Sha256::new(),
    };
    let mut kennung = [0u8; KENNUNG.len()];
    q.read_exact(&mut kennung)?;
    if kennung != KENNUNG {
        return Err(kaputt("Das ist keine Rück-Sicherung des Dienstes."));
    }
    let mut anzahl = 0;
    loop {
        let mut l = [0u8; 2];
        q.read_exact(&mut l)?;
        let laenge = u16::from_le_bytes(l) as usize;
        if laenge == 0 {
            break;
        }
        let mut name = vec![0u8; laenge];
        q.read_exact(&mut name)?;
        let rel =
            String::from_utf8(name).map_err(|_| kaputt("Ein Pfad ist kein gültiger Text."))?;
        let pfad = sicherer_pfad(ziel, &rel)?;
        let mut g = [0u8; 8];
        q.read_exact(&mut g)?;
        let groesse = u64::from_le_bytes(g);
        if let Some(o) = pfad.parent() {
            fs::create_dir_all(o)?;
        }
        let mut datei = fs::File::create(&pfad)?;
        if io::copy(&mut (&mut q).take(groesse), &mut datei)? != groesse {
            return Err(kaputt("Das Archiv endet mitten in einer Datei."));
        }
        datei.sync_all()?;
        anzahl += 1;
    }
    let erwartet = q.summe.finalize_reset();
    let mut ende = [0u8; 32];
    q.innen
        .read_exact(&mut ende)
        .map_err(|_| kaputt("Dem Archiv fehlt sein Fingerabdruck."))?;
    if ende[..] != erwartet[..] {
        return Err(kaputt(
            "Der Fingerabdruck passt nicht: Das Archiv ist beschädigt.",
        ));
    }
    Ok(anzahl)
}

/// Nur Pfade innerhalb des Ziels, ohne `..`, ohne Laufwerk und Wurzel.
fn sicherer_pfad(ziel: &Path, rel: &str) -> io::Result<PathBuf> {
    let mut pfad = ziel.to_path_buf();
    for teil in rel.split('/') {
        if teil.is_empty() || teil == "." || teil == ".." || teil.contains(['\\', ':', '\0']) {
            return Err(kaputt(&format!("Unerlaubter Pfad im Archiv: {rel}")));
        }
        pfad.push(teil);
    }
    Ok(pfad)
}

fn kaputt(text: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, text.to_string())
}

/// Liest oder schreibt und rechnet dabei den Fingerabdruck mit.
struct Pruefend<T> {
    innen: T,
    summe: Sha256,
}

impl<T: Write> Write for Pruefend<T> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.innen.write(buf)?;
        self.summe.update(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.innen.flush()
    }
}

impl<T: Read> Read for Pruefend<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.innen.read(buf)?;
        self.summe.update(&buf[..n]);
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fuelle(w: &Path) {
        fs::create_dir_all(w.join("archiv/bilder")).unwrap();
        fs::write(w.join("archiv/bilder/a.bin"), vec![7u8; 300_000]).unwrap();
        fs::write(w.join("konten.toml"), "x = 1").unwrap();
        fs::write(w.join("archiv/leer"), b"").unwrap();
    }

    #[test]
    fn ein_archiv_kommt_vollstaendig_zurueck() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("a");
        fuelle(&a);
        let mut daten = Vec::new();
        assert_eq!(schreibe(&a, &mut daten).unwrap(), 3);
        let b = tmp.path().join("b");
        assert_eq!(lies(&daten[..], &b).unwrap(), 3);
        for (rel, pfad, _) in dateien(&a).unwrap() {
            assert_eq!(
                fs::read(&pfad).unwrap(),
                fs::read(b.join(&rel)).unwrap(),
                "{rel}"
            );
        }
        assert_eq!(dateien(&b).unwrap().len(), 3);
        assert_eq!(belegt(&b), 300_005);
    }

    #[test]
    fn was_waehrend_des_sicherns_verschwindet_wird_uebersprungen() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("a");
        fuelle(&a);
        let mut daten = Vec::new();
        // Gefragt wird, wenn die Liste schon steht: Dann verschwindet eine Datei.
        let n = schreibe_ohne(&a, &mut daten, &|rel| {
            if rel == "archiv/leer" {
                fs::remove_file(a.join(rel)).unwrap();
            }
            false
        })
        .unwrap();
        assert_eq!(n, 2);
        let b = tmp.path().join("b");
        assert_eq!(lies(&daten[..], &b).unwrap(), 2, "das Archiv ist gültig");
        assert!(b.join("konten.toml").exists() && !b.join("archiv/leer").exists());
    }

    #[test]
    fn ein_gefuellter_ordner_wird_nie_ueberschrieben() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("a");
        fuelle(&a);
        let mut daten = Vec::new();
        schreibe(&a, &mut daten).unwrap();
        fs::write(a.join("konten.toml"), "x = 2").unwrap();
        assert_eq!(
            lies(&daten[..], &a).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(a.join("konten.toml")).unwrap(), "x = 2");
    }

    #[test]
    fn beschaedigte_und_gekuerzte_archive_werden_abgelehnt() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("a");
        fuelle(&a);
        let mut daten = Vec::new();
        schreibe(&a, &mut daten).unwrap();
        let mut kaputt = daten.clone();
        kaputt[KENNUNG.len() + 40] ^= 1;
        assert!(lies(&kaputt[..], &tmp.path().join("b")).is_err());
        assert!(lies(&daten[..daten.len() - 10], &tmp.path().join("c")).is_err());
        assert!(
            ist_leer(&tmp.path().join("b")) && ist_leer(&tmp.path().join("c")),
            "nach einem Fehler bleibt nichts liegen"
        );
    }

    #[test]
    fn pfade_aus_dem_archiv_bleiben_im_ziel() {
        let z = Path::new("ziel");
        for boese in [
            "../x",
            "a/../../x",
            "/etc/passwd",
            "C:/x",
            "a//b",
            "a\\..\\b",
        ] {
            assert!(sicherer_pfad(z, boese).is_err(), "{boese}");
        }
        assert_eq!(
            sicherer_pfad(z, "a/b.bin").unwrap(),
            z.join("a").join("b.bin")
        );
    }
}
