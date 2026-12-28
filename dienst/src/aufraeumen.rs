//! Räumt weg, was von gelöschten Konten übrig ist (0.4.3): das Fach in der
//! Cloud, den Zählerstand und die Rätselergebnisse, 30 Tage nachdem der Dienst das Konto zum ersten
//! Mal als gelöscht gesehen hat (Linus, 22.12.2026). Kommt das Konto vorher
//! zurück, beginnt die Frist beim nächsten Löschen neu.
//!
//! `geloeschte.json` im Datenordner merkt sich je Konto den Beginn der Frist.
//! Was von keinem Konto stammt, etwa der Stand der Spielleitung, bleibt.

use crate::{boegen, cloud};
use crate::raetsel;
use crate::server::Lage;
use crate::zaehler;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::Ordering;

const MERKZETTEL: &str = "geloeschte.json";
pub const FRIST: u64 = 30 * 24 * 60 * 60;
/// So oft sieht der Dienst nach.
pub const ABSTAND: std::time::Duration = std::time::Duration::from_secs(6 * 60 * 60);

/// Konten, von denen noch etwas daliegt.
fn mit_daten(daten: &Path) -> BTreeSet<String> {
    let namen = |ordner: &str| -> Vec<(String, bool)> {
        std::fs::read_dir(daten.join(ordner))
            .map(|l| {
                l.flatten()
                    .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path().is_dir()))
                    .collect()
            })
            .unwrap_or_default()
    };
    let faecher = namen(cloud::ORDNER).into_iter().filter(|(_, o)| *o).map(|(n, _)| n);
    let boegen = namen(boegen::ORDNER).into_iter().filter(|(_, o)| *o).map(|(n, _)| n);
    let staende = namen(zaehler::ORDNER)
        .into_iter()
        .filter(|(_, o)| !*o)
        .filter_map(|(n, _)| n.strip_suffix(".txt").map(str::to_string));
    // `zaehler::ist_kontoname` nimmt den Stand der Spielleitung aus.
    faecher.chain(boegen).chain(staende).chain(raetsel::konten(daten)).chain(crate::blogs::konten(daten)).filter(|k| zaehler::ist_kontoname(k)).collect()
}

/// Räumt auf und liefert die Konten, deren Daten entfernt sind. `aktiv` sind
/// alle Konten, die nicht gelöscht sind; ihre Daten bleiben immer.
pub fn raeume(daten: &Path, aktiv: &BTreeSet<String>, jetzt: u64) -> std::io::Result<Vec<String>> {
    let zettel = daten.join(MERKZETTEL);
    let alt: BTreeMap<String, u64> = std::fs::read(&zettel)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let mut neu = BTreeMap::new();
    let mut weg = Vec::new();
    for konto in mit_daten(daten).into_iter().filter(|k| !aktiv.contains(k)) {
        // Eine Uhr, die zurückgestellt wurde, verkürzt keine Frist.
        let seit = alt.get(&konto).copied().filter(|s| *s <= jetzt).unwrap_or(jetzt);
        if jetzt - seit < FRIST {
            neu.insert(konto, seit);
            continue;
        }
        let fach = daten.join(cloud::ORDNER).join(&konto);
        let bogen = daten.join(boegen::ORDNER).join(&konto);
        let stand = daten.join(zaehler::ORDNER).join(format!("{konto}.txt"));
        let fach_weg = [&fach, &bogen].iter().all(|o| !o.exists() || std::fs::remove_dir_all(o).is_ok());
        let stand_weg = !stand.exists() || std::fs::remove_file(&stand).is_ok();
        if fach_weg && stand_weg && raetsel::entferne(daten, &konto).is_ok() && crate::blogs::entferne(daten, &konto).is_ok() {
            weg.push(konto);
        } else {
            neu.insert(konto, seit);
        }
    }
    if neu != alt {
        crate::spielerarchiv::schreibe_atomar(&zettel, &serde_json::to_vec(&neu).map_err(std::io::Error::other)?)?;
    }
    Ok(weg)
}

