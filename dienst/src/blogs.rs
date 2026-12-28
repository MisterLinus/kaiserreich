//! Die Blogs einer Kampagne (0.6.10): Beiträge kommen auch dann bei den
//! Mitspielern an, wenn die App der Spielleitung nicht läuft.
//!
//! Jeder Blog liegt hier verschlossen mit dem Schlüssel der Kampagne. Den
//! verteilt die App der Spielleitung an alle mit einem Platz; der Dienst
//! kennt ihn nicht. Er weiß nur, welches Konto mit welchem Bogen zu welcher
//! Kampagne gehört: Das hinterlegt die Spielleitung. Wer keinen Platz mehr
//! hat, liest und schreibt ab sofort nichts mehr. Wer schreibt, steht durch
//! die Sitzung fest: Unter fremdem Namen geht es nicht.
//!
//! ```text
//! blogs/<Kampagne>/mitglieder.json    wer dazugehört, und die Schlüsselrunde
//! blogs/<Kampagne>/<Bogen>.json       ein verschlossener Blog
//! blogs/<Kampagne>/<Bogen>/<Bild>.hex ein verschlossenes Bild daraus
//! ```
//!
//! Für Spieler: `GET /spieler/blogs`, `GET` und `POST
//! /spieler/blogs/<Kampagne>/<Bogen>[/<Bild>]`. Für die Spielleitung dasselbe
//! zum Lesen unter `/admin/blogs`, dazu `POST /admin/blogs/<Kampagne>`.

use crate::boegen::{ist_hex, ist_name, json, lies, schreibe};
use crate::melder::SPIELLEITUNG;
use crate::server::{Anfrage, Antwort, Lage, jetzt};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "blogs";
const MITGLIEDER: &str = "mitglieder.json";
const BILDER_JE_BLOG: usize = 200;

/// Wer zu einer Kampagne gehört.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Mitglieder {
    /// Welcher Schlüssel gilt. Die App leitet die Zahl daraus her; aus ihr
    /// folgt der Schlüssel nicht.
    pub runde: u64,
    /// Je Bogen das Konto, dem er gehört.
    pub boegen: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Blog {
    pub fassung: u64,
    /// Mit welchem Schlüssel er verschlossen ist.
    pub runde: u64,
    pub geaendert: u64,
    pub daten: String,
}

#[derive(Deserialize)]
struct Schreiben {
    runde: u64,
    daten: String,
}

#[derive(Serialize, Deserialize)]
struct Bild {
    daten: String,
}

fn sperre(lage: &Lage) -> std::sync::MutexGuard<'_, ()> {
    lage.blogs.lock().unwrap_or_else(|e| e.into_inner())
}

fn weg() -> Antwort {
    Antwort::fehler(404, "Gibt es nicht.")
}

fn kampagnen(daten: &Path) -> Vec<(String, Mitglieder)> {
    std::fs::read_dir(daten.join(ORDNER))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let m = lies::<Mitglieder>(&e.path().join(MITGLIEDER)).ok()??;
            ist_name(&name).then_some((name, m))
        })
        .collect()
}

/// Räumt weg, was zu keinem Bogen der Kampagne mehr gehört.
fn raeume(ordner: &Path, m: &Mitglieder) {
    for e in std::fs::read_dir(ordner).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let bogen = name.strip_suffix(".json").unwrap_or(&name);
        if name == MITGLIEDER || m.boegen.contains_key(bogen) {
            continue;
        }
        let _ = if e.path().is_dir() { std::fs::remove_dir_all(e.path()) } else { std::fs::remove_file(e.path()) };
    }
}

/// Nimmt ein gelöschtes Konto aus allen Kampagnen, samt seinen Blogs.
pub fn entferne(daten: &Path, konto: &str) -> std::io::Result<()> {
    for (name, mut m) in kampagnen(daten) {
        if m.boegen.values().any(|k| k == konto) {
            m.boegen.retain(|_, k| k != konto);
            let ordner = daten.join(ORDNER).join(name);
            crate::spielerarchiv::schreibe_atomar(&ordner.join(MITGLIEDER), &serde_json::to_vec(&m).map_err(std::io::Error::other)?)?;
            raeume(&ordner, &m);
        }
    }
    Ok(())
}

/// Konten, die zu einer Kampagne gehören.
pub fn konten(daten: &Path) -> BTreeSet<String> {
    kampagnen(daten).into_iter().flat_map(|(_, m)| m.boegen.into_values()).collect()
}

/// Je Blog Fassung und Schlüsselrunde, ohne Inhalt.
fn uebersicht(ordner: &Path, m: &Mitglieder) -> Result<serde_json::Value, Antwort> {
    let mut blogs = BTreeMap::new();
    for bogen in m.boegen.keys() {
        if let Some(b) = lies::<Blog>(&ordner.join(format!("{bogen}.json")))? {
            blogs.insert(bogen.clone(), serde_json::json!({ "fassung": b.fassung, "runde": b.runde }));
        }
    }
    Ok(serde_json::json!({ "runde": m.runde, "blogs": blogs }))
}

