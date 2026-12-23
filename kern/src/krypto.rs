//! Verschlüsselung: Schlüssel, versiegelte Dateien und der Schlüsselbund.
//!
//! Eine verschlüsselte Datei behält ihren Namen und ihren Platz. Sie beginnt
//! mit einem Kopf aus 32 Byte, danach folgt der Inhalt in Blöcken:
//!
//! ```text
//! "KRVS" 0x01 | Kennung des Schlüssels (8) | Zufallswert (19)
//! Block 1: bis zu 64 KiB Inhalt, versiegelt, dazu 16 Byte Prüfmarke
//! Block 2: …
//! ```
//!
//! Jeder Block ist für sich mit XChaCha20-Poly1305 versiegelt. Seine Nummer
//! und die Angabe, ob er der letzte ist, gehen in die Versiegelung ein. So
//! fällt auf, wenn Blöcke vertauscht, verändert oder abgeschnitten wurden,
//! und ein großes Video lässt sich ab jeder Stelle abspielen, ohne es ganz
//! zu entschlüsseln.
//!
//! Der Schlüsselbund hält die Schlüssel, solange jemand angemeldet ist. Er
//! weiß auch, unterhalb welcher Ordner neu Geschriebenes verschlüsselt
//! wird. Lesen erkennt verschlüsselte Dateien von selbst an ihrem Kopf.

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

use crate::fehler::{Ergebnis, Fehler};

const MAGIE: &[u8; 5] = b"KRVS\x01";
pub(crate) const KOPF: usize = 32;
const VORSATZ: usize = 19;
const BLOCK: usize = 64 * 1024;
const MARKE: usize = 16;
const NONCE: usize = 24;

pub type SchluesselId = [u8; 8];

/// Füllt ein Feld mit Zufall aus dem Betriebssystem.
pub fn zufall<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).expect("Das Betriebssystem liefert keine Zufallszahlen");
    bytes
}

/// Ein geheimer Schlüssel. Er wird beim Wegwerfen aus dem Speicher gelöscht
/// und nie ausgegeben.
#[derive(Clone, PartialEq, Eq)]
pub struct Schluessel([u8; 32]);

impl Schluessel {
    pub fn neu() -> Self {
        Self(zufall())
    }

    pub fn aus(bytes: &[u8]) -> Option<Self> {
        <[u8; 32]>::try_from(bytes).ok().map(Self)
    }

    /// Ob zwei Schlüssel gleich sind, in fester Zeit.
    pub fn ist_gleich(&self, anderer: &Schluessel) -> bool {
        use subtle::ConstantTimeEq;
        bool::from(self.0.ct_eq(&anderer.0))
    }

    pub(crate) fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    fn chiffre(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new_from_slice(&self.0).expect("Ein Schlüssel hat immer 32 Byte")
    }
}

impl Drop for Schluessel {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// Ein Passwort, das bis zum nächsten Versuch im Speicher wartet. Es wird
/// beim Wegwerfen gelöscht und nie ausgegeben.
#[derive(Clone)]
pub struct Geheimtext(String);

impl Geheimtext {
    pub fn neu(text: &str) -> Self {
        Self(text.to_string())
    }

    pub fn als_str(&self) -> &str {
        &self.0
    }
}

impl Drop for Geheimtext {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl std::fmt::Debug for Geheimtext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Geheimtext(…)")
    }
}

impl std::fmt::Debug for Schluessel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Schluessel(…)")
    }
}

/// Wie aufwendig aus einem Passwort ein Schlüssel wird (Argon2id). Je
/// höher, desto länger braucht auch jemand, der Passwörter durchprobiert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kosten {
    pub speicher_kib: u32,
    pub durchlaeufe: u32,
    pub faeden: u32,
}

impl Kosten {
    /// Für das Passwort: 64 MiB Speicher, drei Durchläufe.
    pub const STARK: Kosten = Kosten { speicher_kib: 64 * 1024, durchlaeufe: 3, faeden: 1 };
    /// Für Notfall-Codes. Sie sind lang und zufällig, darum genügt wenig.
    pub const LEICHT: Kosten = Kosten { speicher_kib: 8 * 1024, durchlaeufe: 1, faeden: 1 };
    /// Nur für Prüfungen, damit sie schnell laufen.
    pub const PROBE: Kosten = Kosten { speicher_kib: 16, durchlaeufe: 1, faeden: 1 };

