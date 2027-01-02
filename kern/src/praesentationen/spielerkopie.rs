//! Die Kopie einer PowerPoint-Präsentation für einen Spieler (Schritt 11).
//!
//! Eine `.pptx` ist ein ZIP-Archiv aus XML-Teilen. Für Spieler fällt heraus,
//! was nur die Spielleitung sehen soll, und zwar ganz, nicht nur versteckt:
//!
//! - ausgeblendete Folien (`show="0"`), mit ihrem Platz in der Reihenfolge,
//!   ihren Abschnitten und ihren Notizen;
//! - die Sprechernotizen aller Folien;
//! - Kommentare und ihre Verfasser;
//! - die Folientitel und Zahlen in `docProps/app.xml` und das Vorschaubild,
//!   die sonst ausgeblendete Folien verraten könnten;
//! - eigene Bildschirmpräsentationen, die auf ausgeblendete Folien zeigen;
//! - Verweise auf Wiki-Artikel, die der Spieler nicht sehen darf. Der Text
//!   bleibt stehen, nur der Link fällt weg.
//!
//! Gelesen und geschrieben wird als Text, ohne die Datei neu aufzubauen: Was
//! die App nicht kennt, bleibt, wie es ist. Fällt ein Teil weg, verschwinden
//! auch alle Beziehungen dorthin und die Links, die sie benutzen.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::fehler::{Ergebnis, Fehler};

/// Wohin Verweise der App auf Artikel zeigen (siehe `deckcraft.ts`).
const VERWEIS_ADRESSE: &str = "https://kaiserreich.invalid/artikel/";
const INHALTSARTEN: &str = "[Content_Types].xml";
const PRAESENTATION: &str = "ppt/presentation.xml";

/// Die Kopie und wohin jede Folie gewandert ist.
#[derive(Debug, Clone, PartialEq)]
pub struct Spielerkopie {
    pub daten: Vec<u8>,
    /// Je Folie der alten Datei (ab 0) ihr Platz in der Kopie; `None`, wenn
    /// sie ausgeblendet war und fehlt.
    pub folien: Vec<Option<u32>>,
}

fn kaputt() -> Fehler {
    Fehler::KeinePraesentation("praesentation.pptx".into())
}

/// Der Wert eines Attributs in einem Start-Tag, ohne Auflösen von Entitäten.
fn attribut(tag: &str, name: &str) -> Option<String> {
    for anfz in ['"', '\''] {
        let muster = format!(" {name}={anfz}");
        if let Some(start) = tag.find(&muster) {
            let rest = &tag[start + muster.len()..];
            return rest.find(anfz).map(|ende| rest[..ende].to_string());
        }
    }
    None
}

/// Alle Elemente `<name …/>` oder `<name …>…</name>` mit ihrem Platz im Text.
fn elemente(xml: &str, name: &str) -> Vec<(usize, usize)> {
    let auf = format!("<{name}");
    let zu = format!("</{name}>");
    let mut aus = Vec::new();
    let mut ab = 0;
    while let Some(fund) = xml[ab..].find(&auf) {
        let start = ab + fund;
        let nach = xml[start + auf.len()..].chars().next();
        // `<p:sldId` ist nicht `<p:sldIdLst`.
        if !matches!(nach, Some(' ' | '>' | '/' | '\n' | '\r' | '\t')) {
            ab = start + auf.len();
            continue;
        }
        let Some(tagende) = xml[start..].find('>').map(|i| start + i + 1) else {
            break;
        };
        let ende = if xml[..tagende].ends_with("/>") {
            tagende
        } else {
            match xml[tagende..].find(&zu) {
                Some(i) => tagende + i + zu.len(),
                None => tagende,
            }
        };
        aus.push((start, ende));
        ab = ende;
    }
    aus
}

/// Entfernt die Elemente, für deren Start-Tag `weg` zutrifft.
fn ohne(xml: &str, name: &str, mut weg: impl FnMut(&str) -> bool) -> String {
    let mut aus = String::with_capacity(xml.len());
    let mut bis = 0;
    for (start, ende) in elemente(xml, name) {
        let tagende = xml[start..].find('>').map_or(ende, |i| start + i + 1);
        if weg(&xml[start..tagende]) {
            aus.push_str(&xml[bis..start]);
            bis = ende;
        }
    }
    aus.push_str(&xml[bis..]);
    aus
}

