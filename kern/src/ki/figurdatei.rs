//! „Figur aus Datei“ (0.5.6): eine ZIP-Datei mit `figur.json` und den Bildern
//! einer Figur. Der Aufbau steht in docs/ki-bauplan.md. Hier wird nur gelesen
//! und geprüft; was zum Profil kommt, schreibt [`super::profile`].

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use serde::Deserialize;
use zip::ZipArchive;
use zip::result::ZipError;

use super::abgewiesen;
use super::profile::{Ausfuehrlichkeit, BEGRUESSUNGEN, Emblem, Figur, Figurbild, LAGEN, Tonfall};
use crate::fehler::{Ergebnis, Fehler};

/// So groß darf die Datei höchstens sein.
pub const DATEI_HOECHSTENS: u64 = 60 * 1024 * 1024;
const BILD_HOECHSTENS: u64 = 20 * 1024 * 1024;
const ANGABEN_HOECHSTENS: u64 = 1024 * 1024;
/// Ausgepackt zusammen. Eine kleine Datei kann sonst beliebig viel enthalten.
const ALLES_HOECHSTENS: u64 = 200 * 1024 * 1024;
const EINTRAEGE_HOECHSTENS: usize = 40;
const FORMAT: u32 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Angaben {
    format: u32,
    /// Für welches Profil die Figur gedacht ist.
    profil: String,
    name: String,
    #[serde(default)]
    persoenlichkeit: String,
    #[serde(default)]
    sprachstil: String,
    #[serde(default)]
    farbe: Option<String>,
    #[serde(default)]
    emblem: Option<Emblem>,
    #[serde(default)]
    ausfuehrlichkeit: Option<Ausfuehrlichkeit>,
    #[serde(default)]
    tonfall: Option<Tonfall>,
    #[serde(default)]
    sprueche: BTreeMap<String, Vec<String>>,
}

#[derive(Debug)]
pub struct Figurdatei {
    pub profil: String,
    pub figur: Figur,
    /// Stelle und Inhalt. Ob es wirklich Bilder sind, prüft, wer sie öffnet.
    pub bilder: Vec<(Figurbild, Vec<u8>)>,
}

/// Liest höchstens `grenze` Bytes, gleich was die Datei über ihre Größe sagt.
fn lies_eintrag(quelle: impl Read, name: &str, grenze: u64) -> Ergebnis<Vec<u8>> {
    let mut aus = Vec::new();
    quelle.take(grenze + 1).read_to_end(&mut aus).map_err(|_| abgewiesen(format!("„{name}“ in der Datei ist beschädigt.")))?;
    if aus.len() as u64 > grenze {
        return Err(abgewiesen(format!("„{name}“ in der Datei ist zu groß.")));
    }
    Ok(aus)
}

fn stelle(name: &str) -> Option<Figurbild> {
    let (stamm, endung) = name.rsplit_once('.')?;
    if !["png", "jpg", "jpeg", "webp"].contains(&endung.to_ascii_lowercase().as_str()) {
        return None;
    }
    match stamm {
        "grundbild" => Some(Figurbild::Portraet),
        "hintergrund" => Some(Figurbild::Hintergrund),
        lage => LAGEN.contains(&lage).then(|| Figurbild::Mimik(lage.to_string())),
    }
}