    /// Hält Werte aus einer veränderten Datei in vernünftigen Grenzen.
    fn begrenzt(self) -> Kosten {
        let faeden = self.faeden.clamp(1, 8);
        Kosten { speicher_kib: self.speicher_kib.clamp(8 * faeden, 1024 * 1024), durchlaeufe: self.durchlaeufe.clamp(1, 20), faeden }
    }
}

/// Macht aus einem Passwort oder Code und einem Salz einen Schlüssel.
pub fn leite_ab(geheimnis: &[u8], salz: &[u8], kosten: Kosten) -> Ergebnis<Schluessel> {
    let k = kosten.begrenzt();
    let fehler = |e: argon2::Error| Fehler::SchutzUnlesbar(format!("Der Schlüssel ließ sich nicht ableiten ({e})."));
    let params = Params::new(k.speicher_kib, k.durchlaeufe, k.faeden, Some(32)).map_err(fehler)?;
    let mut aus = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into(geheimnis, salz, &mut aus).map_err(fehler)?;
    let schluessel = Schluessel(aus);
    aus.zeroize();
    Ok(schluessel)
}

/// Versiegelt ein kurzes Geheimnis. `zusatz` bindet es an seinen Zweck.
pub fn versiegle(schluessel: &Schluessel, klartext: &[u8], zusatz: &[u8]) -> Vec<u8> {
    let nonce: [u8; NONCE] = zufall();
    let mut aus = nonce.to_vec();
    let siegel = schluessel.chiffre().encrypt(&XNonce::from(nonce), Payload { msg: klartext, aad: zusatz }).expect("Versiegeln im Speicher gelingt immer");
    aus.extend_from_slice(&siegel);
    aus
}

/// Wie [`versiegle`], aber derselbe Inhalt ergibt immer dieselben Bytes: Der
/// Einmalwert entsteht aus Schlüssel, Zweck und Inhalt. Für Dateien, die nur
/// neu verschickt werden sollen, wenn sich etwas geändert hat.
pub fn versiegle_stetig(schluessel: &Schluessel, klartext: &[u8], zusatz: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for teil in [schluessel.bytes().as_slice(), zusatz, klartext] {
        h.update((teil.len() as u64).to_le_bytes());
        h.update(teil);
    }
    let nonce: [u8; NONCE] = h.finalize()[..NONCE].try_into().expect("24 von 32 Bytes");
    let mut aus = nonce.to_vec();
    aus.extend(schluessel.chiffre().encrypt(&XNonce::from(nonce), Payload { msg: klartext, aad: zusatz }).expect("Versiegeln im Speicher gelingt immer"));
    aus
}

/// Öffnet, was [`versiegle`] geschrieben hat. Passt der Schlüssel nicht
/// oder wurde etwas verändert, kommt nichts zurück.
pub fn entsiegle(schluessel: &Schluessel, daten: &[u8], zusatz: &[u8]) -> Option<Vec<u8>> {
    if daten.len() < NONCE + MARKE {
        return None;
    }
    let (nonce, siegel) = daten.split_at(NONCE);
    let nonce: [u8; NONCE] = nonce.try_into().ok()?;
    schluessel.chiffre().decrypt(&XNonce::from(nonce), Payload { msg: siegel, aad: zusatz }).ok()
}

// ---------- Schlüsselbund ----------

#[derive(Default)]
struct Bund {
    schluessel: HashMap<SchluesselId, Schluessel>,
    /// Unterhalb dieser Ordner wird neu Geschriebenes verschlüsselt.
    wurzeln: Vec<(PathBuf, SchluesselId)>,
}

static BUND: RwLock<Option<Bund>> = RwLock::new(None);

fn im_bund<T>(tat: impl FnOnce(&mut Bund) -> T) -> T {
    let mut sperre = BUND.write().unwrap_or_else(|vergiftet| vergiftet.into_inner());
    tat(sperre.get_or_insert_with(Bund::default))
}

/// Nimmt einen Schlüssel in den Bund. Ab jetzt lassen sich Dateien lesen,
/// die mit ihm verschlüsselt sind.
pub fn merke_schluessel(id: SchluesselId, schluessel: Schluessel) {
    im_bund(|b| b.schluessel.insert(id, schluessel));
}

