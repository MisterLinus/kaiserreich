//! Liefert Bilder, Videos, Musik, eigene Schriften und Präsentationen aus dem Datenordner an die Fenster.
//!
//! Die Oberfläche lädt Medien über Adressen wie
//! `http://medien.localhost/<Pfad>`. Hier wird geprüft, ob die Datei im
//! Datenordner liegt und ein Bild, Video oder Musikstück ist. Verschlüsselte
//! Dateien werden beim Ausliefern entschlüsselt, auch stückweise, damit ein
//! Video an jeder Stelle starten kann. Auf der Platte bleibt alles, wie es ist.
//!
//! Mit `?klein=<Pixel>` kommt ein Bild verkleinert, etwa für Stammbäume und
//! Kacheln. Die Vorschaubilder liegen nur im Arbeitsspeicher, nie auf der
//! Platte, damit von verschlüsselten Bildern nichts offen herumliegt.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::krypto;
use tauri::http::{Request, Response, StatusCode};
use tauri::{AppHandle, Manager};

use crate::{Zustand, sperre};

/// So viel geht höchstens in eine Antwort auf eine Teilanfrage.
const STUECK: u64 = 8 * 1024 * 1024;

fn inhaltsart(pfad: &Path) -> Option<&'static str> {
    let endung = pfad.extension()?.to_string_lossy().to_ascii_lowercase();
    Some(match endung.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "ogg" | "oga" => "audio/ogg",
        "opus" => "audio/opus",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "m4a" => "audio/mp4",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "pdf" => "application/pdf",
        _ => return None,
    })
}

/// Macht aus `%C3%A4` wieder `ä`.
fn entschluessle_adresse(text: &str) -> Option<String> {
    let roh = text.as_bytes();
    let mut aus = Vec::with_capacity(roh.len());
    let mut i = 0;
    while i < roh.len() {
        if roh[i] == b'%' {
            let wert = std::str::from_utf8(roh.get(i + 1..i + 3)?).ok()?;
            aus.push(u8::from_str_radix(wert, 16).ok()?);
            i += 3;
        } else {
            aus.push(roh[i]);
            i += 1;
        }
    }
    String::from_utf8(aus).ok()
}

/// Liest `bytes=100-199`, `bytes=100-` oder `bytes=-500`. Liefert Anfang und
/// Länge innerhalb einer Datei mit `gesamt` Byte.
fn teilbereich(kopf: &str, gesamt: u64) -> Option<(u64, u64)> {
    let (von, bis) = kopf.trim().strip_prefix("bytes=")?.split(',').next()?.trim().split_once('-')?;
    let (start, ende) = if von.is_empty() {
        let letzte: u64 = bis.parse().ok()?;
        (gesamt.saturating_sub(letzte), gesamt.checked_sub(1)?)
    } else {
        let start: u64 = von.parse().ok()?;
        let ende = if bis.is_empty() { gesamt.checked_sub(1)? } else { bis.parse::<u64>().ok()?.min(gesamt.checked_sub(1)?) };
        (start, ende)
    };
    (start <= ende).then(|| (start, (ende - start + 1).min(STUECK)))
}

/// Die Datei, die eine Adresse meint, sofern das Fenster sie laden darf.
fn erlaubte_datei(app: &AppHandle, adresse: &str) -> Result<PathBuf, StatusCode> {
    let zustand = app.state::<Zustand>();
    let wurzel = zustand.ort().ok_or(StatusCode::NOT_FOUND)?.pfad;
    let pfad = PathBuf::from(entschluessle_adresse(adresse.trim_start_matches('/')).ok_or(StatusCode::BAD_REQUEST)?);
    let harmlos = pfad.is_absolute() && !pfad.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir));
    let rel = pfad.strip_prefix(&wurzel).map_err(|_| StatusCode::FORBIDDEN)?;
    if !harmlos || inhaltsart(&pfad).is_none() {
        return Err(StatusCode::FORBIDDEN);
    }
    // Gesperrt gibt es nur den Hintergrund der App selbst, damit die
    // Anmeldung so aussieht wie gewohnt. Aus den Welten kommt nichts.
    // Ein Spieler bekommt Bilder nur an seinem eigenen PC: Dort liegt nur,
    // was er sehen darf (Schritt 10).
    let daten = Datenordner::neu(&wurzel);
    let spieler_daheim = daten.ist_spielerordner() && sperre(&zustand.spieler).is_some();
    let gesperrt = daten.ist_geschuetzt() && sperre(&zustand.anmeldung).is_none() && !spieler_daheim;
    if gesperrt && !rel.starts_with("hintergruende") {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(pfad)
}

/// Die erlaubten Größen für Vorschaubilder (längste Kante in Pixeln).
const KLEIN_GROESSEN: [u32; 3] = [240, 480, 960];
/// So viel Arbeitsspeicher dürfen die Vorschaubilder zusammen belegen.
const KLEIN_HOECHSTENS: usize = 96 * 1024 * 1024;

type Vorschauschluessel = (PathBuf, Option<SystemTime>, u32);

