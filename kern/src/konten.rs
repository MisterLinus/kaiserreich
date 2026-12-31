//! Spielerkonten (Phase 3, Schritt 8).
//!
//! Ein **Spieler** ist ein Konto in der Kaiserreich-App. Es regelt, was
//! jemand sehen darf (Freigaben, ab Schritt 9) und was ihm persönlich gehört.
//! Nicht zu verwechseln mit einem Spieler-Charakter (einer Kategorie im
//! Wiki) oder einem freien Charakter (einem leeren Platz in einer Kampagne).
//!
//! Alles steht in `konten.toml` im Datenordner. Ist die Welt verschlüsselt,
//! ist es diese Datei auch, samt den E-Mail-Adressen. Darin steht nie ein
//! Passwort und nie ein Code, nur verschlossene Fächer, wie beim Admin-Schutz
//! (siehe `schutz.rs`):
//!
//! - Jedes Konto hat einen eigenen **Kontoschlüssel**. Ab Schritt 10 wird
//!   damit das Spielerpaket verschlüsselt.
//! - Das **Passwort** öffnet ein Fach mit dem Kontoschlüssel, ebenso jedes
//!   **Startkennwort** und jeder **Rückhol-Code**.
//! - Das Geheimnis der **Authenticator-App** liegt mit dem Kontoschlüssel
//!   versiegelt daneben.
//!
//! Die Spielleitung legt ein Konto an und bekommt einmal ein Startkennwort.
//! Bei der ersten Anmeldung wählt der Spieler damit ein eigenes Passwort.
//! Setzt die Spielleitung ein Konto zurück, entsteht ein neuer Schlüssel:
//! Passwort, Zwei-Faktor und Rückhol-Codes sind weg, es gilt ein neues
//! Startkennwort.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

use crate::ablage;
use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::kennung::Kennung;
use crate::krypto::{self, Kosten, Schluessel};
use crate::schutz::{
    self, CODE_LAENGE, Fach, MERKEN_TAGE, NOTFALLCODES, TAG_SEKUNDEN, Zweifaktorentwurf,
};
use crate::sicht::Betrachter;

pub const DATEI: &str = "konten.toml";
/// So lange gilt ein Startkennwort.
pub const STARTKENNWORT_TAGE: u64 = 7;
const NAME_MAX: usize = 40;

const ZWECK_PASSWORT: &[u8] = b"kaiserreich/spieler/passwort";
const ZWECK_START: &[u8] = b"kaiserreich/spieler/start";
const ZWECK_RUECKHOL: &[u8] = b"kaiserreich/spieler/rueckhol";
const ZWECK_TOTP: &[u8] = b"kaiserreich/spieler/authenticator";
const ZWECK_MERKEN: &[u8] = b"kaiserreich/spieler/merken";
const ZWECK_PAKET: &[u8] = b"kaiserreich/spieler/paket";
const ZWECK_RESET: &[u8] = b"kaiserreich/spieler/reset";
/// Im Datenordner eines Spielers (Schritt 10) steht statt `konten.toml` nur
/// sein eigenes Konto, offen lesbar, damit er sich anmelden kann.
pub const SPIELERKONTO: &str = "spielerkonto.toml";

fn ist_null(n: &u32) -> bool {
    *n == 0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Start {
    fach: Fach,
    ablauf: u64,
}

/// Was die App der Spielleitung über die Einladung eines Kontos weiß: nur
/// den Fingerabdruck, den auch der Dienst hat (Schritt 12b).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Einladungsvermerk {
    beweis: String,
    ablauf: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Zweifaktor {
    geheimnis: String,
    #[serde(default)]
    letzter_schritt: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Merken {
    kennung: String,
    siegel: String,
}

#[derive(Serialize, Deserialize)]
struct Merkzettel {
    formatversion: u32,
    konto: String,
    kennung: String,
    schluessel: String,
    ausgestellt: u64,
    ablauf: u64,
}

/// Eine Gruppe von Spielern, etwa „Runde Dienstag“. Nur ein Name für Freigaben.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gruppe {
    pub kennung: Kennung,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Konto {
    kennung: Kennung,
    /// Der Spielername zum Anmelden. Groß und klein zählen gleich.
    name: String,
    anzeigename: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    gruppen: Vec<Kennung>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(default)]
    gesperrt: bool,
    /// Wann das Konto in den Papierkorb kam.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    geloescht: Option<u64>,
    angelegt: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    letzte_anmeldung: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    passwort: Option<Fach>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    start: Option<Start>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    zweifaktor: Option<Zweifaktor>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    rueckhol: Vec<Fach>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    merken: Option<Merken>,
    /// Der Kontoschlüssel, versiegelt mit dem Schlüssel der Spielleitung.
    /// Damit verschlüsselt sie das Spielerpaket (Schritt 10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    paket: Option<String>,
    /// Zählt jeden Zwangs-Reset. Danach braucht der Spieler ein neues Paket.
    #[serde(default, skip_serializing_if = "ist_null")]
    generation: u32,
    /// Die laufende Einladung zum Server (Schritt 12b).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    einladung: Option<Einladungsvermerk>,
    /// Das Fach für „Passwort vergessen“ per Mail, wie es der Dienst bekommt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resetfach: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Akte {
    formatversion: u32,
    kosten: Kosten,
    kosten_codes: Kosten,
    #[serde(default)]
    gruppen: Vec<Gruppe>,
    #[serde(default)]
    konten: Vec<Konto>,
    /// Die Gruppen der Spielleitung, wenn sie als Spieler schaut (Schritt 9).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    spielleitung_gruppen: Vec<Kennung>,
    /// Konten, die die Spielleitung endgültig gelöscht hat (0.4.9). Nur was
    /// hier steht, löscht auch der Server; ein Konto, das bloß fehlt, bleibt.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    geloeschte: Vec<Kennung>,
    /// Gelöschte Gruppen (0.4.9), damit sie beim Vereinen zweier Geräte nicht
    /// samt Mitgliedern zurückkommen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    geloeschte_gruppen: Vec<Kennung>,
}

/// Als wen die Spielleitung das Wiki ansieht (Schritt 9).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "art", content = "kennung", rename_all = "snake_case")]
pub enum Ansichtsziel {
    /// Die Spielleitung selbst, mit ausgeschalteter Spielleitung.
    Ich,
    Konto(Kennung),
    Gruppe(Kennung),
}

/// Das Konto der Spielleitung in der Kontenübersicht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Spielleitungsansicht {
    #[serde(flatten)]
    pub konto: crate::schutz::Spielleitungskonto,
    pub gruppen: Vec<Kennung>,
}

/// Wie ein Konto in der Übersicht der Spielleitung steht. Nichts Geheimes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kontoansicht {
    pub kennung: Kennung,
    pub name: String,
    pub anzeigename: String,
    pub gruppen: Vec<Kennung>,
    /// Nur ob eine Adresse hinterlegt ist, nicht welche.
    pub email: bool,
    /// „aktiv“, „wartet“ (Startkennwort noch nicht benutzt), „abgelaufen“
    /// (Startkennwort zu alt) oder „gesperrt“.
    pub status: &'static str,
    pub zweifaktor: bool,
    pub rueckhol_codes: usize,
    pub angelegt: u64,
    pub letzte_anmeldung: Option<u64>,
    pub startkennwort_bis: Option<u64>,
    pub geloescht: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kontenstand {
    pub konten: Vec<Kontoansicht>,
    pub gruppen: Vec<Gruppe>,
    /// Das Konto der Spielleitung; `None` ohne Admin-Schutz.
    pub spielleitung: Option<Spielleitungsansicht>,
}

/// Ein neu angelegtes oder zurückgesetztes Konto mit seinem Startkennwort.
/// Das Startkennwort ist nur dieses eine Mal zu sehen.
#[derive(Debug, Clone, Serialize)]
pub struct Startbrief {
    pub konto: Kontoansicht,
    pub startkennwort: String,
}

/// Eine gelungene Spieler-Anmeldung.
#[derive(Debug, Clone)]
pub struct Spieleranmeldung {
    pub konto: Kennung,
    pub name: String,
    pub anzeigename: String,
    pub gruppen: Vec<Kennung>,
    pub schluessel: Schluessel,
    /// Wahr, wenn dabei ein Rückhol-Code verbraucht wurde.
    pub rueckholcode_benutzt: bool,
}

impl Spieleranmeldung {
    /// Als wer der Spieler die Welt sieht (Sichtfilter aus Schritt 4c).
    pub fn betrachter(&self) -> crate::sicht::Betrachter {
        crate::sicht::Betrachter::Spieler {
            konto: self.konto.clone(),
            gruppen: self.gruppen.clone(),
        }
    }
}

/// Was ein Spieler über sein eigenes Konto sieht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Eigenes {
    pub name: String,
    pub anzeigename: String,
    pub email: Option<String>,
    pub zweifaktor: bool,
    pub rueckhol_codes: usize,
}

fn kontoschluessel_aus(bytes: &mut Vec<u8>) -> Option<Schluessel> {
    let s = Schluessel::aus(bytes);
    bytes.zeroize();
    s
}

fn pruefe_name(name: &str) -> Ergebnis<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Fehler::NameLeer);
    }
    Ok(name.chars().take(NAME_MAX).collect())
}

fn pruefe_email(email: &str) -> Ergebnis<String> {
    let e = email.trim();
    let gut = e.len() <= 200
        && !e.chars().any(char::is_whitespace)
        && e.split_once('@').is_some_and(|(vor, nach)| {
            !vor.is_empty()
                && nach.contains('.')
                && !nach.starts_with('.')
                && !nach.ends_with('.')
                && !nach.contains('@')
        });
    if gut {
        Ok(e.to_string())
    } else {
        Err(Fehler::UngueltigeEmail(e.chars().take(60).collect()))
    }
}

fn paketzweck(konto: &Kennung) -> Vec<u8> {
    [ZWECK_PAKET, b"/", konto.als_str().as_bytes()].concat()
}

/// Was das Spielerpaket über ein Konto braucht (Schritt 10).
pub(crate) struct Paketkonto {
    pub kennung: Kennung,
    pub name: String,
    pub anzeigename: String,
    pub generation: u32,
    pub betrachter: Betrachter,
    /// `spielerkonto.toml`, wie sie beim Spieler liegen wird.
    pub kontoakte: String,
    pub schluessel: Schluessel,
}

/// Öffnet mit Passwort oder Startkennwort den Kontoschlüssel aus einer
/// Kontoakte, wie sie im Spielerpaket steht.
pub(crate) fn oeffne_kontoakte(
    kontoakte: &str,
    passwort: &str,
    jetzt: u64,
) -> Ergebnis<(Kennung, Schluessel)> {
    let akte: Akte = toml::from_str(kontoakte).map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
    let konto = akte
        .konten
        .first()
        .ok_or_else(|| Fehler::PaketUnlesbar("Es steht kein Konto darin.".into()))?;
    if let Some(s) = konto
        .passwort
        .as_ref()
        .and_then(|f| f.oeffne(passwort.as_bytes(), akte.kosten, ZWECK_PASSWORT))
    {
        return Ok((konto.kennung.clone(), s));
    }
    let start = konto.start.as_ref().ok_or(Fehler::FalschesPasswort)?;
    let s = start
        .fach
        .oeffne(
            schutz::saeubere(passwort).as_bytes(),
            akte.kosten_codes,
            ZWECK_START,
        )
        .ok_or(Fehler::FalschesPasswort)?;
    if start.ablauf <= jetzt {
        return Err(Fehler::StartkennwortAbgelaufen);
    }
    Ok((konto.kennung.clone(), s))
}

/// Wessen Akte das ist und der wievielte Kontoschlüssel dazugehört.
pub(crate) fn akte_angaben(akte: &str) -> Option<(Kennung, u32)> {
    let akte: Akte = toml::from_str(akte).ok()?;
    akte.konten.first().map(|k| (k.kennung.clone(), k.generation))
}

