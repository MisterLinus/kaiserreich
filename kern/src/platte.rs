//! Das Tor zur Festplatte: Alles, was die App anlegt, ändert, umbenennt oder
//! löscht, geht hier durch (0.5.0, Schritt 1).
//!
//! In der gewöhnlichen App ist das Tor offen und tut nichts. Die Testversion
//! setzt gleich beim Start mit [`begrenze`] einen Ordner als Grenze. Danach
//! scheitert jeder Schreibversuch außerhalb davon, egal welche Funktion ihn
//! auslöst. Verknüpfungen von Windows helfen nicht vorbei: Verglichen wird
//! der Ort, an dem die Datei wirklich läge.
//!
//! Ein Test liest den Quelltext und verbietet, an diesem Tor vorbei zu
//! schreiben.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{Error, ErrorKind, Result};
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

static GRENZE: OnceLock<PathBuf> = OnceLock::new();

/// Ab jetzt schreibt dieses Programm nur noch in `ordner`. Lässt sich bis zum
/// Ende des Programms weder aufheben noch verschieben.
pub fn begrenze(ordner: &Path) -> Result<()> {
    let ordner = fs::canonicalize(ordner)?;
    if GRENZE.get_or_init(|| ordner.clone()) == &ordner { Ok(()) } else { Err(Error::other("Die Grenze steht schon fest.")) }
}

fn verboten(pfad: &Path) -> Error {
    Error::new(ErrorKind::PermissionDenied, format!("Die Testversion schreibt nur in ihren eigenen Ordner, nicht nach „{}“", pfad.display()))
}

/// Wo `pfad` wirklich liegt oder läge: Der vorhandene Teil wird samt
/// Verknüpfungen aufgelöst, der Rest angehängt.
fn wirklicher_ort(pfad: &Path) -> Result<PathBuf> {
    let ganz = std::path::absolute(pfad)?;
    if ganz.components().any(|t| t == Component::ParentDir) {
        return Err(verboten(pfad));
    }
    let mut rest: Vec<OsString> = Vec::new();
    let mut da = ganz.as_path();
    loop {
        // Eine Verknüpfung ins Leere gilt als vorhanden und fällt damit durch.
        if fs::symlink_metadata(da).is_ok() {
            let mut ort = fs::canonicalize(da)?;
            ort.extend(rest.iter().rev());
            return Ok(ort);
        }
        rest.push(da.file_name().ok_or_else(|| verboten(pfad))?.to_os_string());
        da = da.parent().ok_or_else(|| verboten(pfad))?;
    }
}

/// Ob `pfad` in `ordner` liegt oder läge, auch über eine Verknüpfung. Der
/// Ordner selbst zählt dazu.
pub fn liegt_in(pfad: &Path, ordner: &Path) -> Result<bool> {
    Ok(wirklicher_ort(pfad)?.starts_with(wirklicher_ort(ordner)?))
}

/// Darf an diese Stelle geschrieben werden?
pub fn erlaubt(pfad: &Path) -> Result<()> {
    match GRENZE.get() {
        Some(grenze) if !wirklicher_ort(pfad)?.starts_with(grenze) => Err(verboten(pfad)),
        _ => Ok(()),
    }
}

/// Löschen und Umbenennen treffen den Eintrag selbst und nicht das, worauf
/// eine Verknüpfung zeigt. Es zählt also der Ordner, in dem er liegt. Die
/// Grenze selbst bleibt dabei unantastbar.
fn eintrag_erlaubt(pfad: &Path) -> Result<()> {
    if GRENZE.get().is_none() {
        return Ok(());
    }
    let ganz = std::path::absolute(pfad)?;
    erlaubt(ganz.parent().ok_or_else(|| verboten(pfad))?)
}

pub fn write(pfad: impl AsRef<Path>, inhalt: impl AsRef<[u8]>) -> Result<()> {
    erlaubt(pfad.as_ref())?;
    fs::write(pfad, inhalt)
}

/// Wie `File::create`.
pub fn erstelle(pfad: impl AsRef<Path>) -> Result<File> {
    erlaubt(pfad.as_ref())?;
    File::create(pfad)
}

