//! Admin-Schutz: Passwort, zweiter Faktor und Notfall-Codes.
//!
//! Alles dazu steht in der Datei `schutz.toml` im Datenordner. Sie enthält
//! kein Passwort und keinen Code, sondern nur verschlossene Fächer:
//!
//! - Beim Einrichten würfelt die App einen **Hauptschlüssel**. Mit ihm
//!   werden auf Wunsch die Daten verschlüsselt.
//! - Das **Passwort** öffnet ein Fach, in dem der Hauptschlüssel liegt. Wer
//!   das Passwort ändert, verschließt nur dieses Fach neu; die Daten bleiben
//!   unberührt.
//! - Jeder **Notfall-Code** öffnet ein eigenes Fach mit demselben
//!   Hauptschlüssel und gilt genau einmal.
//! - Das Geheimnis der **Authenticator-App** liegt mit dem Hauptschlüssel
//!   versiegelt daneben.
//!
//! Anmelden heißt: Das Passwort öffnet sein Fach. Ist ein zweiter Faktor
//! eingerichtet, muss dazu der sechsstellige Code der Authenticator-App
//! stimmen, oder ein Notfall-Code springt für ihn ein. Wer das Passwort
//! vergessen hat, setzt es mit einem Notfall-Code neu (und dem Code der
//! Authenticator-App, falls eingerichtet).
//!
//! **Angemeldet bleiben:** Auf Wunsch stellt die App einen Merkzettel aus,
//! mit dem sich dieses Gerät eine Weile ohne Passwort anmeldet. Er enthält
//! den Hauptschlüssel und gehört deshalb nie in den Datenordner: Die Hülle
//! legt ihn beim Windows-Konto ab, von Windows verschlüsselt. In
//! `schutz.toml` steht nur eine Kennung dazu. Wechselt sie, gelten alle
//! ausgestellten Merkzettel nicht mehr.
//!
//! Ehrliche Grenze: Der zweite Faktor schützt die Anmeldung in der App. Wer
//! die Dateien in die Hand bekommt, steht nur vor der Verschlüsselung, und
//! die ist so stark wie das Passwort und die Notfall-Codes.

use std::path::{Path, PathBuf};

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

use crate::ablage::{self, Zustand};
use crate::archiv;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::krypto::{self, Kosten, Schluessel, SchluesselId};
use crate::staende;

pub const DATEI: &str = "schutz.toml";
pub const PASSWORT_MIN: usize = 8;
pub const NOTFALLCODES: usize = 10;
const CODE_ZEICHEN: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub(crate) const CODE_LAENGE: usize = 16;
const BASE32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
/// Ein Code der Authenticator-App gilt 30 Sekunden.
const SCHRITT_SEKUNDEN: u64 = 30;

const ZWECK_PASSWORT: &[u8] = b"kaiserreich/passwort";
const ZWECK_NOTFALL: &[u8] = b"kaiserreich/notfall";
const ZWECK_TOTP: &[u8] = b"kaiserreich/authenticator";
const ZWECK_MERKEN: &[u8] = b"kaiserreich/merken";
/// So lange gilt „Angemeldet bleiben“.
pub const MERKEN_TAGE: u64 = 30;
pub(crate) const TAG_SEKUNDEN: u64 = 24 * 60 * 60;

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn aus_hex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 || !text.is_ascii() {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect()
}

fn base32(bytes: &[u8]) -> String {
    let mut aus = String::new();
    let (mut puffer, mut bits) = (0u32, 0u32);
    for b in bytes {
        puffer = (puffer << 8) | u32::from(*b);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            aus.push(BASE32[((puffer >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        aus.push(BASE32[((puffer << (5 - bits)) & 31) as usize] as char);
    }
    aus
}

pub(crate) fn in_gruppen(text: &str, trenner: &str) -> String {
    text.as_bytes().chunks(4).map(|g| String::from_utf8_lossy(g).into_owned()).collect::<Vec<_>>().join(trenner)
}

/// Ein verschlossenes Fach mit dem Hauptschlüssel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Fach {
    salz: String,
    tresor: String,
}

impl Fach {
    pub(crate) fn neu(geheimnis: &[u8], kosten: Kosten, haupt: &Schluessel, zweck: &[u8]) -> Ergebnis<Fach> {
        let salz: [u8; 16] = krypto::zufall();
        let schluessel = krypto::leite_ab(geheimnis, &salz, kosten)?;
        Ok(Fach { salz: hex(&salz), tresor: hex(&krypto::versiegle(&schluessel, haupt.bytes(), zweck)) })
    }

    pub(crate) fn oeffne(&self, geheimnis: &[u8], kosten: Kosten, zweck: &[u8]) -> Option<Schluessel> {
        let schluessel = krypto::leite_ab(geheimnis, &aus_hex(&self.salz)?, kosten).ok()?;
        let mut bytes = krypto::entsiegle(&schluessel, &aus_hex(&self.tresor)?, zweck)?;
        let haupt = Schluessel::aus(&bytes);
        bytes.zeroize();
        haupt
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Zweifaktor {
    /// Das Geheimnis der Authenticator-App, mit dem Hauptschlüssel versiegelt.
    geheimnis: String,
    /// Der Zeitschritt des zuletzt benutzten Codes. Kein Code gilt zweimal.
    #[serde(default)]
    letzter_schritt: u64,
}

/// Gehört zu „Angemeldet bleiben“. Nur Merkzettel mit dieser Kennung gelten.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Merken {
    kennung: String,
    /// Die Kennung, mit dem Hauptschlüssel versiegelt. Daran zeigt sich, ob
    /// der Schlüssel eines Merkzettels der richtige ist.
    siegel: String,
}

/// Der Merkzettel für „Angemeldet bleiben“. Er verlässt den Kern nur als
/// Bytefolge, die die Hülle vom Betriebssystem verschlüsseln lässt.
#[derive(Serialize, Deserialize)]
struct Merkzettel {
    formatversion: u32,
    kennung: String,
    schluessel: String,
    ausgestellt: u64,
    ablauf: u64,
}

/// Inhalt der Datei `schutz.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Akte {
    formatversion: u32,
    schluessel_id: String,
    /// Wahr, wenn die Daten verschlüsselt werden.
    #[serde(default)]
    verschluesselung: bool,
    /// Wahr, solange bestehende Dateien noch umgestellt werden.
    #[serde(default)]
    umstellung: bool,
    kosten: Kosten,
    kosten_notfall: Kosten,
    passwort: Fach,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    zweifaktor: Option<Zweifaktor>,
    #[serde(default)]
    notfall: Vec<Fach>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    merken: Option<Merken>,
    /// Spielername der Spielleitung (Schritt 9). Fehlt er, gilt [`SPIELLEITUNG_NAME`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    anzeigename: Option<String>,
    /// Die Kennung, unter der die Spielleitung als Spieler Freigaben bekommt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kennung: Option<crate::kennung::Kennung>,
}

/// Der Spielername der Spielleitung, solange sie keinen eigenen gewählt hat.
pub const SPIELLEITUNG_NAME: &str = "admin";

/// Das Konto der Spielleitung, wie es die Oberfläche zeigt. Nichts Geheimes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Spielleitungskonto {
    pub name: String,
    pub anzeigename: String,
    /// Ob der Name selbst gewählt ist; sonst gilt [`SPIELLEITUNG_NAME`].
    pub eigener_name: bool,
    pub kennung: Option<crate::kennung::Kennung>,
}

impl Akte {
    fn spielleitung(&self) -> Spielleitungskonto {
        let name = self.name.clone().unwrap_or_else(|| SPIELLEITUNG_NAME.to_string());
        Spielleitungskonto {
            anzeigename: self.anzeigename.clone().unwrap_or_else(|| if self.name.is_some() { name.clone() } else { "Spielleitung".to_string() }),
            eigener_name: self.name.is_some(),
            name,
            kennung: self.kennung.clone(),
        }
    }
}

/// Liest aus dem Text einer `schutz.toml`, etwa aus einer Sicherung, zu
/// welchem Schlüssel sie gehört und ob damit verschlüsselt wurde.
pub fn schluessel_in(text: &str) -> Option<(SchluesselId, bool)> {
    let akte: Akte = toml::from_str(text).ok()?;
    Some((akte.id().ok()?, akte.verschluesselung || akte.umstellung))
}

impl Akte {
    fn id(&self) -> Ergebnis<SchluesselId> {
        aus_hex(&self.schluessel_id).and_then(|b| b.try_into().ok()).ok_or_else(|| Fehler::SchutzUnlesbar("Die Kennung des Schlüssels fehlt.".into()))
    }
}

/// Was die Oberfläche über den Schutz wissen darf. Enthält nichts Geheimes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Schutzstand {
    pub eingerichtet: bool,
    pub zweifaktor: bool,
    pub verschluesselung: bool,
    /// Wahr, wenn eine Umstellung der Verschlüsselung noch nicht fertig ist.
    pub umstellung: bool,
    pub notfallcodes: usize,
}

/// Eine gelungene Anmeldung.
#[derive(Debug, Clone)]
pub struct Anmeldung {
    pub schluessel: Schluessel,
    pub id: SchluesselId,
    pub verschluesselung: bool,
    pub umstellung: bool,
    /// Wahr, wenn dabei ein Notfall-Code verbraucht wurde.
    pub notfallcode_benutzt: bool,
}

/// Was man zum Einrichten der Authenticator-App braucht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Zweifaktorentwurf {
    /// Das Geheimnis zum Abtippen, in Vierergruppen.
    pub geheimnis: String,
    /// Dieselbe Angabe als Adresse, wie sie im QR-Code steckt.
    pub adresse: String,
    /// Seitenlänge des QR-Codes in Feldern.
    pub qr_breite: usize,
    /// Die Felder zeilenweise, wahr heißt dunkel.
    pub qr: Vec<bool>,
}