/// Der Teil, auf den ein Ziel zeigt, gesehen vom Ordner `basis` aus.
fn loese(basis: &str, ziel: &str) -> String {
    let mut teile: Vec<&str> = if ziel.starts_with('/') {
        Vec::new()
    } else {
        basis.split('/').filter(|t| !t.is_empty()).collect()
    };
    for t in ziel.trim_start_matches('/').split('/') {
        match t {
            "" | "." => {}
            ".." => {
                teile.pop();
            }
            _ => teile.push(t),
        }
    }
    teile.join("/")
}

/// Die Beziehungsdatei eines Teils: `ppt/slides/slide1.xml` hat
/// `ppt/slides/_rels/slide1.xml.rels`, das Paket selbst `_rels/.rels`.
fn beziehungen_von(teil: &str) -> String {
    match teil.rsplit_once('/') {
        Some((ordner, datei)) => format!("{ordner}/_rels/{datei}.rels"),
        None => format!("_rels/{teil}.rels"),
    }
}

/// Der Teil, zu dem eine Beziehungsdatei gehört, und sein Ordner.
fn teil_von(rels: &str) -> Option<(String, String)> {
    let (ordner, datei) = rels.rsplit_once("_rels/")?;
    let teil = datei.strip_suffix(".rels")?;
    let ordner = ordner.trim_end_matches('/');
    Some((
        format!("{ordner}{}{teil}", if ordner.is_empty() { "" } else { "/" }),
        ordner.to_string(),
    ))
}

/// Ist die Folie ausgeblendet? Das steht im Start-Tag `<p:sld … show="0">`.
fn ausgeblendet(folie: &str) -> bool {
    elemente(folie, "p:sld").first().is_some_and(|(start, _)| {
        let tag = &folie[*start
            ..folie[*start..]
                .find('>')
                .map_or(folie.len(), |i| start + i + 1)];
        matches!(attribut(tag, "show").as_deref(), Some("0" | "false"))
    })
}

/// Die Kennung hinter einem Verweis der App, sonst `None`.
fn verwiesener_artikel(ziel: &str) -> Option<String> {
    let rest = ziel.strip_prefix(VERWEIS_ADRESSE)?;
    let kennung = rest.split(['?', '#', '/']).next().unwrap_or_default();
    Some(kennung.to_string())
}

/// Auf welche Artikel eine Folie verlinkt.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Folienlinks {
    pub ausgeblendet: bool,
    pub artikel: BTreeSet<String>,
}

/// Die Links aller Folien in ihrer Reihenfolge. Bilder und Videos der Datei
/// packt sie dafür nicht aus.
pub fn folienlinks(daten: &[u8]) -> Ergebnis<Vec<Folienlinks>> {
    let mut archiv = ZipArchive::new(Cursor::new(daten)).map_err(|_| kaputt())?;
    let mut text = |name: &str| -> Option<String> {
        let mut b = Vec::new();
        archiv.by_name(name).ok()?.read_to_end(&mut b).ok()?;
        Some(String::from_utf8_lossy(&b).into_owned())
    };
    let praes = text(PRAESENTATION).ok_or_else(kaputt)?;
    let rels = text(&beziehungen_von(PRAESENTATION)).ok_or_else(kaputt)?;
    let ziele: BTreeMap<String, String> = elemente(&rels, "Relationship").into_iter().filter_map(|(s, e)| Some((attribut(&rels[s..e], "Id")?, loese("ppt", &attribut(&rels[s..e], "Target")?)))).collect();
    let folien = elemente(&praes, "p:sldId").into_iter().map(|(s, e)| {
        let teil = attribut(&praes[s..e], "r:id").and_then(|id| ziele.get(&id)).cloned().unwrap_or_default();
        let links = text(&beziehungen_von(&teil)).unwrap_or_default();
        Folienlinks {
            ausgeblendet: text(&teil).is_some_and(|f| ausgeblendet(&f)),
            artikel: elemente(&links, "Relationship").into_iter().filter_map(|(s, e)| verwiesener_artikel(&attribut(&links[s..e], "Target")?)).collect(),
        }
    });
    Ok(folien.collect())
}

