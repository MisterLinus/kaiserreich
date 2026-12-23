//! Updates: nachsehen, ob es eine neuere Version gibt, sie laden, prüfen
//! und die .exe austauschen.
//!
//! Die Versionen liegen als „Releases“ im öffentlichen Repository auf
//! GitHub. Ein Update betrifft nur das Programm, nie die Daten. Der Kern
//! kennt hier keine Internetverbindung: Die Hülle reicht eine [`Quelle`]
//! herein, die Texte und Dateien holt. So lässt sich alles ohne Netz prüfen.
//!
//! Sicherheit: Geladen wird nur von der festen Adresse des Repositorys.
//! GitHub nennt zu jeder Datei eine Prüfsumme (SHA-256). Stimmt sie nach dem
//! Laden nicht, wird die Datei verworfen und nichts ausgetauscht.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::fehler::{Ergebnis, Fehler};

/// Das Repository, in dem die Versionen liegen.
pub const REPOSITORY: &str = "MisterLinus/kaiserreich";
/// Hier steht die neueste Version.
pub const ADRESSE_NEUESTE: &str = "https://api.github.com/repos/MisterLinus/kaiserreich/releases/latest";
/// Nur von hier werden Dateien geladen.
pub const ADRESSE_DATEIEN: &str = "https://github.com/MisterLinus/kaiserreich/releases/download/";
/// Größer wird die .exe nie. Schützt vor einer endlosen Antwort.
pub const GROESSE_MAX: u64 = 400 * 1024 * 1024;
/// GitHub erlaubt im Release-Text 125.000 Zeichen; 0.4.0 hat rund 37.000.
const NOTIZEN_MAX: usize = 100_000;

fn wahr() -> bool {
    true
}

/// Abschnitt `[updates]` der Einstellungen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Updateeinstellung {
    /// Ob die App beim Start selbst nach einer neueren Version sieht.
    #[serde(default = "wahr")]
    pub beim_start: bool,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Updateeinstellung {
    fn default() -> Self {
        Self { beim_start: true, weitere: toml::Table::new() }
    }
}

/// Eine Version der Form 1.2.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64, pub u64, pub u64);

impl Version {
    /// Liest `1.2.3` oder `v1.2.3`. Zusätze wie `-beta` gelten nicht.
    pub fn lies(text: &str) -> Option<Version> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let mut teile = text.split('.');
        let mut zahl = || teile.next().filter(|t| !t.is_empty() && t.len() <= 9 && t.bytes().all(|b| b.is_ascii_digit())).and_then(|t| t.parse().ok());
        let version = Version(zahl()?, zahl()?, zahl()?);
        teile.next().is_none().then_some(version)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// Eine neuere Version, die sich laden lässt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Angebot {
    pub version: String,
    /// Überschrift der Version, wie sie auf GitHub steht.
    pub name: String,
    /// Was sich geändert hat, als einfacher Text.
    pub notizen: String,
    /// Die Seite der Version auf GitHub.
    pub seite: String,
    /// Größe der .exe in Byte.
    pub groesse: u64,
    pub veroeffentlicht: Option<String>,
    #[serde(skip)]
    pub adresse: String,
    #[serde(skip)]
    pub pruefsumme: [u8; 32],
}

#[derive(Deserialize)]
struct Datei {
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

#[derive(Deserialize)]
struct Veroeffentlichung {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Datei>,
}

fn update(grund: impl Into<String>) -> Fehler {
    Fehler::Update { grund: grund.into() }
}

fn aus_hex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 {
        return None;
    }
    let mut bytes = [0u8; 32];
    for (stelle, paar) in text.as_bytes().chunks(2).enumerate() {
        bytes[stelle] = u8::from_str_radix(std::str::from_utf8(paar).ok()?, 16).ok()?;
    }
    Some(bytes)
}

fn ist_programm(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("kaiserreich") && name.ends_with(".exe")
}

