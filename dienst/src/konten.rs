//! Die Spielerkonten auf dem Server (Schritt 12b).
//!
//! Der Dienst prüft, wer sich anmeldet, aber er kennt kein Passwort und
//! keinen Schlüssel. Er hält je Konto fest:
//!
//! - was die Spielleitung bestimmt: Name, Gruppen, gesperrt, gelöscht;
//! - den **Prüfwert**: Die App des Spielers leitet aus dem Passwort mit
//!   Argon2 einen Wert ab und schickt nur diesen. Gespeichert ist davon nur
//!   der SHA-256-Fingerabdruck;
//! - die **Akte**: die verschlossenen Fächer des Kontos, wie sie die App
//!   schreibt. Sie öffnen den Kontoschlüssel nur mit dem Passwort, einem
//!   Rückhol-Code oder einem Einladungscode, die der Dienst nie sieht;
//! - für Einladung, Rückhol-Codes und Reset nur Fingerabdrücke von
//!   Beweisen, die die App aus den Codes ableitet;
//! - das **Reset-Fach** für „Passwort vergessen“ per Mail. Es öffnet den
//!   Kontoschlüssel mit einem Geheimnis, das daneben liegt. Damit könnte der
//!   Dienst den Schlüssel lesen; das hat die Spielleitung für den kleinen
//!   Kreis bewusst so gewählt (E-110), damit die Mail sofort kommt;
//! - das Geheimnis der Authenticator-App, damit der Dienst den zweiten
//!   Faktor selbst prüfen kann;
//! - die Geräte mit dem Fingerabdruck ihrer Sitzung.
//!
//! Alles steht in einer Datei `konten.json` im Datenordner des Dienstes
//! und kommt damit in die Rück-Sicherung.

use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;
use subtle::ConstantTimeEq;

pub const DATEI: &str = "konten.json";
/// So lange gilt ein Einladungslink.
pub const EINLADUNG_SEKUNDEN: u64 = 7 * 24 * 60 * 60;
/// So lange gilt der Code aus einer Reset-Mail.
pub const RESET_SEKUNDEN: u64 = 60 * 60;
/// So lange bleibt ein angefangener Rückhol- oder Reset-Vorgang offen.
const VORGANG_SEKUNDEN: u64 = 10 * 60;
/// Höchstens so viele Geräte je Konto; das älteste fällt heraus.
const GERAETE_HOECHSTENS: usize = 20;
const AKTE_HOECHSTENS: usize = 64 * 1024;
const NAME_HOECHSTENS: usize = 40;
/// Der letzte Kontakt eines Geräts wird höchstens so oft gespeichert.
const KONTAKT_SPEICHERN: u64 = 5 * 60;
/// Fünf Versuche sind frei, danach wird gebremst (wie in der App).
pub const FREIE_VERSUCHE: u32 = 5;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn aus_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

/// Der Fingerabdruck eines Beweises, Prüfwerts oder einer Sitzung.
pub fn abdruck(wert: &str) -> String {
    hex(&Sha256::digest(wert.trim().as_bytes()))
}

fn gleich(a: &str, b: &str) -> bool {
    a.len() == b.len() && bool::from(a.as_bytes().ct_eq(b.as_bytes()))
}

pub fn zufall_hex<const N: usize>() -> String {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("Der Zufall des Betriebssystems fehlt");
    hex(&b)
}

/// Der sechsstellige Code der Authenticator-App (RFC 6238, SHA-1).
pub fn totp(geheimnis: &[u8], schritt: u64) -> u32 {
    let mut mac =
        <Hmac<Sha1> as KeyInit>::new_from_slice(geheimnis).expect("HMAC nimmt jede Länge");
    mac.update(&schritt.to_be_bytes());
    let w = mac.finalize().into_bytes();
    let s = (w[w.len() - 1] & 0x0f) as usize;
    (u32::from_be_bytes([w[s], w[s + 1], w[s + 2], w[s + 3]]) & 0x7fff_ffff) % 1_000_000
}

/// Prüft einen Code; die Uhr darf einen Schritt abweichen. Ein Code aus
/// einem schon benutzten Schritt gilt nicht.
fn pruefe_totp(geheimnis: &[u8], eingabe: &str, jetzt: u64, nach: u64) -> Option<u64> {
    if eingabe.len() != 6 || !eingabe.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let zahl: u32 = eingabe.parse().ok()?;
    let mitte = jetzt / 30;
    (mitte.saturating_sub(1)..=mitte + 1)
        .filter(|s| *s > nach)
        .find(|s| bool::from(totp(geheimnis, *s).ct_eq(&zahl)))
}

/// Der Beweis zu einem Code aus der Reset-Mail, wie ihn auch die App bildet.
pub fn resetbeweis(code: &str) -> String {
    hex(&Sha256::digest(
        format!("kaiserreich/reset\0{}", saeubere(code)).as_bytes(),
    ))
}