/// Ab jetzt wird unterhalb von `wurzel` verschlüsselt geschrieben.
pub fn verschluessle_unter(wurzel: &Path, id: SchluesselId) {
    im_bund(|b| {
        b.wurzeln.retain(|(w, _)| w != wurzel);
        b.wurzeln.push((wurzel.to_path_buf(), id));
    });
}

/// Ab jetzt wird unterhalb von `wurzel` wieder offen geschrieben.
pub fn schreibe_offen_unter(wurzel: &Path) {
    im_bund(|b| b.wurzeln.retain(|(w, _)| w != wurzel));
}

/// Vergisst einen Schlüssel und alles, was an ihm hängt.
pub fn vergiss_schluessel(id: SchluesselId) {
    im_bund(|b| {
        b.schluessel.remove(&id);
        b.wurzeln.retain(|(_, i)| *i != id);
    });
}

/// Ein Schlüssel, der gerade im Bund liegt, etwa der der angemeldeten
/// Spielleitung.
pub(crate) fn bekannter_schluessel(id: &SchluesselId) -> Option<Schluessel> {
    leseschluessel(id)
}

fn leseschluessel(id: &SchluesselId) -> Option<Schluessel> {
    im_bund(|b| b.schluessel.get(id).cloned())
}

/// Dateien, die immer offen bleiben: Die App braucht sie schon vor der
/// Anmeldung, und sie enthalten nichts aus der Welt.
pub fn ist_ausgenommen(rel: &Path) -> bool {
    let mut teile = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned());
    let Some(erster) = teile.next() else { return true };
    if erster == ".app" || erster == "einstellungsprofile" {
        return true;
    }
    // spielerkonto.toml gibt es nur im Datenordner eines Spielers (Schritt 10):
    // Er braucht sie zum Anmelden, und sie enthält nur verschlossene Fächer.
    teile.next().is_none() && ["kaiserreich.toml", "schutz.toml", "einstellungen.toml", "sitzung.toml", "nutzung.toml", "spielerkonto.toml"].contains(&erster.as_str())
}

/// Der Schlüssel, mit dem eine Datei an diesem Platz zu schreiben ist.
/// Fehlt er, wird sie offen geschrieben.
pub fn schreibschluessel(pfad: &Path) -> Option<(SchluesselId, Schluessel)> {
    im_bund(|b| {
        let (wurzel, id) = b.wurzeln.iter().find(|(w, _)| pfad.starts_with(w))?;
        let rel = pfad.strip_prefix(wurzel).ok()?;
        if ist_ausgenommen(rel) {
            return None;
        }
        b.schluessel.get(id).map(|s| (*id, s.clone()))
    })
}

// ---------- Dateien ----------

fn hat_kopf(bytes: &[u8]) -> bool {
    bytes.len() >= KOPF && bytes.starts_with(MAGIE)
}

/// Ob dieser Inhalt eine verschlüsselte Datei ist.
pub fn ist_verschluesselt(bytes: &[u8]) -> bool {
    hat_kopf(bytes)
}

/// Ob der Schlüssel, mit dem dieser Inhalt verschlüsselt ist, gerade bekannt
/// ist. `kopf` ist der Anfang des Inhalts.
pub fn schluessel_bekannt(kopf: &[u8]) -> bool {
    if !hat_kopf(kopf) {
        return false;
    }
    let id: SchluesselId = kopf[MAGIE.len()..MAGIE.len() + 8].try_into().expect("Der Kopf ist lang genug");
    leseschluessel(&id).is_some()
}

/// Zu welchem Schlüssel ein verschlüsselter Inhalt gehört. `kopf` ist sein Anfang.
pub(crate) fn schluessel_von(kopf: &[u8]) -> Option<SchluesselId> {
    if !hat_kopf(kopf) {
        return None;
    }
    kopf[MAGIE.len()..MAGIE.len() + 8].try_into().ok()
}

/// Ob die Datei an diesem Pfad verschlüsselt ist.
pub fn datei_ist_verschluesselt(pfad: &Path) -> bool {
    let mut kopf = [0u8; KOPF];
    fs::File::open(pfad).and_then(|mut d| d.read_exact(&mut kopf)).is_ok() && hat_kopf(&kopf)
}

