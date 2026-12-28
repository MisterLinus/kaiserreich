//! Bytes als Base64: für Bilder in der Vorschau eines Fensters und in einem
//! Auftrag an die KI.

pub fn kodiere(b: &[u8]) -> String {
    const Z: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut aus = String::with_capacity(b.len().div_ceil(3) * 4);
    for s in b.chunks(3) {
        let n = (u32::from(s[0]) << 16) | (u32::from(*s.get(1).unwrap_or(&0)) << 8) | u32::from(*s.get(2).unwrap_or(&0));
        aus.push(Z[(n >> 18) as usize & 63] as char);
        aus.push(Z[(n >> 12) as usize & 63] as char);
        aus.push(if s.len() > 1 { Z[(n >> 6) as usize & 63] as char } else { '=' });
        aus.push(if s.len() > 2 { Z[n as usize & 63] as char } else { '=' });
    }
    aus
}

/// Liest Base64 zurück (0.6.14). `None`, sobald etwas nicht hineingehört.
pub fn dekodiere(text: &str) -> Option<Vec<u8>> {
    let t = text.trim_end_matches('=').as_bytes();
    if t.len() % 4 == 1 || text.len() - t.len() > 2 {
        return None;
    }
    let mut aus = Vec::with_capacity(t.len() / 4 * 3 + 2);
    for s in t.chunks(4) {
        let mut n = 0u32;
        for b in s {
            let w = match b {
                b'A'..=b'Z' => b - b'A',
                b'a'..=b'z' => b - b'a' + 26,
                b'0'..=b'9' => b - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            n = n << 6 | u32::from(w);
        }
        n <<= 6 * (4 - s.len());
        aus.extend_from_slice(&n.to_be_bytes()[1..s.len()]);
    }
    Some(aus)
}

#[cfg(test)]
mod tests {
    use super::{dekodiere, kodiere};

    #[test]
    fn base64_kommt_heil_zurueck() {
        for n in 0..70u8 {
            let b: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37).wrapping_add(n)).collect();
            assert_eq!(dekodiere(&kodiere(&b)).as_deref(), Some(&b[..]), "{n}");
        }
        for schlecht in ["A", "Zg=a", "Zm9v YmFy", "Zg===", "Ümlaut"] {
            assert_eq!(dekodiere(schlecht), None, "{schlecht}");
        }
    }

    #[test]
    fn base64_wie_ueblich() {
        assert_eq!(kodiere(b""), "");
        assert_eq!(kodiere(b"f"), "Zg==");
        assert_eq!(kodiere(b"fo"), "Zm8=");
        assert_eq!(kodiere(b"foobar"), "Zm9vYmFy");
        assert_eq!(kodiere(&[0xfb, 0xff, 0xfe]), "+//+");
    }
}
