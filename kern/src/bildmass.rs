//! Breite und Höhe eines Bildes, nur aus dem Kopf der Datei gelesen.
//!
//! Die Artikelseite braucht das Seitenverhältnis, bevor das Bild da ist,
//! damit der Rahmen beim Laden nicht springt. Gelesen wird über
//! [`krypto::lies_bereich`], also auch in verschlüsselten Welten und ohne das
//! ganze Bild. Was sich nicht lesen lässt, hat kein Maß.

use crate::krypto;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

/// Breite und Höhe in Bildpunkten, wie sie in der Datei stehen. Eine Drehung
/// aus den Kameradaten ist nicht eingerechnet.
pub type Bildmass = (u32, u32);

/// So viel wird auf einmal gelesen.
const STUECK: u64 = 32 * 1024;
/// So viele Abschnitte einer JPEG-Datei werden höchstens übersprungen.
const HOECHSTENS_ABSCHNITTE: usize = 500;
/// So viele Bilder merkt sich die App.
const HOECHSTENS_GEMERKT: usize = 4096;

/// Zu welcher Fassung einer Datei das Maß gehört.
type Fassung = (SystemTime, u64);

fn gemerkt() -> &'static Mutex<HashMap<PathBuf, (Fassung, Option<Bildmass>)>> {
    static LAGER: OnceLock<Mutex<HashMap<PathBuf, (Fassung, Option<Bildmass>)>>> = OnceLock::new();
    LAGER.get_or_init(Default::default)
}

/// Das Maß eines Bildes. Bleibt gemerkt, solange die Datei gleich bleibt.
pub fn bildmass(pfad: &Path) -> Option<Bildmass> {
    let angaben = std::fs::metadata(pfad).ok()?;
    let fassung = (angaben.modified().ok()?, angaben.len());
    if let Some((bekannt, mass)) = gemerkt().lock().unwrap_or_else(|e| e.into_inner()).get(pfad)
        && *bekannt == fassung
    {
        return *mass;
    }
    // Ein Lesefehler wird nicht gemerkt: Nach dem Anmelden geht es vielleicht.
    let (anfang, _) = krypto::lies_bereich(pfad, 0, STUECK).ok()?;
    let mass = aus_kopf(&anfang, |start| krypto::lies_bereich(pfad, start, 16).map(|(b, _)| b).unwrap_or_default()).filter(|(b, h)| *b > 0 && *h > 0);
    let mut lager = gemerkt().lock().unwrap_or_else(|e| e.into_inner());
    if lager.len() >= HOECHSTENS_GEMERKT {
        lager.clear();
    }
    lager.insert(pfad.to_path_buf(), (fassung, mass));
    mass
}

fn be16(b: &[u8], i: usize) -> Option<u32> {
    Some(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?).into())
}
fn le16(b: &[u8], i: usize) -> Option<u32> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?).into())
}
fn le24(b: &[u8], i: usize) -> Option<u32> {
    let t = b.get(i..i + 3)?;
    Some(u32::from_le_bytes([t[0], t[1], t[2], 0]))
}
fn be32(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?))
}
fn le32(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// Das Maß aus dem Anfang der Datei. Die Art erkennt der Inhalt, nicht die
/// Endung. `nach` liest 16 Byte ab einer Stelle, falls der Anfang nicht reicht.
fn aus_kopf(b: &[u8], nach: impl Fn(u64) -> Vec<u8>) -> Option<Bildmass> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some((be32(b, 16)?, be32(b, 20)?));
    }
    if b.starts_with(b"GIF8") {
        return Some((le16(b, 6)?, le16(b, 8)?));
    }
    if b.starts_with(b"BM") {
        // Sehr alte Dateien haben einen kurzen Kopf mit zwei Byte je Angabe.
        if le32(b, 14)? == 12 {
            return Some((le16(b, 18)?, le16(b, 20)?));
        }
        return Some(((le32(b, 18)? as i32).unsigned_abs(), (le32(b, 22)? as i32).unsigned_abs()));
    }
    if b.starts_with(b"RIFF") && b.get(8..12)? == b"WEBP" {
        return match b.get(12..16)? {
            b"VP8 " => Some((le16(b, 26)? & 0x3fff, le16(b, 28)? & 0x3fff)),
            b"VP8L" => {
                let w = le32(b, 21)?;
                Some(((w & 0x3fff) + 1, ((w >> 14) & 0x3fff) + 1))
            }
            b"VP8X" => Some((le24(b, 24)? + 1, le24(b, 27)? + 1)),
            _ => None,
        };
    }
    if b.get(4..8) == Some(b"ftyp") {
        // AVIF nennt auch die Maße von Kacheln: Das größte ist das Bild.
        return (0..b.len().saturating_sub(16)).filter(|i| &b[*i..i + 4] == b"ispe").filter_map(|i| Some((be32(b, i + 8)?, be32(b, i + 12)?))).max_by_key(|(w, h)| u64::from(*w) * u64::from(*h));
    }
    if b.starts_with(&[0xff, 0xd8]) {
        return aus_jpeg(b, nach);
    }
    None
}

