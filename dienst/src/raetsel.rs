//! Die Ergebnisse von „Kaiserle“ (0.4.6).
//!
//! Jede App schickt ihr Spiel verschlossen her, auch ein angefangenes, damit
//! ein zweites Gerät weiterspielen kann. Der Dienst kann nichts davon lesen;
//! er weiß nur, für welchen Tag es ist und ob es beendet ist. Zwei Regeln
//! hält er selbst ein:
//!
//! - Das erste beendete Ergebnis eines Tages gilt und ändert sich nie mehr.
//! - Die Ergebnisse der anderen bekommt nur, wer selbst fertig ist.
//!
//! ```text
//! raetsel/<Fach>/<Tag>.json   je Konto ein verschlossenes Ergebnis (Hex)
//! ```
//!
//! Spieler mit Sitzung: `POST /spieler/raetsel`. Spielleitung: ebenso
//! `POST /admin/raetsel` und für den Jahresrückblick
//! `POST /admin/raetsel/jahr`.

use crate::server::{Anfrage, Antwort, Lage, jetzt};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncRead, BufReader};

pub const ORDNER: &str = "raetsel";
const SPIELLEITUNG: &str = "spielleitung";
/// So viele Tage darf ein Ergebnis zu spät kommen.
const NACHFRIST: i64 = 7;
/// So groß darf ein Ergebnis verschlossen sein (Hex).
const HOECHSTENS: usize = 16 * 1024;
/// So viele Rätsel fragt eine App höchstens auf einmal ab.
const HOECHSTENS_FRAGEN: usize = 100;
/// Mehr Fächer legt niemand an: zwei je Arbeitsbereich.
const HOECHSTENS_FAECHER: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Ergebnis {
    daten: String,
    #[serde(default)]
    fertig: bool,
}

type Tagesblatt = BTreeMap<String, Ergebnis>;

/// Eine Frage nach einem Rätsel, mit `neu` zugleich ein neuer Stand.
#[derive(Debug, Deserialize)]
struct Frage {
    fach: String,
    tag: String,
    #[serde(default)]
    neu: Option<Ergebnis>,
    /// Der Stand, den die App zuletzt vom Dienst hatte. Passt er nicht mehr,
    /// hat ein anderes Gerät weitergespielt, und der neue gilt nicht.
    #[serde(default)]
    davor: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Fragen {
    fragen: Vec<Frage>,
}

#[derive(Debug, Serialize, PartialEq)]
struct Auskunft {
    fach: String,
    tag: String,
    eigenes: Option<Ergebnis>,
    /// Fehlt, solange das eigene nicht beendet ist.
    andere: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Deserialize)]
struct Jahresfrage {
    faecher: Vec<String>,
    jahr: String,
}

// ---------- Tage ----------

/// Tage seit dem 1.1.1970, oder nichts, wenn `tag` kein Datum ist.
pub(crate) fn tageszahl(tag: &str) -> Option<i64> {
    let b = tag.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return None;
    }
    let (j, m, t): (i64, i64, i64) = (tag[..4].parse().ok()?, tag[5..7].parse().ok()?, tag[8..].parse().ok()?);
    let schalt = j % 4 == 0 && (j % 100 != 0 || j % 400 == 0);
    let laenge = [31, if schalt { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&m) || !(1..=laenge[m as usize - 1]).contains(&t) {
        return None;
    }
    // Das Jahr beginnt hier im März, dann liegt der Schalttag am Ende.
    let j = if m <= 2 { j - 1 } else { j };
    let aera = j.div_euclid(400);
    let im_zyklus = j.rem_euclid(400);
    let im_jahr = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + t - 1;
    Some(aera * 146_097 + im_zyklus * 365 + im_zyklus / 4 - im_zyklus / 100 + im_jahr - 719_468)
}

/// Der heutige Tag in Deutschland als Tageszahl; wie `raetsel::heute` im Kern.
fn heute(sek: u64) -> i64 {
    let sek = sek as i64;
    let tag = sek.div_euclid(86_400);
    // Das Jahr aus der Tageszahl, ohne Kalenderbibliothek.
    let mut jahr = 1970 + tag / 366;
    while tageszahl(&format!("{:04}-01-01", jahr + 1)).is_some_and(|n| n <= tag) {
        jahr += 1;
    }
    let umstellung = |monat: u8| {
        let letzter = tageszahl(&format!("{jahr:04}-{monat:02}-31")).unwrap_or(0);
        // Der 1.1.1970 war ein Donnerstag.
        (letzter - (letzter + 4).rem_euclid(7)) * 86_400 + 3_600
    };
    let sommer = sek >= umstellung(3) && sek < umstellung(10);
    (sek + if sommer { 7_200 } else { 3_600 }).div_euclid(86_400)
}

