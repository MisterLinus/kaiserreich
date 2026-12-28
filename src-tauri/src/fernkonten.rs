//! Spielerkonten über den Server (Schritt 12b), auf der Seite der App.
//!
//! Die Regeln stehen in Kern und Dienst. Hier läuft der Weg dazwischen: Die
//! App rechnet aus Passwort und Code nur Prüfwerte und Beweise, schickt sie
//! zum Dienst und schreibt die Akte, die er zurückgibt, in den eigenen
//! Datenordner. Damit öffnet sie den Kontoschlüssel selbst.
//!
//! Für die Spielleitung: Konten zum Server schicken (Abgleich), ihren Stand
//! dort abfragen und den Mailzugang für „Passwort vergessen“ einrichten.

use std::time::Duration;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::{Dienstzugang, Spielerzugang};
use kaiserreich_kern::fernkonto::{self, pruefwert};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::konten::{self, Spieleranmeldung};
use kaiserreich_kern::krypto::Kosten;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// Ein Weg zum Dienst. Außer in Prüfungen nur über HTTPS.
#[derive(Clone)]
pub(crate) struct Fern {
    agent: ureq::Agent,
    /// Für große Teile des Archivs (Schritt 12c): mehr Geduld.
    lang: ureq::Agent,
    basis: String,
    version: String,
}

/// Was der Dienst nach einer Anmeldung schickt.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Sitzungsbrief {
    pub sitzung: String,
    pub konto: Kontoinfo,
    pub akte: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct Kontoinfo {
    pub kennung: String,
    pub name: String,
    pub anzeigename: String,
    pub gruppen: Vec<String>,
    pub email: Option<String>,
    pub zweifaktor: bool,
    pub rueckhol_codes: usize,
}

/// Eine geöffnete Einladung, bevor der Spieler sein Passwort wählt.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Einladungsblick {
    pub name: String,
    pub anzeigename: String,
    pub akte: String,
    pub pruefsalz: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct Geraet {
    pub kennung: String,
    pub name: String,
    pub erste: u64,
    pub letzter: u64,
    #[serde(default)]
    pub dieses: bool,
}

/// Wie ein Konto auf dem Server steht, für die Spielleitung.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct Kontostand {
    pub kennung: String,
    pub status: String,
    pub zweifaktor: bool,
    pub email: bool,
    pub letzte_anmeldung: Option<u64>,
    pub einladung_bis: Option<u64>,
    pub geraete: Vec<Geraet>,
    pub resetfach: bool,
    /// Erst ein Server ab 0.4.9 nennt Name und Fehlen.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub anzeigename: String,
    /// Seit wann das Konto in der Liste der Spielleitung fehlt.
    #[serde(default)]
    pub fehlt_seit: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct Serverkonten {
    pub konten: Vec<Kontostand>,
    pub mindestversion: Option<String>,
    /// Der Server löscht nur, was ausdrücklich als gelöscht genannt ist
    /// (ab 0.4.9). Ältere löschen jedes Konto, das in der Liste fehlt.
    #[serde(default)]
    pub kennt_geloeschte: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct Mailstand {
    pub eingerichtet: bool,
    pub host: String,
    pub port: u16,
    pub benutzer: String,
    pub absender: String,
}

fn agent(nur_https: bool) -> ureq::Agent {
    agent_mit(nur_https, 30)
}

pub(crate) fn agent_mit(nur_https: bool, sekunden: u64) -> ureq::Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    crate::verbindung::agent(ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(nur_https)
        .http_status_as_error(false)
        .user_agent(format!("Kaiserreich/{}", kaiserreich_kern::APP_VERSION))
        .max_redirects(0)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(sekunden)))
        .timeout_recv_body(Some(Duration::from_secs(sekunden)))
        .build())
}

fn weg(e: ureq::Error) -> Fehler {
    Fehler::ServerWeg {
        grund: match e {
            ureq::Error::Timeout(_) => "Die Verbindung ist zu langsam oder abgerissen.".into(),
            andere => andere.to_string(),
        },
    }
}

