//! Was nur auf diesem Gerät gilt: der Merkzettel für „Angemeldet bleiben“.
//!
//! Der Merkzettel enthält den Hauptschlüssel. Er liegt deshalb nie im
//! Datenordner (der auf dem Stick mitreist), sondern beim Windows-Konto, und
//! Windows verschlüsselt ihn so, dass nur dieses Konto auf diesem PC ihn
//! wieder öffnen kann. Die Regeln, wann ein Merkzettel gilt, stehen im Kern
//! (`kern/src/schutz.rs`).

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::schutz::Anmeldung;

use crate::{Zustand, sperre};

#[cfg(windows)]
pub(crate) mod system {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData};

    fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr().cast_mut() }
    }

    /// Übernimmt, was Windows geliefert hat, und gibt dessen Speicher frei.
    fn nimm(aus: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        // Sicher, weil Windows bei Erfolg genau `cbData` Byte ab `pbData`
        // bereitstellt und der Speicher danach mit LocalFree freizugeben ist.
        unsafe {
            let bytes = std::slice::from_raw_parts(aus.pbData, aus.cbData as usize).to_vec();
            std::ptr::write_bytes(aus.pbData, 0, aus.cbData as usize);
            LocalFree(aus.pbData.cast());
            bytes
        }
    }

    /// `zweck` bindet das Verschlossene an eine Verwendung.
    pub fn verschliesse(zweck: &[u8], klar: &[u8]) -> Option<Vec<u8>> {
        let (ein, zusatz) = (blob(klar), blob(zweck));
        let mut aus = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // Sicher, weil alle Zeiger auf gültige, für die Dauer des Aufrufs lebende Daten zeigen.
        let ok = unsafe { CryptProtectData(&ein, std::ptr::null(), &zusatz, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut aus) };
        (ok != 0 && !aus.pbData.is_null()).then(|| nimm(aus))
    }

    pub fn oeffne(zweck: &[u8], verschlossen: &[u8]) -> Option<Vec<u8>> {
        let (ein, zusatz) = (blob(verschlossen), blob(zweck));
        let mut aus = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // Sicher aus demselben Grund wie oben.
        let ok = unsafe { CryptUnprotectData(&ein, std::ptr::null_mut(), &zusatz, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut aus) };
        (ok != 0 && !aus.pbData.is_null()).then(|| nimm(aus))
    }
}