/// Bei JPEG steht das Maß hinter den Kameradaten, dem Vorschaubild und den
/// Farbangaben. Die Abschnitte werden nur übersprungen, nicht gelesen.
fn aus_jpeg(b: &[u8], nach: impl Fn(u64) -> Vec<u8>) -> Option<Bildmass> {
    let mut stelle = 2u64;
    for _ in 0..HOECHSTENS_ABSCHNITTE {
        let i = stelle as usize;
        let kopf = match b.get(i..i + 16) {
            Some(teil) => teil.to_vec(),
            None => nach(stelle),
        };
        if *kopf.first()? != 0xff {
            return None;
        }
        match *kopf.get(1)? {
            // Füllbyte
            0xff => stelle += 1,
            // Marken ohne Inhalt
            0x01 | 0xd0..=0xd8 => stelle += 2,
            // Ende oder Bilddaten, ohne dass ein Maß kam
            0xd9 | 0xda => return None,
            // Hier steht das Maß (0xc4, 0xc8 und 0xcc sind etwas anderes).
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => return Some((be16(&kopf, 7)?, be16(&kopf, 5)?)),
            _ => stelle += 2 + u64::from(be16(&kopf, 2)?),
        }
    }
    None
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Der Anfang einer PNG-Datei mit diesem Maß.
    pub(crate) fn png(b: u32, h: u32) -> Vec<u8> {
        let mut d = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        d.extend(b.to_be_bytes());
        d.extend(h.to_be_bytes());
        d.extend([8, 6, 0, 0, 0]);
        d
    }

    /// Ein JPEG mit so viel Vorspann in mehreren Abschnitten.
    fn jpeg(b: u16, h: u16, vorspann: usize) -> Vec<u8> {
        let mut d = vec![0xff, 0xd8];
        let mut rest = vorspann;
        while rest > 0 {
            let teil = rest.min(60_000);
            d.extend([0xff, 0xe1]);
            d.extend((teil as u16 + 2).to_be_bytes());
            d.extend(vec![0xffu8; teil]);
            rest -= teil;
        }
        d.extend([0xff, 0xc4, 0, 4, 9, 9]);
        d.extend([0xff, 0xff, 0xc2, 0, 17, 8]);
        d.extend(h.to_be_bytes());
        d.extend(b.to_be_bytes());
        d.extend([3; 16]);
        d
    }

    fn mass(d: &[u8]) -> Option<Bildmass> {
        aus_kopf(&d[..d.len().min(STUECK as usize)], |s| d.iter().skip(s as usize).take(16).copied().collect())
    }

    #[test]
    fn liest_jede_bildart() {
        assert_eq!(mass(&png(1000, 1040)), Some((1000, 1040)));
        assert_eq!(mass(b"GIF89a\xe8\x03\x10\x04\0\0"), Some((1000, 1040)));
        assert_eq!(mass(&jpeg(1000, 1040, 0)), Some((1000, 1040)));
        assert_eq!(mass(&jpeg(1000, 1100, 150_000)), Some((1000, 1100)), "große Kameradaten davor");

        let mut bmp = b"BM".to_vec();
        bmp.extend([0; 12]);
        bmp.extend(40u32.to_le_bytes());
        bmp.extend(300i32.to_le_bytes());
        bmp.extend((-200i32).to_le_bytes());
        assert_eq!(mass(&bmp), Some((300, 200)), "von oben nach unten gespeichert");

        let webp = |art: &[u8; 4], rest: &[u8]| [b"RIFF\0\0\0\0WEBP".as_slice(), art, &[0; 4], rest].concat();
        assert_eq!(mass(&webp(b"VP8 ", &[0, 0, 0, 0x9d, 1, 0x2a, 0xe8, 3, 0x10, 4])), Some((1000, 1040)));
        assert_eq!(mass(&webp(b"VP8L", &[&[0x2f][..], &(999u32 | (1039 << 14)).to_le_bytes()].concat())), Some((1000, 1040)));
        assert_eq!(mass(&webp(b"VP8X", &[0, 0, 0, 0, 0xe7, 3, 0, 0x0f, 4, 0])), Some((1000, 1040)));

        let ispe = |w: u32, h: u32| [b"\0\0\0\x14ispe\0\0\0\0".as_slice(), &w.to_be_bytes(), &h.to_be_bytes()].concat();
        let avif = [b"\0\0\0\x1cftypavif".as_slice(), &[0; 20], &ispe(512, 512), &ispe(1000, 1040), &[0; 20]].concat();
        assert_eq!(mass(&avif), Some((1000, 1040)));
    }

    #[test]
    fn kaputtes_hat_kein_mass() {
        for kaputt in [&b""[..], b"\x89PNG\r\n\x1a\n", b"RIFF\0\0\0\0WEBPVP8 ", b"RIFF", b"BM", b"Kein Bild, nur Text.", &[0xff, 0xd8, 0xff, 0xe1, 0, 0], &[0xff, 0xd8, 0xff, 0xda, 0, 2]] {
            assert_eq!(mass(kaputt), None, "{kaputt:?}");
        }
        let ort = tempfile::tempdir().unwrap();
        assert_eq!(bildmass(&ort.path().join("fehlt.png")), None);
        let null = ort.path().join("null.png");
        std::fs::write(&null, png(0, 5)).unwrap();
        assert_eq!(bildmass(&null), None);
    }

    #[test]
    fn ein_ausgetauschtes_bild_hat_ein_neues_mass() {
        let ort = tempfile::tempdir().unwrap();
        let pfad = ort.path().join("bild.png");
        std::fs::write(&pfad, png(100, 100)).unwrap();
        assert_eq!(bildmass(&pfad), Some((100, 100)));
        assert_eq!(bildmass(&pfad), Some((100, 100)));
        std::fs::write(&pfad, jpeg(80, 100, 0)).unwrap();
        assert_eq!(bildmass(&pfad), Some((80, 100)));
    }
}
