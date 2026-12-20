//! Mails des Dienstes (Schritt 12b): bisher nur die Reset-Mail für
//! „Passwort vergessen“. Verschickt wird mit `msmtp` über den Mailzugang,
//! den die Spielleitung in ihrer App einträgt (Proton). Der Zugang liegt
//! neben der Zustandsdatei, nicht im Datenordner, und kommt darum nicht in
//! die Rück-Sicherung.

use crate::Einstellungen;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mailzugang {
    pub host: String,
    pub port: u16,
    pub benutzer: String,
    pub absender: String,
    pub token: String,
}

/// Was die Spielleitung über den Zugang sieht: alles außer dem Token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Mailstand {
    pub eingerichtet: bool,
    pub host: String,
    pub port: u16,
    pub benutzer: String,
    pub absender: String,
}

fn ordner(e: &Einstellungen) -> PathBuf {
    e.zustand
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn datei(e: &Einstellungen) -> PathBuf {
    ordner(e).join("mail.json")
}

fn ohne_umbruch(t: &str) -> bool {
    !t.chars().any(|c| c.is_control())
}

impl Mailzugang {
    pub fn pruefe(&self) -> Result<(), String> {
        let gut =
            |t: &str| !t.trim().is_empty() && ohne_umbruch(t) && !t.contains('"') && t.len() <= 300;
        if !gut(&self.host)
            || !gut(&self.benutzer)
            || !gut(&self.absender)
            || !gut(&self.token)
            || self.port == 0
        {
            return Err("Bitte fülle alle Felder des Mailzugangs aus.".into());
        }
        if !self.absender.contains('@') {
            return Err("Der Absender braucht eine E-Mail-Adresse.".into());
        }
        Ok(())
    }
}

pub fn lies(e: &Einstellungen) -> Option<Mailzugang> {
    serde_json::from_slice(&std::fs::read(datei(e)).ok()?).ok()
}

pub fn stand(e: &Einstellungen) -> Mailstand {
    match lies(e) {
        Some(z) => Mailstand {
            eingerichtet: true,
            host: z.host,
            port: z.port,
            benutzer: z.benutzer,
            absender: z.absender,
        },
        None => Mailstand {
            eingerichtet: false,
            host: String::new(),
            port: 0,
            benutzer: String::new(),
            absender: String::new(),
        },
    }
}

fn schreibe_geschuetzt(pfad: &std::path::Path, inhalt: &[u8]) -> std::io::Result<()> {
    if let Some(o) = pfad.parent() {
        std::fs::create_dir_all(o)?;
    }
    let tmp = pfad.with_extension("neu");
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(&tmp)?.write_all(inhalt)?;
    std::fs::rename(tmp, pfad)
}

pub fn speichere(e: &Einstellungen, z: &Mailzugang) -> std::io::Result<()> {
    schreibe_geschuetzt(
        &datei(e),
        &serde_json::to_vec(z).map_err(std::io::Error::other)?,
    )
}

pub fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        s.push(A[(n >> 18) as usize & 63] as char);
        s.push(A[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 {
            A[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        s.push(if c.len() > 2 {
            A[n as usize & 63] as char
        } else {
            '='
        });
    }
    s
}

/// Datum nach RFC 5322 aus Unix-Sekunden, in UTC.
fn datum(sek: u64) -> String {
    let tage = (sek / 86_400) as i64;
    let rest = sek % 86_400;
    // Nach Howard Hinnants civil_from_days.
    let z = tage + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let tag = doy - (153 * mp + 2) / 5 + 1;
    let monat = if mp < 10 { mp + 3 } else { mp - 9 };
    let jahr = yoe + era * 400 + i64::from(monat <= 2);
    const WT: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MO: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{}, {:02} {} {} {:02}:{:02}:{:02} +0000",
        WT[tage.rem_euclid(7) as usize],
        tag,
        MO[(monat - 1) as usize],
        jahr,
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// Baut die Mail als Text, wie `msmtp -t` sie liest.
pub fn brief(absender: &str, an: &str, betreff: &str, text: &str, jetzt: u64) -> String {
    format!(
        "From: Kaiserreich <{absender}>\r\nTo: <{an}>\r\nSubject: =?UTF-8?B?{}?=\r\nDate: {}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
        base64(betreff.as_bytes()),
        datum(jetzt),
        base64(text.replace('\n', "\r\n").as_bytes())
            .as_bytes()
            .chunks(76)
            .map(|c| String::from_utf8_lossy(c).into_owned())
            .collect::<Vec<_>>()
            .join("\r\n")
    )
}

/// Verschickt eine Mail. In Tests landet sie im Briefkasten-Ordner.
pub fn sende(
    e: &Einstellungen,
    an: &str,
    betreff: &str,
    text: &str,
    jetzt: u64,
) -> Result<(), String> {
    if !ohne_umbruch(an) || !an.contains('@') {
        return Err("Die Adresse ist ungültig.".into());
    }
    if let Some(kasten) = &e.briefkasten {
        std::fs::create_dir_all(kasten).map_err(|f| f.to_string())?;
        let n = std::fs::read_dir(kasten).map(|d| d.count()).unwrap_or(0);
        let inhalt = format!("An: {an}\nBetreff: {betreff}\n\n{text}");
        return std::fs::write(kasten.join(format!("{n:04}.txt")), inhalt)
            .map_err(|f| f.to_string());
    }
    let z = lies(e).ok_or("Der Mailzugang ist noch nicht eingerichtet.")?;
    let konf = ordner(e).join("msmtp.conf");
    let inhalt = format!(
        "defaults\nauth on\ntls on\ntls_starttls {}\ntls_trust_file /etc/ssl/certs/ca-certificates.crt\naccount kaiserreich\nhost {}\nport {}\nfrom {}\nuser {}\npassword {}\naccount default : kaiserreich\n",
        if z.port == 465 { "off" } else { "on" },
        z.host,
        z.port,
        z.absender,
        z.benutzer,
        z.token
    );
    schreibe_geschuetzt(&konf, inhalt.as_bytes()).map_err(|f| f.to_string())?;
    let mut kind =
        std::process::Command::new(e.mailprogramm.as_deref().unwrap_or("/usr/bin/msmtp"))
            .arg("-C")
            .arg(&konf)
            .arg("-t")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|f| format!("msmtp lässt sich nicht starten: {f}"))?;
    kind.stdin
        .take()
        .ok_or("msmtp nimmt nichts an")?
        .write_all(brief(&z.absender, an, betreff, text, jetzt).as_bytes())
        .map_err(|f| f.to_string())?;
    let aus = kind.wait_with_output().map_err(|f| f.to_string())?;
    if aus.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Die Mail ging nicht raus: {}",
            String::from_utf8_lossy(&aus.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_und_datum_stimmen() {
        assert_eq!(base64(b"Kaiserreich"), "S2Fpc2VycmVpY2g=");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(datum(0), "Thu, 01 Jan 1970 00:00:00 +0000");
        assert_eq!(datum(1_797_754_018), "Sun, 20 Dec 2026 08:06:58 +0000");
    }
}