fn saeubere(eingabe: &str) -> String {
    eingabe
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Warum eine Anfrage abgelehnt wird. Die App zeigt dazu einen Text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Absage {
    /// Name, Passwort oder Code stimmen nicht.
    Falsch,
    /// Die Sitzung gilt nicht (mehr): neu anmelden.
    Sitzung,
    Gesperrt,
    CodeNoetig,
    FalscherCode,
    Abgelaufen,
    Benutzt,
    Warten(u64),
    Veraltet(String),
    Ungueltig(String),
    Fehlt,
}

impl Absage {
    pub fn status(&self) -> u16 {
        match self {
            Absage::Falsch | Absage::Sitzung | Absage::CodeNoetig | Absage::FalscherCode => 401,
            Absage::Gesperrt => 403,
            Absage::Fehlt => 404,
            Absage::Abgelaufen | Absage::Benutzt => 410,
            Absage::Veraltet(_) => 426,
            Absage::Warten(_) => 429,
            Absage::Ungueltig(_) => 400,
        }
    }
    pub fn art(&self) -> &'static str {
        match self {
            Absage::Falsch => "falsch",
            Absage::Sitzung => "sitzung",
            Absage::Gesperrt => "gesperrt",
            Absage::CodeNoetig => "code_noetig",
            Absage::FalscherCode => "falscher_code",
            Absage::Abgelaufen => "abgelaufen",
            Absage::Benutzt => "benutzt",
            Absage::Warten(_) => "warten",
            Absage::Veraltet(_) => "veraltet",
            Absage::Ungueltig(_) => "ungueltig",
            Absage::Fehlt => "fehlt",
        }
    }
    /// Zählt als Fehlversuch für die Bremse.
    pub fn zaehlt(&self) -> bool {
        matches!(self, Absage::Falsch | Absage::FalscherCode)
    }
    pub fn text(&self) -> String {
        match self {
            Absage::Falsch => "Spielername, Passwort oder Code stimmen nicht.".into(),
            Absage::Sitzung => "Bitte melde dich neu an.".into(),
            Absage::Gesperrt => "Dieses Konto ist gesperrt.".into(),
            Absage::CodeNoetig => "Bitte gib den Code deiner Authenticator-App ein.".into(),
            Absage::FalscherCode => "Der Code stimmt nicht.".into(),
            Absage::Abgelaufen => "Der Code ist abgelaufen.".into(),
            Absage::Benutzt => "Dieser Code wurde schon benutzt.".into(),
            Absage::Warten(s) => format!("Zu viele Versuche. Bitte warte {s} Sekunden."),
            Absage::Veraltet(v) => format!("Bitte aktualisiere die App auf {v} oder neuer."),
            Absage::Ungueltig(t) => t.clone(),
            Absage::Fehlt => "Gibt es nicht.".into(),
        }
    }
}

type Ergebnis<T> = Result<T, Absage>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Einladung {
    /// Fingerabdruck des Beweises aus dem Einladungscode.
    pub beweis: String,
    pub ablauf: u64,
    /// Die Akte mit dem Fach, das der Einladungscode öffnet.
    pub akte: String,
    #[serde(default)]
    pub benutzt: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zweifaktor {
    pub geheimnis: String,
    #[serde(default)]
    pub letzter_schritt: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Geraet {
    pub kennung: String,
    pub name: String,
    pub erste: u64,
    pub letzter: u64,
    /// Fingerabdruck der Sitzung.
    pub sitzung: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reset {
    /// Fingerabdruck des Beweises aus dem Code der Mail.
    pub beweis: String,
    pub ablauf: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Konto {
    pub kennung: String,
    pub name: String,
    pub anzeigename: String,
    #[serde(default)]
    pub gruppen: Vec<String>,
    #[serde(default)]
    pub gesperrt: bool,
    #[serde(default)]
    pub geloescht: bool,
    #[serde(default)]
    pub generation: u32,
    #[serde(default)]
    pub email: Option<String>,
    pub pruefsalz: String,
    #[serde(default)]
    pub pruefwert: Option<String>,
    #[serde(default)]
    pub akte: Option<String>,
    #[serde(default)]
    pub einladung: Option<Einladung>,
    #[serde(default)]
    pub zweifaktor: Option<Zweifaktor>,
    #[serde(default)]
    pub rueckhol: Vec<String>,
    #[serde(default)]
    pub geraete: Vec<Geraet>,
    #[serde(default)]
    pub reset: Option<Reset>,
    /// Von der App der Spielleitung: Fach und Geheimnis für den Reset.
    #[serde(default)]
    pub resetfach: Option<String>,
    #[serde(default)]
    pub reset_gesendet: Option<u64>,
    #[serde(default)]
    pub letzte_anmeldung: Option<u64>,
    /// Seit wann das Konto in der Liste der Spielleitung fehlt, ohne dass sie
    /// es gelöscht hat. Es bleibt mit allem, was dazugehört.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fehlt_seit: Option<u64>,
    /// Es fehlte in der Liste einer App, die Gelöschtes nicht nennen kann
    /// (vor 0.4.9). Vielleicht war es gelöscht: Bis eine Liste es wieder
    /// enthält, kommt damit niemand herein.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ruht: bool,
}

impl Konto {
    fn darf_hinein(&self) -> Ergebnis<()> {
        if self.geloescht {
            Err(Absage::Falsch)
        } else if self.gesperrt || self.ruht {
            Err(Absage::Gesperrt)
        } else {
            Ok(())
        }
    }

    fn pruefwert_stimmt(&self, pruefwert: &str) -> bool {
        self.pruefwert
            .as_deref()
            .is_some_and(|p| !pruefwert.trim().is_empty() && gleich(p, &abdruck(pruefwert)))
    }

    /// Prüft den zweiten Faktor, falls eingerichtet: Code der
    /// Authenticator-App oder Beweis eines Rückhol-Codes.
    fn pruefe_zweiten(
        &mut self,
        code: Option<&str>,
        rueckhol: Option<&str>,
        jetzt: u64,
    ) -> Ergebnis<()> {
        let Some(z) = self.zweifaktor.as_mut() else {
            return Ok(());
        };
        if let Some(beweis) = rueckhol.filter(|b| !b.trim().is_empty()) {
            let a = abdruck(beweis);
            let stelle = self
                .rueckhol
                .iter()
                .position(|r| gleich(r, &a))
                .ok_or(Absage::FalscherCode)?;
            self.rueckhol.remove(stelle);
            return Ok(());
        }
        let code = saeubere(code.unwrap_or_default());
        if code.is_empty() {
            return Err(Absage::CodeNoetig);
        }
        let geheimnis = aus_hex(&z.geheimnis).unwrap_or_default();
        let schritt =
            pruefe_totp(&geheimnis, &code, jetzt, z.letzter_schritt).ok_or(Absage::FalscherCode)?;
        z.letzter_schritt = schritt;
        Ok(())
    }

    fn neues_geraet(&mut self, name: &str, jetzt: u64) -> (String, String) {
        let sitzung = zufall_hex::<32>();
        let kennung = zufall_hex::<8>();
        let name = kuerze(name);
        self.geraete.push(Geraet {
            kennung: kennung.clone(),
            name: if name.is_empty() {
                "Gerät".into()
            } else {
                name
            },
            erste: jetzt,
            letzter: jetzt,
            sitzung: abdruck(&sitzung),
        });
        if self.geraete.len() > GERAETE_HOECHSTENS {
            self.geraete.sort_by_key(|g| std::cmp::Reverse(g.letzter));
            self.geraete.truncate(GERAETE_HOECHSTENS);
        }
        self.letzte_anmeldung = Some(jetzt);
        (sitzung, kennung)
    }

    fn info(&self) -> Kontoinfo {
        Kontoinfo {
            kennung: self.kennung.clone(),
            name: self.name.clone(),
            anzeigename: self.anzeigename.clone(),
            gruppen: self.gruppen.clone(),
            email: self.email.clone(),
            zweifaktor: self.zweifaktor.is_some(),
            rueckhol_codes: self.rueckhol.len(),
        }
    }

    fn status(&self, jetzt: u64) -> &'static str {
        if self.ruht {
            "ruht"
        } else if self.gesperrt {
            "gesperrt"
        } else if self.pruefwert.is_some() {
            "aktiv"
        } else if self
            .einladung
            .as_ref()
            .is_some_and(|e| !e.benutzt && e.ablauf > jetzt)
        {
            "wartet"
        } else {
            "abgelaufen"
        }
    }
}

fn kuerze(text: &str) -> String {
    text.trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(NAME_HOECHSTENS)
        .collect()
}

fn pruefe_akte(akte: &str) -> Ergebnis<()> {
    if akte.trim().is_empty() || akte.len() > AKTE_HOECHSTENS {
        return Err(Absage::Ungueltig(
            "Die Kontoakte fehlt oder ist zu groß.".into(),
        ));
    }
    Ok(())
}

fn pruefe_pruefwert(p: &str) -> Ergebnis<()> {
    // 32 Byte aus Argon2, als Hex.
    if aus_hex(p.trim()).is_some_and(|b| b.len() == 32) {
        Ok(())
    } else {
        Err(Absage::Ungueltig("Der Prüfwert ist ungültig.".into()))
    }
}

/// Was ein Spieler über sein Konto erfährt.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Kontoinfo {
    pub kennung: String,
    pub name: String,
    pub anzeigename: String,
    pub gruppen: Vec<String>,
    pub email: Option<String>,
    pub zweifaktor: bool,
    pub rueckhol_codes: usize,
}

/// Eine gelungene Anmeldung.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sitzungsbrief {
    pub sitzung: String,
    pub geraet: String,
    pub konto: Kontoinfo,
    pub akte: String,
}

/// Ein Gerät, wie es der Spieler und die Spielleitung sehen.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Geraeteansicht {
    pub kennung: String,
    pub name: String,
    pub erste: u64,
    pub letzter: u64,
    #[serde(default)]
    pub dieses: bool,
}