/// Übersetzt eine Absage des Dienstes in einen Fehler der App.
pub(crate) fn absage(status: u16, text: &str) -> Fehler {
    let w: Value = serde_json::from_str(text).unwrap_or_default();
    let grund = w["fehler"].as_str().unwrap_or("").to_string();
    match w["art"].as_str().unwrap_or("") {
        "falsch" => Fehler::SpielerOderPasswort,
        "sitzung" => Fehler::Abgemeldet,
        "gesperrt" => Fehler::KontoGesperrt,
        "code_noetig" => Fehler::CodeNoetig,
        "falscher_code" => Fehler::FalscherCode,
        "abgelaufen" => Fehler::CodeAbgelaufen,
        "benutzt" => Fehler::CodeBenutzt,
        "warten" => Fehler::ZuVieleVersuche {
            sekunden: w["sekunden"].as_u64().unwrap_or(30),
        },
        "veraltet" => Fehler::UpdateNoetig {
            version: w["mindestversion"].as_str().unwrap_or("?").to_string(),
        },
        _ if status == 401 => Fehler::Dienst {
            grund: "Der Server erkennt den Schlüssel dieser App nicht. Steht sein Fingerabdruck auf dem Server?".into(),
        },
        _ => Fehler::Dienst {
            grund: if grund.is_empty() {
                format!("Fehler {status}")
            } else {
                grund
            },
        },
    }
}

impl Fern {
    pub(crate) fn neu(basis: &str) -> Self {
        // Nur in Prüfungen: ein Dienst auf diesem PC, ohne HTTPS.
        let https = !(cfg!(test) && basis.starts_with("http://127.0.0.1:"));
        Self {
            agent: agent(https),
            lang: agent_mit(https, 30 * 60),
            basis: basis.trim_end_matches('/').to_string(),
            version: kaiserreich_kern::APP_VERSION.to_string(),
        }
    }

    /// Für Fragen, die der Dienst bis zu 45 Sekunden offen lässt (0.6.10).
    pub(crate) fn neu_mit_geduld(basis: &str) -> Self {
        let f = Self::neu(basis);
        let https = f.basis.starts_with("https://") || !cfg!(test);
        Self { agent: agent_mit(https, 60), ..f }
    }

    /// Nur für Prüfungen gegen einen Dienst auf diesem PC, ohne HTTPS.
    #[cfg(test)]
    pub(crate) fn probe(basis: &str, version: &str) -> Self {
        Self {
            agent: agent(false),
            lang: agent_mit(false, 60),
            basis: basis.trim_end_matches('/').to_string(),
            version: version.to_string(),
        }
    }

    fn rufe<T: DeserializeOwned>(
        &self,
        methode: &str,
        pfad: &str,
        anmeldung: Option<String>,
        koerper: Option<Value>,
    ) -> Result<T, Fehler> {
        let adresse = format!("{}{pfad}", self.basis);
        let mut antwort = match (methode, koerper) {
            ("GET", _) => {
                let mut r = self
                    .agent
                    .get(&adresse)
                    .header("X-Kaiserreich-Version", &self.version);
                if let Some(a) = &anmeldung {
                    r = r.header("Authorization", a);
                }
                r.call().map_err(weg)?
            }
            (m, k) => {
                let mut r = if m == "PUT" {
                    self.agent.put(&adresse)
                } else {
                    self.agent.post(&adresse)
                }
                .header("X-Kaiserreich-Version", &self.version)
                .header("Content-Type", "application/json");
                if let Some(a) = &anmeldung {
                    r = r.header("Authorization", a);
                }
                r.send(serde_json::to_vec(&k.unwrap_or(json!({}))).unwrap_or_default())
                    .map_err(weg)?
            }
        };
        let status = antwort.status().as_u16();
        let text = antwort
            .body_mut()
            .with_config()
            .limit(4 * 1024 * 1024)
            .read_to_string()
            .map_err(weg)?;
        if status != 200 {
            return Err(absage(status, &text));
        }
        serde_json::from_str(&text).map_err(|e| Fehler::Dienst {
            grund: format!("Die Antwort ist unlesbar ({e})."),
        })
    }

    /// Für die Cloud (Schritt 12e): Status und Antwort, ohne sie zu deuten.
    /// Ein Konflikt (409) ist dort kein Fehler, sondern heißt: erst
    /// zusammenführen.
    pub(crate) fn rufe_roh(
        &self,
        methode: &str,
        pfad: &str,
        anmeldung: String,
        koerper: Option<Value>,
    ) -> Result<(u16, String), Fehler> {
        let adresse = format!("{}{pfad}", self.basis);
        let mut antwort = if methode == "GET" {
            self.agent
                .get(&adresse)
                .header("X-Kaiserreich-Version", &self.version)
                .header("Authorization", &anmeldung)
                .call()
                .map_err(weg)?
        } else {
            let koerper = serde_json::to_vec(&koerper.unwrap_or(json!({}))).unwrap_or_default();
            // Schritt 12f: Bund und Kasten der Geräte gehen mit PUT. Große
            // Körper (Feedback mit Bildern, Schritt 12g) brauchen Zeit.
            if methode == "PUT" {
                self.lang.put(&adresse)
            } else if koerper.len() > 1024 * 1024 {
                self.lang.post(&adresse)
            } else {
                self.agent.post(&adresse)
            }
                .header("X-Kaiserreich-Version", &self.version)
                .header("Authorization", &anmeldung)
                .header("Content-Type", "application/json")
                .send(koerper)
                .map_err(weg)?
        };
        let status = antwort.status().as_u16();
        let text = antwort
            .body_mut()
            .with_config()
            .limit(40 * 1024 * 1024)
            .read_to_string()
            .map_err(weg)?;
        Ok((status, text))
    }