// ---------- Ablage ----------

fn ist_fach(f: &str) -> bool {
    (1..=80).contains(&f.len()) && !f.starts_with('-') && f.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase() || b == b'-')
}

fn blattpfad(daten: &Path, fach: &str, tag: &str) -> PathBuf {
    daten.join(ORDNER).join(fach).join(format!("{tag}.json"))
}

/// Fehlt das Blatt, ist es leer. Ein unlesbares wird nie überschrieben.
fn lies(pfad: &Path) -> Result<Tagesblatt, String> {
    match std::fs::read(pfad) {
        Ok(b) => serde_json::from_slice(&b).map_err(|f| f.to_string()),
        Err(f) if f.kind() == std::io::ErrorKind::NotFound => Ok(Tagesblatt::new()),
        Err(f) => Err(f.to_string()),
    }
}

fn beantworte(daten: &Path, konto: &str, f: Frage, heute: i64) -> Result<Auskunft, Antwort> {
    let nein = |t: &str| Antwort::fehler(400, t);
    let tag = tageszahl(&f.tag).ok_or_else(|| nein("Unbekannter Tag."))?;
    if !ist_fach(&f.fach) {
        return Err(nein("Unbekanntes Rätsel."));
    }
    let kaputt = |g: String| Antwort::fehler(500, &format!("Die Ergebnisse sind nicht erreichbar: {g}"));
    let pfad = blattpfad(daten, &f.fach, &f.tag);
    let mut blatt = lies(&pfad).map_err(kaputt)?;
    if let Some(neu) = f.neu {
        if neu.daten.is_empty() || neu.daten.len() > HOECHSTENS || !neu.daten.len().is_multiple_of(2) || !neu.daten.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(nein("Das Ergebnis ist unlesbar."));
        }
        let alt = blatt.get(konto);
        let passt = alt.map(|a| &a.daten) == f.davor.as_ref() && !alt.is_some_and(|a| a.fertig);
        if passt && (heute - NACHFRIST..=heute).contains(&tag) {
            let ordner = daten.join(ORDNER);
            if !ordner.join(&f.fach).is_dir() && std::fs::read_dir(&ordner).is_ok_and(|d| d.count() >= HOECHSTENS_FAECHER) {
                return Err(nein("Zu viele Rätsel."));
            }
            blatt.insert(konto.to_string(), neu);
            let bytes = serde_json::to_vec(&blatt).map_err(|g| kaputt(g.to_string()))?;
            crate::spielerarchiv::schreibe_atomar(&pfad, &bytes).map_err(|g| kaputt(g.to_string()))?;
        }
    }
    let eigenes = blatt.remove(konto);
    let andere = eigenes.as_ref().is_some_and(|e| e.fertig).then(|| blatt.into_iter().filter(|(_, e)| e.fertig).map(|(k, e)| (k, e.daten)).collect());
    Ok(Auskunft { fach: f.fach, tag: f.tag, eigenes, andere })
}

/// Alle beendeten Ergebnisse eines Jahres, je Fach und Tag. Was heute noch
/// läuft, bleibt draußen: Auch die Spielleitung spielt mit.
fn jahr(daten: &Path, f: &Jahresfrage, heute: i64) -> BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>> {
    let mut aus = BTreeMap::new();
    for fach in f.faecher.iter().filter(|f| ist_fach(f)) {
        let mut tage = BTreeMap::new();
        for d in std::fs::read_dir(daten.join(ORDNER).join(fach)).into_iter().flatten().flatten() {
            let name = d.file_name().to_string_lossy().into_owned();
            let Some(tag) = name.strip_suffix(".json").filter(|t| t.starts_with(&f.jahr) && tageszahl(t).is_some_and(|n| n < heute)) else { continue };
            let fertig: BTreeMap<_, _> = lies(&d.path()).unwrap_or_default().into_iter().filter(|(_, e)| e.fertig).map(|(k, e)| (k, e.daten)).collect();
            tage.insert(tag.to_string(), fertig);
        }
        aus.insert(fach.clone(), tage);
    }
    aus
}