/// Liest die Antwort von GitHub. Liefert ein Angebot, wenn dort eine neuere
/// Version als `eigene` mit einer passenden .exe liegt. `vorsatz` ist der
/// Anfang, den die Adresse der Datei haben muss.
pub fn werte_aus(antwort: &str, eigene: &str, vorsatz: &str) -> Ergebnis<Option<Angebot>> {
    let v: Veroeffentlichung = serde_json::from_str(antwort).map_err(|e| update(format!("Die Antwort von GitHub ist nicht lesbar ({e}).")))?;
    if v.draft || v.prerelease {
        return Ok(None);
    }
    let eigene = Version::lies(eigene).ok_or_else(|| update("Die eigene Version ist nicht lesbar."))?;
    // Eine Bezeichnung, die keine Version ist, gilt nicht als Update. Das
    // steht aber da, statt „keine neuere Version“ zu behaupten (0.4.8).
    let Some(neue) = Version::lies(&v.tag_name) else {
        let tag: String = v.tag_name.trim().chars().take(40).collect();
        return Err(update(format!("Die neueste Veröffentlichung auf GitHub heißt „{tag}“, und das ist keine lesbare Version. Richtig wäre zum Beispiel „v{eigene}“. Bitte sag der Spielleitung Bescheid.")));
    };
    if neue <= eigene {
        return Ok(None);
    }
    let datei = v
        .assets
        .iter()
        .find(|d| ist_programm(&d.name))
        .ok_or_else(|| update(format!("Version {neue} ist da, aber ihr fehlt die .exe zum Laden.")))?;
    if !datei.browser_download_url.starts_with(vorsatz) || datei.browser_download_url.contains("..") {
        return Err(update("Die Adresse der neuen Version gehört nicht zum Repository von Kaiserreich."));
    }
    if datei.size == 0 || datei.size > GROESSE_MAX {
        return Err(update("Die Größe der neuen Version ist unglaubwürdig."));
    }
    let pruefsumme = datei
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .and_then(aus_hex)
        .ok_or_else(|| update(format!("Zu Version {neue} fehlt die Prüfsumme. Ohne sie wird nichts geladen.")))?;
    let notizen: String = v.body.unwrap_or_default().replace('\r', "").trim().chars().take(NOTIZEN_MAX).collect();
    Ok(Some(Angebot {
        version: neue.to_string(),
        name: v.name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("Version {neue}")),
        notizen,
        seite: v.html_url,
        groesse: datei.size,
        veroeffentlicht: v.published_at,
        adresse: datei.browser_download_url.clone(),
        pruefsumme,
    }))
}

/// Holt Texte und Dateien aus dem Internet. Die Hülle setzt das um.
pub trait Quelle {
    /// Die Beschreibung der neuesten Version. `None`, wenn es noch keine gibt.
    fn neueste(&self) -> Ergebnis<Option<String>>;
    /// Lädt die Datei an `adresse` nach `ziel`. `weiter` bekommt die Zahl
    /// der bisher geladenen Byte und sagt, ob es weitergehen soll.
    fn lade(&self, adresse: &str, ziel: &mut dyn Write, weiter: &mut dyn FnMut(u64) -> bool) -> Ergebnis<()>;
}

/// Die neueste veröffentlichte Version aus der Antwort von GitHub, ohne
/// Entwürfe und Vorabversionen (Schritt 12b, Pflicht-Update).
pub fn veroeffentlichte_version(antwort: &str) -> Option<String> {
    let v: Veroeffentlichung = serde_json::from_str(antwort).ok()?;
    if v.draft || v.prerelease {
        return None;
    }
    Version::lies(&v.tag_name).map(|v| v.to_string())
}

/// Was Spieler mindestens brauchen: die eigene Version, aber nie mehr als
/// die neueste veröffentlichte, damit Spieler auch nachziehen können.
pub fn mindestversion(eigene: &str, veroeffentlicht: &str) -> Option<String> {
    let (e, v) = (Version::lies(eigene)?, Version::lies(veroeffentlicht)?);
    let k = if (e.0, e.1, e.2) <= (v.0, v.1, v.2) { e } else { v };
    Some(k.to_string())
}

/// Sieht nach, ob es eine neuere Version gibt.
pub fn suche(quelle: &dyn Quelle, eigene: &str, vorsatz: &str) -> Ergebnis<Option<Angebot>> {
    match quelle.neueste()? {
        Some(antwort) => werte_aus(&antwort, eigene, vorsatz),
        None => Ok(None),
    }
}

