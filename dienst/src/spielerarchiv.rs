//! Das gemeinsame Archiv (Schritt 12c).
//!
//! Die App der Spielleitung zerlegt das Wiki in Teile: jede Datei, wie ein
//! Spieler sie sieht, ist ein Teil. Jeder Teil ist schon auf ihrem PC mit
//! einem eigenen Schlüssel verschlossen; hier liegt er nur. Ein Teil, den
//! mehrere Spieler gleich sehen, liegt einmal da.
//!
//! Zu jedem Konto gehört ein Schlüsselbund, verschlossen mit dem
//! Kontoschlüssel des Spielers. Lesen kann ihn nur seine App. Offen steht
//! hier nur, welche Teile das Konto laden darf (`zugriff.json`), und davon
//! gibt der Dienst jedem nur seine eigenen heraus.
//!
//! ```text
//! spielerarchiv/teile/<Teil>        verschlossener Teil (32 Hexzeichen)
//! spielerarchiv/buende/<Konto>.bin  verschlossener Schlüsselbund
//! spielerarchiv/zugriff.json        Konto: Stand und erlaubte Teile
//! ```
//!
//! Für die Spielleitung:
//!
//! - `POST /admin/archiv/fehlende`: welche der genannten Teile noch fehlen.
//! - `PUT /admin/archiv/teile/<Teil>`: einen Teil ablegen.
//! - `PUT /admin/archiv/buende/<Konto>`: Bund und erlaubte Teile eines
//!   Kontos; nur, wenn alle seine Teile schon da sind.
//! - `POST /admin/archiv/aufraeumen`: Bünde anderer Konten und Teile, die
//!   niemand mehr braucht, entfernen.
//! - `GET /admin/archiv/teile` und `GET /admin/archiv/teile/<Teil>`: für die
//!   Rück-Sicherung, die Teile nur einmal holt.
//!
//! Für Spieler mit Sitzung: `GET /spieler/archiv/stand`, `…/bund` und
//! `…/teile/<Teil>`.

use crate::server::{Anfrage, Antwort, Lage, koerper_nach};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "spielerarchiv";
pub const TEILE: &str = "teile";
const BUENDE: &str = "buende";
const ZUGRIFF: &str = "zugriff.json";
/// Ein Teil darf 4 GB Inhalt haben (Linus, 20.12.: auch große Bilder
/// sollen mit); dazu kommt sein Schloss.
pub const TEIL_HOECHSTENS: u64 = 4 * 1024 * 1024 * 1024 + 64 * 1024 * 1024;
const BUND_HOECHSTENS: u64 = 64 * 1024 * 1024;
const LISTE_HOECHSTENS: u64 = 16 * 1024 * 1024;

/// Was ein Konto laden darf.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Kontozugriff {
    /// Kennung des aktuellen Bundes. Ändert er sich, lädt die Spieler-App neu.
    pub stand: String,
    pub teile: BTreeSet<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Zugriff {
    #[serde(default)]
    pub konten: BTreeMap<String, Kontozugriff>,
}

impl Zugriff {
    pub fn lies(daten: &Path) -> Self {
        std::fs::read(daten.join(ORDNER).join(ZUGRIFF))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn speichere(&self, daten: &Path) -> std::io::Result<()> {
        let ziel = daten.join(ORDNER).join(ZUGRIFF);
        schreibe_atomar(
            &ziel,
            &serde_json::to_vec(self).map_err(std::io::Error::other)?,
        )
    }

    /// Alle Teile, die irgendein Konto braucht.
    fn gebraucht(&self) -> BTreeSet<&String> {
        self.konten.values().flat_map(|k| &k.teile).collect()
    }
}

pub(crate) fn schreibe_atomar(ziel: &Path, inhalt: &[u8]) -> std::io::Result<()> {
    if let Some(o) = ziel.parent() {
        std::fs::create_dir_all(o)?;
    }
    let tmp = ziel.with_extension("neu");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(inhalt)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(tmp, ziel)
}

/// Ein Teil heißt nach 16 Byte in Hex, sonst nichts.
pub fn ist_teilname(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn ist_kontoname(k: &str) -> bool {
    (1..=64).contains(&k.len())
        && k.bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
}

fn teilpfad(daten: &Path, id: &str) -> PathBuf {
    daten.join(ORDNER).join(TEILE).join(id)
}

fn bundpfad(daten: &Path, konto: &str) -> PathBuf {
    daten.join(ORDNER).join(BUENDE).join(format!("{konto}.bin"))
}

fn zugriff(lage: &Lage) -> std::sync::MutexGuard<'_, Zugriff> {
    lage.archiv.lock().unwrap_or_else(|e| e.into_inner())
}

/// Schreibt, aber nicht mehr als erlaubt.
struct Grenze<W> {
    innen: W,
    offen: u64,
}

impl<W: Write> Write for Grenze<W> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if b.len() as u64 > self.offen {
            return Err(std::io::Error::other("zu groß"));
        }
        self.offen -= b.len() as u64;
        self.innen.write_all(b)?;
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.innen.flush()
    }
}

