//! Kampagnen in der App (0.6.8). Die Spielleitung pflegt sie, ein Spieler
//! liest nur seine Sicht davon, die mit den Regeln zu ihm kommt
//! (`kern/src/kampagne.rs`).
//!
//! Von allem hier stehen nur drei Befehle in `rollen::FUER_SPIELER`: der
//! Stand, eine Datei daraus und die Bitte um einen Platz mit dem eigenen Bogen.

use std::collections::BTreeMap;

use kaiserreich_kern::Fehler;
use kaiserreich_kern::{ablage, base64, geschichte};
use kaiserreich_kern::bogen::{Bogen, Bogenordner, Schreiber};
use kaiserreich_kern::kampagne::{self, Blogsicht, Kampagne, Kampagnenordner, Sicht};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::regelwerk::Regelordner;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::bogenbefehle::betrachter;
use crate::dienstbefehle::als_spielleitung;
use crate::regelbefehle::geraetekennung;
use crate::{Zustand, melde, sperre};

const GROESSTE_VORLAGE: u64 = 40 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Unlesbar {
    id: String,
    problem: String,
}

#[derive(Debug, Default, Serialize)]
pub(crate) struct Kampagnenstand {
    /// Nur bei der Spielleitung.
    kampagnen: Vec<Kampagne>,
    unlesbar: Vec<Unlesbar>,
    /// Je Bogen auf einem Platz, was an ihm nicht passt.
    passt_nicht: BTreeMap<String, String>,
    /// Nur beim Spieler.
    sichten: Vec<Sicht>,
    /// Nur bei der Spielleitung: je Kampagne die Blogs, in denen etwas steht.
    blogs: BTreeMap<String, Vec<Blogsicht>>,
    /// Ebenso: die Friedhöfe abgeschlossener Kampagnen (0.6.26).
    friedhoefe: BTreeMap<String, kampagne::Friedhofsicht>,
    /// Nur bei der Spielleitung: je Kampagne die Vorlagen, auf die jemand wartet.
    vorlagen: BTreeMap<String, Vec<kaiserreich_kern::unterschriften::Vorlage>>,
}

pub(crate) fn kaputt(grund: &str) -> Fehler {
    Fehler::Regelwerk { grund: grund.into() }
}

pub(crate) fn kennung(id: &str) -> Result<Kennung, Fehler> {
    Kennung::parse(id).map_err(|_| kaputt("Diese Kampagne gibt es nicht (mehr)."))
}

pub(crate) fn stand(zustand: &Zustand) -> Result<Kampagnenstand, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let r = Regelordner::neu(&daten)?.lies()?;
    if konto.is_some() {
        return Ok(Kampagnenstand { sichten: kaiserreich_kern::blogreise::sichten(&daten)?, ..Default::default() });
    }
    let mut aus = Kampagnenstand::default();
    for (id, k) in Kampagnenordner::neu(&daten)?.alle() {
        match k {
            Ok(k) => aus.kampagnen.push(k),
            Err(f) => aus.unlesbar.push(Unlesbar { id: id.to_string(), problem: f.to_string() }),
        }
    }
    let boegen = kampagne::boegen(&daten)?;
    aus.blogs = aus.kampagnen.iter().map(|k| (k.id.to_string(), kampagne::blogs(k, &boegen, ""))).filter(|(_, b)| !b.is_empty()).collect();
    if aus.kampagnen.iter().any(|k| k.abschluss.friedhof) {
        let welt = kaiserreich_kern::spielerwelt::Weltordner::neu(&daten)?.lies()?;
        aus.friedhoefe = aus.kampagnen.iter().filter_map(|k| Some((k.id.to_string(), geschichte::friedhof(k, &welt.akten)?))).collect();
    }
    aus.vorlagen = aus.kampagnen.iter().map(|k| (k.id.to_string(), kaiserreich_kern::unterschriften::vorlagen(k, &boegen))).filter(|(_, v)| !v.is_empty()).collect();
    if aus.kampagnen.iter().any(|k| k.nur_voelker || k.plaetze.iter().any(|p| p.eigene_voelker || p.level_bis > 0)) {
        for b in boegen.values() {
            if let Some(text) = aus.kampagnen.iter().find_map(|k| kampagne::passt_nicht(k, b, &r)) {
                aus.passt_nicht.insert(b.id.to_string(), text);
            }
        }
    }
    aus.kampagnen.sort_by_key(|k| k.name.to_lowercase());
    Ok(aus)
}

/// Schreibt als Spielleitung unter der `schreibsperre`.
pub(crate) fn schreibend<T>(zustand: &Zustand, tu: impl FnOnce(&Kampagnenordner, &kaiserreich_kern::datenordner::Datenordner, Schreiber) -> Result<T, Fehler>) -> Result<T, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let daten = als_spielleitung(zustand)?;
    let geraet = geraetekennung(zustand)?;
    let aus = tu(&Kampagnenordner::neu(&daten)?, &daten, Schreiber { wer: "spielleitung", geraet: &geraet })?;
    crate::bogenreisen::vormerken(zustand);
    Ok(aus)
}

