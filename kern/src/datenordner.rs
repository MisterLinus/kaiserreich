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
pub(crate) const ARBEITSBEREICH_DATEI: &str = "arbeitsbereich.toml";
const UNTERORDNER: &[&str] = &["artikel", "medien", "papierkorb"];

/// Was beim Ändern eines Arbeitsbereichs herauskam.
#[derive(Debug, Clone, PartialEq)]
pub struct Aenderung {
    pub bereich: Arbeitsbereich,
    /// Gesetzt, wenn der Ordner seinen alten Namen behalten musste, etwa weil
    /// Windows ihn gerade sperrt. Enthält den Grund.
    pub ordner_blieb: Option<String>,
}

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

/// Macht aus einem gewählten Ordner den Datenordner. Ist er leer oder
/// schon ein Datenordner, wird er selbst genommen. Liegt bereits anderes
/// darin, bekommt die App einen eigenen Unterordner und vermischt nichts.
pub fn datenordner_in(wahl: &Path) -> PathBuf {
    let ist_datenordner = wahl.join(DATENORDNER_DATEI).is_file();
    let ist_leer = fs::read_dir(wahl).map(|mut inhalt| inhalt.next().is_none()).unwrap_or(true);
    if ist_datenordner || ist_leer { wahl.to_path_buf() } else { wahl.join("Kaiserreich") }
}

/// Vergisst den selbst gewählten Datenordner. Ab dann gilt wieder der
/// Standardordner in den Dokumenten.
pub fn vergiss_datenort(merkdatei: &Path) -> Ergebnis<()> {
    match crate::platte::remove_file(merkdatei) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Fehler::datei(merkdatei)(e)),
        _ => Ok(()),
    }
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
    /// Eigene Einstellungen dieses Arbeitsbereichs.
    #[serde(default)]
    pub einstellungen: Bereichseinstellungen,
    /// Angaben, die diese App-Version nicht kennt. Bleiben erhalten.
    #[serde(flatten)]
    pub weitere: toml::Table,
}

fn wahr() -> bool {
    true
}

/// Einstellungen, die nur für einen Arbeitsbereich gelten. Sie liegen in
/// seiner arbeitsbereich.toml und reisen mit ihm mit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bereichseinstellungen {
    /// Aus der Zeit, als Hintergründe zu einem Bereich gehörten: Beim Umzug
    /// in den gemeinsamen Ordner sind sie aus, wenn hier falsch steht.
    #[serde(default = "wahr")]
    pub menue_hintergruende: bool,
    /// Einstellungen des Wikis: Schriftgröße, Seiten, Kategorien, Dashboard.
    #[serde(default)]
    pub wiki: crate::wiki::Wikieinstellungen,
    #[serde(flatten)]
    pub weitere: toml::Table,
}