pub(crate) async fn koerper(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
    hoechstens: u64,
) -> Result<Vec<u8>, Antwort> {
    let mut g = Grenze {
        innen: Vec::new(),
        offen: hoechstens,
    };
    koerper_nach(anfrage, leser, &mut g)
        .await
        .map_err(|f| match f.kind() {
            std::io::ErrorKind::ConnectionAborted => Antwort::fehler(503, &f.to_string()),
            _ => Antwort::fehler(413, "Die Anfrage ist zu groß oder unvollständig."),
        })?;
    Ok(g.innen)
}

async fn json<T: serde::de::DeserializeOwned>(
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin>,
) -> Result<T, Antwort> {
    let b = koerper(anfrage, leser, LISTE_HOECHSTENS).await?;
    serde_json::from_slice(&b).map_err(|f| Antwort::fehler(400, &format!("Unlesbar: {f}")))
}

/// Schickt eine Datei in Stücken: Große Teile passen nicht in den Speicher
/// des Servers.
fn bytes(pfad: &Path) -> Antwort {
    use std::io::Read;
    let Ok(mut datei) = std::fs::File::open(pfad) else {
        return Antwort::fehler(404, "Gibt es nicht.");
    };
    let (tx, rx) = tokio::sync::mpsc::channel::<std::io::Result<Vec<u8>>>(8);
    tokio::task::spawn_blocking(move || {
        let mut puffer = vec![0u8; 256 * 1024];
        loop {
            match datei.read(&mut puffer) {
                Ok(0) => break,
                Ok(n) => {
                    if tx.blocking_send(Ok(puffer[..n].to_vec())).is_err() {
                        break;
                    }
                }
                Err(f) => {
                    let _ = tx.blocking_send(Err(f));
                    break;
                }
            }
        }
    });
    Antwort::Strom { rx }
}

#[derive(Deserialize)]
struct Liste {
    #[serde(default)]
    teile: Vec<String>,
}

#[derive(Deserialize)]
struct Konten {
    #[serde(default)]
    konten: Vec<String>,
}

/// Der offene Kopf eines Bundes beim Hochladen.
#[derive(Deserialize)]
struct Bundkopf {
    stand: String,
    teile: BTreeSet<String>,
}

#[derive(Serialize)]
struct Teilangabe {
    id: String,
    groesse: u64,
}

/// Alle Teile mit Größe, sortiert.
/// So lange bleibt ein Teil, den noch kein Bund nennt. Ein Hochladen, das
/// gerade läuft (etwa der erste Abgleich der Geräte, Schritt 12f), nennt
/// seine Teile erst am Ende; ein Aufräumen dazwischen darf sie nicht nehmen.
const SCHONFRIST: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

fn ist_frisch(pfad: &Path) -> bool {
    std::fs::metadata(pfad)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_none_or(|alter| alter < SCHONFRIST)
}

pub fn teile(daten: &Path) -> Vec<(String, u64)> {
    let mut aus: Vec<(String, u64)> = std::fs::read_dir(daten.join(ORDNER).join(TEILE))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            let m = e.metadata().ok()?;
            (ist_teilname(&id) && m.is_file()).then_some((id, m.len()))
        })
        .collect();
    aus.sort();
    aus
}