/// Wessen Akte das ist.
pub fn kennung_der_akte(akte: &str) -> Option<Kennung> {
    akte_angaben(akte).map(|(k, _)| k)
}

/// Der Kontoschlüssel aus einer Akte, wenn dieses Passwort zu ihr gehört.
pub(crate) fn schluessel_aus_akte(akte: &str, passwort: &str) -> Option<(Kennung, u32, Schluessel)> {
    let akte: Akte = toml::from_str(akte).ok()?;
    let konto = akte.konten.first()?;
    let s = konto.passwort.as_ref()?.oeffne(passwort.as_bytes(), akte.kosten, ZWECK_PASSWORT)?;
    Some((konto.kennung.clone(), konto.generation, s))
}

fn spielerakte_text(akte: &Akte) -> String {
    let kopf = "# Dein Spielerkonto in Kaiserreich. Enthält kein Passwort, nur verschlossene Fächer.\n";
    format!("{kopf}{}", toml::to_string(akte).expect("Die Kontendatei ist immer schreibbar"))
}

/// Setzt in der Akte einer Einladung das eigene Passwort, ohne etwas zu
/// speichern: Erst wenn der Server zustimmt, kommt sie in den Datenordner.
pub fn nimm_einladungsakte_an(akte: &str, name: &str, code: &str, neues: &str, jetzt: u64) -> Ergebnis<(String, Spieleranmeldung)> {
    let mut akte: Akte = toml::from_str(akte).map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
    let anmeldung = akte.melde_an(name, code, None, Some(neues), jetzt)?;
    Ok((spielerakte_text(&akte), anmeldung))
}

fn vermerk(code: &str, ablauf: u64) -> Einladungsvermerk {
    Einladungsvermerk {
        beweis: crate::fernkonto::abdruck(&crate::fernkonto::einladungsbeweis(code)),
        ablauf,
    }
}

fn neues_resetfach(schluessel: &Schluessel) -> String {
    let geheimnis = Schluessel::neu();
    serde_json::to_string(&crate::fernkonto::Resetfach {
        geheimnis: schutz::hex(geheimnis.bytes()),
        tresor: schutz::hex(&krypto::versiegle(
            &geheimnis,
            schluessel.bytes(),
            ZWECK_RESET,
        )),
    })
    .expect("Ein Reset-Fach ist immer schreibbar")
}

/// Öffnet ein Reset-Fach, wie es der Dienst herausgibt.
pub fn oeffne_resetfach(fach: &str) -> Ergebnis<Schluessel> {
    let kaputt = || Fehler::Dienst {
        grund: "Das Reset-Fach ist unlesbar.".into(),
    };
    let f: crate::fernkonto::Resetfach = serde_json::from_str(fach).map_err(|_| kaputt())?;
    let g = schutz::aus_hex(&f.geheimnis)
        .and_then(|b| Schluessel::aus(&b))
        .ok_or_else(kaputt)?;
    let mut bytes = krypto::entsiegle(
        &g,
        &schutz::aus_hex(&f.tresor).ok_or_else(kaputt)?,
        ZWECK_RESET,
    )
    .ok_or_else(kaputt)?;
    kontoschluessel_aus(&mut bytes).ok_or_else(kaputt)
}

/// Prüft, ob ein Einladungscode das Fach einer Akte öffnet, und liefert
/// Kennung und Spielername des Kontos darin.
pub fn pruefe_einladungsakte(akte: &str, code: &str, jetzt: u64) -> Ergebnis<(Kennung, String)> {
    let (kennung, _) = oeffne_kontoakte(akte, code, jetzt)?;
    let a: Akte = toml::from_str(akte).map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
    let name = a.konten.first().map(|k| k.name.clone()).unwrap_or_default();
    Ok((kennung, name))
}

fn startkennwort(kosten: Kosten, schluessel: &Schluessel, jetzt: u64) -> Ergebnis<(Start, String)> {
    let code = schutz::neuer_code();
    let fach = Fach::neu(code.as_bytes(), kosten, schluessel, ZWECK_START)?;
    Ok((
        Start {
            fach,
            ablauf: jetzt + STARTKENNWORT_TAGE * TAG_SEKUNDEN,
        },
        schutz::in_gruppen(&code, "-"),
    ))
}

impl Konto {
    fn ansicht(&self, jetzt: u64) -> Kontoansicht {
        let status = if self.gesperrt {
            "gesperrt"
        } else if self.passwort.is_some() {
            "aktiv"
        } else if self.start.as_ref().is_some_and(|s| s.ablauf > jetzt) {
            "wartet"
        } else {
            "abgelaufen"
        };
        Kontoansicht {
            kennung: self.kennung.clone(),
            name: self.name.clone(),
            anzeigename: self.anzeigename.clone(),
            gruppen: self.gruppen.clone(),
            email: self.email.is_some(),
            status,
            zweifaktor: self.zweifaktor.is_some(),
            rueckhol_codes: self.rueckhol.len(),
            angelegt: self.angelegt,
            letzte_anmeldung: self.letzte_anmeldung,
            startkennwort_bis: self
                .start
                .as_ref()
                .filter(|_| self.passwort.is_none())
                .map(|s| s.ablauf),
            geloescht: self.geloescht,
        }
    }

    fn anmeldung(&self, schluessel: Schluessel, rueckholcode_benutzt: bool) -> Spieleranmeldung {
        Spieleranmeldung {
            konto: self.kennung.clone(),
            name: self.name.clone(),
            anzeigename: self.anzeigename.clone(),
            gruppen: self.gruppen.clone(),
            schluessel,
            rueckholcode_benutzt,
        }
    }

    fn totp_geheimnis(&self, schluessel: &Schluessel) -> Ergebnis<Option<Vec<u8>>> {
        let Some(z) = &self.zweifaktor else {
            return Ok(None);
        };
        let kaputt =
            || Fehler::KontenUnlesbar("Das Geheimnis der Authenticator-App ist beschädigt.".into());
        Ok(Some(
            krypto::entsiegle(
                schluessel,
                &schutz::aus_hex(&z.geheimnis).ok_or_else(kaputt)?,
                ZWECK_TOTP,
            )
            .ok_or_else(kaputt)?,
        ))
    }

    fn oeffne_mit_rueckholcode(
        &self,
        eingabe: &str,
        kosten: Kosten,
    ) -> Option<(usize, Schluessel)> {
        let code = schutz::saeubere(eingabe);
        if code.len() != CODE_LAENGE {
            return None;
        }
        self.rueckhol.iter().enumerate().find_map(|(i, f)| {
            f.oeffne(code.as_bytes(), kosten, ZWECK_RUECKHOL)
                .map(|s| (i, s))
        })
    }

    /// Prüft den zweiten Faktor: den Code der Authenticator-App oder einen
    /// Rückhol-Code. Liefert, ob ein Rückhol-Code verbraucht wurde.
    fn pruefe_zweiten(
        &mut self,
        schluessel: &Schluessel,
        zweiter: Option<&str>,
        jetzt: u64,
        kosten_codes: Kosten,
    ) -> Ergebnis<bool> {
        let Some(mut geheimnis) = self.totp_geheimnis(schluessel)? else {
            return Ok(false);
        };
        let eingabe = schutz::saeubere(zweiter.unwrap_or_default());
        if eingabe.is_empty() {
            geheimnis.zeroize();
            return Err(Fehler::CodeNoetig);
        }
        if schutz::ist_totp(&eingabe) {
            let bisher = self
                .zweifaktor
                .as_ref()
                .map(|z| z.letzter_schritt)
                .unwrap_or(0);
            let schritt = schutz::pruefe_totp(&geheimnis, &eingabe, jetzt, bisher);
            geheimnis.zeroize();
            let schritt = schritt.ok_or(Fehler::FalscherCode)?;
            if let Some(z) = self.zweifaktor.as_mut() {
                z.letzter_schritt = schritt;
            }
            Ok(false)
        } else {
            geheimnis.zeroize();
            let (stelle, _) = self
                .oeffne_mit_rueckholcode(&eingabe, kosten_codes)
                .ok_or(Fehler::FalscherCode)?;
            self.rueckhol.remove(stelle);
            Ok(true)
        }
    }
}

impl Akte {
    fn neu(kosten: Kosten, kosten_codes: Kosten) -> Akte {
        Akte {
            formatversion: FORMATVERSION,
            kosten,
            kosten_codes,
            gruppen: Vec::new(),
            konten: Vec::new(),
            spielleitung_gruppen: Vec::new(),
            geloeschte: Vec::new(),
            geloeschte_gruppen: Vec::new(),
        }
    }

    fn melde_an(&mut self, name: &str, passwort: &str, zweiter: Option<&str>, neues: Option<&str>, jetzt: u64) -> Ergebnis<Spieleranmeldung> {
        let (kosten, kosten_codes) = (self.kosten, self.kosten_codes);
        let konto = self.nach_name(name).ok_or(Fehler::SpielerOderPasswort)?;
        let mit_passwort = konto
            .passwort
            .as_ref()
            .and_then(|f| f.oeffne(passwort.as_bytes(), kosten, ZWECK_PASSWORT));
        let (schluessel, vom_start) = match mit_passwort {
            Some(s) => (s, false),
            None => {
                let start = konto
                    .start
                    .as_ref()
                    .filter(|_| konto.passwort.is_none())
                    .ok_or(Fehler::SpielerOderPasswort)?;
                let code = schutz::saeubere(passwort);
                let s = start
                    .fach
                    .oeffne(code.as_bytes(), kosten_codes, ZWECK_START)
                    .ok_or(Fehler::SpielerOderPasswort)?;
                if start.ablauf <= jetzt {
                    return Err(Fehler::StartkennwortAbgelaufen);
                }
                (s, true)
            }
        };
        if konto.gesperrt {
            return Err(Fehler::KontoGesperrt);
        }
        let mut benutzt = false;
        if vom_start {
            let neues = neues.ok_or(Fehler::NeuesPasswortNoetig)?;
            schutz::pruefe_passwort(neues)?;
            konto.passwort = Some(Fach::neu(
                neues.as_bytes(),
                kosten,
                &schluessel,
                ZWECK_PASSWORT,
            )?);
            konto.start = None;
        } else {
            benutzt = konto.pruefe_zweiten(&schluessel, zweiter, jetzt, kosten_codes)?;
        }
        konto.letzte_anmeldung = Some(jetzt);
        Ok(konto.anmeldung(schluessel, benutzt))
    }

    /// Entfernt Gruppen samt allen Verweisen auf sie.
    fn entferne_gruppen(&mut self, weg: &[Kennung]) {
        self.gruppen.retain(|g| !weg.contains(&g.kennung));
        for k in &mut self.konten {
            k.gruppen.retain(|g| !weg.contains(g));
        }
        self.spielleitung_gruppen.retain(|g| !weg.contains(g));
        for g in weg {
            if !self.geloeschte_gruppen.contains(g) {
                self.geloeschte_gruppen.push(g.clone());
            }
        }
    }

    fn merke_geloescht(&mut self, kennung: &Kennung) {
        if !self.geloeschte.contains(kennung) {
            self.geloeschte.push(kennung.clone());
        }
    }

    fn konto(&mut self, kennung: &Kennung) -> Ergebnis<&mut Konto> {
        self.konten
            .iter_mut()
            .find(|k| &k.kennung == kennung)
            .ok_or(Fehler::KontoFehlt)
    }

    /// Das Konto zu einem Spielernamen; gelöschte zählen nicht.
    fn nach_name(&mut self, name: &str) -> Option<&mut Konto> {
        let name = name.trim().to_lowercase();
        self.konten
            .iter_mut()
            .find(|k| k.geloescht.is_none() && k.name.to_lowercase() == name)
    }

