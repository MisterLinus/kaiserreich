//! Feedback der Spieler an die Spielleitung (Schritt 12g). Die Regeln
//! stehen im Kern (`kern/src/feedback.rs`), der Speicher beim Dienst in
//! `dienst/src/feedback.rs`.
//!
//! - **Spieler:** Der Knopf in der Fensterleiste öffnet ein Fenster mit Art,
//!   Text und bis zu fünf Bildern. Ein Bildschirmfoto der App nimmt die
//!   WebView selbst auf (`CapturePreview`), ohne das Feedback-Fenster, das
//!   sich dafür kurz versteckt. Jedes Bild wird hier verkleinert und bleibt
//!   bis zum Senden in diesem Entwurf. Beim Senden wird alles mit dem
//!   Kontoschlüssel verschlossen und kommt in den Ausgang; die Wache schickt
//!   es, sobald der Server erreichbar ist.
//! - **Spielleitung:** Die Wache holt alle 30 Sekunden ab, was wartet,
//!   öffnet es mit dem Kontoschlüssel und legt es im Datenordner ab. Danach
//!   ist es beim Server weg.

use std::time::{Duration, Instant};

use kaiserreich_kern::Fehler;
use kaiserreich_kern::datenordner::Datenordner;
use kaiserreich_kern::dienstzugang::Dienstzugang;
use kaiserreich_kern::feedback::{self, BILDER_HOECHSTENS, Eingang, Feedback, Status, TEXT_HOECHSTENS};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::kommentare;
use kaiserreich_kern::geraete::Wache;
use kaiserreich_kern::krypto::Schluessel;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::fernkonten::Fern;
use crate::{Zustand, melde, sperre};

/// So oft versucht der Spieler den Ausgang zu leeren.
const SENDETAKT: Duration = Duration::from_secs(60);
/// So oft schaut die App der Spielleitung nach neuem Feedback.
const ABHOLTAKT: Duration = Duration::from_secs(30);
/// Längste Seite eines verkleinerten Bildes.
const BILDKANTE: u32 = 1920;
const VORSCHAUKANTE: u32 = 360;
/// So groß darf ein Bild sein, das jemand anhängt, bevor es verkleinert wird.
const ROH_HOECHSTENS: usize = 40 * 1024 * 1024;

/// Entwurf und Stand des Sendens.
#[derive(Default)]
pub(crate) struct Feedbacklage {
    /// Die Bilder des offenen Entwurfs: Kennung und verkleinertes JPEG.
    entwurf: Vec<(String, Vec<u8>)>,
    letzter_versuch: Option<Instant>,
    letzter_blick: Option<Instant>,
    problem: Option<String>,
}

/// Ein Bild im Entwurf, mit kleiner Vorschau für das Fenster.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Entwurfsbild {
    id: String,
    vorschau: String,
}

/// Was im Ausgang wartet.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub(crate) struct Ausgang {
    /// Ob das zuletzt gesendete Feedback schon beim Server ist.
    gesendet: bool,
    wartend: usize,
    problem: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Blick {
    konto: String,
    id: String,
}

#[derive(Debug, Deserialize)]
struct Liste {
    #[serde(default)]
    eingaenge: Vec<Blick>,
}

#[derive(Debug, Deserialize)]
struct Verschlossen {
    daten: String,
}

// ---------- Bilder ----------

fn als_jpeg(bild: &image::DynamicImage, kante: u32, guete: u8) -> Result<Vec<u8>, Fehler> {
    let bild = if bild.width() > kante || bild.height() > kante { bild.resize(kante, kante, image::imageops::FilterType::Triangle) } else { bild.clone() };
    let mut aus = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut aus, guete)
        .encode_image(&bild.to_rgb8())
        .map_err(|e| Fehler::Feedback(format!("Das Bild ließ sich nicht verkleinern ({e}).")))?;
    Ok(aus)
}