/// Macht aus einer PowerPoint-Datei die Kopie für einen Spieler.
/// `sichtbar` sagt, ob er einen Artikel (Kennung) sehen darf.
pub fn pptx_fuer_spieler(daten: &[u8], sichtbar: &dyn Fn(&str) -> bool) -> Ergebnis<Spielerkopie> {
    let mut archiv = ZipArchive::new(Cursor::new(daten)).map_err(|_| kaputt())?;
    let mut teile: Vec<(String, Vec<u8>)> = Vec::with_capacity(archiv.len());
    for i in 0..archiv.len() {
        let mut eintrag = archiv.by_index(i).map_err(|_| kaputt())?;
        if eintrag.is_dir() {
            continue;
        }
        let mut inhalt = Vec::with_capacity(eintrag.size() as usize);
        eintrag.read_to_end(&mut inhalt).map_err(|_| kaputt())?;
        teile.push((eintrag.name().to_string(), inhalt));
    }
    let text = |teile: &[(String, Vec<u8>)], name: &str| -> Option<String> {
        teile
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
    };

    // Die Folien in ihrer Reihenfolge.
    let praes = text(&teile, PRAESENTATION).ok_or_else(kaputt)?;
    let praes_rels = text(&teile, &beziehungen_von(PRAESENTATION)).ok_or_else(kaputt)?;
    let ziele: BTreeMap<String, String> = elemente(&praes_rels, "Relationship")
        .into_iter()
        .filter_map(|(s, e)| {
            let tag = &praes_rels[s..e];
            Some((
                attribut(tag, "Id")?,
                loese("ppt", &attribut(tag, "Target")?),
            ))
        })
        .collect();
    let mut folien = Vec::new();
    let mut weg: BTreeSet<String> = BTreeSet::new();
    let mut weg_ids: BTreeSet<String> = BTreeSet::new();
    let mut weg_rids: BTreeSet<String> = BTreeSet::new();
    let mut neu = 0u32;
    for (s, e) in elemente(&praes, "p:sldId") {
        let tag = &praes[s..e];
        let rid = attribut(tag, "r:id").unwrap_or_default();
        let teil = ziele.get(&rid).cloned().unwrap_or_default();
        if text(&teile, &teil).is_some_and(|f| ausgeblendet(&f)) {
            folien.push(None);
            weg.insert(teil.clone());
            weg.insert(beziehungen_von(&teil));
            weg_ids.extend(attribut(tag, "id"));
            weg_rids.insert(rid);
        } else {
            folien.push(Some(neu));
            neu += 1;
        }
    }

    // Was sonst wegfällt: Notizen, Kommentare und das Vorschaubild.
    for (name, _) in &teile {
        let notizen = name.starts_with("ppt/notesSlides/");
        let kommentar = name.starts_with("ppt/comments/")
            || name == "ppt/commentAuthors.xml"
            || name == "ppt/authors.xml";
        let vorschau = name.starts_with("docProps/thumbnail");
        if notizen || kommentar || vorschau {
            weg.insert(name.clone());
        }
    }

    // Beziehungen auf Weggefallenes und auf geheime Artikel fallen auch weg,
    // dazu die Links, die sie benutzen.
    let mut ohne_links: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut neu_text: BTreeMap<String, String> = BTreeMap::new();
    for (name, bytes) in &teile {
        if weg.contains(name) {
            continue;
        }
        let Some((teil, ordner)) = name.ends_with(".rels").then(|| teil_von(name)).flatten() else {
            continue;
        };
        let xml = String::from_utf8_lossy(bytes).into_owned();
        let mut entfernt = BTreeSet::new();
        let gefiltert = ohne(&xml, "Relationship", |tag| {
            let ziel = attribut(tag, "Target").unwrap_or_default();
            let extern_ = attribut(tag, "TargetMode").is_some_and(|m| m == "External");
            let raus = if extern_ {
                verwiesener_artikel(&ziel).is_some_and(|k| !sichtbar(&k))
            } else {
                weg.contains(&loese(&ordner, &ziel))
            };
            if raus {
                entfernt.extend(attribut(tag, "Id"));
            }
            raus
        });
        if !entfernt.is_empty() {
            neu_text.insert(name.clone(), gefiltert);
            ohne_links.insert(teil, entfernt);
        }
    }

    for (name, bytes) in &teile {
        if weg.contains(name) || neu_text.contains_key(name) {
            continue;
        }
        let ids = ohne_links.get(name);
        let mut xml: Option<String> = None;
        if let Some(ids) = ids {
            let mut t = String::from_utf8_lossy(bytes).into_owned();
            for link in ["a:hlinkClick", "a:hlinkHover", "a:hlinkMouseOver"] {
                t = ohne(&t, link, |tag| {
                    attribut(tag, "r:id").is_some_and(|r| ids.contains(&r))
                });
            }
            xml = Some(t);
        }
        if name == PRAESENTATION {
            let mut t = xml
                .take()
                .unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned());
            t = ohne(&t, "p:sldId", |tag| {
                attribut(tag, "r:id").is_some_and(|r| weg_rids.contains(&r))
            });
            // Abschnitte nennen Folien über ihre Nummer.
            t = ohne(&t, "p14:sldId", |tag| {
                attribut(tag, "id").is_some_and(|i| weg_ids.contains(&i))
            });
            t = ohne(&t, "p:custShowLst", |_| true);
            xml = Some(t);
        } else if name == INHALTSARTEN {
            let t = String::from_utf8_lossy(bytes).into_owned();
            xml = Some(ohne(&t, "Override", |tag| {
                attribut(tag, "PartName").is_some_and(|p| weg.contains(p.trim_start_matches('/')))
            }));
        } else if name == "docProps/app.xml" {
            let mut t = String::from_utf8_lossy(bytes).into_owned();
            for e in [
                "HeadingPairs",
                "TitlesOfParts",
                "Slides",
                "Notes",
                "HiddenSlides",
            ] {
                t = ohne(&t, e, |_| true);
            }
            xml = Some(t);
        }
        if let Some(t) = xml {
            neu_text.insert(name.clone(), t);
        }
    }

    // Neu schreiben, in derselben Reihenfolge und mit festem Zeitstempel:
    // Dieselbe Datei ergibt so immer dieselbe Kopie.
    let mut aus = ZipWriter::new(Cursor::new(Vec::with_capacity(daten.len())));
    let art = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    for (name, bytes) in &teile {
        if weg.contains(name) {
            continue;
        }
        aus.start_file(name.as_str(), art).map_err(|_| kaputt())?;
        let inhalt = neu_text.get(name).map(|t| t.as_bytes()).unwrap_or(bytes);
        aus.write_all(inhalt).map_err(|_| kaputt())?;
    }
    let daten = aus.finish().map_err(|_| kaputt())?.into_inner();
    Ok(Spielerkopie { daten, folien })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const CODEWORT: &str = "Mondfinsternis";

    fn folie(text: &str, versteckt: bool) -> String {
        format!(
            r#"<?xml version="1.0"?><p:sld xmlns:a="a" xmlns:p="p" xmlns:r="r"{}><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:rPr lang="de-DE"><a:hlinkClick r:id="rId9"/></a:rPr><a:t>{text}</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#,
            if versteckt { r#" show="0""# } else { "" }
        )
    }

    /// Eine erfundene Präsentation mit drei Folien; die zweite ist ausgeblendet.
    pub(crate) fn beispiel(geheim: &str, offen: &str) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let art = SimpleFileOptions::default();
        let mut datei = |name: &str, inhalt: String| {
            zip.start_file(name, art).unwrap();
            zip.write_all(inhalt.as_bytes()).unwrap();
        };
        datei(
            INHALTSARTEN,
            r#"<Types><Default Extension="xml" ContentType="application/xml"/><Override PartName="/ppt/presentation.xml" ContentType="p"/><Override PartName="/ppt/slides/slide1.xml" ContentType="s"/><Override PartName="/ppt/slides/slide2.xml" ContentType="s"/><Override PartName="/ppt/slides/slide3.xml" ContentType="s"/><Override PartName="/ppt/notesSlides/notesSlide1.xml" ContentType="n"/><Override PartName="/ppt/comments/modernComment_1.xml" ContentType="c"/><Override PartName="/ppt/authors.xml" ContentType="c"/><Override PartName="/docProps/app.xml" ContentType="d"/></Types>"#.into(),
        );
        datei("_rels/.rels", r#"<Relationships><Relationship Id="rId1" Type="officeDocument" Target="ppt/presentation.xml"/><Relationship Id="rId2" Type="thumbnail" Target="docProps/thumbnail.jpeg"/><Relationship Id="rId3" Type="extended" Target="docProps/app.xml"/></Relationships>"#.into());
        datei("docProps/thumbnail.jpeg", format!("Vorschau {CODEWORT}"));
        datei(
            "docProps/app.xml",
            format!(
                "<Properties><Slides>3</Slides><Notes>1</Notes><HiddenSlides>1</HiddenSlides><HeadingPairs><x/></HeadingPairs><TitlesOfParts><vt:lpstr>{CODEWORT} Titel</vt:lpstr></TitlesOfParts><Company>Rabe</Company></Properties>"
            ),
        );
        datei(
            PRAESENTATION,
            r#"<p:presentation xmlns:p="p" xmlns:r="r"><p:sldIdLst><p:sldId id="256" r:id="rId2"/><p:sldId id="257" r:id="rId3"/><p:sldId id="258" r:id="rId4"/></p:sldIdLst><p:custShowLst><p:custShow name="x"><p:sldLst><p:sld r:id="rId3"/></p:sldLst></p:custShow></p:custShowLst><p:extLst><p:ext><p14:sectionLst><p14:section name="A"><p14:sldIdLst><p14:sldId id="256"/><p14:sldId id="257"/><p14:sldId id="258"/></p14:sldIdLst></p14:section></p14:sectionLst></p:ext></p:extLst></p:presentation>"#.into(),
        );
        datei(
            "ppt/_rels/presentation.xml.rels",
            r#"<Relationships><Relationship Id="rId2" Type="slide" Target="slides/slide1.xml"/><Relationship Id="rId3" Type="slide" Target="slides/slide2.xml"/><Relationship Id="rId4" Type="slide" Target="/ppt/slides/slide3.xml"/><Relationship Id="rId5" Type="commentAuthors" Target="authors.xml"/></Relationships>"#.into(),
        );
        datei("ppt/slides/slide1.xml", folie("Willkommen", false));
        datei(
            "ppt/slides/_rels/slide1.xml.rels",
            format!(
                r#"<Relationships><Relationship Id="rId1" Type="notesSlide" Target="../notesSlides/notesSlide1.xml"/><Relationship Id="rId2" Type="comments" Target="../comments/modernComment_1.xml"/><Relationship Id="rId9" Type="hyperlink" Target="{VERWEIS_ADRESSE}{geheim}" TargetMode="External"/></Relationships>"#
            ),
        );
        datei(
            "ppt/slides/slide2.xml",
            folie(&format!("{CODEWORT} auf der ausgeblendeten Folie"), true),
        );
        datei(
            "ppt/slides/_rels/slide2.xml.rels",
            r#"<Relationships/>"#.into(),
        );
        datei("ppt/slides/slide3.xml", folie("Danke", false));
        datei(
            "ppt/slides/_rels/slide3.xml.rels",
            format!(
                r#"<Relationships><Relationship Id="rId9" Type="hyperlink" Target="{VERWEIS_ADRESSE}{offen}" TargetMode="External"/><Relationship Id="rId4" Type="slide" Target="slide2.xml"/></Relationships>"#
            ),
        );
        datei(
            "ppt/notesSlides/notesSlide1.xml",
            format!("<p:notes><a:t>{CODEWORT} in der Sprechernotiz</a:t></p:notes>"),
        );
        datei("ppt/notesSlides/_rels/notesSlide1.xml.rels", r#"<Relationships><Relationship Id="rId1" Type="slide" Target="../slides/slide1.xml"/></Relationships>"#.into());
        datei(
            "ppt/comments/modernComment_1.xml",
            format!("<p188:cmLst><p188:txBody>{CODEWORT} im Kommentar</p188:txBody></p188:cmLst>"),
        );
        datei("ppt/authors.xml", "<p188:authorLst/>".into());
        zip.finish().unwrap().into_inner()
    }

    fn teile(daten: &[u8]) -> BTreeMap<String, String> {
        let mut archiv = ZipArchive::new(Cursor::new(daten)).unwrap();
        (0..archiv.len())
            .map(|i| {
                let mut e = archiv.by_index(i).unwrap();
                let mut t = String::new();
                e.read_to_string(&mut t).unwrap();
                (e.name().to_string(), t)
            })
            .collect()
    }

    #[test]
    fn geheimes_faellt_heraus_und_die_datei_bleibt_heil() {
        let (geheim, offen) = ("geheimgeheim", "offenoffen");
        let kopie = pptx_fuer_spieler(&beispiel(geheim, offen), &|k| k == offen).unwrap();
        assert_eq!(kopie.folien, [Some(0), None, Some(1)]);
        let t = teile(&kopie.daten);
        let alles: String = t.iter().map(|(n, x)| format!("{n}\n{x}\n")).collect();
        assert!(
            !alles.contains(CODEWORT),
            "kein Wort aus Ausgeblendetem, Notizen, Kommentaren oder Titeln:\n{alles}"
        );
        assert!(
            !alles.contains(geheim),
            "kein Verweis auf den geheimen Artikel"
        );
        assert!(
            alles.contains(offen),
            "der Verweis auf den sichtbaren Artikel bleibt"
        );
        assert!(
            t["ppt/slides/slide1.xml"].contains("<a:t>Willkommen</a:t>"),
            "der Text des Links bleibt"
        );
        assert!(
            !t["ppt/slides/slide1.xml"].contains("hlinkClick"),
            "nur der Link fällt weg"
        );
        assert!(
            t["ppt/slides/slide3.xml"].contains("hlinkClick"),
            "sichtbare Links bleiben"
        );
        assert!(
            t["docProps/app.xml"].contains("<Company>Rabe</Company>"),
            "Unbekanntes bleibt"
        );

        // Jeder Verweis in der Kopie führt zu einem Teil, den es gibt.
        let p = &t[PRAESENTATION];
        assert_eq!(elemente(p, "p:sldId").len(), 2);
        assert_eq!(elemente(p, "p14:sldId").len(), 2);
        assert!(!p.contains("custShow"));
        for (s, e) in elemente(&t[INHALTSARTEN], "Override") {
            let teil = attribut(&t[INHALTSARTEN][s..e], "PartName").unwrap();
            assert!(t.contains_key(teil.trim_start_matches('/')), "{teil}");
        }
        for (name, xml) in t.iter().filter(|(n, _)| n.ends_with(".rels")) {
            let (_, ordner) = teil_von(name).unwrap();
            for (s, e) in elemente(xml, "Relationship") {
                let tag = &xml[s..e];
                if attribut(tag, "TargetMode").is_none() {
                    let ziel = loese(&ordner, &attribut(tag, "Target").unwrap());
                    assert!(t.contains_key(&ziel), "{name}: {ziel}");
                }
            }
        }
        for (s, e) in elemente(p, "p:sldId") {
            assert!(
                t["ppt/_rels/presentation.xml.rels"]
                    .contains(&format!("Id=\"{}\"", attribut(&p[s..e], "r:id").unwrap()))
            );
        }
    }

    #[test]
    fn dieselbe_datei_ergibt_dieselbe_kopie() {
        let datei = beispiel("geheimgeheim", "offenoffen");
        let a = pptx_fuer_spieler(&datei, &|_| true).unwrap();
        let b = pptx_fuer_spieler(&datei, &|_| true).unwrap();
        assert_eq!(a.daten, b.daten);
        assert!(
            teile(&a.daten)["ppt/slides/slide1.xml"].contains("hlinkClick"),
            "alles sichtbar: der Link bleibt"
        );
    }

    #[test]
    fn kaputtes_wird_abgelehnt() {
        assert!(matches!(
            pptx_fuer_spieler(b"PK\x03\x04kaputt", &|_| true),
            Err(Fehler::KeinePraesentation(_))
        ));
    }

    #[test]
    fn pfade_und_attribute() {
        assert_eq!(
            loese("ppt/slides", "../notesSlides/n.xml"),
            "ppt/notesSlides/n.xml"
        );
        assert_eq!(loese("ppt", "/docProps/app.xml"), "docProps/app.xml");
        assert_eq!(
            beziehungen_von("ppt/presentation.xml"),
            "ppt/_rels/presentation.xml.rels"
        );
        assert_eq!(
            teil_von("_rels/.rels"),
            Some((String::new(), String::new()))
        );
        assert_eq!(
            teil_von("ppt/slides/_rels/slide1.xml.rels"),
            Some(("ppt/slides/slide1.xml".into(), "ppt/slides".into()))
        );
        assert_eq!(attribut("<x a='1' b=\"2\">", "b").as_deref(), Some("2"));
        assert!(
            ausgeblendet(r#"<p:sld xmlns:p="p" show="0">"#)
                && !ausgeblendet(r#"<p:sldLayout show="0"><p:sld>"#)
        );
    }
}