#[derive(Default)]
struct Vorschaulager {
    bilder: HashMap<Vorschauschluessel, (Arc<Vec<u8>>, &'static str, u64)>,
    belegt: usize,
    zaehler: u64,
}

fn vorschaulager() -> &'static Mutex<Vorschaulager> {
    static LAGER: OnceLock<Mutex<Vorschaulager>> = OnceLock::new();
    LAGER.get_or_init(Default::default)
}

/// Vergisst alle verkleinerten Bilder (Debug-Menü). Liefert, wie viele es waren.
pub(crate) fn leere_vorschaulager() -> usize {
    let mut lager = vorschaulager().lock().unwrap_or_else(|e| e.into_inner());
    let anzahl = lager.bilder.len();
    lager.bilder.clear();
    lager.belegt = 0;
    anzahl
}

/// Die gewünschte Größe aus `klein=…`, aufgerundet auf eine erlaubte.
fn kleine_groesse(abfrage: Option<&str>) -> Option<u32> {
    let wert: u32 = abfrage?.split('&').find_map(|teil| teil.strip_prefix("klein="))?.parse().ok()?;
    Some(KLEIN_GROESSEN.into_iter().find(|g| *g >= wert).unwrap_or(KLEIN_GROESSEN[KLEIN_GROESSEN.len() - 1]))
}

/// Verkleinert ein Bild. Mit Durchsichtigkeit als PNG, sonst als JPEG.
/// Ist es schon klein genug, bleibt es, wie es ist (`None`).
pub(crate) fn verkleinere(inhalt: &[u8], groesse: u32) -> Option<(Vec<u8>, &'static str)> {
    let bild = image::load_from_memory(inhalt).ok()?;
    if bild.width().max(bild.height()) <= groesse {
        return None;
    }
    let klein = bild.thumbnail(groesse, groesse);
    let mut aus = std::io::Cursor::new(Vec::new());
    if klein.color().has_alpha() {
        klein.write_to(&mut aus, image::ImageFormat::Png).ok()?;
        Some((aus.into_inner(), "image/png"))
    } else {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut aus, 85).encode_image(&klein.to_rgb8()).ok()?;
        Some((aus.into_inner(), "image/jpeg"))
    }
}

/// Ein Vorschaubild aus dem Lager oder frisch verkleinert.
fn vorschau(pfad: &Path, groesse: u32) -> Option<(Arc<Vec<u8>>, &'static str)> {
    let stand = std::fs::metadata(pfad).and_then(|m| m.modified()).ok();
    let schluessel = (pfad.to_path_buf(), stand, groesse);
    {
        let mut lager = vorschaulager().lock().unwrap_or_else(|e| e.into_inner());
        lager.zaehler += 1;
        let zaehler = lager.zaehler;
        if let Some((daten, art, zuletzt)) = lager.bilder.get_mut(&schluessel) {
            *zuletzt = zaehler;
            return Some((daten.clone(), art));
        }
    }
    let gesamt = krypto::inhaltsgroesse(pfad).ok()?;
    let (inhalt, _) = krypto::lies_bereich(pfad, 0, gesamt).ok()?;
    let (daten, art) = verkleinere(&inhalt, groesse).unwrap_or_else(|| (inhalt, inhaltsart(pfad).unwrap_or("application/octet-stream")));
    let daten = Arc::new(daten);
    let mut lager = vorschaulager().lock().unwrap_or_else(|e| e.into_inner());
    lager.zaehler += 1;
    let zaehler = lager.zaehler;
    lager.belegt += daten.len();
    if let Some((alt, _, _)) = lager.bilder.insert(schluessel, (daten.clone(), art, zaehler)) {
        lager.belegt -= alt.len();
    }
    // Zu voll: die am längsten nicht gebrauchten fliegen raus.
    while lager.belegt > KLEIN_HOECHSTENS && lager.bilder.len() > 1 {
        let Some(aeltester) = lager.bilder.iter().min_by_key(|(_, (_, _, z))| *z).map(|(k, _)| k.clone()) else { break };
        if let Some((weg, _, _)) = lager.bilder.remove(&aeltester) {
            lager.belegt -= weg.len();
        }
    }
    Some((daten, art))
}

fn leer(status: StatusCode) -> Response<Vec<u8>> {
    Response::builder().status(status).header("Cache-Control", "no-store").body(Vec::new()).expect("Eine leere Antwort ist immer gültig")
}