/// Ob ein Konto einen Artikel sehen darf. Ein Konto, das es nicht (mehr)
/// gibt, sieht keinen.
pub(crate) fn sicht_aller<'a>(zustand: &'a Zustand, daten: &kaiserreich_kern::datenordner::Datenordner) -> Result<impl Fn(&str, &str) -> bool + use<'a>, Fehler> {
    let konten: BTreeMap<String, kaiserreich_kern::sicht::Betrachter> =
        daten.kontenstand(crate::geraet::jetzt())?.konten.into_iter().map(|k| (k.kennung.to_string(), kaiserreich_kern::sicht::Betrachter::Spieler { konto: k.kennung, gruppen: k.gruppen })).collect();
    Ok(move |konto: &str, artikel: &str| matches!(konto, "" | "spielleitung") || konten.get(konto).is_some_and(|wer| crate::bogenreisen::sieht(zustand, wer, artikel)))
}

/// Vergibt die Plätze, um die Spieler gebeten haben. Wahr, wenn sich etwas tat.
/// Läuft im Hintergrund und deshalb auch, während die Spielleitung als ein
/// Spieler schaut.
pub(crate) fn ordne(zustand: &Zustand) -> Result<bool, Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    if sperre(&zustand.anmeldung).is_none() || sperre(&zustand.spieler).is_some() {
        return Err(Fehler::NurSpielleitung);
    }
    let daten = zustand.datenordner()?;
    let geraet = geraetekennung(zustand)?;
    let s = Schreiber { wer: "spielleitung", geraet: &geraet };
    // Beute, deren Verteilen abbrach, kommt hier nach (0.6.23). Hakt es dabei,
    // hält das den Abgleich nicht auf.
    let beute = Regelordner::neu(&daten)?.lies().and_then(|r| kaiserreich_kern::beute::hole_nach(&daten, &r, s)).unwrap_or(false);
    let sieht = sicht_aller(zustand, &daten)?;
    Ok(daten.ordne_plaetze(&sieht, s)?.etwas() || beute)
}

/// Bittet mit dem eigenen Bogen um einen Platz, oder gibt ihn zurück.
fn bitte(zustand: &Zustand, bogen: &str, kampagne: &str, platz: &str) -> Result<(), Fehler> {
    let _schreiben = sperre(&zustand.schreibsperre);
    let (daten, konto) = betrachter(zustand)?;
    let Some(konto) = konto else { return Err(kaputt("Das geht nur als Spieler.")) };
    let ordner = Bogenordner::neu(&daten)?;
    let fehlt = || kaputt("Diesen Charakter gibt es nicht.");
    let id = Kennung::parse(bogen).map_err(|_| fehlt())?;
    let da = ordner.lies(&id).ok().filter(|b| b.besitzer == konto.als_str()).ok_or_else(fehlt)?;
    // Wo er sitzt. Steht dort schon ein Wechselwunsch, ist es die erste Zeile.
    let sichten = kampagne::beigelegt(&Regelordner::neu(&daten)?.lies()?);
    let sitzt = sichten.iter().find(|k| k.plaetze.iter().any(|p| p.mein && p.person.as_ref().is_some_and(|x| x.bogen == bogen)));
    let neu = if kampagne.is_empty() {
        match sitzt {
            None => vec![],
            // Nur der Wunsch geht zurück, der Platz bleibt (0.6.26).
            Some(_) if da.kampagnen.len() > 1 => da.kampagnen[..1].to_vec(),
            Some(k) => return Err(kaputt(&format!("Aus der Kampagne „{}“ kann dich nur deine Spielleitung herausnehmen.", k.name))),
        }
    } else {
        if da.art == "baukasten" {
            return Err(kaputt("Der Baukasten bleibt frei von Kampagnen. Kopiere den Charakter zuerst."));
        }
        let k = sichten.iter().find(|k| k.id == kampagne).ok_or_else(|| kaputt("Zu dieser Kampagne bist du nicht eingeladen."))?;
        let p = k.plaetze.iter().find(|p| p.id == platz).ok_or_else(|| kaputt("Diesen Platz gibt es nicht (mehr)."))?;
        if p.person.is_some() || p.freigehalten {
            return Err(kaputt("Dieser Platz ist schon vergeben."));
        }
        let vor = format!("{kampagne}/");
        let bittet = ordner.alle().into_iter().filter_map(|g| g.ergebnis.ok()).any(|b| b.id != id && b.besitzer == konto.als_str() && b.kampagnen.iter().any(|x| x.starts_with(&vor)));
        if bittet || k.plaetze.iter().any(|p| p.mein) {
            return Err(kaputt("Du hast in dieser Kampagne schon einen Platz."));
        }
        if !da.zustand.is_empty() {
            return Err(kaputt("Dieser Charakter ist gefallen oder im Ruhestand. Kopiere ihn, wenn du ihn hier spielen willst."));
        }
        let neuer = format!("{kampagne}/{platz}");
        match sitzt {
            None => vec![neuer],
            Some(s) if s.stand == kampagne::BEENDET => da.kampagnen.iter().take(1).cloned().chain([neuer]).collect(),
            Some(s) => return Err(kaputt(&format!("Dieser Charakter spielt noch in der Kampagne „{}“. Herausholen kann ihn nur deine Spielleitung.", s.name))),
        }
    };
    if neu != da.kampagnen {
        let geraet = geraetekennung(zustand)?;
        ordner.speichere(Some(&da), &Bogen { kampagnen: neu, ..da.clone() }, Schreiber { wer: konto.als_str(), geraet: &geraet })?;
        crate::bogenreisen::vormerken(zustand);
    }
    Ok(())
}

// ---------- Bilder ----------