    fn pruefe_gruppen(&self, gruppen: &[Kennung]) -> Ergebnis<Vec<Kennung>> {
        let mut aus: Vec<Kennung> = Vec::new();
        for g in gruppen {
            if !self.gruppen.iter().any(|x| &x.kennung == g) {
                return Err(Fehler::GruppeFehlt);
            }
            if !aus.contains(g) {
                aus.push(g.clone());
            }
        }
        Ok(aus)
    }

    fn neue_rueckholcodes(&self, schluessel: &Schluessel) -> Ergebnis<(Vec<Fach>, Vec<String>)> {
        let codes: Vec<String> = (0..NOTFALLCODES).map(|_| schutz::neuer_code()).collect();
        let faecher = codes
            .iter()
            .map(|c| Fach::neu(c.as_bytes(), self.kosten_codes, schluessel, ZWECK_RUECKHOL))
            .collect::<Ergebnis<Vec<_>>>()?;
        Ok((
            faecher,
            codes.iter().map(|c| schutz::in_gruppen(c, "-")).collect(),
        ))
    }
}

/// Zwei Geräte haben die Spielerkonten verschieden geändert. Statt dass eine
/// Datei ganz gewinnt, werden beide vereint, im Zweifel auf der sicheren Seite:
///
/// - Kein Konto geht verloren, außer ein Gerät hat es endgültig gelöscht.
/// - Eine Sperre und der Papierkorb gelten, wenn sie auf einem Gerät gelten.
/// - In einer Gruppe, die beide kennen, ist nur, wer es in beiden ist.
/// - Sonst gilt je Konto der spätere Zwangs-Reset, dann die geltende Datei.
///
/// `hier_gilt`: Die Datei dieses Geräts ist die geltende. Falsch, wenn eine
/// der beiden nicht lesbar ist; dann bleibt die Datei, wie sie ist.
pub(crate) fn vereine_kontendatei(pfad: &std::path::Path, fremd: &[u8], hier_gilt: bool) -> Ergebnis<bool> {
    let lies = |t: &str| toml::from_str::<Akte>(t).ok().filter(|a| format::pruefe_version(a.formatversion).is_ok());
    let (Some(hier), Some(dort)) = (ablage::lies_text(pfad).ok().and_then(|t| lies(&t)), std::str::from_utf8(fremd).ok().and_then(lies)) else {
        return Ok(false);
    };
    let als_text = |a: &Akte| toml::to_string(a).expect("Die Kontendatei ist immer schreibbar");
    let vorher = als_text(&hier);
    let neu = als_text(&if hier_gilt { vereine(hier, dort) } else { vereine(dort, hier) });
    if neu != vorher {
        ablage::schreibe_atomar(pfad, format!("{KONTENKOPF}{neu}").as_bytes())?;
    }
    Ok(true)
}

fn vereine(mut gilt: Akte, andere: Akte) -> Akte {
    for k in &andere.geloeschte {
        gilt.merke_geloescht(k);
    }
    let gruppen_gilt: Vec<Kennung> = gilt.gruppen.iter().map(|g| g.kennung.clone()).collect();
    let gruppen_andere: Vec<Kennung> = andere.gruppen.iter().map(|g| g.kennung.clone()).collect();
    for g in andere.gruppen {
        if !gruppen_gilt.contains(&g.kennung) {
            gilt.gruppen.push(g);
        }
    }
    for k in andere.konten {
        let Some(mein) = gilt.konten.iter_mut().find(|m| m.kennung == k.kennung) else {
            gilt.konten.push(k);
            continue;
        };
        let mut gruppen: Vec<Kennung> = mein.gruppen.iter().filter(|g| k.gruppen.contains(g) || !gruppen_andere.contains(g)).cloned().collect();
        gruppen.extend(k.gruppen.iter().filter(|g| !gruppen_gilt.contains(g)).cloned());
        let (gesperrt, geloescht) = (mein.gesperrt || k.gesperrt, mein.geloescht.or(k.geloescht));
        if k.generation > mein.generation {
            *mein = k;
        }
        (mein.gruppen, mein.gesperrt, mein.geloescht) = (gruppen, gesperrt, geloescht);
    }
    let weg = std::mem::take(&mut gilt.geloeschte);
    gilt.konten.retain(|k| !weg.contains(&k.kennung));
    gilt.geloeschte = weg;
    let weg = [std::mem::take(&mut gilt.geloeschte_gruppen), andere.geloeschte_gruppen].concat();
    gilt.entferne_gruppen(&weg);
    // Zwei Geräte haben denselben Namen vergeben: Das spätere Konto bekommt
    // eine Zahl dazu, sonst käme eines von beiden nicht mehr herein.
    for i in 1..gilt.konten.len() {
        let name = gilt.konten[i].name.clone();
        let vergeben = |n: &str, konten: &[Konto]| konten.iter().enumerate().any(|(j, k)| j != i && k.geloescht.is_none() && k.name.to_lowercase() == n.to_lowercase());
        if gilt.konten[i].geloescht.is_some() || !vergeben(&name, &gilt.konten[..i]) {
            continue;
        }
        let neu = (2..).map(|n| format!("{name}{n}")).find(|n| !vergeben(n, &gilt.konten)).expect("es gibt genug Zahlen");
        gilt.konten[i].name = neu;
    }
    gilt
}

const KONTENKOPF: &str = "# Spielerkonten von Kaiserreich. Enthält keine Passwörter, nur verschlossene Fächer.\n";

impl Datenordner {
    fn konten_datei(&self) -> PathBuf {
        let eigenes = self.wurzel.join(SPIELERKONTO);
        if eigenes.is_file() {
            eigenes
        } else {
            self.wurzel.join(DATEI)
        }
    }

    /// Ob dies der Datenordner eines Spielers ist (Schritt 10).
    pub fn ist_spielerordner(&self) -> bool {
        self.wurzel.join(SPIELERKONTO).is_file()
    }

    /// Versiegelt den Kontoschlüssel mit dem Schlüssel der angemeldeten
    /// Spielleitung. Ohne sie gibt es kein Siegel.
    fn paketsiegel(&self, konto: &Kennung, schluessel: &Schluessel) -> Option<String> {
        let haupt = krypto::bekannter_schluessel(&self.schluessel_kennung()?)?;
        Some(schutz::hex(&krypto::versiegle(
            &haupt,
            schluessel.bytes(),
            &paketzweck(konto),
        )))
    }

    /// Was das Spielerpaket über ein Konto braucht. Geht nur, solange die
    /// Spielleitung angemeldet ist.
    pub(crate) fn paketkonto(&self, kennung: &Kennung) -> Ergebnis<Paketkonto> {
        let mut akte = self.lies_konten()?.ok_or(Fehler::KontoFehlt)?;
        let (kosten, kosten_codes) = (akte.kosten, akte.kosten_codes);
        let alle_gruppen = akte.gruppen.clone();
        let konto = akte.konto(kennung)?.clone();
        if konto.geloescht.is_some() {
            return Err(Fehler::KontoFehlt);
        }
        let siegel = konto
            .paket
            .as_deref()
            .and_then(schutz::aus_hex)
            .ok_or(Fehler::PaketOhneSchluessel)?;
        let haupt = self
            .schluessel_kennung()
            .and_then(|id| krypto::bekannter_schluessel(&id))
            .ok_or(Fehler::Gesperrt)?;
        let mut bytes = krypto::entsiegle(&haupt, &siegel, &paketzweck(kennung))
            .ok_or(Fehler::PaketOhneSchluessel)?;
        let schluessel = Schluessel::aus(&bytes).ok_or(Fehler::PaketOhneSchluessel)?;
        bytes.zeroize();
        // Das Konto, wie es beim Spieler liegt: ohne E-Mail, Merkzettel und
        // ohne den Schlüssel der Spielleitung.
        let mut eigenes = konto.clone();
        (
            eigenes.email,
            eigenes.merken,
            eigenes.paket,
            eigenes.letzte_anmeldung,
        ) = (None, None, None, None);
        (eigenes.einladung, eigenes.resetfach) = (None, None);
        let mini = Akte {
            formatversion: FORMATVERSION,
            kosten,
            kosten_codes,
            gruppen: alle_gruppen
                .into_iter()
                .filter(|g| konto.gruppen.contains(&g.kennung))
                .collect(),
            konten: vec![eigenes],
            spielleitung_gruppen: Vec::new(),
            geloeschte: Vec::new(),
            geloeschte_gruppen: Vec::new(),
        };
        Ok(Paketkonto {
            betrachter: Betrachter::Spieler {
                konto: konto.kennung.clone(),
                gruppen: konto.gruppen.clone(),
            },
            kennung: konto.kennung,
            name: konto.name,
            anzeigename: konto.anzeigename,
            generation: konto.generation,
            kontoakte: toml::to_string(&mini).expect("Die Kontendatei ist immer schreibbar"),
            schluessel,
        })
    }

    /// Die Konten, die einen Bund im gemeinsamen Archiv bekommen (Schritt
    /// 12c): nicht gelöscht und nicht gesperrt.
    pub(crate) fn archivkonten(&self) -> Ergebnis<Vec<Kennung>> {
        Ok(self
            .lies_konten()?
            .map(|a| {
                a.konten
                    .iter()
                    .filter(|k| k.geloescht.is_none() && !k.gesperrt)
                    .map(|k| k.kennung.clone())
                    .collect()
            })
            .unwrap_or_default())
    }

    /// Wie oft ein Konto zurückgesetzt wurde; `None`, wenn es das Konto
    /// nicht gibt.
    pub(crate) fn kontogeneration(&self, kennung: &Kennung) -> Option<u32> {
        let mut akte = self.lies_konten().ok()??;
        akte.konto(kennung).ok().map(|k| k.generation)
    }

    /// Legt beim Spieler sein Konto ab, wie es im Paket oder auf dem Server steht.
    pub fn lege_spielerkonto_ab(&self, kontoakte: &str) -> Ergebnis<()> {
        let akte: Akte =
            toml::from_str(kontoakte).map_err(|e| Fehler::PaketUnlesbar(e.to_string()))?;
        self.stelle_wurzel_sicher()?;
        // Offen geschrieben: Ohne sie meldet sich niemand an.
        ablage::schreibe_offen(&self.wurzel.join(SPIELERKONTO), spielerakte_text(&akte).as_bytes())
    }

    /// Wem dieser Datenordner gehört; `None`, wenn er keinem Spieler gehört.
    pub fn spielerkennung(&self) -> Option<Kennung> {
        self.eigenes_spielerkonto().map(|(k, _)| k)
    }

    /// Nimmt ein Konto zurück, das der Server gerade abgelehnt hat.
    pub fn verwirf_spielerkonto(&self) {
        for name in [SPIELERKONTO, crate::dienstzugang::SPIELERZUGANG] {
            let _ = ablage::entferne(&self.wurzel.join(name));
        }
    }

    /// Die Kennung und Generation des Kontos in `spielerkonto.toml`.
    pub(crate) fn eigenes_spielerkonto(&self) -> Option<(Kennung, u32)> {
        let text = std::fs::read_to_string(self.wurzel.join(SPIELERKONTO)).ok()?;
        let akte: Akte = toml::from_str(&text).ok()?;
        akte.konten
            .first()
            .map(|k| (k.kennung.clone(), k.generation))
    }

    fn lies_konten(&self) -> Ergebnis<Option<Akte>> {
        let datei = self.konten_datei();
        if !datei.is_file() {
            return Ok(None);
        }
        let text = match ablage::lies_text(&datei) {
            Ok(t) => t,
            Err(Fehler::NichtEntschluesselbar(_) | Fehler::Gesperrt) => {
                return Err(Fehler::SpielerOhneSchluessel);
            }
            Err(e) => return Err(e),
        };
        let akte: Akte =
            toml::from_str(&text).map_err(|e| Fehler::KontenUnlesbar(e.to_string()))?;
        format::pruefe_version(akte.formatversion)?;
        Ok(Some(akte))
    }

