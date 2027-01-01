//! Bilder besonderer Gräber (0.6.17): der Stein, freigestellt von einem
//! einfarbigen Magenta oder mit eigener Durchsicht, und die Szene dahinter.
//!
//! Zu Spielern reisen nur JPEG-Dateien, und die kennen keine Durchsicht. Der
//! Stein steht darum zweimal im selben Bild: oben seine Farben, darunter seine
//! Deckung in Grau. Die Oberfläche setzt beides wieder zusammen.

use image::{DynamicImage, Rgb, RgbImage, Rgba, RgbaImage, imageops};
use kaiserreich_kern::Fehler;
use kaiserreich_kern::kampagne::STUECK;
use kaiserreich_kern::spielerwelt::Oeffnung;

const STEINHOEHE: u32 = 1100;
/// Größer als 200 Punkte steht ein Rahmen nirgends, auch auf scharfen Bildschirmen reicht das.
const RAHMENHOEHE: u32 = 640;

/// Wie viel Magenta in einer Farbe steckt.
fn magenta(p: &Rgba<u8>) -> i32 {
    i32::from(p.0[0].min(p.0[2])) - i32::from(p.0[1])
}

/// Nimmt den magentafarbenen Grund weg. Nur an seinem Rand wird gerechnet:
/// Ein rötlicher Schimmer mitten im Stein bleibt, wie er ist.
fn stelle_frei(bild: &mut RgbaImage) {
    let (b, h) = bild.dimensions();
    let ecken = [(0, 0), (b - 1, 0), (0, h - 1), (b - 1, h - 1)];
    if ecken.iter().filter(|(x, y)| magenta(bild.get_pixel(*x, *y)) > 150).count() < 2 {
        return;
    }
    const RAND: u32 = 3;
    let grund: Vec<bool> = bild.pixels().map(|p| magenta(p) > 150).collect();
    let mut nah = grund.clone();
    for (i, _) in grund.iter().enumerate().filter(|(_, g)| **g) {
        let (x, y) = (i as u32 % b, i as u32 / b);
        for ny in y.saturating_sub(RAND)..(y + RAND + 1).min(h) {
            for nx in x.saturating_sub(RAND)..(x + RAND + 1).min(b) {
                nah[(ny * b + nx) as usize] = true;
            }
        }
    }
    for (i, p) in bild.pixels_mut().enumerate().filter(|(i, _)| nah[*i]) {
        let m = magenta(p);
        if grund[i] && m > 210 {
            *p = Rgba([0, 0, 0, 0]);
        } else if m > 6 {
            let deckung = (1.0 - (m - 6) as f32 / 205.0).clamp(0.0, 1.0);
            if deckung < 0.06 {
                *p = Rgba([0, 0, 0, 0]);
                continue;
            }
            for (f, grund) in p.0[..3].iter_mut().zip([255.0, 0.0, 255.0]) {
                *f = ((f32::from(*f) - (1.0 - deckung) * grund) / deckung).clamp(0.0, 255.0) as u8;
            }
            // Was dann noch rosa schimmert, kommt vom Grund.
            let rest = magenta(p).max(0) as u8;
            (p.0[0], p.0[2]) = (p.0[0] - rest, p.0[2] - rest);
            p.0[3] = (deckung * 255.0) as u8;
        }
    }
}

fn als_jpeg(bild: &DynamicImage, guete: u8) -> Result<Vec<u8>, Fehler> {
    let mut aus = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut aus, guete).encode_image(&bild.to_rgb8()).map_err(|e| Fehler::Feedback(format!("Das Bild ließ sich nicht verkleinern ({e}).")))?;
    Ok(aus)
}

fn lies(roh: &[u8]) -> Result<DynamicImage, Fehler> {
    image::load_from_memory(roh).map_err(|_| Fehler::Feedback("Das ist kein Bild, das die App lesen kann (erlaubt: PNG, JPG, WEBP, GIF, BMP).".into()))
}

/// Der Stein mit seiner Deckung darunter.
pub(crate) fn stein(roh: &[u8]) -> Result<Vec<u8>, Fehler> {
    let mut bild = lies(roh)?.to_rgba8();
    stelle_frei(&mut bild);
    mit_deckung(bild, STEINHOEHE)
}

/// Ein Rahmen fürs Profilbild (0.6.27), ebenso mit seiner Deckung darunter,
/// und die Öffnung, in der das Bild sitzt.
pub(crate) fn rahmen(roh: &[u8]) -> Result<(Vec<u8>, Oeffnung), Fehler> {
    let mut bild = lies(roh)?.to_rgba8();
    stelle_frei(&mut bild);
    let o = oeffnung(&bild).ok_or_else(|| Fehler::Feedback("Darin findet die App keine runde Öffnung. Innen und außen muss der Rahmen durchsichtig oder einfarbig magenta sein.".into()))?;
    Ok((mit_deckung(bild, RAHMENHOEHE)?, o))
}

