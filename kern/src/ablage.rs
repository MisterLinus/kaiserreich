//! Sicheres Lesen und Schreiben von Dateien.
//!
//! Alles, was der Kern an Inhalten liest und schreibt, geht hier durch. Ist
//! für einen Datenordner die Verschlüsselung eingeschaltet, wird hier beim
//! Schreiben verschlüsselt und beim Lesen entschlüsselt. Der Rest des Kerns
//! merkt davon nichts.

use std::borrow::Cow;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::fehler::{Ergebnis, Fehler};
use crate::krypto;

/// Zählt jede Änderung, die die App selbst an Dateien vornimmt. Wer sich
/// Dateien merkt, etwa das Verzeichnis der Artikel, sieht daran, ob er
/// neu nachsehen muss.
#[cfg(not(test))]
static AENDERUNGEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

// In Prüfungen zählt jeder Faden für sich, damit parallele Tests sich nicht stören.
#[cfg(test)]
thread_local! {
    static AENDERUNGEN_PROBE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Wie viele Änderungen die App bisher selbst vorgenommen hat.
pub fn aenderungen() -> u64 {
    #[cfg(not(test))]
    return AENDERUNGEN.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    AENDERUNGEN_PROBE.with(|z| z.get())
}

/// Vermerkt eine Änderung, die nicht über [`schreibe_atomar`] oder
/// [`uebernimm`] lief, etwa ein Umbenennen oder Löschen.
pub fn vermerke_aenderung() {
    #[cfg(not(test))]
    AENDERUNGEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    AENDERUNGEN_PROBE.with(|z| z.set(z.get() + 1));
}

/// Entfernt eine Datei und vermerkt das.
pub fn entferne(pfad: &Path) -> std::io::Result<()> {
    vermerke_aenderung();
    crate::platte::remove_file(pfad)
}

/// Benennt eine Datei oder einen Ordner um und vermerkt das.
pub fn benenne_um(von: &Path, nach: &Path) -> std::io::Result<()> {
    vermerke_aenderung();
    crate::platte::rename(von, nach)
}

#[cfg(test)]
thread_local! {
    static SCHEITERN_NACH: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Nur für Prüfungen: Lässt nach so vielen Schreibvorgängen jeden weiteren
/// scheitern, als wäre der Datenträger voll. `None` schaltet das ab.
#[cfg(test)]
pub(crate) fn scheitere_nach(anzahl: Option<usize>) {
    SCHEITERN_NACH.with(|z| z.set(anzahl));
}

/// Wirft in Prüfungen den Fehler eines vollen Datenträgers, wenn das so
/// eingestellt ist. Sonst geschieht nichts.
pub(crate) fn probe_scheitern() -> std::io::Result<()> {
    #[cfg(test)]
    {
        let voll = SCHEITERN_NACH.with(|z| match z.get() {
            Some(0) => true,
            Some(n) => {
                z.set(Some(n - 1));
                false
            }
            None => false,
        });
        if voll {
            return Err(std::io::Error::new(std::io::ErrorKind::StorageFull, "Der Datenträger ist voll (Probe)."));
        }
    }
    Ok(())
}

pub(crate) fn hilfsdatei_fuer(pfad: &Path) -> Ergebnis<PathBuf> {
    let ordner = pfad.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    crate::platte::create_dir_all(ordner).map_err(Fehler::datei(ordner))?;
    let name = pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(ordner.join(format!(".{name}.{}.tmp", crate::kennung::AbsatzId::neu())))
}

/// Schreibt eine Datei so, dass sie nie halb geschrieben zurückbleibt: erst
/// in eine Hilfsdatei daneben, dann in einem Zug umbenennen. Wichtig, falls
/// der Stick mitten im Speichern gezogen wird.
pub fn schreibe_atomar(pfad: &Path, inhalt: &[u8]) -> Ergebnis<()> {
    let hilfsdatei = hilfsdatei_fuer(pfad)?;
    // Was schon verschlüsselt ankommt, etwa aus einer Sicherung, bleibt wie es ist.
    let inhalt: Cow<[u8]> = match krypto::schreibschluessel(pfad) {
        Some((id, schluessel)) if !krypto::ist_verschluesselt(inhalt) => Cow::Owned(krypto::verschluessle(&schluessel, id, inhalt)),
        _ => Cow::Borrowed(inhalt),
    };

    vermerke_aenderung();
    let schreiben = || -> std::io::Result<()> {
        probe_scheitern()?;
        let mut datei = crate::platte::erstelle(&hilfsdatei)?;
        datei.write_all(&inhalt)?;
        datei.sync_all()?;
        drop(datei);
        crate::platte::rename(&hilfsdatei, pfad)
    };
    schreiben().map_err(|quelle| {
        let _ = crate::platte::remove_file(&hilfsdatei);
        Fehler::Datei { pfad: pfad.to_path_buf(), quelle }
    })
}

/// Wie [`schreibe_atomar`], aber nie verschlüsselt: für Dateien, die schon
/// für sich verschlossen sind und mit keinem Schlüssel veralten sollen.
pub(crate) fn schreibe_offen(pfad: &Path, inhalt: &[u8]) -> Ergebnis<()> {
    let hilfsdatei = hilfsdatei_fuer(pfad)?;
    vermerke_aenderung();
    let schreiben = || -> std::io::Result<()> {
        probe_scheitern()?;
        let mut datei = crate::platte::erstelle(&hilfsdatei)?;
        datei.write_all(inhalt)?;
        datei.sync_all()?;
        drop(datei);
        crate::platte::rename(&hilfsdatei, pfad)
    };
    schreiben().map_err(|quelle| {
        let _ = crate::platte::remove_file(&hilfsdatei);
        Fehler::Datei { pfad: pfad.to_path_buf(), quelle }
    })
}

/// Liest den Inhalt einer Datei, gleich ob sie verschlüsselt ist.
pub fn lies_bytes(pfad: &Path) -> Ergebnis<Vec<u8>> {
    let bytes = fs::read(pfad).map_err(Fehler::datei(pfad))?;
    if krypto::ist_verschluesselt(&bytes) { krypto::entschluessle(&bytes, pfad) } else { Ok(bytes) }
}

/// Wie eine Datei an ihrem Platz liegen soll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zustand {
    /// So, wie es für diesen Platz gilt: verschlüsselt, wenn dort verschlüsselt wird.
    WieAmPlatz,
    Offen,
}

/// Kopiert eine Datei an ihren Platz, ohne sie ganz in den Speicher zu
/// laden, und ohne dass am Ziel je eine halbe Datei liegt. Je nach Platz
/// wird sie dabei verschlüsselt oder entschlüsselt.
pub fn uebernimm(quelle: &Path, ziel: &Path, zustand: Zustand) -> Ergebnis<()> {
    vermerke_aenderung();
    probe_scheitern().map_err(Fehler::datei(ziel))?;
    let hilfsdatei = hilfsdatei_fuer(ziel)?;
    let ist = krypto::datei_ist_verschluesselt(quelle);
    let schluessel = if zustand == Zustand::WieAmPlatz { krypto::schreibschluessel(ziel) } else { None };
    let kopieren = || -> Ergebnis<()> {
        let mut ein = std::io::BufReader::new(fs::File::open(quelle).map_err(Fehler::datei(quelle))?);
        let aus = crate::platte::erstelle(&hilfsdatei).map_err(Fehler::datei(&hilfsdatei))?;
        let mut aus = std::io::BufWriter::new(aus);
        match (ist, schluessel) {
            (false, Some((id, s))) => krypto::verschluessle_strom(&s, id, &mut ein, &mut aus).map_err(Fehler::datei(ziel))?,
            (true, None) => krypto::entschluessle_strom(&mut ein, &mut aus, quelle)?,
            _ => {
                std::io::copy(&mut ein, &mut aus).map_err(Fehler::datei(ziel))?;
            }
        }
        drop(ein);
        let datei = aus.into_inner().map_err(|e| Fehler::Datei { pfad: ziel.to_path_buf(), quelle: e.into_error() })?;
        datei.sync_all().map_err(Fehler::datei(ziel))?;
        drop(datei);
        crate::platte::rename(&hilfsdatei, ziel).map_err(Fehler::datei(ziel))
    };
    kopieren().inspect_err(|_| {
        let _ = crate::platte::remove_file(&hilfsdatei);
    })
}

/// Schreibt einen Strom nach `schreibort`, ohne dass dort je eine halbe
/// Datei liegt. Ob verschlüsselt wird, richtet sich nach `platz`, dem
/// endgültigen Ort der Datei; `schreibort` darf ein Nebenordner sein. Offene
/// Inhalte werden dort verschlüsselt, wo verschlüsselt wird. Verschlüsselte
/// Inhalte werden dort entschlüsselt, wo offen geschrieben wird, sofern ihr
/// Schlüssel bekannt ist; sonst bleiben sie, wie sie sind (etwa wenn eine
/// Sicherung ihren Admin-Schutz erst mitbringt). Liefert die geschriebenen Byte.
pub fn uebertrage(quelle: &mut dyn std::io::Read, schreibort: &Path, platz: &Path) -> Ergebnis<u64> {
    use std::io::Read;
    vermerke_aenderung();
    let hilfsdatei = hilfsdatei_fuer(schreibort)?;
    let schreiben = || -> Ergebnis<u64> {
        probe_scheitern().map_err(Fehler::datei(schreibort))?;
        // Der Kopf verrät, ob der Inhalt schon verschlüsselt ist.
        let mut kopf = vec![0u8; krypto::KOPF];
        let mut gelesen = 0;
        while gelesen < kopf.len() {
            match quelle.read(&mut kopf[gelesen..]).map_err(Fehler::datei(platz))? {
                0 => break,
                n => gelesen += n,
            }
        }
        kopf.truncate(gelesen);
        let ist = krypto::ist_verschluesselt(&kopf);
        let mut ganz = std::io::Cursor::new(kopf.clone()).chain(quelle);
        let datei = crate::platte::erstelle(&hilfsdatei).map_err(Fehler::datei(&hilfsdatei))?;
        let mut aus = std::io::BufWriter::with_capacity(256 * 1024, datei);
        match krypto::schreibschluessel(platz) {
            Some((id, schluessel)) if !ist => krypto::verschluessle_strom(&schluessel, id, &mut ganz, &mut aus).map_err(Fehler::datei(platz))?,
            None if ist && krypto::schluessel_bekannt(&kopf) => krypto::entschluessle_strom(&mut ganz, &mut aus, platz)?,
            _ => {
                std::io::copy(&mut ganz, &mut aus).map_err(Fehler::datei(platz))?;
            }
        }
        let datei = aus.into_inner().map_err(|e| Fehler::Datei { pfad: platz.to_path_buf(), quelle: e.into_error() })?;
        datei.sync_all().map_err(Fehler::datei(platz))?;
        let laenge = datei.metadata().map(|m| m.len()).unwrap_or(0);
        drop(datei);
        crate::platte::rename(&hilfsdatei, schreibort).map_err(Fehler::datei(schreibort))?;
        Ok(laenge)
    };
    schreiben().inspect_err(|_| {
        let _ = crate::platte::remove_file(&hilfsdatei);
    })
}

/// Liest eine Textdatei. Entfernt ein Windows-Vorzeichen (BOM) am Anfang.
pub fn lies_text(pfad: &Path) -> Ergebnis<String> {
    let bytes = lies_bytes(pfad)?;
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
    fn verschluesselt_wo_es_gilt_und_liest_beides() {
        let tmp = tempfile::tempdir().unwrap();
        let wurzel = tmp.path().join("Daten");
        let (id, s) = (krypto::zufall(), krypto::Schluessel::neu());
        krypto::merke_schluessel(id, s);
        krypto::verschluessle_unter(&wurzel, id);

        let artikel = wurzel.join("Welt/artikel/Kaiser.md");
        schreibe_atomar(&artikel, "streng geheim".as_bytes()).unwrap();
        let roh = fs::read(&artikel).unwrap();
        assert!(krypto::ist_verschluesselt(&roh) && !String::from_utf8_lossy(&roh).contains("geheim"));
        assert_eq!(lies_text(&artikel).unwrap(), "streng geheim");
        // Schon Verschlüsseltes wird nicht noch einmal verschlüsselt.
        schreibe_atomar(&artikel, &roh).unwrap();
        assert_eq!(lies_text(&artikel).unwrap(), "streng geheim");

        let einstellungen = wurzel.join("einstellungen.toml");
        schreibe_atomar(&einstellungen, b"a = 1").unwrap();
        assert_eq!(fs::read(&einstellungen).unwrap(), b"a = 1", "Einstellungen bleiben offen");

        // Ein Bild kommt von außen herein, wird dabei verschlüsselt und kommt offen wieder heraus.
        let (draussen, drinnen, zurueck) = (tmp.path().join("bild.png"), wurzel.join("Welt/hauptmenue/bild.png"), tmp.path().join("zurueck.png"));
        let bild: Vec<u8> = (0..200_000u32).map(|i| (i % 253) as u8).collect();
        fs::write(&draussen, &bild).unwrap();
        uebernimm(&draussen, &drinnen, Zustand::WieAmPlatz).unwrap();
        assert!(krypto::datei_ist_verschluesselt(&drinnen));
        assert_eq!(lies_bytes(&drinnen).unwrap(), bild);
        uebernimm(&drinnen, &zurueck, Zustand::Offen).unwrap();
        assert_eq!(fs::read(&zurueck).unwrap(), bild);
        assert_eq!(fs::read_dir(drinnen.parent().unwrap()).unwrap().count(), 1, "keine Hilfsdatei bleibt zurück");

        // Ohne Schlüssel bleibt Verschlüsseltes zu.
        krypto::vergiss_schluessel(id);
        assert!(lies_text(&artikel).is_err());
        assert_eq!(lies_text(&einstellungen).unwrap(), "a = 1");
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