    /// Ob der Server antwortet. Kennt jeder Server, auch ein älterer.
    pub(crate) fn ist_da(&self) -> bool {
        matches!(self.rufe_offen("GET", "/gesund", None), Ok((200, _)))
    }

    /// Ohne Anmeldung (Schritt 12f, Kasten für ein neues Gerät).
    pub(crate) fn rufe_offen(&self, methode: &str, pfad: &str, koerper: Option<Value>) -> Result<(u16, String), Fehler> {
        let adresse = format!("{}{pfad}", self.basis);
        let mut antwort = if methode == "GET" {
            self.agent.get(&adresse).header("X-Kaiserreich-Version", &self.version).call().map_err(weg)?
        } else {
            self.agent
                .post(&adresse)
                .header("X-Kaiserreich-Version", &self.version)
                .header("Content-Type", "application/json")
                .send(serde_json::to_vec(&koerper.unwrap_or(json!({}))).unwrap_or_default())
                .map_err(weg)?
        };
        let status = antwort.status().as_u16();
        let text = antwort.body_mut().with_config().limit(4 * 1024 * 1024).read_to_string().map_err(weg)?;
        Ok((status, text))
    }

    /// Holt Bytes (Bund oder Teil). `None`, wenn es das nicht gibt.
    fn hole(&self, pfad: &str, anmeldung: String) -> Result<Option<Vec<u8>>, Fehler> {
        let mut antwort = self
            .lang
            .get(format!("{}{pfad}", self.basis))
            .header("X-Kaiserreich-Version", &self.version)
            .header("Authorization", anmeldung)
            .call()
            .map_err(weg)?;
        let status = antwort.status().as_u16();
        let roh = antwort
            .body_mut()
            .with_config()
            .limit(kaiserreich_kern::spielerarchiv::TEIL_HOECHSTENS + 64 * 1024 * 1024)
            .read_to_vec()
            .map_err(weg)?;
        match status {
            200 => Ok(Some(roh)),
            404 => Ok(None),
            s => Err(absage(s, &String::from_utf8_lossy(&roh))),
        }
    }

    /// Schickt Bytes (Teil oder Bund) mit PUT.
    fn sende(&self, pfad: &str, anmeldung: String, inhalt: &[u8]) -> Result<Value, Fehler> {
        let mut antwort = self
            .lang
            .put(format!("{}{pfad}", self.basis))
            .header("X-Kaiserreich-Version", &self.version)
            .header("Authorization", anmeldung)
            .header("Content-Type", "application/octet-stream")
            .send(inhalt)
            .map_err(weg)?;
        let status = antwort.status().as_u16();
        let text = antwort
            .body_mut()
            .with_config()
            .limit(4 * 1024 * 1024)
            .read_to_string()
            .map_err(weg)?;
        if status != 200 {
            return Err(absage(status, &text));
        }
        Ok(serde_json::from_str(&text).unwrap_or_default())
    }

    fn spieler<T: DeserializeOwned>(&self, pfad: &str, koerper: Value) -> Result<T, Fehler> {
        self.rufe("POST", pfad, None, Some(koerper))
    }

    pub(crate) fn mit_sitzung<T: DeserializeOwned>(
        &self,
        sitzung: &str,
        methode: &str,
        pfad: &str,
        koerper: Option<Value>,
    ) -> Result<T, Fehler> {
        self.rufe(methode, pfad, Some(format!("Sitzung {sitzung}")), koerper)
    }

    fn admin<T: DeserializeOwned>(
        &self,
        zugang: &Dienstzugang,
        methode: &str,
        pfad: &str,
        koerper: Option<Value>,
    ) -> Result<T, Fehler> {
        self.rufe(
            methode,
            pfad,
            Some(format!("Bearer {}", zugang.schluessel)),
            koerper,
        )
    }
}

/// Wie ein neues Gerät heißt, bis der Spieler es umbenennt: ohne den
/// echten Rechnernamen.
pub(crate) fn geraetename(jetzt: u64) -> String {
    let tage = (jetzt / 86_400) as i64 + 719_468;
    let era = tage.div_euclid(146_097);
    let doe = tage - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let tag = doy - (153 * mp + 2) / 5 + 1;
    let monat = if mp < 10 { mp + 3 } else { mp - 9 };
    let jahr = yoe + era * 400 + i64::from(monat <= 2);
    format!("Windows-PC ({tag:02}.{monat:02}.{jahr})")
}