/// Entfernt Reste abgebrochener Uploads (`<Teil>.empfang-<Zeit>`), etwa nach
/// einem Neustart mittendrin. Was noch ankommen kann, bleibt.
fn raeume_empfangsreste(daten: &Path) {
    for e in std::fs::read_dir(daten.join(ORDNER).join(TEILE))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = e.file_name().to_string_lossy().into_owned();
        let ist_rest = name
            .split_once(".empfang-")
            .is_some_and(|(id, _)| ist_teilname(id));
        if ist_rest && !ist_frisch(&e.path()) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

pub(crate) async fn admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Antwort {
    match weg_admin(lage, anfrage, leser).await {
        Ok(a) | Err(a) => a,
    }
}

async fn weg_admin(
    lage: &Lage,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Result<Antwort, Antwort> {
    let daten = lage.einstellungen.daten.clone();
    let pfad = anfrage.pfad.as_str();
    let ok = |w: serde_json::Value| Ok(Antwort::json(200, &w));
    match anfrage.methode.as_str() {
        "POST" if pfad == "/admin/archiv/fehlende" => {
            let l: Liste = json(anfrage, leser).await?;
            let fehlende: Vec<&String> = l
                .teile
                .iter()
                .filter(|id| !ist_teilname(id) || !teilpfad(&daten, id).is_file())
                .collect();
            ok(serde_json::json!({ "fehlende": fehlende }))
        }
        "GET" if pfad == "/admin/archiv/teile" => {
            let liste: Vec<Teilangabe> = teile(&daten)
                .into_iter()
                .map(|(id, groesse)| Teilangabe { id, groesse })
                .collect();
            ok(serde_json::json!({ "teile": liste }))
        }
        "GET" if pfad == "/admin/archiv/stand" => {
            let staende: BTreeMap<String, String> = zugriff(lage)
                .konten
                .iter()
                .map(|(k, z)| (k.clone(), z.stand.clone()))
                .collect();
            ok(serde_json::json!({ "konten": staende }))
        }
        "GET" => match pfad.strip_prefix("/admin/archiv/teile/") {
            Some(id) if ist_teilname(id) => Ok(bytes(&teilpfad(&daten, id))),
            _ => Err(Antwort::fehler(404, "Gibt es nicht.")),
        },
        "PUT" if pfad.starts_with("/admin/archiv/teile/") => {
            let id = &pfad["/admin/archiv/teile/".len()..];
            if !ist_teilname(id) {
                return Err(Antwort::fehler(400, "Kein gültiger Teil."));
            }
            let ziel = teilpfad(&daten, id);
            let tmp = ziel.with_extension(format!("empfang-{}", crate::server::jetzt()));
            let ergebnis = async {
                std::fs::create_dir_all(ziel.parent().expect("hat einen Ordner"))?;
                let mut g = Grenze {
                    innen: std::io::BufWriter::new(std::fs::File::create(&tmp)?),
                    offen: TEIL_HOECHSTENS,
                };
                koerper_nach(anfrage, leser, &mut g).await?;
                let f = g.innen.into_inner().map_err(|e| e.into_error())?;
                f.sync_all()?;
                drop(f);
                std::fs::rename(&tmp, &ziel)
            }
            .await;
            if let Err(f) = ergebnis {
                let _ = std::fs::remove_file(&tmp);
                return Err(Antwort::fehler(413, &format!("Der Teil kam nicht an: {f}")));
            }
            ok(serde_json::json!({ "gespeichert": id }))
        }
        "PUT" if pfad.starts_with("/admin/archiv/buende/") => {
            let konto = &pfad["/admin/archiv/buende/".len()..];
            if !ist_kontoname(konto) {
                return Err(Antwort::fehler(400, "Kein gültiges Konto."));
            }
            let roh = koerper(anfrage, leser, BUND_HOECHSTENS).await?;
            let laenge = roh
                .get(..4)
                .map(|l| u32::from_le_bytes(l.try_into().expect("vier Byte")) as usize)
                .filter(|l| 4 + l <= roh.len())
                .ok_or_else(|| Antwort::fehler(400, "Der Bund ist unvollständig."))?;
            let kopf: Bundkopf = serde_json::from_slice(&roh[4..4 + laenge])
                .map_err(|f| Antwort::fehler(400, &format!("Unlesbar: {f}")))?;
            if kopf.stand.is_empty() || kopf.teile.iter().any(|t| !ist_teilname(t)) {
                return Err(Antwort::fehler(400, "Der Bund nennt ungültige Teile."));
            }
            let fehlende: Vec<&String> = kopf
                .teile
                .iter()
                .filter(|t| !teilpfad(&daten, t).is_file())
                .collect();
            if !fehlende.is_empty() {
                return Err(Antwort::json(
                    409,
                    &serde_json::json!({ "fehler": "Es fehlen noch Teile.", "fehlende": fehlende }),
                ));
            }
            let mut z = zugriff(lage);
            schreibe_atomar(&bundpfad(&daten, konto), &roh[4 + laenge..])
                .map_err(|f| Antwort::fehler(500, &f.to_string()))?;
            let mut neu = z.clone();
            neu.konten.insert(
                konto.to_string(),
                Kontozugriff {
                    stand: kopf.stand.clone(),
                    teile: kopf.teile,
                },
            );
            neu.speichere(&daten)
                .map_err(|f| Antwort::fehler(500, &f.to_string()))?;
            *z = neu;
            ok(serde_json::json!({ "stand": kopf.stand }))
        }
        "POST" if pfad == "/admin/archiv/aufraeumen" => {
            let k: Konten = json(anfrage, leser).await?;
            let bleiben: BTreeSet<String> = k.konten.into_iter().collect();
            let mut z = zugriff(lage);
            let mut neu = z.clone();
            let weg: Vec<String> = neu
                .konten
                .keys()
                .filter(|k| !bleiben.contains(*k))
                .cloned()
                .collect();
            for konto in &weg {
                neu.konten.remove(konto);
            }
            neu.speichere(&daten)
                .map_err(|f| Antwort::fehler(500, &f.to_string()))?;
            *z = neu;
            for konto in &weg {
                if ist_kontoname(konto) {
                    let _ = std::fs::remove_file(bundpfad(&daten, konto));
                }
            }
            let mut gebraucht = z.gebraucht();
            // Schritt 12f: auch was der Bund der Geräte braucht, bleibt.
            let geraete = crate::geraete::teile(&daten);
            gebraucht.extend(geraete.iter());
            let mut entfernt = 0;
            for (id, _) in teile(&daten) {
                let pfad = teilpfad(&daten, &id);
                if !gebraucht.contains(&id)
                    && !ist_frisch(&pfad)
                    && std::fs::remove_file(&pfad).is_ok()
                {
                    entfernt += 1;
                }
            }
            raeume_empfangsreste(&daten);
            ok(serde_json::json!({ "konten": weg.len(), "teile": entfernt }))
        }
        _ => Err(Antwort::fehler(404, "Gibt es nicht.")),
    }
}

/// Die Wege eines angemeldeten Spielers. `konto` steht durch die Sitzung fest.
pub(crate) fn spieler(lage: &Lage, konto: &str, pfad: &str) -> Antwort {
    let daten = &lage.einstellungen.daten;
    let erlaubt = |id: &str| {
        zugriff(lage)
            .konten
            .get(konto)
            .is_some_and(|k| k.teile.contains(id))
    };
    match pfad {
        "/spieler/archiv/stand" => {
            let stand = zugriff(lage).konten.get(konto).map(|k| k.stand.clone());
            Antwort::json(200, &serde_json::json!({ "stand": stand }))
        }
        "/spieler/archiv/bund" if ist_kontoname(konto) => bytes(&bundpfad(daten, konto)),
        p => match p.strip_prefix("/spieler/archiv/teile/") {
            // Fremde und fehlende Teile sehen gleich aus.
            Some(id) if ist_teilname(id) && erlaubt(id) => bytes(&teilpfad(daten, id)),
            _ => Antwort::fehler(404, "Gibt es nicht."),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_saubere_namen_gelten() {
        assert!(ist_teilname("0123456789abcdef0123456789abcdef"));
        for schlecht in [
            "",
            "0123456789ABCDEF0123456789abcdef",
            "../456789abcdef0123456789abcdef0",
            "0123456789abcdef0123456789abcde",
            "0123456789abcdef0123456789abcdeg",
        ] {
            assert!(!ist_teilname(schlecht), "{schlecht}");
        }
        assert!(ist_kontoname("abc123"));
        assert!(!ist_kontoname("../x") && !ist_kontoname("") && !ist_kontoname("A"));
    }

    #[test]
    fn der_zugriff_kommt_so_zurueck_wie_er_ging() {
        let tmp = tempfile::tempdir().unwrap();
        let mut z = Zugriff::default();
        z.konten.insert(
            "bena".into(),
            Kontozugriff {
                stand: "s1".into(),
                teile: ["0123456789abcdef0123456789abcdef".to_string()].into(),
            },
        );
        z.speichere(tmp.path()).unwrap();
        assert_eq!(Zugriff::lies(tmp.path()), z);
        assert_eq!(Zugriff::lies(&tmp.path().join("leer")), Zugriff::default());
    }
}
