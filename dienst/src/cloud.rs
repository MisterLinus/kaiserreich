//! Die persönliche Cloud jedes Kontos (Schritt 12e).
//!
//! Jedes Konto hat hier ein Fach für seine Lese-Ecke, Notizen und
//! persönlichen Einstellungen, die Spielleitung ebenso. Was darin liegt,
//! schreibt allein die App: mit eingeschalteter Verschlüsselung ist es mit
//! dem Kontoschlüssel verschlossen, sonst lesbar. Der Dienst zählt nur die
//! Fassungen hoch, damit zwei Geräte einander nichts überschreiben.
//!
//! Daneben liegen die Notizen, die ein Spieler für die Spielleitung
//! freigibt, immer verschlossen, und der Feed: Zeilen wie „hat sich
//! angemeldet“, ohne Inhalt.
//!
//! ```text
//! cloud/<Konto>/fach.json             Fassung, Schalter, Daten
//! cloud/<Konto>/fuer-spielleitung.json  freigegebene Notizen, verschlossen
//! cloud/<Konto>/feed.json             die letzten Zeilen des Feeds
//! cloud-spielleitung/fach.json        das Fach der Spielleitung
//! ```
//!
//! Für Spieler mit Sitzung: `GET /spieler/cloud/stand`, `GET /spieler/cloud`,
//! `POST /spieler/cloud`, `POST /spieler/cloud/aus` und
//! `POST /spieler/cloud/fuer-spielleitung`. Für die Spielleitung:
//! `GET /admin/cloud/uebersicht`, `GET` und `POST /admin/cloud/eigene`.

use crate::server::{Anfrage, Antwort, Lage, jetzt};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "cloud";
const ORDNER_SPIELLEITUNG: &str = "cloud-spielleitung";
const FACH: &str = "fach.json";
const FUER_SPIELLEITUNG: &str = "fuer-spielleitung.json";
const FEED: &str = "feed.json";
/// So viel darf ein Fach enthalten. Notizen sind Text; das reicht weit.
const FACH_HOECHSTENS: u64 = 16 * 1024 * 1024;
/// So viele Zeilen behält der Feed je Konto.
pub const FEED_ZEILEN: usize = 50;
/// Gleiches hintereinander innerhalb dieser Zeit wird eine Zeile.
const FEED_ZUSAMMEN: u64 = 30 * 60;

/// Das Fach eines Kontos.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Fach {
    /// Zählt mit jedem Schreiben hoch. Wer schreibt, nennt die Fassung, auf
    /// der er aufbaut; passt sie nicht mehr, muss er erst zusammenführen.
    #[serde(default)]
    pub version: u64,
    #[serde(default)]
    pub verschluesselt: bool,
    /// Der Spieler hat die Cloud ausgeschaltet. Dann liegt hier nichts.
    #[serde(default)]
    pub aus: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geaendert: Option<u64>,
    /// Lesbares JSON oder, verschlüsselt, Hex. Der Dienst liest es nie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daten: Option<String>,
    /// Kam das Fach aus einer Rück-Sicherung, steht hier eine Kennung für
    /// dieses Zurückspielen. Kennt eine App sie noch nicht, darf sie aus dem,
    /// was hier fehlt, nicht schließen, ein anderes Gerät habe es gelöscht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stamm: Option<String>,
}

/// Was ein Spieler der Spielleitung freigibt: verschlossen mit seinem
/// Kontoschlüssel. Offen ist nur, wie viele Notizen es sind.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Freigabe {
    pub geaendert: u64,
    pub anzahl: u32,
    pub daten: String,
}

/// Eine Zeile des Feeds, ohne Inhalt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zeile {
    pub zeit: u64,
    /// `anmeldung`, `wiki`, `notiz` oder `notiz_geaendert`.
    pub art: String,
    #[serde(default)]
    pub anzahl: u32,
}

/// Was die Spielleitung über ein Konto sieht.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kontoblick {
    pub aus: bool,
    pub verschluesselt: bool,
    pub version: u64,
    pub geaendert: Option<u64>,
    /// Größe der Daten im Fach, in Byte.
    pub groesse: u64,
    pub feed: Vec<Zeile>,
    pub freigabe: Option<Freigabe>,
}