/// Teilt die Eingabe im Feld „Code“: sechs Ziffern sind die
/// Authenticator-App, alles andere ein Rückhol-Code.
fn zweiter(code: Option<&str>) -> (Option<String>, Option<String>) {
    match code.map(str::trim).filter(|c| !c.is_empty()) {
        Some(c) if fernkonto::ist_totp(c) => (Some(c.to_string()), None),
        Some(c) => (None, Some(fernkonto::rueckholbeweis(c))),
        None => (None, None),
    }
}

/// Übernimmt Anzeigename und Gruppen vom Server in die eigene Akte.
fn uebernimm(daten: &Datenordner, konto: &Kontoinfo) -> Result<bool, Fehler> {
    let gruppen: Vec<Kennung> = konto
        .gruppen
        .iter()
        .filter_map(|g| Kennung::parse(g).ok())
        .collect();
    daten.uebernimm_kontodaten(&konto.anzeigename, &gruppen)
}

fn merke_zugang(daten: &Datenordner, fern: &Fern, konto: &Kontoinfo) -> Result<(), Fehler> {
    daten.speichere_spielerzugang(&Spielerzugang {
        adresse: fern.basis.clone(),
        name: konto.name.clone(),
        konto: konto.kennung.clone(),
    })
}

/// Hält bei einem Fehlschlag die alte Akte fest und legt sie zurück.
fn mit_rueckfall<T>(
    daten: &Datenordner,
    alt: Option<String>,
    tu: impl FnOnce() -> Result<T, Fehler>,
) -> Result<T, Fehler> {
    let ergebnis = tu();
    if ergebnis.is_err()
        && let Some(a) = alt
    {
        let _ = daten.lege_spielerkonto_ab(&a);
    }
    ergebnis
}

// ---------- Spieler ----------

pub(crate) fn oeffne_einladung(
    fern: &Fern,
    code: &str,
    jetzt: u64,
) -> Result<Einladungsblick, Fehler> {
    let blick: Einladungsblick = fern.spieler(
        "/spieler/einladung",
        json!({ "beweis": fernkonto::einladungsbeweis(code) }),
    )?;
    // Öffnet der Code das Fach wirklich? Sonst stimmt etwas am Link nicht.
    konten::pruefe_einladungsakte(&blick.akte, code, jetzt)
        .map_err(|_| Fehler::SpielerOderPasswort)?;
    Ok(blick)
}

/// Prüft vor dem Annehmen, was der Server nicht wissen kann: ob die
/// Einladung zu diesem Datenordner gehört und ob das alte Passwort stimmt.
/// Danach gäbe es keinen Weg zurück, denn eine Einladung gilt nur einmal.
pub(crate) fn pruefe_einladung(daten: &Datenordner, blick: &Einladungsblick, altes: Option<&str>) -> Result<(), Fehler> {
    let Some(eigene) = daten.spielerkennung() else {
        return Ok(());
    };
    if konten::kennung_der_akte(&blick.akte).as_ref() != Some(&eigene) {
        return Err(Fehler::EinladungFremd);
    }
    match altes.filter(|a| !a.trim().is_empty()) {
        Some(a) => daten.pruefe_altes_passwort(a).map_err(|_| Fehler::AltesPasswortFalsch),
        None => Ok(()),
    }
}

/// Nimmt eine Einladung an: eigenes Passwort, und ab jetzt prüft der
/// Server die Anmeldung. In einem Ordner, der schon einem Spieler gehört,
/// ändert sich erst etwas, wenn der Server zugestimmt hat; reißt es danach
/// ab, genügt die Anmeldung mit dem neuen Passwort.
pub(crate) fn nimm_einladung_an(
    fern: &Fern,
    daten: &Datenordner,
    code: &str,
    blick: &Einladungsblick,
    neues: &str,
    kosten: Kosten,
    jetzt: u64,
) -> Result<(Spieleranmeldung, Sitzungsbrief), Fehler> {
    pruefe_einladung(daten, blick, None)?;
    let (akte, anmeldung) = konten::nimm_einladungsakte_an(&blick.akte, &blick.name, code, neues, jetzt)?;
    let pruefwert = pruefwert(neues, &blick.pruefsalz, kosten)?;
    let frisch = !daten.ist_spielerordner();
    if frisch {
        // Ein leerer Ordner weiß sonst nach einem Abbruch nicht, zu welchem
        // Server und Konto er gehört.
        daten.lege_spielerkonto_ab(&akte)?;
        daten.speichere_spielerzugang(&Spielerzugang {
            adresse: fern.basis.clone(),
            name: blick.name.clone(),
            konto: anmeldung.konto.to_string(),
        })?;
    }
    let brief: Sitzungsbrief = fern
        .spieler(
            "/spieler/einladung/annehmen",
            json!({
                "beweis": fernkonto::einladungsbeweis(code),
                "akte": akte,
                "pruefwert": pruefwert,
                "geraet": geraetename(jetzt),
            }),
        )
        .inspect_err(|f| {
            // Ohne Antwort ist offen, ob der Server zugestimmt hat.
            if frisch && !matches!(f, Fehler::ServerWeg { .. }) {
                daten.verwirf_spielerkonto();
            }
        })?;
    daten.uebernimm_spielerakte(&akte)?;
    merke_zugang(daten, fern, &brief.konto)?;
    uebernimm(daten, &brief.konto)?;
    Ok((anmeldung, brief))
}