/// Prüft die ganze Datei. Was die App nicht kennt, wird abgewiesen, damit ein
/// Tippfehler im Namen eines Bildes auffällt.
pub fn lies(inhalt: &[u8]) -> Ergebnis<Figurdatei> {
    let kaputt = |f: ZipError| match f {
        ZipError::UnsupportedArchive(_) => abgewiesen("Diese Datei ist verschlüsselt oder anders gepackt, als die App es kann."),
        _ => abgewiesen("Diese Datei ist keine Figur oder beschädigt."),
    };
    let mut zip = ZipArchive::new(Cursor::new(inhalt)).map_err(kaputt)?;
    if zip.len() > EINTRAEGE_HOECHSTENS {
        return Err(abgewiesen(format!("In der Datei sind mehr als {EINTRAEGE_HOECHSTENS} Einträge.")));
    }
    let mut angaben: Option<Angaben> = None;
    let mut bilder: Vec<(Figurbild, Vec<u8>)> = Vec::new();
    let mut rest = ALLES_HOECHSTENS;
    for i in 0..zip.len() {
        let eintrag = zip.by_index(i).map_err(kaputt)?;
        let name: String = eintrag.name().chars().take(80).collect();
        if name == "figur.json" {
            let text = lies_eintrag(eintrag, &name, ANGABEN_HOECHSTENS)?;
            let text = text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&text);
            // Zuerst nur das Format: Eine neuere Figur hat vielleicht andere Angaben.
            let format = serde_json::from_slice::<serde_json::Value>(text).ok().and_then(|v| v.get("format")?.as_u64()).unwrap_or_default();
            if format > u64::from(FORMAT) {
                return Err(Fehler::FormatZuNeu { gefunden: u32::try_from(format).unwrap_or(u32::MAX), bekannt: FORMAT });
            }
            let a = serde_json::from_slice(text).map_err(|e| abgewiesen(format!("In „figur.json“ ist ein Fehler (Zeile {}, Spalte {}).", e.line(), e.column())))?;
            angaben = Some(a);
        } else if let Some(stelle) = stelle(&name) {
            if bilder.iter().any(|(da, _)| *da == stelle) {
                return Err(abgewiesen(format!("Zu „{name}“ gibt es in der Datei zwei Bilder.")));
            }
            let bild = lies_eintrag(eintrag, &name, BILD_HOECHSTENS.min(rest))?;
            rest -= bild.len() as u64;
            bilder.push((stelle, bild));
        } else {
            return Err(abgewiesen(format!("„{name}“ in der Datei kennt die App nicht. Erlaubt sind figur.json, grundbild, hintergrund und ein Bild je Lage.")));
        }
    }
    let a = angaben.ok_or_else(|| abgewiesen("In der Datei fehlt „figur.json“."))?;
    if a.format != FORMAT {
        return Err(abgewiesen("In „figur.json“ fehlt das Format."));
    }
    if let Some(lage) = a.sprueche.keys().find(|l| !LAGEN.contains(&l.as_str())) {
        return Err(abgewiesen(format!("Die Lage „{}“ kennt die App nicht.", lage.chars().take(40).collect::<String>())));
    }
    let mut sprueche: BTreeMap<String, Vec<String>> = a.sprueche.into_iter().map(|(l, s)| (l, s.into_iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect())).collect();
    if let Some((lage, _)) = sprueche.iter().find(|(_, s)| s.len() > BEGRUESSUNGEN) {
        return Err(abgewiesen(format!("Zur Lage „{lage}“ gehören höchstens {BEGRUESSUNGEN} Sprüche.")));
    }
    let figur = Figur {
        name: a.name.trim().to_string(),
        persoenlichkeit: a.persoenlichkeit,
        sprachstil: a.sprachstil,
        farbe: a.farbe,
        emblem: a.emblem.unwrap_or(Emblem::Feder),
        // Wer eine Figur einliest, will sie auch hören.
        ausfuehrlichkeit: a.ausfuehrlichkeit.unwrap_or(Ausfuehrlichkeit::Ausfuehrlich),
        tonfall: a.tonfall.unwrap_or(Tonfall::Sachlich),
        begruessungen: sprueche.remove("begruessung").unwrap_or_default(),
        sprueche: Some(sprueche),
        ..Figur::default()
    };
    Ok(Figurdatei { profil: a.profil, figur, bilder })
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn packe(eintraege: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, inhalt) in eintraege {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(inhalt).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    const FIGUR: &str = r##"{"format":1,"profil":"wiki-lektor","name":" Tinka ","farbe":"#336699","sprueche":{"begruessung":["Hallo."],"widerspruch":["Oha.","  "],"dritte_ablehnung":["Schon wieder."]}}"##;

    #[test]
    fn figurdatei_wird_ganz_gelesen() {
        let d = lies(&packe(&[("figur.json", FIGUR.as_bytes()), ("grundbild.png", b"a"), ("widerspruch.webp", b"b"), ("hintergrund.jpg", b"c")])).unwrap();
        assert_eq!((d.profil.as_str(), d.figur.name.as_str(), d.figur.begruessungen.len()), ("wiki-lektor", "Tinka", 1));
        assert_eq!(d.figur.sprueche.unwrap()["widerspruch"], ["Oha."]);
        assert_eq!(d.bilder.iter().map(|b| b.0.clone()).collect::<Vec<_>>(), [Figurbild::Portraet, Figurbild::Mimik("widerspruch".into()), Figurbild::Hintergrund]);
    }

    #[test]
    fn figurdatei_wird_mit_grund_abgewiesen() {
        let mit = |json: &str| packe(&[("figur.json", json.as_bytes())]);
        let zwei = packe(&[("figur.json", FIGUR.as_bytes()), ("fertig.png", b"a"), ("fertig.jpg", b"b")]);
        let gross = packe(&[("figur.json", FIGUR.as_bytes()), ("fertig.png", &vec![0; BILD_HOECHSTENS as usize + 1])]);
        let viele: Vec<String> = (0..=BEGRUESSUNGEN).map(|i| format!("\"{i}\"")).collect();
        for (inhalt, teil) in [
            (b"kein Archiv".to_vec(), "keine Figur"),
            (packe(&[("grundbild.png", b"a")]), "fehlt „figur.json“"),
            (packe(&[("figur.json", FIGUR.as_bytes()), ("../fertig.png", b"a")]), "kennt die App nicht"),
            (packe(&[("figur.json", FIGUR.as_bytes()), ("fertich.png", b"a")]), "fertich.png"),
            (zwei, "zwei Bilder"),
            (gross, "zu groß"),
            (mit("{"), "Zeile 1"),
            (mit(r#"{"profil":"wiki-lektor","name":"A"}"#), "Fehler"),
            (mit(r#"{"format":1,"profil":"wiki-lektor","name":"A","sprueche":{"froh":["x"]}}"#), "„froh“"),
            (mit(&format!(r#"{{"format":1,"profil":"wiki-lektor","name":"A","sprueche":{{"fertig":[{}]}}}}"#, viele.join(","))), "höchstens 20"),
        ] {
            let grund = lies(&inhalt).unwrap_err().to_string();
            assert!(grund.contains(teil), "{teil}: {grund}");
        }
        assert!(matches!(lies(&mit(r#"{"format":2,"neu":true}"#)), Err(Fehler::FormatZuNeu { gefunden: 2, .. })));
    }
}