// ---------- Gelöschte Konten ----------

fn blaetter(daten: &Path) -> impl Iterator<Item = PathBuf> {
    let faecher = std::fs::read_dir(daten.join(ORDNER)).into_iter().flatten().flatten();
    faecher.flat_map(|f| std::fs::read_dir(f.path()).into_iter().flatten().flatten()).map(|d| d.path()).filter(|p| p.extension().is_some_and(|e| e == "json"))
}

/// Konten, von denen Ergebnisse daliegen.
pub(crate) fn konten(daten: &Path) -> std::collections::BTreeSet<String> {
    blaetter(daten).flat_map(|p| lies(&p).unwrap_or_default().into_keys()).collect()
}

/// Entfernt alle Ergebnisse eines Kontos.
pub(crate) fn entferne(daten: &Path, konto: &str) -> std::io::Result<()> {
    for p in blaetter(daten) {
        let mut blatt = lies(&p).unwrap_or_default();
        if blatt.remove(konto).is_some() {
            crate::spielerarchiv::schreibe_atomar(&p, &serde_json::to_vec(&blatt).map_err(std::io::Error::other)?)?;
        }
    }
    Ok(())
}

// ---------- Wege ----------

async fn eingabe<T: for<'a> Deserialize<'a>>(anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin + Send>) -> Result<T, Antwort> {
    let b = crate::spielerarchiv::koerper(anfrage, leser, 2 * 1024 * 1024).await?;
    serde_json::from_slice(&b).map_err(|f| Antwort::fehler(400, &format!("Unlesbar: {f}")))
}

async fn fragen(lage: &Lage, konto: &str, anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin + Send>) -> Antwort {
    let f: Fragen = match eingabe(anfrage, leser).await {
        Ok(f) => f,
        Err(a) => return a,
    };
    if f.fragen.len() > HOECHSTENS_FRAGEN {
        return Antwort::fehler(400, "Zu viele Rätsel auf einmal.");
    }
    let heute = heute(jetzt());
    let _s = lage.raetsel.lock().unwrap_or_else(|e| e.into_inner());
    match f.fragen.into_iter().map(|f| beantworte(&lage.einstellungen.daten, konto, f, heute)).collect::<Result<Vec<_>, _>>() {
        Ok(v) => Antwort::json(200, &serde_json::json!({ "raetsel": v })),
        Err(a) => a,
    }
}

/// Der Weg eines angemeldeten Spielers. `konto` steht durch die Sitzung fest.
pub(crate) async fn spieler(lage: &Lage, konto: &str, anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin + Send>) -> Antwort {
    if anfrage.methode != "POST" || !crate::zaehler::ist_kontoname(konto) {
        return Antwort::fehler(404, "Gibt es nicht.");
    }
    fragen(lage, konto, anfrage, leser).await
}