fn salz(fern: &Fern, name: &str) -> Result<String, Fehler> {
    let w: Value = fern.spieler("/spieler/salz", json!({ "name": name }))?;
    w["pruefsalz"]
        .as_str()
        .map(str::to_string)
        .ok_or(Fehler::Dienst {
            grund: "Das Salz fehlt.".into(),
        })
}

/// Meldet über den Server an und öffnet danach das eigene Fach.
pub(crate) fn melde_an(
    fern: &Fern,
    daten: &Datenordner,
    name: &str,
    passwort: &str,
    code: Option<&str>,
    kosten: Kosten,
    jetzt: u64,
) -> Result<(Spieleranmeldung, Sitzungsbrief), Fehler> {
    let pw = pruefwert(passwort, &salz(fern, name)?, kosten)?;
    let (totp, rueckhol) = zweiter(code);
    let brief: Sitzungsbrief = fern.spieler(
        "/spieler/anmelden",
        json!({ "name": name, "pruefwert": pw, "code": totp, "rueckhol": rueckhol, "geraet": geraetename(jetzt) }),
    )?;
    // Wurde die Einladung nach einem Reset auf einem anderen Gerät
    // angenommen, gilt ab hier auch auf diesem PC ein neuer Kontoschlüssel.
    daten.uebernimm_spielerakte(&brief.akte)?;
    uebernimm(daten, &brief.konto)?;
    let anmeldung = daten.melde_spieler_an(&brief.konto.name, passwort, code, None, jetzt)?;
    merke_zugang(daten, fern, &brief.konto)?;
    Ok((anmeldung, brief))
}

/// Passwort vergessen mit einem Rückhol-Code.
#[allow(clippy::too_many_arguments)] // Jedes Feld kommt einzeln aus dem Formular.
pub(crate) fn hole_zurueck(
    fern: &Fern,
    daten: &Datenordner,
    name: &str,
    rueckholcode: &str,
    code: Option<&str>,
    neues: &str,
    kosten: Kosten,
    jetzt: u64,
) -> Result<(Spieleranmeldung, Sitzungsbrief), Fehler> {
    kaiserreich_kern::schutz::pruefe_passwort(neues)?;
    let w: Value = fern.spieler(
        "/spieler/rueckhol",
        json!({ "name": name, "beweis": fernkonto::rueckholbeweis(rueckholcode), "code": code }),
    )?;
    let (akte, vorgang, salz) = (
        feld(&w, "akte")?,
        feld(&w, "vorgang")?,
        feld(&w, "pruefsalz")?,
    );
    let alt = daten.spielerakte().ok();
    mit_rueckfall(daten, alt, || {
        daten.uebernimm_spielerakte(&akte)?;
        let anmeldung = daten.spieler_passwort_vergessen(name, rueckholcode, code, neues, jetzt)?;
        let brief: Sitzungsbrief = fern.spieler(
            "/spieler/rueckhol/abschliessen",
            json!({ "vorgang": vorgang, "akte": daten.spielerakte()?, "pruefwert": pruefwert(neues, &salz, kosten)?, "geraet": geraetename(jetzt) }),
        )?;
        merke_zugang(daten, fern, &brief.konto)?;
        Ok((anmeldung, brief))
    })
}

fn feld(w: &Value, name: &str) -> Result<String, Fehler> {
    w[name]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| Fehler::Dienst {
            grund: format!("In der Antwort fehlt „{name}“."),
        })
}

pub(crate) fn fordere_reset_an(fern: &Fern, name: &str) -> Result<(), Fehler> {
    let _: Value = fern.spieler("/spieler/reset/anfordern", json!({ "name": name }))?;
    Ok(())
}