pub(crate) fn beantworte(app: &AppHandle, anfrage: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let pfad = match erlaubte_datei(app, anfrage.uri().path()) {
        Ok(pfad) => pfad,
        Err(status) => return leer(status),
    };
    let art = inhaltsart(&pfad).unwrap_or("application/octet-stream");
    if let Some(groesse) = kleine_groesse(anfrage.uri().query()).filter(|_| art.starts_with("image/")) {
        return match vorschau(&pfad, groesse) {
            Some((daten, art)) => Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", art)
                .header("Cache-Control", "no-store")
                .header("Access-Control-Allow-Origin", "*")
                .body(daten.as_ref().clone())
                .unwrap_or_else(|_| leer(StatusCode::INTERNAL_SERVER_ERROR)),
            None => leer(StatusCode::NOT_FOUND),
        };
    }
    let bereich = anfrage.headers().get("range").and_then(|w| w.to_str().ok());
    let gesamt = match krypto::inhaltsgroesse(&pfad) {
        Ok(gesamt) => gesamt,
        Err(Fehler::Datei { .. }) => return leer(StatusCode::NOT_FOUND),
        Err(_) => return leer(StatusCode::FORBIDDEN),
    };
    let (start, laenge, teil) = match bereich {
        None => (0, gesamt, false),
        Some(kopf) => match teilbereich(kopf, gesamt) {
            Some((start, laenge)) => (start, laenge, true),
            None => {
                return Response::builder()
                    .status(StatusCode::RANGE_NOT_SATISFIABLE)
                    .header("Content-Range", format!("bytes */{gesamt}"))
                    .body(Vec::new())
                    .expect("Eine leere Antwort ist immer gültig");
            }
        },
    };
    match krypto::lies_bereich(&pfad, start, laenge) {
        Ok((inhalt, gesamt)) => {
            let mut antwort = Response::builder()
                .header("Content-Type", art)
                .header("Accept-Ranges", "bytes")
                // Entschlüsseltes soll nirgends zwischengespeichert werden.
                .header("Cache-Control", "no-store")
                .header("Access-Control-Allow-Origin", "*");
            antwort = if teil {
                let ende = start + (inhalt.len() as u64).max(1) - 1;
                antwort.status(StatusCode::PARTIAL_CONTENT).header("Content-Range", format!("bytes {start}-{ende}/{gesamt}"))
            } else {
                antwort.status(StatusCode::OK)
            };
            antwort.body(inhalt).unwrap_or_else(|_| leer(StatusCode::INTERNAL_SERVER_ERROR))
        }
        Err(Fehler::Datei { .. }) => leer(StatusCode::NOT_FOUND),
        Err(_) => leer(StatusCode::FORBIDDEN),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adressen_und_teilbereiche() {
        assert_eq!(entschluessle_adresse("C%3A%5CDaten%5CK%C3%B6nig%20Bild.png").unwrap(), "C:\\Daten\\König Bild.png");
        assert!(entschluessle_adresse("kaputt%2").is_none() && entschluessle_adresse("%zz").is_none());

        assert_eq!(teilbereich("bytes=0-", 1000), Some((0, 1000)));
        assert_eq!(teilbereich("bytes=100-199", 1000), Some((100, 100)));
        assert_eq!(teilbereich("bytes=900-5000", 1000), Some((900, 100)));
        assert_eq!(teilbereich("bytes=-200", 1000), Some((800, 200)));
        assert_eq!(teilbereich("bytes=0-", 100 * 1024 * 1024), Some((0, STUECK)), "große Videos kommen stückweise");
        for kaputt in ["bytes=1000-", "bytes=5-2", "seiten=1-2", "bytes=a-b", "bytes=0-"] {
            let gesamt = if kaputt == "bytes=0-" { 0 } else { 1000 };
            assert_eq!(teilbereich(kaputt, gesamt), None, "{kaputt}");
        }
        assert_eq!(inhaltsart(Path::new("a/Film.MP4")), Some("video/mp4"));
        assert_eq!(inhaltsart(Path::new("a/geheim.md")), None, "Texte liefert dieser Weg nie aus");
        assert_eq!(inhaltsart(Path::new("a/schutz.toml")), None);
        assert_eq!(inhaltsart(Path::new("praesentationen/x/praesentation.pdf")), Some("application/pdf"));
    }

    #[test]
    fn vorschaubilder() {
        assert_eq!(kleine_groesse(Some("r=3&klein=200")), Some(240));
        assert_eq!(kleine_groesse(Some("klein=300")), Some(480));
        assert_eq!(kleine_groesse(Some("klein=5000")), Some(960));
        assert_eq!(kleine_groesse(Some("r=1")), None);
        assert_eq!(kleine_groesse(Some("klein=x")), None);
        let mut gross = image::RgbImage::new(1200, 800);
        for (x, y, p) in gross.enumerate_pixels_mut() {
            *p = image::Rgb([(x % 255) as u8, (y % 255) as u8, 90]);
        }
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(gross).write_to(&mut png, image::ImageFormat::Png).unwrap();
        let (klein, art) = verkleinere(png.get_ref(), 240).unwrap();
        assert_eq!(art, "image/jpeg", "ohne Durchsichtigkeit wird es ein JPEG");
        let gelesen = image::load_from_memory(&klein).unwrap();
        assert_eq!((gelesen.width(), gelesen.height()), (240, 160));
        assert!(klein.len() < 40_000);
        let mut wappen = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image::RgbaImage::new(600, 600)).write_to(&mut wappen, image::ImageFormat::Png).unwrap();
        assert_eq!(verkleinere(wappen.get_ref(), 240).unwrap().1, "image/png", "Durchsichtiges bleibt PNG");
        assert!(verkleinere(wappen.get_ref(), 960).is_none(), "kleine Bilder bleiben, wie sie sind");
    }
}