/// Macht reines Weiß am Rand durchsichtig, bei einem Rahmen auch das in der
/// Mitte. Weiß, das rundum eingeschlossen ist, bleibt.
fn stelle_frei(bild: &mut image::RgbaImage, mitte: bool) {
    let (b, h) = bild.dimensions();
    let hell = |p: &image::Rgba<u8>| p.0[3] == 0 || p.0[..3].iter().min().copied().unwrap_or(0) >= 236;
    let ecken = [(0, 0), (b - 1, 0), (0, h - 1), (b - 1, h - 1)];
    if mitte && !hell(bild.get_pixel(b / 2, h / 2)) || !mitte && !ecken.iter().all(|(x, y)| hell(bild.get_pixel(*x, *y))) {
        return;
    }
    let mut offen: Vec<(u32, u32)> = ecken.into_iter().chain(mitte.then_some((b / 2, h / 2))).filter(|(x, y)| hell(bild.get_pixel(*x, *y))).collect();
    let mut weg = vec![false; (b * h) as usize];
    while let Some((x, y)) = offen.pop() {
        let i = (y * b + x) as usize;
        if weg[i] || !hell(bild.get_pixel(x, y)) {
            continue;
        }
        weg[i] = true;
        for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (i64::from(x) + dx, i64::from(y) + dy);
            if nx >= 0 && ny >= 0 && nx < i64::from(b) && ny < i64::from(h) {
                offen.push((nx as u32, ny as u32));
            }
        }
    }
    for y in 0..h {
        for x in 0..b {
            if weg[(y * b + x) as usize] {
                bild.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
                continue;
            }
            // Ein Saum aus halb Weiß bekommt so viel Deckung, wie Farbe darin ist.
            let rand = [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                let (nx, ny) = (i64::from(x) + dx, i64::from(y) + dy);
                nx >= 0 && ny >= 0 && nx < i64::from(b) && ny < i64::from(h) && weg[(ny * i64::from(b) + nx) as usize]
            });
            if rand {
                let p = bild.get_pixel_mut(x, y);
                let deckung = f32::from(255 - p.0[..3].iter().min().copied().unwrap_or(0)) / 255.0;
                let deckung = (deckung * 1.6).clamp(0.05, 1.0);
                for f in &mut p.0[..3] {
                    *f = ((f32::from(*f) - 255.0 * (1.0 - deckung)) / deckung).clamp(0.0, 255.0) as u8;
                }
                p.0[3] = (f32::from(p.0[3]) * deckung) as u8;
            }
        }
    }
}

/// Bringt ein Bild für seinen Platz in Form.
pub(crate) fn forme(roh: &[u8], art: &str) -> Result<Vec<u8>, Fehler> {
    use image::imageops::FilterType::Lanczos3;
    let mut bild = image::load_from_memory(roh).map_err(|_| kaputt("Das ist kein Bild, das die App lesen kann (erlaubt: PNG, JPG, WEBP, GIF, BMP)."))?;
    // „karte“ (0.6.12): Bilder einer Sternkarte. Nebel, Berge, Sternbilder und
    // Sterne bringen ihre Durchsicht mit; freigestellt wird daran nichts.
    let durchsichtig = matches!(art, "rahmen" | "zeichen" | "wappen" | "karte" | "kartenwappen" | "kartenzeichen");
    let (b, h) = (bild.width(), bild.height());
    if art == "banner" && b < h * 3 {
        let neu = (b / 3).max(1);
        bild = bild.crop_imm(0, (h - neu) / 2, b, neu);
    }
    let kante = match art {
        "banner" => 1800,
        "rahmen" => 900,
        "zeichen" => 192,
        "wappen" => 640,
        "bild" => 900,
        "portraet" => 640,
        "karte" => 2000,
        // Die Landkarte (0.6.20) lässt sich vergrößern, ihre Wappen, Zeichen und
        // Figuren bleiben klein: Alles zusammen reist zu jedem Spieler.
        "landkarte" => 4096,
        "kartenwappen" | "pin" => 400,
        "kartenzeichen" => 192,
        // Füllt das Fenster (0.6.17).
        "szene" => 2560,
        _ => 1600,
    };
    // Freigestellt wird in voller Größe: Beim Verkleinern wird der Rand weich.
    // Was auf der Landkarte liegt und schon Durchsicht hat, bleibt, wie es ist.
    let fertig = art == "karte" || art.starts_with("karten") && bild.color().has_alpha() && bild.to_rgba8().pixels().any(|p| p.0[3] < 255);
    if durchsichtig && !fertig {
        let mut rgba = bild.to_rgba8();
        stelle_frei(&mut rgba, art == "rahmen");
        bild = image::DynamicImage::ImageRgba8(rgba);
    }
    if bild.width() > kante || bild.height() > kante {
        bild = bild.resize(kante, kante, Lanczos3);
    }
    let mut aus = std::io::Cursor::new(Vec::new());
    if art == "landkarte" {
        // So groß und so fein, wie es zu einem Spieler reisen kann.
        for (kante, guete) in [(4096, 86), (4096, 76), (3200, 80), (2560, 78), (2048, 74), (1600, 70)] {
            let klein = if bild.width() > kante || bild.height() > kante { bild.resize(kante, kante, Lanczos3) } else { bild.clone() };
            aus = std::io::Cursor::new(Vec::new());
            image::DynamicImage::ImageRgb8(klein.to_rgb8()).write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut aus, guete)).map_err(|_| kaputt("Das Bild ließ sich nicht verkleinern."))?;
            if aus.get_ref().len() <= kampagne::GROESSTES_BILD {
                break;
            }
        }
        return Ok(aus.into_inner());
    }
    let geschrieben = if durchsichtig {
        bild.write_to(&mut aus, image::ImageFormat::Png)
    } else {
        image::DynamicImage::ImageRgb8(bild.to_rgb8()).write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut aus, 86))
    };
    geschrieben.map_err(|_| kaputt("Das Bild ließ sich nicht verkleinern."))?;
    Ok(aus.into_inner())
}