/// Kehrt erst zurück, wenn die Datei auch einen Stromausfall überstünde.
pub fn sichere(pfad: impl AsRef<Path>) -> Result<()> {
    erlaubt(pfad.as_ref())?;
    fs::OpenOptions::new().write(true).open(pfad)?.sync_all()
}

/// Setzt die Änderungszeit einer vorhandenen Datei.
pub fn setze_zeit(pfad: impl AsRef<Path>, zeit: SystemTime) -> Result<()> {
    erlaubt(pfad.as_ref())?;
    fs::OpenOptions::new().write(true).open(pfad)?.set_modified(zeit)
}

pub fn copy(von: impl AsRef<Path>, nach: impl AsRef<Path>) -> Result<u64> {
    erlaubt(nach.as_ref())?;
    fs::copy(von, nach)
}

pub fn rename(von: impl AsRef<Path>, nach: impl AsRef<Path>) -> Result<()> {
    eintrag_erlaubt(von.as_ref())?;
    eintrag_erlaubt(nach.as_ref())?;
    fs::rename(von, nach)
}

pub fn create_dir_all(pfad: impl AsRef<Path>) -> Result<()> {
    // Was schon da ist, wird nicht verändert.
    if pfad.as_ref().is_dir() {
        return Ok(());
    }
    erlaubt(pfad.as_ref())?;
    fs::create_dir_all(pfad)
}

pub fn remove_file(pfad: impl AsRef<Path>) -> Result<()> {
    eintrag_erlaubt(pfad.as_ref())?;
    fs::remove_file(pfad)
}

pub fn remove_dir(pfad: impl AsRef<Path>) -> Result<()> {
    eintrag_erlaubt(pfad.as_ref())?;
    fs::remove_dir(pfad)
}

pub fn remove_dir_all(pfad: impl AsRef<Path>) -> Result<()> {
    eintrag_erlaubt(pfad.as_ref())?;
    fs::remove_dir_all(pfad)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    fn quellen(ordner: &Path, alle: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(ordner).unwrap().flatten() {
            let pfad = e.path();
            if pfad.is_dir() {
                quellen(&pfad, alle);
            } else if pfad.extension().is_some_and(|x| x == "rs") {
                alle.push(pfad);
            }
        }
    }

    /// Schreibt eine neue Stelle direkt auf die Platte, gälte die Grenze der
    /// Testversion dort nicht. Das fällt hier auf, auch bei Korrekturen, die
    /// aus 0.4.X herüberkommen.
    #[test]
    fn niemand_schreibt_am_tor_vorbei() {
        let kern = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut alle = Vec::new();
        quellen(&kern.join("src"), &mut alle);
        quellen(&kern.join("../src-tauri/src"), &mut alle);
        assert!(alle.len() > 60, "die Quelltexte wurden gefunden: {}", alle.len());
        let verboten = ["write(", "write)", "rename", "remove_file", "remove_dir", "create_dir", "copy", "hard_link", "soft_link", "set_permissions", "OpenOptions"];
        let mut funde = Vec::new();
        for datei in alle {
            let name = datei.file_name().unwrap().to_string_lossy().into_owned();
            if name == "platte.rs" || name == "tests.rs" || name.ends_with("_tests.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&datei).unwrap();
            let zeilen: Vec<&str> = text.lines().collect();
            for (i, zeile) in zeilen.iter().enumerate() {
                let test = zeile.starts_with("#[cfg(") && zeile.contains("test") && zeilen.get(i + 1).is_some_and(|z| z.contains("mod ") && z.ends_with('{'));
                if test {
                    break;
                }
                let direkt = zeile.match_indices("fs::").any(|(stelle, _)| verboten.iter().any(|v| zeile[stelle + 4..].starts_with(v)));
                if direkt || ["File::create", "File::options", "OpenOptions", "use std::fs::{", "std::os::windows::fs::symlink"].iter().any(|v| zeile.contains(v)) && !zeile.trim_start().starts_with("//") {
                    funde.push(format!("{name}:{}: {}", i + 1, zeile.trim()));
                }
            }
        }
        assert!(funde.is_empty(), "diese Stellen müssen über `platte` gehen:\n{}", funde.join("\n"));
    }
}