/// Ein Konto, wie es die App der Spielleitung schickt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Abgleichskonto {
    pub kennung: String,
    pub name: String,
    pub anzeigename: String,
    #[serde(default)]
    pub gruppen: Vec<String>,
    #[serde(default)]
    pub gesperrt: bool,
    #[serde(default)]
    pub geloescht: bool,
    #[serde(default)]
    pub generation: u32,
    #[serde(default)]
    pub einladung: Option<Einladung>,
    #[serde(default)]
    pub resetfach: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Abgleich {
    pub konten: Vec<Abgleichskonto>,
    /// Die Konten, die die Spielleitung endgültig gelöscht hat (0.4.9). Nur
    /// sie löscht der Dienst. Apps davor schicken das Feld nicht.
    #[serde(default)]
    pub geloeschte: Option<Vec<String>>,
    /// Falsch: Spieler müssen nicht nachziehen.
    #[serde(default)]
    pub pflicht: bool,
    /// Die Version, die Spieler mindestens brauchen. Fehlt sie bei
    /// eingeschalteter Pflicht, bleibt die bisherige.
    #[serde(default)]
    pub mindestversion: Option<String>,
}

/// Ein Konto, wie es die Spielleitung in ihrer Übersicht sieht.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Kontostand {
    pub kennung: String,
    pub status: String,
    pub zweifaktor: bool,
    pub email: bool,
    pub letzte_anmeldung: Option<u64>,
    pub einladung_bis: Option<u64>,
    pub geraete: Vec<Geraeteansicht>,
    /// Ob „Passwort vergessen“ per Mail für dieses Konto bereitsteht.
    pub resetfach: bool,
    /// Name und seit wann es in der Liste der Spielleitung fehlt (0.4.9).
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub anzeigename: String,
    #[serde(default)]
    pub fehlt_seit: Option<u64>,
}

/// Eine Reset-Mail, die der Dienst verschicken soll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resetmail {
    pub an: String,
    pub name: String,
    pub anzeigename: String,
    pub code: String,
}

/// Was im Gedächtnis bleibt, nicht auf der Platte: offene Vorgänge.
#[derive(Debug, Default)]
pub struct Vorgaenge {
    /// Fingerabdruck → (Konto, was, Ablauf).
    offen: HashMap<String, (String, &'static str, u64)>,
}

impl Vorgaenge {
    fn neu(&mut self, konto: &str, was: &'static str, jetzt: u64) -> String {
        self.offen.retain(|_, (_, _, ablauf)| *ablauf > jetzt);
        let schein = zufall_hex::<32>();
        self.offen.insert(
            abdruck(&schein),
            (konto.into(), was, jetzt + VORGANG_SEKUNDEN),
        );
        schein
    }
    fn nimm(&mut self, schein: &str, was: &'static str, jetzt: u64) -> Ergebnis<String> {
        match self.offen.remove(&abdruck(schein)) {
            Some((konto, w, ablauf)) if w == was && ablauf > jetzt => Ok(konto),
            _ => Err(Absage::Abgelaufen),
        }
    }
}

/// Alle Konten, wie sie in `konten.json` stehen.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Kontenbuch {
    #[serde(default)]
    pub konten: Vec<Konto>,
    #[serde(default)]
    pub mindestversion: Option<String>,
    /// Daraus entstehen gleichbleibende Salze für unbekannte Namen, damit
    /// niemand am Salz erkennt, welche Namen es gibt.
    #[serde(default)]
    geheimnis: String,
}