fn waehle_datei(app: &AppHandle, zustand: &Zustand, id: &str, art: &str) -> Result<Option<String>, Fehler> {
    als_spielleitung(zustand)?;
    let id = kennung(id)?;
    let schrift = art == "schrift";
    let dialog = app.dialog().file();
    let dialog = if schrift {
        dialog.set_title("Schriftart auswählen").add_filter("Schriftarten", &["woff2", "ttf", "otf"])
    } else {
        dialog.set_title("Bild auswählen").add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "gif", "bmp"])
    };
    let Some(pfad) = dialog.blocking_pick_file().and_then(|w| w.into_path().ok()) else { return Ok(None) };
    if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > GROESSTE_VORLAGE) {
        return Err(kaputt("Die Datei ist zu groß (mehr als 40 MB)."));
    }
    let roh = ablage::lies_bytes(&pfad)?;
    let fertig = if schrift { roh } else { forme(&roh, art)? };
    schreibend(zustand, |o, _, _| {
        o.lies(&id)?;
        o.lege_datei(&id, &fertig)
    })
    .map(Some)
}

/// Eine Datei als Text für die Oberfläche. Ein Spieler bekommt nur, was seine
/// Sicht nennt.
pub(crate) fn datei(zustand: &Zustand, id: &str, name: &str) -> Result<Option<String>, Fehler> {
    let (daten, konto) = betrachter(zustand)?;
    let id = kennung(id)?;
    if konto.is_some() && !kaiserreich_kern::blogreise::sichten(&daten)?.iter().any(|k| k.id == id.als_str() && k.dateien().contains(name)) {
        return Ok(None);
    }
    let pfad = Kampagnenordner::neu(&daten)?.dateipfad(&id, name).or_else(|| {
        // Das Bild eines Mitspielers liegt bei der Spielleitung an seinem Bogen.
        let boegen = Bogenordner::neu(&daten).ok().filter(|_| konto.is_none())?;
        boegen.alle().into_iter().find_map(|g| boegen.bildpfad(&g.kennung, name))
    });
    let Some(pfad) = pfad else { return Ok(None) };
    let art = match name.rsplit('.').next() {
        Some("png") => "image/png",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        _ => "image/jpeg",
    };
    Ok(Some(format!("data:{art};base64,{}", base64::kodiere(&ablage::lies_bytes(&pfad)?))))
}

pub(crate) async fn nebenher<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&AppHandle, &Zustand) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    tauri::async_runtime::spawn_blocking(move || tu(&app, &app.state::<Zustand>())).await.map_err(|_| kaputt("Das ist abgestürzt. Die Stelle steht im Fehlerbericht."))?
}

pub(crate) fn melde_neu(app: &AppHandle) {
    melde(app, "kampagnen", "app", ());
}

pub(crate) async fn aendernd<T: Send + 'static>(app: AppHandle, tu: impl FnOnce(&AppHandle, &Zustand) -> Result<T, Fehler> + Send + 'static) -> Result<T, Fehler> {
    nebenher(app, |app, z| tu(app, z).inspect(|_| melde_neu(app))).await
}

#[tauri::command]
pub(crate) async fn kampagnen_stand(app: AppHandle) -> Result<Kampagnenstand, Fehler> {
    nebenher(app, |_, z| stand(z)).await
}

#[tauri::command]
pub(crate) async fn kampagne_datei(app: AppHandle, id: String, name: String) -> Result<Option<String>, Fehler> {
    nebenher(app, move |_, z| datei(z, &id, &name)).await
}

/// Ohne Kampagne und Platz gibt der Charakter seinen Platz zurück.
#[tauri::command]
pub(crate) async fn kampagne_bitte(app: AppHandle, bogen: String, kampagne: String, platz: String) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        bitte(z, &bogen, &kampagne, &platz)?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

#[derive(Debug, Serialize)]
pub(crate) struct Regeldatei {
    eintraege: Vec<kaiserreich_kern::regelwerk::Eintrag>,
    vorschau: kampagne::Regelvorschau,
}

fn regelvorschau(zustand: &Zustand, id: &str, neu: &[kaiserreich_kern::regelwerk::Eintrag]) -> Result<kampagne::Regelvorschau, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let k = Kampagnenordner::neu(&daten)?.lies(&kennung(id)?)?;
    Ok(kampagne::pruefe_regeln(&Regelordner::neu(&daten)?.lies()?, &k, neu, &kampagne::boegen(&daten)?))
}

