//! Der Fehlerbericht zum Weitergeben, für das Debug-Menü.
//!
//! Er ist eine Zip-Datei mit dem Fehlerbericht, den Angaben zum System, den
//! Einstellungen ohne Geheimnisse und den Größen der Ordner. Bevor er
//! gespeichert wird, zeigt die App genau diese Dateien an.
//!
//! Nie darin: Artikel und andere Inhalte aus den Welten, der Admin-Schutz
//! (`schutz.toml`) mit Passwort, Schlüsseln und Zwei-Faktor-Geheimnis,
//! Notfall-Codes und alles, was in den Einstellungen nach einem Geheimnis
//! aussieht. Der Bericht entsteht nur aus Dateien, die ausdrücklich dafür
//! gelesen werden; der übrige Datenordner wird nur gezählt, nie gelesen.

use std::fs;
use std::io::Write;
use std::path::Path;

use serde::Serialize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::datenordner::Datenordner;
use crate::fehler::{Ergebnis, Fehler};
use crate::fehlerbericht::ohne_pfade;

/// Größe eines Ordners (oder der losen Dateien) im Datenordner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ordnergroesse {
    pub name: String,
    pub bytes: u64,
    pub dateien: u64,
}

/// Was die App über das System weiß. Betriebssystem und freier Speicher
/// kommen von der Hülle, weil sie je System anders zu erfragen sind.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Systemangaben {
    pub app: String,
    pub version: String,
    pub formatversion: u32,
    pub betriebssystem: String,
    pub datenordner: String,
    pub ortsart: String,
    /// Freier Speicher auf dem Laufwerk des Datenordners, falls bekannt.
    pub frei_bytes: Option<u64>,
    pub ordner: Vec<Ordnergroesse>,
    /// Nutzungszeit dieser Sitzung in Sekunden.
    pub sitzung_sekunden: u64,
    pub startzeiten: Startzeiten,
}

/// Wie lange der Start gedauert hat. Fehlt eine Angabe, ist das noch nicht geschehen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Startzeiten {
    /// So lange dauerte das erste Einlesen der Wikis, in Millisekunden.
    pub wiki_ms: Option<u64>,
    /// So viele Artikel wurden dabei gelesen.
    pub wiki_artikel: Option<usize>,
    /// So lange dauerte die Sicherung beim Start, in Millisekunden.
    pub sicherung_ms: Option<u64>,
}

/// Eine Datei im Fehlerbericht, so wie sie in der Zip-Datei steht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Berichtsdatei {
    pub name: String,
    pub inhalt: String,
}

fn groesse(pfad: &Path, aus: &mut Ordnergroesse) {
    let Ok(liste) = fs::read_dir(pfad) else { return };
    for e in liste.flatten() {
        let Ok(art) = e.file_type() else { continue };
        if art.is_dir() {
            groesse(&e.path(), aus);
        } else if art.is_file() {
            aus.bytes += e.metadata().map_or(0, |m| m.len());
            aus.dateien += 1;
        }
    }
}

/// Die Größen der Ordner im Datenordner, der größte zuerst. Lose Dateien
/// zählen zusammen als „(Dateien im Hauptordner)“. Gelesen wird nichts.
pub fn ordnergroessen(wurzel: &Path) -> Vec<Ordnergroesse> {
    let mut aus = Vec::new();
    let mut lose = Ordnergroesse { name: "(Dateien im Hauptordner)".into(), bytes: 0, dateien: 0 };
    if let Ok(liste) = fs::read_dir(wurzel) {
        for e in liste.flatten() {
            let Ok(art) = e.file_type() else { continue };
            if art.is_dir() {
                let mut g = Ordnergroesse { name: e.file_name().to_string_lossy().into_owned(), bytes: 0, dateien: 0 };
                groesse(&e.path(), &mut g);
                aus.push(g);
            } else if art.is_file() {
                lose.bytes += e.metadata().map_or(0, |m| m.len());
                lose.dateien += 1;
            }
        }
    }
    if lose.dateien > 0 {
        aus.push(lose);
    }
    aus.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    aus
}

/// Wörter, die in einem Schlüsselnamen auf ein Geheimnis deuten.
const GEHEIM: [&str; 14] =
    ["passwort", "kennwort", "password", "schluessel", "schlüssel", "key", "geheim", "secret", "token", "salz", "salt", "hash", "totp", "code"];

fn ist_geheim(schluessel: &str) -> bool {
    let s = schluessel.to_lowercase();
    GEHEIM.iter().any(|g| s.contains(g))
}

fn ohne_geheimnisse(wert: &mut toml::Value) {
    match wert {
        toml::Value::Table(t) => {
            let weg: Vec<String> = t.keys().filter(|k| ist_geheim(k)).cloned().collect();
            for k in weg {
                t.insert(k, toml::Value::String("(entfernt)".into()));
            }
            for (_, v) in t.iter_mut() {
                ohne_geheimnisse(v);
            }
        }
        toml::Value::Array(a) => a.iter_mut().for_each(ohne_geheimnisse),
        _ => {}
    }
}

