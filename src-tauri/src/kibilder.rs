//! Bilder für die KI und ihre Bildangaben (0.5.0, ab Schritt 6), dazu die Bilder
//! der Figuren (Schritt 7), die nie an die KI gehen. Wer das
//! darf, steht bei `kibefehle::darf`. Eine Beschreibung verriete Spielern geheime Artikel, deshalb
//! kommt von hier nichts zu ihnen.

use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use kaiserreich_kern::archiv::pruefwert;
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::ki::Bild;
use kaiserreich_kern::ki::akte::{Akte, Bescheid, spaeter_als};
use kaiserreich_kern::ki::bildangaben::{self, Bildangabe};
use kaiserreich_kern::ki::figurdatei;
use kaiserreich_kern::ki::ordner::{self, Kiordner};
use kaiserreich_kern::ki::plan::BILDER;
use kaiserreich_kern::ki::profile::{self, Figurbild};
use kaiserreich_kern::{Fehler, ablage};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::dienstbefehle::als_spielleitung;
use crate::kiauftraege::{Aktenansicht, abgewiesen, aktenansicht, melde_bericht};
use crate::kibefehle::im_hintergrund;
use crate::kiverwaltung::{Profilanzeige, schreibend, zeige};
use crate::wikibefehle::mit_bereich;
use crate::{Zustand, sperre};

/// Längste Kante eines Bildes, wie es hinausgeht.
const KANTE: u32 = 1568;
/// Größere Dateien öffnet die App dafür nicht, weder gepackt noch ausgepackt.
const DATEI_HOECHSTENS: u64 = 40 * 1024 * 1024;
const PUNKTE_HOECHSTENS: u64 = 512 * 1024 * 1024;
/// So groß darf ein Bild mit durchsichtigen Stellen hinaus, sonst wird es ein
/// JPEG auf Weiß. Zehn Bilder bleiben damit unter dem, was Claude annimmt.
const PNG_HOECHSTENS: usize = 2 * 1024 * 1024;
const ZEICHEN_HOECHSTENS: usize = 4000;
const SCHLAGWORTE_HOECHSTENS: usize = 20;
/// Längste Kante der Bilder einer Figur, wie sie zum Profil kopiert werden.
const PORTRAET_KANTE: u32 = 768;
const HINTERGRUND_KANTE: u32 = 1920;
/// So viele verkleinerte Bilder bleiben im Speicher: genug für zwei Aufträge.
const GEMERKT: usize = 2 * BILDER;

/// Woran sich zeigt, dass eine Datei noch dieselbe ist, ohne sie zu lesen.
#[derive(Clone, PartialEq)]
struct Dateistand {
    echt: PathBuf,
    groesse: u64,
    zeit: SystemTime,
}

/// Was die App über Bilder schon weiß. Ein großes Foto zu öffnen dauert fast
/// eine Sekunde, und jede Vorschau braucht alle Bilder des Auftrags.
#[derive(Default)]
pub(crate) struct Bildspeicher {
    gemerkt: Mutex<Gemerkt>,
    /// Damit überholte Vorschauen nicht dasselbe Bild nebeneinander öffnen.
    arbeit: Mutex<()>,
}

#[derive(Default)]
struct Gemerkt {
    /// Das zuletzt gebrauchte hinten.
    klein: Vec<(Dateistand, Bild)>,
    /// Prüfwerte der ganzen Dateien.
    werte: HashMap<PathBuf, (Dateistand, String)>,
    /// Zählt, wie oft alles vergessen wurde.
    runde: u64,
}

impl Bildspeicher {
    /// Beim Sperren der App. Wartet auf kein Bild, das noch geöffnet wird.
    pub(crate) fn vergiss(&self) {
        let mut g = sperre(&self.gemerkt);
        *g = Gemerkt { runde: g.runde + 1, ..Default::default() };
    }

    fn klein(&self, stand: &Dateistand) -> Option<Bild> {
        let mut g = sperre(&self.gemerkt);
        let i = g.klein.iter().position(|(s, _)| s == stand)?;
        let da = g.klein.remove(i);
        g.klein.push(da.clone());
        Some(da.1)
    }

    /// Merkt sich etwas, außer die App wurde seit `runde` gesperrt.
    fn merke(&self, runde: u64, tu: impl FnOnce(&mut Gemerkt)) {
        let mut g = sperre(&self.gemerkt);
        if g.runde == runde {
            tu(&mut g);
        }
    }

    fn runde(&self) -> u64 {
        sperre(&self.gemerkt).runde
    }
}

/// Ein Bild, das in einem Artikel steht.
#[derive(Serialize)]
pub(crate) struct Bildwahl {
    /// Ab dem Medienordner, wie in `Wunsch::bilder`.
    pfad: String,
    /// Der ganze Pfad, zum Anzeigen.
    datei: String,
    /// Falsch bei Bildern, die die App nicht öffnen kann, etwa AVIF.
    lesbar: bool,
    /// Es gibt schon eine Angabe dazu.
    beschrieben: bool,
}

#[derive(Serialize)]
pub(crate) struct Bildartikel {
    kennung: Kennung,
    titel: String,
}

/// Eine angenommene Angabe zu einem Bild, das es noch gibt.
#[derive(Serialize)]
pub(crate) struct Bildangabenzeile {
    pfad: String,
    datei: String,
    beschreibung: String,
    schlagworte: Vec<String>,
    /// Gelöschte fehlen.
    artikel: Vec<Bildartikel>,
    modell: Option<String>,
    /// Der Bericht, aus dem sie stammt.
    akte: Option<Kennung>,
    geaendert: String,
    /// Das Bild ist nicht mehr das beschriebene.
    ausgetauscht: bool,
}

/// Was die Spielleitung an einem Vorschlag bestätigt oder geändert hat.
pub(crate) struct Zusage {
    pub(crate) beschreibung: String,
    pub(crate) schlagworte: Vec<String>,
    pub(crate) artikel: Vec<String>,
}

/// Ein Bild im Medienordner: sein Pfad darin, so wie es dort heißt, und wo es
/// wirklich liegt.
struct Fundort {
    rel: String,
    echt: PathBuf,
}

/// `None`, wenn es das Bild nicht gibt oder es nicht im Medienordner liegt. Der
/// Pfad kann aus einem Artikel oder vom anderen Gerät kommen.
fn finde(medien: &Path, pfad: &str) -> Option<Fundort> {
    if pfad.is_empty() || !Path::new(pfad).components().all(|t| matches!(t, Component::Normal(_))) {
        return None;
    }
    // Aufgelöst, damit auch eine Verknüpfung nicht hinausführt.
    let echt = medien.join(pfad).canonicalize().ok().filter(|e| e.is_file())?;
    let rel = echt.strip_prefix(medien.canonicalize().ok()?).ok()?.to_string_lossy().replace('\\', "/");
    Some(Fundort { rel, echt })
}

impl Fundort {
    /// Vor dem Lesen zu nehmen: Ändert sich die Datei dabei, gilt es nicht mehr.
    fn stand(&self) -> Option<Dateistand> {
        let m = std::fs::metadata(&self.echt).ok()?;
        Some(Dateistand { echt: self.echt.clone(), groesse: m.len(), zeit: m.modified().ok()? })
    }
}

/// Nur PNG, JPG, WEBP, GIF und BMP. Es entscheidet der Inhalt, nicht der Name.
fn oeffne(roh: &[u8]) -> Option<impl ImageDecoder> {
    let leser = ImageReader::new(Cursor::new(roh)).with_guessed_format().ok()?.into_decoder().ok()?;
    let (breite, hoehe) = leser.dimensions();
    (breite > 0 && hoehe > 0 && leser.total_bytes() <= PUNKTE_HOECHSTENS).then_some(leser)
}

/// `None`, wenn die Datei zu groß ist.
fn lies_datei(datei: &Path) -> Result<Option<Vec<u8>>, Fehler> {
    if std::fs::metadata(datei).map_or(0, |m| m.len()) > DATEI_HOECHSTENS {
        return Ok(None);
    }
    ablage::lies_bytes(datei).map(Some)
}