#[cfg(not(windows))]
pub(crate) mod system {
    pub fn verschliesse(_zweck: &[u8], _klar: &[u8]) -> Option<Vec<u8>> {
        None
    }
    pub fn oeffne(_zweck: &[u8], _verschlossen: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

/// Zweck des Merkzettels. Wer ihn ändert, macht alle vorhandenen unlesbar.
const ZUSATZ: &[u8] = b"Kaiserreich/angemeldet-bleiben";

/// Ob dieses Gerät „Angemeldet bleiben“ kann.
pub(crate) fn moeglich(zustand: &Zustand) -> bool {
    cfg!(windows) && zustand.umgebung.merkdatei.is_some()
}

pub(crate) fn jetzt() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Wo der Merkzettel für diesen Datenordner liegt: beim Windows-Konto, je
/// Datenordner eine Datei.
fn merkdatei(zustand: &Zustand, daten: &Datenordner) -> Option<PathBuf> {
    merkdatei_fuer(zustand, daten, "")
}

/// Der Merkzettel eines Spielers liegt daneben, getrennt von dem des Admins.
fn spieler_merkdatei(zustand: &Zustand, daten: &Datenordner) -> Option<PathBuf> {
    merkdatei_fuer(zustand, daten, "-spieler")
}

fn merkdatei_fuer(zustand: &Zustand, daten: &Datenordner, zusatz: &str) -> Option<PathBuf> {
    let ordner = zustand.umgebung.merkdatei.as_ref()?.parent()?.join("angemeldet");
    let kennung = daten.kennung().filter(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric()))?;
    Some(ordner.join(format!("{kennung}{zusatz}.bin")))
}

/// Legt einen Merkzettel verschlossen ab.
fn lege_ab(datei: &std::path::Path, mut zettel: Vec<u8>) -> Result<(), Fehler> {
    let geht_nicht = |grund: &str| Fehler::Fenster { grund: format!("„Angemeldet bleiben“ geht auf diesem Gerät nicht: {grund}") };
    let verschlossen = system::verschliesse(ZUSATZ, &zettel);
    zettel.fill(0);
    let verschlossen = verschlossen.ok_or_else(|| geht_nicht("Windows konnte den Merkzettel nicht verschließen."))?;
    if let Some(ordner) = datei.parent() {
        kaiserreich_kern::platte::create_dir_all(ordner).map_err(|e| geht_nicht(&e.to_string()))?;
    }
    kaiserreich_kern::platte::write(datei, verschlossen).map_err(|e| geht_nicht(&e.to_string()))
}

/// Wie [`merke`], für einen angemeldeten Spieler.
pub(crate) fn merke_spieler(zustand: &Zustand, daten: &Datenordner, anmeldung: &kaiserreich_kern::konten::Spieleranmeldung) -> Result<u64, Fehler> {
    let datei = spieler_merkdatei(zustand, daten).ok_or_else(|| Fehler::Fenster { grund: "„Angemeldet bleiben“ geht auf diesem Gerät nicht: Es gibt hier keinen Platz dafür.".into() })?;
    let (zettel, ablauf) = daten.merke_spieler(anmeldung, jetzt())?;
    lege_ab(&datei, zettel)?;
    *sperre(&zustand.merken_bis) = Some(ablauf);
    Ok(ablauf)
}

/// Wie [`versuche`], für einen Spieler. Ein gesperrtes oder gelöschtes
/// Konto kommt so nicht hinein; sein Zettel wird weggeworfen.
pub(crate) fn versuche_spieler(zustand: &Zustand) -> Option<kaiserreich_kern::konten::Spieleranmeldung> {
    let daten = zustand.datenordner_offen().ok()?;
    if !daten.ist_geschuetzt() {
        return None;
    }
    let datei = spieler_merkdatei(zustand, &daten)?;
    let verschlossen = std::fs::read(&datei).ok()?;
    let ergebnis = system::oeffne(ZUSATZ, &verschlossen).and_then(|mut zettel| {
        let ergebnis = daten.melde_spieler_an_gemerkt(&zettel, jetzt()).ok();
        zettel.fill(0);
        ergebnis
    });
    match ergebnis {
        Some((anmeldung, bis)) => {
            *sperre(&zustand.merken_bis) = Some(bis);
            Some(anmeldung)
        }
        None => {
            let _ = kaiserreich_kern::platte::remove_file(&datei);
            None
        }
    }
}

/// Die Sitzung eines Spielers beim Server (Schritt 12b). Sie liegt wie der
/// Merkzettel beim Windows-Konto, nie im Datenordner.
fn sitzungsdatei(zustand: &Zustand, daten: &Datenordner) -> Option<PathBuf> {
    merkdatei_fuer(zustand, daten, "-sitzung")
}

pub(crate) fn lege_sitzung_ab(zustand: &Zustand, daten: &Datenordner, sitzung: &str) -> Result<(), Fehler> {
    let datei = sitzungsdatei(zustand, daten).ok_or_else(|| Fehler::Fenster { grund: "Die Anmeldung beim Server lässt sich auf diesem Gerät nicht merken.".into() })?;
    lege_ab(&datei, sitzung.as_bytes().to_vec())
}

pub(crate) fn sitzung(zustand: &Zustand, daten: &Datenordner) -> Option<String> {
    let verschlossen = std::fs::read(sitzungsdatei(zustand, daten)?).ok()?;
    String::from_utf8(system::oeffne(ZUSATZ, &verschlossen)?).ok()
}

pub(crate) fn vergiss_sitzung(zustand: &Zustand, daten: &Datenordner) {
    if let Some(d) = sitzungsdatei(zustand, daten) {
        let _ = kaiserreich_kern::platte::remove_file(d);
    }
}

/// Stellt für diese Anmeldung einen Merkzettel aus und legt ihn ab.
pub(crate) fn merke(zustand: &Zustand, daten: &Datenordner, anmeldung: &Anmeldung) -> Result<u64, Fehler> {
    let geht_nicht = |grund: &str| Fehler::Fenster { grund: format!("„Angemeldet bleiben“ geht auf diesem Gerät nicht: {grund}") };
    let datei = merkdatei(zustand, daten).ok_or_else(|| geht_nicht("Es gibt hier keinen Platz dafür."))?;
    let (mut zettel, ablauf) = daten.merke_anmeldung(anmeldung, jetzt())?;
    let verschlossen = system::verschliesse(ZUSATZ, &zettel);
    zettel.fill(0);
    let verschlossen = verschlossen.ok_or_else(|| geht_nicht("Windows konnte den Merkzettel nicht verschließen."))?;
    if let Some(ordner) = datei.parent() {
        kaiserreich_kern::platte::create_dir_all(ordner).map_err(|e| geht_nicht(&e.to_string()))?;
    }
    kaiserreich_kern::platte::write(&datei, verschlossen).map_err(|e| geht_nicht(&e.to_string()))?;
    *sperre(&zustand.merken_bis) = Some(ablauf);
    Ok(ablauf)
}

/// Wirft den Merkzettel dieses Geräts weg. Andere Geräte bleiben angemeldet.
pub(crate) fn vergiss(zustand: &Zustand) {
    if let Ok(daten) = zustand.datenordner_offen() {
        for datei in [merkdatei(zustand, &daten), spieler_merkdatei(zustand, &daten)].into_iter().flatten() {
            let _ = kaiserreich_kern::platte::remove_file(datei);
        }
    }
    *sperre(&zustand.merken_bis) = None;
}

/// Versucht, mit dem Merkzettel dieses Geräts anzumelden. Gilt er nicht
/// mehr, wird er weggeworfen.
pub(crate) fn versuche(zustand: &Zustand) -> Option<Anmeldung> {
    let daten = zustand.datenordner_offen().ok()?;
    if !daten.ist_geschuetzt() {
        return None;
    }
    let datei = merkdatei(zustand, &daten)?;
    let verschlossen = std::fs::read(&datei).ok()?;
    let ergebnis = system::oeffne(ZUSATZ, &verschlossen).and_then(|mut zettel| {
        let ergebnis = daten.melde_an_gemerkt(&zettel, jetzt()).ok();
        zettel.fill(0);
        ergebnis
    });
    match ergebnis {
        Some((anmeldung, bis)) => {
            *sperre(&zustand.merken_bis) = Some(bis);
            Some(anmeldung)
        }
        None => {
            let _ = kaiserreich_kern::platte::remove_file(&datei);
            None
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::ZUSATZ;
    use super::system::{oeffne, verschliesse};

    #[test]
    fn windows_verschliesst_und_oeffnet_wieder() {
        let klar = b"Hauptschluessel und Ablaufdatum".to_vec();
        let verschlossen = verschliesse(ZUSATZ, &klar).expect("Windows verschließt");
        assert_ne!(verschlossen, klar);
        assert!(!verschlossen.windows(klar.len()).any(|f| f == klar.as_slice()), "der Klartext steckt nicht lesbar darin");
        assert_eq!(oeffne(ZUSATZ, &verschlossen).unwrap(), klar);
        let mut kaputt = verschlossen.clone();
        let mitte = kaputt.len() / 2;
        kaputt[mitte] ^= 0xff;
        assert_eq!(oeffne(ZUSATZ, &kaputt), None, "Verändertes öffnet sich nicht");
        assert_eq!(oeffne(ZUSATZ, b"gar kein Merkzettel"), None);
    }
}

/// Markiert einen Ordner in Windows als versteckt oder zeigt ihn wieder.
/// Scheitert das, bleibt er, wie er ist; es ist nur eine Frage der Ordnung.
pub(crate) fn setze_versteckt(ordner: &std::path::Path, versteckt: bool) {
    if kaiserreich_kern::platte::erlaubt(ordner).is_err() {
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, GetFileAttributesW, INVALID_FILE_ATTRIBUTES, SetFileAttributesW};
        let breit: Vec<u16> = ordner.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        // SAFETY: `breit` ist ein mit Null abgeschlossener Pfad und lebt bis nach den Aufrufen.
        unsafe {
            let jetzt = GetFileAttributesW(breit.as_ptr());
            if jetzt == INVALID_FILE_ATTRIBUTES {
                return;
            }
            let soll = if versteckt { jetzt | FILE_ATTRIBUTE_HIDDEN } else { jetzt & !FILE_ATTRIBUTE_HIDDEN };
            if soll != jetzt {
                SetFileAttributesW(breit.as_ptr(), soll);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (ordner, versteckt);
}

/// Nur für Prüfungen: ob Windows den Ordner als versteckt führt.
#[cfg(all(test, windows))]
pub(crate) fn ist_versteckt(ordner: &std::path::Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    std::fs::metadata(ordner).is_ok_and(|m| m.file_attributes() & 0x2 != 0)
}

#[cfg(all(test, windows))]
mod versteckt_tests {
    /// Der Schalter versteckt den Ordner und zeigt ihn wieder; der Inhalt bleibt.
    #[test]
    fn ordner_wird_versteckt_und_wieder_gezeigt() {
        let tmp = std::env::temp_dir().join(format!("kaiserreich-versteckt-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("a.zip"), b"x").unwrap();
        super::setze_versteckt(&tmp, true);
        assert!(super::ist_versteckt(&tmp));
        super::setze_versteckt(&tmp, false);
        assert!(!super::ist_versteckt(&tmp));
        assert_eq!(std::fs::read(tmp.join("a.zip")).unwrap(), b"x");
        std::fs::remove_dir_all(&tmp).unwrap();
    }
}