pub fn pruefe_passwort(passwort: &str) -> Ergebnis<()> {
    if passwort.chars().count() < PASSWORT_MIN { Err(Fehler::PasswortZuKurz(PASSWORT_MIN)) } else { Ok(()) }
}

pub(crate) fn neuer_code() -> String {
    let bytes: [u8; CODE_LAENGE] = krypto::zufall();
    bytes.iter().map(|b| CODE_ZEICHEN[(b & 31) as usize] as char).collect()
}

/// Entfernt Leerzeichen und Striche und schreibt groß.
pub(crate) fn saeubere(eingabe: &str) -> String {
    eingabe.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_uppercase()).collect()
}

pub(crate) fn ist_totp(eingabe: &str) -> bool {
    eingabe.len() == 6 && eingabe.bytes().all(|b| b.is_ascii_digit())
}

/// Der sechsstellige Code für einen Zeitschritt (RFC 6238, SHA-1).
pub(crate) fn totp(geheimnis: &[u8], schritt: u64) -> u32 {
    let mut mac = <Hmac<Sha1> as KeyInit>::new_from_slice(geheimnis).expect("HMAC nimmt jede Schlüssellänge");
    mac.update(&schritt.to_be_bytes());
    let wert = mac.finalize().into_bytes();
    let stelle = (wert[wert.len() - 1] & 0x0f) as usize;
    let zahl = u32::from_be_bytes([wert[stelle], wert[stelle + 1], wert[stelle + 2], wert[stelle + 3]]) & 0x7fff_ffff;
    zahl % 1_000_000
}

/// Prüft einen Code der Authenticator-App. Die Uhr darf einen Schritt vor-
/// oder nachgehen. Liefert den Zeitschritt, zu dem der Code gehört. Ein
/// Code aus einem schon benutzten oder älteren Schritt gilt nicht.
pub(crate) fn pruefe_totp(geheimnis: &[u8], eingabe: &str, jetzt: u64, nach_schritt: u64) -> Option<u64> {
    if !ist_totp(eingabe) {
        return None;
    }
    let mitte = jetzt / SCHRITT_SEKUNDEN;
    let zahl: u32 = eingabe.parse().ok()?;
    (mitte.saturating_sub(1)..=mitte + 1).filter(|s| *s > nach_schritt).find(|s| bool::from(totp(geheimnis, *s).ct_eq(&zahl)))
}

fn entwurf_aus(geheimnis: &[u8]) -> Ergebnis<Zweifaktorentwurf> {
    entwurf_fuer(geheimnis, "Admin")
}

/// Der Entwurf für die Authenticator-App; `wer` steht dort als Konto.
pub(crate) fn entwurf_fuer(geheimnis: &[u8], wer: &str) -> Ergebnis<Zweifaktorentwurf> {
    let text = base32(geheimnis);
    let wer: String = wer.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    let adresse = format!("otpauth://totp/Kaiserreich:{wer}?secret={text}&issuer=Kaiserreich&algorithm=SHA1&digits=6&period=30");
    let qr = qrcode::QrCode::new(adresse.as_bytes()).map_err(|e| Fehler::SchutzUnlesbar(format!("Der QR-Code ließ sich nicht erzeugen ({e}).")))?;
    let breite = qr.width();
    Ok(Zweifaktorentwurf {
        geheimnis: in_gruppen(&text, " "),
        adresse,
        qr_breite: breite,
        qr: qr.to_colors().into_iter().map(|f| f == qrcode::Color::Dark).collect(),
    })
}

impl Datenordner {
    fn schutz_datei(&self) -> PathBuf {
        self.wurzel.join(DATEI)
    }