/// Wie [`verkleinere`], aber ohne Vorschau und nie größer als `hoechstens` Bytes.
pub(crate) fn verkleinere_auf(roh: &[u8], hoechstens: usize) -> Result<Vec<u8>, Fehler> {
    let (gross, _) = verkleinere(roh)?;
    if gross.len() <= hoechstens {
        return Ok(gross);
    }
    let bild = image::load_from_memory(&gross).map_err(|_| Fehler::Feedback("Dieses Bild ließ sich nicht verkleinern.".into()))?;
    let klein = als_jpeg(&bild, BILDKANTE * 2 / 3, 75)?;
    if klein.len() > hoechstens { Err(Fehler::Feedback("Dieses Bild ist auch verkleinert zu groß zum Verschicken.".into())) } else { Ok(klein) }
}

/// Der Ausschnitt, den die Seiten in einem quadratischen Rahmen zeigen, als
/// JPEG mit höchstens 640 Punkten Kante. Gerechnet wie in `bildlage.ts`.
pub(crate) fn quadrat(roh: &[u8], mitte: Option<kaiserreich_kern::wiki::Bildmitte>) -> Result<Vec<u8>, Fehler> {
    if roh.len() > ROH_HOECHSTENS {
        return Err(Fehler::Feedback("Das Bild ist zu groß (mehr als 40 MB).".into()));
    }
    let bild = image::load_from_memory(roh).map_err(|_| Fehler::Feedback("Dieses Bild kann die App nicht lesen.".into()))?;
    let (x, y, zoom) = mitte.map_or((50.0, 30.0, 1.0), |m| (m.x, m.y, m.zoom.unwrap_or(1.0).clamp(1.0, 4.0)));
    let rahmen = bild.width().min(bild.height()) as f32;
    let kante = rahmen / zoom;
    let ab = |stelle: f32, laenge: u32| {
        let ursprung = if zoom <= 1.0 { stelle } else { ((zoom * stelle - 50.0) / (zoom - 1.0)).clamp(0.0, 100.0) };
        ((laenge as f32 - rahmen) * stelle / 100.0 + (rahmen - kante) * ursprung / 100.0).max(0.0) as u32
    };
    let kante_px = (kante as u32).max(1);
    als_jpeg(&bild.crop_imm(ab(x, bild.width()), ab(y, bild.height()), kante_px, kante_px), 640, 85)
}

/// Verkleinert ein Bild auf höchstens 1920 Punkte Kante, als JPEG. Gibt
/// dazu eine kleine Vorschau.
pub(crate) fn verkleinere(roh: &[u8]) -> Result<(Vec<u8>, Vec<u8>), Fehler> {
    if roh.len() > ROH_HOECHSTENS {
        return Err(Fehler::Feedback("Das Bild ist zu groß (mehr als 40 MB).".into()));
    }
    let bild = image::load_from_memory(roh).map_err(|_| Fehler::Feedback("Das ist kein Bild, das die App lesen kann (erlaubt: PNG, JPG, WEBP, GIF, BMP).".into()))?;
    Ok((als_jpeg(&bild, BILDKANTE, 85)?, als_jpeg(&bild, VORSCHAUKANTE, 70)?))
}

fn lege_in_entwurf(zustand: &Zustand, roh: &[u8]) -> Result<Entwurfsbild, Fehler> {
    let (bild, vorschau) = verkleinere(roh)?;
    let mut l = sperre(&zustand.feedback);
    if l.entwurf.len() >= BILDER_HOECHSTENS {
        return Err(Fehler::Feedback(format!("Höchstens {BILDER_HOECHSTENS} Bilder je Feedback.")));
    }
    let id = feedback::neue_kennung();
    l.entwurf.push((id.clone(), bild));
    Ok(Entwurfsbild { id, vorschau: format!("data:image/jpeg;base64,{}", kaiserreich_kern::base64::kodiere(&vorschau)) })
}