#[derive(Deserialize)]
struct Schreiben {
    basis: u64,
    #[serde(default)]
    verschluesselt: bool,
    daten: String,
}

#[derive(Deserialize)]
struct Freigeben {
    #[serde(default)]
    daten: String,
    #[serde(default)]
    anzahl: u32,
    /// Wie viele Notizen neu dazukamen und wie viele sich geändert haben;
    /// daraus wird eine Zeile im Feed.
    #[serde(default)]
    neu: u32,
    #[serde(default)]
    geaendert: u32,
}

fn sperre(lage: &Lage) -> std::sync::MutexGuard<'_, ()> {
    lage.cloud.lock().unwrap_or_else(|e| e.into_inner())
}

fn ist_kontoname(k: &str) -> bool {
    (1..=64).contains(&k.len())
        && k.bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
}

fn kontoordner(daten: &Path, konto: &str) -> PathBuf {
    daten.join(ORDNER).join(konto)
}

fn lies<T: Default + serde::de::DeserializeOwned>(pfad: &Path) -> T {
    std::fs::read(pfad)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Wie [`lies`], unterscheidet aber: nicht da oder unlesbar ist `None`, ein
/// Fehler des Datenträgers bleibt einer.
fn lies_fach(ordner: &Path) -> std::io::Result<Option<Fach>> {
    match std::fs::read(ordner.join(FACH)) {
        Ok(b) => Ok(serde_json::from_slice(&b).ok()),
        Err(f) if f.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(f) => Err(f),
    }
}

/// Bereitet die Fächer einer ausgepackten Rück-Sicherung (`neu`) vor, bevor
/// sie die bisherigen Daten (`alt`) ablöst. Lief die Cloud eines Kontos hier
/// seit der Sicherung weiter, bleibt ihr heutiges Fach samt Freigabe; ebenso,
/// wenn sie inzwischen ausgeschaltet ist. Alle anderen Fächer bekommen die
/// Kennung `stamm`, damit die Apps ihren Stand nur dazulegen.
pub fn nach_ruecksicherung(alt: &Path, neu: &Path, stamm: &str) -> std::io::Result<()> {
    let mut faecher = BTreeSet::from([PathBuf::from(ORDNER_SPIELLEITUNG)]);
    for wurzel in [alt, neu] {
        let eintraege = match std::fs::read_dir(wurzel.join(ORDNER)) {
            Ok(e) => e,
            Err(f) if f.kind() == std::io::ErrorKind::NotFound => continue,
            Err(f) => return Err(f),
        };
        for e in eintraege {
            let name = e?.file_name().to_string_lossy().into_owned();
            if ist_kontoname(&name) {
                faecher.insert(Path::new(ORDNER).join(name));
            }
        }
    }
    for rel in faecher {
        let (hier, dort) = (alt.join(&rel), neu.join(&rel));
        let (heute, damals) = (lies_fach(&hier)?, lies_fach(&dort)?);
        let bleibt = heute.as_ref().is_some_and(|h| {
            damals
                .as_ref()
                .is_none_or(|d| h.geaendert >= d.geaendert && (h.aus || h.version >= d.version))
        });
        if bleibt {
            for name in [FACH, FUER_SPIELLEITUNG, FEED] {
                match std::fs::read(hier.join(name)) {
                    Ok(b) => crate::spielerarchiv::schreibe_atomar(&dort.join(name), &b)?,
                    Err(f) if f.kind() == std::io::ErrorKind::NotFound => {
                        // Eine zurückgenommene Freigabe kommt nicht wieder.
                        if dort.join(name).exists() {
                            std::fs::remove_file(dort.join(name))?;
                        }
                    }
                    Err(f) => return Err(f),
                }
            }
        } else if let Some(mut d) = damals {
            // Höher als beide: Jede App sieht, dass sich etwas getan hat.
            d.version = d.version.max(heute.map_or(0, |h| h.version)) + 1;
            d.stamm = Some(stamm.into());
            let b = serde_json::to_vec(&d).map_err(std::io::Error::other)?;
            crate::spielerarchiv::schreibe_atomar(&dort.join(FACH), &b)?;
        }
    }
    Ok(())
}

/// Eine App vor 0.4.9 hielte für gelöscht, was einem zurückgespielten Fach
/// fehlt. Sie wartet darum, bis sie aktualisiert ist.
fn gib_heraus(anfrage: &Anfrage, ordner: &Path) -> Result<Antwort, Antwort> {
    let fach: Fach = lies(&ordner.join(FACH));
    anfrage.pruefe_stamm(fach.stamm.as_deref())?;
    Ok(Antwort::json(200, &fach))
}

fn schreibe(pfad: &Path, wert: &impl Serialize) -> Result<(), Antwort> {
    let b = serde_json::to_vec(wert).unwrap_or_default();
    crate::spielerarchiv::schreibe_atomar(pfad, &b)
        .map_err(|f| Antwort::fehler(500, &format!("Die Cloud ließ sich nicht speichern: {f}")))
}

async fn json<T: serde::de::DeserializeOwned>(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Result<T, Antwort> {
    let b = crate::spielerarchiv::koerper(anfrage, leser, FACH_HOECHSTENS).await?;
    serde_json::from_slice(&b).map_err(|f| Antwort::fehler(400, &format!("Unlesbar: {f}")))
}

/// Hängt eine Zeile an den Feed eines Kontos. Gleiches kurz hintereinander
/// wird eine Zeile, damit der Feed nicht überläuft.
pub(crate) fn vermerke(lage: &Lage, konto: &str, art: &str, anzahl: u32) {
    if !ist_kontoname(konto) {
        return;
    }
    let _s = sperre(lage);
    let pfad = kontoordner(&lage.einstellungen.daten, konto).join(FEED);
    let mut feed: Vec<Zeile> = lies(&pfad);
    let t = jetzt();
    match feed.last_mut() {
        Some(z) if z.art == art && t.saturating_sub(z.zeit) < FEED_ZUSAMMEN => {
            z.zeit = t;
            z.anzahl = z.anzahl.saturating_add(anzahl.max(1));
        }
        _ => feed.push(Zeile {
            zeit: t,
            art: art.into(),
            anzahl: anzahl.max(1),
        }),
    }
    let zuviel = feed.len().saturating_sub(FEED_ZEILEN);
    feed.drain(..zuviel);
    if schreibe(&pfad, &feed).is_err() {
        eprintln!("Der Feed von {konto} ließ sich nicht schreiben.");
    }
}

/// Schreibt ins Fach, wenn die genannte Fassung noch gilt.
fn schreibe_fach(anfrage: &Anfrage, ordner: &Path, s: Schreiben) -> Result<Antwort, Antwort> {
    let pfad = ordner.join(FACH);
    let mut fach: Fach = lies(&pfad);
    anfrage.pruefe_stamm(fach.stamm.as_deref())?;
    if s.basis != fach.version {
        return Err(Antwort::json(
            409,
            &serde_json::json!({
                "fehler": "Ein anderes Gerät war schneller. Die App führt erst zusammen.",
                "art": "konflikt",
                "version": fach.version,
            }),
        ));
    }
    fach.version += 1;
    fach.verschluesselt = s.verschluesselt;
    fach.aus = false;
    fach.geaendert = Some(jetzt());
    fach.daten = Some(s.daten);
    schreibe(&pfad, &fach)?;
    Ok(Antwort::json(
        200,
        &serde_json::json!({ "version": fach.version }),
    ))
}

/// Die Wege eines angemeldeten Spielers. `konto` steht durch die Sitzung fest.
pub(crate) async fn spieler(
    lage: &Lage,
    konto: &str,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    if !ist_kontoname(konto) {
        return Antwort::fehler(404, "Gibt es nicht.");
    }
    match weg_spieler(lage, konto, anfrage, leser).await {
        Ok(a) | Err(a) => a,
    }
}

async fn weg_spieler(
    lage: &Lage,
    konto: &str,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Result<Antwort, Antwort> {
    let ordner = kontoordner(&lage.einstellungen.daten, konto);
    match (anfrage.methode.as_str(), anfrage.pfad.as_str()) {
        ("GET", "/spieler/cloud/stand") => {
            let _s = sperre(lage);
            let fach: Fach = lies(&ordner.join(FACH));
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "version": fach.version, "aus": fach.aus, "stamm": fach.stamm }),
            ))
        }
        ("GET", "/spieler/cloud") => {
            let _s = sperre(lage);
            gib_heraus(anfrage, &ordner)
        }
        ("POST", "/spieler/cloud") => {
            let s: Schreiben = json(anfrage, leser).await?;
            let _s = sperre(lage);
            schreibe_fach(anfrage, &ordner, s)
        }
        ("POST", "/spieler/cloud/aus") => {
            let _s = sperre(lage);
            let pfad = ordner.join(FACH);
            let alt: Fach = lies(&pfad);
            // Ausgeschaltet heißt: Hier liegt nichts mehr von diesem Konto.
            let fach = Fach {
                version: alt.version + 1,
                aus: true,
                geaendert: Some(jetzt()),
                stamm: alt.stamm,
                ..Fach::default()
            };
            schreibe(&pfad, &fach)?;
            let _ = std::fs::remove_file(ordner.join(FUER_SPIELLEITUNG));
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "aus": true, "version": fach.version }),
            ))
        }
        ("POST", "/spieler/cloud/fuer-spielleitung") => {
            let f: Freigeben = json(anfrage, leser).await?;
            {
                let _s = sperre(lage);
                let pfad = ordner.join(FUER_SPIELLEITUNG);
                if f.anzahl == 0 || f.daten.is_empty() {
                    let _ = std::fs::remove_file(&pfad);
                } else {
                    schreibe(
                        &pfad,
                        &Freigabe {
                            geaendert: jetzt(),
                            anzahl: f.anzahl,
                            daten: f.daten,
                        },
                    )?;
                }
            }
            if f.neu > 0 {
                vermerke(lage, konto, "notiz", f.neu);
            } else if f.geaendert > 0 {
                vermerke(lage, konto, "notiz_geaendert", f.geaendert);
            }
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "gespeichert": true }),
            ))
        }
        _ => Err(Antwort::fehler(404, "Gibt es nicht.")),
    }
}