    fn lies_akte(&self) -> Ergebnis<Option<Akte>> {
        let datei = self.schutz_datei();
        if !datei.is_file() {
            return Ok(None);
        }
        let akte: Akte = toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| Fehler::SchutzUnlesbar(e.to_string()))?;
        format::pruefe_version(akte.formatversion)?;
        akte.id()?;
        Ok(Some(akte))
    }

    fn akte(&self) -> Ergebnis<Akte> {
        self.lies_akte()?.ok_or(Fehler::SchutzFehlt)
    }

    fn schreibe_akte(&self, akte: &Akte) -> Ergebnis<()> {
        let text = toml::to_string(akte).expect("Die Schutzdatei ist immer schreibbar");
        let kopf = "# Admin-Schutz von Kaiserreich. Bitte nicht löschen oder ändern:\n# Ohne diese Datei lassen sich verschlüsselte Daten nicht mehr öffnen.\n";
        ablage::schreibe_atomar(&self.schutz_datei(), format!("{kopf}{text}").as_bytes())
    }

    /// Ob dieser Datenordner einen Admin-Schutz hat. Ist die Datei da, aber
    /// unlesbar, gilt er als geschützt: Im Zweifel bleibt die App zu.
    /// Geschützt ist ein Datenordner mit Admin-Schutz, und der eines
    /// Spielers (Schritt 10): Dort öffnet nur sein Passwort die Daten.
    pub fn ist_geschuetzt(&self) -> bool {
        self.schutz_datei().is_file() || self.ist_spielerordner()
    }

    pub fn schutzstand(&self) -> Ergebnis<Schutzstand> {
        Ok(match self.lies_akte()? {
            // Beim Spieler ist immer verschlüsselt, mit seinem Kontoschlüssel.
            None if self.ist_spielerordner() => Schutzstand { eingerichtet: true, zweifaktor: false, verschluesselung: true, umstellung: false, notfallcodes: 0 },
            None => Schutzstand { eingerichtet: false, zweifaktor: false, verschluesselung: false, umstellung: false, notfallcodes: 0 },
            Some(a) => Schutzstand {
                eingerichtet: true,
                zweifaktor: a.zweifaktor.is_some(),
                verschluesselung: a.verschluesselung,
                umstellung: a.umstellung,
                notfallcodes: a.notfall.len(),
            },
        })
    }

    /// Die nächste Anmeldung verschlüsselt, was noch offen daliegt. Ohne
    /// Schutz oder ohne Verschlüsselung ändert sich nichts.
    pub(crate) fn verlange_umstellung(&self) -> Ergebnis<()> {
        match self.lies_akte()? {
            Some(akte) if akte.verschluesselung && !akte.umstellung => self.schreibe_akte(&Akte { umstellung: true, ..akte }),
            _ => Ok(()),
        }
    }

    fn neue_notfallcodes(haupt: &Schluessel, kosten: Kosten) -> Ergebnis<(Vec<Fach>, Vec<String>)> {
        let codes: Vec<String> = (0..NOTFALLCODES).map(|_| neuer_code()).collect();
        let faecher = codes.iter().map(|c| Fach::neu(c.as_bytes(), kosten, haupt, ZWECK_NOTFALL)).collect::<Ergebnis<Vec<_>>>()?;
        Ok((faecher, codes.iter().map(|c| in_gruppen(c, "-")).collect()))
    }

    /// Richtet den Admin-Schutz ein. Liefert die Anmeldung und die
    /// Notfall-Codes. Die Codes sind nur jetzt zu sehen.
    pub fn richte_schutz_ein(&self, passwort: &str) -> Ergebnis<(Anmeldung, Vec<String>)> {
        self.richte_schutz_ein_mit(passwort, Kosten::STARK, Kosten::LEICHT)
    }

    pub fn richte_schutz_ein_mit(&self, passwort: &str, kosten: Kosten, kosten_notfall: Kosten) -> Ergebnis<(Anmeldung, Vec<String>)> {
        if self.ist_geschuetzt() {
            return Err(Fehler::SchutzVorhanden);
        }
        pruefe_passwort(passwort)?;
        self.stelle_wurzel_sicher()?;
        let haupt = Schluessel::neu();
        let id: SchluesselId = krypto::zufall();
        let (notfall, codes) = Self::neue_notfallcodes(&haupt, kosten_notfall)?;
        let akte = Akte {
            formatversion: FORMATVERSION,
            schluessel_id: hex(&id),
            verschluesselung: false,
            umstellung: false,
            kosten,
            kosten_notfall,
            passwort: Fach::neu(passwort.as_bytes(), kosten, &haupt, ZWECK_PASSWORT)?,
            zweifaktor: None,
            notfall,
            merken: None,
            name: None,
            anzeigename: None,
            kennung: None,
        };
        self.schreibe_akte(&akte)?;
        Ok((Anmeldung { schluessel: haupt, id, verschluesselung: false, umstellung: false, notfallcode_benutzt: false }, codes))
    }

    /// Sucht das Fach, das dieser Notfall-Code öffnet.
    fn oeffne_mit_notfallcode(akte: &Akte, eingabe: &str) -> Option<(usize, Schluessel)> {
        let code = saeubere(eingabe);
        if code.len() != CODE_LAENGE {
            return None;
        }
        akte.notfall.iter().enumerate().find_map(|(i, fach)| fach.oeffne(code.as_bytes(), akte.kosten_notfall, ZWECK_NOTFALL).map(|s| (i, s)))
    }

    fn totp_geheimnis(akte: &Akte, haupt: &Schluessel) -> Ergebnis<Option<Vec<u8>>> {
        let Some(z) = &akte.zweifaktor else { return Ok(None) };
        let kaputt = || Fehler::SchutzUnlesbar("Das Geheimnis der Authenticator-App ist beschädigt.".into());
        Ok(Some(krypto::entsiegle(haupt, &aus_hex(&z.geheimnis).ok_or_else(kaputt)?, ZWECK_TOTP).ok_or_else(kaputt)?))
    }

    /// Meldet an. `zweiter` ist der Code der Authenticator-App oder ein
    /// Notfall-Code; `jetzt` die Zeit in Sekunden seit 1970.
    pub fn melde_an(&self, passwort: &str, zweiter: Option<&str>, jetzt: u64) -> Ergebnis<Anmeldung> {
        let mut akte = self.akte()?;
        let id = akte.id()?;
        let haupt = akte.passwort.oeffne(passwort.as_bytes(), akte.kosten, ZWECK_PASSWORT).ok_or(Fehler::FalschesPasswort)?;
        let mut notfallcode_benutzt = false;
        if let Some(mut geheimnis) = Self::totp_geheimnis(&akte, &haupt)? {
            let eingabe = saeubere(zweiter.unwrap_or_default());
            if eingabe.is_empty() {
                return Err(Fehler::CodeNoetig);
            }
            if ist_totp(&eingabe) {
                let bisher = akte.zweifaktor.as_ref().map(|z| z.letzter_schritt).unwrap_or(0);
                let schritt = pruefe_totp(&geheimnis, &eingabe, jetzt, bisher);
                geheimnis.zeroize();
                let schritt = schritt.ok_or(Fehler::FalscherCode)?;
                if let Some(z) = akte.zweifaktor.as_mut() {
                    z.letzter_schritt = schritt;
                }
            } else {
                geheimnis.zeroize();
                let (stelle, _) = Self::oeffne_mit_notfallcode(&akte, &eingabe).ok_or(Fehler::FalscherCode)?;
                akte.notfall.remove(stelle);
                notfallcode_benutzt = true;
            }
            self.schreibe_akte(&akte)?;
        }
        Ok(Anmeldung { schluessel: haupt, id, verschluesselung: akte.verschluesselung, umstellung: akte.umstellung, notfallcode_benutzt })
    }

    /// Prüft nur das Passwort, etwa bevor etwas Heikles geschieht.
    pub fn pruefe_admin_passwort(&self, passwort: &str) -> Ergebnis<()> {
        let akte = self.akte()?;
        akte.passwort.oeffne(passwort.as_bytes(), akte.kosten, ZWECK_PASSWORT).map(|_| ()).ok_or(Fehler::FalschesPasswort)
    }

    /// Ändert das Passwort. Die Daten bleiben unberührt.
    pub fn aendere_passwort(&self, altes: &str, neues: &str) -> Ergebnis<()> {
        let mut akte = self.akte()?;
        let haupt = akte.passwort.oeffne(altes.as_bytes(), akte.kosten, ZWECK_PASSWORT).ok_or(Fehler::FalschesPasswort)?;
        pruefe_passwort(neues)?;
        akte.passwort = Fach::neu(neues.as_bytes(), akte.kosten, &haupt, ZWECK_PASSWORT)?;
        akte.merken = None;
        self.schreibe_akte(&akte)
    }

    /// Passwort vergessen: Ein Notfall-Code öffnet den Schutz, dann gilt das
    /// neue Passwort. Ist die Authenticator-App eingerichtet, muss auch ihr
    /// Code stimmen. Der Notfall-Code ist danach verbraucht.
    pub fn setze_passwort_zurueck(&self, notfallcode: &str, code: Option<&str>, neues: &str, jetzt: u64) -> Ergebnis<Anmeldung> {
        let mut akte = self.akte()?;
        let id = akte.id()?;
        let (stelle, haupt) = Self::oeffne_mit_notfallcode(&akte, notfallcode).ok_or(Fehler::FalscherCode)?;
        if let Some(mut geheimnis) = Self::totp_geheimnis(&akte, &haupt)? {
            let eingabe = saeubere(code.unwrap_or_default());
            if eingabe.is_empty() {
                return Err(Fehler::CodeNoetig);
            }
            let bisher = akte.zweifaktor.as_ref().map(|z| z.letzter_schritt).unwrap_or(0);
            let schritt = pruefe_totp(&geheimnis, &eingabe, jetzt, bisher);
            geheimnis.zeroize();
            let schritt = schritt.ok_or(Fehler::FalscherCode)?;
            if let Some(z) = akte.zweifaktor.as_mut() {
                z.letzter_schritt = schritt;
            }
        }
        pruefe_passwort(neues)?;
        akte.passwort = Fach::neu(neues.as_bytes(), akte.kosten, &haupt, ZWECK_PASSWORT)?;
        akte.notfall.remove(stelle);
        akte.merken = None;
        self.schreibe_akte(&akte)?;
        Ok(Anmeldung { schluessel: haupt, id, verschluesselung: akte.verschluesselung, umstellung: akte.umstellung, notfallcode_benutzt: true })
    }

    /// Würfelt ein Geheimnis für die Authenticator-App. Gespeichert wird es
    /// erst mit [`Datenordner::bestaetige_zweifaktor`].
    pub fn beginne_zweifaktor(&self) -> Ergebnis<(Vec<u8>, Zweifaktorentwurf)> {
        self.akte()?;
        let geheimnis: [u8; 20] = krypto::zufall();
        Ok((geheimnis.to_vec(), entwurf_aus(&geheimnis)?))
    }

    /// Schaltet den zweiten Faktor ein, sobald ein Code aus der App stimmt.
    /// So ist sicher, dass die App richtig eingerichtet ist.
    pub fn bestaetige_zweifaktor(&self, haupt: &Schluessel, geheimnis: &[u8], code: &str, jetzt: u64) -> Ergebnis<()> {
        let mut akte = self.akte()?;
        let schritt = pruefe_totp(geheimnis, &saeubere(code), jetzt, 0).ok_or(Fehler::FalscherCode)?;
        akte.zweifaktor = Some(Zweifaktor { geheimnis: hex(&krypto::versiegle(haupt, geheimnis, ZWECK_TOTP)), letzter_schritt: schritt });
        // Wer bisher ohne zweiten Faktor angemeldet blieb, meldet sich einmal neu an.
        akte.merken = None;
        self.schreibe_akte(&akte)
    }

    pub fn entferne_zweifaktor(&self) -> Ergebnis<()> {
        let mut akte = self.akte()?;
        akte.zweifaktor = None;
        self.schreibe_akte(&akte)
    }

    /// Zu welchem Schlüssel dieser Datenordner gehört, falls er geschützt ist.
    pub fn schluessel_kennung(&self) -> Option<SchluesselId> {
        self.lies_akte().ok().flatten().and_then(|a| a.id().ok())
    }

    /// Angemeldet bleiben: stellt einen Merkzettel aus, der [`MERKEN_TAGE`]
    /// Tage gilt. Liefert ihn als Bytefolge und den Zeitpunkt, an dem er
    /// abläuft (Sekunden seit 1970). Die Bytefolge enthält den
    /// Hauptschlüssel und darf nur vom Betriebssystem verschlüsselt und
    /// außerhalb des Datenordners abgelegt werden.
    pub fn merke_anmeldung(&self, anmeldung: &Anmeldung, jetzt: u64) -> Ergebnis<(Vec<u8>, u64)> {
        let mut akte = self.akte()?;
        let gilt = |m: &Merken| aus_hex(&m.siegel).and_then(|s| krypto::entsiegle(&anmeldung.schluessel, &s, ZWECK_MERKEN)).is_some_and(|k| k == m.kennung.as_bytes());
        let kennung = match &akte.merken {
            Some(m) if gilt(m) => m.kennung.clone(),
            _ => {
                let kennung = hex(&krypto::zufall::<16>());
                akte.merken = Some(Merken { siegel: hex(&krypto::versiegle(&anmeldung.schluessel, kennung.as_bytes(), ZWECK_MERKEN)), kennung: kennung.clone() });
                self.schreibe_akte(&akte)?;
                kennung
            }
        };
        let ablauf = jetzt + MERKEN_TAGE * TAG_SEKUNDEN;
        let zettel = Merkzettel { formatversion: FORMATVERSION, kennung, schluessel: hex(anmeldung.schluessel.bytes()), ausgestellt: jetzt, ablauf };
        Ok((serde_json::to_vec(&zettel).expect("Ein Merkzettel ist immer schreibbar"), ablauf))
    }

    /// Meldet mit einem Merkzettel an, ohne Passwort und ohne zweiten
    /// Faktor. Gilt der Zettel nicht (mehr), bleibt die App gesperrt.
    /// Liefert auch, bis wann er gilt.
    pub fn melde_an_gemerkt(&self, zettel: &[u8], jetzt: u64) -> Ergebnis<(Anmeldung, u64)> {
        let akte = self.akte()?;
        let id = akte.id()?;
        let zettel: Merkzettel = serde_json::from_slice(zettel).map_err(|_| Fehler::Gesperrt)?;
        let merken = akte.merken.as_ref().ok_or(Fehler::Gesperrt)?;
        // Eine zurückgestellte Uhr verlängert nichts.
        let zeit_passt = jetzt < zettel.ablauf && jetzt + TAG_SEKUNDEN >= zettel.ausgestellt && zettel.ablauf <= zettel.ausgestellt + MERKEN_TAGE * TAG_SEKUNDEN;
        if zettel.formatversion > FORMATVERSION || !zeit_passt || !bool::from(zettel.kennung.as_bytes().ct_eq(merken.kennung.as_bytes())) {
            return Err(Fehler::Gesperrt);
        }
        let mut bytes = aus_hex(&zettel.schluessel).ok_or(Fehler::Gesperrt)?;
        let haupt = Schluessel::aus(&bytes);
        bytes.zeroize();
        let haupt = haupt.ok_or(Fehler::Gesperrt)?;
        let passt = aus_hex(&merken.siegel).and_then(|s| krypto::entsiegle(&haupt, &s, ZWECK_MERKEN)).is_some_and(|k| k == merken.kennung.as_bytes());
        if !passt {
            return Err(Fehler::Gesperrt);
        }
        Ok((Anmeldung { schluessel: haupt, id, verschluesselung: akte.verschluesselung, umstellung: akte.umstellung, notfallcode_benutzt: false }, zettel.ablauf))
    }

    /// Das Konto der Spielleitung (Schritt 9). `None` ohne Admin-Schutz.
    pub fn spielleitung(&self) -> Ergebnis<Option<Spielleitungskonto>> {
        Ok(self.lies_akte()?.map(|a| a.spielleitung()))
    }

    /// Ob ein Spielername der Name der Spielleitung ist. Groß und klein
    /// zählen gleich. Ohne Admin-Schutz gibt es keine Spielleitung.
    pub fn ist_spielleitungsname(&self, name: &str) -> bool {
        let name = name.trim().to_lowercase();
        self.lies_akte().ok().flatten().is_some_and(|a| a.spielleitung().name.to_lowercase() == name)
    }

    /// Gibt der Spielleitung einen eigenen Spielernamen und Anzeigenamen.
    /// Ein Name, den ein Spielerkonto trägt, ist vergeben.
    pub fn benenne_spielleitung(&self, name: &str, anzeigename: &str) -> Ergebnis<Spielleitungskonto> {
        let mut akte = self.akte()?;
        let name = name.trim();
        if name.is_empty() {
            return Err(Fehler::NameLeer);
        }
        if name.chars().any(char::is_whitespace) {
            return Err(Fehler::UngueltigeKennung { was: "Spielername (bitte ohne Leerzeichen)", wert: name.to_string() });
        }
        let name: String = name.chars().take(40).collect();
        if self.ist_spielername(&name) {
            return Err(Fehler::KontoVorhanden(name));
        }
        let anzeigename = anzeigename.trim();
        akte.anzeigename = Some(if anzeigename.is_empty() { name.clone() } else { anzeigename.chars().take(40).collect() });
        akte.name = Some(name);
        akte.kennung.get_or_insert_with(crate::kennung::Kennung::neu);
        self.schreibe_akte(&akte)?;
        Ok(akte.spielleitung())
    }

    /// Die Kennung der Spielleitung als Spieler; entsteht beim ersten Mal.
    pub fn spielleitungskennung(&self) -> Ergebnis<crate::kennung::Kennung> {
        let mut akte = self.akte()?;
        if let Some(k) = &akte.kennung {
            return Ok(k.clone());
        }
        let k = crate::kennung::Kennung::neu();
        akte.kennung = Some(k.clone());
        self.schreibe_akte(&akte)?;
        Ok(k)
    }

    /// Beendet „Angemeldet bleiben“ für diesen Datenordner: Kein dafür
    /// ausgestellter Merkzettel gilt danach noch.
    pub fn vergiss_gemerkte(&self) -> Ergebnis<()> {
        let mut akte = self.akte()?;
        if akte.merken.take().is_some() {
            self.schreibe_akte(&akte)?;
        }
        Ok(())
    }

    /// Ersetzt alle Notfall-Codes durch neue. Die alten gelten nicht mehr.
    pub fn erneuere_notfallcodes(&self, haupt: &Schluessel) -> Ergebnis<Vec<String>> {
        let mut akte = self.akte()?;
        let (faecher, codes) = Self::neue_notfallcodes(haupt, akte.kosten_notfall)?;
        akte.notfall = faecher;
        self.schreibe_akte(&akte)?;
        Ok(codes)
    }

    /// Entfernt den Admin-Schutz. Geht nur, wenn nichts mehr verschlüsselt ist.
    pub fn entferne_schutz(&self, passwort: &str) -> Ergebnis<()> {
        let akte = self.akte()?;
        let haupt = akte.passwort.oeffne(passwort.as_bytes(), akte.kosten, ZWECK_PASSWORT).ok_or(Fehler::FalschesPasswort)?;
        if akte.verschluesselung || akte.umstellung {
            return Err(Fehler::NochVerschluesselt);
        }
        let id = akte.id()?;
        // Ist trotz ausgeschalteter Verschlüsselung noch etwas verschlüsselt,
        // etwa aus einer zurückgespielten Sicherung, wird es jetzt offen.
        // Ohne den Schlüssel ließe es sich sonst nie wieder lesen.
        // Das gilt auch für die Texte in den Archiven der Speicherplätze.
        krypto::merke_schluessel(id, haupt);
        for d in archiv::sammle(&self.wurzel, &|rel| krypto::ist_ausgenommen(Path::new(rel)))? {
            if krypto::datei_ist_verschluesselt(&d.pfad) {
                ablage::uebernimm(&d.pfad, &d.pfad, Zustand::Offen)?;
            }
            if staende::ist_platzarchiv(&d.rel) {
                archiv::raeume_halbe_weg(&d.pfad);
                archiv::mache_offen(&d.pfad, Some(id), None)?;
            }
        }
        let datei = self.schutz_datei();
        crate::platte::remove_file(&datei).map_err(Fehler::datei(&datei))?;
        krypto::vergiss_schluessel(id);
        Ok(())
    }

    /// Nimmt nach der Anmeldung den Schlüssel in den Bund. Ab jetzt lassen
    /// sich verschlüsselte Dateien lesen und werden neue verschlüsselt.
    pub fn schliesse_auf(&self, anmeldung: &Anmeldung) {
        krypto::merke_schluessel(anmeldung.id, anmeldung.schluessel.clone());
        if anmeldung.verschluesselung {
            krypto::verschluessle_unter(&self.wurzel, anmeldung.id);
        }
    }

    /// Sperrt wieder: Der Schlüssel verlässt den Bund.
    pub fn schliesse_ab(&self) {
        krypto::schreibe_offen_unter(&self.wurzel);
        if let Ok(Some(akte)) = self.lies_akte() {
            if let Ok(id) = akte.id() {
                krypto::vergiss_schluessel(id);
            }
        }
    }

    /// Schaltet die Verschlüsselung der Daten ein oder aus und stellt alle
    /// vorhandenen Dateien um. `melde` bekommt erledigte und gesamte Byte.
    /// Bricht die Umstellung ab, etwa weil der Stick gezogen wird, bleibt
    /// jede Datei für sich heil, und ein neuer Aufruf macht weiter.
    pub fn setze_verschluesselung(&self, anmeldung: &Anmeldung, an: bool, melde: &mut dyn FnMut(u64, u64)) -> Ergebnis<()> {
        let mut akte = self.akte()?;
        akte.verschluesselung = an;
        akte.umstellung = true;
        self.schreibe_akte(&akte)?;
        krypto::merke_schluessel(anmeldung.id, anmeldung.schluessel.clone());
        if an {
            krypto::verschluessle_unter(&self.wurzel, anmeldung.id);
        } else {
            krypto::schreibe_offen_unter(&self.wurzel);
        }

        let dateien = archiv::sammle(&self.wurzel, &|rel| krypto::ist_ausgenommen(Path::new(rel)))?;
        let gesamt: u64 = dateien.iter().map(|d| d.groesse).sum();
        let mut fertig = 0;
        melde(0, gesamt);
        for d in &dateien {
            if krypto::datei_ist_verschluesselt(&d.pfad) != an {
                ablage::uebernimm(&d.pfad, &d.pfad, if an { Zustand::WieAmPlatz } else { Zustand::Offen })?;
            }
            // Im Archiv eines Speicherplatzes können die Texte einzeln
            // verschlüsselt sein. Auch sie werden offen.
            if staende::ist_platzarchiv(&d.rel) {
                archiv::raeume_halbe_weg(&d.pfad);
                if !an {
                    archiv::mache_offen(&d.pfad, Some(anmeldung.id), None)?;
                }
            }
            fertig += d.groesse;
            melde(fertig, gesamt);
        }
        akte.umstellung = false;
        self.schreibe_akte(&akte)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use super::*;
    use crate::datenordner::Art;

    const PASSWORT: &str = "Rabe mit Krone 1252";
    const JETZT: u64 = 1_800_000_000;

    fn mit_schutz() -> (tempfile::TempDir, Datenordner, Anmeldung, Vec<String>) {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        let (anmeldung, codes) = daten.richte_schutz_ein_mit(PASSWORT, Kosten::PROBE, Kosten::PROBE).unwrap();
        (tmp, daten, anmeldung, codes)
    }

    #[test]
    fn angemeldet_bleiben_gilt_dreissig_tage() {
        let (_tmp, daten, anmeldung, _) = mit_schutz();
        let (zettel, ablauf) = daten.merke_anmeldung(&anmeldung, JETZT).unwrap();
        assert_eq!(ablauf, JETZT + 30 * 24 * 3600);
        assert!(!fs::read_to_string(daten.wurzel.join(DATEI)).unwrap().contains(&hex(anmeldung.schluessel.bytes())), "der Schlüssel steht nicht im Datenordner");

        let (wieder, bis) = daten.melde_an_gemerkt(&zettel, JETZT + 29 * 24 * 3600).unwrap();
        assert_eq!((wieder.schluessel.bytes(), wieder.id, bis), (anmeldung.schluessel.bytes(), anmeldung.id, ablauf));
        assert!(matches!(daten.melde_an_gemerkt(&zettel, ablauf), Err(Fehler::Gesperrt)), "nach 30 Tagen ist Schluss");
        assert!(matches!(daten.melde_an_gemerkt(&zettel, JETZT - 3 * 24 * 3600), Err(Fehler::Gesperrt)), "eine zurückgestellte Uhr hilft nicht");
        assert!(matches!(daten.melde_an_gemerkt(b"Unsinn", JETZT), Err(Fehler::Gesperrt)));

        // Ein zweites Gerät bekommt einen eigenen Zettel, der erste gilt weiter.
        let (zweiter, _) = daten.merke_anmeldung(&anmeldung, JETZT + 100).unwrap();
        assert!(daten.melde_an_gemerkt(&zettel, JETZT + 200).is_ok() && daten.melde_an_gemerkt(&zweiter, JETZT + 200).is_ok());
    }

    #[test]
    fn angemeldet_bleiben_endet_mit_passwortwechsel_und_auf_wunsch() {
        let (_tmp, daten, anmeldung, codes) = mit_schutz();
        let (zettel, _) = daten.merke_anmeldung(&anmeldung, JETZT).unwrap();
        daten.vergiss_gemerkte().unwrap();
        assert!(matches!(daten.melde_an_gemerkt(&zettel, JETZT + 10), Err(Fehler::Gesperrt)));
        daten.vergiss_gemerkte().unwrap();

        let (zettel, _) = daten.merke_anmeldung(&anmeldung, JETZT).unwrap();
        daten.aendere_passwort(PASSWORT, "Ein ganz neues Passwort").unwrap();
        assert!(matches!(daten.melde_an_gemerkt(&zettel, JETZT + 10), Err(Fehler::Gesperrt)), "nach dem Passwortwechsel meldet sich jedes Gerät neu an");

        let (zettel, _) = daten.merke_anmeldung(&anmeldung, JETZT).unwrap();
        daten.setze_passwort_zurueck(&codes[0], None, "Noch ein neues Passwort", JETZT).unwrap();
        assert!(matches!(daten.melde_an_gemerkt(&zettel, JETZT + 10), Err(Fehler::Gesperrt)));

        let (zettel, _) = daten.merke_anmeldung(&anmeldung, JETZT).unwrap();
        let (geheimnis, _) = daten.beginne_zweifaktor().unwrap();
        daten.bestaetige_zweifaktor(&anmeldung.schluessel, &geheimnis, &app_code(&geheimnis, JETZT), JETZT).unwrap();
        assert!(matches!(daten.melde_an_gemerkt(&zettel, JETZT + 10), Err(Fehler::Gesperrt)), "mit neuem zweiten Faktor ebenso");
        // Danach überspringt ein neuer Zettel auch den zweiten Faktor.
        let (zettel, _) = daten.merke_anmeldung(&anmeldung, JETZT).unwrap();
        assert!(daten.melde_an_gemerkt(&zettel, JETZT + 10).is_ok());
    }

    #[test]
    fn merkzettel_eines_anderen_schutzes_gilt_nicht() {
        let (_tmp, daten, anmeldung, _) = mit_schutz();
        let (_tmp2, andere, fremde, _) = mit_schutz();
        let (zettel, _) = daten.merke_anmeldung(&anmeldung, JETZT).unwrap();
        andere.merke_anmeldung(&fremde, JETZT).unwrap();
        assert!(matches!(andere.melde_an_gemerkt(&zettel, JETZT + 10), Err(Fehler::Gesperrt)));
        // Auch nicht, wenn jemand die Kennung in die fremde Datei schreibt: Der Schlüssel passt nicht zum Siegel.
        let text = fs::read_to_string(daten.wurzel.join(DATEI)).unwrap();
        let kennung = text.lines().find_map(|z| z.strip_prefix("kennung = ")).unwrap().trim_matches('"').to_string();
        let fremd = fs::read_to_string(andere.wurzel.join(DATEI)).unwrap();
        let alt = fremd.lines().find_map(|z| z.strip_prefix("kennung = ")).unwrap().trim_matches('"').to_string();
        fs::write(andere.wurzel.join(DATEI), fremd.replace(&alt, &kennung)).unwrap();
        assert!(matches!(andere.melde_an_gemerkt(&zettel, JETZT + 10), Err(Fehler::Gesperrt)));
    }

    #[test]
    fn schluessel_einer_schutzdatei_lesen() {
        let (_tmp, daten, anmeldung, _) = mit_schutz();
        let text = fs::read_to_string(daten.wurzel.join(DATEI)).unwrap();
        assert_eq!(schluessel_in(&text), Some((anmeldung.id, false)));
        assert_eq!(daten.schluessel_kennung(), Some(anmeldung.id));
        assert_eq!(schluessel_in("kein toml ="), None);
        assert_eq!(Datenordner::neu(daten.wurzel.join("leer")).schluessel_kennung(), None);
    }

    /// Der Code, den die Authenticator-App zu dieser Zeit zeigt.
    fn app_code(geheimnis: &[u8], zeit: u64) -> String {
        format!("{:06}", totp(geheimnis, zeit / SCHRITT_SEKUNDEN))
    }

    /// Ein Code, der zu dieser Zeit sicher nicht gilt.
    fn falscher_code(geheimnis: &[u8], zeit: u64) -> String {
        let mitte = zeit / SCHRITT_SEKUNDEN;
        let gueltig: Vec<u32> = (mitte - 1..=mitte + 1).map(|s| totp(geheimnis, s)).collect();
        format!("{:06}", (0..10).find(|z| !gueltig.contains(z)).unwrap())
    }

    #[test]
    fn totp_stimmt_mit_dem_standard_ueberein() {
        // Prüfwerte aus RFC 6238, auf sechs Stellen gekürzt.
        let geheimnis = b"12345678901234567890";
        assert_eq!(totp(geheimnis, 59 / 30), 287_082);
        assert_eq!(totp(geheimnis, 1_111_111_109 / 30), 81_804);
        assert_eq!(totp(geheimnis, 1_234_567_890 / 30), 5_924);
        assert_eq!(totp(geheimnis, 2_000_000_000 / 30), 279_037);
        assert_eq!(base32(b"12345678901234567890"), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert_eq!(base32(b"f"), "MY");
        assert_eq!(aus_hex(&hex(&[0, 15, 255])).unwrap(), [0, 15, 255]);
        assert!(aus_hex("abc").is_none() && aus_hex("zz").is_none());
    }

    #[test]
    fn einrichten_und_mit_passwort_anmelden() {
        let (_tmp, daten, anmeldung, codes) = mit_schutz();
        assert!(daten.ist_geschuetzt());
        assert_eq!(daten.schutzstand().unwrap(), Schutzstand { eingerichtet: true, zweifaktor: false, verschluesselung: false, umstellung: false, notfallcodes: 10 });
        assert_eq!(codes.len(), 10);
        assert!(codes.iter().all(|c| c.len() == 19 && c.split('-').all(|g| g.len() == 4)), "{codes:?}");

        let wieder = daten.melde_an(PASSWORT, None, JETZT).unwrap();
        assert_eq!(wieder.schluessel, anmeldung.schluessel);
        assert_eq!(wieder.id, anmeldung.id);
        assert!(matches!(daten.melde_an("Rabe mit Krone 1253", None, JETZT), Err(Fehler::FalschesPasswort)));
        assert!(matches!(daten.richte_schutz_ein(PASSWORT), Err(Fehler::SchutzVorhanden)));

        // In der Datei steht weder das Passwort noch ein Code.
        let text = fs::read_to_string(daten.schutz_datei()).unwrap();
        assert!(!text.contains(PASSWORT) && codes.iter().all(|c| !text.contains(c) && !text.contains(&saeubere(c))));
    }

    #[test]
    fn kurze_passwoerter_und_fehlender_schutz() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        assert!(!daten.ist_geschuetzt());
        assert!(!daten.schutzstand().unwrap().eingerichtet);
        assert!(matches!(daten.richte_schutz_ein("kurz"), Err(Fehler::PasswortZuKurz(8))));
        assert!(matches!(daten.melde_an(PASSWORT, None, JETZT), Err(Fehler::SchutzFehlt)));
        assert!(!daten.ist_geschuetzt());
    }

    #[test]
    fn passwort_aendern() {
        let (_tmp, daten, anmeldung, _) = mit_schutz();
        assert!(matches!(daten.aendere_passwort("falsch geraten", "Neues Passwort 77"), Err(Fehler::FalschesPasswort)));
        assert!(matches!(daten.aendere_passwort(PASSWORT, "kurz"), Err(Fehler::PasswortZuKurz(_))));
        daten.aendere_passwort(PASSWORT, "Neues Passwort 77").unwrap();
        assert!(matches!(daten.melde_an(PASSWORT, None, JETZT), Err(Fehler::FalschesPasswort)));
        assert_eq!(daten.melde_an("Neues Passwort 77", None, JETZT).unwrap().schluessel, anmeldung.schluessel, "der Hauptschlüssel bleibt");
        assert!(daten.pruefe_admin_passwort("Neues Passwort 77").is_ok());
    }

    #[test]
    fn zweiter_faktor_mit_app_und_notfallcode() {
        let (_tmp, daten, anmeldung, codes) = mit_schutz();
        let (geheimnis, entwurf) = daten.beginne_zweifaktor().unwrap();
        assert!(entwurf.adresse.starts_with("otpauth://totp/Kaiserreich:Admin?secret="));
        assert_eq!(entwurf.qr.len(), entwurf.qr_breite * entwurf.qr_breite);
        assert!(entwurf.qr_breite >= 21 && entwurf.qr.iter().any(|f| *f) && entwurf.qr.iter().any(|f| !*f));
        assert_eq!(entwurf.geheimnis.replace(' ', ""), base32(&geheimnis));

        // Erst ein richtiger Code schaltet ihn ein.
        assert!(matches!(daten.bestaetige_zweifaktor(&anmeldung.schluessel, &geheimnis, &falscher_code(&geheimnis, JETZT), JETZT), Err(Fehler::FalscherCode)));
        assert!(!daten.schutzstand().unwrap().zweifaktor);
        daten.bestaetige_zweifaktor(&anmeldung.schluessel, &geheimnis, &app_code(&geheimnis, JETZT), JETZT).unwrap();
        assert!(daten.schutzstand().unwrap().zweifaktor);

        let spaeter = JETZT + 120;
        assert!(matches!(daten.melde_an(PASSWORT, None, spaeter), Err(Fehler::CodeNoetig)));
        assert!(matches!(daten.melde_an(PASSWORT, Some("  "), spaeter), Err(Fehler::CodeNoetig)));
        assert!(matches!(daten.melde_an("falsches Passwort", Some(&app_code(&geheimnis, spaeter)), spaeter), Err(Fehler::FalschesPasswort)));
        assert!(matches!(daten.melde_an(PASSWORT, Some(&falscher_code(&geheimnis, spaeter)), spaeter), Err(Fehler::FalscherCode)));

        // Die Uhr darf einen Schritt nachgehen, und Leerzeichen stören nicht.
        let code = app_code(&geheimnis, spaeter - 30);
        let getrennt = format!("{} {}", &code[..3], &code[3..]);
        assert!(!daten.melde_an(PASSWORT, Some(&getrennt), spaeter).unwrap().notfallcode_benutzt);
        assert!(matches!(daten.melde_an(PASSWORT, Some(&code), spaeter), Err(Fehler::FalscherCode)), "kein Code gilt zweimal");

        // Ein Notfall-Code springt für die App ein, genau einmal.
        let klein = codes[3].to_lowercase().replace('-', " ");
        assert!(daten.melde_an(PASSWORT, Some(&klein), spaeter).unwrap().notfallcode_benutzt);
        assert_eq!(daten.schutzstand().unwrap().notfallcodes, 9);
        assert!(matches!(daten.melde_an(PASSWORT, Some(&codes[3]), spaeter), Err(Fehler::FalscherCode)));
        assert!(matches!(daten.melde_an(PASSWORT, Some("AAAA-BBBB-CCCC-DDDD"), spaeter), Err(Fehler::FalscherCode)));

        let neue = daten.erneuere_notfallcodes(&anmeldung.schluessel).unwrap();
        assert_eq!(daten.schutzstand().unwrap().notfallcodes, 10);
        assert!(matches!(daten.melde_an(PASSWORT, Some(&codes[0]), spaeter), Err(Fehler::FalscherCode)), "alte Codes sind ungültig");
        assert!(daten.melde_an(PASSWORT, Some(&neue[0]), spaeter).is_ok());

        daten.entferne_zweifaktor().unwrap();
        assert!(daten.melde_an(PASSWORT, None, spaeter).is_ok());
    }

    #[test]
    fn passwort_vergessen() {
        let (_tmp, daten, anmeldung, codes) = mit_schutz();
        assert!(matches!(daten.setze_passwort_zurueck("AAAA-BBBB-CCCC-DDDD", None, "Ganz neues Passwort", JETZT), Err(Fehler::FalscherCode)));
        assert!(matches!(daten.setze_passwort_zurueck(&codes[0], None, "kurz", JETZT), Err(Fehler::PasswortZuKurz(_))));
        assert_eq!(daten.schutzstand().unwrap().notfallcodes, 10, "ein Fehlschlag verbraucht keinen Code");
        let neu = daten.setze_passwort_zurueck(&codes[0], None, "Ganz neues Passwort", JETZT).unwrap();
        assert_eq!(neu.schluessel, anmeldung.schluessel);
        assert!(daten.melde_an("Ganz neues Passwort", None, JETZT).is_ok());
        assert!(matches!(daten.melde_an(PASSWORT, None, JETZT), Err(Fehler::FalschesPasswort)));
        assert!(matches!(daten.setze_passwort_zurueck(&codes[0], None, "Noch ein Passwort", JETZT), Err(Fehler::FalscherCode)));

        // Mit Authenticator-App braucht es beides.
        let (geheimnis, _) = daten.beginne_zweifaktor().unwrap();
        daten.bestaetige_zweifaktor(&anmeldung.schluessel, &geheimnis, &app_code(&geheimnis, JETZT), JETZT).unwrap();
        let spaeter = JETZT + 300;
        assert!(matches!(daten.setze_passwort_zurueck(&codes[1], None, "Drittes Passwort", spaeter), Err(Fehler::CodeNoetig)));
        assert!(matches!(daten.setze_passwort_zurueck(&codes[1], Some(&codes[2]), "Drittes Passwort", spaeter), Err(Fehler::FalscherCode)), "zwei Notfall-Codes genügen nicht");
        daten.setze_passwort_zurueck(&codes[1], Some(&app_code(&geheimnis, spaeter)), "Drittes Passwort", spaeter).unwrap();
        assert!(daten.melde_an("Drittes Passwort", Some(&app_code(&geheimnis, spaeter + 60)), spaeter + 60).is_ok());
    }

    #[test]
    fn verschluesselung_ein_und_wieder_aus() {
        let (tmp, daten, anmeldung, _) = mit_schutz();
        daten.schliesse_auf(&anmeldung);
        let welt = daten.lege_arbeitsbereich_an("World of Empire", Art::Welt).unwrap();
        let artikel = welt.artikel_ordner().join("Kaiser.md");
        let bild = welt.ordner.join("medien").join("burg.png");
        fs::create_dir_all(bild.parent().unwrap()).unwrap();
        fs::write(&artikel, "Der Kaiser ist ein Hochstapler.").unwrap();
        fs::write(&bild, vec![7u8; 150_000]).unwrap();
        daten.speichere_einstellungen(&Default::default()).unwrap();

        let mut verlauf = Vec::new();
        daten.setze_verschluesselung(&anmeldung, true, &mut |fertig, gesamt| verlauf.push((fertig, gesamt))).unwrap();
        assert!(verlauf.len() >= 3 && verlauf.last().unwrap().0 == verlauf.last().unwrap().1 && verlauf.windows(2).all(|w| w[0].0 <= w[1].0));
        let stand = daten.schutzstand().unwrap();
        assert!(stand.verschluesselung && !stand.umstellung);
        assert!(!String::from_utf8_lossy(&fs::read(&artikel).unwrap()).contains("Hochstapler"));
        for pfad in [&artikel, &bild, &welt.ordner.join("arbeitsbereich.toml")] {
            assert!(krypto::datei_ist_verschluesselt(pfad), "{pfad:?}");
        }
        for offen in ["einstellungen.toml", "kaiserreich.toml", DATEI] {
            assert!(!krypto::datei_ist_verschluesselt(&daten.wurzel.join(offen)), "{offen}");
        }
        // Angemeldet ist alles wie zuvor lesbar, Neues wird verschlüsselt.
        assert_eq!(ablage::lies_text(&artikel).unwrap(), "Der Kaiser ist ein Hochstapler.");
        assert_eq!(daten.arbeitsbereiche().unwrap()[0].ergebnis.as_ref().unwrap().angaben.name, "World of Empire");
        let neu = daten.lege_arbeitsbereich_an("Novel", Art::Schreibprojekt).unwrap();
        assert!(krypto::datei_ist_verschluesselt(&neu.ordner.join("arbeitsbereich.toml")));
        let fremd = tmp.path().join("karte.png");
        fs::write(&fremd, b"karte").unwrap();
        let kopie = daten.uebernimm_menue_hintergrund(&fremd, "").unwrap();
        assert!(krypto::datei_ist_verschluesselt(&kopie));
        assert_eq!(ablage::lies_bytes(&kopie).unwrap(), b"karte");

        // Gesperrt ist nichts aus der Welt lesbar, die Anmeldung öffnet es wieder.
        daten.schliesse_ab();
        assert!(ablage::lies_text(&artikel).is_err());
        assert!(daten.arbeitsbereiche().unwrap().iter().all(|e| e.ergebnis.is_err()));
        assert!(daten.lies_einstellungen().is_ok(), "Einstellungen gehen auch gesperrt");
        let wieder = daten.melde_an(PASSWORT, None, JETZT).unwrap();
        assert!(wieder.verschluesselung);
        daten.schliesse_auf(&wieder);
        assert_eq!(ablage::lies_text(&artikel).unwrap(), "Der Kaiser ist ein Hochstapler.");

        // Solange verschlüsselt ist, bleibt der Schutz.
        assert!(matches!(daten.entferne_schutz(PASSWORT), Err(Fehler::NochVerschluesselt)));
        daten.setze_verschluesselung(&wieder, false, &mut |_, _| {}).unwrap();
        assert_eq!(fs::read_to_string(&artikel).unwrap(), "Der Kaiser ist ein Hochstapler.");
        assert_eq!(fs::read(&bild).unwrap(), vec![7u8; 150_000]);
        assert!(matches!(daten.entferne_schutz("falsch geraten"), Err(Fehler::FalschesPasswort)));
        daten.entferne_schutz(PASSWORT).unwrap();
        assert!(!daten.ist_geschuetzt());
    }

    #[test]
    fn eine_abgebrochene_umstellung_laesst_sich_fortsetzen() {
        let (_tmp, daten, anmeldung, _) = mit_schutz();
        daten.schliesse_auf(&anmeldung);
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        for i in 0..4 {
            fs::write(welt.artikel_ordner().join(format!("{i}.md")), format!("Artikel {i}")).unwrap();
        }
        // So sieht es aus, wenn mittendrin der Stick gezogen wurde:
        // Ein Teil ist verschlüsselt, der Rest nicht, und die Umstellung ist vermerkt.
        let mut akte = daten.akte().unwrap();
        akte.verschluesselung = true;
        akte.umstellung = true;
        daten.schreibe_akte(&akte).unwrap();
        krypto::verschluessle_unter(&daten.wurzel, anmeldung.id);
        let halb = welt.artikel_ordner().join("1.md");
        ablage::uebernimm(&halb, &halb, Zustand::WieAmPlatz).unwrap();

        let neu = daten.melde_an(PASSWORT, None, JETZT).unwrap();
        assert!(neu.umstellung && neu.verschluesselung);
        for i in 0..4 {
            assert_eq!(ablage::lies_text(&welt.artikel_ordner().join(format!("{i}.md"))).unwrap(), format!("Artikel {i}"), "beides bleibt lesbar");
        }
        daten.setze_verschluesselung(&neu, true, &mut |_, _| {}).unwrap();
        assert!(!daten.schutzstand().unwrap().umstellung);
        for i in 0..4 {
            assert!(krypto::datei_ist_verschluesselt(&welt.artikel_ordner().join(format!("{i}.md"))));
        }
    }

    #[test]
    fn kaputte_schutzdatei_haelt_die_app_zu() {
        let (_tmp, daten, _, _) = mit_schutz();
        fs::write(daten.schutz_datei(), "kein toml [").unwrap();
        assert!(daten.ist_geschuetzt(), "im Zweifel bleibt die App zu");
        assert!(matches!(daten.schutzstand(), Err(Fehler::SchutzUnlesbar(_))));
        assert!(matches!(daten.melde_an(PASSWORT, None, JETZT), Err(Fehler::SchutzUnlesbar(_))));
    }
}
