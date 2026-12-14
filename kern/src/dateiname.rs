//! Dateinamen aus Titeln.
//!
//! Der Dateiname dient nur dem Menschen, der den Ordner ansieht. Die App
//! findet Artikel über ihre Kennung, nie über den Namen. Deshalb darf der
//! Name frei aus dem Titel gebildet und jederzeit geändert werden.

use std::path::{Path, PathBuf};

use unicode_normalization::UnicodeNormalization;

const MAX_ZEICHEN: usize = 100;
const GESPERRT: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
    "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Einheitliche Schreibweise von Umlauten (ein Zeichen statt Buchstabe plus
/// Punkte), damit derselbe Name auf jedem System gleich ist.
pub fn vereinheitliche(text: &str) -> String {
    text.nfc().collect()
}

/// Schlüssel zum Vergleichen von Namen ohne Rücksicht auf Groß und Klein.
pub fn vergleichsform(text: &str) -> String {
    vereinheitliche(text.trim()).to_lowercase()
}

/// Bildet aus einem Titel einen Namen, der unter Windows, macOS und Linux
/// als Datei- oder Ordnername erlaubt ist. Umlaute bleiben erhalten.
pub fn dateiname(titel: &str) -> String {
    let ersetzt: String = vereinheitliche(titel)
        .chars()
        .map(|c| match c {
            '/' | '\\' | '|' => '-',
            ':' => ',',
            '<' | '>' | '"' | '?' | '*' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let mut name: String = ersetzt.split_whitespace().collect::<Vec<_>>().join(" ");
    name = name.chars().take(MAX_ZEICHEN).collect();
    name = name.trim_matches(|c: char| c == '.' || c == ' ').to_string();
    if name.is_empty() {
        return "Unbenannt".to_string();
    }
    let stamm = name.split('.').next().unwrap_or("").trim().to_lowercase();
    if GESPERRT.contains(&stamm.as_str()) {
        name.insert(0, '_');
    }
    name
}

/// Findet in `ordner` einen freien Pfad für `name` mit der Endung `endung`
/// (ohne Punkt, leer für Ordner). Ist der Name vergeben, wird „ (2)“,
/// „ (3)“ … angehängt. Groß und Klein gelten dabei als gleich.
pub fn freier_pfad(ordner: &Path, name: &str, endung: &str) -> PathBuf {
    let belegt: Vec<String> = std::fs::read_dir(ordner)
        .map(|eintraege| eintraege.flatten().map(|e| vergleichsform(&e.file_name().to_string_lossy())).collect())
        .unwrap_or_default();
    let mit_endung = |n: &str| if endung.is_empty() { n.to_string() } else { format!("{n}.{endung}") };
    let mut kandidat = mit_endung(name);
    let mut nummer = 2;
    while belegt.contains(&vergleichsform(&kandidat)) {
        kandidat = mit_endung(&format!("{name} ({nummer})"));
        nummer += 1;
    }
    ordner.join(kandidat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umlaute_bleiben_und_werden_vereinheitlicht() {
        assert_eq!(dateiname("Abendröte"), "Abendröte");
        assert_eq!(dateiname("Abendro\u{308}te"), "Abendröte", "o + Punkte wird zu ö");
        assert_eq!(dateiname("Süßwäldchen – Größe & Maße"), "Süßwäldchen – Größe & Maße");
    }

    #[test]
    fn verbotene_zeichen() {
        assert_eq!(dateiname("Krieg: Nord/Süd"), "Krieg, Nord-Süd");
        assert_eq!(dateiname("Wer? \"Er\" <der*>"), "Wer Er der");
        assert_eq!(dateiname("  viel   Platz \t hier  "), "viel Platz hier");
        assert_eq!(dateiname("Zeile\numbruch"), "Zeile umbruch");
        assert_eq!(dateiname("Ende mit Punkt..."), "Ende mit Punkt");
    }

    #[test]
    fn sonderfaelle() {
        assert_eq!(dateiname(""), "Unbenannt");
        assert_eq!(dateiname(" ./?. "), "-");
        assert_eq!(dateiname("???"), "Unbenannt");
        assert_eq!(dateiname("CON"), "_CON");
        assert_eq!(dateiname("nul.txt"), "_nul.txt");
        assert_eq!(dateiname("Conrad"), "Conrad");
        assert_eq!(dateiname(&"ä".repeat(300)).chars().count(), 100);
    }

    #[test]
    fn freie_pfade() {
        let tmp = tempfile::tempdir().unwrap();
        let erster = freier_pfad(tmp.path(), "Abendröte", "md");
        assert_eq!(erster.file_name().unwrap(), "Abendröte.md");
        std::fs::write(&erster, "").unwrap();
        std::fs::write(tmp.path().join("ABENDRÖTE (2).md"), "").unwrap();
        assert_eq!(freier_pfad(tmp.path(), "Abendröte", "md").file_name().unwrap(), "Abendröte (3).md");
        assert_eq!(freier_pfad(tmp.path(), "Abendröte", "").file_name().unwrap(), "Abendröte");
    }
}