/// Die Datei, in die eine neue Version geladen wird: neben der .exe.
pub fn ladeplatz(exe: &Path) -> PathBuf {
    anhang(exe, "neu")
}

/// Hier liegt die vorherige .exe, bis die neue einmal gestartet ist.
pub fn altplatz(exe: &Path) -> PathBuf {
    anhang(exe, "alt")
}

fn anhang(exe: &Path, endung: &str) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{endung}"));
    exe.with_file_name(name)
}

/// Schreibt mit und rechnet dabei die Prüfsumme.
struct Pruefer<'a> {
    datei: &'a mut fs::File,
    summe: Sha256,
    bytes: u64,
}

impl Write for Pruefer<'_> {
    fn write(&mut self, daten: &[u8]) -> std::io::Result<usize> {
        self.bytes += daten.len() as u64;
        if self.bytes > GROESSE_MAX {
            return Err(std::io::Error::other("Die Datei ist größer als erlaubt."));
        }
        self.datei.write_all(daten)?;
        self.summe.update(daten);
        Ok(daten.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.datei.flush()
    }
}

/// Lädt die neue .exe neben die jetzige und prüft sie. Erst wenn Größe,
/// Prüfsumme und Dateiart stimmen, bleibt sie liegen. `melde` bekommt
/// geladene und gesamte Byte.
pub fn lade(quelle: &dyn Quelle, angebot: &Angebot, exe: &Path, abbruch: &AtomicBool, melde: &mut dyn FnMut(u64, u64)) -> Ergebnis<PathBuf> {
    let ziel = ladeplatz(exe);
    let mut laden = || -> Ergebnis<()> {
        let mut datei = crate::platte::erstelle(&ziel).map_err(|e| update(format!("Neben der App lässt sich nichts speichern ({e}). Liegt sie in einem geschützten Ordner?")))?;
        let mut pruefer = Pruefer { datei: &mut datei, summe: Sha256::new(), bytes: 0 };
        melde(0, angebot.groesse);
        quelle.lade(&angebot.adresse, &mut pruefer, &mut |fertig| {
            melde(fertig.min(angebot.groesse), angebot.groesse);
            !abbruch.load(Ordering::Relaxed)
        })?;
        if abbruch.load(Ordering::Relaxed) {
            return Err(Fehler::Abgebrochen);
        }
        let (bytes, summe) = (pruefer.bytes, pruefer.summe.finalize());
        datei.sync_all().map_err(Fehler::datei(&ziel))?;
        drop(datei);
        if bytes != angebot.groesse {
            return Err(update("Die geladene Datei ist unvollständig."));
        }
        if summe.as_slice() != angebot.pruefsumme.as_slice() {
            return Err(update("Die Prüfsumme der geladenen Datei stimmt nicht. Sie wurde verworfen."));
        }
        let kopf = fs::read(&ziel).map(|b| b.get(..2).map(<[u8]>::to_vec)).map_err(Fehler::datei(&ziel))?;
        if kopf.as_deref() != Some(b"MZ") {
            return Err(update("Die geladene Datei ist kein Programm für Windows."));
        }
        Ok(())
    };
    match laden() {
        Ok(()) => {
            melde(angebot.groesse, angebot.groesse);
            Ok(ziel)
        }
        Err(fehler) => {
            let _ = crate::platte::remove_file(&ziel);
            Err(if abbruch.load(Ordering::Relaxed) { Fehler::Abgebrochen } else { fehler })
        }
    }
}

/// Tauscht die .exe aus: Die jetzige wird zur Seite gelegt, die neue nimmt
/// ihren Platz ein. Das geht unter Windows auch, während die App läuft.
/// Klappt der zweite Schritt nicht, liegt die jetzige wieder an ihrem Platz.
pub fn tausche(exe: &Path, neu: &Path) -> Ergebnis<()> {
    let alt = altplatz(exe);
    if alt.exists() {
        crate::platte::remove_file(&alt).map_err(|e| update(format!("Die vorherige Version ließ sich nicht wegräumen ({e}).")))?;
    }
    crate::platte::rename(exe, &alt).map_err(|e| update(format!("Die App ließ sich nicht austauschen ({e}).")))?;
    if let Err(e) = crate::platte::rename(neu, exe) {
        let _ = crate::platte::rename(&alt, exe);
        return Err(update(format!("Die neue Version ließ sich nicht einsetzen ({e}). Die bisherige läuft weiter.")));
    }
    Ok(())
}