/// Liest eigene Regeln für eine Kampagne aus einer Datei und zeigt, wen sie
/// treffen (0.6.12). Gespeichert wird dabei nichts.
#[tauri::command]
pub(crate) async fn kampagne_regeln_einlesen(app: AppHandle, id: String) -> Result<Option<Regeldatei>, Fehler> {
    nebenher(app, move |app, z| {
        als_spielleitung(z)?;
        let Some(pfad) = app.dialog().file().set_title("Regeln für diese Kampagne auswählen").add_filter("Regeldatei", &["json"]).blocking_pick_file().and_then(|w| w.into_path().ok()) else { return Ok(None) };
        if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > GROESSTE_VORLAGE) {
            return Err(kaputt("Die Datei ist zu groß (mehr als 40 MB)."));
        }
        let roh = ablage::lies_bytes(&pfad)?;
        let wert: serde_json::Value = serde_json::from_slice(&roh).map_err(|_| kaputt("Das ist keine Regeldatei: Sie lässt sich nicht lesen."))?;
        let liste = wert.get("eintraege").cloned().unwrap_or(wert);
        let eintraege: Vec<kaiserreich_kern::regelwerk::Eintrag> = serde_json::from_value(liste).map_err(|_| kaputt("Das ist keine Regeldatei: Darin steht keine Liste von Einträgen."))?;
        let vorschau = regelvorschau(z, &id, &eintraege)?;
        Ok(Some(Regeldatei { eintraege, vorschau }))
    })
    .await
}

/// Werkzeuge aus einer Datei (0.6.12), etwa die einer Kampagne, die bisher
/// außerhalb der App geführt wurde.
#[derive(Debug, Serialize)]
pub(crate) struct Werkzeugdatei {
    werkzeuge: Vec<kampagne::Werkzeug>,
    /// So viele Bilder nennt die Datei, die es in dieser Kampagne nicht gibt.
    /// Sie bleiben weg.
    ohne_bild: usize,
}

/// Nimmt aus eingelesenen Werkzeugen jedes Bild heraus, das `gibt` nicht kennt.
pub(crate) fn ohne_fremde_bilder(werkzeuge: &mut [kampagne::Werkzeug], gibt: &dyn Fn(&str) -> bool) -> usize {
    let mut weg = 0;
    let mut pruefe = |name: &mut String| {
        if !name.is_empty() && !gibt(name) {
            name.clear();
            weg += 1;
        }
    };
    for w in werkzeuge.iter_mut() {
        pruefe(&mut w.bild);
        w.bilder.iter_mut().for_each(|b| {
            pruefe(&mut b.bild);
            pruefe(&mut b.hell);
        });
        w.bilder.retain(|b| !b.bild.is_empty());
        w.zeilen.iter_mut().for_each(|z| pruefe(&mut z.bild));
    }
    weg
}

/// Liest Werkzeuge aus einer Datei. Gespeichert wird dabei nichts: Die
/// Oberfläche zeigt erst, was dazukäme und was sich änderte.
#[tauri::command]
pub(crate) async fn kampagne_werkzeuge_einlesen(app: AppHandle, id: String) -> Result<Option<Werkzeugdatei>, Fehler> {
    nebenher(app, move |app, z| {
        let daten = als_spielleitung(z)?;
        let Some(pfad) = app.dialog().file().set_title("Werkzeuge für diese Kampagne auswählen").add_filter("Werkzeugdatei", &["json"]).blocking_pick_file().and_then(|w| w.into_path().ok()) else { return Ok(None) };
        if std::fs::metadata(&pfad).is_ok_and(|m| m.len() > GROESSTE_VORLAGE) {
            return Err(kaputt("Die Datei ist zu groß (mehr als 40 MB)."));
        }
        let roh = ablage::lies_bytes(&pfad)?;
        let wert: serde_json::Value = serde_json::from_slice(&roh).map_err(|_| kaputt("Das ist keine Werkzeugdatei: Sie lässt sich nicht lesen."))?;
        let liste = wert.get("werkzeuge").cloned().unwrap_or(wert);
        let mut werkzeuge: Vec<kampagne::Werkzeug> = serde_json::from_value(liste).map_err(|_| kaputt("Das ist keine Werkzeugdatei: Darin steht keine Liste von Werkzeugen."))?;
        if werkzeuge.iter().any(|w| w.id.trim().is_empty()) || werkzeuge.iter().flat_map(|w| &w.zeilen).any(|x| x.id.trim().is_empty()) {
            return Err(kaputt("In der Datei fehlt bei einem Werkzeug oder Eintrag die Kennung (id)."));
        }
        let (o, k) = (Kampagnenordner::neu(&daten)?, kennung(&id)?);
        let ohne_bild = ohne_fremde_bilder(&mut werkzeuge, &|name| o.dateipfad(&k, name).is_some());
        Ok(Some(Werkzeugdatei { werkzeuge, ohne_bild }))
    })
    .await
}

/// Rechnet den Machtapparat durch (0.6.19). `bereich` ist das Wiki, dessen
/// Standardkalender gilt. Gespeichert wird nichts.
fn lage(zustand: &Zustand, bereich: &str, k: &Kampagne) -> Result<kaiserreich_kern::machtapparat::Lage, Fehler> {
    als_spielleitung(zustand)?;
    if bereich.is_empty() {
        return Ok(kaiserreich_kern::machtapparat::lage(k, None));
    }
    crate::wikibefehle::mit_bereich(zustand, bereich, |w, e, _| Ok(kaiserreich_kern::machtapparat::lage(k, w.kalender_von(None, Some(e)))))
}

