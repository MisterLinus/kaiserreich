//! Der Datenordner und seine Arbeitsbereiche.
//!
//! ```text
//! <Datenordner>/
//!   kaiserreich.toml            Erkennungsdatei des Datenordners
//!   World of Empire/            ein Arbeitsbereich (Welt, Kampagne …)
//!     arbeitsbereich.toml       Name, Art, Kennung, Formatversion
//!     artikel/                  alle Artikel als Markdown-Dateien
//!     medien/                   Bilder, Musik, Videos
//!     papierkorb/               Gelöschtes, wird nie automatisch geleert
//!   Novel/
//!     ...
//! ```
//!
//! Wo der Datenordner liegt, entscheidet [`bestimme_datenort`]:
//!
//! 1. Stick-Modus: Liegt neben der .exe ein Ordner `Kaiserreich-Daten`,
//!    bleiben alle Daten dort. Auf dem fremden PC wird nichts abgelegt.
//! 2. Selbst gewählter Ort, falls einer gemerkt ist.
//! 3. Sonst `Dokumente/Kaiserreich`.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::ablage;
use crate::artikel::kopf::jetzt;
use crate::dateiname::{dateiname, freier_pfad, vereinheitliche, vergleichsform};
use crate::fehler::{Ergebnis, Fehler};
use crate::format::{self, FORMATVERSION};
use crate::kennung::Kennung;

/// Name des Ordners neben der .exe, der den Stick-Modus einschaltet.
pub const STICK_ORDNER: &str = "Kaiserreich-Daten";
/// Umgebungsvariable, die den Datenordner für Entwicklung und Tests festlegt.
pub const UMGEBUNGSVARIABLE: &str = "KAISERREICH_DATEN";
const DATENORDNER_DATEI: &str = "kaiserreich.toml";
const ARBEITSBEREICH_DATEI: &str = "arbeitsbereich.toml";
const UNTERORDNER: &[&str] = &["artikel", "medien", "papierkorb", crate::hauptmenue::MENUE_ORDNER];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Ortsart {
    /// Daten liegen neben der .exe, typischerweise auf dem USB-Stick.
    Stick,
    /// Vom Nutzer gewählter Ordner.
    Gewaehlt,
    /// `Dokumente/Kaiserreich`.
    Standard,
    /// Über die Umgebungsvariable vorgegeben (Entwicklung, Tests).
    Vorgabe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Datenort {
    pub pfad: PathBuf,
    pub art: Ortsart,
}

/// Alles, was die Wahl des Datenorts beeinflusst. Als eigener Typ, damit
/// sich die Regeln ohne echten Stick prüfen lassen.
#[derive(Debug, Clone, Default)]
pub struct Umgebung {
    /// Wert der Umgebungsvariable [`UMGEBUNGSVARIABLE`].
    pub vorgabe: Option<PathBuf>,
    /// Ordner, in dem die .exe liegt.
    pub exe_ordner: Option<PathBuf>,
    /// Datei, in der ein selbst gewählter Ort gemerkt ist.
    pub merkdatei: Option<PathBuf>,
    /// Der Dokumente-Ordner des Nutzers.
    pub dokumente: Option<PathBuf>,
}

#[derive(Serialize, Deserialize)]
struct Merkzettel {
    datenordner: PathBuf,
}

impl Umgebung {
    pub fn aus_system() -> Self {
        Self {
            vorgabe: std::env::var_os(UMGEBUNGSVARIABLE).filter(|v| !v.is_empty()).map(PathBuf::from),
            exe_ordner: std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)),
            merkdatei: dirs::config_dir().map(|p| p.join("Kaiserreich").join("datenort.toml")),
            dokumente: dirs::document_dir(),
        }
    }
}

pub fn bestimme_datenort(umgebung: &Umgebung) -> Ergebnis<Datenort> {
    if let Some(pfad) = &umgebung.vorgabe {
        return Ok(Datenort { pfad: pfad.clone(), art: Ortsart::Vorgabe });
    }
    if let Some(stick) = umgebung.exe_ordner.as_ref().map(|o| o.join(STICK_ORDNER)).filter(|p| p.is_dir()) {
        return Ok(Datenort { pfad: stick, art: Ortsart::Stick });
    }
    if let Some(merkdatei) = umgebung.merkdatei.as_ref().filter(|p| p.is_file()) {
        let zettel: Merkzettel = toml::from_str(&ablage::lies_text(merkdatei)?)
            .map_err(|e| Fehler::EinstellungUnlesbar { pfad: merkdatei.clone(), grund: e.to_string() })?;
        return Ok(Datenort { pfad: zettel.datenordner, art: Ortsart::Gewaehlt });
    }
    let dokumente = umgebung.dokumente.as_ref().ok_or(Fehler::KeinDatenort)?;
    Ok(Datenort { pfad: dokumente.join("Kaiserreich"), art: Ortsart::Standard })
}