/// Vergleicht Versionen wie „0.4.0“. Unlesbares gilt als alt.
pub fn ist_aelter(version: &str, mindest: &str) -> bool {
    fn teile(v: &str) -> Option<(u64, u64, u64)> {
        let mut it = v.trim().trim_start_matches('v').split('.');
        let a = it.next()?.parse().ok()?;
        let b = it.next()?.parse().ok()?;
        let c = it.next()?.split(['-', '+']).next()?.parse().ok()?;
        Some((a, b, c))
    }
    match (teile(version), teile(mindest)) {
        (Some(v), Some(m)) => v < m,
        (None, Some(_)) => true,
        _ => false,
    }
}

impl Kontenbuch {
    pub fn lies(daten: &Path) -> std::io::Result<Self> {
        match std::fs::read(daten.join(DATEI)) {
            Ok(b) => serde_json::from_slice(&b).map_err(std::io::Error::other),
            Err(f) if f.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(f) => Err(f),
        }
    }

    pub fn speichere(&self, daten: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(daten)?;
        let tmp = daten.join(".konten.json.neu");
        std::fs::write(
            &tmp,
            serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?,
        )?;
        std::fs::rename(tmp, daten.join(DATEI))
    }

    fn nach_name(&mut self, name: &str) -> Option<&mut Konto> {
        let name = name.trim().to_lowercase();
        // Fehlt ein Konto in der Liste, kann sein Name neu vergeben sein:
        // Dann gilt das Konto, das die Spielleitung kennt.
        self.konten
            .iter_mut()
            .filter(|k| !k.geloescht && k.name.to_lowercase() == name)
            .min_by_key(|k| k.fehlt_seit.is_some())
    }

    fn nach_kennung(&mut self, kennung: &str) -> Ergebnis<&mut Konto> {
        self.konten
            .iter_mut()
            .find(|k| k.kennung == kennung)
            .ok_or(Absage::Fehlt)
    }

    /// Prüft die Version einer Spieler-App.
    pub fn pruefe_version(&self, version: &str) -> Ergebnis<()> {
        match &self.mindestversion {
            Some(m) if ist_aelter(version, m) => Err(Absage::Veraltet(m.clone())),
            _ => Ok(()),
        }
    }

    // ---------- Spielleitung ----------

    /// Übernimmt die Konten der Spielleitung. Gelöscht wird nur, was sie
    /// ausdrücklich als gelöscht nennt. Ein Konto, das bloß fehlt, etwa weil
    /// ein Gerät noch nicht auf dem Stand ist, bleibt vermerkt stehen und ist
    /// mit der nächsten Liste, die es enthält, wieder wie vorher.
    pub fn gleiche_ab(&mut self, abgleich: Abgleich, jetzt: u64) -> Ergebnis<()> {
        for a in &abgleich.konten {
            if a.kennung.trim().is_empty() || kuerze(&a.name).is_empty() {
                return Err(Absage::Ungueltig(
                    "Ein Konto ohne Kennung oder Namen.".into(),
                ));
            }
            if let Some(e) = &a.einladung {
                pruefe_akte(&e.akte)?;
            }
        }
        for a in abgleich.konten.iter().cloned() {
            let neu = Konto {
                kennung: a.kennung.clone(),
                name: kuerze(&a.name),
                anzeigename: kuerze(&a.anzeigename),
                gruppen: a.gruppen.clone(),
                gesperrt: a.gesperrt,
                geloescht: a.geloescht,
                generation: a.generation,
                email: None,
                pruefsalz: zufall_hex::<16>(),
                pruefwert: None,
                akte: None,
                einladung: None,
                zweifaktor: None,
                rueckhol: Vec::new(),
                geraete: Vec::new(),
                reset: None,
                resetfach: None,
                reset_gesendet: None,
                letzte_anmeldung: None,
                fehlt_seit: None,
                ruht: false,
            };
            let k = match self.konten.iter().position(|k| k.kennung == a.kennung) {
                Some(i) => &mut self.konten[i],
                None => {
                    self.konten.push(neu);
                    self.konten.last_mut().expect("gerade angelegt")
                }
            };
            if a.generation > k.generation {
                // Zwangs-Reset der Spielleitung: Alles Geheime fällt weg,
                // jedes Gerät ist abgemeldet.
                k.pruefwert = None;
                k.akte = None;
                k.zweifaktor = None;
                k.rueckhol.clear();
                k.geraete.clear();
                k.reset = None;
                k.resetfach = None;
                k.einladung = None;
            }
            k.name = kuerze(&a.name);
            k.anzeigename = kuerze(&a.anzeigename);
            k.gruppen = a.gruppen;
            k.gesperrt = a.gesperrt;
            k.geloescht = a.geloescht;
            k.generation = a.generation.max(k.generation);
            (k.fehlt_seit, k.ruht) = (None, false);
            if let Some(f) = a
                .resetfach
                .filter(|f| !f.trim().is_empty() && f.len() <= AKTE_HOECHSTENS)
            {
                k.resetfach = Some(f);
            }
            if let Some(e) = a.einladung {
                let gleich_wie_bisher = k.einladung.as_ref().is_some_and(|x| x.beweis == e.beweis);
                if !gleich_wie_bisher {
                    k.einladung = Some(Einladung {
                        benutzt: false,
                        ..e
                    });
                }
            }
        }
        // Was nicht in der Liste steht: weg, wenn es ausdrücklich gelöscht
        // wurde, sonst nur vermerkt. Steht ein Konto in beidem, bleibt es.
        let da: std::collections::HashSet<&str> = abgleich.konten.iter().map(|a| a.kennung.as_str()).collect();
        let nennt_geloeschte = abgleich.geloeschte.is_some();
        let geloeschte = abgleich.geloeschte.unwrap_or_default();
        self.konten.retain_mut(|k| {
            if da.contains(k.kennung.as_str()) {
                return true;
            }
            if geloeschte.contains(&k.kennung) {
                return false;
            }
            k.fehlt_seit.get_or_insert(jetzt);
            k.ruht |= !nennt_geloeschte;
            true
        });
        if !abgleich.pflicht {
            self.mindestversion = None;
        } else if let Some(v) = abgleich.mindestversion {
            self.mindestversion = Some(v);
        }
        Ok(())
    }