/// Ein Datum um Tage verschoben, so geschrieben wie im Kalender (0.6.19).
fn verschiebe(zustand: &Zustand, bereich: &str, texte: &[String], tage: i64) -> Result<Vec<String>, Fehler> {
    als_spielleitung(zustand)?;
    crate::wikibefehle::mit_bereich(zustand, bereich, |w, e, _| {
        let kal = w.kalender_von(None, Some(e)).ok_or_else(|| Fehler::Kalender("In deinem Wiki gibt es noch keinen Kalender.".into()))?;
        texte.iter().map(|t| kaiserreich_kern::machtapparat::verschoben(kal, t, tage).map_err(Fehler::Kalender)).collect()
    })
}

#[tauri::command]
pub(crate) async fn kampagne_lage(app: AppHandle, bereich: String, kampagne: Kampagne) -> Result<kaiserreich_kern::machtapparat::Lage, Fehler> {
    nebenher(app, move |_, z| lage(z, &bereich, &kampagne)).await
}

/// Rechnet eine Reise durch, mit dem Standardkalender dieses Wikis (0.6.21).
/// Gespeichert wird nichts.
fn reise(zustand: &Zustand, bereich: &str, karte: &kaiserreich_kern::karte::Karte, wunsch: &kaiserreich_kern::reise::Reisewunsch) -> Result<kaiserreich_kern::reise::Reise, Fehler> {
    als_spielleitung(zustand)?;
    if bereich.is_empty() {
        return Ok(kaiserreich_kern::reise::reise(karte, wunsch, None));
    }
    crate::wikibefehle::mit_bereich(zustand, bereich, |w, e, _| Ok(kaiserreich_kern::reise::reise(karte, wunsch, w.kalender_von(None, Some(e)))))
}

#[tauri::command]
pub(crate) async fn kampagne_reise(app: AppHandle, bereich: String, karte: kaiserreich_kern::karte::Karte, wunsch: kaiserreich_kern::reise::Reisewunsch) -> Result<kaiserreich_kern::reise::Reise, Fehler> {
    nebenher(app, move |_, z| reise(z, &bereich, &karte, &wunsch)).await
}

/// Wohin es von einem Ort direkt geht (0.6.21).
#[tauri::command]
pub(crate) async fn kampagne_ziele(app: AppHandle, karte: kaiserreich_kern::karte::Karte, ort: String) -> Result<Vec<kaiserreich_kern::reise::Ziel>, Fehler> {
    nebenher(app, move |_, z| als_spielleitung(z).map(|_| kaiserreich_kern::reise::ziele(&karte, &ort))).await
}

/// Die Landkarte, wie der Spieler dieses Bogens sie bekommt (0.6.20), gebaut
/// von derselben Funktion wie das, was zu ihm geht. `None`, solange sie
/// verdeckt ist.
fn kartensicht(zustand: &Zustand, id: &str, bogen: &str) -> Result<Option<kaiserreich_kern::karte::Kartensicht>, Fehler> {
    let daten = als_spielleitung(zustand)?;
    let k = Kampagnenordner::neu(&daten)?.lies(&kennung(id)?)?;
    let besitzer = Kennung::parse(bogen).ok().and_then(|b| Bogenordner::neu(&daten).ok()?.lies(&b).ok()).map(|b| b.besitzer).unwrap_or_default();
    let sieht = crate::bogenbefehle::sicht_von(zustand, &besitzer);
    let artikel = |a: &str| if !a.is_empty() && sieht.as_ref().is_some_and(|s| s(a)) { a.to_string() } else { String::new() };
    Ok(k.karten.first().and_then(|x| kaiserreich_kern::karte::sicht(x, &artikel)))
}

#[tauri::command]
pub(crate) async fn kampagne_kartensicht(app: AppHandle, id: String, bogen: String) -> Result<Option<kaiserreich_kern::karte::Kartensicht>, Fehler> {
    nebenher(app, move |_, z| kartensicht(z, &id, &bogen)).await
}

#[tauri::command]
pub(crate) async fn kampagne_tage_verschieben(app: AppHandle, bereich: String, texte: Vec<String>, tage: i64) -> Result<Vec<String>, Fehler> {
    nebenher(app, move |_, z| verschiebe(z, &bereich, &texte, tage)).await
}

/// Wen geänderte eigene Regeln treffen. Gespeichert wird nichts.
#[tauri::command]
pub(crate) async fn kampagne_regeln_pruefen(app: AppHandle, id: String, regeln: Vec<kaiserreich_kern::regelwerk::Eintrag>) -> Result<kampagne::Regelvorschau, Fehler> {
    nebenher(app, move |_, z| regelvorschau(z, &id, &regeln)).await
}

#[tauri::command]
pub(crate) async fn kampagne_anlegen(app: AppHandle, name: String) -> Result<Kampagne, Fehler> {
    aendernd(app, move |_, z| schreibend(z, |o, _, s| o.speichere(None, &Kampagne::neu(name.trim()), s))).await
}