    fn konten_akte(&self) -> Ergebnis<Akte> {
        Ok(self
            .lies_konten()?
            .unwrap_or_else(|| Akte::neu(Kosten::STARK, Kosten::LEICHT)))
    }

    fn schreibe_konten(&self, akte: &Akte) -> Ergebnis<()> {
        let text = toml::to_string(akte).expect("Die Kontendatei ist immer schreibbar");
        self.stelle_wurzel_sicher()?;
        ablage::schreibe_atomar(&self.konten_datei(), format!("{KONTENKOPF}{text}").as_bytes())
    }

    /// Ob es mindestens ein Spielerkonto gibt, das sich anmelden kann.
    pub fn hat_spielerkonten(&self) -> bool {
        self.lies_konten()
            .ok()
            .flatten()
            .is_some_and(|a| a.konten.iter().any(|k| k.geloescht.is_none()))
    }

    /// Der Kontoschlüssel eines Kontos, entsiegelt mit dem Schlüssel der
    /// angemeldeten Spielleitung.
    fn kontoschluessel(&self, konto: &Konto) -> Ergebnis<Schluessel> {
        let siegel = konto
            .paket
            .as_deref()
            .and_then(schutz::aus_hex)
            .ok_or(Fehler::PaketOhneSchluessel)?;
        let haupt = self
            .schluessel_kennung()
            .and_then(|id| krypto::bekannter_schluessel(&id))
            .ok_or(Fehler::Gesperrt)?;
        let mut bytes = krypto::entsiegle(&haupt, &siegel, &paketzweck(&konto.kennung))
            .ok_or(Fehler::PaketOhneSchluessel)?;
        kontoschluessel_aus(&mut bytes).ok_or(Fehler::PaketOhneSchluessel)
    }

    /// Öffnet die Notizen, die ein Spieler der Spielleitung freigegeben hat
    /// (Schritt 12e). Geht nur mit angemeldeter Spielleitung.
    pub fn oeffne_freigabe(&self, kennung: &Kennung, daten: &str) -> Ergebnis<Vec<crate::cloud::Spielernotiz>> {
        let akte = self.konten_akte()?;
        let konto = akte.konten.iter().find(|k| &k.kennung == kennung).ok_or(Fehler::KontoFehlt)?;
        let schluessel = self.kontoschluessel(konto)?;
        crate::cloud::oeffne_freigabe_mit(&schluessel, kennung, daten).ok_or(Fehler::PaketOhneSchluessel)
    }

    /// Der Schlüssel eines Kontos für die Bögen (0.6.4). Geht nur mit
    /// angemeldeter Spielleitung.
    pub fn bogenschluessel(&self, kennung: &Kennung) -> Ergebnis<Schluessel> {
        let akte = self.konten_akte()?;
        let konto = akte.konten.iter().find(|k| &k.kennung == kennung && k.geloescht.is_none()).ok_or(Fehler::KontoFehlt)?;
        self.kontoschluessel(konto)
    }

    /// Die Namen aller Konten, die es noch gibt. Nur ihre Kommentare reisen mit.
    pub fn kommentarnamen(&self) -> std::collections::BTreeMap<String, String> {
        let Ok(Some(akte)) = self.lies_konten() else {
            return std::collections::BTreeMap::new();
        };
        akte.konten
            .iter()
            .filter(|k| k.geloescht.is_none())
            .map(|k| (k.kennung.als_str().to_string(), if k.anzeigename.trim().is_empty() { k.name.clone() } else { k.anzeigename.clone() }))
            .collect()
    }

    /// Wer in einer Rangliste stehen kann (0.6.24): alle Konten, die es noch
    /// gibt, und die Spielleitung.
    pub fn spielernamen(&self) -> std::collections::BTreeMap<String, String> {
        let mut namen = self.kommentarnamen();
        // So heißt ihr Konto beim Dienst.
        if let Ok(Some(s)) = self.spielleitung() {
            namen.insert("spielleitung".into(), s.anzeigename);
        }
        namen
    }

    /// Öffnet ein Feedback eines Spielers (Schritt 12g). Gibt dazu den Namen
    /// des Kontos, wie die Spielleitung es kennt. Geht nur mit angemeldeter
    /// Spielleitung.
    pub fn oeffne_feedback(&self, kennung: &Kennung, id: &str, daten: &str) -> Ergebnis<(crate::feedback::Feedback, String)> {
        let akte = self.konten_akte()?;
        let konto = akte.konten.iter().find(|k| &k.kennung == kennung).ok_or(Fehler::KontoFehlt)?;
        let schluessel = self.kontoschluessel(konto)?;
        let f = crate::feedback::oeffne_mit(&schluessel, kennung, id, daten).ok_or(Fehler::PaketOhneSchluessel)?;
        let name = if konto.anzeigename.trim().is_empty() { konto.name.clone() } else { konto.anzeigename.clone() };
        Ok((f, name))
    }

    /// Öffnet den Zählerstand eines Spielers für den Jahresrückblick
    /// (Schritt 13). Gibt auch den Namen zurück, unter dem er erscheint.
    pub fn oeffne_zaehler(&self, kennung: &Kennung, daten: &str) -> Ergebnis<(crate::sammler::Zaehlerstand, String)> {
        let akte = self.konten_akte()?;
        let konto = akte.konten.iter().find(|k| &k.kennung == kennung).ok_or(Fehler::KontoFehlt)?;
        let schluessel = self.kontoschluessel(konto)?;
        let z = crate::sammler::oeffne(&schluessel, kennung.als_str(), daten).ok_or(Fehler::PaketOhneSchluessel)?;
        let name = if konto.anzeigename.trim().is_empty() { konto.name.clone() } else { konto.anzeigename.clone() };
        Ok((z, name))
    }

    /// Ein neuer Einladungslink für ein Konto (Schritt 12b). Der Schlüssel
    /// bleibt derselbe; auf dem Server beginnt das Konto damit von vorn.
    pub fn neue_einladung(&self, kennung: &Kennung, jetzt: u64) -> Ergebnis<Startbrief> {
        let mut akte = self.konten_akte()?;
        let kosten = akte.kosten_codes;
        let k = akte.konto(kennung)?.clone();
        if k.geloescht.is_some() {
            return Err(Fehler::KontoFehlt);
        }
        let schluessel = self.kontoschluessel(&k)?;
        let (start, code) = startkennwort(kosten, &schluessel, jetzt)?;
        let konto = akte.konto(kennung)?;
        konto.einladung = Some(vermerk(&code, start.ablauf));
        konto.start = Some(start);
        let ansicht = konto.ansicht(jetzt);
        self.schreibe_konten(&akte)?;
        Ok(Startbrief {
            konto: ansicht,
            startkennwort: code,
        })
    }

    /// Alle Konten, wie sie zum Server gehen. Fehlt einem Konto das
    /// Reset-Fach, entsteht es hier (dafür muss die Spielleitung angemeldet
    /// sein; sonst fehlt es eben bis zum nächsten Mal).
    pub fn kontenabgleich(&self) -> Ergebnis<Vec<crate::fernkonto::Abgleichskonto>> {
        let Some(mut akte) = self.lies_konten()? else {
            return Ok(Vec::new());
        };
        let mut geaendert = false;
        for i in 0..akte.konten.len() {
            if akte.konten[i].resetfach.is_none()
                && let Ok(s) = self.kontoschluessel(&akte.konten[i])
            {
                akte.konten[i].resetfach = Some(neues_resetfach(&s));
                geaendert = true;
            }
        }
        if geaendert {
            self.schreibe_konten(&akte)?;
        }
        let (kosten, kosten_codes) = (akte.kosten, akte.kosten_codes);
        Ok(akte
            .konten
            .iter()
            .map(|k| {
                let einladung = match (&k.einladung, &k.start) {
                    (Some(v), Some(start)) => {
                        // Nur das Fach der Einladung, sonst nichts Geheimes.
                        let mut eigenes = k.clone();
                        eigenes.passwort = None;
                        eigenes.zweifaktor = None;
                        eigenes.rueckhol.clear();
                        (
                            eigenes.email,
                            eigenes.merken,
                            eigenes.paket,
                            eigenes.letzte_anmeldung,
                        ) = (None, None, None, None);
                        (eigenes.einladung, eigenes.resetfach) = (None, None);
                        eigenes.start = Some(start.clone());
                        let mini = Akte {
                            formatversion: FORMATVERSION,
                            kosten,
                            kosten_codes,
                            gruppen: akte
                                .gruppen
                                .iter()
                                .filter(|g| k.gruppen.contains(&g.kennung))
                                .cloned()
                                .collect(),
                            konten: vec![eigenes],
                            spielleitung_gruppen: Vec::new(),
                            geloeschte: Vec::new(),
                            geloeschte_gruppen: Vec::new(),
                        };
                        Some(crate::fernkonto::Einladungsdaten {
                            beweis: v.beweis.clone(),
                            ablauf: v.ablauf,
                            akte: toml::to_string(&mini)
                                .expect("Die Kontendatei ist immer schreibbar"),
                        })
                    }
                    _ => None,
                };
                crate::fernkonto::Abgleichskonto {
                    kennung: k.kennung.to_string(),
                    name: k.name.clone(),
                    anzeigename: k.anzeigename.clone(),
                    gruppen: k.gruppen.iter().map(|g| g.to_string()).collect(),
                    gesperrt: k.gesperrt,
                    geloescht: k.geloescht.is_some(),
                    generation: k.generation,
                    einladung,
                    resetfach: k.resetfach.clone(),
                }
            })
            .collect())
    }

    // ---------- Spieler über den Server (Schritt 12b) ----------

    /// Übernimmt, was die Spielleitung auf dem Server am Konto geändert hat:
    /// Anzeigename und Gruppen. Liefert, ob sich etwas geändert hat.
    pub fn uebernimm_kontodaten(&self, anzeigename: &str, gruppen: &[Kennung]) -> Ergebnis<bool> {
        let mut akte = self.lies_konten()?.ok_or(Fehler::KontoFehlt)?;
        let konto = akte.konten.first_mut().ok_or(Fehler::KontoFehlt)?;
        let anzeigename = pruefe_name(anzeigename)?;
        if konto.anzeigename == anzeigename && konto.gruppen == gruppen {
            return Ok(false);
        }
        konto.anzeigename = anzeigename;
        konto.gruppen = gruppen.to_vec();
        self.lege_spielerkonto_ab(
            &toml::to_string(&akte).expect("Die Kontendatei ist immer schreibbar"),
        )?;
        Ok(true)
    }

    /// Die eigene Kontoakte, wie sie zum Server geht.
    pub fn spielerakte(&self) -> Ergebnis<String> {
        let datei = self.wurzel.join(SPIELERKONTO);
        std::fs::read_to_string(&datei).map_err(Fehler::datei(&datei))
    }

    /// Setzt nach „Passwort vergessen“ per Mail ein neues Passwort. Den
    /// Kontoschlüssel gibt das Reset-Fach; er muss zur Akte passen.
    pub fn setze_spielerpasswort_mit(
        &self,
        schluessel: Schluessel,
        neues: &str,
        jetzt: u64,
    ) -> Ergebnis<Spieleranmeldung> {
        schutz::pruefe_passwort(neues)?;
        let mut akte = self.lies_konten()?.ok_or(Fehler::SpielerOderPasswort)?;
        let kosten = akte.kosten;
        let konto = akte.konten.first_mut().ok_or(Fehler::SpielerOderPasswort)?;
        if konto.gesperrt {
            return Err(Fehler::KontoGesperrt);
        }
        konto.passwort = Some(Fach::neu(
            neues.as_bytes(),
            kosten,
            &schluessel,
            ZWECK_PASSWORT,
        )?);
        konto.start = None;
        konto.merken = None;
        konto.letzte_anmeldung = Some(jetzt);
        let anmeldung = konto.anmeldung(schluessel, false);
        self.schreibe_konten(&akte)?;
        Ok(anmeldung)
    }