    pub fn kontenstand(&self, jetzt: u64) -> Vec<Kontostand> {
        self.konten
            .iter()
            .map(|k| Kontostand {
                kennung: k.kennung.clone(),
                status: k.status(jetzt).into(),
                zweifaktor: k.zweifaktor.is_some(),
                email: k.email.is_some(),
                letzte_anmeldung: k.letzte_anmeldung,
                einladung_bis: k
                    .einladung
                    .as_ref()
                    .filter(|e| !e.benutzt && k.pruefwert.is_none())
                    .map(|e| e.ablauf),
                geraete: geraeteansicht(k, None),
                resetfach: k.resetfach.is_some(),
                name: k.name.clone(),
                anzeigename: k.anzeigename.clone(),
                fehlt_seit: k.fehlt_seit,
            })
            .collect()
    }

    // ---------- Einladung ----------

    fn nach_einladung(&mut self, beweis: &str) -> Ergebnis<&mut Konto> {
        let a = abdruck(beweis);
        self.konten
            .iter_mut()
            .find(|k| !k.geloescht && k.einladung.as_ref().is_some_and(|e| gleich(&e.beweis, &a)))
            .ok_or(Absage::Falsch)
    }

    /// Öffnet eine Einladung: Wem sie gehört und die Akte dazu.
    pub fn oeffne_einladung(&mut self, beweis: &str, jetzt: u64) -> Ergebnis<serde_json::Value> {
        let k = self.nach_einladung(beweis)?;
        k.darf_hinein()?;
        let e = k.einladung.as_ref().expect("gefunden");
        if e.benutzt {
            return Err(Absage::Benutzt);
        }
        if e.ablauf <= jetzt {
            return Err(Absage::Abgelaufen);
        }
        Ok(serde_json::json!({
            "kennung": k.kennung,
            "name": k.name,
            "anzeigename": k.anzeigename,
            "akte": e.akte,
            "pruefsalz": k.pruefsalz,
        }))
    }

    /// Nimmt eine Einladung an: Ab jetzt gelten das eigene Passwort und
    /// die neue Akte. Der Link gilt danach nicht mehr.
    pub fn nimm_einladung_an(
        &mut self,
        beweis: &str,
        akte: &str,
        pruefwert: &str,
        geraet: &str,
        jetzt: u64,
    ) -> Ergebnis<Sitzungsbrief> {
        pruefe_akte(akte)?;
        pruefe_pruefwert(pruefwert)?;
        self.oeffne_einladung(beweis, jetzt)?;
        let k = self.nach_einladung(beweis)?;
        if let Some(e) = k.einladung.as_mut() {
            e.benutzt = true;
            e.akte.clear();
        }
        k.pruefwert = Some(abdruck(pruefwert));
        k.akte = Some(akte.to_string());
        // Eine Einladung ist ein Neuanfang: Was vorher galt, gilt nicht mehr.
        k.zweifaktor = None;
        k.rueckhol.clear();
        k.geraete.clear();
        k.reset = None;
        let (sitzung, geraet) = k.neues_geraet(geraet, jetzt);
        Ok(Sitzungsbrief {
            sitzung,
            geraet,
            konto: k.info(),
            akte: akte.to_string(),
        })
    }

    // ---------- Anmelden ----------

    fn geheimnis(&mut self) -> Vec<u8> {
        if aus_hex(&self.geheimnis).is_none_or(|b| b.len() != 32) {
            self.geheimnis = zufall_hex::<32>();
        }
        aus_hex(&self.geheimnis).expect("eben geprüft")
    }

    /// Das Salz für den Prüfwert. Unbekannte Namen bekommen ein Salz, das
    /// gleich bleibt und wie ein echtes aussieht.
    pub fn salz(&mut self, name: &str) -> String {
        if let Some(k) = self.nach_name(name) {
            return k.pruefsalz.clone();
        }
        let mut h = Sha256::new();
        h.update(self.geheimnis());
        h.update(name.trim().to_lowercase().as_bytes());
        hex(&h.finalize()[..16])
    }

    pub fn melde_an(
        &mut self,
        name: &str,
        pruefwert: &str,
        code: Option<&str>,
        rueckhol: Option<&str>,
        geraet: &str,
        jetzt: u64,
    ) -> Ergebnis<Sitzungsbrief> {
        let k = self.nach_name(name).ok_or(Absage::Falsch)?;
        if !k.pruefwert_stimmt(pruefwert) {
            return Err(Absage::Falsch);
        }
        k.darf_hinein()?;
        k.pruefe_zweiten(code, rueckhol, jetzt)?;
        let akte = k.akte.clone().ok_or(Absage::Falsch)?;
        let (sitzung, geraet) = k.neues_geraet(geraet, jetzt);
        Ok(Sitzungsbrief {
            sitzung,
            geraet,
            konto: k.info(),
            akte,
        })
    }

    // ---------- Passwort vergessen ----------

    /// Rückhol-Code: Prüft ihn (und den zweiten Faktor) und gibt die Akte
    /// heraus, damit die App damit das Fach öffnet.
    pub fn beginne_rueckholung(
        &mut self,
        vorgaenge: &mut Vorgaenge,
        name: &str,
        beweis: &str,
        code: Option<&str>,
        jetzt: u64,
    ) -> Ergebnis<serde_json::Value> {
        let k = self.nach_name(name).ok_or(Absage::Falsch)?;
        let a = abdruck(beweis);
        if beweis.trim().is_empty() || !k.rueckhol.iter().any(|r| gleich(r, &a)) {
            return Err(Absage::Falsch);
        }
        k.darf_hinein()?;
        if k.zweifaktor.is_some() {
            k.pruefe_zweiten(code, None, jetzt)?;
        }
        let akte = k.akte.clone().ok_or(Absage::Falsch)?;
        let kennung = k.kennung.clone();
        let salz = k.pruefsalz.clone();
        let schein = vorgaenge.neu(&format!("{kennung}\n{a}"), "rueckhol", jetzt);
        Ok(serde_json::json!({ "vorgang": schein, "akte": akte, "pruefsalz": salz }))
    }