#[tauri::command]
pub(crate) async fn kampagne_speichern(app: AppHandle, gelesen: Kampagne, neu: Kampagne) -> Result<Kampagne, Fehler> {
    aendernd(app, move |_, z| {
        schreibend(z, |o, _, s| {
            if gelesen.id != neu.id {
                return Err(kaputt("Das sind zwei verschiedene Kampagnen."));
            }
            // Im Papierkorb: Ein Fenster, das sie noch zeigt, legt sie nicht neu an.
            o.lies(&neu.id)?;
            let stuecke = |k: &Kampagne| k.ablage.iter().filter(|a| kaiserreich_kern::dateiordner::ist_frei(k, a)).map(|a| kampagne::stuecke(a.groesse)).sum::<usize>();
            if stuecke(&neu) > stuecke(&gelesen) && stuecke(&neu) > kampagne::STUECKE_FREI {
                return Err(kaputt("So viele Dateien nimmt der Server für einen Spieler nicht an. Zieh erst andere zurück oder gib kleinere frei."));
            }
            o.speichere(Some(&gelesen), &neu, s)
        })
    })
    .await
}

#[tauri::command]
pub(crate) async fn kampagne_wegwerfen(app: AppHandle, id: String) -> Result<String, Fehler> {
    aendernd(app, move |_, z| {
        let id = kennung(&id)?;
        schreibend(z, |o, _, _| o.wirf_weg(&id))
    })
    .await
}

/// Setzt einen Charakter auf einen Platz oder macht ihn frei.
#[tauri::command]
pub(crate) async fn kampagne_platz_setzen(app: AppHandle, id: String, platz: String, bogen: Option<String>, wechsel: bool) -> Result<(), Fehler> {
    aendernd(app, move |app, z| {
        let id = kennung(&id)?;
        let bogen = bogen.map(|b| Kennung::parse(&b).map_err(|_| kaputt("Diesen Charakter gibt es nicht."))).transpose()?;
        schreibend(z, |_, d, s| d.setze_platz(&id, &platz, bogen.as_ref(), wechsel, &sicht_aller(z, d)?, s))?;
        crate::bogenbefehle::melde_neu(app);
        Ok(())
    })
    .await
}

/// Was sich an einem Charakter ändert, wenn er in diese Kampagne kommt (0.6.26).
#[tauri::command]
pub(crate) async fn kampagne_wechselvorschau(app: AppHandle, id: String, bogen: String) -> Result<geschichte::Wechselvorschau, Fehler> {
    nebenher(app, move |_, z| {
        let b = Kennung::parse(&bogen).map_err(|_| kaputt("Diesen Charakter gibt es nicht."))?;
        geschichte::wechselvorschau(&als_spielleitung(z)?, &kennung(&id)?, &b)
    })
    .await
}

/// Was vor dem Abschluss noch offen ist (0.6.26).
#[tauri::command]
pub(crate) async fn kampagne_abschlussvorschau(app: AppHandle, id: String) -> Result<geschichte::Abschlussvorschau, Fehler> {
    nebenher(app, move |_, z| geschichte::abschlussvorschau(&als_spielleitung(z)?, &kennung(&id)?)).await
}

/// Friert alle Bögen ein und schließt die Kampagne ab. Ein zweites Mal ändert nichts.
#[tauri::command]
pub(crate) async fn kampagne_abschliessen(app: AppHandle, id: String, friedhof: bool) -> Result<Kampagne, Fehler> {
    aendernd(app, move |_, z| {
        let id = kennung(&id)?;
        schreibend(z, |_, d, s| geschichte::schliesse_ab(d, &id, friedhof, &sicht_aller(z, d)?, s))
    })
    .await
}

#[tauri::command]
pub(crate) async fn kampagne_wieder_oeffnen(app: AppHandle, id: String) -> Result<Kampagne, Fehler> {
    aendernd(app, move |_, z| {
        let id = kennung(&id)?;
        schreibend(z, |_, d, s| geschichte::oeffne_wieder(d, &id, s))
    })
    .await
}

/// Die Grundregeln, darüber die eigenen dieser Kampagne.
fn beuteregeln(daten: &kaiserreich_kern::datenordner::Datenordner, id: &Kennung) -> Result<kaiserreich_kern::regelwerk::Regelwerk, Fehler> {
    Ok(Regelordner::neu(daten)?.lies()?.mit_schicht(&Kampagnenordner::neu(daten)?.lies(id)?.regeln))
}

pub(crate) fn verteile_beute(zustand: &Zustand, id: &str, verteilung: &kampagne::Verteilung) -> Result<Kampagne, Fehler> {
    let id = kennung(id)?;
    schreibend(zustand, |_, d, s| kaiserreich_kern::beute::verteile(d, &beuteregeln(d, &id)?, &id, verteilung, s))
}

/// Verteilt Beute (0.6.23). Ein zweites Mal ändert nichts.
#[tauri::command]
pub(crate) async fn beute_verteilen(app: AppHandle, id: String, verteilung: kampagne::Verteilung) -> Result<Kampagne, Fehler> {
    aendernd(app, move |app, z| {
        // Auch nach einem Fehler hat mancher seinen Teil schon.
        let aus = verteile_beute(z, &id, &verteilung);
        crate::bogenbefehle::melde_neu(app);
        aus
    })
    .await
}

#[tauri::command]
pub(crate) async fn beute_zuruecknehmen(app: AppHandle, id: String, verteilung: String) -> Result<Kampagne, Fehler> {
    aendernd(app, move |app, z| {
        let id = kennung(&id)?;
        let aus = schreibend(z, |_, d, s| kaiserreich_kern::beute::nimm_zurueck(d, &beuteregeln(d, &id)?, &id, &verteilung, s));
        crate::bogenbefehle::melde_neu(app);
        aus
    })
    .await
}