/// Passwort vergessen mit dem Code aus der Mail.
#[allow(clippy::too_many_arguments)] // Jedes Feld kommt einzeln aus dem Formular.
pub(crate) fn setze_zurueck(
    fern: &Fern,
    daten: &Datenordner,
    name: &str,
    mailcode: &str,
    code: Option<&str>,
    neues: &str,
    kosten: Kosten,
    jetzt: u64,
) -> Result<(Spieleranmeldung, Sitzungsbrief), Fehler> {
    kaiserreich_kern::schutz::pruefe_passwort(neues)?;
    let w: Value = fern.spieler(
        "/spieler/reset",
        json!({ "name": name, "beweis": fernkonto::resetbeweis(mailcode), "code": code }),
    )?;
    let (akte, vorgang, salz, fach) = (
        feld(&w, "akte")?,
        feld(&w, "vorgang")?,
        feld(&w, "pruefsalz")?,
        feld(&w, "fach")?,
    );
    let schluessel = konten::oeffne_resetfach(&fach)?;
    let alt = daten.spielerakte().ok();
    mit_rueckfall(daten, alt, || {
        daten.uebernimm_spielerakte(&akte)?;
        let anmeldung = daten.setze_spielerpasswort_mit(schluessel, neues, jetzt)?;
        let brief: Sitzungsbrief = fern.spieler(
            "/spieler/reset/abschliessen",
            json!({ "vorgang": vorgang, "akte": daten.spielerakte()?, "pruefwert": pruefwert(neues, &salz, kosten)?, "geraet": geraetename(jetzt) }),
        )?;
        merke_zugang(daten, fern, &brief.konto)?;
        Ok((anmeldung, brief))
    })
}

/// Fragt beim Server nach, ob die Sitzung noch gilt, und übernimmt
/// Änderungen der Spielleitung am Konto.
pub(crate) fn frage_nach(
    fern: &Fern,
    daten: &Datenordner,
    sitzung: &str,
) -> Result<Kontoinfo, Fehler> {
    let info: Kontoinfo = fern.mit_sitzung(sitzung, "GET", "/spieler/ich", None)?;
    uebernimm(daten, &info)?;
    Ok(info)
}

pub(crate) fn melde_ab(fern: &Fern, sitzung: &str) -> Result<(), Fehler> {
    let _: Value = fern.mit_sitzung(sitzung, "POST", "/spieler/abmelden", Some(json!({})))?;
    Ok(())
}

pub(crate) fn geraete(fern: &Fern, sitzung: &str) -> Result<Vec<Geraet>, Fehler> {
    fern.mit_sitzung(sitzung, "GET", "/spieler/geraete", None)
}

pub(crate) fn benenne_geraet(
    fern: &Fern,
    sitzung: &str,
    kennung: &str,
    name: &str,
) -> Result<Vec<Geraet>, Fehler> {
    fern.mit_sitzung(
        sitzung,
        "POST",
        "/spieler/geraete/umbenennen",
        Some(json!({ "kennung": kennung, "name": name })),
    )
}

/// Meldet ein Gerät ab, ohne Kennung alle anderen („Überall abmelden“).
pub(crate) fn melde_geraete_ab(
    fern: &Fern,
    sitzung: &str,
    kennung: Option<&str>,
) -> Result<Vec<Geraet>, Fehler> {
    fern.mit_sitzung(
        sitzung,
        "POST",
        "/spieler/geraete/abmelden",
        Some(json!({ "kennung": kennung })),
    )
}

#[allow(clippy::too_many_arguments)] // Jedes Feld kommt einzeln aus dem Formular.
pub(crate) fn aendere_passwort(
    fern: &Fern,
    daten: &Datenordner,
    sitzung: &str,
    konto: &Kennung,
    name: &str,
    altes: &str,
    neues: &str,
    kosten: Kosten,
) -> Result<(), Fehler> {
    let alt = daten.spielerakte().ok();
    mit_rueckfall(daten, alt, || {
        daten.aendere_spielerpasswort(konto, altes, neues)?;
        let s = salz(fern, name)?;
        let _: Value = fern.mit_sitzung(
            sitzung,
            "POST",
            "/spieler/passwort",
            Some(json!({ "pruefwert": pruefwert(altes, &s, kosten)?, "neu": pruefwert(neues, &s, kosten)?, "akte": daten.spielerakte()? })),
        )?;
        Ok(())
    })
}