/// `konto` ist `None` für die Spielleitung.
async fn beantworte(
    lage: &Lage,
    konto: Option<&str>,
    rest: &str,
    anfrage: &Anfrage,
    leser: &mut BufReader<impl AsyncRead + Unpin + Send>,
) -> Result<Antwort, Antwort> {
    let daten = &lage.einstellungen.daten;
    let teile: Vec<&str> = rest.split('/').filter(|t| !t.is_empty()).collect();
    if teile.iter().any(|t| !ist_name(t)) {
        return Err(weg());
    }
    let darf = |m: &Mitglieder| konto.is_none_or(|k| m.boegen.values().any(|x| x == k));
    let methode = anfrage.methode.as_str();
    let Some((kampagne, teile)) = teile.split_first() else {
        if methode != "GET" {
            return Err(weg());
        }
        let _s = sperre(lage);
        let mut aus = BTreeMap::new();
        for (name, m) in kampagnen(daten).into_iter().filter(|(_, m)| darf(m)) {
            let u = uebersicht(&daten.join(ORDNER).join(&name), &m)?;
            aus.insert(name, u);
        }
        return Ok(Antwort::json(200, &serde_json::json!({ "kampagnen": aus })));
    };
    let ordner: PathBuf = daten.join(ORDNER).join(kampagne);
    // Den Körper lesen, bevor die Sperre gilt.
    if methode == "POST" && teile.is_empty() {
        if konto.is_some() {
            return Err(weg());
        }
        let neu: Mitglieder = json(anfrage, leser).await?;
        if neu.boegen.iter().any(|(b, k)| !ist_name(b) || !crate::cloud::ist_kontoname(k)) {
            return Err(Antwort::fehler(400, "Die Mitglieder sind ungültig."));
        }
        let _s = sperre(lage);
        let alt: Mitglieder = lies(&ordner.join(MITGLIEDER))?.unwrap_or_default();
        if neu != alt {
            schreibe(&ordner.join(MITGLIEDER), &neu)?;
            raeume(&ordner, &neu);
            lage.melder.melde(alt.boegen.values().chain(neu.boegen.values()).map(String::as_str).chain([SPIELLEITUNG]));
        }
        return Ok(Antwort::json(200, &serde_json::json!({ "runde": neu.runde })));
    }
    enum Neu {
        Blog(Schreiben),
        Bild(Bild),
    }
    let neu = match (methode, teile.len()) {
        ("POST", 1) if konto.is_some() => Some(Neu::Blog(json(anfrage, leser).await?)),
        ("POST", 2) if konto.is_some() => Some(Neu::Bild(json(anfrage, leser).await?)),
        ("GET", 1 | 2) => None,
        _ => return Err(weg()),
    };
    let _s = sperre(lage);
    let m: Mitglieder = lies(&ordner.join(MITGLIEDER))?.filter(|m| darf(m)).ok_or_else(weg)?;
    let bogen = teile[0];
    let besitzer = m.boegen.get(bogen).ok_or_else(weg)?;
    let datei = ordner.join(format!("{bogen}.json"));
    let Some(neu) = neu else {
        return match teile.get(1) {
            None => Ok(Antwort::json(200, &lies::<Blog>(&datei)?.ok_or_else(weg)?)),
            Some(bild) => Ok(Antwort::json(200, &lies::<Bild>(&ordner.join(bogen).join(format!("{bild}.hex")))?.ok_or_else(weg)?)),
        };
    };
    if konto != Some(besitzer.as_str()) {
        return Err(Antwort::fehler(403, "In diesen Blog schreibt nur, wem der Charakter gehört."));
    }
    match neu {
        Neu::Blog(s) => {
            if !ist_hex(&s.daten) {
                return Err(Antwort::fehler(400, "Der Blog ist nicht verschlossen."));
            }
            if s.runde != m.runde {
                return Err(Antwort::json(409, &serde_json::json!({ "fehler": "Die Kampagne hat einen neuen Schlüssel.", "art": "runde", "runde": m.runde })));
            }
            let alt: Blog = lies(&datei)?.unwrap_or_default();
            let b = Blog { fassung: alt.fassung + 1, runde: s.runde, geaendert: jetzt(), daten: s.daten };
            schreibe(&datei, &b)?;
            lage.melder.melde(m.boegen.values().map(String::as_str).chain([SPIELLEITUNG]));
            Ok(Antwort::json(200, &serde_json::json!({ "fassung": b.fassung })))
        }
        Neu::Bild(b) => {
            if !ist_hex(&b.daten) {
                return Err(Antwort::fehler(400, "Das Bild ist nicht verschlossen."));
            }
            let (o, bild) = (ordner.join(bogen), teile[1]);
            let pfad = o.join(format!("{bild}.hex"));
            if !pfad.exists() && std::fs::read_dir(&o).into_iter().flatten().count() >= BILDER_JE_BLOG {
                return Err(Antwort::fehler(413, "Dieser Blog hat zu viele Bilder."));
            }
            schreibe(&pfad, &b)?;
            Ok(Antwort::json(200, &serde_json::json!({ "gespeichert": true })))
        }
    }
}

pub(crate) async fn spieler(lage: &Lage, konto: &str, anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin + Send>) -> Antwort {
    let rest = anfrage.pfad.strip_prefix("/spieler/blogs").unwrap_or("/?");
    match beantworte(lage, Some(konto), rest, anfrage, leser).await {
        Ok(a) | Err(a) => a,
    }
}

pub(crate) async fn admin(lage: &Lage, anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin + Send>) -> Antwort {
    let rest = anfrage.pfad.strip_prefix("/admin/blogs").unwrap_or("/?");
    match beantworte(lage, None, rest, anfrage, leser).await {
        Ok(a) | Err(a) => a,
    }
}