/// Die Einstellungen ohne alles, was nach einem Geheimnis aussieht. Die
/// Tastenkürzel bleiben, weil ihr Name „Code“ nicht enthält.
pub fn einstellungen_ohne_geheimnisse(daten: &Datenordner) -> String {
    let einstellungen = match daten.lies_einstellungen() {
        Ok(e) => e,
        Err(f) => return format!("# Die Einstellungen ließen sich nicht lesen: {f}\n"),
    };
    let mut wert = match toml::Value::try_from(&einstellungen) {
        Ok(w) => w,
        Err(f) => return format!("# Die Einstellungen ließen sich nicht umwandeln: {f}\n"),
    };
    ohne_geheimnisse(&mut wert);
    toml::to_string_pretty(&wert).unwrap_or_else(|f| format!("# Die Einstellungen ließen sich nicht schreiben: {f}\n"))
}

fn lesbar(bytes: u64) -> String {
    const EINHEITEN: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut wert = bytes as f64;
    let mut stufe = 0;
    while wert >= 1024.0 && stufe < EINHEITEN.len() - 1 {
        wert /= 1024.0;
        stufe += 1;
    }
    if stufe == 0 { format!("{bytes} B") } else { format!("{wert:.1} {}", EINHEITEN[stufe]).replace('.', ",") }
}

/// Die Systemangaben als Text.
pub fn systemtext(s: &Systemangaben) -> String {
    let mut t = format!(
        "{} {}\nDatenformat: {}\nBetriebssystem: {}\nDatenordner: {} ({})\nFreier Speicher: {}\nNutzungszeit dieser Sitzung: {} Min.\n",
        s.app,
        s.version,
        s.formatversion,
        s.betriebssystem,
        s.datenordner,
        s.ortsart,
        s.frei_bytes.map_or_else(|| "unbekannt".into(), lesbar),
        s.sitzung_sekunden / 60
    );
    t.push_str("\nOrdnergrößen:\n");
    for o in &s.ordner {
        t.push_str(&format!("- {}: {} in {} Dateien\n", o.name, lesbar(o.bytes), o.dateien));
    }
    t
}

/// Was in den Fehlerbericht kommt, Datei für Datei.
pub fn berichtsinhalt(daten: &Datenordner, system: &Systemangaben) -> Vec<Berichtsdatei> {
    vec![
        Berichtsdatei { name: "fehlerbericht.txt".into(), inhalt: daten.fehlerbericht().als_text_bereinigt() },
        Berichtsdatei { name: "system.txt".into(), inhalt: ohne_pfade(&systemtext(system), Some(&daten.wurzel)) },
        Berichtsdatei { name: "einstellungen.toml".into(), inhalt: ohne_pfade(&einstellungen_ohne_geheimnisse(daten), Some(&daten.wurzel)) },
        Berichtsdatei {
            name: "liesmich.txt".into(),
            inhalt:
                "Fehlerbericht aus dem Debug-Menü von Kaiserreich.\nEr enthält keine Artikel, keine Passwörter, keine Schlüssel und keine Zwei-Faktor-Codes.\nTexte in Anführungszeichen und volle Pfade sind entfernt.\n"
                    .into(),
        },
    ]
}