pub(crate) async fn admin(lage: &Lage, anfrage: &Anfrage, leser: &mut BufReader<impl AsyncRead + Unpin + Send>) -> Antwort {
    match (anfrage.methode.as_str(), anfrage.pfad.as_str()) {
        ("POST", "/admin/raetsel") => fragen(lage, SPIELLEITUNG, anfrage, leser).await,
        ("POST", "/admin/raetsel/jahr") => {
            let f: Jahresfrage = match eingabe(anfrage, leser).await {
                Ok(f) => f,
                Err(a) => return a,
            };
            let _s = lage.raetsel.lock().unwrap_or_else(|e| e.into_inner());
            Antwort::json(200, &serde_json::json!({ "faecher": jahr(&lage.einstellungen.daten, &f, heute(jetzt())) }))
        }
        _ => Antwort::fehler(404, "Gibt es nicht."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frage(tag: &str, neu: Option<(&str, bool)>, davor: Option<&str>) -> Frage {
        Frage { fach: "welt1-ort".into(), tag: tag.into(), neu: neu.map(|(d, fertig)| Ergebnis { daten: d.into(), fertig }), davor: davor.map(str::to_string) }
    }

    #[test]
    fn der_tag_ist_der_deutsche() {
        let n = |t: &str| tageszahl(t).unwrap();
        assert_eq!((n("1970-01-01"), n("2000-03-01"), n("2026-12-22")), (0, 11_017, 20_809));
        for kaputt in ["2026-02-29", "2026-13-01", "2026-1-01", "../../etc", "2026-04-31", "äääää"] {
            assert!(tageszahl(kaputt).is_none(), "{kaputt}");
        }
        // Mitternacht im Winter und im Sommer, und beide Umstellungen 2026.
        let sek = |t: &str, s: i64| (n(t) * 86_400 + s) as u64;
        assert_eq!((heute(sek("2026-12-22", 82_799)), heute(sek("2026-12-22", 82_800))), (n("2026-12-22"), n("2026-12-23")));
        assert_eq!((heute(sek("2026-07-01", 79_199)), heute(sek("2026-07-01", 79_200))), (n("2026-07-01"), n("2026-07-02")));
        assert_eq!((heute(sek("2026-03-28", 82_800)), heute(sek("2026-03-29", 79_200))), (n("2026-03-29"), n("2026-03-30")));
        assert_eq!((heute(sek("2026-10-24", 79_200)), heute(sek("2026-10-25", 82_799))), (n("2026-10-25"), n("2026-10-25")));
        assert_eq!(heute(sek("2026-12-31", 82_800)), n("2027-01-01"));
    }

    #[test]
    fn das_erste_ergebnis_gilt_und_andere_sieht_nur_wer_fertig_ist() {
        let tmp = tempfile::tempdir().unwrap();
        let (d, h, tag) = (tmp.path(), tageszahl("2026-12-22").unwrap(), "2026-12-22");
        let b = |k: &str, f: Frage| beantworte(d, k, f, h).ok().expect("angenommen");
        assert_eq!(b("bena", frage(tag, Some(("aa", true)), None)).andere, Some(BTreeMap::new()));

        // Cora fängt an: Solange sie nicht fertig ist, erfährt sie nichts, auch nicht, dass Bena fertig ist.
        let a = b("cora", frage(tag, Some(("01", false)), None));
        assert_eq!((a.eigenes.unwrap().daten.as_str(), a.andere), ("01", None));
        assert_eq!(b("dora", frage(tag, None, None)).andere, None);
        // Bena sieht auch nicht, dass Cora angefangen hat.
        assert_eq!(b("bena", frage(tag, None, None)).andere, Some(BTreeMap::new()));

        // Ein zweites Gerät mit altem Stand überschreibt nichts.
        assert_eq!(b("cora", frage(tag, Some(("02", false)), None)).eigenes.unwrap().daten, "01");
        assert_eq!(b("cora", frage(tag, Some(("0102", true)), Some("01"))).andere, Some(BTreeMap::from([("bena".into(), "aa".into())])));
        // Beendet bleibt beendet.
        assert_eq!(b("cora", frage(tag, Some(("ff", true)), Some("0102"))).eigenes.unwrap().daten, "0102");

        // Künftiges und zu Spätes zählt nicht, eine Woche später noch schon.
        for (t, gilt) in [("2026-12-23", false), ("2026-12-14", false), ("2026-12-15", true)] {
            assert_eq!(b("bena", frage(t, Some(("bb", true)), None)).eigenes.is_some(), gilt, "{t}");
        }
        for f in [Frage { fach: "../x".into(), ..frage(tag, None, None) }, frage("gestern", None, None), frage(tag, Some(("kein hex", true)), None)] {
            assert!(beantworte(d, "bena", f, h).is_err());
        }

        // Der Jahresrückblick kennt nur Beendetes und nichts von heute.
        let j = |jahr_: &str| jahr(d, &Jahresfrage { faecher: vec!["welt1-ort".into(), "..".into()], jahr: jahr_.into() }, h);
        assert_eq!(j("2026")["welt1-ort"].keys().collect::<Vec<_>>(), ["2026-12-15"]);
        assert!(j("2025")["welt1-ort"].is_empty());

        assert_eq!(konten(d).into_iter().collect::<Vec<_>>(), ["bena", "cora"]);
        entferne(d, "bena").unwrap();
        assert_eq!(konten(d).into_iter().collect::<Vec<_>>(), ["cora"]);
    }

    #[test]
    fn ein_beschaedigtes_blatt_wird_nicht_ueberschrieben() {
        let tmp = tempfile::tempdir().unwrap();
        let p = blattpfad(tmp.path(), "welt1-ort", "2026-12-22");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "{kaputt").unwrap();
        assert!(beantworte(tmp.path(), "bena", frage("2026-12-22", Some(("aa", true)), None), tageszahl("2026-12-22").unwrap()).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), b"{kaputt");
    }
}