/// Mit welchem Schlüssel die Datei verschlüsselt ist; `None`, wenn sie offen liegt.
pub(crate) fn dateischluessel(pfad: &Path) -> Option<SchluesselId> {
    let mut kopf = [0u8; KOPF];
    fs::File::open(pfad).and_then(|mut d| d.read_exact(&mut kopf)).ok()?;
    hat_kopf(&kopf).then(|| kopf[MAGIE.len()..MAGIE.len() + 8].try_into().expect("Der Kopf ist lang genug"))
}

fn blocknonce(vorsatz: &[u8], nr: u32, letzter: bool) -> XNonce {
    let mut nonce = [0u8; NONCE];
    nonce[..VORSATZ].copy_from_slice(vorsatz);
    nonce[VORSATZ..VORSATZ + 4].copy_from_slice(&nr.to_be_bytes());
    nonce[NONCE - 1] = u8::from(letzter);
    XNonce::from(nonce)
}

/// Liest, bis der Puffer voll oder die Quelle zu Ende ist.
fn fuelle(quelle: &mut impl Read, puffer: &mut [u8]) -> std::io::Result<usize> {
    let mut gelesen = 0;
    while gelesen < puffer.len() {
        match quelle.read(&mut puffer[gelesen..])? {
            0 => break,
            n => gelesen += n,
        }
    }
    Ok(gelesen)
}

/// Verschlüsselt einen Strom Block für Block. Auch sehr große Dateien
/// brauchen dabei kaum Arbeitsspeicher.
pub fn verschluessle_strom(schluessel: &Schluessel, id: SchluesselId, quelle: &mut impl Read, ziel: &mut impl Write) -> std::io::Result<()> {
    let vorsatz: [u8; VORSATZ] = zufall();
    ziel.write_all(MAGIE)?;
    ziel.write_all(&id)?;
    ziel.write_all(&vorsatz)?;
    let chiffre = schluessel.chiffre();
    let mut jetzt = vec![0u8; BLOCK];
    let mut danach = vec![0u8; BLOCK];
    let mut laenge = fuelle(quelle, &mut jetzt)?;
    let mut nr: u32 = 0;
    loop {
        // Erst der Blick voraus zeigt, ob dieser Block der letzte ist.
        let naechste = if laenge == BLOCK { fuelle(quelle, &mut danach)? } else { 0 };
        let letzter = naechste == 0;
        let siegel = chiffre.encrypt(&blocknonce(&vorsatz, nr, letzter), &jetzt[..laenge]).map_err(|_| std::io::Error::other("Verschlüsseln fehlgeschlagen"))?;
        ziel.write_all(&siegel)?;
        if letzter {
            return Ok(());
        }
        std::mem::swap(&mut jetzt, &mut danach);
        laenge = naechste;
        nr = nr.checked_add(1).ok_or_else(|| std::io::Error::other("Die Datei ist zu groß"))?;
    }
}

/// Verschlüsselt Inhalt, der schon im Speicher liegt.
pub fn verschluessle(schluessel: &Schluessel, id: SchluesselId, klartext: &[u8]) -> Vec<u8> {
    let mut aus = Vec::with_capacity(KOPF + klartext.len() + MARKE * (klartext.len() / BLOCK + 1));
    verschluessle_strom(schluessel, id, &mut &klartext[..], &mut aus).expect("Schreiben in den Speicher gelingt immer");
    aus
}

fn kopf_von(kopf: &[u8], pfad: &Path) -> Ergebnis<(Schluessel, [u8; VORSATZ])> {
    let id: SchluesselId = kopf[MAGIE.len()..MAGIE.len() + 8].try_into().expect("Der Kopf ist lang genug");
    let vorsatz: [u8; VORSATZ] = kopf[MAGIE.len() + 8..KOPF].try_into().expect("Der Kopf ist lang genug");
    match leseschluessel(&id) {
        Some(s) => Ok((s, vorsatz)),
        // Ohne jeden Schlüssel ist niemand angemeldet. Sonst passt der Schlüssel nicht.
        None if im_bund(|b| b.schluessel.is_empty()) => Err(Fehler::Gesperrt),
        None => Err(Fehler::NichtEntschluesselbar(pfad.to_path_buf())),
    }
}