/// Merkt einen selbst gewählten Datenordner für den nächsten Start.
pub fn merke_datenort(merkdatei: &Path, datenordner: &Path) -> Ergebnis<()> {
    let zettel = Merkzettel { datenordner: datenordner.to_path_buf() };
    let text = toml::to_string(&zettel).expect("Merkzettel ist immer schreibbar");
    ablage::schreibe_atomar(merkdatei, text.as_bytes())
}

/// Was ein Arbeitsbereich ist. Bestimmt später, welche Module er zeigt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Art {
    Welt,
    Kampagne,
    Schreibprojekt,
}

/// Inhalt von `arbeitsbereich.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Angaben {
    pub formatversion: u32,
    pub id: Kennung,
    pub name: String,
    pub art: Art,
    pub erstellt: Timestamp,
    /// Einstellungen, die diese App-Version nicht kennt. Bleiben erhalten.
    #[serde(flatten)]
    pub weitere: toml::Table,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arbeitsbereich {
    pub ordner: PathBuf,
    pub angaben: Angaben,
}

impl Arbeitsbereich {
    pub fn lies(ordner: &Path) -> Ergebnis<Self> {
        let datei = ordner.join(ARBEITSBEREICH_DATEI);
        let unlesbar = |grund: String| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund };
        let tabelle: toml::Table = toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| unlesbar(e.to_string()))?;
        let version = tabelle
            .get("formatversion")
            .and_then(|v| v.as_integer())
            .and_then(|v| u32::try_from(v).ok())
            .ok_or_else(|| unlesbar("Die Formatversion fehlt.".into()))?;
        format::pruefe_version(version)?;
        let angaben: Angaben = tabelle.try_into().map_err(|e: toml::de::Error| unlesbar(e.to_string()))?;
        Ok(Self { ordner: ordner.to_path_buf(), angaben })
    }

    pub fn speichere(&self) -> Ergebnis<()> {
        let text = toml::to_string(&self.angaben).expect("Angaben sind immer schreibbar");
        ablage::schreibe_atomar(&self.ordner.join(ARBEITSBEREICH_DATEI), text.as_bytes())
    }

    pub fn artikel_ordner(&self) -> PathBuf {
        self.ordner.join("artikel")
    }
}

/// Ein Unterordner des Datenordners, der ein Arbeitsbereich ist oder sein
/// will. Ein beschädigter Bereich verhindert nicht, dass die anderen
/// erscheinen.
#[derive(Debug)]
pub struct Eintrag {
    pub ordner: PathBuf,
    pub ergebnis: Ergebnis<Arbeitsbereich>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Datenordner {
    pub wurzel: PathBuf,
}

impl Datenordner {
    pub fn neu(wurzel: impl Into<PathBuf>) -> Self {
        Self { wurzel: wurzel.into() }
    }

    /// Alle Arbeitsbereiche, nach Namen sortiert. Gibt es den Datenordner
    /// noch nicht, ist die Liste leer. Angelegt wird hier nichts.
    pub fn arbeitsbereiche(&self) -> Ergebnis<Vec<Eintrag>> {
        if !self.wurzel.is_dir() {
            return Ok(Vec::new());
        }
        let mut eintraege: Vec<Eintrag> = fs::read_dir(&self.wurzel)
            .map_err(Fehler::datei(&self.wurzel))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join(ARBEITSBEREICH_DATEI).is_file())
            .map(|ordner| Eintrag { ergebnis: Arbeitsbereich::lies(&ordner), ordner })
            .collect();
        eintraege.sort_by_key(|e| match &e.ergebnis {
            Ok(a) => vergleichsform(&a.angaben.name),
            Err(_) => vergleichsform(&e.ordner.file_name().unwrap_or_default().to_string_lossy()),
        });
        Ok(eintraege)
    }