/// So geht ein Bild hinaus: aufrecht, höchstens [`KANTE`] Punkte lang und immer
/// neu geschrieben. Was sonst in der Datei steht, etwa Ort, Urheber oder
/// Bemerkungen, bleibt hier.
fn verkleinere(roh: &[u8], name: &str) -> Option<Bild> {
    verkleinere_auf(roh, name, KANTE)
}

fn verkleinere_auf(roh: &[u8], name: &str, kante: u32) -> Option<Bild> {
    let mut leser = oeffne(roh)?;
    let lage = leser.orientation().ok();
    let mut bild = DynamicImage::from_decoder(leser).ok()?;
    if let Some(lage) = lage {
        bild.apply_orientation(lage);
    }
    if bild.width().max(bild.height()) > kante {
        bild = bild.resize(kante, kante, image::imageops::FilterType::Triangle);
    }
    let (breite, hoehe) = (bild.width(), bild.height());
    let fertig = |art, daten| Some(Bild { name: name.into(), art, daten, breite, hoehe });
    let mut punkte = bild.to_rgba8();
    if punkte.pixels().any(|p| p[3] < 255) {
        let mut png = Cursor::new(Vec::new());
        punkte.write_to(&mut png, ImageFormat::Png).ok()?;
        if png.get_ref().len() <= PNG_HOECHSTENS {
            return fertig("image/png", png.into_inner());
        }
        for p in punkte.pixels_mut() {
            let deckt = u32::from(p[3]);
            for i in 0..3 {
                p[i] = ((u32::from(p[i]) * deckt + 255 * (255 - deckt)) / 255) as u8;
            }
        }
    }
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85).encode_image(&DynamicImage::ImageRgba8(punkte).to_rgb8()).ok()?;
    fertig("image/jpeg", jpeg)
}

fn als_wert(bytes: &[u8]) -> String {
    format!("{:016x}", pruefwert(bytes))
}

fn medien(zustand: &Zustand, bereich: &str) -> Result<PathBuf, Fehler> {
    Ok(als_spielleitung(zustand)?.arbeitsbereich(bereich)?.medien_ordner())
}

/// Liest die Bilder eines Auftrags in der Reihenfolge von `pfade`, verkleinert.
/// Geht es mit einem nicht, steht im Grund, mit welchem.
pub(crate) fn lies_bilder(zustand: &Zustand, bereich: &Kennung, pfade: &[String]) -> Result<Vec<Bild>, Fehler> {
    if pfade.is_empty() {
        return Ok(Vec::new());
    }
    if pfade.len() > BILDER {
        return abgewiesen(format!("Mehr als {BILDER} Bilder gehen nicht in einen Auftrag."));
    }
    let medien = medien(zustand, bereich.als_str())?;
    let speicher = &zustand.kibilder;
    let mut dabei: Vec<String> = Vec::new();
    let lies = |pfad: &String| {
        let name = pfad.rsplit(['/', '\\']).next().unwrap_or_default();
        let Some(ort) = finde(&medien, pfad) else {
            return abgewiesen(format!("Das Bild „{name}“ gibt es im Medienordner nicht. Nimm es heraus."));
        };
        // Auch in anderer Schreibweise: Es ginge sonst zweimal hinaus und kostete doppelt.
        if dabei.contains(&ort.rel) {
            return abgewiesen(format!("Das Bild „{name}“ ist zweimal dabei. Nimm es einmal heraus."));
        }
        dabei.push(ort.rel.clone());
        let _arbeit = sperre(&speicher.arbeit);
        let (runde, stand) = (speicher.runde(), ort.stand());
        if let Some(bild) = stand.as_ref().and_then(|s| speicher.klein(s)) {
            return Ok(Bild { name: pfad.clone(), ..bild });
        }
        let Some(roh) = lies_datei(&ort.echt)? else {
            return abgewiesen(format!("Das Bild „{name}“ ist zu groß (mehr als 40 MB). Nimm es heraus."));
        };
        match verkleinere(&roh, pfad) {
            Some(bild) => {
                if let Some(stand) = stand {
                    speicher.merke(runde, |g| {
                        g.klein.retain(|(s, _)| s.echt != stand.echt);
                        g.klein.push((stand, bild.clone()));
                        let zu_viele = g.klein.len().saturating_sub(GEMERKT);
                        g.klein.drain(..zu_viele);
                    });
                }
                Ok(bild)
            }
            None => abgewiesen(format!("Das Bild „{name}“ kann die App nicht öffnen (es gehen PNG, JPG, WEBP, GIF und BMP). Nimm es heraus.")),
        }
    };
    pfade.iter().map(lies).collect()
}

/// Bilder, die es nicht gibt, fehlen. Zwei Schreibweisen für dasselbe zählen
/// einmal.
fn artikelbilder(zustand: &Zustand, bereich: &str, artikel: &str) -> Result<Vec<Bildwahl>, Fehler> {
    let ki = Kiordner::neu(&als_spielleitung(zustand)?)?;
    let (k, artikel) = (Kennung::parse(bereich)?, Kennung::parse(artikel)?);
    let medien = medien(zustand, bereich)?;
    let pfade = mit_bereich(zustand, bereich, |voll, _, _| bildangaben::bilder_im_artikel(voll, &artikel))?;
    // Ist die Datei beschädigt, fehlt nur der Vermerk „beschrieben“.
    let angaben = match bildangaben::lies(&ki, &k) {
        Err(Fehler::Gesperrt) => return Err(Fehler::Gesperrt),
        da => da.unwrap_or_default().bilder,
    };
    let mut aus: Vec<Bildwahl> = Vec::new();
    for ort in pfade.iter().filter_map(|p| finde(&medien, p)) {
        if aus.iter().any(|b| b.pfad == ort.rel) {
            continue;
        }
        let lesbar = match lies_datei(&ort.echt) {
            Err(Fehler::Gesperrt) => return Err(Fehler::Gesperrt),
            roh => roh.ok().flatten().is_some_and(|r| oeffne(&r).is_some()),
        };
        aus.push(Bildwahl { datei: medien.join(&ort.rel).to_string_lossy().into_owned(), lesbar, beschrieben: angaben.get(&ort.rel).is_some_and(|a| !a.entfernt), pfad: ort.rel });
    }
    Ok(aus)
}

/// Der Prüfwert der ganzen Datei. Gelesen wird sie nur, wenn sie sich seit dem
/// letzten Mal geändert hat. `None`, wenn das nicht geht oder sie zu groß ist.
fn dateiwert(speicher: &Bildspeicher, ort: &Fundort) -> Result<Option<String>, Fehler> {
    let (runde, stand) = (speicher.runde(), ort.stand());
    if let Some((_, wert)) = sperre(&speicher.gemerkt).werte.get(&ort.echt).filter(|(s, _)| stand.as_ref() == Some(s)) {
        return Ok(Some(wert.clone()));
    }
    let wert = match lies_datei(&ort.echt) {
        Err(Fehler::Gesperrt) => return Err(Fehler::Gesperrt),
        roh => roh.ok().flatten().map(|r| als_wert(&r)),
    };
    if let (Some(stand), Some(wert)) = (stand, &wert) {
        speicher.merke(runde, |g| {
            g.werte.insert(ort.echt.clone(), (stand, wert.clone()));
        });
    }
    Ok(wert)
}