/// Was sich seit dem Verteilen getan hat, als Sätze.
#[tauri::command]
pub(crate) async fn beute_pruefen(app: AppHandle, id: String, verteilung: String) -> Result<Vec<String>, Fehler> {
    nebenher(app, move |_, z| {
        let (daten, id) = (als_spielleitung(z)?, kennung(&id)?);
        kaiserreich_kern::beute::pruefe(&daten, &beuteregeln(&daten, &id)?, &id, &verteilung)
    })
    .await
}

#[tauri::command]
pub(crate) async fn kampagne_datei_waehlen(app: AppHandle, id: String, art: String) -> Result<Option<String>, Fehler> {
    nebenher(app, move |app, z| waehle_datei(app, z, &id, &art)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(b: u32, h: u32, farbe: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
        let bild = image::RgbImage::from_fn(b, h, |x, y| image::Rgb(farbe(x, y)));
        let mut aus = std::io::Cursor::new(Vec::new());
        bild.write_to(&mut aus, image::ImageFormat::Png).unwrap();
        aus.into_inner()
    }

    #[test]
    fn ein_rahmen_wird_innen_und_aussen_frei_und_ein_banner_dreimal_so_breit() {
        let rahmen = png(200, 200, |x, y| if (10..190).contains(&x) && (10..190).contains(&y) && !((40..160).contains(&x) && (40..160).contains(&y)) { [60, 30, 10] } else { [255; 3] });
        let r = image::load_from_memory(&forme(&rahmen, "rahmen").unwrap()).unwrap().to_rgba8();
        assert_eq!((r.get_pixel(100, 100).0[3], r.get_pixel(2, 2).0[3], r.get_pixel(20, 100).0[3]), (0, 0, 255));
        // Ein Zeichen behält Weiß, das eingeschlossen ist.
        let z = image::load_from_memory(&forme(&rahmen, "wappen").unwrap()).unwrap().to_rgba8();
        assert_eq!((z.get_pixel(100, 100).0[3], z.get_pixel(2, 2).0[3]), (255, 0));
        let b = image::load_from_memory(&forme(&png(600, 400, |_, _| [9; 3]), "banner").unwrap()).unwrap();
        assert_eq!((b.width(), b.height()), (600, 200));
        assert!(forme(b"kein Bild", "bild").is_err());
    }

    /// 0.6.20: Eine Landkarte bleibt groß, aber klein genug für den Weg zum
    /// Spieler. Ein freigestelltes Wappen behält sein Weiß.
    #[test]
    fn eine_landkarte_passt_auf_den_weg_und_ein_freigestelltes_wappen_bleibt() {
        let mut n = 1u32;
        let rauschen = image::RgbImage::from_fn(2400, 1600, |_, _| {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            image::Rgb([(n >> 24) as u8, (n >> 16) as u8, (n >> 8) as u8])
        });
        let mut roh = std::io::Cursor::new(Vec::new());
        rauschen.write_to(&mut roh, image::ImageFormat::Bmp).unwrap();
        let karte = forme(&roh.into_inner(), "landkarte").unwrap();
        assert!(karte.starts_with(&[0xFF, 0xD8, 0xFF]) && karte.len() <= kampagne::GROESSTES_BILD, "{}", karte.len());
        let ruhig = image::load_from_memory(&forme(&png(3000, 2000, |x, _| [(x / 20) as u8; 3]), "landkarte").unwrap()).unwrap();
        assert_eq!((ruhig.width(), ruhig.height()), (3000, 2000));
        let frei = image::RgbaImage::from_fn(300, 300, |x, _| image::Rgba([255, 255, 255, if x < 20 { 0 } else { 255 }]));
        let mut aus = std::io::Cursor::new(Vec::new());
        frei.write_to(&mut aus, image::ImageFormat::Png).unwrap();
        let w = image::load_from_memory(&forme(&aus.into_inner(), "kartenwappen").unwrap()).unwrap().to_rgba8();
        assert_eq!((w.get_pixel(5, 5).0[3], w.get_pixel(200, 200).0[3]), (0, 255));
    }

    /// 0.6.12: Bilder, die eine Werkzeugdatei nennt und die es in der Kampagne
    /// nicht gibt, bleiben weg. Was es gibt, bleibt.
    #[test]
    fn eingelesene_werkzeuge_verlieren_fremde_bilder() {
        use kaiserreich_kern::kampagne::{Kartenbild, Werkzeug, Werkzeugzeile};
        let mut w = vec![Werkzeug {
            id: "himmel".into(),
            bild: "bild-da.webp".into(),
            bilder: vec![Kartenbild { id: "n".into(), art: "nebel".into(), bild: "bild-fremd.webp".into(), ..Default::default() }, Kartenbild { id: "b".into(), art: "berge".into(), bild: "bild-da.webp".into(), ..Default::default() }],
            zeilen: vec![Werkzeugzeile { id: "a".into(), bild: "bild-fremd.png".into(), ..Default::default() }, Werkzeugzeile { id: "b".into(), ..Default::default() }],
            ..Default::default()
        }];
        assert_eq!(ohne_fremde_bilder(&mut w, &|name| name == "bild-da.webp"), 2);
        assert_eq!((w[0].bild.as_str(), w[0].bilder.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), w[0].zeilen[0].bild.as_str()), ("bild-da.webp", vec!["b"], ""));
    }
}