    // ---------- Spielleitung ----------

    pub fn kontenstand(&self, jetzt: u64) -> Ergebnis<Kontenstand> {
        let akte = self
            .lies_konten()?
            .unwrap_or_else(|| Akte::neu(Kosten::STARK, Kosten::LEICHT));
        let mut konten: Vec<Kontoansicht> = akte.konten.iter().map(|k| k.ansicht(jetzt)).collect();
        konten.sort_by(|a, b| {
            a.geloescht
                .is_some()
                .cmp(&b.geloescht.is_some())
                .then_with(|| {
                    a.anzeigename
                        .to_lowercase()
                        .cmp(&b.anzeigename.to_lowercase())
                })
        });
        let spielleitung = self.spielleitung()?.map(|konto| Spielleitungsansicht {
            konto,
            gruppen: akte.spielleitung_gruppen.clone(),
        });
        Ok(Kontenstand {
            konten,
            gruppen: akte.gruppen,
            spielleitung,
        })
    }

    /// Legt ein Konto an und liefert das Startkennwort, nur dieses eine Mal.
    pub fn lege_konto_an(
        &self,
        name: &str,
        anzeigename: &str,
        gruppen: &[Kennung],
        jetzt: u64,
    ) -> Ergebnis<Startbrief> {
        self.lege_konto_an_mit(
            name,
            anzeigename,
            gruppen,
            jetzt,
            Kosten::STARK,
            Kosten::LEICHT,
        )
    }

    /// Wie [`Datenordner::lege_konto_an`]; die Kosten gelten nur, wenn die
    /// Kontendatei damit erst entsteht (für schnelle Prüfungen).
    pub fn lege_konto_an_mit(
        &self,
        name: &str,
        anzeigename: &str,
        gruppen: &[Kennung],
        jetzt: u64,
        kosten: Kosten,
        kosten_codes: Kosten,
    ) -> Ergebnis<Startbrief> {
        let mut akte = self
            .lies_konten()?
            .unwrap_or_else(|| Akte::neu(kosten, kosten_codes));
        let name = pruefe_name(name)?;
        if name.chars().any(char::is_whitespace) {
            return Err(Fehler::UngueltigeKennung {
                was: "Spielername (bitte ohne Leerzeichen)",
                wert: name,
            });
        }
        if akte.nach_name(&name).is_some() || self.ist_spielleitungsname(&name) {
            return Err(Fehler::KontoVorhanden(name));
        }
        let anzeigename = pruefe_name(if anzeigename.trim().is_empty() {
            &name
        } else {
            anzeigename
        })?;
        let gruppen = akte.pruefe_gruppen(gruppen)?;
        let schluessel = Schluessel::neu();
        let (start, code) = startkennwort(akte.kosten_codes, &schluessel, jetzt)?;
        let kennung = Kennung::neu();
        let paket = self.paketsiegel(&kennung, &schluessel);
        let einladung = Some(vermerk(&code, start.ablauf));
        let resetfach = Some(neues_resetfach(&schluessel));
        let konto = Konto {
            einladung,
            resetfach,
            paket,
            generation: 0,
            kennung,
            name,
            anzeigename,
            gruppen,
            email: None,
            gesperrt: false,
            geloescht: None,
            angelegt: jetzt,
            letzte_anmeldung: None,
            passwort: None,
            start: Some(start),
            zweifaktor: None,
            rueckhol: Vec::new(),
            merken: None,
        };
        let ansicht = konto.ansicht(jetzt);
        akte.konten.push(konto);
        self.schreibe_konten(&akte)?;
        Ok(Startbrief {
            konto: ansicht,
            startkennwort: code,
        })
    }