fn angaben(zustand: &Zustand, bereich: &str) -> Result<Vec<Bildangabenzeile>, Fehler> {
    let ki = Kiordner::neu(&als_spielleitung(zustand)?)?;
    let medien = medien(zustand, bereich)?;
    let alle = bildangaben::lies(&ki, &Kennung::parse(bereich)?)?.bilder;
    let da: Vec<(Fundort, Bildangabe)> = alle.into_iter().filter(|(_, a)| !a.entfernt).filter_map(|(p, a)| Some((finde(&medien, &p).filter(|o| o.rel == p)?, a))).collect();
    if da.is_empty() {
        return Ok(Vec::new());
    }
    // Die Bilder werden danach gelesen: Das dauert, und so lange soll das
    // Verzeichnis niemandem fehlen.
    let titel: Vec<Vec<Bildartikel>> = mit_bereich(zustand, bereich, |voll, _, _| {
        let von = |k: &Kennung| voll.verzeichnis.finde(voll.verzeichnis.echt(k)).map(|e| Bildartikel { kennung: e.kennung.clone(), titel: e.titel.clone() });
        Ok(da.iter().map(|(_, a)| a.artikel.iter().filter_map(von).collect()).collect())
    })?;
    let zeile = |((ort, a), artikel): ((Fundort, Bildangabe), Vec<Bildartikel>)| {
        let ausgetauscht = dateiwert(&zustand.kibilder, &ort)?.is_none_or(|w| w != a.pruefwert);
        Ok(Bildangabenzeile {
            datei: medien.join(&ort.rel).to_string_lossy().into_owned(),
            pfad: ort.rel,
            beschreibung: a.beschreibung,
            schlagworte: a.schlagworte,
            artikel,
            modell: a.modell,
            akte: a.akte,
            geaendert: a.geaendert.to_string(),
            ausgetauscht,
        })
    };
    da.into_iter().zip(titel).map(zeile).collect()
}

/// Schreibt unter der `schreibsperre`. Noch einmal annehmen ändert die Angabe:
/// So lässt sie sich auch später bearbeiten.
pub(crate) fn nimm_an(zustand: &Zustand, bereich: &str, akte: &str, nr: u32, zusage: Zusage) -> Result<Aktenansicht, Fehler> {
    als_spielleitung(zustand)?;
    let (k, id) = (Kennung::parse(bereich)?, Kennung::parse(akte)?);
    let beschreibung = zusage.beschreibung.trim().to_string();
    if beschreibung.is_empty() {
        return abgewiesen("Die Beschreibung ist leer.");
    }
    if beschreibung.chars().count() > ZEICHEN_HOECHSTENS {
        return abgewiesen(format!("Die Beschreibung ist zu lang (mehr als {ZEICHEN_HOECHSTENS} Zeichen)."));
    }
    let mut schlagworte: Vec<String> = Vec::new();
    for wort in zusage.schlagworte.iter().map(|w| w.trim()).filter(|w| !w.is_empty()) {
        if !schlagworte.iter().any(|w| w == wort) {
            schlagworte.push(wort.into());
        }
    }
    if schlagworte.len() > SCHLAGWORTE_HOECHSTENS {
        return abgewiesen(format!("Mehr als {SCHLAGWORTE_HOECHSTENS} Schlagworte gehen nicht."));
    }
    let genannt = zusage.artikel.iter().map(|a| Kennung::parse(a)).collect::<Result<Vec<_>, _>>()?;
    let lies_akte = || {
        let ki = Kiordner::neu(&als_spielleitung(zustand)?)?;
        let datei = ki.auftraege(&k).join(format!("{id}.json"));
        if !datei.is_file() {
            return abgewiesen("Diesen Bericht gibt es nicht mehr.");
        }
        let akte: Akte = ordner::lies(&datei)?;
        Ok((ki, datei, akte))
    };
    let lies_bild = |pfad: &str| {
        let Some(ort) = finde(&medien(zustand, bereich)?, pfad) else { return abgewiesen("Das Bild gibt es nicht mehr.") };
        let roh = lies_datei(&ort.echt)?.unwrap_or_default();
        Ok((ort, roh))
    };
    const ANDERES: &str = "Das Bild ist nicht mehr das, was Claude beschrieben hat. Lass es neu beschreiben.";
    // Ein großes Bild zu öffnen dauert. So lange soll kein Speichern warten,
    // deshalb geschieht es vor der Sperre.
    let gesehen = {
        let akte = lies_akte()?.2;
        let Some(bild) = akte.bericht.iter().flat_map(|b| &b.bilder).find(|b| b.nr == nr) else { return abgewiesen("Dieses Bild gibt es in dem Bericht nicht.") };
        let (_, roh) = lies_bild(&bild.pfad)?;
        // Der Prüfwert im Bericht gilt für das, was Claude sah.
        if !verkleinere(&roh, &bild.pfad).is_some_and(|b| als_wert(&b.daten) == bild.pruefwert) {
            return abgewiesen(ANDERES);
        }
        als_wert(&roh)
    };
    {
        // Erst die Schreibsperre, dann das Verzeichnis, wie überall.
        let _schreiben = sperre(&zustand.schreibsperre);
        let (ki, datei, mut akte) = lies_akte()?;
        let Some(bericht) = &mut akte.bericht else { return abgewiesen("Dieser Auftrag hat keinen Bericht.") };
        let modell = bericht.modell.clone();
        let Some(bild) = bericht.bilder.iter_mut().find(|b| b.nr == nr) else { return abgewiesen("Dieses Bild gibt es in dem Bericht nicht.") };

        // Dieselbe Datei wie eben, sonst gilt der Vergleich nicht mehr.
        let (ort, roh) = lies_bild(&bild.pfad)?;
        if als_wert(&roh) != gesehen {
            return abgewiesen(ANDERES);
        }
        let mut artikel: Vec<Kennung> = Vec::new();
        mit_bereich(zustand, bereich, |voll, _, _| {
            for g in &genannt {
                let Some(e) = voll.verzeichnis.finde(voll.verzeichnis.echt(g)) else { return abgewiesen("Einen der Artikel gibt es nicht mehr. Nimm ihn heraus.") };
                if !artikel.contains(&e.kennung) {
                    artikel.push(e.kennung.clone());
                }
            }
            Ok(())
        })?;
        let jetzt = kaiserreich_kern::artikel::kopf::jetzt();
        // Erst die Angabe: Klemmt es danach, ist höchstens der Punkt noch offen.
        let angabe = Bildangabe { pruefwert: gesehen, beschreibung, schlagworte, artikel, modell: Some(modell), akte: Some(id.clone()), geaendert: jetzt, entfernt: false, weitere: Default::default() };
        bildangaben::uebernimm(&ki, &k, &ort.rel, angabe)?;
        (bild.bescheid, bild.bescheid_am) = (Bescheid::Entschieden, Some(spaeter_als(jetzt, bild.bescheid_am)));
        ki.schreibe(&datei, &akte)?;
    }
    aktenansicht(zustand, bereich, id.als_str())
}

/// Schreibt unter der `schreibsperre`.
fn entferne(zustand: &Zustand, bereich: &str, pfad: &str) -> Result<Vec<Bildangabenzeile>, Fehler> {
    als_spielleitung(zustand)?;
    let k = Kennung::parse(bereich)?;
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        bildangaben::entferne(&Kiordner::neu(&als_spielleitung(zustand)?)?, &k, pfad)?;
    }
    angaben(zustand, bereich)
}

/// Hebt eine beschädigte Datei auf und beginnt neu. Schreibt unter der
/// `schreibsperre`.
fn lege_beiseite(zustand: &Zustand, bereich: &str) -> Result<Vec<Bildangabenzeile>, Fehler> {
    als_spielleitung(zustand)?;
    let k = Kennung::parse(bereich)?;
    {
        let _schreiben = sperre(&zustand.schreibsperre);
        bildangaben::lege_beiseite(&Kiordner::neu(&als_spielleitung(zustand)?)?, &k)?;
    }
    angaben(zustand, bereich)
}

// ---------- Bilder der Figuren (Schritt 7) ----------

/// Fragt nach dem Bild. `None`, wenn die Spielleitung abbricht.
fn waehle_figurbild(app: &AppHandle, zustand: &Zustand, profil: &str, welches: Figurbild) -> Result<Option<Profilanzeige>, Fehler> {
    // Vor der Frage: Ein Profil, das es nicht mehr gibt, bekommt kein Bild.
    profile::finde(Some(&Kiordner::neu(&als_spielleitung(zustand)?)?), profil)?;
    let titel = match welches {
        Figurbild::Portraet => "Porträt der Figur wählen",
        Figurbild::Hintergrund => "Hintergrund der Figur wählen",
        Figurbild::Mimik(_) => "Bild zu dieser Lage wählen",
    };
    let wahl = app.dialog().file().set_title(titel).add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]).blocking_pick_file();
    wahl.and_then(|w| w.into_path().ok()).map(|pfad| setze_figurbild(zustand, profil, welches, &pfad)).transpose()
}