/// Nimmt den Inhalt der WebView als PNG auf: die ganze App, so wie sie
/// gerade zu sehen ist, samt eigener Fensterleiste.
#[cfg(windows)]
fn nimm_auf(fenster: &WebviewWindow) -> Result<Vec<u8>, Fehler> {
    use webview2_com::CapturePreviewCompletedHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG;
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
    use windows::Win32::System::Com::{IStream, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET};

    unsafe fn lies(s: &IStream) -> windows::core::Result<Vec<u8>> {
        unsafe {
            let mut stat = STATSTG::default();
            s.Stat(&mut stat, STATFLAG_NONAME)?;
            s.Seek(0, STREAM_SEEK_SET, None)?;
            let mut puffer = vec![0u8; stat.cbSize as usize];
            let mut gelesen = 0u32;
            s.Read(puffer.as_mut_ptr().cast(), puffer.len() as u32, Some(&mut gelesen)).ok()?;
            puffer.truncate(gelesen as usize);
            Ok(puffer)
        }
    }

    let (tx, rx) = std::sync::mpsc::channel::<Result<Vec<u8>, String>>();
    fenster
        .with_webview(move |w| {
            let tx_fertig = tx.clone();
            let gestartet = (|| -> windows::core::Result<()> {
                unsafe {
                    let kern = w.controller().CoreWebView2()?;
                    let strom: IStream = CreateStreamOnHGlobal(HGLOBAL::default(), true)?;
                    let gelesen = strom.clone();
                    let fertig = CapturePreviewCompletedHandler::create(Box::new(move |r| {
                        let bytes = r.and_then(|_| lies(&gelesen)).map_err(|e| e.message());
                        let _ = tx_fertig.send(bytes);
                        Ok(())
                    }));
                    kern.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &strom, &fertig)
                }
            })();
            if let Err(e) = gestartet {
                let _ = tx.send(Err(e.message()));
            }
        })
        .map_err(|e| Fehler::Feedback(format!("Das Bildschirmfoto ging nicht ({e}).")))?;
    match rx.recv_timeout(Duration::from_secs(15)) {
        Ok(Ok(b)) if !b.is_empty() => Ok(b),
        Ok(Ok(_)) => Err(Fehler::Feedback("Das Bildschirmfoto blieb leer.".into())),
        Ok(Err(e)) => Err(Fehler::Feedback(format!("Das Bildschirmfoto ging nicht ({e})."))),
        Err(_) => Err(Fehler::Feedback("Das Bildschirmfoto kam nicht rechtzeitig.".into())),
    }
}

#[cfg(not(windows))]
fn nimm_auf(_fenster: &WebviewWindow) -> Result<Vec<u8>, Fehler> {
    Err(Fehler::Feedback("Bildschirmfotos gehen nur unter Windows.".into()))
}

// ---------- Beim Spieler ----------

/// Baut das Feedback, verschließt es und legt es in den Ausgang. Gibt die Kennung.
#[allow(clippy::too_many_arguments)]
pub(crate) fn lege_bereit(
    daten: &Datenordner,
    konto: &Kennung,
    schluessel: &Schluessel,
    art: &str,
    text: &str,
    seite: &str,
    bericht: Option<String>,
    bilder: Vec<Vec<u8>>,
    jetzt: u64,
) -> Result<String, Fehler> {
    let text = text.trim();
    if text.is_empty() && bilder.is_empty() {
        return Err(Fehler::Feedback("Schreib bitte kurz, worum es geht, oder häng ein Bild an.".into()));
    }
    if text.chars().count() > TEXT_HOECHSTENS {
        return Err(Fehler::Feedback(format!("Der Text ist zu lang (höchstens {TEXT_HOECHSTENS} Zeichen).")));
    }
    if bilder.len() > BILDER_HOECHSTENS {
        return Err(Fehler::Feedback(format!("Höchstens {BILDER_HOECHSTENS} Bilder je Feedback.")));
    }
    let f = Feedback {
        art: feedback::art(art).into(),
        text: text.into(),
        version: kaiserreich_kern::APP_VERSION.into(),
        seite: seite.chars().take(200).collect(),
        zeit: jetzt,
        bericht,
        bilder,
    };
    let id = feedback::neue_kennung();
    daten.lege_feedback_bereit(&id, &feedback::versiegle(schluessel, konto, &id, &f))?;
    Ok(id)
}

/// Schickt, was im Ausgang wartet. Gibt, wie viele angekommen sind.
pub(crate) fn sende_ausgang_mit(daten: &Datenordner, fern: &Fern, sitzung: &str) -> Result<usize, Fehler> {
    let mut n = 0;
    for (id, verschlossen) in daten.feedback_ausgang() {
        let (status, text) = fern.rufe_roh("POST", "/spieler/feedback", format!("Sitzung {sitzung}"), Some(json!({ "id": id, "daten": verschlossen })))?;
        if status != 200 {
            return Err(crate::fernkonten::absage(status, &text));
        }
        daten.feedback_abgegeben(&id)?;
        n += 1;
    }
    Ok(n)
}