/// Schreibt die Dateien als Zip-Datei.
pub fn schreibe_zip(dateien: &[Berichtsdatei], ziel: &Path) -> Ergebnis<()> {
    let archivfehler = |e: zip::result::ZipError| Fehler::Archiv { pfad: ziel.to_path_buf(), grund: e.to_string() };
    let datei = crate::platte::erstelle(ziel).map_err(Fehler::datei(ziel))?;
    let mut zip = ZipWriter::new(datei);
    let optionen = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for d in dateien {
        zip.start_file(d.name.as_str(), optionen).map_err(archivfehler)?;
        zip.write_all(d.inhalt.as_bytes()).map_err(Fehler::datei(ziel))?;
    }
    zip.finish().map_err(archivfehler)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fehlerbericht::Quelle;
    use std::io::Read;

    #[test]
    fn ordnergroessen_zaehlen_ohne_zu_lesen() {
        let tmp = tempfile::tempdir().unwrap();
        let w = tmp.path();
        fs::create_dir_all(w.join("Welt/Artikel")).unwrap();
        fs::write(w.join("Welt/Artikel/a.md"), "12345").unwrap();
        fs::write(w.join("Welt/b.md"), "123").unwrap();
        fs::write(w.join("lose.toml"), "1").unwrap();
        let g = ordnergroessen(w);
        assert_eq!(g[0], Ordnergroesse { name: "Welt".into(), bytes: 8, dateien: 2 });
        assert_eq!(g[1], Ordnergroesse { name: "(Dateien im Hauptordner)".into(), bytes: 1, dateien: 1 });
    }

    /// Abnahme: Der Bericht enthält keinen Artikeltext, kein Passwort, keinen
    /// Schlüssel und keinen Zwei-Faktor-Code. Der Test legt all das mit
    /// erkennbaren Markern an und sucht danach in der fertigen Zip-Datei.
    #[test]
    fn bericht_enthaelt_nichts_geheimes() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Daten"));
        fs::create_dir_all(daten.wurzel.join("Welt/artikel")).unwrap();
        fs::write(daten.wurzel.join("Welt/artikel/geheim.md"), "---\nid: geheim01\n---\nARTIKELTEXT-MARKE Der Kaiser lebt.").unwrap();
        fs::write(daten.wurzel.join("schutz.toml"), "passwort_hash = \"PASSWORT-MARKE\"\nschluessel = \"SCHLUESSEL-MARKE\"\ntotp = \"ZWEIFAKTOR-MARKE\"\n")
            .unwrap();
        let mut einst = crate::einstellungen::Einstellungen::default();
        einst.weitere.insert("api_schluessel".into(), toml::Value::String("EINSTELLUNGS-MARKE".into()));
        let mut unter = toml::Table::new();
        unter.insert("token".into(), toml::Value::String("TOKEN-MARKE".into()));
        unter.insert("farbe".into(), toml::Value::String("blau".into()));
        einst.weitere.insert("dienst".into(), toml::Value::Table(unter));
        daten.speichere_einstellungen(&einst).unwrap();
        daten.fehlerbericht().melde(Quelle::Kern, "Testfehler beim Lesen", "Datei: Welt/artikel/geheim.md");
        // Die heiklen Fälle: ein Titel in Anführungszeichen, ein Textstück aus
        // einem Artikel, volle Pfade mit Benutzernamen.
        let pfad = daten.wurzel.join("Welt").join("artikel").join("TITEL-IM-PFAD.md");
        daten.fehlerbericht().melde(
            Quelle::Oberflaeche,
            "Der Artikel „TITEL-MARKE“ wurde an anderer Stelle geändert.",
            &format!("Unerwartetes Zeichen in \"ABSATZ-MARKE geheimer Text\"\nbei {}\nund C:\\Users\\BENUTZER-MARKE\\Desktop\\notiz.txt", pfad.display()),
        );

        let system = Systemangaben {
            app: "Kaiserreich".into(),
            version: "0.0.0".into(),
            formatversion: 1,
            betriebssystem: "Testsystem".into(),
            datenordner: daten.wurzel.to_string_lossy().into_owned(),
            ortsart: "gewaehlt".into(),
            frei_bytes: Some(5 * 1024 * 1024 * 1024),
            ordner: ordnergroessen(&daten.wurzel),
            sitzung_sekunden: 125,
            startzeiten: Startzeiten::default(),
        };
        let inhalt = berichtsinhalt(&daten, &system);
        let ziel = tmp.path().join("bericht.zip");
        schreibe_zip(&inhalt, &ziel).unwrap();

        let mut archiv = zip::ZipArchive::new(fs::File::open(&ziel).unwrap()).unwrap();
        let mut alles = String::new();
        let mut namen = Vec::new();
        for i in 0..archiv.len() {
            let mut d = archiv.by_index(i).unwrap();
            namen.push(d.name().to_string());
            d.read_to_string(&mut alles).unwrap();
        }
        assert_eq!(namen, ["fehlerbericht.txt", "system.txt", "einstellungen.toml", "liesmich.txt"]);
        let wurzel = daten.wurzel.to_string_lossy().into_owned();
        assert!(!alles.contains(&wurzel), "der volle Pfad des Datenordners darf nicht im Bericht stehen");
        assert!(alles.contains("<Datenordner>"), "statt des Pfades steht ein Platzhalter");
        assert!(alles.contains("TITEL-IM-PFAD.md"), "der Dateiname selbst hilft beim Suchen und bleibt");
        for marke in [
            "ARTIKELTEXT-MARKE",
            "PASSWORT-MARKE",
            "SCHLUESSEL-MARKE",
            "ZWEIFAKTOR-MARKE",
            "EINSTELLUNGS-MARKE",
            "TOKEN-MARKE",
            "Der Kaiser lebt",
            "TITEL-MARKE",
            "ABSATZ-MARKE",
            "BENUTZER-MARKE",
        ] {
            assert!(!alles.contains(marke), "{marke} darf nicht im Bericht stehen");
        }
        assert!(alles.contains("Testfehler beim Lesen"), "der Fehler selbst steht darin");
        assert!(alles.contains("Testsystem"));
        assert!(alles.contains("farbe = \"blau\""), "harmlose Einstellungen bleiben");
        assert!(alles.contains("5,0 GB"));
    }
}