/// Ein Durchgang im laufenden Dienst.
pub(crate) fn durchgang(lage: &Lage, jetzt: u64) {
    // Die Konten bleiben währenddessen gesperrt, damit keines gerade zurückkommt.
    let buch = lage.buch.lock().unwrap_or_else(|e| e.into_inner());
    // Ohne lesbare Konten sähe jedes wie gelöscht aus.
    if lage.buch_kaputt.load(Ordering::SeqCst) || buch.konten.is_empty() {
        return;
    }
    let aktiv = buch.konten.iter().filter(|k| !k.geloescht).map(|k| k.kennung.clone()).collect();
    let _cloud = lage.cloud.lock().unwrap_or_else(|e| e.into_inner());
    let _blogs = lage.blogs.lock().unwrap_or_else(|e| e.into_inner());
    let _boegen = lage.boegen.lock().unwrap_or_else(|e| e.into_inner());
    let _zaehler = lage.zaehler.lock().unwrap_or_else(|e| e.into_inner());
    let _raetsel = lage.raetsel.lock().unwrap_or_else(|e| e.into_inner());
    match raeume(&lage.einstellungen.daten, &aktiv, jetzt) {
        Ok(weg) if !weg.is_empty() => eprintln!("Daten von {} gelöschten Konten entfernt", weg.len()),
        Ok(_) => {}
        Err(f) => eprintln!("Aufräumen gelöschter Konten ging nicht: {f}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const TAG: u64 = 24 * 60 * 60;

    #[test]
    fn entfernt_nach_dreissig_tagen_nur_geloeschte_konten() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        for k in ["anna", "bert", "cara"] {
            fs::create_dir_all(d.join("cloud").join(k)).unwrap();
            fs::write(d.join("cloud").join(k).join("fach.json"), "{}").unwrap();
            fs::create_dir_all(d.join("zaehler")).unwrap();
            fs::write(d.join("zaehler").join(format!("{k}.txt")), "aa").unwrap();
        }
        fs::write(d.join("zaehler/spielleitung.txt"), "bb").unwrap();
        fs::write(d.join("zaehler/sammeln.json"), "{}").unwrap();
        fs::create_dir_all(d.join("cloud-spielleitung")).unwrap();
        fs::create_dir_all(d.join("raetsel/welt1-ort")).unwrap();
        let e = r#"{"daten":"aa","fertig":true}"#;
        fs::write(d.join("raetsel/welt1-ort/2026-12-22.json"), format!(r#"{{"anna":{e},"bert":{e},"spielleitung":{e}}}"#)).unwrap();
        let da = |k: &str| (d.join("cloud").join(k).exists(), d.join("zaehler").join(format!("{k}.txt")).exists());
        let aktiv = |k: &[&str]| k.iter().map(|k| k.to_string()).collect::<BTreeSet<_>>();
        let start = 1_000 * TAG;

        // Bert und Cara sind gelöscht; Cara kommt nach 20 Tagen zurück und
        // wird am 25. Tag noch einmal gelöscht: Ihre Frist beginnt neu.
        assert!(raeume(d, &aktiv(&["anna"]), start).unwrap().is_empty());
        assert!(raeume(d, &aktiv(&["anna", "cara"]), start + 20 * TAG).unwrap().is_empty());
        assert!(raeume(d, &aktiv(&["anna"]), start + 25 * TAG).unwrap().is_empty());
        assert!(raeume(d, &aktiv(&["anna"]), start + 30 * TAG - 1).unwrap().is_empty());
        assert_eq!(da("bert"), (true, true));
        assert_eq!(raeume(d, &aktiv(&["anna"]), start + 30 * TAG).unwrap(), ["bert"]);
        assert_eq!((da("anna"), da("bert"), da("cara")), ((true, true), (false, false), (true, true)));
        assert_eq!(raeume(d, &aktiv(&["anna"]), start + 55 * TAG).unwrap(), ["cara"]);
        assert!(raeume(d, &aktiv(&["anna"]), start + 900 * TAG).unwrap().is_empty());
        assert_eq!(raetsel::konten(d).into_iter().collect::<Vec<_>>(), ["anna", "spielleitung"]);
        assert_eq!(da("anna"), (true, true), "ein aktives Konto behält alles");
        assert!(d.join("zaehler/spielleitung.txt").exists() && d.join("zaehler/sammeln.json").exists() && d.join("cloud-spielleitung").exists());
    }
}