/// Der Weg zum Dienst für einen angemeldeten Spieler.
fn spielerweg(zustand: &Zustand, daten: &Datenordner) -> Option<(Fern, String)> {
    sperre(&zustand.spieler).as_ref()?;
    let z = daten.spielerzugang()?;
    let sitzung = crate::geraet::sitzung(zustand, daten)?;
    Some((Fern::neu(&z.adresse), sitzung))
}

/// Leert den Ausgang, wenn es geht, und merkt sich, was dabei schiefging.
pub(crate) fn sende_jetzt(zustand: &Zustand) -> Result<usize, Fehler> {
    let daten = zustand.datenordner()?;
    sperre(&zustand.feedback).letzter_versuch = Some(Instant::now());
    if daten.feedback_wartend() == 0 {
        return Ok(0);
    }
    let ergebnis = match spielerweg(zustand, &daten) {
        Some((fern, sitzung)) => sende_ausgang_mit(&daten, &fern, &sitzung),
        None => Err(Fehler::Feedback("Ohne Anmeldung beim Server wartet das Feedback, bis du wieder angemeldet bist.".into())),
    };
    sperre(&zustand.feedback).problem = ergebnis.as_ref().err().map(|f| f.to_string());
    ergebnis
}

fn ausgang(zustand: &Zustand, gesendet: bool) -> Ausgang {
    let wartend = zustand.datenordner().map(|d| d.feedback_wartend()).unwrap_or(0);
    Ausgang { gesendet, wartend, problem: if wartend > 0 { sperre(&zustand.feedback).problem.clone() } else { None } }
}

/// Nimmt die App, wie sie gerade aussieht, als Bild in den Entwurf auf.
#[tauri::command]
pub(crate) async fn feedback_bildschirmfoto(app: AppHandle, fenster: WebviewWindow) -> Result<Entwurfsbild, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let png = nimm_auf(&fenster)?;
        lege_in_entwurf(&app.state::<Zustand>(), &png)
    })
    .await
    .map_err(|e| Fehler::Feedback(format!("Das Bildschirmfoto ging nicht ({e}).")))?
}

/// Nimmt ein Bild aus der Zwischenablage oder einer Datei in den Entwurf.
/// Die Bytes kommen roh, ohne JSON.
#[tauri::command]
pub(crate) async fn feedback_bild_einfuegen(app: AppHandle, request: tauri::ipc::Request<'_>) -> Result<Entwurfsbild, Fehler> {
    let tauri::ipc::InvokeBody::Raw(roh) = request.body() else {
        return Err(Fehler::Feedback("Das Bild kam nicht an.".into()));
    };
    let roh = roh.clone();
    tauri::async_runtime::spawn_blocking(move || lege_in_entwurf(&app.state::<Zustand>(), &roh))
        .await
        .map_err(|e| Fehler::Feedback(format!("Das Bild ließ sich nicht verkleinern ({e}).")))?
}

/// Nimmt ein Bild wieder aus dem Entwurf.
#[tauri::command]
pub(crate) fn feedback_bild_entfernen(zustand: State<'_, Zustand>, id: String) {
    sperre(&zustand.feedback).entwurf.retain(|(i, _)| *i != id);
}

/// Verwirft den Entwurf (Fenster geschlossen).
#[tauri::command]
pub(crate) fn feedback_entwurf_verwerfen(zustand: State<'_, Zustand>) {
    sperre(&zustand.feedback).entwurf.clear();
}

