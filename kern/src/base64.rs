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

#[cfg(test)]
mod tests {
    use super::kodiere;

    #[test]
    fn base64_wie_ueblich() {
        assert_eq!(kodiere(b""), "");
        assert_eq!(kodiere(b"f"), "Zg==");
        assert_eq!(kodiere(b"fo"), "Zm8=");
        assert_eq!(kodiere(b"foobar"), "Zm9vYmFy");
        assert_eq!(kodiere(&[0xfb, 0xff, 0xfe]), "+//+");
    }
}