    /// Schließt ab: Neues Passwort, der Rückhol-Code ist verbraucht, alle
    /// Geräte sind abgemeldet. Das Gerät dieser Anfrage meldet sich neu an.
    pub fn schliesse_rueckholung(
        &mut self,
        vorgaenge: &mut Vorgaenge,
        schein: &str,
        akte: &str,
        pruefwert: &str,
        geraet: &str,
        jetzt: u64,
    ) -> Ergebnis<Sitzungsbrief> {
        pruefe_akte(akte)?;
        pruefe_pruefwert(pruefwert)?;
        let wert = vorgaenge.nimm(schein, "rueckhol", jetzt)?;
        let (kennung, a) = wert.split_once('\n').ok_or(Absage::Abgelaufen)?;
        let k = self.nach_kennung(kennung)?;
        k.darf_hinein()?;
        let stelle = k
            .rueckhol
            .iter()
            .position(|r| gleich(r, a))
            .ok_or(Absage::Benutzt)?;
        k.rueckhol.remove(stelle);
        Ok(neu_verschlossen(k, akte, pruefwert, geraet, jetzt))
    }

    /// Reset per Mail anfordern: Liefert die Mail, die rausgehen soll. Die
    /// Antwort an den Spieler verrät nie, ob es den Namen oder eine Adresse
    /// gibt. Höchstens eine Mail je Konto in zehn Minuten.
    pub fn fordere_reset_an(&mut self, name: &str, jetzt: u64) -> Option<Resetmail> {
        let k = self.nach_name(name)?;
        if k.gesperrt
            || k.ruht
            || k.resetfach.is_none()
            || k.akte.is_none()
            || k.reset_gesendet.is_some_and(|t| t + 10 * 60 > jetzt)
        {
            return None;
        }
        let an = k.email.clone()?;
        // 16 Zeichen wie die anderen Codes der App, ohne Verwechselbares.
        const ZEICHEN: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        let mut b = [0u8; 16];
        getrandom::fill(&mut b).expect("Der Zufall des Betriebssystems fehlt");
        let code: String = b
            .iter()
            .map(|x| ZEICHEN[(x & 31) as usize] as char)
            .collect();
        k.reset = Some(Reset {
            beweis: abdruck(&resetbeweis(&code)),
            ablauf: jetzt + RESET_SEKUNDEN,
        });
        k.reset_gesendet = Some(jetzt);
        Some(Resetmail {
            an,
            name: k.name.clone(),
            anzeigename: k.anzeigename.clone(),
            code: code
                .as_bytes()
                .chunks(4)
                .map(|c| String::from_utf8_lossy(c).into_owned())
                .collect::<Vec<_>>()
                .join("-"),
        })
    }

    pub fn beginne_reset(
        &mut self,
        vorgaenge: &mut Vorgaenge,
        name: &str,
        beweis: &str,
        code: Option<&str>,
        jetzt: u64,
    ) -> Ergebnis<serde_json::Value> {
        let k = self.nach_name(name).ok_or(Absage::Falsch)?;
        let a = abdruck(beweis);
        let r = k.reset.clone().ok_or(Absage::Falsch)?;
        if beweis.trim().is_empty() || !gleich(&r.beweis, &a) {
            return Err(Absage::Falsch);
        }
        if r.ablauf <= jetzt {
            k.reset = None;
            return Err(Absage::Abgelaufen);
        }
        k.darf_hinein()?;
        k.pruefe_zweiten(code, None, jetzt)?;
        let akte = k.akte.clone().ok_or(Absage::Falsch)?;
        let fach = k.resetfach.clone().ok_or(Absage::Falsch)?;
        let (kennung, salz) = (k.kennung.clone(), k.pruefsalz.clone());
        let schein = vorgaenge.neu(&format!("{kennung}\n{a}"), "reset", jetzt);
        Ok(serde_json::json!({ "vorgang": schein, "akte": akte, "fach": fach, "pruefsalz": salz }))
    }

    pub fn schliesse_reset(
        &mut self,
        vorgaenge: &mut Vorgaenge,
        schein: &str,
        akte: &str,
        pruefwert: &str,
        geraet: &str,
        jetzt: u64,
    ) -> Ergebnis<Sitzungsbrief> {
        pruefe_akte(akte)?;
        pruefe_pruefwert(pruefwert)?;
        let wert = vorgaenge.nimm(schein, "reset", jetzt)?;
        let (kennung, a) = wert.split_once('\n').ok_or(Absage::Abgelaufen)?;
        let k = self.nach_kennung(kennung)?;
        k.darf_hinein()?;
        if !k.reset.as_ref().is_some_and(|r| gleich(&r.beweis, a)) {
            return Err(Absage::Benutzt);
        }
        k.reset = None;
        Ok(neu_verschlossen(k, akte, pruefwert, geraet, jetzt))
    }

    // ---------- Mit Sitzung ----------

    /// Findet das Konto einer Sitzung. Gesperrt kommt niemand weiter, auch
    /// nicht in einer laufenden Sitzung.
    pub fn sitzung(&mut self, sitzung: &str, jetzt: u64) -> Ergebnis<(usize, usize, bool)> {
        if sitzung.trim().is_empty() {
            return Err(Absage::Sitzung);
        }
        let a = abdruck(sitzung);
        for (i, k) in self.konten.iter_mut().enumerate() {
            if let Some(j) = k.geraete.iter().position(|g| gleich(&g.sitzung, &a)) {
                if k.geloescht {
                    return Err(Absage::Sitzung);
                }
                if k.gesperrt || k.ruht {
                    return Err(Absage::Gesperrt);
                }
                let g = &mut k.geraete[j];
                let speichern = jetzt >= g.letzter + KONTAKT_SPEICHERN;
                g.letzter = jetzt;
                return Ok((i, j, speichern));
            }
        }
        Err(Absage::Sitzung)
    }

    pub fn ich(&self, i: usize) -> Kontoinfo {
        self.konten[i].info()
    }

    pub fn akte_von(&self, i: usize) -> Option<String> {
        self.konten[i].akte.clone()
    }