/// Was die Spielleitung über alle Konten sieht.
pub fn uebersicht(daten: &Path) -> BTreeMap<String, Kontoblick> {
    let mut aus = BTreeMap::new();
    let Ok(eintraege) = std::fs::read_dir(daten.join(ORDNER)) else {
        return aus;
    };
    for e in eintraege.flatten() {
        let konto = e.file_name().to_string_lossy().to_string();
        if !ist_kontoname(&konto) || !e.path().is_dir() {
            continue;
        }
        let o = e.path();
        let fach: Fach = lies(&o.join(FACH));
        let freigabe = std::fs::read(o.join(FUER_SPIELLEITUNG))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        aus.insert(
            konto,
            Kontoblick {
                aus: fach.aus,
                verschluesselt: fach.verschluesselt,
                version: fach.version,
                geaendert: fach.geaendert,
                groesse: fach.daten.as_ref().map_or(0, |d| d.len() as u64),
                feed: lies(&o.join(FEED)),
                freigabe,
            },
        );
    }
    aus
}

/// Die Wege der Spielleitung.
pub(crate) async fn admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    let daten = lage.einstellungen.daten.clone();
    let eigene = daten.join(ORDNER_SPIELLEITUNG);
    let ergebnis = match (anfrage.methode.as_str(), anfrage.pfad.as_str()) {
        ("GET", "/admin/cloud/uebersicht") => {
            let _s = sperre(lage);
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "konten": uebersicht(&daten) }),
            ))
        }
        ("GET", "/admin/cloud/eigene/stand") => {
            let _s = sperre(lage);
            let fach: Fach = lies(&eigene.join(FACH));
            Ok(Antwort::json(
                200,
                &serde_json::json!({ "version": fach.version, "aus": fach.aus, "stamm": fach.stamm }),
            ))
        }
        ("GET", "/admin/cloud/eigene") => {
            let _s = sperre(lage);
            gib_heraus(anfrage, &eigene)
        }
        ("POST", "/admin/cloud/eigene") => match json::<Schreiben>(anfrage, leser).await {
            Ok(s) => {
                let _s = sperre(lage);
                schreibe_fach(anfrage, &eigene, s)
            }
            Err(a) => Err(a),
        },
        ("POST", "/admin/cloud/eigene/aus") => {
            let _s = sperre(lage);
            let pfad = eigene.join(FACH);
            let alt: Fach = lies(&pfad);
            let fach = Fach {
                version: alt.version + 1,
                aus: true,
                geaendert: Some(jetzt()),
                stamm: alt.stamm,
                ..Fach::default()
            };
            schreibe(&pfad, &fach).map(|()| {
                Antwort::json(
                    200,
                    &serde_json::json!({ "aus": true, "version": fach.version }),
                )
            })
        }
        _ => Err(Antwort::fehler(404, "Gibt es nicht.")),
    };
    match ergebnis {
        Ok(a) | Err(a) => a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ein_fach_kommt_so_zurueck_wie_es_ging() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("x").join(FACH);
        let f = Fach {
            version: 3,
            verschluesselt: true,
            aus: false,
            geaendert: Some(7),
            daten: Some("abcd".into()),
            stamm: None,
        };
        assert!(schreibe(&p, &f).is_ok());
        assert_eq!(lies::<Fach>(&p), f);
        assert_eq!(lies::<Fach>(&tmp.path().join("fehlt")), Fach::default());
    }

    #[test]
    fn beim_zurueckspielen_bleibt_das_heutige_fach_oder_das_alte_ist_gekennzeichnet() {
        let tmp = tempfile::tempdir().unwrap();
        let (alt, neu) = (tmp.path().join("alt"), tmp.path().join("neu"));
        let lege = |wurzel: &Path, konto: &str, version: u64, zeit: u64, aus: bool| {
            let f = Fach {
                version,
                aus,
                geaendert: Some(zeit),
                daten: (!aus).then(|| format!("{konto}-{zeit}")),
                ..Fach::default()
            };
            assert!(schreibe(&kontoordner(wurzel, konto).join(FACH), &f).is_ok());
        };
        // weiter: lief seither weiter. frisch: Der Dienst fing neu an zu zählen.
        // aus: inzwischen ausgeschaltet. nurneu und nuralt gibt es nur einmal.
        for (konto, heute, damals) in [
            ("weiter", Some((9, 200, false)), Some((5, 100, false))),
            ("frisch", Some((1, 200, false)), Some((5, 100, false))),
            ("aus", Some((1, 200, true)), Some((5, 100, false))),
            ("nurneu", None, Some((5, 100, false))),
            ("nuralt", Some((3, 200, false)), None),
        ] {
            for (wurzel, f) in [(&alt, heute), (&neu, damals)] {
                if let Some((v, z, a)) = f {
                    lege(wurzel, konto, v, z, a);
                }
            }
        }
        // Die Freigabe ist seit der Sicherung zurückgenommen.
        let freigabe = kontoordner(&neu, "weiter").join(FUER_SPIELLEITUNG);
        std::fs::write(&freigabe, "{}").unwrap();
        nach_ruecksicherung(&alt, &neu, "s1").unwrap();
        let stand = |konto: &str| {
            let f: Fach = lies(&kontoordner(&neu, konto).join(FACH));
            (f.version, f.daten, f.stamm)
        };
        let s1 = Some("s1".to_string());
        assert_eq!(stand("weiter"), (9, Some("weiter-200".into()), None));
        assert_eq!(stand("frisch"), (6, Some("frisch-100".into()), s1.clone()));
        assert_eq!(stand("aus"), (1, None, None));
        assert_eq!(stand("nurneu"), (6, Some("nurneu-100".into()), s1));
        assert_eq!(stand("nuralt"), (3, Some("nuralt-200".into()), None));
        assert!(!freigabe.exists());
    }

    #[test]
    fn nur_saubere_kontonamen() {
        assert!(ist_kontoname("abc123"));
        for schlecht in ["", "../x", "A", "a b", &"a".repeat(65)] {
            assert!(!ist_kontoname(schlecht), "{schlecht}");
        }
    }
}
