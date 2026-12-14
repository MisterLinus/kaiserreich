//! Sicheres Lesen und Schreiben von Dateien.

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::fehler::{Ergebnis, Fehler};

/// Schreibt eine Datei so, dass sie nie halb geschrieben zurückbleibt: erst
/// in eine Hilfsdatei daneben, dann in einem Zug umbenennen. Wichtig, falls
/// der Stick mitten im Speichern gezogen wird.
pub fn schreibe_atomar(pfad: &Path, inhalt: &[u8]) -> Ergebnis<()> {
    let ordner = pfad.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
    let name = pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let hilfsdatei = ordner.join(format!(".{name}.{}.tmp", crate::kennung::AbsatzId::neu()));

    let schreiben = || -> std::io::Result<()> {
        let mut datei = fs::File::create(&hilfsdatei)?;
        datei.write_all(inhalt)?;
        datei.sync_all()?;
        drop(datei);
        fs::rename(&hilfsdatei, pfad)
    };
    schreiben().map_err(|quelle| {
        let _ = fs::remove_file(&hilfsdatei);
        Fehler::Datei { pfad: pfad.to_path_buf(), quelle }
    })
}

/// Liest eine Textdatei. Entfernt ein Windows-Vorzeichen (BOM) am Anfang.
pub fn lies_text(pfad: &Path) -> Ergebnis<String> {
    let bytes = fs::read(pfad).map_err(Fehler::datei(pfad))?;
    let text = String::from_utf8(bytes).map_err(|_| Fehler::KeinUtf8(pfad.to_path_buf()))?;
    Ok(match text.strip_prefix('\u{feff}') {
        Some(ohne) => ohne.to_string(),
        None => text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schreiben_ersetzt_und_hinterlaesst_keine_hilfsdateien() {
        let tmp = tempfile::tempdir().unwrap();
        let pfad = tmp.path().join("Unterordner").join("Größe.md");
        schreibe_atomar(&pfad, "erst".as_bytes()).unwrap();
        schreibe_atomar(&pfad, "dann äöü".as_bytes()).unwrap();
        assert_eq!(lies_text(&pfad).unwrap(), "dann äöü");
        let dateien: Vec<_> = fs::read_dir(pfad.parent().unwrap()).unwrap().collect();
        assert_eq!(dateien.len(), 1);
    }

    #[test]
    fn bom_und_falsche_kodierung() {
        let tmp = tempfile::tempdir().unwrap();
        let mit_bom = tmp.path().join("bom.md");
        fs::write(&mit_bom, b"\xEF\xBB\xBFHallo").unwrap();
        assert_eq!(lies_text(&mit_bom).unwrap(), "Hallo");

        let latin1 = tmp.path().join("latin1.md");
        fs::write(&latin1, b"Gr\xF6\xDFe").unwrap();
        assert!(matches!(lies_text(&latin1), Err(Fehler::KeinUtf8(_))));
        assert!(matches!(lies_text(&tmp.path().join("fehlt.md")), Err(Fehler::Datei { .. })));
    }
}
