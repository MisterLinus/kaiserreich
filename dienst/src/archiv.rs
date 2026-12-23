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
//! unbeschädigt ist. Erst wenn alles gelesen und geprüft ist, tritt der neue
//! Ordner an seine Stelle. Lagen dort schon Daten, geht das nur ausdrücklich;
//! sie kommen dann beiseite und werden nicht überschrieben.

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

/// Liegt hier keine einzige Datei? Lässt sich das nicht feststellen, gilt der
/// Ordner als gefüllt.
pub fn ist_leer(wurzel: &Path) -> bool {
    dateien(wurzel).map(|d| d.is_empty()).unwrap_or(false)
}

/// Hierhin wird ausgepackt. Was hier liegt, ist vielleicht unvollständig.
pub fn auspackort(wurzel: &Path) -> PathBuf {
    wurzel.with_extension("zurueck")
}

/// Hier liegt ein ganz geprüfter Stand, der nur noch an seinen Platz muss.
fn bereitort(wurzel: &Path) -> PathBuf {
    wurzel.with_extension("bereit")
}

/// Hierhin empfängt der Dienst das Archiv.
pub fn empfangsort(wurzel: &Path) -> PathBuf {
    wurzel.with_extension("empfang")
}

/// Packt ein Archiv neben `wurzel` aus und prüft es ganz. An `wurzel` ändert
/// sich nichts. Liefert den Ort und die Zahl der Dateien.
pub fn bereite_vor(quelle: impl Read, wurzel: &Path) -> io::Result<(PathBuf, usize)> {
    let neu = auspackort(wurzel);
    if neu.exists() {
        fs::remove_dir_all(&neu)?;
    }
    fs::create_dir_all(&neu)?;
    match lies_nach(quelle, &neu) {
        Ok(n) => Ok((neu, n)),
        Err(e) => {
            let _ = fs::remove_dir_all(&neu);
            Err(e)
        }
    }
}

/// Verwirft, was [`bereite_vor`] ausgepackt hat.
pub fn verwirf(wurzel: &Path) {
    let _ = fs::remove_dir_all(auspackort(wurzel));
}

/// Bringt einen vorbereiteten Stand an seinen Platz. Liegen dort schon Daten,
/// geht das nur mit `ersetzen`: Sie kommen dann in einem Schritt beiseite,
/// gelöscht wird nichts. Liefert den Namen des Ordners, in dem sie liegen.
/// Scheitert ein Schritt, gelten die bisherigen Daten weiter.
pub fn setze_ein(wurzel: &Path, ersetzen: bool, jetzt: u64) -> io::Result<Option<String>> {
    let leer = ist_leer(wurzel);
    if !leer && !ersetzen {
        verwirf(wurzel);
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Der Dienst hat schon Daten. Zurückgespielt wird nur auf einen leeren Dienst.",
        ));
    }
    let bereit = bereitort(wurzel);
    if bereit.exists() {
        fs::remove_dir_all(&bereit)?;
    }
    fs::rename(auspackort(wurzel), &bereit)?;
    let mut beiseite = None;
    let ergebnis = (|| {
        if leer {
            if wurzel.exists() {
                fs::remove_dir_all(wurzel)?;
            }
        } else {
            let ziel = freier_platz_beiseite(wurzel, jetzt);
            fs::rename(wurzel, &ziel)?;
            beiseite = Some(ziel);
        }
        fs::rename(&bereit, wurzel)
    })();
    if let Err(f) = ergebnis {
        if let Some(alt) = &beiseite {
            fs::rename(alt, wurzel)?;
        }
        let _ = fs::remove_dir_all(&bereit);
        return Err(f);
    }
    Ok(beiseite.and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())))
}

/// Führt beim Start zu Ende, was ein Ausfall mitten im Zurückspielen offen
/// ließ, und räumt halb Ausgepacktes weg.
pub fn beim_start(wurzel: &Path) -> io::Result<()> {
    let _ = fs::remove_file(empfangsort(wurzel));
    verwirf(wurzel);
    let bereit = bereitort(wurzel);
    if !bereit.exists() {
        return Ok(());
    }
    if !ist_leer(wurzel) {
        // Der Ausfall kam vor dem ersten Schritt: Es gelten die bisherigen Daten.
        return fs::remove_dir_all(&bereit);
    }
    if wurzel.exists() {
        fs::remove_dir_all(wurzel)?;
    }
    fs::rename(&bereit, wurzel)
}

/// So lange bleiben beiseitegelegte Daten liegen.
pub const BEISEITE_FRIST: u64 = 30 * 24 * 60 * 60;

fn beiseite_vorsatz(wurzel: &Path) -> String {
    let name = wurzel.file_name().unwrap_or_default().to_string_lossy();
    format!("{name}.beiseite-")
}