/// Räumt nach einem Update auf: Die vorherige .exe und ein halb geladener
/// Rest verschwinden. Gibt zurück, ob eine vorherige Version dalag, also
/// gerade ein Update eingespielt wurde.
pub fn raeume_auf(exe: &Path) -> bool {
    let _ = crate::platte::remove_file(ladeplatz(exe));
    let alt = altplatz(exe);
    alt.is_file() && crate::platte::remove_file(&alt).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    const VORSATZ: &str = ADRESSE_DATEIEN;

    fn summe(bytes: &[u8]) -> String {
        Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
    }

    fn antwort(version: &str, inhalt: &[u8]) -> String {
        serde_json::json!({
            "tag_name": version,
            "name": "Winterausgabe",
            "body": "- Neu: Updates\r\n- Behoben: Kleinigkeiten\r\n",
            "html_url": "https://github.com/MisterLinus/kaiserreich/releases/tag/v0.2.0",
            "published_at": "2026-12-20T10:00:00Z",
            "draft": false,
            "prerelease": false,
            "assets": [
                { "name": "Quelltext.zip", "size": 5, "browser_download_url": format!("{VORSATZ}v0.2.0/Quelltext.zip") },
                { "name": "Kaiserreich.exe", "size": inhalt.len(), "browser_download_url": format!("{VORSATZ}v0.2.0/Kaiserreich.exe"), "digest": format!("sha256:{}", summe(inhalt)) }
            ]
        })
        .to_string()
    }

    struct Probe {
        antwort: Option<String>,
        inhalt: Vec<u8>,
        geladen: RefCell<Vec<String>>,
    }

    impl Quelle for Probe {
        fn neueste(&self) -> Ergebnis<Option<String>> {
            Ok(self.antwort.clone())
        }

        fn lade(&self, adresse: &str, ziel: &mut dyn Write, weiter: &mut dyn FnMut(u64) -> bool) -> Ergebnis<()> {
            self.geladen.borrow_mut().push(adresse.to_string());
            let mut fertig = 0;
            for stueck in self.inhalt.chunks(1000) {
                ziel.write_all(stueck).map_err(|e| update(e.to_string()))?;
                fertig += stueck.len() as u64;
                if !weiter(fertig) {
                    return Err(Fehler::Abgebrochen);
                }
            }
            Ok(())
        }
    }

    fn programm() -> Vec<u8> {
        let mut bytes = b"MZ".to_vec();
        bytes.extend((0..5000u32).map(|n| (n % 251) as u8));
        bytes
    }

    #[test]
    fn mindestversion_ist_die_eigene_aber_nie_mehr_als_veroeffentlicht() {
        assert_eq!(mindestversion("0.3.1", "0.3.1").as_deref(), Some("0.3.1"));
        assert_eq!(mindestversion("0.3.1", "0.4.0").as_deref(), Some("0.3.1"), "die eigene, auch wenn es Neueres gibt");
        assert_eq!(mindestversion("0.5.0", "0.4.2").as_deref(), Some("0.4.2"), "nie mehr, als Spieler laden können");
        assert_eq!(mindestversion("0.3.1", "Unsinn"), None);
        let github = |tag: &str, vorab: bool| format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":{vorab},"assets":[]}}"#);
        assert_eq!(veroeffentlichte_version(&github("v0.4.0", false)).as_deref(), Some("0.4.0"));
        assert_eq!(veroeffentlichte_version(&github("v0.5.0", true)), None, "Vorabversionen zählen nicht");
        assert_eq!(veroeffentlichte_version("kaputt"), None);
    }

    #[test]
    fn unlesbare_bezeichnung_wird_gemeldet() {
        let f = werte_aus(&antwort("v.0.4.7", &programm()), "0.4.6", VORSATZ).unwrap_err().to_string();
        assert!(f.contains("„v.0.4.7“") && f.contains("„v0.4.6“"), "{f}");
    }

    #[test]
    fn versionen_lesen_und_vergleichen() {
        assert_eq!(Version::lies("v1.2.3"), Some(Version(1, 2, 3)));
        assert_eq!(Version::lies(" 0.10.0 "), Some(Version(0, 10, 0)));
        for unsinn in ["", "1.2", "1.2.3.4", "1.2.x", "v1.2.3-beta", "1..3", "-1.2.3"] {
            assert_eq!(Version::lies(unsinn), None, "{unsinn}");
        }
        assert!(Version(0, 10, 0) > Version(0, 9, 9), "es wird nach Zahlen verglichen, nicht nach Buchstaben");
        assert!(Version(1, 0, 0) > Version(0, 99, 99));
        assert_eq!(Version(1, 2, 3).to_string(), "1.2.3");
    }

    #[test]
    fn erkennt_eine_neuere_version() {
        let inhalt = programm();
        let angebot = werte_aus(&antwort("v0.2.0", &inhalt), "0.1.0", VORSATZ).unwrap().unwrap();
        assert_eq!(angebot.version, "0.2.0");
        assert_eq!(angebot.name, "Winterausgabe");
        assert_eq!(angebot.notizen, "- Neu: Updates\n- Behoben: Kleinigkeiten");
        assert_eq!(angebot.groesse, inhalt.len() as u64);
        assert!(angebot.adresse.ends_with("/Kaiserreich.exe"));
        let json = serde_json::to_value(&angebot).unwrap();
        assert!(json.get("adresse").is_none() && json.get("pruefsumme").is_none(), "die Oberfläche bekommt keine Adresse zum Laden");
    }

    #[test]
    fn gleiche_aeltere_und_vorab_versionen_sind_kein_update() {
        let inhalt = programm();
        assert_eq!(werte_aus(&antwort("v0.1.0", &inhalt), "0.1.0", VORSATZ).unwrap(), None);
        assert_eq!(werte_aus(&antwort("v0.0.9", &inhalt), "0.1.0", VORSATZ).unwrap(), None);
        let vorab = antwort("v9.0.0", &inhalt).replace("\"prerelease\":false", "\"prerelease\":true");
        assert_eq!(werte_aus(&vorab, "0.1.0", VORSATZ).unwrap(), None);
        assert!(matches!(werte_aus("<html>Wartung</html>", "0.1.0", VORSATZ), Err(Fehler::Update { .. })));
    }

    #[test]
    fn ohne_pruefsumme_oder_von_fremder_adresse_wird_nichts_angeboten() {
        let inhalt = programm();
        let ohne = antwort("v0.2.0", &inhalt).replace("\"digest\"", "\"anders\"");
        assert!(matches!(werte_aus(&ohne, "0.1.0", VORSATZ), Err(Fehler::Update { .. })));
        let fremd = antwort("v0.2.0", &inhalt).replace("MisterLinus/kaiserreich/releases/download", "Jemand/anders/releases/download");
        assert!(matches!(werte_aus(&fremd, "0.1.0", VORSATZ), Err(Fehler::Update { .. })));
        let ohne_exe = antwort("v0.2.0", &inhalt).replace("Kaiserreich.exe", "Kaiserreich.dmg");
        assert!(matches!(werte_aus(&ohne_exe, "0.1.0", VORSATZ), Err(Fehler::Update { .. })));
    }

    #[test]
    fn laedt_prueft_und_tauscht_aus() {
        let tmp = tempfile::tempdir().unwrap();
        let exe = tmp.path().join("kaiserreich.exe");
        fs::write(&exe, b"MZ alte Version").unwrap();
        let inhalt = programm();
        let probe = Probe { antwort: Some(antwort("v0.2.0", &inhalt)), inhalt: inhalt.clone(), geladen: RefCell::new(Vec::new()) };
        let angebot = suche(&probe, "0.1.0", VORSATZ).unwrap().unwrap();

        let mut verlauf = Vec::new();
        let neu = lade(&probe, &angebot, &exe, &AtomicBool::new(false), &mut |f, g| verlauf.push((f, g))).unwrap();
        assert_eq!(neu, tmp.path().join("kaiserreich.exe.neu"));
        assert_eq!(probe.geladen.borrow().as_slice(), [angebot.adresse.clone()]);
        assert_eq!(verlauf.first(), Some(&(0, inhalt.len() as u64)));
        assert_eq!(verlauf.last(), Some(&(inhalt.len() as u64, inhalt.len() as u64)));
        assert_eq!(fs::read(&exe).unwrap(), b"MZ alte Version", "bis zum Austausch bleibt die alte Version");

        tausche(&exe, &neu).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), inhalt);
        assert_eq!(fs::read(altplatz(&exe)).unwrap(), b"MZ alte Version", "die vorherige bleibt als Notlösung liegen");
        assert!(!neu.exists());

        assert!(raeume_auf(&exe), "nach dem ersten Start der neuen Version");
        assert!(!altplatz(&exe).exists());
        assert!(!raeume_auf(&exe), "ein zweites Mal gibt es nichts mehr aufzuräumen");
    }

    #[test]
    fn falsche_pruefsumme_groesse_oder_dateiart_wird_verworfen() {
        let tmp = tempfile::tempdir().unwrap();
        let exe = tmp.path().join("kaiserreich.exe");
        fs::write(&exe, b"MZ alte Version").unwrap();
        let inhalt = programm();
        let angebot = werte_aus(&antwort("v0.2.0", &inhalt), "0.1.0", VORSATZ).unwrap().unwrap();
        let kein = AtomicBool::new(false);

        let mut gefaelscht = inhalt.clone();
        gefaelscht[100] ^= 1;
        let probe = Probe { antwort: None, inhalt: gefaelscht, geladen: RefCell::new(Vec::new()) };
        let fehler = lade(&probe, &angebot, &exe, &kein, &mut |_, _| {}).unwrap_err();
        assert!(fehler.to_string().contains("Prüfsumme"), "{fehler}");
        assert!(!ladeplatz(&exe).exists(), "die falsche Datei bleibt nicht liegen");

        let probe = Probe { antwort: None, inhalt: inhalt[..3000].to_vec(), geladen: RefCell::new(Vec::new()) };
        assert!(lade(&probe, &angebot, &exe, &kein, &mut |_, _| {}).unwrap_err().to_string().contains("unvollständig"));

        let text = b"Dies ist kein Programm".to_vec();
        let angebot = werte_aus(&antwort("v0.2.0", &text), "0.1.0", VORSATZ).unwrap().unwrap();
        let probe = Probe { antwort: None, inhalt: text, geladen: RefCell::new(Vec::new()) };
        assert!(lade(&probe, &angebot, &exe, &kein, &mut |_, _| {}).unwrap_err().to_string().contains("kein Programm"));
        assert_eq!(fs::read(&exe).unwrap(), b"MZ alte Version");
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
    }

    #[test]
    fn abbrechen_hinterlaesst_nichts() {
        let tmp = tempfile::tempdir().unwrap();
        let exe = tmp.path().join("kaiserreich.exe");
        fs::write(&exe, b"MZ alte Version").unwrap();
        let inhalt = programm();
        let angebot = werte_aus(&antwort("v0.2.0", &inhalt), "0.1.0", VORSATZ).unwrap().unwrap();
        let probe = Probe { antwort: None, inhalt, geladen: RefCell::new(Vec::new()) };
        let abbruch = AtomicBool::new(false);
        let ergebnis = lade(&probe, &angebot, &exe, &abbruch, &mut |fertig, _| {
            if fertig >= 2000 {
                abbruch.store(true, Ordering::Relaxed);
            }
        });
        assert!(matches!(ergebnis, Err(Fehler::Abgebrochen)));
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
    }

    #[test]
    fn scheitert_der_austausch_bleibt_die_alte_version() {
        let tmp = tempfile::tempdir().unwrap();
        let exe = tmp.path().join("kaiserreich.exe");
        fs::write(&exe, b"MZ alte Version").unwrap();
        let fehlt = tmp.path().join("gibt-es-nicht.neu");
        assert!(matches!(tausche(&exe, &fehlt), Err(Fehler::Update { .. })));
        assert_eq!(fs::read(&exe).unwrap(), b"MZ alte Version");
        assert!(!altplatz(&exe).exists());
    }

    #[test]
    fn gibt_es_noch_keine_version_ist_das_kein_fehler() {
        let probe = Probe { antwort: None, inhalt: Vec::new(), geladen: RefCell::new(Vec::new()) };
        assert_eq!(suche(&probe, "0.1.0", VORSATZ).unwrap(), None);
    }
}