/// Wie das Bild beim Profil liegt: Endung und Inhalt. Ein freigestelltes
/// bleibt durchsichtig; ist es dafür zu groß, wird es kleiner statt weiß.
pub(crate) fn figurbild(roh: &[u8], welches: &Figurbild) -> Option<(&'static str, Vec<u8>)> {
    let kante = if *welches == Figurbild::Hintergrund { HINTERGRUND_KANTE } else { PORTRAET_KANTE };
    let mut bild = verkleinere_auf(roh, "", kante)?;
    if bild.art != "image/png" && *welches != Figurbild::Hintergrund {
        // JPEG heißt: ohne durchsichtige Stellen, oder das PNG war zu groß.
        let kleiner = verkleinere_auf(roh, "", kante * 2 / 3)?;
        if kleiner.art == "image/png" {
            bild = kleiner;
        }
    }
    Some((if bild.art == "image/png" { "png" } else { "jpg" }, bild.daten))
}

/// Was in einer Figurdatei steht, bevor etwas eingelesen ist (0.5.6).
#[derive(Serialize)]
pub(crate) struct Figurvorschau {
    pfad: String,
    /// Damit beim Einlesen dieselbe Datei gilt.
    pruefwert: String,
    /// Für welches Profil die Figur gedacht ist.
    profil: String,
    name: String,
    persoenlichkeit: String,
    grundbild: bool,
    hintergrund: bool,
    mimiken: Vec<String>,
    /// Wie viele Sprüche es je Lage sind.
    sprueche: BTreeMap<String, usize>,
}

struct Gelesen {
    datei: figurdatei::Figurdatei,
    bilder: Vec<(Figurbild, &'static str, Vec<u8>)>,
    pruefwert: String,
}

/// Prüft die ganze Datei, auch ob sich jedes Bild öffnen lässt.
fn lies_figurdatei(pfad: &Path) -> Result<Gelesen, Fehler> {
    if std::fs::metadata(pfad).map_or(0, |m| m.len()) > figurdatei::DATEI_HOECHSTENS {
        return abgewiesen("Diese Datei ist zu groß (mehr als 60 MB).");
    }
    let roh = ablage::lies_bytes(pfad)?;
    let mut datei = figurdatei::lies(&roh)?;
    let mut bilder = Vec::new();
    for (stelle, inhalt) in std::mem::take(&mut datei.bilder) {
        let name = match &stelle {
            Figurbild::Portraet => "grundbild",
            Figurbild::Hintergrund => "hintergrund",
            Figurbild::Mimik(lage) => lage,
        };
        let Some((endung, daten)) = figurbild(&inhalt, &stelle) else { return abgewiesen(format!("Das Bild „{name}“ in der Datei lässt sich nicht öffnen.")) };
        bilder.push((stelle, endung, daten));
    }
    Ok(Gelesen { datei, bilder, pruefwert: als_wert(&roh) })
}

fn figurvorschau(zustand: &Zustand, pfad: &Path) -> Result<Figurvorschau, Fehler> {
    als_spielleitung(zustand)?;
    let Gelesen { datei, bilder, pruefwert } = lies_figurdatei(pfad)?;
    let figur = datei.figur;
    let mut sprueche: BTreeMap<String, usize> = figur.sprueche.iter().flatten().map(|(l, s)| (l.clone(), s.len())).collect();
    sprueche.insert("begruessung".into(), figur.begruessungen.len());
    sprueche.retain(|_, n| *n > 0);
    Ok(Figurvorschau {
        pfad: pfad.to_string_lossy().into_owned(),
        pruefwert,
        profil: datei.profil,
        name: figur.name,
        persoenlichkeit: figur.persoenlichkeit,
        grundbild: bilder.iter().any(|b| b.0 == Figurbild::Portraet),
        hintergrund: bilder.iter().any(|b| b.0 == Figurbild::Hintergrund),
        mimiken: bilder.into_iter().filter_map(|b| if let Figurbild::Mimik(lage) = b.0 { Some(lage) } else { None }).collect(),
        sprueche,
    })
}

/// Was nach dem Einlesen gilt, und wie viele Sprüche dazukamen.
#[derive(Serialize)]
pub(crate) struct Eingelesen {
    anzeige: Profilanzeige,
    dazu: Option<usize>,
}

/// Ersetzt die ganze Figur oder nimmt nur neue Sprüche dazu.
fn lies_figur_ein(zustand: &Zustand, profil: &str, pfad: &Path, pruefwert: &str, nur_sprueche: bool) -> Result<Eingelesen, Fehler> {
    als_spielleitung(zustand)?;
    let da = lies_figurdatei(pfad)?;
    if da.pruefwert != pruefwert {
        return abgewiesen("Die Datei hat sich seit der Vorschau geändert. Wähle sie noch einmal.");
    }
    schreibend(zustand, |ordner| {
        let (profil, dazu) = if nur_sprueche {
            let (p, n) = profile::nimm_sprueche_dazu(ordner, profil, &da.datei.figur)?;
            (p, Some(n))
        } else {
            (profile::ersetze_figur(ordner, profil, da.datei.figur, &da.bilder)?, None)
        };
        Ok(Eingelesen { anzeige: zeige(ordner, profil), dazu })
    })
}

/// Fragt nach der Datei und zeigt, was darin ist. Schreibt nichts.
#[tauri::command]
pub(crate) async fn ki_figurdatei_waehlen(app: AppHandle) -> Result<Option<Figurvorschau>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| {
        let zustand = hier.state::<Zustand>();
        als_spielleitung(&zustand)?;
        let wahl = hier.dialog().file().set_title("Figur aus Datei").add_filter("Figur", &["zip"]).blocking_pick_file();
        wahl.and_then(|w| w.into_path().ok()).map(|pfad| figurvorschau(&zustand, &pfad)).transpose()
    })
    .await
}

#[tauri::command]
pub(crate) async fn ki_figurdatei_einlesen(app: AppHandle, profil: String, pfad: String, pruefwert: String, nur_sprueche: bool) -> Result<Eingelesen, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| lies_figur_ein(&hier.state::<Zustand>(), &profil, Path::new(&pfad), &pruefwert, nur_sprueche)).await
}

/// Kopiert das Bild zum Profil, verkleinert und ohne Begleitdaten. Schreibt
/// unter der `schreibsperre`, geöffnet wird es davor.
fn setze_figurbild(zustand: &Zustand, profil: &str, welches: Figurbild, pfad: &Path) -> Result<Profilanzeige, Fehler> {
    als_spielleitung(zustand)?;
    let Some(roh) = lies_datei(pfad)? else { return abgewiesen("Dieses Bild ist zu groß (mehr als 40 MB).") };
    let Some((endung, daten)) = figurbild(&roh, &welches) else { return abgewiesen("Dieses Bild kann die App nicht öffnen (es gehen PNG, JPG, WEBP, GIF und BMP).") };
    schreibend(zustand, |ordner| Ok(zeige(ordner, profile::setze_bild(ordner, profil, welches, Some((endung, &daten)))?)))
}

/// Löscht nur im Ordner der Figurbilder und nur, was kein anderes Profil nennt.
fn entferne_figurbild(zustand: &Zustand, profil: &str, welches: Figurbild) -> Result<Profilanzeige, Fehler> {
    als_spielleitung(zustand)?;
    schreibend(zustand, |ordner| Ok(zeige(ordner, profile::setze_bild(ordner, profil, welches, None)?)))
}

#[tauri::command]
pub(crate) async fn ki_figurbild_waehlen(app: AppHandle, profil: String, welches: Figurbild) -> Result<Option<Profilanzeige>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| waehle_figurbild(&hier, &hier.state::<Zustand>(), &profil, welches)).await
}

