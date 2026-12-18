//! Formatprobe: Jeder Kanka-Eintrag passt verlustfrei in das Artikelformat.
//!
//! Die Probe läuft immer gegen ein kleines erfundenes Beispiel unter
//! `tests/kanka_beispiel`. Gegen einen echten Export läuft sie nur auf
//! Wunsch: `cargo test -p kaiserreich-kern --test kanka_probe -- --ignored`
//! mit der Umgebungsvariable `KAISERREICH_KANKA_EXPORT`. Ohne diesen Wunsch
//! meldet cargo sie als übersprungen (ignored), nie als erfolgreich (U-14).
//! Der Export wird ausschließlich gelesen; alles Weitere geschieht im
//! Arbeitsspeicher.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use kaiserreich_kern::artikel::{Absatz, Artikel, Feld, Wert};
use kaiserreich_kern::dateiname::{dateiname, vergleichsform};
use kaiserreich_kern::kennung::Kennung;
use kaiserreich_kern::sicht::Sicht;
use serde_json::{Value, json};

const MODULE: &[&str] = &[
    "abilities", "calendars", "characters", "creatures", "events", "families", "items", "journals", "locations", "maps",
    "organisations", "races", "timelines",
];

/// Grobe Zerlegung des Kanka-Textes in Absätze, nur für diese Probe.
fn absaetze(html: &str) -> Vec<Absatz> {
    html.replace("</p>", "\n\n")
        .replace("</h3>", "\n\n")
        .replace("<hr>", "\n\n")
        .split("\n\n")
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(Absatz::neu)
        .collect()
}

#[test]
fn das_beispiel_passt_in_das_artikelformat() {
    let ordner = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/kanka_beispiel");
    let (anzahl, privat) = pruefe(&ordner);
    assert_eq!((anzahl, privat), (3, 1));
}

#[test]
#[ignore = "braucht einen echten Export: KAISERREICH_KANKA_EXPORT setzen und mit --ignored starten"]
fn jeder_kanka_eintrag_passt_in_das_artikelformat() {
    let export = std::env::var_os("KAISERREICH_KANKA_EXPORT").map(PathBuf::from).expect("KAISERREICH_KANKA_EXPORT ist nicht gesetzt; ohne Export gibt es nichts zu prüfen");
    let (anzahl, _) = pruefe(&export);
    assert!(anzahl > 0, "im Export wurden keine Einträge gefunden");
}

/// Prüft jeden Eintrag eines Exports. Liefert die Zahl der Einträge und der
/// privaten.
fn pruefe(export: &std::path::Path) -> (usize, usize) {
    let mut anzahl = 0;
    let mut absatzzahl = 0;
    let mut privat = 0;
    let mut kennungen = BTreeSet::new();
    let mut namen: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut umbenannt = Vec::new();

    for modul in MODULE {
        let ordner = export.join(modul);
        let Ok(dateien) = std::fs::read_dir(&ordner) else { continue };
        for datei in dateien.flatten().map(|d| d.path()).filter(|p| p.extension().is_some_and(|e| e == "json")) {
            let roh: Value = serde_json::from_str(&std::fs::read_to_string(&datei).unwrap()).unwrap();
            let entity = &roh["entity"];
            let name = roh["name"].as_str().unwrap();
            let entity_id = entity["id"].as_u64().unwrap();

            let mut a = Artikel::neu(name, *modul);
            a.kopf.id = Kennung::parse(&format!("kanka{entity_id}")).unwrap();
            let ist_privat = entity["is_private"].as_bool().unwrap_or(false);
            a.kopf.sicht = if ist_privat { Sicht::Spielleiter } else { Sicht::Alle };
            a.kopf.uebergeordnet = entity["parent_id"].as_u64().map(|p| Kennung::parse(&format!("kanka{p}")).unwrap());
            if let Some(typ) = entity["type"].as_str().filter(|t| !t.is_empty()) {
                a.kopf.felder.insert("Typ".into(), Feld::Einfach(Wert::Text(typ.into())));
            }
            for feld in ["sex", "age", "title", "pronouns"] {
                if let Some(wert) = roh[feld].as_str().filter(|t| !t.is_empty()) {
                    a.kopf.felder.insert(feld.into(), Feld::Einfach(Wert::Text(wert.into())));
                }
            }
            a.kopf.herkunft.insert("kanka".into(), json!({ "entity": entity_id, "id": roh["id"], "modul": modul }));
            a.kopf.weitere.insert("kanka_roh".into(), json!({ "tooltip": entity["tooltip"], "bild": entity["image_uuid"] }));
            a.absaetze = absaetze(entity["entry"].as_str().unwrap_or(""));

            let geschrieben = a.schreibe().unwrap_or_else(|e| panic!("{}: {e}", datei.display()));
            let gelesen = Artikel::lies(&geschrieben).unwrap_or_else(|e| panic!("{}: {e}", datei.display()));
            assert_eq!(a, gelesen, "{}", datei.display());

            let datei_name = dateiname(name);
            assert!(!datei_name.is_empty() && datei_name.chars().count() <= 100);
            if datei_name != name {
                umbenannt.push(format!("„{name}“ → „{datei_name}“"));
            }
            namen.entry(modul.to_string()).or_default().insert(vergleichsform(&datei_name));
            assert!(kennungen.insert(a.kopf.id.clone()), "doppelte Kennung bei {}", datei.display());
            anzahl += 1;
            absatzzahl += a.absaetze.len();
            privat += ist_privat as usize;
        }
    }
    let verschiedene_namen: usize = namen.values().map(BTreeSet::len).sum();
    println!("Einträge: {anzahl}, davon privat: {privat}, Absätze: {absatzzahl}");
    println!("Gleiche Dateinamen innerhalb einer Kategorie: {}", anzahl - verschiedene_namen);
    println!("Titel, die als Dateiname angepasst werden ({}):", umbenannt.len());
    for zeile in umbenannt.iter().take(15) {
        println!("  {zeile}");
    }
    (anzahl, privat)
}