/// Misst den Kreis in der Mitte. Was vom Rahmen hineinragt, etwa eine Spitze,
/// zählt nicht mit.
fn oeffnung(bild: &RgbaImage) -> Option<Oeffnung> {
    let (b, h) = (f64::from(bild.width()), f64::from(bild.height()));
    let (mut x, mut y) = (b / 2.0, h / 2.0);
    let mut r = 0.0;
    for _ in 0..6 {
        // Von der Mitte in alle Richtungen bis zum Rahmen.
        let mut rand = vec![];
        for i in 0..720 {
            let w = f64::from(i) * std::f64::consts::PI / 360.0;
            let (dx, dy) = (w.cos(), w.sin());
            let mut weit = 0.0;
            loop {
                let (px, py) = (x + dx * weit, y + dy * weit);
                if px < 0.0 || py < 0.0 || px >= b || py >= h {
                    break;
                }
                if bild.get_pixel(px as u32, py as u32).0[3] >= 128 {
                    rand.push((px, py, weit));
                    break;
                }
                weit += 0.5;
            }
        }
        // Fast rundherum muss ein Ring stehen, und zwar mit Abstand.
        if rand.len() < 680 {
            return None;
        }
        let mut weiten: Vec<f64> = rand.iter().map(|p| p.2).collect();
        weiten.sort_by(f64::total_cmp);
        let mitte = weiten[weiten.len() / 2];
        if mitte < b * 0.1 {
            return None;
        }
        // Ein Kreis durch alles, was ungefähr auf dieser Weite liegt.
        let spanne = if r == 0.0 { 0.2 } else { 0.03 };
        let nah: Vec<(f64, f64)> = rand.iter().filter(|p| (p.2 - mitte).abs() < mitte * spanne).map(|p| (p.0 - x, p.1 - y)).collect();
        if nah.len() < 240 {
            return None;
        }
        let (dx, dy, neu) = kreis(&nah)?;
        (x, y, r) = (x + dx, y + dy, neu);
    }
    let t = |w: f64| (w / b * 1000.0).round().max(0.0) as u32;
    let o = Oeffnung { x: t(x), y: t(y), weite: t(r * 2.0) };
    (200..=1000).contains(&o.weite).then_some(o)
}

/// Mittelpunkt und Radius des Kreises, der am besten durch diese Punkte geht.
fn kreis(punkte: &[(f64, f64)]) -> Option<(f64, f64, f64)> {
    let n = punkte.len() as f64;
    let (mx, my) = (punkte.iter().map(|p| p.0).sum::<f64>() / n, punkte.iter().map(|p| p.1).sum::<f64>() / n);
    let (mut uu, mut vv, mut uv, mut u3, mut v3) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (px, py) in punkte {
        let (u, v) = (px - mx, py - my);
        uu += u * u;
        vv += v * v;
        uv += u * v;
        u3 += u * (u * u + v * v);
        v3 += v * (u * u + v * v);
    }
    let nenner = 2.0 * (uu * vv - uv * uv);
    if nenner.abs() < 1e-6 {
        return None;
    }
    let (u, v) = ((u3 * vv - v3 * uv) / nenner, (v3 * uu - u3 * uv) / nenner);
    Some((mx + u, my + v, (u * u + v * v + (uu + vv) / n).sqrt()))
}

fn mit_deckung(mut bild: RgbaImage, hoehe: u32) -> Result<Vec<u8>, Fehler> {
    if bild.height() > hoehe {
        let breite = (bild.width() * hoehe / bild.height()).max(1);
        // Durchsichtiges ist schwarz. Verkleinert würde daraus ein dunkler Saum,
        // wenn die Farben nicht mit ihrer Deckung zählten.
        for p in bild.pixels_mut() {
            let a = f32::from(p.0[3]) / 255.0;
            p.0[..3].iter_mut().for_each(|f| *f = (f32::from(*f) * a) as u8);
        }
        bild = imageops::resize(&bild, breite, hoehe, imageops::FilterType::Triangle);
        for p in bild.pixels_mut().filter(|p| p.0[3] > 0) {
            let a = f32::from(p.0[3]) / 255.0;
            p.0[..3].iter_mut().for_each(|f| *f = (f32::from(*f) / a).min(255.0) as u8);
        }
    }
    let (b, h) = bild.dimensions();
    let mut doppelt = RgbImage::new(b, h * 2);
    for (x, y, p) in bild.enumerate_pixels() {
        doppelt.put_pixel(x, y, Rgb([p.0[0], p.0[1], p.0[2]]));
        doppelt.put_pixel(x, y + h, Rgb([p.0[3]; 3]));
    }
    passend(&DynamicImage::ImageRgb8(doppelt), &[88, 75, 60])
}

/// Die Szene, so groß, dass sie einen ganzen Bildschirm füllt.
pub(crate) fn szene(roh: &[u8]) -> Result<Vec<u8>, Fehler> {
    let bild = lies(roh)?;
    let auf = |kante: u32| if bild.width().max(bild.height()) > kante { bild.resize(kante, kante, imageops::FilterType::Triangle) } else { bild.clone() };
    passend(&auf(2560), &[85, 75]).or_else(|_| passend(&auf(1920), &[80, 65]))
}