#[tauri::command]
pub(crate) async fn ki_figurbild_entfernen(app: AppHandle, profil: String, welches: Figurbild) -> Result<Profilanzeige, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| entferne_figurbild(&hier.state::<Zustand>(), &profil, welches)).await
}

#[tauri::command]
pub(crate) async fn ki_artikelbilder(app: AppHandle, bereich: String, artikel: String) -> Result<Vec<Bildwahl>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| artikelbilder(&hier.state::<Zustand>(), &bereich, &artikel)).await
}

#[tauri::command]
pub(crate) async fn ki_bildangaben(app: AppHandle, bereich: String) -> Result<Vec<Bildangabenzeile>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| angaben(&hier.state::<Zustand>(), &bereich)).await
}

#[tauri::command]
pub(crate) async fn ki_bild_annehmen(app: AppHandle, bereich: String, akte: String, nr: u32, beschreibung: String, schlagworte: Vec<String>, artikel: Vec<String>) -> Result<Aktenansicht, Fehler> {
    let (hier, b, a) = (app.clone(), bereich.clone(), akte.clone());
    let ansicht = im_hintergrund(app.clone(), move |_| nimm_an(&hier.state::<Zustand>(), &bereich, &akte, nr, Zusage { beschreibung, schlagworte, artikel })).await?;
    melde_bericht(&app, &b, &a);
    Ok(ansicht)
}

#[tauri::command]
pub(crate) async fn ki_bildangabe_entfernen(app: AppHandle, bereich: String, pfad: String) -> Result<Vec<Bildangabenzeile>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| entferne(&hier.state::<Zustand>(), &bereich, &pfad)).await
}

#[tauri::command]
pub(crate) async fn ki_bildangaben_beiseitelegen(app: AppHandle, bereich: String) -> Result<Vec<Bildangabenzeile>, Fehler> {
    let hier = app.clone();
    im_hintergrund(app, move |_| lege_beiseite(&hier.state::<Zustand>(), &bereich)).await
}