/// Verschließt das Feedback, legt es in den Ausgang und versucht gleich,
/// es zu schicken. Ohne Netz wartet es.
#[tauri::command]
pub(crate) async fn feedback_senden(
    app: AppHandle,
    art: String,
    text: String,
    seite: String,
    bericht: bool,
    bilder: Vec<String>,
) -> Result<Ausgang, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        let zustand = app.state::<Zustand>();
        let daten = zustand.datenordner()?;
        let Some(a) = sperre(&zustand.spieler).clone() else {
            return Err(Fehler::Feedback("Feedback schicken geht nur mit einem Spielerkonto.".into()));
        };
        let bytes: Vec<Vec<u8>> = {
            let l = sperre(&zustand.feedback);
            bilder.iter().filter_map(|id| l.entwurf.iter().find(|(i, _)| i == id).map(|(_, b)| b.clone())).collect()
        };
        let bericht = bericht.then(|| daten.fehlerbericht().als_text_bereinigt()).filter(|b| !b.trim().is_empty());
        lege_bereit(&daten, &a.konto, &a.schluessel, &art, &text, &seite, bericht, bytes, crate::geraet::jetzt())?;
        sperre(&zustand.feedback).entwurf.clear();
        let gesendet = sende_jetzt(&zustand).is_ok() && daten.feedback_wartend() == 0;
        Ok(ausgang(&zustand, gesendet))
    })
    .await
    .map_err(|e| Fehler::Feedback(format!("Das Feedback ließ sich nicht schicken ({e}).")))?
}

/// Wie viel Feedback auf das Netz wartet.
#[tauri::command]
pub(crate) fn feedback_ausgang_stand(zustand: State<'_, Zustand>) -> Ausgang {
    ausgang(&zustand, false)
}

// ---------- Bei der Spielleitung ----------

/// Holt ab, was beim Dienst wartet, legt es hier ab und nimmt es dort weg.
/// Gibt die neu angekommenen. Ein Kommentar (0.5.3) kommt zu seinem Artikel
/// statt zum Feedback und steht hier nur mit Name und Art.
#[cfg(test)]
pub(crate) fn hole_mit(daten: &Datenordner, fern: &Fern, zugang: &Dienstzugang, wache: &Wache) -> Result<Vec<Eingang>, Fehler> {
    hole_alles(daten, fern, zugang, wache).map(|(neu, _)| neu)
}