    pub fn geraete(&self, i: usize, j: usize) -> Vec<Geraeteansicht> {
        let k = &self.konten[i];
        geraeteansicht(k, Some(&k.geraete[j].kennung))
    }

    pub fn benenne_geraet(&mut self, i: usize, kennung: &str, name: &str) -> Ergebnis<()> {
        let name = kuerze(name);
        if name.is_empty() {
            return Err(Absage::Ungueltig("Bitte gib einen Namen ein.".into()));
        }
        let g = self.konten[i]
            .geraete
            .iter_mut()
            .find(|g| g.kennung == kennung)
            .ok_or(Absage::Fehlt)?;
        g.name = name;
        Ok(())
    }

    /// Meldet ein Gerät ab, oder ohne Kennung alle anderen.
    pub fn melde_geraet_ab(&mut self, i: usize, j: usize, kennung: Option<&str>) -> Ergebnis<()> {
        let k = &mut self.konten[i];
        let eigenes = k.geraete[j].kennung.clone();
        match kennung {
            Some(x) => {
                let vorher = k.geraete.len();
                k.geraete.retain(|g| g.kennung != x);
                if k.geraete.len() == vorher {
                    return Err(Absage::Fehlt);
                }
            }
            None => k.geraete.retain(|g| g.kennung == eigenes),
        }
        Ok(())
    }

    pub fn aendere_passwort(&mut self, i: usize, alt: &str, neu: &str, akte: &str) -> Ergebnis<()> {
        pruefe_akte(akte)?;
        pruefe_pruefwert(neu)?;
        let k = &mut self.konten[i];
        if !k.pruefwert_stimmt(alt) {
            return Err(Absage::Falsch);
        }
        k.pruefwert = Some(abdruck(neu));
        k.akte = Some(akte.to_string());
        Ok(())
    }

    /// Schaltet den zweiten Faktor ein. Die Akte enthält die Fächer der
    /// Rückhol-Codes; hier stehen nur die Fingerabdrücke ihrer Beweise.
    pub fn richte_zweifaktor_ein(
        &mut self,
        i: usize,
        geheimnis: &str,
        code: &str,
        rueckhol: &[String],
        akte: &str,
        jetzt: u64,
    ) -> Ergebnis<()> {
        pruefe_akte(akte)?;
        let g = aus_hex(geheimnis.trim())
            .filter(|b| b.len() >= 10)
            .ok_or(Absage::Ungueltig("Das Geheimnis ist ungültig.".into()))?;
        let schritt = pruefe_totp(&g, &saeubere(code), jetzt, 0).ok_or(Absage::FalscherCode)?;
        if rueckhol.is_empty() || rueckhol.iter().any(|r| r.trim().is_empty()) {
            return Err(Absage::Ungueltig("Die Rückhol-Codes fehlen.".into()));
        }
        let k = &mut self.konten[i];
        k.zweifaktor = Some(Zweifaktor {
            geheimnis: hex(&g),
            letzter_schritt: schritt,
        });
        k.rueckhol = rueckhol.iter().map(|r| abdruck(r)).collect();
        k.akte = Some(akte.to_string());
        Ok(())
    }

    pub fn entferne_zweifaktor(&mut self, i: usize, pruefwert: &str, akte: &str) -> Ergebnis<()> {
        pruefe_akte(akte)?;
        let k = &mut self.konten[i];
        if !k.pruefwert_stimmt(pruefwert) {
            return Err(Absage::Falsch);
        }
        k.zweifaktor = None;
        k.rueckhol.clear();
        k.akte = Some(akte.to_string());
        Ok(())
    }

    pub fn setze_email(&mut self, i: usize, email: &str) -> Ergebnis<()> {
        let e = email.trim();
        let k = &mut self.konten[i];
        if e.is_empty() {
            k.email = None;
            return Ok(());
        }
        let gut = e.len() <= 200
            && !e.chars().any(char::is_whitespace)
            && e.split_once('@').is_some_and(|(vor, nach)| {
                !vor.is_empty()
                    && nach.contains('.')
                    && !nach.starts_with('.')
                    && !nach.ends_with('.')
                    && !nach.contains('@')
            });
        if !gut {
            return Err(Absage::Ungueltig(
                "Diese E-Mail-Adresse sieht nicht gültig aus.".into(),
            ));
        }
        k.email = Some(e.to_string());
        Ok(())
    }
}

fn neu_verschlossen(
    k: &mut Konto,
    akte: &str,
    pruefwert: &str,
    geraet: &str,
    jetzt: u64,
) -> Sitzungsbrief {
    k.pruefwert = Some(abdruck(pruefwert));
    k.akte = Some(akte.to_string());
    k.geraete.clear();
    let (sitzung, geraet) = k.neues_geraet(geraet, jetzt);
    Sitzungsbrief {
        sitzung,
        geraet,
        konto: k.info(),
        akte: akte.to_string(),
    }
}

fn geraeteansicht(k: &Konto, dieses: Option<&str>) -> Vec<Geraeteansicht> {
    let mut v: Vec<Geraeteansicht> = k
        .geraete
        .iter()
        .map(|g| Geraeteansicht {
            kennung: g.kennung.clone(),
            name: g.name.clone(),
            erste: g.erste,
            letzter: g.letzter,
            dieses: dieses == Some(g.kennung.as_str()),
        })
        .collect();
    v.sort_by_key(|g| std::cmp::Reverse(g.letzter));
    v
}

/// Die Bremse: je Spielername und je Anschluss. Fünf Versuche sind frei,
/// dann 30 Sekunden, jeweils doppelt so lang, höchstens eine Viertelstunde.
#[derive(Debug, Default)]
pub struct Bremse {
    zaehler: HashMap<String, (u32, u64)>,
}

impl Bremse {
    fn warten(n: u32) -> u64 {
        if n < FREIE_VERSUCHE {
            0
        } else {
            (30u64 << (n - FREIE_VERSUCHE).min(5)).min(900)
        }
    }