/// Schaltet die Authenticator-App ein, hier und auf dem Server.
pub(crate) fn richte_zweifaktor_ein(
    fern: &Fern,
    daten: &Datenordner,
    sitzung: &str,
    anmeldung: &Spieleranmeldung,
    geheimnis: &[u8],
    code: &str,
    jetzt: u64,
) -> Result<Vec<String>, Fehler> {
    let alt = daten.spielerakte().ok();
    mit_rueckfall(daten, alt, || {
        let codes = daten.bestaetige_spieler_zweifaktor(
            &anmeldung.konto,
            &anmeldung.schluessel,
            geheimnis,
            code,
            jetzt,
        )?;
        let beweise: Vec<String> = codes.iter().map(|c| fernkonto::rueckholbeweis(c)).collect();
        let geheim: String = geheimnis.iter().map(|b| format!("{b:02x}")).collect();
        let _: Value = fern.mit_sitzung(
            sitzung,
            "POST",
            "/spieler/zweifaktor",
            Some(json!({ "geheimnis": geheim, "code": code, "rueckhol_codes": beweise, "akte": daten.spielerakte()? })),
        )?;
        Ok(codes)
    })
}

pub(crate) fn entferne_zweifaktor(
    fern: &Fern,
    daten: &Datenordner,
    sitzung: &str,
    konto: &Kennung,
    name: &str,
    passwort: &str,
    kosten: Kosten,
) -> Result<(), Fehler> {
    let alt = daten.spielerakte().ok();
    mit_rueckfall(daten, alt, || {
        daten.entferne_spieler_zweifaktor(konto, passwort)?;
        let s = salz(fern, name)?;
        let _: Value = fern.mit_sitzung(
            sitzung,
            "POST",
            "/spieler/zweifaktor/entfernen",
            Some(json!({ "pruefwert": pruefwert(passwort, &s, kosten)?, "akte": daten.spielerakte()? })),
        )?;
        Ok(())
    })
}

pub(crate) fn setze_email(fern: &Fern, sitzung: &str, email: &str) -> Result<Kontoinfo, Fehler> {
    fern.mit_sitzung(
        sitzung,
        "POST",
        "/spieler/email",
        Some(json!({ "email": email })),
    )
}

// ---------- Spielleitung ----------

/// Die Konten, wie sie zum Server gehen: ein fester Stand.
#[derive(Clone)]
pub(crate) struct Kontenliste {
    konten: Vec<kaiserreich_kern::fernkonto::Abgleichskonto>,
    geloeschte: Vec<String>,
}

pub(crate) fn kontenliste(daten: &Datenordner) -> Result<Kontenliste, Fehler> {
    Ok(Kontenliste { konten: daten.kontenabgleich()?, geloeschte: daten.geloeschte_konten()? })
}

/// Liest die Konten und schickt sie gleich.
#[cfg(test)]
pub(crate) fn gleiche_ab(fern: &Fern, daten: &Datenordner, zugang: &Dienstzugang, mindestversion: Option<String>) -> Result<Serverkonten, Fehler> {
    sende_konten(fern, zugang, &kontenliste(daten)?, mindestversion)
}

/// Schickt alle Konten zum Server und liefert, wie sie dort stehen. Was die
/// Spielleitung endgültig gelöscht hat, nennt die App ausdrücklich. Ein
/// älterer Server löscht dagegen alles, was in der Liste fehlt: Kennt er
/// Konten, von denen dieses Gerät nichts weiß, bekommt er keine Liste.
pub(crate) fn sende_konten(
    fern: &Fern,
    zugang: &Dienstzugang,
    liste: &Kontenliste,
    mindestversion: Option<String>,
) -> Result<Serverkonten, Fehler> {
    let Kontenliste { konten, geloeschte } = liste;
    let dort = serverkonten(fern, zugang)?;
    let anzahl = dort.konten.iter().filter(|d| !konten.iter().any(|k| k.kennung == d.kennung) && !geloeschte.contains(&d.kennung)).count();
    if !dort.kennt_geloeschte && anzahl > 0 {
        return Err(Fehler::KontenUnbekannt { anzahl });
    }
    fern.admin(
        zugang,
        "PUT",
        "/admin/konten",
        Some(json!({ "konten": konten, "geloeschte": geloeschte, "pflicht": !zugang.pflicht_aus, "mindestversion": mindestversion })),
    )
}

pub(crate) fn serverkonten(fern: &Fern, zugang: &Dienstzugang) -> Result<Serverkonten, Fehler> {
    fern.admin(zugang, "GET", "/admin/konten", None)
}

pub(crate) fn mailstand(fern: &Fern, zugang: &Dienstzugang) -> Result<Mailstand, Fehler> {
    fern.admin(zugang, "GET", "/admin/mail", None)
}

pub(crate) fn speichere_mail(
    fern: &Fern,
    zugang: &Dienstzugang,
    host: &str,
    port: u16,
    benutzer: &str,
    absender: &str,
    token: &str,
) -> Result<Mailstand, Fehler> {
    fern.admin(
        zugang,
        "PUT",
        "/admin/mail",
        Some(json!({ "host": host.trim(), "port": port, "benutzer": benutzer.trim(), "absender": absender.trim(), "token": token.trim() })),
    )
}