    pub fn aendere_konto(
        &self,
        kennung: &Kennung,
        anzeigename: &str,
        gruppen: &[Kennung],
    ) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        let gruppen = akte.pruefe_gruppen(gruppen)?;
        let anzeigename = pruefe_name(anzeigename)?;
        let konto = akte.konto(kennung)?;
        konto.anzeigename = anzeigename;
        konto.gruppen = gruppen;
        self.schreibe_konten(&akte)
    }

    /// Sperrt ein Konto oder gibt es wieder frei. Gesperrt gilt auch kein
    /// „Angemeldet bleiben“ mehr.
    pub fn sperre_konto(&self, kennung: &Kennung, gesperrt: bool) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        let konto = akte.konto(kennung)?;
        konto.gesperrt = gesperrt;
        konto.merken = None;
        self.schreibe_konten(&akte)
    }

    /// Zwangs-Reset durch die Spielleitung: Wirkt immer, auch wenn der
    /// Spieler Passwort, Authenticator-App und Rückhol-Codes verloren hat.
    /// Das Konto bekommt einen neuen Schlüssel und ein neues Startkennwort.
    pub fn setze_konto_zurueck(&self, kennung: &Kennung, jetzt: u64) -> Ergebnis<Startbrief> {
        let mut akte = self.konten_akte()?;
        let kosten = akte.kosten_codes;
        let schluessel = Schluessel::neu();
        let paket = self.paketsiegel(kennung, &schluessel);
        let konto = akte.konto(kennung)?;
        let (start, code) = startkennwort(kosten, &schluessel, jetzt)?;
        konto.einladung = Some(vermerk(&code, start.ablauf));
        konto.resetfach = Some(neues_resetfach(&schluessel));
        konto.paket = paket;
        konto.generation += 1;
        konto.passwort = None;
        konto.start = Some(start);
        konto.zweifaktor = None;
        konto.rueckhol.clear();
        konto.merken = None;
        let ansicht = konto.ansicht(jetzt);
        self.schreibe_konten(&akte)?;
        Ok(Startbrief {
            konto: ansicht,
            startkennwort: code,
        })
    }

    /// Legt ein Konto in den Papierkorb. Es meldet sich nicht mehr an, und
    /// sein Name wird frei. Freigaben für das Konto bleiben stehen.
    pub fn loesche_konto(&self, kennung: &Kennung, jetzt: u64) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        let konto = akte.konto(kennung)?;
        konto.geloescht = Some(jetzt);
        konto.merken = None;
        self.schreibe_konten(&akte)
    }

    pub fn stelle_konto_wieder_her(&self, kennung: &Kennung) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        let name = akte.konto(kennung)?.name.clone();
        if akte.nach_name(&name).is_some() || self.ist_spielleitungsname(&name) {
            return Err(Fehler::KontoVorhanden(name));
        }
        akte.konto(kennung)?.geloescht = None;
        self.schreibe_konten(&akte)
    }

    /// Löscht ein Konto aus dem Papierkorb endgültig.
    pub fn loesche_konto_endgueltig(&self, kennung: &Kennung) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        let vorher = akte.konten.len();
        akte.konten
            .retain(|k| !(&k.kennung == kennung && k.geloescht.is_some()));
        if akte.konten.len() == vorher {
            return Err(Fehler::KontoFehlt);
        }
        akte.merke_geloescht(kennung);
        self.schreibe_konten(&akte)
    }

    /// Ein Konto, das es nur noch auf dem Server gibt, soll dort weg. Hier
    /// bekannte Konten gehen nur über den Papierkorb.
    pub fn loesche_serverkonto(&self, kennung: &Kennung) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        if let Some(k) = akte.konten.iter().find(|k| &k.kennung == kennung) {
            return Err(Fehler::KontoVorhanden(k.name.clone()));
        }
        akte.merke_geloescht(kennung);
        self.schreibe_konten(&akte)
    }

    /// Ob es das Konto hier gibt, auch im Papierkorb.
    pub fn kennt_konto(&self, kennung: &Kennung) -> bool {
        self.lies_konten().ok().flatten().is_some_and(|a| a.konten.iter().any(|k| &k.kennung == kennung))
    }

    /// Die endgültig gelöschten Konten, wie sie zum Server gehen.
    pub fn geloeschte_konten(&self) -> Ergebnis<Vec<String>> {
        Ok(self.lies_konten()?.map(|a| a.geloeschte.iter().map(|k| k.to_string()).collect()).unwrap_or_default())
    }

    pub fn lege_gruppe_an(&self, name: &str) -> Ergebnis<Gruppe> {
        let mut akte = self.konten_akte()?;
        let gruppe = Gruppe {
            kennung: Kennung::neu(),
            name: pruefe_name(name)?,
        };
        akte.gruppen.push(gruppe.clone());
        self.schreibe_konten(&akte)?;
        Ok(gruppe)
    }

    pub fn benenne_gruppe_um(&self, kennung: &Kennung, name: &str) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        let name = pruefe_name(name)?;
        akte.gruppen
            .iter_mut()
            .find(|g| &g.kennung == kennung)
            .ok_or(Fehler::GruppeFehlt)?
            .name = name;
        self.schreibe_konten(&akte)
    }

    /// Entfernt eine Gruppe; ihre Mitglieder bleiben, nur ohne sie.
    pub fn loesche_gruppe(&self, kennung: &Kennung) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        if !akte.gruppen.iter().any(|g| &g.kennung == kennung) {
            return Err(Fehler::GruppeFehlt);
        }
        akte.entferne_gruppen(std::slice::from_ref(kennung));
        self.schreibe_konten(&akte)
    }

    /// Ob ein Spielerkonto diesen Namen trägt (ohne Papierkorb).
    pub(crate) fn ist_spielername(&self, name: &str) -> bool {
        self.lies_konten()
            .ok()
            .flatten()
            .is_some_and(|mut a| a.nach_name(name).is_some())
    }

    /// Die Gruppen, in denen die Spielleitung als Spieler steht.
    pub fn setze_spielleitungsgruppen(&self, gruppen: &[Kennung]) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        akte.spielleitung_gruppen = akte.pruefe_gruppen(gruppen)?;
        self.schreibe_konten(&akte)
    }

    /// Wie ein Ziel der Spieleransicht das Wiki sieht, und wie es heißt.
    /// Für eine Gruppe schaut ein gedachter Spieler, der sonst nichts hat.
    pub fn betrachter_als(&self, ziel: &Ansichtsziel) -> Ergebnis<(Betrachter, String)> {
        let akte = self.konten_akte()?;
        Ok(match ziel {
            Ansichtsziel::Ich => {
                let konto = self.spielleitung()?.ok_or(Fehler::SchutzFehlt)?;
                let kennung = self.spielleitungskennung()?;
                (
                    Betrachter::Spieler {
                        konto: kennung,
                        gruppen: akte.spielleitung_gruppen.clone(),
                    },
                    konto.anzeigename,
                )
            }
            Ansichtsziel::Konto(k) => {
                let konto = akte
                    .konten
                    .iter()
                    .find(|x| &x.kennung == k && x.geloescht.is_none())
                    .ok_or(Fehler::KontoFehlt)?;
                (
                    Betrachter::Spieler {
                        konto: konto.kennung.clone(),
                        gruppen: konto.gruppen.clone(),
                    },
                    konto.anzeigename.clone(),
                )
            }
            Ansichtsziel::Gruppe(g) => {
                let gruppe = akte
                    .gruppen
                    .iter()
                    .find(|x| &x.kennung == g)
                    .ok_or(Fehler::GruppeFehlt)?;
                (
                    Betrachter::Spieler {
                        konto: Kennung::neu(),
                        gruppen: vec![g.clone()],
                    },
                    gruppe.name.clone(),
                )
            }
        })
    }

    // ---------- Spieler ----------

    /// Meldet einen Spieler an. Beim ersten Mal ist `passwort` das
    /// Startkennwort und `neues` das eigene Passwort, das ab jetzt gilt.
    /// `zweiter` ist der Code der Authenticator-App oder ein Rückhol-Code.
    pub fn melde_spieler_an(
        &self,
        name: &str,
        passwort: &str,
        zweiter: Option<&str>,
        neues: Option<&str>,
        jetzt: u64,
    ) -> Ergebnis<Spieleranmeldung> {
        let mut akte = self.lies_konten()?.ok_or(Fehler::SpielerOderPasswort)?;
        let anmeldung = akte.melde_an(name, passwort, zweiter, neues, jetzt)?;
        self.schreibe_konten(&akte)?;
        Ok(anmeldung)
    }

    /// Passwort vergessen: Ein Rückhol-Code setzt ein neues Passwort. Ist die
    /// Authenticator-App eingerichtet, muss auch ihr Code stimmen.
    pub fn spieler_passwort_vergessen(
        &self,
        name: &str,
        rueckholcode: &str,
        code: Option<&str>,
        neues: &str,
        jetzt: u64,
    ) -> Ergebnis<Spieleranmeldung> {
        let mut akte = self.lies_konten()?.ok_or(Fehler::SpielerOderPasswort)?;
        let (kosten, kosten_codes) = (akte.kosten, akte.kosten_codes);
        let konto = akte.nach_name(name).ok_or(Fehler::SpielerOderPasswort)?;
        let (stelle, schluessel) = konto
            .oeffne_mit_rueckholcode(rueckholcode, kosten_codes)
            .ok_or(Fehler::FalscherCode)?;
        if konto.gesperrt {
            return Err(Fehler::KontoGesperrt);
        }
        if let Some(mut geheimnis) = konto.totp_geheimnis(&schluessel)? {
            let eingabe = schutz::saeubere(code.unwrap_or_default());
            let bisher = konto
                .zweifaktor
                .as_ref()
                .map(|z| z.letzter_schritt)
                .unwrap_or(0);
            let schritt = if eingabe.is_empty() {
                None
            } else {
                schutz::pruefe_totp(&geheimnis, &eingabe, jetzt, bisher)
            };
            geheimnis.zeroize();
            if eingabe.is_empty() {
                return Err(Fehler::CodeNoetig);
            }
            let schritt = schritt.ok_or(Fehler::FalscherCode)?;
            if let Some(z) = konto.zweifaktor.as_mut() {
                z.letzter_schritt = schritt;
            }
        }
        schutz::pruefe_passwort(neues)?;
        konto.passwort = Some(Fach::neu(
            neues.as_bytes(),
            kosten,
            &schluessel,
            ZWECK_PASSWORT,
        )?);
        konto.rueckhol.remove(stelle);
        konto.merken = None;
        konto.letzte_anmeldung = Some(jetzt);
        let anmeldung = konto.anmeldung(schluessel, true);
        self.schreibe_konten(&akte)?;
        Ok(anmeldung)
    }

    fn mit_passwort(&self, konto: &Kennung, passwort: &str) -> Ergebnis<(Akte, Schluessel)> {
        let mut akte = self.konten_akte()?;
        let kosten = akte.kosten;
        let k = akte.konto(konto)?;
        let s = k
            .passwort
            .as_ref()
            .and_then(|f| f.oeffne(passwort.as_bytes(), kosten, ZWECK_PASSWORT))
            .ok_or(Fehler::FalschesPasswort)?;
        Ok((akte, s))
    }

    pub fn aendere_spielerpasswort(
        &self,
        konto: &Kennung,
        altes: &str,
        neues: &str,
    ) -> Ergebnis<()> {
        let (mut akte, schluessel) = self.mit_passwort(konto, altes)?;
        schutz::pruefe_passwort(neues)?;
        let kosten = akte.kosten;
        let k = akte.konto(konto)?;
        k.passwort = Some(Fach::neu(
            neues.as_bytes(),
            kosten,
            &schluessel,
            ZWECK_PASSWORT,
        )?);
        k.merken = None;
        self.schreibe_konten(&akte)
    }

    pub fn eigenes_konto(&self, konto: &Kennung) -> Ergebnis<Eigenes> {
        let mut akte = self.konten_akte()?;
        let k = akte.konto(konto)?;
        Ok(Eigenes {
            name: k.name.clone(),
            anzeigename: k.anzeigename.clone(),
            email: k.email.clone(),
            zweifaktor: k.zweifaktor.is_some(),
            rueckhol_codes: k.rueckhol.len(),
        })
    }

    /// Hinterlegt eine E-Mail-Adresse oder entfernt sie (leer). Verschickt
    /// wird darüber erst mit dem Vermittlungsdienst (Schritt 12).
    pub fn setze_spieler_email(&self, konto: &Kennung, email: &str) -> Ergebnis<()> {
        let mut akte = self.konten_akte()?;
        let email = if email.trim().is_empty() {
            None
        } else {
            Some(pruefe_email(email)?)
        };
        akte.konto(konto)?.email = email;
        self.schreibe_konten(&akte)
    }

    pub fn beginne_spieler_zweifaktor(
        &self,
        konto: &Kennung,
    ) -> Ergebnis<(Vec<u8>, Zweifaktorentwurf)> {
        let mut akte = self.konten_akte()?;
        let name = akte.konto(konto)?.name.clone();
        let geheimnis: [u8; 20] = krypto::zufall();
        Ok((geheimnis.to_vec(), schutz::entwurf_fuer(&geheimnis, &name)?))
    }

    /// Schaltet die Authenticator-App ein, sobald ihr Code stimmt, und
    /// liefert zehn neue Rückhol-Codes. Sie sind nur jetzt zu sehen.
    pub fn bestaetige_spieler_zweifaktor(
        &self,
        konto: &Kennung,
        schluessel: &Schluessel,
        geheimnis: &[u8],
        code: &str,
        jetzt: u64,
    ) -> Ergebnis<Vec<String>> {
        let mut akte = self.konten_akte()?;
        let schritt = schutz::pruefe_totp(geheimnis, &schutz::saeubere(code), jetzt, 0)
            .ok_or(Fehler::FalscherCode)?;
        let (faecher, codes) = akte.neue_rueckholcodes(schluessel)?;
        let k = akte.konto(konto)?;
        // Nur der eigene Schlüssel darf den zweiten Faktor einrichten.
        let passt = k.passwort.is_some();
        if !passt {
            return Err(Fehler::KontoFehlt);
        }
        k.zweifaktor = Some(Zweifaktor {
            geheimnis: schutz::hex(&krypto::versiegle(schluessel, geheimnis, ZWECK_TOTP)),
            letzter_schritt: schritt,
        });
        k.rueckhol = faecher;
        k.merken = None;
        self.schreibe_konten(&akte)?;
        Ok(codes)
    }

    /// Schaltet die Authenticator-App ab; die Rückhol-Codes fallen mit weg.
    pub fn entferne_spieler_zweifaktor(&self, konto: &Kennung, passwort: &str) -> Ergebnis<()> {
        let (mut akte, _) = self.mit_passwort(konto, passwort)?;
        let k = akte.konto(konto)?;
        k.zweifaktor = None;
        k.rueckhol.clear();
        self.schreibe_konten(&akte)
    }

    /// Angemeldet bleiben für Spieler: ein Merkzettel mit dem Kontoschlüssel,
    /// den die Hülle nur vom Betriebssystem verschlossen ablegt.
    pub fn merke_spieler(
        &self,
        anmeldung: &Spieleranmeldung,
        jetzt: u64,
    ) -> Ergebnis<(Vec<u8>, u64)> {
        let mut akte = self.konten_akte()?;
        let k = akte.konto(&anmeldung.konto)?;
        let gilt = |m: &Merken| {
            schutz::aus_hex(&m.siegel)
                .and_then(|s| krypto::entsiegle(&anmeldung.schluessel, &s, ZWECK_MERKEN))
                .is_some_and(|x| x == m.kennung.as_bytes())
        };
        let kennung = match &k.merken {
            Some(m) if gilt(m) => m.kennung.clone(),
            _ => {
                let kennung = schutz::hex(&krypto::zufall::<16>());
                k.merken = Some(Merken {
                    siegel: schutz::hex(&krypto::versiegle(
                        &anmeldung.schluessel,
                        kennung.as_bytes(),
                        ZWECK_MERKEN,
                    )),
                    kennung: kennung.clone(),
                });
                kennung
            }
        };
        self.schreibe_konten(&akte)?;
        let ablauf = jetzt + MERKEN_TAGE * TAG_SEKUNDEN;
        let zettel = Merkzettel {
            formatversion: FORMATVERSION,
            konto: anmeldung.konto.to_string(),
            kennung,
            schluessel: schutz::hex(anmeldung.schluessel.bytes()),
            ausgestellt: jetzt,
            ablauf,
        };
        Ok((
            serde_json::to_vec(&zettel).expect("Ein Merkzettel ist immer schreibbar"),
            ablauf,
        ))
    }

    /// Meldet mit einem Merkzettel an. Ein gesperrtes, gelöschtes oder
    /// zurückgesetztes Konto kommt so nicht hinein.
    pub fn melde_spieler_an_gemerkt(
        &self,
        zettel: &[u8],
        jetzt: u64,
    ) -> Ergebnis<(Spieleranmeldung, u64)> {
        let mut akte = self.lies_konten()?.ok_or(Fehler::Gesperrt)?;
        let zettel: Merkzettel = serde_json::from_slice(zettel).map_err(|_| Fehler::Gesperrt)?;
        let konto = Kennung::parse(&zettel.konto).map_err(|_| Fehler::Gesperrt)?;
        let k = akte.konto(&konto).map_err(|_| Fehler::Gesperrt)?;
        if k.gesperrt || k.geloescht.is_some() {
            return Err(Fehler::Gesperrt);
        }
        let merken = k.merken.as_ref().ok_or(Fehler::Gesperrt)?;
        let zeit_passt = jetzt < zettel.ablauf
            && jetzt + TAG_SEKUNDEN >= zettel.ausgestellt
            && zettel.ablauf <= zettel.ausgestellt + MERKEN_TAGE * TAG_SEKUNDEN;
        if zettel.formatversion > FORMATVERSION
            || !zeit_passt
            || !bool::from(zettel.kennung.as_bytes().ct_eq(merken.kennung.as_bytes()))
        {
            return Err(Fehler::Gesperrt);
        }
        let schluessel =
            kontoschluessel_aus(&mut schutz::aus_hex(&zettel.schluessel).ok_or(Fehler::Gesperrt)?)
                .ok_or(Fehler::Gesperrt)?;
        let passt = schutz::aus_hex(&merken.siegel)
            .and_then(|s| krypto::entsiegle(&schluessel, &s, ZWECK_MERKEN))
            .is_some_and(|x| x == merken.kennung.as_bytes());
        if !passt {
            return Err(Fehler::Gesperrt);
        }
        k.letzte_anmeldung = Some(jetzt);
        let anmeldung = k.anmeldung(schluessel, false);
        self.schreibe_konten(&akte)?;
        Ok((anmeldung, zettel.ablauf))
    }

    /// Ob ein angemeldeter Spieler noch hinein darf (nicht gesperrt, nicht
    /// gelöscht) und mit welchen Gruppen.
    pub fn spieler_darf(&self, konto: &Kennung) -> Option<Vec<Kennung>> {
        let akte = self.lies_konten().ok().flatten()?;
        akte.konten
            .into_iter()
            .find(|k| &k.kennung == konto && !k.gesperrt && k.geloescht.is_none())
            .map(|k| k.gruppen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schutz::totp;

    const JETZT: u64 = 1_800_000_000;

    fn ordner() -> (tempfile::TempDir, Datenordner) {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        (tmp, daten)
    }

    fn lege_an(daten: &Datenordner, name: &str) -> Startbrief {
        daten
            .lege_konto_an_mit(name, "", &[], JETZT, Kosten::PROBE, Kosten::PROBE)
            .unwrap()
    }

    /// Ein Gerät mit altem Stand hebt keine Sperre auf und verliert kein
    /// Konto, gleich welche der beiden Dateien die neuere ist.
    #[test]
    fn kontendateien_zweier_geraete_werden_vereint() {
        for hier_gilt in [false, true] {
            let ((_t1, haupt), (_t2, zweit)) = (ordner(), ordner());
            let runde = haupt.lege_gruppe_an("Runde").unwrap().kennung;
            let alte = haupt.lege_gruppe_an("Alte Runde").unwrap().kennung;
            let k = |n: &str| lege_an(&haupt, n).konto.kennung;
            let (bena, cora, dora, emil) = (k("bena"), k("cora"), k("dora"), k("emil"));
            haupt.aendere_konto(&bena, "Bena", std::slice::from_ref(&runde)).unwrap();
            haupt.aendere_konto(&dora, "Dora", std::slice::from_ref(&alte)).unwrap();
            let kopie = || std::fs::read(haupt.konten_datei()).unwrap();
            std::fs::write(zweit.konten_datei(), kopie()).unwrap();

            // Am Haupt-PC: gesperrt, aus der Gruppe, zurückgesetzt, gelöscht, neu.
            haupt.loesche_gruppe(&alte).unwrap();
            haupt.sperre_konto(&cora, true).unwrap();
            haupt.aendere_konto(&bena, "Bena", &[]).unwrap();
            haupt.setze_konto_zurueck(&dora, JETZT).unwrap();
            haupt.loesche_konto(&emil, JETZT).unwrap();
            haupt.loesche_konto_endgueltig(&emil).unwrap();
            let neu = k("Fred");
            // Der Zweit-PC weiß davon nichts und legt selbst etwas an.
            let hier = lege_an(&zweit, "fred").konto.kennung;
            zweit.lege_gruppe_an("Nur hier").unwrap();

            assert!(vereine_kontendatei(&zweit.konten_datei(), &kopie(), hier_gilt).unwrap());
            let a = zweit.konten_akte().unwrap();
            let konto = |k: &Kennung| a.konten.iter().find(|x| &x.kennung == k);
            assert!(konto(&cora).unwrap().gesperrt, "die Sperre bleibt");
            assert!(konto(&bena).unwrap().gruppen.is_empty(), "nicht zurück in die Gruppe");
            assert_eq!(konto(&dora).unwrap().generation, 1, "der Zwangs-Reset gilt");
            assert!(konto(&emil).is_none() && a.geloeschte.contains(&emil));
            let namen: std::collections::BTreeSet<String> = [&neu, &hier].iter().map(|k| konto(k).unwrap().name.to_lowercase()).collect();
            assert_eq!(namen.len(), 2, "beide neuen Konten sind da, mit eigenem Namen");
            assert_eq!(a.gruppen.iter().map(|g| g.name.as_str()).collect::<std::collections::BTreeSet<_>>(), ["Nur hier", "Runde"].into(), "die gelöschte Gruppe bleibt weg");
            assert!(konto(&dora).unwrap().gruppen.is_empty(), "und niemand ist noch darin");
            assert_eq!(zweit.geloeschte_konten().unwrap(), [emil.to_string()]);
            // Unlesbares lässt die Datei, wie sie ist.
            assert!(!vereine_kontendatei(&zweit.konten_datei(), b"kaputt = ", hier_gilt).unwrap());
        }
    }

    #[test]
    fn ein_konto_vom_server_loescht_man_nur_wenn_es_hier_keines_ist() {
        let (_t, daten) = ordner();
        let bena = lege_an(&daten, "bena").konto.kennung;
        assert!(daten.loesche_serverkonto(&bena).is_err());
        let fremd = Kennung::neu();
        daten.loesche_serverkonto(&fremd).unwrap();
        daten.loesche_serverkonto(&fremd).unwrap();
        assert_eq!(daten.geloeschte_konten().unwrap(), [fremd.to_string()]);
    }

    fn code_zu(geheimnis: &[u8], zeit: u64) -> String {
        format!("{:06}", totp(geheimnis, zeit / 30))
    }

    /// Legt ein Konto an, wählt das Passwort und schaltet Zwei-Faktor ein.
    fn mit_zweifaktor(daten: &Datenordner) -> (Kennung, Vec<u8>, Vec<String>) {
        let brief = lege_an(daten, "bena");
        let a = daten
            .melde_spieler_an(
                "bena",
                &brief.startkennwort,
                None,
                Some("Mein Passwort 1"),
                JETZT,
            )
            .unwrap();
        let (geheimnis, _) = daten.beginne_spieler_zweifaktor(&a.konto).unwrap();
        let codes = daten
            .bestaetige_spieler_zweifaktor(
                &a.konto,
                &a.schluessel,
                &geheimnis,
                &code_zu(&geheimnis, JETZT),
                JETZT,
            )
            .unwrap();
        (a.konto, geheimnis, codes)
    }

    #[test]
    fn das_startkennwort_gilt_genau_einmal_und_verlangt_ein_eigenes_passwort() {
        let (_t, daten) = ordner();
        let brief = lege_an(&daten, "Bena");
        assert_eq!(brief.konto.status, "wartet");
        assert!(matches!(
            daten.melde_spieler_an("bena", &brief.startkennwort, None, None, JETZT),
            Err(Fehler::NeuesPasswortNoetig)
        ));
        assert!(matches!(
            daten.melde_spieler_an("bena", &brief.startkennwort, None, Some("kurz"), JETZT),
            Err(Fehler::PasswortZuKurz(_))
        ));
        // Groß und klein, Striche und Leerzeichen im Startkennwort zählen nicht.
        let klein = brief.startkennwort.to_lowercase().replace('-', " ");
        let a = daten
            .melde_spieler_an("BENA", &klein, None, Some("Mein Passwort 1"), JETZT + 10)
            .unwrap();
        assert_eq!(a.name, "Bena");
        assert!(
            matches!(
                daten.melde_spieler_an(
                    "bena",
                    &brief.startkennwort,
                    None,
                    Some("Noch eines 22"),
                    JETZT + 20
                ),
                Err(Fehler::SpielerOderPasswort)
            ),
            "das Startkennwort gilt nicht zweimal"
        );
        assert!(
            daten
                .melde_spieler_an("bena", "Mein Passwort 1", None, None, JETZT + 30)
                .is_ok()
        );
        assert!(
            matches!(
                daten.melde_spieler_an("bena", "", None, None, JETZT),
                Err(Fehler::SpielerOderPasswort)
            ),
            "ohne Passwort kommt niemand hinein"
        );
        assert!(matches!(
            daten.melde_spieler_an("niemand", "Mein Passwort 1", None, None, JETZT),
            Err(Fehler::SpielerOderPasswort)
        ));
        let stand = daten.kontenstand(JETZT + 40).unwrap();
        assert_eq!(stand.konten[0].status, "aktiv");
        assert_eq!(stand.konten[0].letzte_anmeldung, Some(JETZT + 30));
    }

    #[test]
    fn ein_startkennwort_laeuft_nach_sieben_tagen_ab() {
        let (_t, daten) = ordner();
        let brief = lege_an(&daten, "carl");
        let spaeter = JETZT + STARTKENNWORT_TAGE * TAG_SEKUNDEN;
        assert!(matches!(
            daten.melde_spieler_an(
                "carl",
                &brief.startkennwort,
                None,
                Some("Mein Passwort 1"),
                spaeter
            ),
            Err(Fehler::StartkennwortAbgelaufen)
        ));
        assert_eq!(
            daten.kontenstand(spaeter).unwrap().konten[0].status,
            "abgelaufen"
        );
    }

    #[test]
    fn zwei_faktor_braucht_einen_gueltigen_code_der_nicht_zweimal_gilt() {
        let (_t, daten) = ordner();
        let (_konto, geheimnis, codes) = mit_zweifaktor(&daten);
        assert_eq!(codes.len(), 10);
        let spaeter = JETZT + 300;
        assert!(matches!(
            daten.melde_spieler_an("bena", "Mein Passwort 1", None, None, spaeter),
            Err(Fehler::CodeNoetig)
        ));
        assert!(
            matches!(
                daten.melde_spieler_an("bena", "Mein Passwort 1", Some("000000"), None, spaeter),
                Err(Fehler::FalscherCode)
            ) || code_zu(&geheimnis, spaeter) == "000000"
        );
        let code = code_zu(&geheimnis, spaeter);
        assert!(
            daten
                .melde_spieler_an("bena", "Mein Passwort 1", Some(&code), None, spaeter)
                .is_ok()
        );
        assert!(
            matches!(
                daten.melde_spieler_an("bena", "Mein Passwort 1", Some(&code), None, spaeter + 1),
                Err(Fehler::FalscherCode)
            ),
            "derselbe Code gilt nicht zweimal"
        );
    }

    #[test]
    fn jeder_rueckhol_code_gilt_genau_einmal() {
        let (_t, daten) = ordner();
        let (_konto, _g, codes) = mit_zweifaktor(&daten);
        let a = daten
            .melde_spieler_an(
                "bena",
                "Mein Passwort 1",
                Some(&codes[0]),
                None,
                JETZT + 100,
            )
            .unwrap();
        assert!(a.rueckholcode_benutzt);
        assert!(matches!(
            daten.melde_spieler_an(
                "bena",
                "Mein Passwort 1",
                Some(&codes[0]),
                None,
                JETZT + 200
            ),
            Err(Fehler::FalscherCode)
        ));
        // Passwort vergessen: ein zweiter Rückhol-Code ersetzt den App-Code nicht.
        assert!(matches!(
            daten.spieler_passwort_vergessen(
                "bena",
                &codes[1],
                None,
                "Ganz neues PW 9",
                JETZT + 300
            ),
            Err(Fehler::CodeNoetig)
        ));
        assert_eq!(
            daten.kontenstand(JETZT).unwrap().konten[0].rueckhol_codes,
            9
        );
    }

    #[test]
    fn passwort_vergessen_mit_rueckhol_code_ohne_zwei_faktor_app() {
        let (_t, daten) = ordner();
        let (konto, geheimnis, codes) = mit_zweifaktor(&daten);
        let zeit = JETZT + 600;
        let a = daten
            .spieler_passwort_vergessen(
                "bena",
                &codes[2],
                Some(&code_zu(&geheimnis, zeit)),
                "Ganz neues PW 9",
                zeit,
            )
            .unwrap();
        assert_eq!(a.konto, konto);
        assert!(matches!(
            daten.melde_spieler_an("bena", "Mein Passwort 1", Some(&codes[3]), None, zeit + 60),
            Err(Fehler::SpielerOderPasswort)
        ));
        assert!(
            daten
                .melde_spieler_an("bena", "Ganz neues PW 9", Some(&codes[3]), None, zeit + 60)
                .is_ok()
        );
    }

    #[test]
    fn ein_gesperrtes_konto_kommt_nicht_hinein_auch_nicht_gemerkt() {
        let (_t, daten) = ordner();
        let brief = lege_an(&daten, "dora");
        let a = daten
            .melde_spieler_an(
                "dora",
                &brief.startkennwort,
                None,
                Some("Mein Passwort 1"),
                JETZT,
            )
            .unwrap();
        let (zettel, _) = daten.merke_spieler(&a, JETZT).unwrap();
        assert!(
            daten.melde_spieler_an_gemerkt(&zettel, JETZT + 60).is_ok(),
            "der Merkzettel gilt"
        );
        daten.sperre_konto(&a.konto, true).unwrap();
        assert!(matches!(
            daten.melde_spieler_an_gemerkt(&zettel, JETZT + 120),
            Err(Fehler::Gesperrt)
        ));
        assert!(matches!(
            daten.melde_spieler_an("dora", "Mein Passwort 1", None, None, JETZT + 120),
            Err(Fehler::KontoGesperrt)
        ));
        assert_eq!(daten.spieler_darf(&a.konto), None);
        daten.sperre_konto(&a.konto, false).unwrap();
        assert!(
            matches!(
                daten.melde_spieler_an_gemerkt(&zettel, JETZT + 180),
                Err(Fehler::Gesperrt)
            ),
            "nach dem Sperren gilt der alte Zettel nie wieder"
        );
        assert!(
            daten
                .melde_spieler_an("dora", "Mein Passwort 1", None, None, JETZT + 180)
                .is_ok()
        );
    }

    #[test]
    fn der_zwangs_reset_wirkt_immer_und_entfernt_zwei_faktor() {
        let (_t, daten) = ordner();
        let (konto, _g, codes) = mit_zweifaktor(&daten);
        let brief = daten.setze_konto_zurueck(&konto, JETZT + 1000).unwrap();
        assert_eq!(brief.konto.status, "wartet");
        assert!(!brief.konto.zweifaktor);
        assert_eq!(brief.konto.rueckhol_codes, 0);
        assert!(matches!(
            daten.melde_spieler_an(
                "bena",
                "Mein Passwort 1",
                Some(&codes[0]),
                None,
                JETZT + 1100
            ),
            Err(Fehler::SpielerOderPasswort)
        ));
        let a = daten
            .melde_spieler_an(
                "bena",
                &brief.startkennwort,
                None,
                Some("Wieder drin 123"),
                JETZT + 1100,
            )
            .unwrap();
        assert_eq!(a.konto, konto, "dasselbe Konto, nur neu eingerichtet");
        assert!(
            daten
                .melde_spieler_an("bena", "Wieder drin 123", None, None, JETZT + 1200)
                .is_ok(),
            "ohne zweiten Faktor"
        );
    }

    #[test]
    fn in_keiner_datei_steht_ein_passwort_oder_geheimnis_im_klartext() {
        let (tmp, daten) = ordner();
        let (konto, geheimnis, codes) = mit_zweifaktor(&daten);
        daten
            .setze_spieler_email(&konto, "bena@example.org")
            .unwrap();
        let brief = lege_an(&daten, "emil");
        let verboten: Vec<Vec<u8>> = vec![
            b"Mein Passwort 1".to_vec(),
            schutz::hex(&geheimnis).into_bytes(),
            geheimnis.clone(),
            crate::schutz::in_gruppen(&schutz::saeubere(&brief.startkennwort), "").into_bytes(),
            brief.startkennwort.clone().into_bytes(),
            schutz::saeubere(&codes[0]).into_bytes(),
            codes[0].clone().into_bytes(),
        ];
        let mut gelesen = 0;
        let mut offen = vec![tmp.path().to_path_buf()];
        while let Some(ordner) = offen.pop() {
            for e in std::fs::read_dir(&ordner).unwrap().flatten() {
                let pfad = e.path();
                if pfad.is_dir() {
                    offen.push(pfad);
                    continue;
                }
                let bytes = std::fs::read(&pfad).unwrap();
                gelesen += 1;
                for v in &verboten {
                    assert!(
                        !bytes.windows(v.len()).any(|w| w == v.as_slice()),
                        "{} enthält ein Geheimnis",
                        pfad.display()
                    );
                }
            }
        }
        assert!(gelesen >= 1);
    }

    #[test]
    fn geloeschte_konten_liegen_im_papierkorb_und_geben_den_namen_frei() {
        let (_t, daten) = ordner();
        let brief = lege_an(&daten, "fritz");
        daten.loesche_konto(&brief.konto.kennung, JETZT).unwrap();
        assert!(matches!(
            daten.melde_spieler_an(
                "fritz",
                &brief.startkennwort,
                None,
                Some("Mein Passwort 1"),
                JETZT
            ),
            Err(Fehler::SpielerOderPasswort)
        ));
        let stand = daten.kontenstand(JETZT).unwrap();
        assert_eq!(stand.konten[0].geloescht, Some(JETZT));
        let zweiter = lege_an(&daten, "Fritz");
        assert!(
            matches!(
                daten.stelle_konto_wieder_her(&brief.konto.kennung),
                Err(Fehler::KontoVorhanden(_))
            ),
            "der Name ist wieder vergeben"
        );
        daten.loesche_konto(&zweiter.konto.kennung, JETZT).unwrap();
        daten.stelle_konto_wieder_her(&brief.konto.kennung).unwrap();
        daten
            .loesche_konto_endgueltig(&zweiter.konto.kennung)
            .unwrap();
        assert!(
            matches!(
                daten.loesche_konto_endgueltig(&brief.konto.kennung),
                Err(Fehler::KontoFehlt)
            ),
            "nur aus dem Papierkorb"
        );
        assert_eq!(daten.kontenstand(JETZT).unwrap().konten.len(), 1);
    }

    #[test]
    fn gruppen_entstehen_nur_von_hand() {
        let (_t, daten) = ordner();
        let brief = lege_an(&daten, "gina");
        assert!(
            daten.kontenstand(JETZT).unwrap().gruppen.is_empty(),
            "keine Gruppe von selbst"
        );
        let g = daten.lege_gruppe_an("Runde Dienstag").unwrap();
        daten
            .aendere_konto(
                &brief.konto.kennung,
                "Gina die Kühne",
                &[g.kennung.clone(), g.kennung.clone()],
            )
            .unwrap();
        assert_eq!(
            daten.spieler_darf(&brief.konto.kennung),
            Some(vec![g.kennung.clone()])
        );
        assert!(matches!(
            daten.aendere_konto(&brief.konto.kennung, "Gina", &[Kennung::neu()]),
            Err(Fehler::GruppeFehlt)
        ));
        daten.loesche_gruppe(&g.kennung).unwrap();
        assert_eq!(daten.spieler_darf(&brief.konto.kennung), Some(vec![]));
    }

    #[test]
    fn e_mail_wird_geprueft_und_ist_nur_als_vorhanden_sichtbar() {
        let (_t, daten) = ordner();
        let brief = lege_an(&daten, "hans");
        for falsch in ["hans", "hans@", "@x.de", "hans@x", "a b@x.de", "a@x.de."] {
            assert!(
                matches!(
                    daten.setze_spieler_email(&brief.konto.kennung, falsch),
                    Err(Fehler::UngueltigeEmail(_))
                ),
                "{falsch}"
            );
        }
        daten
            .setze_spieler_email(&brief.konto.kennung, " hans@example.org ")
            .unwrap();
        assert!(daten.kontenstand(JETZT).unwrap().konten[0].email);
        assert_eq!(
            daten
                .eigenes_konto(&brief.konto.kennung)
                .unwrap()
                .email
                .as_deref(),
            Some("hans@example.org")
        );
        daten.setze_spieler_email(&brief.konto.kennung, "").unwrap();
        assert!(!daten.kontenstand(JETZT).unwrap().konten[0].email);
    }

    #[test]
    fn in_einer_verschluesselten_welt_sind_die_konten_verschluesselt() {
        let (tmp, daten) = ordner();
        let (anmeldung, _) = daten
            .richte_schutz_ein_mit("Rabe mit Krone 1252", Kosten::PROBE, Kosten::PROBE)
            .unwrap();
        daten.schliesse_auf(&anmeldung);
        daten
            .setze_verschluesselung(&anmeldung, true, &mut |_, _| {})
            .unwrap();
        let brief = lege_an(&daten, "ida");
        daten
            .setze_spieler_email(&brief.konto.kennung, "ida@example.org")
            .unwrap();
        let roh = std::fs::read(tmp.path().join(DATEI)).unwrap();
        assert!(krypto::ist_verschluesselt(&roh));
        assert!(!roh.windows(3).any(|w| w == b"ida"));
        daten.schliesse_ab();
        assert!(matches!(
            daten.melde_spieler_an(
                "ida",
                &brief.startkennwort,
                None,
                Some("Mein Passwort 1"),
                JETZT
            ),
            Err(Fehler::SpielerOhneSchluessel)
        ));
    }

    /// Schritt 9: Die Spielleitung hat einen Spielernamen, den kein Konto
    /// tragen kann, und schaut als sich selbst, als Spieler oder als Gruppe.
    #[test]
    fn die_spielleitung_hat_ein_eigenes_konto() {
        let (_tmp, daten) = ordner();
        assert!(
            daten.spielleitung().unwrap().is_none(),
            "ohne Admin-Schutz gibt es keine Spielleitung"
        );
        let (anmeldung, _) = daten
            .richte_schutz_ein_mit("Rabe mit Krone 1252", Kosten::PROBE, Kosten::PROBE)
            .unwrap();
        daten.schliesse_auf(&anmeldung);
        let sl = daten.spielleitung().unwrap().unwrap();
        assert_eq!(
            (sl.name.as_str(), sl.eigener_name),
            (crate::schutz::SPIELLEITUNG_NAME, false)
        );
        assert!(daten.ist_spielleitungsname("ADMIN"));
        // Ein Spieler kann nicht heißen wie die Spielleitung, und umgekehrt.
        assert!(matches!(
            daten.lege_konto_an_mit("admin", "", &[], JETZT, Kosten::PROBE, Kosten::PROBE),
            Err(Fehler::KontoVorhanden(_))
        ));
        let ida = lege_an(&daten, "ida");
        assert!(matches!(
            daten.benenne_spielleitung("Ida", ""),
            Err(Fehler::KontoVorhanden(_))
        ));
        assert!(matches!(
            daten.benenne_spielleitung("mit leer", ""),
            Err(Fehler::UngueltigeKennung { .. })
        ));
        let sl = daten.benenne_spielleitung("linus", "Linus").unwrap();
        assert_eq!(
            (sl.name.as_str(), sl.anzeigename.as_str(), sl.eigener_name),
            ("linus", "Linus", true)
        );
        assert!(daten.ist_spielleitungsname("Linus") && !daten.ist_spielleitungsname("admin"));
        assert!(matches!(
            daten.lege_konto_an_mit("LINUS", "", &[], JETZT, Kosten::PROBE, Kosten::PROBE),
            Err(Fehler::KontoVorhanden(_))
        ));
        // Das Passwort bleibt, wie es war.
        assert!(daten.melde_an("Rabe mit Krone 1252", None, JETZT).is_ok());

        // Gruppen und Ansicht.
        let runde = daten.lege_gruppe_an("Runde").unwrap();
        daten
            .setze_spielleitungsgruppen(std::slice::from_ref(&runde.kennung))
            .unwrap();
        let kennung = daten.spielleitungskennung().unwrap();
        assert_eq!(
            daten.spielleitungskennung().unwrap(),
            kennung,
            "die Kennung bleibt"
        );
        let stand = daten.kontenstand(JETZT).unwrap();
        assert_eq!(
            stand.spielleitung.as_ref().unwrap().gruppen,
            vec![runde.kennung.clone()]
        );
        let (ich, name) = daten.betrachter_als(&Ansichtsziel::Ich).unwrap();
        assert_eq!(
            ich,
            Betrachter::Spieler {
                konto: kennung,
                gruppen: vec![runde.kennung.clone()]
            }
        );
        assert_eq!(name, "Linus");
        let (als_ida, name) = daten
            .betrachter_als(&Ansichtsziel::Konto(ida.konto.kennung.clone()))
            .unwrap();
        assert_eq!(
            (als_ida, name.as_str()),
            (
                Betrachter::Spieler {
                    konto: ida.konto.kennung.clone(),
                    gruppen: vec![]
                },
                "ida"
            )
        );
        let (gruppe, name) = daten
            .betrachter_als(&Ansichtsziel::Gruppe(runde.kennung.clone()))
            .unwrap();
        assert!(
            matches!(&gruppe, Betrachter::Spieler { gruppen, .. } if gruppen == &vec![runde.kennung.clone()])
        );
        assert_eq!(name, "Runde");
        assert!(
            !gruppe.darf_sehen(&crate::sicht::Sicht::Auswahl {
                spieler: vec![ida.konto.kennung.clone()],
                gruppen: vec![]
            }),
            "die Gruppe sieht nicht, was einem Mitglied allein gehört"
        );
        // Eine gelöschte Gruppe verschwindet auch bei der Spielleitung.
        daten.loesche_gruppe(&runde.kennung).unwrap();
        assert!(
            daten
                .kontenstand(JETZT)
                .unwrap()
                .spielleitung
                .unwrap()
                .gruppen
                .is_empty()
        );
    }
}