/// Ein ganzes Paket ohne Rückfrage, für Tests und die Probe.
#[cfg(test)]
pub(crate) fn lies_paket_ein(zustand: &Zustand, datei: &Path) -> Result<Eingelesen, Fehler> {
    let v = figurvorschau(zustand, datei)?;
    lies_figur_ein(zustand, &v.profil, datei, &v.pruefwert, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};
    use kaiserreich_kern::datenordner::{Arbeitsbereich, Art, Datenordner};
    use kaiserreich_kern::sicht::Betrachter;

    #[test]
    fn nur_die_spielleitung_sieht_bildangaben() {
        let tmp = tempfile::tempdir().unwrap();
        let ort = crate::Datenort { pfad: tmp.path().into(), art: crate::Ortsart::Vorgabe };
        let zustand = Zustand::neu(Default::default(), Some(ort), false);
        *sperre(&zustand.betrachter) = Betrachter::Zuschauer;
        let zusage = Zusage { beschreibung: String::new(), schlagworte: Vec::new(), artikel: Vec::new() };
        let fehler = [
            artikelbilder(&zustand, "b", "a").err(),
            angaben(&zustand, "b").err(),
            nimm_an(&zustand, "b", "a", 1, zusage).err(),
            entferne(&zustand, "b", "x.png").err(),
            lege_beiseite(&zustand, "b").err(),
            entferne_figurbild(&zustand, "wiki-lektor", Figurbild::Portraet).err(),
            setze_figurbild(&zustand, "wiki-lektor", Figurbild::Portraet, Path::new("x.png")).err(),
            figurvorschau(&zustand, Path::new("x.zip")).err(),
            lies_figur_ein(&zustand, "wiki-lektor", Path::new("x.zip"), "", false).err(),
        ];
        assert!(fehler.iter().all(|f| f.as_ref().is_some_and(|f| f.art() == Fehler::NurSpielleitung.art())));
    }

    /// Ein Auftrag verliert seine Bilder nie still.
    #[test]
    fn ohne_bilder_ist_nichts_zu_lesen() {
        let zustand = Zustand::neu(Default::default(), None, false);
        assert!(lies_bilder(&zustand, &Kennung::neu(), &[]).unwrap().is_empty());
        assert!(lies_bilder(&zustand, &Kennung::neu(), &["fehlt.png".into()]).is_err());
    }

    const STADT: &str = "stadt00001";
    const AKTE: &str = "aktea00000001";

    struct Aufbau {
        tmp: tempfile::TempDir,
        zustand: Zustand,
        welt: Arbeitsbereich,
    }

    fn png(breite: u32, hoehe: u32, ton: u8) -> Vec<u8> {
        let mut aus = Cursor::new(Vec::new());
        RgbImage::from_fn(breite, hoehe, |x, y| Rgb([(x % 251) as u8, (y % 241) as u8, ton])).write_to(&mut aus, ImageFormat::Png).unwrap();
        aus.into_inner()
    }

    /// Eine geheime Stadt mit einem Bild, das die App öffnen kann, und einem AVIF.
    fn aufbau() -> Aufbau {
        let tmp = tempfile::tempdir().unwrap();
        let pfad = tmp.path().join("Daten");
        let welt = Datenordner::neu(&pfad).lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let ort = crate::Datenort { pfad, art: crate::Ortsart::Vorgabe };
        let a = Aufbau { zustand: Zustand::neu(Default::default(), Some(ort), false), welt, tmp };
        a.lege("karten/Tor.png", &png(60, 30, 1));
        a.lege("neu.avif", b"\0\0\0\x20ftypavif\0\0\0\0avifmif1miafMA1B");
        std::fs::create_dir_all(a.welt.artikel_ordner()).unwrap();
        let text = "![Tor](karten/tor.PNG) ![Neu](neu.avif) ![weg](fehlt.png) ![raus](../arbeitsbereich.toml)";
        let artikel = format!("---\nkaiserreich: 1\nid: {STADT}\ntitel: Ebrunn\ntyp: welt\nsicht: spielleiter\nbild: karten/Tor.png\nerstellt: \"2026-01-01T00:00:00Z\"\ngeaendert: \"2026-01-02T00:00:00Z\"\n---\n\n{text}\n");
        std::fs::write(a.welt.artikel_ordner().join("Ebrunn.md"), artikel).unwrap();
        a
    }

    impl Aufbau {
        fn b(&self) -> &str {
            self.welt.angaben.id.als_str()
        }

        fn lege(&self, rel: &str, inhalt: &[u8]) {
            let ziel = self.welt.medien_ordner().join(rel);
            std::fs::create_dir_all(ziel.parent().unwrap()).unwrap();
            std::fs::write(ziel, inhalt).unwrap();
        }

        fn lies(&self, pfade: &[&str]) -> Result<Vec<Bild>, Fehler> {
            lies_bilder(&self.zustand, &self.welt.angaben.id, &pfade.iter().map(|p| p.to_string()).collect::<Vec<_>>())
        }

        fn ki(&self) -> Kiordner {
            Kiordner::neu(&self.zustand.datenordner().unwrap()).unwrap()
        }

        fn aktendatei(&self) -> PathBuf {
            self.ki().auftraege(&self.welt.angaben.id).join(format!("{AKTE}.json"))
        }

        /// Ein fertiger Bericht, wie ihn die Auswertung zu diesem Bild anlegt.
        fn bericht(&self, pfad: &str) {
            let wert = self.lies(&["karten/Tor.png"]).map(|b| als_wert(&b[0].daten)).unwrap();
            let akte: Akte = serde_json::from_value(serde_json::json!({
                "format": 1, "id": AKTE, "profil_name": "Bildarchivar", "anbieter": "Claude", "modell": "bestellt", "blick": "alles",
                "wunsch": { "bereich": self.b(), "art": "bildbeschreibung", "profil": "bildarchivar", "artikel": STADT, "bilder": [pfad] },
                "begonnen": "2026-12-23T12:00:00Z", "stand": "fertig", "hoechstens": 5, "artikel": [], "ausgelassen": [], "entscheidungen": [],
                "bericht": {
                    "modell": "claude-sonnet-5-6", "zusammenfassung": "", "bauauftrag": null, "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 }, "funde": [], "vorschlaege": [],
                    "bilder": [{ "nr": 1, "pfad": pfad, "pruefwert": wert, "beschreibung": "Ein Tor.", "schlagworte": ["Tor"], "artikel": [STADT], "bescheid": "offen", "bescheid_am": null }]
                }
            }))
            .unwrap();
            self.ki().schreibe(&self.aktendatei(), &akte).unwrap();
        }

        fn nimm(&self, beschreibung: &str, artikel: &[&str]) -> Result<Aktenansicht, Fehler> {
            let worte = |w: &[&str]| w.iter().map(|w| w.to_string()).collect();
            nimm_an(&self.zustand, self.b(), AKTE, 1, Zusage { beschreibung: beschreibung.into(), schlagworte: worte(&[" Tor ", "", "Tor", "Stein"]), artikel: worte(artikel) })
        }

        fn angaben(&self) -> Vec<Bildangabenzeile> {
            angaben(&self.zustand, self.b()).unwrap()
        }
    }

    fn grund<T>(e: Result<T, Fehler>) -> String {
        e.err().map(|f| f.to_string()).unwrap_or_default()
    }

    #[test]
    fn bild_ausserhalb_der_medien_wird_abgewiesen() {
        let a = aufbau();
        let draussen = a.tmp.path().join("draussen.png");
        std::fs::write(&draussen, png(5, 5, 9)).unwrap();
        std::fs::write(a.welt.ordner.join("daneben.png"), png(5, 5, 9)).unwrap();
        for pfad in [draussen.to_str().unwrap(), "../daneben.png", "karten/../../daneben.png", "karten\\..\\..\\daneben.png", "/daneben.png", "karten", "", "."] {
            assert!(grund(a.lies(&["karten/Tor.png", pfad])).contains("gibt es im Medienordner nicht"), "{pfad}");
        }
        assert!(!grund(a.lies(&[draussen.to_str().unwrap()])).contains(a.tmp.path().to_str().unwrap()), "der Grund nennt keinen Pfad");
        // Auch nicht aus einem Bericht, etwa vom anderen Gerät.
        a.bericht("../daneben.png");
        assert!(grund(a.nimm("Ein Tor.", &[])).contains("gibt es nicht mehr"));
        assert!(a.angaben().is_empty());
    }

    #[test]
    fn avif_wird_vorher_genannt() {
        let a = aufbau();
        let wahl = artikelbilder(&a.zustand, a.b(), STADT).unwrap();
        let zeilen: Vec<_> = wahl.iter().map(|b| (b.pfad.as_str(), b.lesbar, b.beschrieben)).collect();
        assert_eq!(zeilen, [("karten/Tor.png", true, false), ("neu.avif", false, false)], "jedes einmal, wie es im Ordner heißt");
        assert!(Path::new(&wahl[0].datei).is_file());
        let g = grund(a.lies(&["karten/Tor.png", "neu.avif"]));
        assert!(g.contains("„neu.avif“ kann die App nicht öffnen"), "{g}");
        // Ein halbes PNG fällt spätestens in der Vorschau auf.
        a.lege("halb.png", &png(300, 300, 1)[..400]);
        assert!(grund(a.lies(&["halb.png"])).contains("„halb.png“"));
        assert!(grund(a.lies(&["karten/Tor.png"; 11])).contains("Mehr als 10"));
    }

    #[test]
    fn bilder_gehen_klein_und_ohne_begleitdaten_hinaus() {
        let a = aufbau();
        a.lege("gross.png", &png(3000, 1500, 7));
        let b = &a.lies(&["gross.png"]).unwrap()[0];
        assert_eq!((b.art, b.breite, b.hoehe), ("image/jpeg", 1568, 784));
        let gelesen = image::load_from_memory(&b.daten).unwrap();
        assert_eq!((gelesen.width(), gelesen.height()), (1568, 784), "die Größe, nach der gezählt wird");
        assert_eq!(a.lies(&["gross.png"]).unwrap()[0], *b, "beim Start dasselbe wie in der Vorschau");

        // Eine Bemerkung im JPEG verlässt den PC nicht.
        let mut jpeg = Cursor::new(Vec::new());
        RgbImage::new(20, 10).write_to(&mut jpeg, ImageFormat::Jpeg).unwrap();
        let mut mit = jpeg.into_inner();
        let notiz = b"Schattenbund";
        mit.splice(2..2, [&[0xff, 0xfe, 0, notiz.len() as u8 + 2], &notiz[..]].concat());
        a.lege("notiz.jpg", &mit);
        let b = &a.lies(&["notiz.jpg"]).unwrap()[0];
        assert!((b.breite, b.hoehe) == (20, 10) && !b.daten.windows(notiz.len()).any(|w| w == notiz));

        // Durchsichtiges bleibt durchsichtig, solange es klein genug ist.
        let mut wappen = Cursor::new(Vec::new());
        RgbaImage::from_pixel(8, 8, Rgba([200, 0, 0, 0])).write_to(&mut wappen, ImageFormat::Png).unwrap();
        assert_eq!(verkleinere(wappen.get_ref(), "w").unwrap().art, "image/png");
        let mut wirr = 1u32;
        let rauschen = RgbaImage::from_fn(1200, 1200, |_, _| {
            wirr = wirr.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let [r, g, b, _] = (wirr >> 8).to_le_bytes();
            Rgba([r, g, b, 120])
        });
        let mut gross = Cursor::new(Vec::new());
        rauschen.write_to(&mut gross, ImageFormat::Png).unwrap();
        assert_eq!(verkleinere(gross.get_ref(), "r").unwrap().art, "image/jpeg");
    }

    #[test]
    fn annehmen_bearbeiten_und_entfernen() {
        let a = aufbau();
        a.bericht("karten/tor.PNG");
        let offen = |v: &Aktenansicht| serde_json::to_value(v).unwrap()["punkte"][0]["bescheid"] == "offen";
        assert!(offen(&aktenansicht(&a.zustand, a.b(), AKTE).unwrap()));
        let artikel = std::fs::read(a.welt.artikel_ordner().join("Ebrunn.md")).unwrap();

        assert!(grund(a.nimm("  ", &[])).contains("leer"));
        assert!(grund(a.nimm(&"x".repeat(4001), &[])).contains("zu lang"));
        assert!(grund(a.nimm("Ein Tor.", &[STADT, "fehlt00001"])).contains("Einen der Artikel gibt es nicht mehr"));
        assert!(a.angaben().is_empty() && offen(&aktenansicht(&a.zustand, a.b(), AKTE).unwrap()), "abgewiesen heißt: nichts geschrieben");

        assert!(!offen(&a.nimm(" Ein Tor aus Stein. ", &[STADT, STADT]).unwrap()));
        let zeilen = a.angaben();
        assert_eq!(zeilen.len(), 1);
        let z = &zeilen[0];
        assert_eq!((z.pfad.as_str(), z.beschreibung.as_str(), z.schlagworte.join(",")), ("karten/Tor.png", "Ein Tor aus Stein.", "Tor,Stein".into()));
        assert_eq!((z.artikel.len(), z.artikel[0].titel.as_str(), z.modell.as_deref(), z.ausgetauscht), (1, "Ebrunn", Some("claude-sonnet-5-6"), false));
        assert_eq!(z.akte.as_ref().map(|k| k.als_str()), Some(AKTE));
        assert!(artikelbilder(&a.zustand, a.b(), STADT).unwrap()[0].beschrieben);

        a.nimm("Das Nordtor.", &[]).unwrap();
        assert_eq!((a.angaben()[0].beschreibung.as_str(), a.angaben()[0].artikel.len()), ("Das Nordtor.", 0));

        assert!(entferne(&a.zustand, a.b(), "karten/Tor.png").unwrap().is_empty());
        assert!(!artikelbilder(&a.zustand, a.b(), STADT).unwrap()[0].beschrieben);
        a.nimm("Wieder da.", &[]).unwrap();
        assert_eq!(a.angaben().len(), 1);
        assert_eq!(std::fs::read(a.welt.artikel_ordner().join("Ebrunn.md")).unwrap(), artikel, "der Artikel bleibt Byte für Byte");
    }

    #[test]
    fn ausgetauschtes_bild_wird_nicht_blind_beschrieben() {
        let a = aufbau();
        a.bericht("karten/Tor.png");
        a.nimm("Ein Tor.", &[STADT]).unwrap();
        a.lege("karten/Tor.png", &png(60, 30, 200));
        assert!(a.angaben()[0].ausgetauscht);
        assert!(grund(a.nimm("Ein Tor.", &[])).contains("nicht mehr das, was Claude beschrieben hat"));
        std::fs::remove_file(a.welt.medien_ordner().join("karten/Tor.png")).unwrap();
        assert!(a.angaben().is_empty(), "nur Bilder, die es gibt");
        assert!(grund(a.nimm("Ein Tor.", &[])).contains("gibt es nicht mehr"));
    }

    #[test]
    fn dasselbe_bild_geht_nicht_zweimal_hinaus() {
        let a = aufbau();
        let g = grund(a.lies(&["karten/Tor.png", "karten/TOR.PNG"]));
        assert!(g.contains("zweimal dabei") && g.contains("TOR.PNG"), "{g}");
        assert!(a.lies(&["karten/TOR.PNG"]).is_ok());
    }

    #[test]
    fn beschaedigte_angaben_halten_nur_das_schreiben_auf() {
        let a = aufbau();
        a.bericht("karten/Tor.png");
        let datei = a.ki().bildangaben(&a.welt.angaben.id);
        std::fs::write(&datei, "{").unwrap();
        assert_eq!(artikelbilder(&a.zustand, a.b(), STADT).unwrap().iter().filter(|b| b.lesbar && !b.beschrieben).count(), 1, "wählen geht weiter");
        for fehler in [a.nimm("Ein Tor.", &[]).err().unwrap(), angaben(&a.zustand, a.b()).err().unwrap()] {
            assert_eq!(fehler.art(), "bildangaben_beschaedigt");
            assert!(!fehler.to_string().contains("ki-verwaltung"), "{fehler}");
        }
        assert!(lege_beiseite(&a.zustand, a.b()).unwrap().is_empty());
        assert!(lege_beiseite(&a.zustand, a.b()).is_err(), "eine heile bleibt");
        a.nimm("Ein Tor.", &[]).unwrap();
        assert_eq!(a.angaben().len(), 1);
    }

    /// Schreibt gleich lange Bytes, ohne dass Größe und Zeit es verraten.
    fn tausche_heimlich(datei: &Path, zeit: SystemTime) {
        let laenge = std::fs::metadata(datei).unwrap().len();
        std::fs::write(datei, vec![7; laenge as usize]).unwrap();
        std::fs::File::options().write(true).open(datei).unwrap().set_modified(zeit).unwrap();
    }

    #[test]
    fn unveraenderte_bilder_liest_die_app_nur_einmal() {
        let a = aufbau();
        a.bericht("karten/Tor.png");
        a.nimm("Ein Tor.", &[]).unwrap();
        let datei = a.welt.medien_ordner().join("karten/Tor.png");
        let zeit = std::fs::metadata(&datei).unwrap().modified().unwrap();
        let bild = a.lies(&["karten/Tor.png"]).unwrap().remove(0);
        assert!(!a.angaben()[0].ausgetauscht);

        tausche_heimlich(&datei, zeit);
        assert_eq!(a.lies(&["karten/tor.PNG"]).unwrap(), [Bild { name: "karten/tor.PNG".into(), ..bild }], "nicht noch einmal geöffnet");
        assert!(!a.angaben()[0].ausgetauscht, "nicht noch einmal gelesen");
        assert!(grund(a.nimm("Ein Tor.", &[])).contains("nicht mehr das"), "vor dem Schreiben liest sie immer");
        // Eine andere Zeit genügt.
        tausche_heimlich(&datei, zeit + std::time::Duration::from_secs(2));
        assert!(a.lies(&["karten/Tor.png"]).is_err() && a.angaben()[0].ausgetauscht);

        a.lege("a.png", &png(9, 9, 1));
        a.lies(&["a.png"]).unwrap();
        crate::schutzbefehle::vergiss_anmeldung(&a.zustand);
        let g = sperre(&a.zustand.kibilder.gemerkt);
        assert!(g.klein.is_empty() && g.werte.is_empty(), "nach dem Sperren ist nichts mehr da");
        drop(g);
        a.zustand.kibilder.merke(0, |_| panic!("was vor dem Sperren begann, merkt sie sich nicht"));

        // Zu große Dateien liest sie gar nicht erst.
        std::fs::File::create(&datei).unwrap().set_len(DATEI_HOECHSTENS + 1).unwrap();
        assert!(dateiwert(&a.zustand.kibilder, &finde(&a.welt.medien_ordner(), "karten/Tor.png").unwrap()).unwrap().is_none());
    }

    #[test]
    fn beim_oeffnen_eines_bildes_wartet_kein_speichern() {
        let a = aufbau();
        a.bericht("karten/Tor.png");
        a.lege("karten/Tor.png", &png(60, 30, 200));
        let (sender, empfaenger) = std::sync::mpsc::channel();
        std::thread::scope(|s| {
            let schreiben = sperre(&a.zustand.schreibsperre);
            s.spawn(|| sender.send(grund(a.nimm("Ein Tor.", &[]))));
            // Dass es das falsche Bild ist, weiß sie, ohne auf die Sperre zu warten.
            let antwort = empfaenger.recv_timeout(std::time::Duration::from_secs(20));
            drop(schreiben);
            assert!(antwort.is_ok_and(|g| g.contains("nicht mehr das")));
        });
    }

    fn bildordner(a: &Aufbau) -> PathBuf {
        a.ki().profile().join("bilder")
    }

    fn figurbilder(a: &Aufbau) -> usize {
        std::fs::read_dir(bildordner(a)).map_or(0, |e| e.count())
    }

    /// Was die Oberfläche bekommt.
    fn anzeige(p: Result<Profilanzeige, Fehler>) -> serde_json::Value {
        serde_json::to_value(p.unwrap()).unwrap()
    }

    #[test]
    fn figurbild_kommt_klein_zum_profil() {
        let a = aufbau();
        let quelle = a.tmp.path().join("Eigenes Bild.PNG");
        std::fs::write(&quelle, png(3000, 1500, 7)).unwrap();
        for (welches, feld, breite) in [(Figurbild::Portraet, "portraet_pfad", 768), (Figurbild::Hintergrund, "hintergrund_pfad", 1920)] {
            let v = anzeige(setze_figurbild(&a.zustand, "bildarchivar", welches, &quelle));
            let pfad = Path::new(v[feld].as_str().unwrap());
            assert_eq!((pfad.parent().unwrap(), v["geaendert"].as_bool()), (bildordner(&a).as_path(), Some(true)));
            assert_eq!(image::open(pfad).unwrap().width(), breite);
        }
        setze_figurbild(&a.zustand, "bildarchivar", Figurbild::Portraet, &quelle).unwrap();
        assert_eq!(figurbilder(&a), 2, "das ersetzte ist weg");
        assert!(quelle.is_file(), "das ausgesuchte bleibt, wo es war");

        std::fs::write(&quelle, "kein Bild").unwrap();
        assert!(grund(setze_figurbild(&a.zustand, "bildarchivar", Figurbild::Portraet, &quelle)).contains("nicht öffnen"));
        std::fs::File::create(&quelle).unwrap().set_len(DATEI_HOECHSTENS + 1).unwrap();
        assert!(grund(setze_figurbild(&a.zustand, "bildarchivar", Figurbild::Portraet, &quelle)).contains("zu groß"));
        std::fs::write(&quelle, png(9, 9, 1)).unwrap();
        assert!(grund(setze_figurbild(&a.zustand, "gibt-es-nicht", Figurbild::Portraet, &quelle)).contains("gibt es nicht"));
        assert_eq!(figurbilder(&a), 2, "abgewiesen heißt: nichts geschrieben");
    }

    /// F8 und F9: Vorschau, einlesen, nur Sprüche dazu, und Kaputtes ändert nichts.
    #[test]
    fn figur_aus_datei_ganz_oder_gar_nicht() {
        use std::io::Write;
        let a = aufbau();
        let datei = a.tmp.path().join("tinka.zip");
        let packe = |json: &str, bilder: &[(&str, Vec<u8>)]| {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&datei).unwrap());
            for (name, inhalt) in std::iter::once(("figur.json", json.as_bytes().to_vec())).chain(bilder.iter().cloned()) {
                z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
                z.write_all(&inhalt).unwrap();
            }
            z.finish().unwrap();
        };
        let figur = |satz: &str| format!(r#"{{"format":1,"profil":"wiki-lektor","name":"Tinka","sprueche":{{"fertig":["{satz}"]}}}}"#);
        packe(&figur("Eins."), &[("grundbild.png", png(1500, 900, 1)), ("fertig.png", png(40, 40, 2))]);
        let v = figurvorschau(&a.zustand, &datei).unwrap();
        assert_eq!((v.name.as_str(), v.grundbild, v.hintergrund, v.mimiken.as_slice(), v.sprueche["fertig"]), ("Tinka", true, false, &["fertig".to_string()][..], 1));
        assert_eq!(figurbilder(&a), 0, "die Vorschau schreibt nichts");
        assert!(grund(lies_figur_ein(&a.zustand, "wiki-lektor", &datei, "anders", false)).contains("geändert"));
        let da = serde_json::to_value(lies_figur_ein(&a.zustand, "wiki-lektor", &datei, &v.pruefwert, false).unwrap()).unwrap();
        assert!(Path::new(da["anzeige"]["mimik_pfade"]["fertig"].as_str().unwrap()).is_file());
        assert_eq!((da["anzeige"]["profil"]["figur"]["name"].as_str(), figurbilder(&a)), (Some("Tinka"), 2));

        packe(&figur("Zwei."), &[]);
        let v = figurvorschau(&a.zustand, &datei).unwrap();
        let da = lies_figur_ein(&a.zustand, "wiki-lektor", &datei, &v.pruefwert, true).unwrap();
        assert_eq!((da.dazu, figurbilder(&a)), (Some(1), 2), "die Bilder bleiben");

        packe(&figur("Drei."), &[("grundbild.png", png(9, 9, 1)), ("unklar.png", b"kein Bild".to_vec())]);
        assert!(grund(figurvorschau(&a.zustand, &datei)).contains("unklar"));
        assert_eq!(figurbilder(&a), 2);
    }

    /// Liest echte Pakete ein, die nicht ins Repository gehören:
    /// `KI_PAKETE=<Ordner> cargo test -- --ignored pakete_aus_einem_ordner --nocapture`
    #[test]
    #[ignore = "braucht einen Ordner mit Paketen"]
    fn pakete_aus_einem_ordner_lassen_sich_ganz_einlesen() {
        let a = aufbau();
        for datei in std::fs::read_dir(std::env::var("KI_PAKETE").unwrap()).unwrap().map(|d| d.unwrap().path()) {
            let v = figurvorschau(&a.zustand, &datei).unwrap_or_else(|f| panic!("{}: {f}", datei.display()));
            let da = serde_json::to_value(lies_paket_ein(&a.zustand, &datei).unwrap()).unwrap();
            let pfade = da["anzeige"]["mimik_pfade"].as_object().unwrap();
            assert_eq!(pfade.len(), v.mimiken.len());
            assert!(pfade.values().all(|p| Path::new(p.as_str().unwrap()).is_file()));
            println!("{}: Grundbild {}, {} Mimiken, {} Sprüche, Bedenken: {}", v.profil, v.grundbild, v.mimiken.len(), v.sprueche.values().sum::<usize>(), pfade.contains_key("bedenken"));
        }
    }

    /// Vom Aussuchen bis ins Fenster, auch verschlüsselt. Gesperrt kommt nichts.
    #[test]
    fn figurbild_kommt_bis_ins_fenster() {
        use kaiserreich_kern::krypto::Kosten;
        let a = aufbau();
        let quelle = a.tmp.path().join("bild.png");
        std::fs::write(&quelle, png(900, 600, 7)).unwrap();
        let hole = |v: &serde_json::Value| {
            let adresse: String = v["portraet_pfad"].as_str().unwrap().bytes().map(|b| format!("%{b:02X}")).collect();
            let anfrage = tauri::http::Request::builder().uri(format!("http://medien.localhost/{adresse}?klein=240")).body(Vec::new()).unwrap();
            crate::medien::beantworte(&a.zustand, &anfrage)
        };
        let breite = |antwort: tauri::http::Response<Vec<u8>>| image::load_from_memory(antwort.body()).unwrap().width();
        assert_eq!(breite(hole(&anzeige(setze_figurbild(&a.zustand, "wiki-lektor", Figurbild::Portraet, &quelle)))), 240);

        let daten = a.zustand.datenordner().unwrap();
        let (anmeldung, _) = daten.richte_schutz_ein_mit("Rabe mit Krone 1252", Kosten::PROBE, Kosten::PROBE).unwrap();
        daten.schliesse_auf(&anmeldung);
        daten.setze_verschluesselung(&anmeldung, true, &mut |_, _| {}).unwrap();
        *sperre(&a.zustand.anmeldung) = Some(anmeldung);
        let v = anzeige(setze_figurbild(&a.zustand, "wiki-lektor", Figurbild::Portraet, &quelle));
        assert!(kaiserreich_kern::krypto::datei_ist_verschluesselt(Path::new(v["portraet_pfad"].as_str().unwrap())));
        assert_eq!(breite(hole(&v)), 240);
        *sperre(&a.zustand.anmeldung) = None;
        assert_eq!((hole(&v).status(), hole(&v).body().len()), (tauri::http::StatusCode::FORBIDDEN, 0));
        daten.schliesse_ab();
    }

    #[test]
    fn figurbild_entfernen_loescht_nur_im_bilderordner() {
        let a = aufbau();
        let quelle = a.tmp.path().join("bild.png");
        std::fs::write(&quelle, png(9, 9, 1)).unwrap();
        setze_figurbild(&a.zustand, "wiki-lektor", Figurbild::Portraet, &quelle).unwrap();
        let v = anzeige(entferne_figurbild(&a.zustand, "wiki-lektor", Figurbild::Portraet));
        assert_eq!((v["portraet_pfad"].is_null(), v["profil"]["figur"]["portraet"].is_null(), figurbilder(&a)), (true, true, 0));
        entferne_figurbild(&a.zustand, "wiki-lektor", Figurbild::Portraet).unwrap();

        // Eine Datei vom anderen Gerät kann alles nennen.
        let tor = a.welt.medien_ordner().join("karten/Tor.png");
        let daneben = a.ki().profile().join("bild00000001.png");
        std::fs::write(&daneben, png(9, 9, 1)).unwrap();
        let datei = a.ki().profile().join("wiki-lektor.json");
        let mut roh: serde_json::Value = serde_json::from_slice(&std::fs::read(&datei).unwrap()).unwrap();
        for name in [tor.to_str().unwrap(), quelle.to_str().unwrap(), "../bild00000001.png", "bild00000001.png", "../../../Welt/medien/karten/Tor.png", "../wiki-lektor.json"] {
            roh["figur"]["portraet"] = name.into();
            std::fs::write(&datei, roh.to_string()).unwrap();
            entferne_figurbild(&a.zustand, "wiki-lektor", Figurbild::Portraet).unwrap();
            assert!(tor.is_file() && quelle.is_file() && daneben.is_file() && datei.is_file(), "{name}");
        }
    }
}