/// Wie `hole_mit`, dazu: Löschte ein Spieler einen eigenen Kommentar? Dann
/// soll das Wiki bald neu hinaus, damit er auch bei den anderen verschwindet.
pub(crate) fn hole_alles(daten: &Datenordner, fern: &Fern, zugang: &Dienstzugang, wache: &Wache) -> Result<(Vec<Eingang>, bool), Fehler> {
    let anmeldung = || format!("Bearer {}", zugang.schluessel);
    let (status, text) = fern.rufe_roh("GET", "/admin/feedback", anmeldung(), None)?;
    if status != 200 {
        return Err(crate::fernkonten::absage(status, &text));
    }
    let liste: Liste = serde_json::from_str(&text).map_err(|e| Fehler::Dienst { grund: format!("Die Antwort ist unlesbar ({e}).") })?;
    let mut neu = Vec::new();
    let mut abgeholt = Vec::new();
    let mut geloescht = false;
    // Ein Konto, das dieser PC nur nicht kennt, etwa nach dem Zurückspielen
    // einer älteren Sicherung: Sein Feedback bleibt beim Server.
    let geloeschte = daten.geloeschte_konten()?;
    let unbekannt = |konto: &str| Kennung::parse(konto).is_ok_and(|k| !daten.kennt_konto(&k)) && !geloeschte.iter().any(|g| g == konto);
    for b in liste.eingaenge {
        if !feedback::ist_kennung(&b.id) {
            continue;
        }
        if daten.hat_feedback(&b.id) {
            abgeholt.push(json!({ "konto": b.konto, "id": b.id }));
            continue;
        }
        if unbekannt(&b.konto) {
            continue;
        }
        let (status, text) = fern.rufe_roh("GET", &format!("/admin/feedback/{}/{}", b.konto, b.id), anmeldung(), None)?;
        if status != 200 {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Verschlossen>(&text) else { continue };
        let geoeffnet = Kennung::parse(&b.konto).map_err(|_| Fehler::KontoFehlt).and_then(|k| daten.oeffne_feedback(&k, &b.id, &v.daten).map(|o| (k, o)));
        let eingang = match geoeffnet {
            Ok((k, (f, name))) => match nimm_kommentar(daten, wache, &k, &name, &f)? {
                Kommentarweg::Keiner => wache.unter(|| daten.speichere_feedback(&b.id, &k, &name, &f))??,
                Kommentarweg::Angekommen(neues) => {
                    abgeholt.push(json!({ "konto": b.konto, "id": b.id }));
                    geloescht |= neues.is_none();
                    neu.extend(neues);
                    continue;
                }
                Kommentarweg::Spaeter => continue,
                Kommentarweg::Heimatlos(f) => wache.unter(|| daten.speichere_feedback(&b.id, &k, &name, &f))??,
            },
            // Das Konto ist gelöscht oder sein Schlüssel fehlt: Das
            // wird nie mehr lesbar. Ein Vermerk bleibt, damit nichts still verschwindet.
            Err(Fehler::KontoFehlt | Fehler::PaketOhneSchluessel) => {
                let k = Kennung::parse(&b.konto).unwrap_or_else(|_| Kennung::neu());
                let f = Feedback {
                    art: "sonstiges".into(),
                    text: "Dieses Feedback ließ sich nicht öffnen: Das Konto gibt es auf diesem PC nicht (mehr), oder sein Schlüssel fehlt.".into(),
                    ..Feedback::default()
                };
                wache.unter(|| daten.speichere_feedback(&b.id, &k, &b.konto, &f))??
            }
            Err(_) => continue,
        };
        neu.push(eingang);
        abgeholt.push(json!({ "konto": b.konto, "id": b.id }));
    }
    if !abgeholt.is_empty() {
        let (status, text) = fern.rufe_roh("POST", "/admin/feedback/abgeholt", anmeldung(), Some(json!({ "eintraege": abgeholt })))?;
        if status != 200 {
            return Err(crate::fernkonten::absage(status, &text));
        }
    }
    Ok((neu, geloescht))
}

/// Was aus einem geöffneten Feedback wurde, wenn es ein Kommentar ist.
enum Kommentarweg {
    Keiner,
    /// Abgelegt; `Some`, wenn die Spielleitung davon erfahren soll.
    Angekommen(Option<Eingang>),
    /// Er lässt sich nicht zu seinem Artikel legen: Der Text bleibt als Feedback.
    Heimatlos(Feedback),
    /// Eine Löschung, die gerade nicht geht: Sie wartet weiter beim Server.
    Spaeter,
}

fn nimm_kommentar(daten: &Datenordner, wache: &Wache, konto: &Kennung, name: &str, f: &Feedback) -> Result<Kommentarweg, Fehler> {
    let Some(s) = kommentare::sendung(f) else {
        return Ok(Kommentarweg::Keiner);
    };
    let heimatlos = |warum: &str| {
        Kommentarweg::Heimatlos(Feedback { art: "sonstiges".into(), text: format!("{warum}\n\n{}", s.text), version: f.version.clone(), zeit: f.zeit, ..Feedback::default() })
    };
    let Some(bereich) = daten.arbeitsbereiche()?.into_iter().filter_map(|e| e.ergebnis.ok()).find(|b| b.angaben.id.als_str() == s.bereich) else {
        if s.weg {
            return Ok(Kommentarweg::Angekommen(None));
        }
        return Ok(heimatlos("Kommentar zu einem Artikel, dessen Arbeitsbereich es auf diesem PC nicht gibt:"));
    };
    // Ein einzelner, etwa mit beschädigter Datei, hält das übrige Feedback nicht auf.
    let neu = match wache.unter(|| bereich.nimm_kommentar_an(konto, name, f.zeit, &s))? {
        Ok(neu) => neu,
        Err(_) if s.weg => return Ok(Kommentarweg::Spaeter),
        Err(_) => return Ok(heimatlos("Kommentar, der sich nicht zu seinem Artikel legen ließ:")),
    };
    Ok(Kommentarweg::Angekommen(neu.then(|| Eingang {
        id: s.id,
        konto: konto.als_str().to_string(),
        name: name.into(),
        art: kommentare::ART.into(),
        text: s.text,
        version: f.version.clone(),
        seite: String::new(),
        zeit: f.zeit,
        bericht: None,
        bilder: 0,
        status: Status::Neu,
    })))
}

fn ist_spielleitung_mit_server(zustand: &Zustand) -> Option<(Datenordner, Dienstzugang)> {
    if sperre(&zustand.anmeldung).is_none() || sperre(&zustand.spieler).is_some() {
        return None;
    }
    let daten = zustand.datenordner().ok()?;
    let zugang = daten.dienstzugang().ok().flatten()?;
    Some((daten, zugang))
}

/// Holt ab und meldet neues Feedback allen Fenstern.
pub(crate) fn hole_jetzt(app: &AppHandle) -> Result<Vec<Eingang>, Fehler> {
    let zustand = app.state::<Zustand>();
    sperre(&zustand.feedback).letzter_blick = Some(Instant::now());
    let wache = crate::geraetebefehle::wache(&zustand);
    let Some((daten, zugang)) = ist_spielleitung_mit_server(&zustand) else {
        return Ok(Vec::new());
    };
    // Erst mit allen Konten der anderen Geräte lässt sich alles öffnen (0.4.9).
    crate::geraetebefehle::pruefe_auf_stand(&zustand)?;
    let (neu, geloescht) = hole_alles(&daten, &Fern::neu(&zugang.adresse), &zugang, &wache)?;
    if geloescht {
        crate::livebefehle::vormerken(&zustand);
        melde_zahl(app, &zustand);
    }
    if !neu.is_empty() {
        let namen = |kommentar: bool| -> Vec<String> { neu.iter().filter(|e| (e.art == kommentare::ART) == kommentar).map(|e| e.name.clone()).collect() };
        melde(app, "feedback", "app", json!({ "namen": namen(false), "kommentare": namen(true), "neu": daten.post_neu() }));
    }
    Ok(neu)
}

#[tauri::command]
pub(crate) fn feedback_liste(zustand: State<'_, Zustand>) -> Result<Vec<Eingang>, Fehler> {
    Ok(zustand.datenordner()?.feedback_eingaenge())
}

/// Schaut sofort nach neuem Feedback.
#[tauri::command]
pub(crate) async fn feedback_abholen(app: AppHandle) -> Result<Vec<Eingang>, Fehler> {
    tauri::async_runtime::spawn_blocking(move || {
        hole_jetzt(&app)?;
        Ok(app.state::<Zustand>().datenordner()?.feedback_eingaenge())
    })
    .await
    .map_err(|e| Fehler::Feedback(format!("Das Abholen ging nicht ({e}).")))?
}

/// Ein Bild eines Feedbacks, als JPEG-Bytes.
#[tauri::command]
pub(crate) fn feedback_bild(zustand: State<'_, Zustand>, id: String, nr: u32) -> Result<tauri::ipc::Response, Fehler> {
    Ok(tauri::ipc::Response::new(zustand.datenordner()?.feedback_bild(&id, nr)?))
}

#[tauri::command]
pub(crate) fn feedback_status(app: AppHandle, zustand: State<'_, Zustand>, id: String, status: Status) -> Result<Eingang, Fehler> {
    let e = zustand.datenordner()?.setze_feedback_status(&id, status)?;
    melde_zahl(&app, &zustand);
    Ok(e)
}

#[tauri::command]
pub(crate) fn feedback_loeschen(app: AppHandle, zustand: State<'_, Zustand>, id: String) -> Result<(), Fehler> {
    zustand.datenordner()?.loesche_feedback(&id)?;
    melde_zahl(&app, &zustand);
    Ok(())
}

/// Sagt allen Fenstern, wie viel im Postfach neu ist (für die Zahl im Hauptmenü).
pub(crate) fn melde_zahl(app: &AppHandle, zustand: &Zustand) {
    let neu = zustand.datenordner().map(|d| d.post_neu()).unwrap_or(0);
    melde(app, "feedback", "app", json!({ "namen": [], "kommentare": [], "neu": neu }));
}

/// Startet den Faden fürs Feedback. Läuft, bis die App endet.
pub(crate) fn starte_wache(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let zustand = app.state::<Zustand>();
            if zustand.endet.load(std::sync::atomic::Ordering::Relaxed) {
                return;
            }
            let jetzt = Instant::now();
            let (senden, holen) = {
                let l = sperre(&zustand.feedback);
                (l.letzter_versuch.is_none_or(|v| jetzt.duration_since(v) >= SENDETAKT), l.letzter_blick.is_none_or(|b| jetzt.duration_since(b) >= ABHOLTAKT))
            };
            if senden && sperre(&zustand.spieler).is_some() {
                let _ = sende_jetzt(&zustand);
            }
            if holen {
                let _ = hole_jetzt(&app);
            }
        }
    });
}

#[cfg(test)]
#[path = "feedback_tests.rs"]
mod tests;