pub(crate) fn probemail(fern: &Fern, zugang: &Dienstzugang, an: &str) -> Result<(), Fehler> {
    let _: Value = fern.admin(
        zugang,
        "POST",
        "/admin/mail/probe",
        Some(json!({ "an": an.trim() })),
    )?;
    Ok(())
}

#[cfg(test)]
#[path = "fernkonten_tests.rs"]
mod tests;

// ---------- Das gemeinsame Archiv (Schritt 12c) ----------

fn bearer(zugang: &Dienstzugang) -> String {
    format!("Bearer {}", zugang.schluessel)
}

/// Welche der Teile dem Server noch fehlen.
pub(crate) fn fehlende_teile(
    fern: &Fern,
    zugang: &Dienstzugang,
    teile: &[String],
) -> Result<Vec<String>, Fehler> {
    #[derive(Deserialize)]
    struct A {
        fehlende: Vec<String>,
    }
    let mut aus = Vec::new();
    // In Häppchen, damit keine Anfrage zu groß wird.
    for stueck in teile.chunks(20_000) {
        let a: A = fern.admin(
            zugang,
            "POST",
            "/admin/archiv/fehlende",
            Some(json!({ "teile": stueck })),
        )?;
        aus.extend(a.fehlende);
    }
    Ok(aus)
}

pub(crate) fn lade_teil_hoch(
    fern: &Fern,
    zugang: &Dienstzugang,
    id: &str,
    inhalt: &[u8],
) -> Result<(), Fehler> {
    fern.sende(&format!("/admin/archiv/teile/{id}"), bearer(zugang), inhalt)
        .map(|_| ())
}

pub(crate) fn lade_bund_hoch(
    fern: &Fern,
    zugang: &Dienstzugang,
    konto: &str,
    inhalt: &[u8],
) -> Result<(), Fehler> {
    fern.sende(
        &format!("/admin/archiv/buende/{konto}"),
        bearer(zugang),
        inhalt,
    )
    .map(|_| ())
}

/// Der Stand je Konto, wie er auf dem Server liegt.
pub(crate) fn archivstaende(
    fern: &Fern,
    zugang: &Dienstzugang,
) -> Result<std::collections::BTreeMap<String, String>, Fehler> {
    #[derive(Deserialize)]
    struct A {
        konten: std::collections::BTreeMap<String, String>,
    }
    fern.admin::<A>(zugang, "GET", "/admin/archiv/stand", None)
        .map(|a| a.konten)
}

/// Entfernt Bünde anderer Konten und Teile, die niemand braucht.
pub(crate) fn raeume_archiv_auf(
    fern: &Fern,
    zugang: &Dienstzugang,
    konten: &[String],
) -> Result<usize, Fehler> {
    let w: Value = fern.admin(
        zugang,
        "POST",
        "/admin/archiv/aufraeumen",
        Some(json!({ "konten": konten })),
    )?;
    Ok(w["teile"].as_u64().unwrap_or(0) as usize)
}

/// Alle Teile auf dem Server, für die Rück-Sicherung.
pub(crate) fn alle_teile(fern: &Fern, zugang: &Dienstzugang) -> Result<Vec<String>, Fehler> {
    #[derive(Deserialize)]
    struct T {
        id: String,
    }
    #[derive(Deserialize)]
    struct A {
        teile: Vec<T>,
    }
    fern.admin::<A>(zugang, "GET", "/admin/archiv/teile", None)
        .map(|a| a.teile.into_iter().map(|t| t.id).collect())
}

pub(crate) fn hole_sicherungsteil(
    fern: &Fern,
    zugang: &Dienstzugang,
    id: &str,
) -> Result<Option<Vec<u8>>, Fehler> {
    fern.hole(&format!("/admin/archiv/teile/{id}"), bearer(zugang))
}

/// Der Stand des eigenen Bundes; `None`, solange es keinen gibt.
pub(crate) fn archivstand(fern: &Fern, sitzung: &str) -> Result<Option<String>, Fehler> {
    let w: Value = fern.mit_sitzung(sitzung, "GET", "/spieler/archiv/stand", None)?;
    Ok(w["stand"].as_str().map(String::from))
}

pub(crate) fn hole_bund(fern: &Fern, sitzung: &str) -> Result<Option<Vec<u8>>, Fehler> {
    fern.hole("/spieler/archiv/bund", format!("Sitzung {sitzung}"))
}

pub(crate) fn hole_teil(fern: &Fern, sitzung: &str, id: &str) -> Result<Option<Vec<u8>>, Fehler> {
    fern.hole(
        &format!("/spieler/archiv/teile/{id}"),
        format!("Sitzung {sitzung}"),
    )
}