fn passend(bild: &DynamicImage, gueten: &[u8]) -> Result<Vec<u8>, Fehler> {
    for g in gueten {
        let b = als_jpeg(bild, *g)?;
        if b.len() <= STUECK {
            return Ok(b);
        }
    }
    Err(Fehler::Feedback("Dieses Bild ist auch verkleinert zu groß zum Verschicken.".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(b: &RgbaImage) -> Vec<u8> {
        let mut aus = std::io::Cursor::new(vec![]);
        b.write_to(&mut aus, image::ImageFormat::Png).unwrap();
        aus.into_inner()
    }

    #[test]
    fn ein_stein_verliert_sein_magenta_und_behaelt_seinen_schimmer() {
        // Ein grauer Block mit rötlichem Fleck in der Mitte, ringsum Magenta.
        let bild = RgbaImage::from_fn(200, 300, |x, y| match (x, y) {
            (90..110, 140..160) => Rgba([150, 90, 140, 255]),
            (40..160, 50..290) => Rgba([120, 122, 118, 255]),
            (39, 50..290) => Rgba([187, 61, 186, 255]),
            _ => Rgba([255, 0, 255, 255]),
        });
        let j = stein(&png(&bild)).unwrap();
        assert!(j.starts_with(&[0xFF, 0xD8, 0xFF]));
        let d = image::load_from_memory(&j).unwrap().to_rgb8();
        assert_eq!(d.dimensions(), (200, 600));
        let deckung = |x: u32, y: u32| d.get_pixel(x, y + 300).0[0];
        assert!(deckung(5, 5) < 10 && deckung(100, 150) > 245 && deckung(60, 200) > 245);
        assert!((70..190).contains(&deckung(39, 200)), "{}", deckung(39, 200));
        let mitte = d.get_pixel(100, 150).0;
        assert!(mitte[0] > 130 && mitte[1] < 110, "{mitte:?}");
        for y in 60..280 {
            let p = d.get_pixel(42, y).0;
            assert!(i32::from(p[0].min(p[2])) - i32::from(p[1]) < 25, "Saum bei {y}: {p:?}");
        }
    }

    #[test]
    fn eigene_durchsicht_bleibt_und_ohne_beides_ist_alles_zu_sehen() {
        let klar = RgbaImage::from_fn(60, 90, |x, _| if x < 30 { Rgba([0, 0, 0, 0]) } else { Rgba([90, 90, 90, 255]) });
        let d = image::load_from_memory(&stein(&png(&klar)).unwrap()).unwrap().to_rgb8();
        assert!(d.get_pixel(5, 130).0[0] < 10 && d.get_pixel(50, 130).0[0] > 245);
        let voll = RgbaImage::from_pixel(60, 90, Rgba([90, 90, 90, 255]));
        let d = image::load_from_memory(&stein(&png(&voll)).unwrap()).unwrap().to_rgb8();
        assert!(d.get_pixel(5, 130).0[0] > 245);
    }

    /// R2: Die Öffnung sitzt nicht immer in der Mitte, und Zierrat ragt hinein.
    #[test]
    fn ein_rahmen_wird_ausgemessen() {
        let ring = |x: u32, y: u32| {
            let d = ((f64::from(x) - 300.0).powi(2) + (f64::from(y) - 330.0).powi(2)).sqrt();
            let spitze = (290..310).contains(&x) && (100..190).contains(&y);
            if (200.0..240.0).contains(&d) || spitze { Rgba([40, 90, 50, 255]) } else { Rgba([255, 0, 255, 255]) }
        };
        let (j, o) = rahmen(&png(&RgbaImage::from_fn(600, 600, ring))).unwrap();
        assert!(o.x.abs_diff(500) <= 3 && o.y.abs_diff(550) <= 3 && o.weite.abs_diff(667) <= 6, "{o:?}");
        let d = image::load_from_memory(&j).unwrap().to_rgb8();
        assert_eq!(d.dimensions(), (600, 1200));
        assert!(d.get_pixel(300, 330 + 600).0[0] < 10, "innen durchsichtig");
        assert!(rahmen(&png(&RgbaImage::from_pixel(200, 200, Rgba([9, 9, 9, 255])))).is_err(), "ohne Öffnung");
        assert!(rahmen(&png(&RgbaImage::from_pixel(200, 200, Rgba([255, 0, 255, 255])))).is_err(), "ohne Ring");
    }

    #[test]
    fn eine_szene_passt_in_ein_stueck() {
        let laut = RgbaImage::from_fn(3000, 1700, |x, y| Rgba([(x * 7 + y * 13) as u8, (x * y / 7) as u8, (x ^ y) as u8, 255]));
        let j = szene(&png(&laut)).unwrap();
        assert!(j.len() <= STUECK);
        assert!(image::load_from_memory(&j).unwrap().width() >= 1920);
        assert!(szene(b"kein Bild").is_err());
    }
}