/// Entschlüsselt einen Strom, der mit dem Kopf beginnt. `pfad` dient nur
/// den Fehlermeldungen.
pub fn entschluessle_strom(quelle: &mut impl Read, ziel: &mut impl Write, pfad: &Path) -> Ergebnis<()> {
    let kaputt = || Fehler::NichtEntschluesselbar(pfad.to_path_buf());
    let mut kopf = [0u8; KOPF];
    if fuelle(quelle, &mut kopf).map_err(Fehler::datei(pfad))? != KOPF || !hat_kopf(&kopf) {
        return Err(kaputt());
    }
    let (schluessel, vorsatz) = kopf_von(&kopf, pfad)?;
    let chiffre = schluessel.chiffre();
    let mut jetzt = vec![0u8; BLOCK + MARKE];
    let mut danach = vec![0u8; BLOCK + MARKE];
    let mut laenge = fuelle(quelle, &mut jetzt).map_err(Fehler::datei(pfad))?;
    let mut nr: u32 = 0;
    loop {
        let naechste = if laenge == BLOCK + MARKE { fuelle(quelle, &mut danach).map_err(Fehler::datei(pfad))? } else { 0 };
        let letzter = naechste == 0;
        let klar = chiffre.decrypt(&blocknonce(&vorsatz, nr, letzter), &jetzt[..laenge]).map_err(|_| kaputt())?;
        ziel.write_all(&klar).map_err(Fehler::datei(pfad))?;
        if letzter {
            return Ok(());
        }
        std::mem::swap(&mut jetzt, &mut danach);
        laenge = naechste;
        nr = nr.checked_add(1).ok_or_else(kaputt)?;
    }
}

/// Entschlüsselt Inhalt, der schon im Speicher liegt.
pub fn entschluessle(bytes: &[u8], pfad: &Path) -> Ergebnis<Vec<u8>> {
    let mut aus = Vec::with_capacity(bytes.len());
    entschluessle_strom(&mut &bytes[..], &mut aus, pfad)?;
    Ok(aus)
}

/// Größe des Inhalts, wenn die verschlüsselte Datei `roh` Byte lang ist.
pub fn klartextgroesse(roh: u64) -> Option<u64> {
    let rumpf = roh.checked_sub(KOPF as u64)?;
    let je_block = (BLOCK + MARKE) as u64;
    let bloecke = rumpf.div_ceil(je_block).max(1);
    rumpf.checked_sub(bloecke * MARKE as u64)
}

/// Größe des Inhalts einer Datei, gleich ob sie verschlüsselt ist.
pub fn inhaltsgroesse(pfad: &Path) -> Ergebnis<u64> {
    let roh = fs::metadata(pfad).map_err(Fehler::datei(pfad))?.len();
    if datei_ist_verschluesselt(pfad) { klartextgroesse(roh).ok_or_else(|| Fehler::NichtEntschluesselbar(pfad.to_path_buf())) } else { Ok(roh) }
}