    pub fn pruefe(&self, schluessel: &[String], jetzt: u64) -> Result<(), Absage> {
        let mut rest = 0;
        for s in schluessel {
            if let Some((n, zuletzt)) = self.zaehler.get(s) {
                let w = Self::warten(*n);
                if jetzt < zuletzt + w {
                    rest = rest.max(zuletzt + w - jetzt);
                }
            }
        }
        if rest > 0 {
            Err(Absage::Warten(rest))
        } else {
            Ok(())
        }
    }

    pub fn zaehle(&mut self, schluessel: &[String], jetzt: u64) {
        if self.zaehler.len() > 50_000 {
            self.zaehler.retain(|_, (_, t)| *t + 86_400 > jetzt);
        }
        for s in schluessel {
            let e = self.zaehler.entry(s.clone()).or_insert((0, jetzt));
            *e = (e.0.saturating_add(1), jetzt);
        }
    }

    pub fn loese(&mut self, schluessel: &[String]) {
        for s in schluessel {
            self.zaehler.remove(s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totp_stimmt_mit_dem_standard_ueberein() {
        let g = b"12345678901234567890";
        assert_eq!(totp(g, 59 / 30), 287_082);
        assert_eq!(totp(g, 1_234_567_890 / 30), 5_924);
    }

    fn liste(konten: &[&str], geloeschte: Option<&[&str]>) -> Abgleich {
        let konten = konten.iter().map(|k| serde_json::json!({ "kennung": k, "name": k, "anzeigename": k })).collect::<Vec<_>>();
        let mut w = serde_json::json!({ "konten": konten });
        if let Some(g) = geloeschte {
            w["geloeschte"] = serde_json::json!(g);
        }
        serde_json::from_value(w).unwrap()
    }

    fn mit_sitzung(b: &mut Kontenbuch, kennung: &str) -> String {
        let k = b.nach_kennung(kennung).unwrap();
        (k.akte, k.email) = (Some("Akte".into()), Some("a@b.test".into()));
        k.neues_geraet("PC", 1).0
    }

    #[test]
    fn geloescht_wird_nur_was_ausdruecklich_geloescht_ist() {
        let mut b = Kontenbuch::default();
        b.gleiche_ab(liste(&["anna", "bena", "cora"], Some(&[])), 10).unwrap();
        let s = mit_sitzung(&mut b, "bena");
        // Ein Gerät mit altem Stand kennt Bena und Cora nicht: Alles bleibt.
        b.gleiche_ab(liste(&["anna"], Some(&[])), 20).unwrap();
        b.gleiche_ab(liste(&["anna"], Some(&[])), 30).unwrap();
        let k = b.kontenstand(30);
        assert_eq!(k.iter().map(|k| k.fehlt_seit).collect::<Vec<_>>(), [None, Some(20), Some(20)]);
        assert!(b.sitzung(&s, 30).is_ok(), "Bena spielt weiter");
        // Cora ist gelöscht. Wer in beiden Listen steht, bleibt.
        b.gleiche_ab(liste(&["anna", "bena"], Some(&["cora", "anna"])), 40).unwrap();
        assert_eq!(b.konten.iter().map(|k| (k.kennung.as_str(), k.fehlt_seit)).collect::<Vec<_>>(), [("anna", None), ("bena", None)]);
        assert!(b.sitzung(&s, 40).is_ok());
    }

    /// Apps vor 0.4.9 nennen Gelöschtes nicht. Was bei ihnen fehlt, kann
    /// gelöscht sein: Es bleibt vollständig, aber niemand kommt damit herein.
    #[test]
    fn was_bei_einer_aelteren_app_fehlt_ruht_bis_es_wieder_genannt_wird() {
        let mut b = Kontenbuch::default();
        b.gleiche_ab(liste(&["anna", "bena"], None), 10).unwrap();
        let s = mit_sitzung(&mut b, "bena");
        b.gleiche_ab(liste(&["anna"], None), 20).unwrap();
        assert_eq!(b.sitzung(&s, 21), Err(Absage::Gesperrt));
        assert_eq!(b.kontenstand(21)[1].status, "ruht");
        b.nach_kennung("bena").unwrap().resetfach = Some("Fach".into());
        assert!(b.fordere_reset_an("bena", 21).is_none());
        // Auch eine neuere App, die es nicht kennt, ändert daran nichts.
        b.gleiche_ab(liste(&["anna"], Some(&[])), 30).unwrap();
        assert_eq!(b.sitzung(&s, 31), Err(Absage::Gesperrt));
        // Sein Name ist frei: Ein neues Konto damit hat Vorrang.
        let mut neu = liste(&["anna", "neu1"], Some(&[]));
        neu.konten[1].name = "Bena".into();
        b.gleiche_ab(neu, 40).unwrap();
        assert_eq!(b.nach_name("bena").unwrap().kennung, "neu1");
        // Das nächste Gerät auf dem Stand bringt es zurück, mit allem.
        b.gleiche_ab(liste(&["anna", "bena"], None), 50).unwrap();
        assert!(b.sitzung(&s, 51).is_ok());
        assert_eq!(b.konten.iter().find(|k| k.kennung == "bena").unwrap().akte.as_deref(), Some("Akte"));
    }

    #[test]
    fn versionen_vergleichen() {
        assert!(ist_aelter("0.3.9", "0.4.0"));
        assert!(!ist_aelter("0.4.0", "0.4.0"));
        assert!(!ist_aelter("0.10.0", "0.4.0"));
        assert!(ist_aelter("kaputt", "0.4.0"));
        assert!(!ist_aelter("0.4.1-test", "0.4.0"));
    }

    #[test]
    fn die_bremse_zieht_nach_fuenf_versuchen_an() {
        let mut b = Bremse::default();
        let s = vec!["name:bena".to_string()];
        for _ in 0..4 {
            b.zaehle(&s, 100);
        }
        assert!(b.pruefe(&s, 100).is_ok());
        b.zaehle(&s, 100);
        assert_eq!(b.pruefe(&s, 100), Err(Absage::Warten(30)));
        assert!(b.pruefe(&s, 130).is_ok());
        b.zaehle(&s, 130);
        assert_eq!(b.pruefe(&s, 131), Err(Absage::Warten(59)));
        b.loese(&s);
        assert!(b.pruefe(&s, 131).is_ok());
    }
}