impl Default for Bereichseinstellungen {
    fn default() -> Self {
        Self { menue_hintergruende: true, wiki: Default::default(), weitere: toml::Table::new() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arbeitsbereich {
    pub ordner: PathBuf,
    pub angaben: Angaben,
}

impl Arbeitsbereich {
    pub fn lies(ordner: &Path) -> Ergebnis<Self> {
        let text = ablage::lies_text(&ordner.join(ARBEITSBEREICH_DATEI))?;
        Self::aus_text(ordner, &text)
    }

    /// Wie [`Arbeitsbereich::lies`], aber mit dem Inhalt der Datei von anderswo.
    pub(crate) fn aus_text(ordner: &Path, text: &str) -> Ergebnis<Self> {
        let datei = ordner.join(ARBEITSBEREICH_DATEI);
        let unlesbar = |grund: String| Fehler::EinstellungUnlesbar { pfad: datei.clone(), grund };
        let tabelle: toml::Table = toml::from_str(text).map_err(|e| unlesbar(e.to_string()))?;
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
        ablage::schreibe_atomar(&self.ordner.join(ARBEITSBEREICH_DATEI), self.als_text().as_bytes())
    }

    /// Der Inhalt von `arbeitsbereich.toml`.
    pub(crate) fn als_text(&self) -> String {
        toml::to_string(&self.angaben).expect("Angaben sind immer schreibbar")
    }

    pub fn artikel_ordner(&self) -> PathBuf {
        self.ordner.join("artikel")
    }

    /// Name des Ordners auf der Platte.
    pub fn ordnername(&self) -> String {
        self.ordner.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// Ob der Ordner so heißt, wie es zum Namen des Bereichs passt. Ein
    /// angehängtes „ (2)“ zählt als passend, weil es nur Doppelte trennt.
    pub fn ordner_passt(&self) -> bool {
        let soll = vergleichsform(&dateiname(&self.angaben.name));
        let ist = vergleichsform(&self.ordnername());
        ist == soll
            || ist.strip_prefix(&soll).and_then(|rest| rest.strip_prefix(" (")).and_then(|rest| rest.strip_suffix(')')).is_some_and(|nr| {
                !nr.is_empty() && nr.bytes().all(|b| b.is_ascii_digit())
            })
    }

    /// Gibt dem Ordner den Namen, der zum Bereich passt.
    fn gleiche_ordner_an(&mut self) -> Ergebnis<()> {
        if self.ordner_passt() {
            return Ok(());
        }
        let Some(eltern) = self.ordner.parent().map(Path::to_path_buf) else {
            return Ok(());
        };
        crate::geraete::raeume_leeren_ordner(&eltern.join(dateiname(&self.angaben.name)));
        let ziel = freier_pfad(&eltern, &dateiname(&self.angaben.name), "");
        ablage::benenne_um(&self.ordner, &ziel).map_err(Fehler::datei(&self.ordner))?;
        self.ordner = ziel;
        Ok(())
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

    /// Bringt einen Namen in Form und prüft, dass kein anderer Bereich so heißt.
    fn pruefe_namen(&self, name: &str, ausser: Option<&Kennung>) -> Ergebnis<String> {
        let name = vereinheitliche(&name.split_whitespace().collect::<Vec<_>>().join(" "));
        if name.is_empty() {
            return Err(Fehler::NameLeer);
        }
        // Dort liegen die Dateien der KI, die Charakterbögen, die Kampagnen und das Regelwerk, und Windows unterscheidet Groß und Klein nicht.
        if [crate::ki::ordner::ORDNER, crate::bogen::ORDNER, crate::regelwerk::ORDNER, crate::kampagne::ORDNER, crate::fassungen::ORDNER, crate::spielerwelt::ORDNER, crate::spielerwelt::ARCHIV, crate::kaiserleliste::ORDNER].contains(&vergleichsform(&dateiname(&name)).as_str()) {
            return Err(Fehler::NameReserviert(name));
        }
        let schon_da = self
            .arbeitsbereiche()?
            .iter()
            .filter_map(|e| e.ergebnis.as_ref().ok())
            .filter(|a| Some(&a.angaben.id) != ausser)
            .any(|a| vergleichsform(&a.angaben.name) == vergleichsform(&name));
        if schon_da { Err(Fehler::NameVergeben(name)) } else { Ok(name) }
    }

    /// Der Arbeitsbereich mit dieser Kennung.
    pub fn arbeitsbereich(&self, id: &str) -> Ergebnis<Arbeitsbereich> {
        self.arbeitsbereiche()?
            .into_iter()
            .filter_map(|e| e.ergebnis.ok())
            .find(|b| b.angaben.id.to_string() == id)
            .ok_or(Fehler::BereichFehlt)
    }

    /// Ändert Name, Art und Einstellungen eines Arbeitsbereichs. Der Ordner
    /// bekommt den neuen Namen gleich mit. Klappt das nicht, bleibt die
    /// Änderung trotzdem bestehen: Die App findet den Bereich über seine
    /// Kennung, und der nächste Versuch holt das Umbenennen nach.
    pub fn aendere_arbeitsbereich(&self, id: &str, name: &str, art: Art, einstellungen: Bereichseinstellungen) -> Ergebnis<Aenderung> {
        let mut bereich = self.arbeitsbereich(id)?;
        bereich.angaben.name = self.pruefe_namen(name, Some(&bereich.angaben.id))?;
        bereich.angaben.art = art;
        bereich.angaben.einstellungen = einstellungen;
        bereich.speichere()?;
        let vorher = bereich.ordnername();
        let ordner_blieb = bereich.gleiche_ordner_an().err().map(|e| e.to_string());
        self.verlege_spuren(&vorher, &bereich.ordnername());
        Ok(Aenderung { bereich, ordner_blieb })
    }

    /// Die Kennung dieses Datenordners aus seiner Erkennungsdatei. Fehlt
    /// die Datei, gibt es den Datenordner noch nicht.
    pub fn kennung(&self) -> Option<String> {
        let text = ablage::lies_text(&self.wurzel.join(DATENORDNER_DATEI)).ok()?;
        let tabelle: toml::Table = toml::from_str(&text).ok()?;
        tabelle.get("id").and_then(|v| v.as_str()).map(str::to_string)
    }

    /// Legt einen leeren Arbeitsbereich an, bei Bedarf samt Datenordner.
    pub fn lege_arbeitsbereich_an(&self, name: &str, art: Art) -> Ergebnis<Arbeitsbereich> {
        let name = self.pruefe_namen(name, None)?;

        self.stelle_wurzel_sicher()?;
        crate::geraete::raeume_leeren_ordner(&self.wurzel.join(dateiname(&name)));
        let ordner = freier_pfad(&self.wurzel, &dateiname(&name), "");
        for unterordner in UNTERORDNER {
            let pfad = ordner.join(unterordner);
            crate::platte::create_dir_all(&pfad).map_err(Fehler::datei(&pfad))?;
        }
        let bereich = Arbeitsbereich {
            ordner,
            angaben: Angaben {
                formatversion: FORMATVERSION,
                id: Kennung::neu(),
                name,
                art,
                erstellt: jetzt(),
                einstellungen: Bereichseinstellungen::default(),
                weitere: toml::Table::new(),
            },
        };
        bereich.speichere()?;
        Ok(bereich)
    }

    /// Legt den Datenordner mit seiner Erkennungsdatei an, falls er fehlt.
    pub(crate) fn stelle_wurzel_sicher(&self) -> Ergebnis<()> {
        crate::platte::create_dir_all(&self.wurzel).map_err(Fehler::datei(&self.wurzel))?;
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
    fn gewaehlter_ordner_wird_nicht_vermischt() {
        let tmp = tempfile::tempdir().unwrap();
        let leer = tmp.path().join("leer");
        fs::create_dir(&leer).unwrap();
        assert_eq!(datenordner_in(&leer), leer);
        assert_eq!(datenordner_in(&tmp.path().join("gibt es noch nicht")), tmp.path().join("gibt es noch nicht"));

        let voll = tmp.path().join("Dokumente");
        fs::create_dir(&voll).unwrap();
        fs::write(voll.join("Steuer.pdf"), b"x").unwrap();
        assert_eq!(datenordner_in(&voll), voll.join("Kaiserreich"), "Fremdes bleibt unberührt daneben");

        let daten = Datenordner::neu(tmp.path().join("Welten"));
        daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        assert_eq!(datenordner_in(&daten.wurzel), daten.wurzel, "ein vorhandener Datenordner wird übernommen");
    }

    #[test]
    fn gewaehlten_ort_wieder_vergessen() {
        let tmp = tempfile::tempdir().unwrap();
        let u = umgebung(tmp.path());
        let merkdatei = u.merkdatei.as_ref().unwrap();
        vergiss_datenort(merkdatei).unwrap();
        merke_datenort(merkdatei, &tmp.path().join("Eigener")).unwrap();
        assert_eq!(bestimme_datenort(&u).unwrap().art, Ortsart::Gewaehlt);
        vergiss_datenort(merkdatei).unwrap();
        assert_eq!(bestimme_datenort(&u).unwrap().art, Ortsart::Standard);
    }

    #[test]
    fn arbeitsbereich_aendern() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("World of Empire", Art::Welt).unwrap();
        daten.lege_arbeitsbereich_an("Ashes of Crime", Art::Kampagne).unwrap();
        let id = welt.angaben.id.to_string();
        assert!(welt.angaben.einstellungen.menue_hintergruende);

        // Eine Angabe, die diese Version nicht kennt, bleibt beim Ändern erhalten.
        let datei = welt.ordner.join(ARBEITSBEREICH_DATEI);
        let text = ablage::lies_text(&datei).unwrap();
        fs::write(&datei, format!("{text}\n[einstellungen.kalender]\nstandard = \"reich\"\n")).unwrap();
        let mut neu = daten.arbeitsbereich(&id).unwrap().angaben.einstellungen;
        neu.menue_hintergruende = false;

        let geaendert = daten.aendere_arbeitsbereich(&id, "  Welt   des Reichs ", Art::Schreibprojekt, neu.clone()).unwrap();
        assert_eq!(geaendert.ordner_blieb, None);
        let geaendert = geaendert.bereich;
        assert_eq!(geaendert.angaben.name, "Welt des Reichs");
        assert_eq!(geaendert.ordner, tmp.path().join("Welt des Reichs"), "der Ordner heißt jetzt wie der Bereich");
        assert!(!welt.ordner.exists());
        let datei = geaendert.ordner.join(ARBEITSBEREICH_DATEI);
        let gelesen = daten.arbeitsbereich(&id).unwrap();
        assert_eq!((gelesen.angaben.art, gelesen.angaben.einstellungen.menue_hintergruende), (Art::Schreibprojekt, false));
        assert!(ablage::lies_text(&datei).unwrap().contains("standard = \"reich\""));
        assert_eq!(gelesen.angaben.id, welt.angaben.id);

        assert!(daten.aendere_arbeitsbereich(&id, "Welt des Reichs", Art::Welt, neu.clone()).is_ok(), "der eigene Name ist erlaubt");
        assert!(matches!(daten.aendere_arbeitsbereich(&id, "ashes of crime", Art::Welt, neu.clone()), Err(Fehler::NameVergeben(_))));
        assert!(matches!(daten.aendere_arbeitsbereich(&id, "  ", Art::Welt, neu.clone()), Err(Fehler::NameLeer)));
        assert!(matches!(daten.aendere_arbeitsbereich("gibtesnicht", "X", Art::Welt, neu), Err(Fehler::BereichFehlt)));
    }

    #[test]
    fn ordner_zieht_beim_umbenennen_mit() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let a = daten.lege_arbeitsbereich_an("Nord/Süd", Art::Kampagne).unwrap();
        let b = daten.lege_arbeitsbereich_an("Nord-Süd", Art::Kampagne).unwrap();
        assert!(a.ordner_passt() && b.ordner_passt(), "auch „Nord-Süd (2)“ passt");
        let e = Bereichseinstellungen::default();

        let gross = daten.aendere_arbeitsbereich(&b.angaben.id.to_string(), "NORD-SÜD (Winter)", Art::Kampagne, e.clone()).unwrap();
        assert_eq!(gross.bereich.ordnername(), "NORD-SÜD (Winter)");

        // Im Explorer umbenannt: Die App findet den Bereich über die Kennung
        // und gleicht den Ordner beim nächsten Speichern wieder an.
        let fremd = tmp.path().join("Ganz anders");
        fs::rename(&a.ordner, &fremd).unwrap();
        let gefunden = daten.arbeitsbereich(&a.angaben.id.to_string()).unwrap();
        assert_eq!(gefunden.ordner, fremd);
        assert!(!gefunden.ordner_passt());
        let wieder = daten.aendere_arbeitsbereich(&a.angaben.id.to_string(), "Nord/Süd", Art::Kampagne, e.clone()).unwrap();
        assert_eq!(wieder.bereich.ordnername(), "Nord-Süd");

        // Ist der Zielname schon vergeben, bekommt der Ordner eine Nummer.
        fs::create_dir(tmp.path().join("Belegt")).unwrap();
        fs::write(tmp.path().join("Belegt").join("Notiz.txt"), b"x").unwrap();
        let belegt = daten.aendere_arbeitsbereich(&a.angaben.id.to_string(), "Belegt", Art::Kampagne, e).unwrap();
        assert_eq!(belegt.bereich.ordnername(), "Belegt (2)");
        assert!(belegt.bereich.ordner_passt());
        assert!(daten.kennung().is_some());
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

    #[test]
    fn ki_verwaltung_ist_als_name_vergeben() {
        let tmp = tempfile::tempdir().unwrap();
        let daten = Datenordner::neu(tmp.path());
        let welt = daten.lege_arbeitsbereich_an("Welt", Art::Welt).unwrap();
        let id = welt.angaben.id.to_string();
        for name in ["ki-verwaltung", "KI-Verwaltung", "  ki-verwaltung. ", "KI/Verwaltung"] {
            let fehler = daten.lege_arbeitsbereich_an(name, Art::Welt).unwrap_err();
            assert_eq!(fehler.art(), "name_reserviert", "{name}");
            assert!(matches!(daten.aendere_arbeitsbereich(&id, name, Art::Welt, Default::default()), Err(Fehler::NameReserviert(_))), "{name}");
        }
        assert_eq!(daten.lege_arbeitsbereich_an("KI-Verwaltung", Art::Welt).unwrap_err().to_string(), "Den Namen „KI-Verwaltung“ braucht die App selbst. Wähle einen anderen.");
        assert!(!tmp.path().join("ki-verwaltung").exists());
        assert_eq!(daten.arbeitsbereiche().unwrap().len(), 1);
        daten.lege_arbeitsbereich_an("KI Verwaltung", Art::Welt).unwrap();
    }
}