    /// Legt einen leeren Arbeitsbereich an, bei Bedarf samt Datenordner.
    pub fn lege_arbeitsbereich_an(&self, name: &str, art: Art) -> Ergebnis<Arbeitsbereich> {
        let name = vereinheitliche(&name.split_whitespace().collect::<Vec<_>>().join(" "));
        if name.is_empty() {
            return Err(Fehler::NameLeer);
        }
        let schon_da = self
            .arbeitsbereiche()?
            .iter()
            .filter_map(|e| e.ergebnis.as_ref().ok())
            .any(|a| vergleichsform(&a.angaben.name) == vergleichsform(&name));
        if schon_da {
            return Err(Fehler::NameVergeben(name));
        }

        self.stelle_wurzel_sicher()?;
        let ordner = freier_pfad(&self.wurzel, &dateiname(&name), "");
        for unterordner in UNTERORDNER {
            let pfad = ordner.join(unterordner);
            fs::create_dir_all(&pfad).map_err(Fehler::datei(&pfad))?;
        }
        let bereich = Arbeitsbereich {
            ordner,
            angaben: Angaben {
                formatversion: FORMATVERSION,
                id: Kennung::neu(),
                name,
                art,
                erstellt: jetzt(),
                weitere: toml::Table::new(),
            },
        };
        bereich.speichere()?;
        Ok(bereich)
    }

    /// Legt den Datenordner mit seiner Erkennungsdatei an, falls er fehlt.
    pub(crate) fn stelle_wurzel_sicher(&self) -> Ergebnis<()> {
        fs::create_dir_all(&self.wurzel).map_err(Fehler::datei(&self.wurzel))?;
        let datei = self.wurzel.join(DATENORDNER_DATEI);
        if datei.is_file() {
            let unlesbar = |grund: String| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund };
            let tabelle: toml::Table = toml::from_str(&ablage::lies_text(&datei)?).map_err(|e| unlesbar(e.to_string()))?;
            let version = tabelle
                .get("formatversion")
                .and_then(|v| v.as_integer())
                .and_then(|v| u32::try_from(v).ok())
                .ok_or_else(|| unlesbar("Die Formatversion fehlt.".into()))?;
            return format::pruefe_version(version);
        }
        let text = format!(
            "# Datenordner der App Kaiserreich. Bitte nicht löschen.\nformatversion = {FORMATVERSION}\nid = \"{}\"\nerstellt = \"{}\"\n",
            Kennung::neu(),
            jetzt()
        );
        ablage::schreibe_atomar(&datei, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn umgebung(tmp: &Path) -> Umgebung {
        Umgebung {
            vorgabe: None,
            exe_ordner: Some(tmp.join("stick")),
            merkdatei: Some(tmp.join("config").join("datenort.toml")),
            dokumente: Some(tmp.join("Dokumente")),
        }
    }

    #[test]
    fn standard_ist_dokumente_kaiserreich() {
        let tmp = tempfile::tempdir().unwrap();
        let ort = bestimme_datenort(&umgebung(tmp.path())).unwrap();
        assert_eq!(ort, Datenort { pfad: tmp.path().join("Dokumente").join("Kaiserreich"), art: Ortsart::Standard });
        assert!(!ort.pfad.exists(), "Nachsehen legt nichts an");
    }

    #[test]
    fn stick_modus_gewinnt_vor_gewaehltem_ort() {
        let tmp = tempfile::tempdir().unwrap();
        let u = umgebung(tmp.path());
        merke_datenort(u.merkdatei.as_ref().unwrap(), &tmp.path().join("Eigener Ört")).unwrap();
        assert_eq!(
            bestimme_datenort(&u).unwrap(),
            Datenort { pfad: tmp.path().join("Eigener Ört"), art: Ortsart::Gewaehlt }
        );

        fs::create_dir_all(tmp.path().join("stick").join(STICK_ORDNER)).unwrap();
        assert_eq!(
            bestimme_datenort(&u).unwrap(),
            Datenort { pfad: tmp.path().join("stick").join(STICK_ORDNER), art: Ortsart::Stick }
        );

        let mit_vorgabe = Umgebung { vorgabe: Some(tmp.path().join("test")), ..u };
        assert_eq!(bestimme_datenort(&mit_vorgabe).unwrap().art, Ortsart::Vorgabe);
    }

    #[test]
    fn ohne_alles_gibt_es_eine_klare_meldung() {
        assert!(matches!(bestimme_datenort(&Umgebung::default()), Err(Fehler::KeinDatenort)));
    }

    #[test]
    fn arbeitsbereich_anlegen_und_wiederfinden() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path().join("Kaiserreich"));
        assert!(daten.arbeitsbereiche().unwrap().is_empty());