fn freier_platz_beiseite(wurzel: &Path, jetzt: u64) -> PathBuf {
    let vorsatz = beiseite_vorsatz(wurzel);
    (jetzt..)
        .map(|t| wurzel.with_file_name(format!("{vorsatz}{t}")))
        .find(|p| !p.exists())
        .unwrap_or_else(|| wurzel.with_file_name(vorsatz))
}

/// Entfernt beiseitegelegte Daten, deren Frist um ist.
pub fn raeume_beiseitegelegtes(wurzel: &Path, jetzt: u64) {
    let vorsatz = beiseite_vorsatz(wurzel);
    for e in wurzel.parent().and_then(|o| fs::read_dir(o).ok()).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let seit = name.strip_prefix(&vorsatz).and_then(|z| z.parse::<u64>().ok());
        if seit.is_some_and(|s| jetzt.saturating_sub(s) >= BEISEITE_FRIST) {
            let _ = fs::remove_dir_all(e.path());
        }
    }
}

/// Spielt ein Archiv nach `wurzel` zurück, das leer sein muss. Liefert die
/// Zahl der Dateien. Bei jedem Fehler bleibt `wurzel` unberührt.
pub fn lies(quelle: impl Read, wurzel: &Path) -> io::Result<usize> {
    let (_, n) = bereite_vor(quelle, wurzel)?;
    setze_ein(wurzel, false, 0)?;
    Ok(n)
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
    // Nichts darf hinter dem Fingerabdruck stehen.
    if q.innen.read(&mut [0u8; 1])? != 0 {
        return Err(kaputt("Hinter dem Archiv steht noch etwas."));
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
    fn ersetzen_legt_die_bisherigen_daten_beiseite() {
        let tmp = tempfile::tempdir().unwrap();
        let (a, b) = (tmp.path().join("a"), tmp.path().join("daten"));
        fuelle(&a);
        let mut daten = Vec::new();
        schreibe(&a, &mut daten).unwrap();
        fs::create_dir_all(&b).unwrap();
        fs::write(b.join("konten.toml"), "bisher").unwrap();

        // Ein beschädigtes Archiv kommt gar nicht erst so weit.
        assert!(bereite_vor(&daten[..daten.len() - 1], &b).is_err());
        let mut mehr = daten.clone();
        mehr.push(0);
        assert!(bereite_vor(&mehr[..], &b).is_err());
        assert_eq!(fs::read_to_string(b.join("konten.toml")).unwrap(), "bisher");

        for runde in 0..2 {
            bereite_vor(&daten[..], &b).unwrap();
            let name = setze_ein(&b, true, 1000).unwrap().unwrap();
            assert_eq!(name, format!("daten.beiseite-{}", 1000 + runde));
            assert_eq!(dateien(&b).unwrap().len(), 3);
        }
        let alt = tmp.path().join("daten.beiseite-1000");
        assert_eq!(fs::read_to_string(alt.join("konten.toml")).unwrap(), "bisher");
        raeume_beiseitegelegtes(&b, 1000 + BEISEITE_FRIST - 1);
        assert!(alt.exists());
        raeume_beiseitegelegtes(&b, 1000 + BEISEITE_FRIST);
        assert!(!alt.exists() && tmp.path().join("daten.beiseite-1001").exists());
        assert_eq!(dateien(&b).unwrap().len(), 3);
    }

    #[test]
    fn ein_ausfall_beim_einsetzen_laesst_einen_ganzen_stand() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path().join("daten");
        // Vor dem Beiseitelegen: Es gelten die bisherigen Daten.
        fs::create_dir_all(&w).unwrap();
        fs::write(w.join("x"), "bisher").unwrap();
        fs::create_dir_all(bereitort(&w)).unwrap();
        fs::write(bereitort(&w).join("x"), "neu").unwrap();
        fs::create_dir_all(auspackort(&w)).unwrap();
        fs::write(empfangsort(&w), "halb").unwrap();
        beim_start(&w).unwrap();
        assert_eq!(fs::read_to_string(w.join("x")).unwrap(), "bisher");
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
        // Danach: Der geprüfte Stand kommt an seinen Platz.
        fs::rename(&w, tmp.path().join("daten.beiseite-5")).unwrap();
        fs::create_dir_all(bereitort(&w)).unwrap();
        fs::write(bereitort(&w).join("x"), "neu").unwrap();
        beim_start(&w).unwrap();
        assert_eq!(fs::read_to_string(w.join("x")).unwrap(), "neu");
        assert!(tmp.path().join("daten.beiseite-5/x").exists());
        beim_start(&w).unwrap();
        assert_eq!(fs::read_to_string(w.join("x")).unwrap(), "neu");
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