/// Liest einen Ausschnitt des Inhalts, gleich ob die Datei verschlüsselt
/// ist. Liefert den Ausschnitt und die Größe des ganzen Inhalts. So lässt
/// sich ein Video ab jeder Stelle abspielen.
pub fn lies_bereich(pfad: &Path, start: u64, laenge: u64) -> Ergebnis<(Vec<u8>, u64)> {
    let kaputt = || Fehler::NichtEntschluesselbar(pfad.to_path_buf());
    let mut datei = fs::File::open(pfad).map_err(Fehler::datei(pfad))?;
    let roh = datei.metadata().map_err(Fehler::datei(pfad))?.len();
    let mut kopf = [0u8; KOPF];
    let verschluesselt = fuelle(&mut datei, &mut kopf).map_err(Fehler::datei(pfad))? == KOPF && hat_kopf(&kopf);

    let gesamt = if verschluesselt { klartextgroesse(roh).ok_or_else(kaputt)? } else { roh };
    let start = start.min(gesamt);
    let ende = start.saturating_add(laenge).min(gesamt);
    let mut aus = Vec::with_capacity((ende - start) as usize);
    if !verschluesselt {
        datei.seek(SeekFrom::Start(start)).map_err(Fehler::datei(pfad))?;
        datei.take(ende - start).read_to_end(&mut aus).map_err(Fehler::datei(pfad))?;
        return Ok((aus, gesamt));
    }
    if ende == start {
        return Ok((aus, gesamt));
    }

    let (schluessel, vorsatz) = kopf_von(&kopf, pfad)?;
    let chiffre = schluessel.chiffre();
    let je_block = (BLOCK + MARKE) as u64;
    let bloecke = (roh - KOPF as u64).div_ceil(je_block).max(1);
    let mut puffer = vec![0u8; BLOCK + MARKE];
    for nr in start / BLOCK as u64..=(ende - 1) / BLOCK as u64 {
        datei.seek(SeekFrom::Start(KOPF as u64 + nr * je_block)).map_err(Fehler::datei(pfad))?;
        let gelesen = fuelle(&mut datei, &mut puffer).map_err(Fehler::datei(pfad))?;
        let nummer = u32::try_from(nr).map_err(|_| kaputt())?;
        let klar = chiffre.decrypt(&blocknonce(&vorsatz, nummer, nr == bloecke - 1), &puffer[..gelesen]).map_err(|_| kaputt())?;
        let anfang = nr * BLOCK as u64;
        let von = start.saturating_sub(anfang) as usize;
        let bis = ((ende - anfang) as usize).min(klar.len());
        aus.extend_from_slice(klar.get(von..bis).ok_or_else(kaputt)?);
    }
    Ok((aus, gesamt))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(laenge: usize) -> Vec<u8> {
        (0..laenge).map(|i| (i * 31 % 251) as u8).collect()
    }

    #[test]
    fn versiegeln_und_oeffnen() {
        let (a, b) = (Schluessel::neu(), Schluessel::neu());
        let siegel = versiegle(&a, b"geheim", b"zweck");
        assert_eq!(entsiegle(&a, &siegel, b"zweck").unwrap(), b"geheim");
        assert!(entsiegle(&b, &siegel, b"zweck").is_none(), "ein fremder Schlüssel öffnet nichts");
        assert!(entsiegle(&a, &siegel, b"anderer zweck").is_none());
        let mut verdorben = siegel.clone();
        *verdorben.last_mut().unwrap() ^= 1;
        assert!(entsiegle(&a, &verdorben, b"zweck").is_none());
        assert!(entsiegle(&a, b"kurz", b"zweck").is_none());
        assert_ne!(versiegle(&a, b"geheim", b"zweck"), siegel, "zweimal versiegelt sieht nie gleich aus");
    }

    #[test]
    fn schluessel_aus_passwort() {
        let a = leite_ab("Kaiser 1252!".as_bytes(), b"salz-salz-salz-1", Kosten::PROBE).unwrap();
        assert_eq!(a, leite_ab("Kaiser 1252!".as_bytes(), b"salz-salz-salz-1", Kosten::PROBE).unwrap());
        assert_ne!(a, leite_ab("Kaiser 1252?".as_bytes(), b"salz-salz-salz-1", Kosten::PROBE).unwrap());
        assert_ne!(a, leite_ab("Kaiser 1252!".as_bytes(), b"salz-salz-salz-2", Kosten::PROBE).unwrap());
        assert_eq!(format!("{a:?}"), "Schluessel(…)", "ein Schlüssel wird nie ausgegeben");
        // Unsinnige Werte aus einer veränderten Datei bringen die App nicht zum Stehen.
        assert!(leite_ab(b"x", b"salz-salz-salz-1", Kosten { speicher_kib: 0, durchlaeufe: 0, faeden: 0 }).is_ok());
    }

    #[test]
    fn dateien_jeder_groesse_kommen_heil_zurueck() {
        let (id, s) = (zufall(), Schluessel::neu());
        merke_schluessel(id, s.clone());
        for laenge in [0, 1, BLOCK - 1, BLOCK, BLOCK + 1, 2 * BLOCK, 3 * BLOCK + 17] {
            let klar = probe(laenge);
            let roh = verschluessle(&s, id, &klar);
            assert!(ist_verschluesselt(&roh));
            assert_eq!(klartextgroesse(roh.len() as u64), Some(laenge as u64), "Länge {laenge}");
            assert_eq!(entschluessle(&roh, Path::new("x")).unwrap(), klar, "Länge {laenge}");
        }
        vergiss_schluessel(id);
    }

    #[test]
    fn veraendern_abschneiden_und_fremde_schluessel_fallen_auf() {
        let (id, s) = (zufall(), Schluessel::neu());
        merke_schluessel(id, s.clone());
        let roh = verschluessle(&s, id, &probe(2 * BLOCK + 5));
        let pfad = Path::new("x");

        let mut verdorben = roh.clone();
        verdorben[KOPF + 100] ^= 1;
        assert!(matches!(entschluessle(&verdorben, pfad), Err(Fehler::NichtEntschluesselbar(_))));
        // Nur der erste Block: Das Ende fehlt.
        assert!(matches!(entschluessle(&roh[..KOPF + BLOCK + MARKE], pfad), Err(Fehler::NichtEntschluesselbar(_))));
        // Zwei Blöcke vertauscht.
        let mut vertauscht = roh.clone();
        let (a, b) = (KOPF, KOPF + BLOCK + MARKE);
        let erster: Vec<u8> = vertauscht[a..b].to_vec();
        vertauscht.copy_within(b..b + BLOCK + MARKE, a);
        vertauscht[b..b + BLOCK + MARKE].copy_from_slice(&erster);
        assert!(entschluessle(&vertauscht, pfad).is_err());

        // Ein anderer Schlüssel ist im Bund, der passende nicht.
        let fremd = verschluessle(&Schluessel::neu(), zufall(), b"fremd");
        assert!(matches!(entschluessle(&fremd, pfad), Err(Fehler::NichtEntschluesselbar(_))));
        vergiss_schluessel(id);
    }

    #[test]
    fn ausschnitte_aus_offenen_und_verschluesselten_dateien() {
        let tmp = tempfile::tempdir().unwrap();
        let (id, s) = (zufall(), Schluessel::neu());
        merke_schluessel(id, s.clone());
        let klar = probe(2 * BLOCK + 1234);
        let (offen, zu) = (tmp.path().join("offen.mp4"), tmp.path().join("zu.mp4"));
        fs::write(&offen, &klar).unwrap();
        fs::write(&zu, verschluessle(&s, id, &klar)).unwrap();
        assert!(!datei_ist_verschluesselt(&offen) && datei_ist_verschluesselt(&zu));
        assert_eq!(inhaltsgroesse(&zu).unwrap(), klar.len() as u64);

        for pfad in [&offen, &zu] {
            for (start, laenge) in [(0, 10), (BLOCK - 5, 10), (BLOCK, BLOCK), (5, 2 * BLOCK), (2 * BLOCK + 1000, 9999), (klar.len(), 5), (0, klar.len())] {
                let (teil, gesamt) = lies_bereich(pfad, start as u64, laenge as u64).unwrap();
                let ende = (start + laenge).min(klar.len());
                assert_eq!(gesamt, klar.len() as u64);
                assert_eq!(teil, &klar[start.min(klar.len())..ende], "{pfad:?} ab {start}, {laenge} lang");
            }
        }
        vergiss_schluessel(id);
    }

    #[test]
    fn der_bund_weiss_wo_verschluesselt_wird() {
        let tmp = tempfile::tempdir().unwrap();
        let wurzel = tmp.path().join("Daten");
        let (id, s) = (zufall(), Schluessel::neu());
        assert!(schreibschluessel(&wurzel.join("Welt/artikel/a.md")).is_none());
        merke_schluessel(id, s);
        assert!(schreibschluessel(&wurzel.join("Welt/artikel/a.md")).is_none(), "ein Schlüssel allein verschlüsselt noch nichts");
        verschluessle_unter(&wurzel, id);
        assert_eq!(schreibschluessel(&wurzel.join("Welt/artikel/a.md")).unwrap().0, id);
        assert!(schreibschluessel(&wurzel.join("hintergruende/bild.png")).is_some());
        for offen in ["einstellungen.toml", "kaiserreich.toml", "schutz.toml", "sitzung.toml", ".app/fenster/x", "einstellungsprofile/platz-1.toml"] {
            assert!(schreibschluessel(&wurzel.join(offen)).is_none(), "{offen} bleibt offen");
        }
        assert!(schreibschluessel(&wurzel.join("Welt/einstellungen.toml")).is_some(), "nur ganz oben ausgenommen");
        assert!(schreibschluessel(&tmp.path().join("Woanders/a.md")).is_none());
        schreibe_offen_unter(&wurzel);
        assert!(schreibschluessel(&wurzel.join("Welt/artikel/a.md")).is_none());
        verschluessle_unter(&wurzel, id);
        vergiss_schluessel(id);
        assert!(schreibschluessel(&wurzel.join("Welt/artikel/a.md")).is_none());
    }
}