        let welt = daten.lege_arbeitsbereich_an("  World of   Empire ", Art::Welt).unwrap();
        assert_eq!(welt.angaben.name, "World of Empire");
        assert_eq!(welt.ordner, tmp.path().join("Kaiserreich").join("World of Empire"));
        for unterordner in UNTERORDNER {
            assert!(welt.ordner.join(unterordner).is_dir());
        }
        assert!(tmp.path().join("Kaiserreich").join(DATENORDNER_DATEI).is_file());

        daten.lege_arbeitsbereich_an("Größenwahn: Über/Unter", Art::Kampagne).unwrap();
        daten.lege_arbeitsbereich_an("Novel", Art::Schreibprojekt).unwrap();

        let liste = daten.arbeitsbereiche().unwrap();
        let namen: Vec<_> = liste.iter().map(|e| e.ergebnis.as_ref().unwrap().angaben.name.clone()).collect();
        assert_eq!(namen, ["Größenwahn: Über/Unter", "Novel", "World of Empire"]);
        assert_eq!(liste[0].ordner.file_name().unwrap(), "Größenwahn, Über-Unter");
        assert_eq!(liste[2].ergebnis.as_ref().unwrap(), &welt);
    }

    #[test]
    fn namen_sind_eindeutig_und_nicht_leer() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        daten.lege_arbeitsbereich_an("Abendröte", Art::Welt).unwrap();
        assert!(matches!(daten.lege_arbeitsbereich_an("ABENDRÖTE", Art::Welt), Err(Fehler::NameVergeben(_))));
        assert!(matches!(daten.lege_arbeitsbereich_an("Abendro\u{308}te", Art::Welt), Err(Fehler::NameVergeben(_))));
        assert!(matches!(daten.lege_arbeitsbereich_an("   ", Art::Welt), Err(Fehler::NameLeer)));
    }

    #[test]
    fn gleicher_ordnername_bei_verschiedenen_namen() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let a = daten.lege_arbeitsbereich_an("Nord/Süd", Art::Kampagne).unwrap();
        let b = daten.lege_arbeitsbereich_an("Nord-Süd", Art::Kampagne).unwrap();
        assert_eq!(a.ordner.file_name().unwrap(), "Nord-Süd");
        assert_eq!(b.ordner.file_name().unwrap(), "Nord-Süd (2)");
    }

    #[test]
    fn unbekannte_einstellungen_bleiben_erhalten() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let bereich = daten.lege_arbeitsbereich_an("Novel", Art::Schreibprojekt).unwrap();
        let datei = bereich.ordner.join(ARBEITSBEREICH_DATEI);
        let mut text = ablage::lies_text(&datei).unwrap();
        text.push_str("standardkalender = \"kalenderdermenschheit\"\n[zukunft]\nfarbe = \"gold\"\n");
        fs::write(&datei, text).unwrap();

        let gelesen = Arbeitsbereich::lies(&bereich.ordner).unwrap();
        assert_eq!(gelesen.angaben.weitere["zukunft"]["farbe"].as_str(), Some("gold"));
        gelesen.speichere().unwrap();
        assert_eq!(Arbeitsbereich::lies(&bereich.ordner).unwrap(), gelesen);
    }

    #[test]
    fn beschaedigter_oder_zu_neuer_bereich_stoert_die_anderen_nicht() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        daten.lege_arbeitsbereich_an("Heil", Art::Welt).unwrap();
        let kaputt = daten.lege_arbeitsbereich_an("Kaputt", Art::Welt).unwrap();
        fs::write(kaputt.ordner.join(ARBEITSBEREICH_DATEI), "das ist kein toml [").unwrap();
        let zukunft = daten.lege_arbeitsbereich_an("Zukunft", Art::Welt).unwrap();
        let datei = zukunft.ordner.join(ARBEITSBEREICH_DATEI);
        let text = ablage::lies_text(&datei).unwrap().replace("formatversion = 1", "formatversion = 99");
        fs::write(&datei, &text).unwrap();
        fs::create_dir_all(tmp.path().join("Nur ein Ordner")).unwrap();

        let liste = daten.arbeitsbereiche().unwrap();
        assert_eq!(liste.len(), 3);
        assert!(liste[0].ergebnis.is_ok());
        assert!(matches!(liste[1].ergebnis, Err(Fehler::EinstellungUnlesbar { .. })));
        assert!(matches!(liste[2].ergebnis, Err(Fehler::FormatZuNeu { gefunden: 99, .. })));
        assert_eq!(ablage::lies_text(&datei).unwrap(), text, "zu neue Daten bleiben unberührt");
    }
}
